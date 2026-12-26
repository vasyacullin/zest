pub(crate) mod lines;

use crate::{
    editor::EditorLayout,
    ui::{Node, Visual},
    *,
};
use hashbrown::{Equivalent, hash_map::EntryRef};
use smallvec::SmallVec;
use std::{borrow::Cow, collections::HashMap, hash::RandomState, ops::Range, sync::Arc};
use unicode_segmentation::UnicodeSegmentation;
use zest_core::resource::ResourceArena;
use zest_layout::{LayoutBox, TextContent};
use zest_paint::{Image as PaintImage, ImageId, ImageResource, PaintError, Painter};
use zest_text::raster::{
    MeasureWidth, ParagraphLayout, RasterError, RasterizedText, Rasterizer, ShapeOptions,
    TextMeasurement,
};

// Ranges always belong to the TextCache that built this frame. Only
// owned paragraphs and tiles survive the end of text positioning.
enum RunText {
    Owned(String),
    Packed(Range<usize>),
}

impl RunText {
    fn resolve<'a>(&'a self, labels: &'a str) -> Result<&'a str, RasterError> {
        match self {
            Self::Owned(text) => Ok(text),
            Self::Packed(range) => labels.get(range.clone()).ok_or(RasterError::InvalidOptions),
        }
    }
}

pub(crate) struct Run {
    text: RunText,
    pub font: Font,
    pub color: Option<Color>,
    pub align: Align,
    pub wrap: bool,
    pub ellipsis: bool,
    pub content: Option<TextContent>,
}
impl Run {
    pub fn new(text: String, font: Font) -> Self {
        Self::from_text(RunText::Owned(text), font)
    }

    fn from_text(text: RunText, font: Font) -> Self {
        Self {
            text,
            font,
            color: None,
            align: Align::Start,
            wrap: false,
            ellipsis: false,
            content: None,
        }
    }
}

#[derive(Clone)]
pub(crate) struct Tile {
    pub id: ImageId,
    pub bitmap: Arc<RasterizedText>,
}

// Short paragraphs use a single shared bitmap. Keep its handle inline in
// both positioned labels and canvas text, including clones of canvas labels.
type Tiles = SmallVec<[Tile; 1]>;

/// A shaped label for this frame's canvas callbacks. Use [Ui::canvas_text]
/// on each declaration to register its pixels with the current frame.
#[derive(Clone)]
pub struct CanvasText {
    size: Size<Logical>,
    scale: f64,
    tiles: Tiles,
}

impl CanvasText {
    /// Natural, unwrapped paragraph size in logical pixels.
    pub fn size(&self) -> Size<Logical> {
        self.size
    }

    /// Draw at the top left, snapped to the physical pixel grid. A prepared
    /// label can be drawn repeatedly with different positions and colors.
    pub fn paint(
        &self,
        p: &mut Painter<'_>,
        origin: Point<Logical>,
        color: Color,
    ) -> Result<(), PaintError> {
        let snap = |v: f64| (v * self.scale).round() / self.scale;
        let at = Point::new(snap(origin.x), snap(origin.y));
        paint_tiles(p, &self.tiles, at, self.scale, color)
    }
}

impl Ui<'_> {
    /// Shape an unwrapped canvas label with the window's fonts and DPI.
    /// This shares the widget text cache without creating a scene node.
    /// Describe meaningful content in the parent canvas's accessible name.
    pub fn canvas_text(
        &mut self,
        text: impl Into<String>,
        font: Font,
    ) -> Result<CanvasText, RasterError> {
        let text = text.into();
        let stats = &mut self.build.stats;
        let natural = &self.cache.shape(&text, font, stats)?.natural;
        let size = Size::new(f64::from(natural.width), f64::from(natural.height));
        let run = Run::new(text, font);
        let rect = Rect::new(Point::new(0., 0.), size);
        let prepared = self.cache.prepare(&run, rect, rect, None, stats)?;
        for tile in &prepared.tiles {
            self.build
                .images
                .entry(tile.id)
                .or_insert_with(|| Texture::Text(tile.bitmap.clone()));
        }
        Ok(CanvasText {
            size,
            scale: f64::from(prepared.paragraph.scale()),
            tiles: prepared.tiles,
        })
    }
}

pub(crate) fn paint_tiles(
    p: &mut Painter<'_>,
    tiles: &[Tile],
    origin: Point<Logical>,
    scale: f64,
    color: Color,
) -> Result<(), PaintError> {
    for tile in tiles {
        let bitmap = &tile.bitmap;
        let mut image = PaintImage::new(
            tile.id,
            Rect::from_xywh(
                origin.x + f64::from(bitmap.origin_x) / scale,
                origin.y + f64::from(bitmap.origin_y) / scale,
                f64::from(bitmap.width) / scale,
                f64::from(bitmap.height) / scale,
            ),
        );
        image.tint = color.linear();
        p.image(image)?;
    }
    Ok(())
}

pub(crate) struct Positioned {
    pub tiles: Tiles,
    pub paragraph: Arc<ParagraphLayout>,
    pub origin: Point<Logical>,
    pub clip: Rect<Logical>,
    pub editor: Option<EditorLayout>,
    pub truncated: bool,
}

#[derive(PartialEq, Eq, Hash)]
struct ShapeKey<T> {
    text: T,
    size: u32,
    weight: u16,
}

type ShapeMap = hashbrown::HashMap<ShapeKey<Box<str>>, Shaped, RandomState>;

impl Equivalent<ShapeKey<Box<str>>> for ShapeKey<&str> {
    fn equivalent(&self, key: &ShapeKey<Box<str>>) -> bool {
        self.size == key.size && self.weight == key.weight && self.text == key.text.as_ref()
    }
}

struct Shaped {
    content: TextContent,
    natural: TextMeasurement,
    used: bool,
    paragraphs: HashMap<Flow, Reflow>,
}
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Flow {
    Natural,
    Wrap(u32),
    Ellipsis(u32),
}
struct Reflow {
    paragraph: Arc<ParagraphLayout>,
    tiles: HashMap<Region, Cached>,
    used: bool,
}
struct Cached {
    tile: Tile,
    used: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Region {
    Whole,
    Tile([i32; 2]),
}

const TILE: [u32; 2] = [512, 256];

/// Keep short labels independent of their screen position and clip. Only large
/// paragraphs are divided into a grid anchored to the paragraph origin.
fn for_each_region(
    paragraph: &ParagraphLayout,
    clip: Rect<Logical>,
    origin: Point<Logical>,
    font: Font,
    mut visit: impl FnMut(Region) -> Result<(), RasterError>,
) -> Result<(), RasterError> {
    if paragraph.text().is_empty() {
        return Ok(());
    }
    let (width, height) = paragraph.size();
    let dpi = paragraph.scale();
    if width * dpi <= 2048.0 && height * dpi <= 1536.0 && width * height * dpi * dpi <= 1_048_576.0
    {
        return visit(Region::Whole);
    }
    let scale = f64::from(dpi);
    let tile_indices = |start: f64, extent: f64, edge: f32, step: u32| {
        let step = f64::from(step);
        let margin = f64::from(font.size) * 4.0 + 2.0;
        let first = (start.max(-margin) * scale / step).floor() as i32;
        let end = ((start + extent).min(f64::from(edge) + margin) * scale / step).ceil() as i32;
        first..end
    };
    let x = tile_indices(clip.origin.x - origin.x, clip.size.width, width, TILE[0]);
    let y = tile_indices(clip.origin.y - origin.y, clip.size.height, height, TILE[1]);
    let count = x.len().saturating_mul(y.len());
    if count == 0 {
        return Ok(());
    }
    // Reject impractical synthetic viewports before allocating tile memory.
    if count > 256 {
        return Err(RasterError::LayoutTooLarge);
    }
    for row in y {
        let top = row
            .checked_mul(TILE[1] as i32)
            .ok_or(RasterError::LayoutTooLarge)?;
        for col in x.clone() {
            let left = col
                .checked_mul(TILE[0] as i32)
                .ok_or(RasterError::LayoutTooLarge)?;
            visit(Region::Tile([left, top]))?;
        }
    }
    Ok(())
}

/// Shape each candidate with its actual suffix. Subtracting an average glyph
/// width loses kerning, ligatures and context-sensitive joining at the cut.
fn ellipsize(
    rasterizer: &mut Rasterizer,
    families: &[String],
    scale: f32,
    text: &str,
    font: Font,
    width: f32,
    stats: &mut FrameStats,
) -> Result<ParagraphLayout, RasterError> {
    const MARK: &str = "…";
    let families: SmallVec<[_; 4]> = families.iter().map(String::as_str).collect();
    let mut shape = |text: &str| {
        stats.shaped += 1;
        rasterizer
            .shape_weighted(
                text,
                &families,
                ShapeOptions {
                    font_size: font.size,
                    scale,
                },
                font.weight,
            )?
            .reflow(MeasureWidth::MaxContent)
    };
    let mut best = shape(MARK)?;
    if best.size().0 > width {
        return shape("");
    }
    // Exponential search bounds work by the visible prefix even for very
    // long strings. Never split an extended grapheme or exceed the text cap.
    let mut starts = text
        .grapheme_indices(true)
        .map(|(i, _)| i)
        .take_while(|&i| i + MARK.len() <= zest_text::raster::MAX_TEXT_BYTES);
    let mut cuts = Vec::new();
    let mut low = 0;
    let mut high = 8;
    let mut candidate = String::new();
    loop {
        if cuts.len() <= high {
            cuts.extend(starts.by_ref().take(high + 1 - cuts.len()));
        }
        high = high.min(cuts.len().saturating_sub(1));
        if low >= high {
            break;
        }
        let check = |i, value: &mut String| {
            value.clear();
            value.push_str(text[..cuts[i]].trim_end());
            value.push_str(MARK);
        };
        check(high, &mut candidate);
        let trial = shape(&candidate)?;
        if trial.size().0 <= width {
            best = trial;
            low = high;
            high *= 2;
            continue;
        }
        while low + 1 < high {
            let mid = (low + high) / 2;
            check(mid, &mut candidate);
            let trial = shape(&candidate)?;
            if trial.size().0 <= width {
                low = mid;
                best = trial;
            } else {
                high = mid;
            }
        }
        break;
    }
    Ok(best)
}

struct Fonts {
    rasterizer: Rasterizer,
    families: Vec<String>,
    scale: f32,
}

impl Fonts {
    // Measure, menu sizing and painting share this lookup. Only a miss
    // copies the label into a retained key. No Arc is needed per declaration.
    fn shape<'a>(
        &mut self,
        shapes: &'a mut ShapeMap,
        text: &str,
        font: Font,
        stats: &mut FrameStats,
    ) -> Result<&'a mut Shaped, RasterError> {
        let key = ShapeKey {
            text,
            size: font.size.to_bits(),
            weight: font.weight,
        };
        let shape = match shapes.entry_ref(&key) {
            EntryRef::Occupied(e) => e.into_mut(),
            EntryRef::Vacant(e) => {
                let families: SmallVec<[_; 4]> = self.families.iter().map(String::as_str).collect();
                let shape = self.rasterizer.shape_weighted(
                    text,
                    &families,
                    ShapeOptions {
                        font_size: font.size,
                        scale: self.scale,
                    },
                    font.weight,
                )?;
                let natural = shape.measure(MeasureWidth::MaxContent)?;
                stats.shaped += 1;
                e.insert_with_key(
                    ShapeKey {
                        text: text.into(),
                        size: key.size,
                        weight: key.weight,
                    },
                    Shaped {
                        content: TextContent::new(shape),
                        natural,
                        used: true,
                        paragraphs: HashMap::new(),
                    },
                )
            }
        };
        shape.used = true;
        Ok(shape)
    }
}

/// Fonts are immutable during a cache's lifetime. All shapes are tied to
/// the current DPI. Only entries referenced in this frame survive the sweep.
pub(crate) struct TextCache {
    labels: String,
    fonts: Fonts,
    shapes: ShapeMap,
    ids: ResourceArena<ImageResource, ()>,
}
impl TextCache {
    pub fn new(fonts: &[&[u8]]) -> Result<Self, RasterError> {
        let mut rasterizer = Rasterizer::new();
        let mut families = Vec::new();
        for font in fonts {
            for name in rasterizer.register_font(font.to_vec())? {
                if !families.contains(&name) {
                    families.push(name);
                }
            }
        }
        if families.is_empty() || families.len() > 32 {
            return Err(RasterError::InvalidOptions);
        }
        Ok(Self {
            labels: String::new(),
            fonts: Fonts {
                rasterizer,
                families,
                scale: 1.0,
            },
            shapes: ShapeMap::default(),
            ids: ResourceArena::default(),
        })
    }

    pub fn glyph_cache_stats(&self) -> zest_text::raster::GlyphCacheStats {
        self.fonts.rasterizer.glyph_cache_stats()
    }

    pub fn set_glyph_cache_budget(&mut self, bytes: usize) {
        self.fonts.rasterizer.set_glyph_cache_budget(bytes);
    }

    pub fn trim_memory(&mut self) {
        self.labels = String::new();
        self.fonts.rasterizer.trim_memory();
        for shape in self.shapes.values_mut() {
            for paragraph in shape.paragraphs.values_mut() {
                paragraph.tiles = HashMap::new();
            }
        }
        // New bitmaps must not alias IDs in a still-live Frame.
        self.ids = ResourceArena::default();
    }

    pub fn begin(&mut self, scale: ScaleFactor) {
        // A failed frame can skip finish().
        self.labels.clear();
        if scale.get() as f32 != self.fonts.scale {
            self.shapes.clear();
            self.ids = ResourceArena::default();
            self.fonts.scale = scale.get() as f32;
        }
        for shape in self.shapes.values_mut() {
            shape.used = false;
            for entry in shape.paragraphs.values_mut() {
                entry.used = false;
                for tile in entry.tiles.values_mut() {
                    tile.used = false;
                }
            }
        }
    }

    fn shape(
        &mut self,
        text: &str,
        font: Font,
        stats: &mut FrameStats,
    ) -> Result<&mut Shaped, RasterError> {
        self.fonts.shape(&mut self.shapes, text, font, stats)
    }

    pub(crate) fn line_width(
        &mut self,
        text: &str,
        font: Font,
        stats: &mut FrameStats,
    ) -> Result<f64, RasterError> {
        Ok(f64::from(
            self.shape(text, font, stats)?.natural.width.ceil(),
        ))
    }

    // Take ownership of formatted strings, packing borrowed labels into a
    // single reusable UTF-8 buffer. Ranges stay valid if that buffer grows.
    pub(crate) fn run(&mut self, text: Cow<'_, str>, font: Font) -> Run {
        let text = match text {
            Cow::Owned(text) => RunText::Owned(text),
            Cow::Borrowed(text) => {
                let start = self.labels.len();
                self.labels.push_str(text);
                RunText::Packed(start..self.labels.len())
            }
        };
        Run::from_text(text, font)
    }

    pub fn measure(&mut self, node: &mut Node, stats: &mut FrameStats) -> Result<(), RasterError> {
        let Some(run) = &mut node.text else {
            return Ok(());
        };
        let text = run.text.resolve(&self.labels)?;
        let shape = self.fonts.shape(&mut self.shapes, text, run.font, stats)?;
        if matches!(node.visual, Visual::Editor(_)) {
            // Text entry boxes retain their width while the user types.
            return Ok(());
        }
        if run.wrap {
            run.content = Some(shape.content.clone());
        } else {
            node.style.intrinsic_size = Size::new(
                f64::from(shape.natural.width.ceil()),
                f64::from(shape.natural.height.ceil()),
            );
        }
        Ok(())
    }

    pub fn position(
        &mut self,
        node: &Node,
        layout: &LayoutBox,
        focused: bool,
        stats: &mut FrameStats,
    ) -> Result<Option<Positioned>, RasterError> {
        let Some(run) = &node.text else {
            return Ok(None);
        };
        let pad = node.style.padding;
        let rect = Rect::from_xywh(
            layout.bounds.origin.x + f64::from(pad.left),
            layout.bounds.origin.y + f64::from(pad.top),
            layout.bounds.size.width - f64::from(pad.left + pad.right),
            layout.bounds.size.height - f64::from(pad.top + pad.bottom),
        );
        let Some(clip) = layout.local_clip().intersection(&rect) else {
            return Ok(None);
        };
        let editor = match &node.visual {
            Visual::Editor(visual) => Some((visual.as_ref(), focused)),
            _ => None,
        };
        self.prepare(run, rect, clip, editor, stats).map(Some)
    }

    fn prepare(
        &mut self,
        run: &Run,
        rect: Rect<Logical>,
        clip: Rect<Logical>,
        editor: Option<(&crate::editor::EditorVisual, bool)>,
        stats: &mut FrameStats,
    ) -> Result<Positioned, RasterError> {
        let text = run.text.resolve(&self.labels)?;
        let shape = self.fonts.shape(&mut self.shapes, text, run.font, stats)?;
        let width = rect.size.width as f32;
        let flow = if width >= shape.natural.width {
            Flow::Natural
        } else if run.ellipsis {
            Flow::Ellipsis(width.to_bits())
        } else if run.wrap {
            Flow::Wrap(width.to_bits())
        } else {
            Flow::Natural
        };
        let reflow = match shape.paragraphs.entry(flow) {
            std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
            std::collections::hash_map::Entry::Vacant(e) => {
                let shaped = shape.content.shaped();
                let paragraph = Arc::new(match flow {
                    Flow::Natural => shaped.reflow(MeasureWidth::MaxContent)?,
                    Flow::Wrap(_) => shaped.reflow(MeasureWidth::Definite(width))?,
                    Flow::Ellipsis(_) => ellipsize(
                        &mut self.fonts.rasterizer,
                        &self.fonts.families,
                        self.fonts.scale,
                        text,
                        run.font,
                        width,
                        stats,
                    )?,
                });
                e.insert(Reflow {
                    paragraph,
                    tiles: HashMap::new(),
                    used: true,
                })
            }
        };
        reflow.used = true;
        let paragraph = reflow.paragraph.clone();
        let (width, height) = paragraph.size();
        let spare = (rect.size.width - f64::from(width)).max(0.0);
        let x = rect.origin.x
            + match run.align {
                Align::Center => spare * 0.5,
                Align::End => spare,
                _ => 0.0,
            };
        let y = rect.origin.y + (rect.size.height - f64::from(height)).max(0.0) * 0.5;
        let mut origin = Point::new(x, y);
        let editor = if let Some((visual, focused)) = editor {
            if visual.multiline {
                origin.y = rect.origin.y;
            }
            let edit = visual.layout(&paragraph, rect, focused)?;
            origin.x -= edit.scroll.x;
            origin.y -= edit.scroll.y;
            Some(edit)
        } else {
            None
        };
        let scale = f64::from(self.fonts.scale);
        origin.x = (origin.x * scale).round() / scale;
        origin.y = (origin.y * scale).round() / scale;
        let mut tiles = Tiles::new();
        for_each_region(&paragraph, clip, origin, run.font, |region| {
            let cache = match reflow.tiles.entry(region) {
                std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::hash_map::Entry::Vacant(e) => {
                    let bitmap = Arc::new(match region {
                        Region::Whole => self.fonts.rasterizer.rasterize_layout(&paragraph)?,
                        Region::Tile(at) => self
                            .fonts
                            .rasterizer
                            .rasterize_region(&paragraph, at, TILE)?,
                    });
                    stats.rasterized += 1;
                    e.insert(Cached {
                        tile: Tile {
                            bitmap,
                            id: self.ids.insert(()),
                        },
                        used: true,
                    })
                }
            };
            cache.used = true;
            tiles.push(cache.tile.clone());
            Ok(())
        })?;
        Ok(Positioned {
            truncated: matches!(flow, Flow::Ellipsis(_)),
            tiles,
            paragraph,
            origin,
            clip,
            editor,
        })
    }

    pub fn finish(&mut self) {
        self.labels.clear();
        self.shapes.retain(|_, shape| {
            shape.paragraphs.retain(|_, entry| {
                entry.tiles.retain(|_, cached| {
                    if !cached.used {
                        self.ids.remove(&cached.tile.id);
                    }
                    cached.used
                });
                entry.used
            });
            shape.used
        });
    }
}

#[cfg(all(test, feature = "default-fonts"))]
mod tests;
