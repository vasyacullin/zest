//! Explicit-font paragraph shaping and monochrome rasterization. No system
//! fonts are discovered. The white straight-alpha output can be tinted by an
//! image renderer. Whole paragraphs and viewport tiles share glyph masks.
use parley::{
    Affinity, Alignment, AlignmentOptions, Cursor, FontContext, Layout, LayoutContext,
    PositionedLayoutItem,
    fontique::{Collection, CollectionOptions},
};
use std::{collections::HashSet, fmt, sync::Arc};
mod glyph;
mod grapheme;
mod measure;
mod navigation;
pub use glyph::GlyphCacheStats;
pub use grapheme::GraphemeBox;
pub use measure::{MeasureWidth, ShapeOptions, ShapedText, TextMeasurement};
pub use navigation::{LayoutSelection, Navigation, PageDirection, SelectionGranularity};
use swash::{
    FontRef,
    scale::{ScaleContext, image::Image},
};

/// Maximum UTF-8 input for a single shaped paragraph.
pub const MAX_TEXT_BYTES: usize = 64 * 1024;
const MAX_FONT_BYTES: usize = 16 * 1024 * 1024;
const MAX_DIMENSION: u32 = 4096;
const MAX_PIXELS: usize = 4 * 1024 * 1024;

/// Failure to register a font, shape, measure, navigate or rasterize text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RasterError {
    /// An option such as size, scale, weight, coordinates or family count is invalid.
    InvalidOptions,
    /// The paragraph exceeds [`MAX_TEXT_BYTES`] in UTF-8.
    InputTooLarge,
    /// Registering the font would exceed the 16 MiB budget for input font data.
    FontBudgetExceeded,
    /// The font data has no usable face at the required index.
    InvalidFont,
    /// The named fallback family has not been registered with this rasterizer.
    UnknownFamily(String),
    /// Geometry is unrepresentable or exceeds the dimension, pixel or glyph mask budget.
    LayoutTooLarge,
    /// A glyph ID, position or mask cannot be represented by the rasterizer.
    InvalidRaster,
    /// The given byte offset falls outside the text or splits a UTF-8 scalar.
    InvalidOffset(usize),
    /// The byte offset is not an extended grapheme boundary in this paragraph.
    InvalidGraphemeOffset(usize),
    /// The selection was created for a different layout, even if its text is identical.
    ForeignSelection,
}
impl fmt::Display for RasterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidOptions => {
                f.write_str("invalid text size, scale, width, coordinates or font list")
            }
            Self::InputTooLarge => f.write_str("text exceeds the 64 KiB paragraph limit"),
            Self::FontBudgetExceeded => {
                f.write_str("registered fonts exceed the 16 MiB input budget")
            }
            Self::InvalidFont => f.write_str("font has no readable faces"),
            Self::UnknownFamily(name) => write!(f, "font family is not registered: {name:?}"),
            Self::LayoutTooLarge => {
                f.write_str("paragraph exceeds the 4096 dimension / 4 Mi pixel or mask budget")
            }
            Self::InvalidRaster => {
                f.write_str("glyph raster has invalid dimensions or mask format")
            }
            Self::InvalidOffset(offset) => {
                write!(f, "invalid paragraph UTF-8 byte offset: {offset}")
            }
            Self::InvalidGraphemeOffset(offset) => {
                write!(f, "not a paragraph grapheme boundary: {offset}")
            }
            Self::ForeignSelection => {
                f.write_str("selection belongs to a different paragraph snapshot")
            }
        }
    }
}
impl std::error::Error for RasterError {}

/// Logical font size/wrapping width and physical pixels per logical unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RasterOptions {
    /// Positive logical font size up to 256. The scaled size must be in `1..=512` pixels.
    pub font_size: f32,
    /// Logical wrapping width. The scaled width must be in `1..=4096` pixels.
    pub width: f32,
    /// Physical pixels per logical unit, greater than zero and at most 8.
    pub scale: f32,
}
impl Default for RasterOptions {
    fn default() -> Self {
        Self {
            font_size: 20.0,
            width: 480.0,
            scale: 1.0,
        }
    }
}
impl RasterOptions {
    fn validate(self) -> Result<(), RasterError> {
        ShapeOptions {
            font_size: self.font_size,
            scale: self.scale,
        }
        .validate()?;
        if !self.width.is_finite()
            || self.width <= 0.0
            || self.width * self.scale < 1.0
            || self.width * self.scale > MAX_DIMENSION as f32
        {
            return Err(RasterError::InvalidOptions);
        }
        Ok(())
    }
}

/// CPU layout counters; sizes are logical typographic bounds, not ink bounds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextMetrics {
    /// Widest line in logical units, excluding trailing whitespace.
    pub width: f32,
    /// Total line height in logical units.
    pub height: f32,
    /// Number of displayed lines, including soft wraps.
    pub lines: usize,
    /// Number of positioned glyphs, including spaces and missing glyphs.
    pub glyphs: usize,
    /// Number of occurrences of glyph ID zero in the shaped result.
    pub missing_glyphs: usize,
    /// Number of positioned glyph runs with right-to-left direction.
    pub rtl_runs: usize,
    /// Distinct font faces used across all runs, counting collection indices separately.
    pub fonts: usize,
}

/// Top-to-bottom white straight-alpha sRGB RGBA8. Origin is the bitmap's physical
/// offset from the paragraph origin, including negative glyph overhangs. To
/// paint at logical (x, y), use (x + origin_x/scale, y + origin_y/scale) and size
/// (width/scale, height/scale). Retain/reuse it until content, fonts or DPI change.
#[derive(Clone, Debug, PartialEq)]
pub struct RasterizedText {
    /// Row length in physical pixels.
    pub width: u32,
    /// Number of physical pixel rows.
    pub height: u32,
    /// Horizontal bitmap offset from the paragraph origin in physical pixels.
    pub origin_x: i32,
    /// Vertical bitmap offset from the paragraph origin in physical pixels.
    pub origin_y: i32,
    /// Physical pixels per logical unit at rasterization time.
    pub scale: f32,
    /// Tightly packed, row-major RGBA bytes with unpremultiplied alpha.
    pub rgba8: Vec<u8>,
    /// Metrics for the full paragraph, including when this bitmap covers only a tile.
    pub metrics: TextMetrics,
}

/// Logical rectangle relative to the paragraph origin (not the bitmap origin).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextRect {
    /// Logical distance from the paragraph origin to the left edge.
    pub x: f64,
    /// Logical distance from the paragraph origin to the top edge.
    pub y: f64,
    /// Horizontal extent in logical units.
    pub width: f64,
    /// Vertical extent in logical units.
    pub height: f64,
}

/// Immutable layout and raster snapshot for one display string. Geometry uses
/// the same shaped layout as the bitmap, including wrapping and bidi ordering.
/// Scalar offsets inside a cluster resolve to that cluster's caret geometry.
pub struct Paragraph {
    geometry: ParagraphLayout,
    bitmap: RasterizedText,
}

impl Paragraph {
    /// Borrow the rendered pixels while retaining the layout for editing.
    pub fn bitmap(&self) -> &RasterizedText {
        &self.bitmap
    }
    /// Take the bitmap without copying its pixels, discarding the layout.
    pub fn into_bitmap(self) -> RasterizedText {
        self.bitmap
    }
}
impl std::ops::Deref for Paragraph {
    type Target = ParagraphLayout;
    fn deref(&self) -> &Self::Target {
        &self.geometry
    }
}

/// An immutable, reflowed paragraph. Its identity, caret geometry and
/// selections are independent of which part is currently rasterized.
pub struct ParagraphLayout {
    identity: Arc<()>,
    layout: Layout<()>,
    text: String,
    scale: f32,
    ink: (f64, f64),
    extent: std::sync::OnceLock<(f64, f64)>,
}

impl ParagraphLayout {
    /// Borrow the exact display string used by this layout.
    pub fn text(&self) -> &str {
        &self.text
    }
    /// Return the number of physical pixels per logical coordinate unit.
    pub fn scale(&self) -> f32 {
        self.scale
    }
    /// Typographic width excluding trailing spaces and full paragraph height.
    pub fn size(&self) -> (f32, f32) {
        (
            self.layout.width() / self.scale,
            self.layout.height() / self.scale,
        )
    }
    /// Positive scrolling extents from the paragraph origin, including trailing
    /// whitespace, bitmap ink and line-end carets. Negative ink overhangs remain
    /// available separately through bitmap origin/dimensions.
    pub fn content_size(&self) -> (f64, f64) {
        *self.extent.get_or_init(|| self.compute_extent())
    }

    fn compute_extent(&self) -> (f64, f64) {
        let scale = f64::from(self.scale);
        let caret = self
            .caret(self.text.len())
            .expect("paragraph end is a UTF-8 boundary");
        let (right, bottom) = self.ink;
        // Start-aligned RTL lines can place their logical start at the right
        // wrapping edge. Include a caret there even when the final caret lies
        // at the left edge or on an empty following line.
        let line_right = self
            .layout
            .lines()
            .map(|line| {
                let metrics = line.metrics();
                let range = line.text_range();
                let leading =
                    Cursor::from_byte_index(&self.layout, range.start, Affinity::Downstream)
                        .geometry(&self.layout, self.scale);
                let trailing = Cursor::from_byte_index(&self.layout, range.end, Affinity::Upstream)
                    .geometry(&self.layout, self.scale);
                (f64::from(metrics.offset + metrics.advance) / scale + 1.0)
                    .max(leading.x1 / scale)
                    .max(trailing.x1 / scale)
            })
            .fold(0.0_f64, f64::max);
        (
            (f64::from(self.layout.full_width()) / scale)
                .max(right)
                .max(line_right)
                .max(caret.x + caret.width),
            (f64::from(self.layout.height()) / scale)
                .max(bottom)
                .max(caret.y + caret.height),
        )
    }
    /// Find the downstream caret at a UTF-8 byte offset. Scalar boundaries inside
    /// a grapheme are accepted for IME use. The rectangle is in logical units.
    pub fn caret(&self, offset: usize) -> Result<TextRect, RasterError> {
        self.validate_offset(offset)?;
        let cursor = Cursor::from_byte_index(&self.layout, offset, Affinity::Downstream);
        Ok(self.rect(cursor.geometry(&self.layout, self.scale)))
    }
    /// Return the logical highlight rectangles for the selected byte range.
    /// Both endpoints must be UTF-8 scalar boundaries. Wrapping and mixed text
    /// directions may produce several rectangles for a single range.
    pub fn selection_rects(
        &self,
        selection: crate::Selection,
    ) -> Result<Vec<TextRect>, RasterError> {
        self.validate_offset(selection.anchor)?;
        self.validate_offset(selection.head)?;
        let range = selection.range();
        let selection = parley::Selection::new(
            Cursor::from_byte_index(&self.layout, range.start, Affinity::Downstream),
            Cursor::from_byte_index(&self.layout, range.end, Affinity::Upstream),
        );
        Ok(selection
            .geometry(&self.layout)
            .into_iter()
            .map(|(rect, _)| self.rect(rect))
            .collect())
    }
    /// Hit tests logical coordinates and snaps forward to an extended grapheme
    /// boundary accepted by [`crate::TextBuffer`]. Use [`Self::selection_at`]
    /// followed by [`Self::move_selection`] to preserve the clicked side of a
    /// bidi or soft-wrap boundary during visual navigation.
    pub fn hit_test(&self, x: f64, y: f64) -> Result<usize, RasterError> {
        let cursor = self.point_cursor(x, y)?;
        Ok(crate::snap_forward(&self.text, cursor.index()))
    }
    fn point_cursor(&self, x: f64, y: f64) -> Result<Cursor, RasterError> {
        let scale = f64::from(self.scale);
        if !x.is_finite()
            || !y.is_finite()
            || (x * scale).abs() > f64::from(f32::MAX)
            || (y * scale).abs() > f64::from(f32::MAX)
        {
            return Err(RasterError::InvalidOptions);
        }
        Ok(Cursor::from_point(
            &self.layout,
            (x * scale) as f32,
            (y * scale) as f32,
        ))
    }
    fn validate_offset(&self, offset: usize) -> Result<(), RasterError> {
        if self.text.is_char_boundary(offset) {
            Ok(())
        } else {
            Err(RasterError::InvalidOffset(offset))
        }
    }
    fn rect(&self, rect: parley::BoundingBox) -> TextRect {
        let scale = f64::from(self.scale);
        TextRect {
            x: rect.x0 / scale,
            y: rect.y0 / scale,
            width: (rect.x1 - rect.x0) / scale,
            height: (rect.y1 - rect.y0) / scale,
        }
    }
}

/// Owns the explicitly registered fonts and reusable shaping/raster scratch
/// contexts. Input font bytes are limited to 16 MiB in total; text to 64 KiB per
/// call; output to 4096 per dimension and 4 Mi pixels. Retained temporary glyph
/// masks are separately limited to 4 MiB. These are not total process/cache
/// memory limits. Fonts should come from trusted application assets.
pub struct Rasterizer {
    fonts: FontContext,
    layout: LayoutContext<()>,
    scale: ScaleContext,
    masks: glyph::Cache,
    font_bytes: usize,
}
impl Default for Rasterizer {
    fn default() -> Self {
        Self::new()
    }
}
impl Rasterizer {
    /// Create an empty font collection with the default 1 MiB glyph mask cache.
    /// Register fonts with [`Self::register_font`] before shaping a new string.
    pub fn new() -> Self {
        Self {
            fonts: FontContext {
                collection: Collection::new(CollectionOptions {
                    shared: false,
                    system_fonts: false,
                }),
                source_cache: Default::default(),
            },
            layout: LayoutContext::new(),
            scale: ScaleContext::with_max_entries(8),
            masks: glyph::Cache::default(),
            font_bytes: 0,
        }
    }
    /// Set the local mask budget in bytes. The default is 1 MiB split
    /// between two generations with up to 2048 entries each. Oversize
    /// masks bypass the cache. Zero disables it. Output pixels are unchanged.
    pub fn set_glyph_cache_budget(&mut self, bytes: usize) {
        self.masks.set_budget(bytes);
    }

    /// Return cumulative lookup counts and current glyph mask occupancy.
    pub fn glyph_cache_stats(&self) -> GlyphCacheStats {
        self.masks.stats()
    }

    /// Release cached masks, shaping and glyph rasterization buffers while
    /// retaining registered fonts and the validity of existing paragraphs.
    pub fn trim_memory(&mut self) {
        self.masks.clear();
        self.layout = LayoutContext::new();
        self.scale = ScaleContext::with_max_entries(8);
        self.fonts.source_cache = Default::default();
    }

    /// Registers owned TTF/OTF/TTC bytes and returns discovered family names.
    /// The library embeds no fonts; applications retain their font licenses.
    pub fn register_font(&mut self, bytes: Vec<u8>) -> Result<Vec<String>, RasterError> {
        if bytes.len() > MAX_FONT_BYTES - self.font_bytes {
            return Err(RasterError::FontBudgetExceeded);
        }
        if FontRef::from_index(&bytes, 0).is_none() {
            return Err(RasterError::InvalidFont);
        }
        let len = bytes.len();
        let families = self.fonts.collection.register_fonts(bytes.into(), None);
        if families.is_empty() {
            return Err(RasterError::InvalidFont);
        }
        self.font_bytes += len;
        Ok(families
            .into_iter()
            .filter_map(|(id, _)| self.fonts.collection.family_name(id).map(str::to_owned))
            .collect())
    }

    /// Families are an ordered explicit fallback list. All must be registered.
    /// Unsupported characters use the font's missing-glyph outline and are
    /// counted in metrics. This path renders grayscale outlines and reuses
    /// their masks across calls. Apply tint and decorations when drawing the bitmap.
    pub fn rasterize(
        &mut self,
        text: &str,
        families: &[&str],
        options: RasterOptions,
    ) -> Result<RasterizedText, RasterError> {
        self.paragraph(text, families, options)
            .map(Paragraph::into_bitmap)
    }

    /// Retains layout for caret, selection and hit testing without re-shaping
    /// when only the selection changes. Raster limits also apply to snapshots.
    pub fn paragraph(
        &mut self,
        text: &str,
        families: &[&str],
        options: RasterOptions,
    ) -> Result<Paragraph, RasterError> {
        options.validate()?;
        let shaped = self.shape(
            text,
            families,
            ShapeOptions {
                font_size: options.font_size,
                scale: options.scale,
            },
        )?;
        self.paragraph_layout(shaped.text, shaped.layout, options.width, shaped.scale)
    }

    /// Reflows and rasterizes an existing shape without font lookup or shaping.
    /// The shape's font size, fonts and DPI are retained; width is logical. The
    /// rasterizer needs no registered fonts, since the shape owns its font data.
    /// Raster width/dimension/mask budgets still apply. Each result has a fresh
    /// paragraph identity; retain it for selection-only or tint/position changes.
    pub fn paragraph_from_shape(
        &mut self,
        shaped: &ShapedText,
        width: f32,
    ) -> Result<Paragraph, RasterError> {
        self.paragraph_layout(
            shaped.text.clone(),
            shaped.layout.clone(),
            width,
            shaped.scale,
        )
    }

    fn paragraph_layout(
        &mut self,
        text: String,
        layout: Layout<()>,
        width: f32,
        scale: f32,
    ) -> Result<Paragraph, RasterError> {
        if !width.is_finite()
            || width <= 0.0
            || width * scale < 1.0
            || width * scale > MAX_DIMENSION as f32
        {
            return Err(RasterError::InvalidOptions);
        }
        let mut geometry = ParagraphLayout::new(text, layout, scale, Some(width * scale))?;
        let bitmap = self.rasterize_layout(&geometry)?;
        geometry.ink = (
            (f64::from(bitmap.origin_x) + f64::from(bitmap.width)) / f64::from(scale),
            (f64::from(bitmap.origin_y) + f64::from(bitmap.height)) / f64::from(scale),
        );
        Ok(Paragraph { geometry, bitmap })
    }

    /// Rasterize the entire layout with ink overhangs, subject to bitmap limits.
    pub fn rasterize_layout(
        &mut self,
        paragraph: &ParagraphLayout,
    ) -> Result<RasterizedText, RasterError> {
        self.render_layout(paragraph, None)
    }

    /// Rasterize a physical-pixel window of a larger paragraph without
    /// reflowing or reshaping. Coordinates are relative to the paragraph
    /// origin. The bitmap includes transparent pixels outside the ink and
    /// metrics still refer to the whole paragraph.
    pub fn rasterize_region(
        &mut self,
        paragraph: &ParagraphLayout,
        origin: [i32; 2],
        size: [u32; 2],
    ) -> Result<RasterizedText, RasterError> {
        if size.contains(&0) {
            return Err(RasterError::InvalidOptions);
        }
        let end = |n: i32, size: u32| n.checked_add(i32::try_from(size).ok()?);
        let bounds = Bounds {
            left: origin[0],
            top: origin[1],
            right: end(origin[0], size[0]).ok_or(RasterError::LayoutTooLarge)?,
            bottom: end(origin[1], size[1]).ok_or(RasterError::LayoutTooLarge)?,
        };
        bounds.dimensions()?;
        self.render_layout(paragraph, Some(bounds))
    }

    fn render_layout(
        &mut self,
        paragraph: &ParagraphLayout,
        region: Option<Bounds>,
    ) -> Result<RasterizedText, RasterError> {
        let scale = paragraph.scale;
        let layout = &paragraph.layout;
        let mut metrics = TextMetrics {
            width: layout.width() / scale,
            height: layout.height() / scale,
            lines: layout.lines().count(),
            ..TextMetrics::default()
        };
        let mut bounds = region.unwrap_or(Bounds {
            left: 0,
            top: 0,
            right: layout.width().ceil() as i32,
            bottom: layout.height().ceil() as i32,
        });
        bounds.dimensions()?;
        let mut masks = Vec::new();
        let mut mask_bytes = 0;
        let mut fonts = HashSet::new();
        for line in layout.lines() {
            for item in line.items() {
                let PositionedLayoutItem::GlyphRun(glyphs) = item else {
                    continue;
                };
                let run = glyphs.run();
                let font = run.font();
                fonts.insert((font.data.id(), font.index));
                metrics.rtl_runs += usize::from(run.is_rtl());
                let font_ref = FontRef::from_index(font.data.as_ref(), font.index as usize)
                    .ok_or(RasterError::InvalidFont)?;
                let face = glyph::Face::new(
                    font.data.id(),
                    font.index,
                    run.font_size(),
                    run.normalized_coords(),
                );
                let mut scaler = self
                    .scale
                    .builder_with_id(font_ref, [font.data.id(), u64::from(font.index)])
                    .size(run.font_size())
                    .normalized_coords(run.normalized_coords())
                    .hint(true)
                    .build();
                for glyph in glyphs.positioned_glyphs() {
                    metrics.glyphs += 1;
                    metrics.missing_glyphs += usize::from(glyph.id == 0);
                    if !glyph.x.is_finite() || !glyph.y.is_finite() {
                        return Err(RasterError::InvalidRaster);
                    }
                    // Reject distant baselines before allocating outline masks.
                    // Keep generous room for marks, swashes and RTL overhang.
                    if let Some(tile) = region {
                        let margin = run.font_size() * 4.0 + 2.0;
                        if glyph.x < tile.left as f32 - margin
                            || glyph.x > tile.right as f32 + margin
                            || glyph.y < tile.top as f32 - margin
                            || glyph.y > tile.bottom as f32 + margin
                        {
                            continue;
                        }
                    }
                    let Some(image) = self.masks.mask(
                        &mut scaler,
                        &face,
                        u16::try_from(glyph.id).map_err(|_| RasterError::InvalidRaster)?,
                        glyph.x - glyph.x.floor(),
                        glyph.y - glyph.y.floor(),
                    )?
                    else {
                        continue;
                    }; // spaces and other blank glyphs have no outline
                    let placement = image.placement;
                    let pixels = image.data.len();
                    if pixels > MAX_PIXELS - mask_bytes {
                        return Err(RasterError::LayoutTooLarge);
                    }
                    mask_bytes += pixels;
                    let x = (glyph.x.floor() as i32)
                        .checked_add(placement.left)
                        .ok_or(RasterError::InvalidRaster)?;
                    let y = (glyph.y.floor() as i32)
                        .checked_sub(placement.top)
                        .ok_or(RasterError::InvalidRaster)?;
                    if region.is_none() {
                        bounds.include(x, y, placement.width, placement.height)?;
                    }
                    masks.push(Mask { x, y, image });
                }
            }
        }
        metrics.fonts = fonts.len();
        let (width, height) = bounds.dimensions()?;
        let mut rgba8 = vec![0; width as usize * height as usize * 4];
        for mask in masks {
            mask.blend(&mut rgba8, bounds, width, height);
        }
        Ok(RasterizedText {
            width,
            height,
            origin_x: bounds.left,
            origin_y: bounds.top,
            scale,
            rgba8,
            metrics,
        })
    }
}

struct Mask {
    x: i32,
    y: i32,
    image: Arc<Image>,
}

impl Mask {
    fn blend(&self, dst: &mut [u8], bounds: Bounds, width: u32, height: u32) {
        // Clip once per glyph. A tile and the ink can start on opposite
        // sides of zero, including underhanging marks and RTL swashes.
        let placement = self.image.placement;
        let dx = i64::from(self.x) - i64::from(bounds.left);
        let dy = i64::from(self.y) - i64::from(bounds.top);
        let left = dx.max(0);
        let right = (dx + i64::from(placement.width)).min(i64::from(width));
        if right <= left {
            return;
        }
        let count = (right - left) as usize;
        let bottom = (dy + i64::from(placement.height)).min(i64::from(height));
        for y in dy.max(0)..bottom {
            let src = (y - dy) as usize * placement.width as usize + (left - dx) as usize;
            let start = (y as usize * width as usize + left as usize) * 4;
            let row = &mut dst[start..start + count * 4];
            for (pixel, &alpha) in row
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip(&self.image.data[src..src + count])
            {
                // RGB stays white. Combine coverage with source-over alpha.
                let a = u32::from(alpha);
                let combined = a + (u32::from(pixel[3]) * (255 - a) + 127) / 255;
                *pixel = [255, 255, 255, combined as u8];
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Bounds {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}
impl Bounds {
    fn include(&mut self, x: i32, y: i32, width: u32, height: u32) -> Result<(), RasterError> {
        let right = x
            .checked_add(i32::try_from(width).map_err(|_| RasterError::LayoutTooLarge)?)
            .ok_or(RasterError::LayoutTooLarge)?;
        let bottom = y
            .checked_add(i32::try_from(height).map_err(|_| RasterError::LayoutTooLarge)?)
            .ok_or(RasterError::LayoutTooLarge)?;
        self.left = self.left.min(x);
        self.top = self.top.min(y);
        self.right = self.right.max(right);
        self.bottom = self.bottom.max(bottom);
        self.dimensions().map(|_| ())
    }
    fn dimensions(&self) -> Result<(u32, u32), RasterError> {
        let width = (i64::from(self.right) - i64::from(self.left)).max(1);
        let height = (i64::from(self.bottom) - i64::from(self.top)).max(1);
        if width > i64::from(MAX_DIMENSION)
            || height > i64::from(MAX_DIMENSION)
            || width * height > MAX_PIXELS as i64
        {
            return Err(RasterError::LayoutTooLarge);
        }
        Ok((width as u32, height as u32))
    }
}

#[cfg(test)]
mod tests;
