use crate::{
    input::Input,
    motion::Motion,
    paint::{DisplayLists, Paint},
    text::{Positioned, TextCache},
    ui::{Build, Node, Previous},
    *,
};
use std::{
    collections::HashMap,
    fmt,
    sync::{Arc, Mutex, Weak},
    time::Duration,
};
use zest_core::{
    ReconcileError, Scene, UpdateStats,
    semantics::{SemanticRole, SemanticSnapshot},
};
use zest_layout::{ComputeStats, LayoutError, LayoutSnapshot, LayoutTree, SemanticView, SyncStats};
use zest_paint::{DisplayList, ImageId, PaintError};
use zest_text::{
    EditError, Selection,
    raster::{ParagraphLayout, RasterError},
};

#[cfg(all(test, feature = "default-fonts"))]
mod tests;

/// Committed text and geometry from the last frame. A placeholder is
/// presented separately so it cannot become part of a selection.
pub struct EditorSnapshot<'a> {
    /// Laid-out text, which can be the placeholder for an empty editor.
    pub paragraph: &'a Arc<ParagraphLayout>,
    /// Logical paragraph origin after scrolling, before the widget transform.
    pub origin: Point<Logical>,
    /// Anchor and moving endpoint as UTF-8 byte offsets into [Self::text].
    pub selection: Selection,
    /// Whether the paragraph currently displays the placeholder.
    pub placeholder: bool,
}

impl<'a> EditorSnapshot<'a> {
    /// UTF-16 offsets used by UIKit, Android and browser text fields.
    pub fn selection_utf16(&self) -> [usize; 2] {
        let offset = |i| self.text().get(..i).unwrap_or("").encode_utf16().count();
        [offset(self.selection.anchor), offset(self.selection.head)]
    }

    /// Committed text, empty while the placeholder is visible.
    pub fn text(&self) -> &'a str {
        if self.placeholder {
            ""
        } else {
            self.paragraph.text()
        }
    }
}

/// A failure while declaring, laying out or painting a frame.
#[derive(Debug)]
pub enum UiError {
    /// Widget identities or structure could not be reconciled.
    Scene(ReconcileError),
    /// The viewport, layout inputs or computed geometry were invalid.
    Layout(LayoutError),
    /// A paint command or canvas callback failed.
    Paint(PaintError),
    /// Text shaping, measurement or rasterization failed for this widget.
    Text(WidgetId, RasterError),
    /// The editor rejected an operation on its text buffer.
    Edit(WidgetId, EditError),
    /// A widget reported a bad parameter, with its ID and a short reason.
    InvalidWidget(WidgetId, &'static str),
    /// An animation reported an invalid parameter under this scoped key.
    InvalidAnimation(zest_core::ScopedKey, &'static str),
}
impl fmt::Display for UiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Scene(e) => write!(f, "scene: {e}"),
            Self::Layout(e) => write!(f, "layout: {e}"),
            Self::Paint(e) => write!(f, "paint: {e}"),
            Self::Text(id, e) => write!(f, "text at {id:?}: {e}"),
            Self::Edit(id, e) => write!(f, "edit at {id:?}: {e}"),
            Self::InvalidWidget(id, why) => write!(f, "invalid control at {id:?}: {why}"),
            Self::InvalidAnimation(id, why) => write!(f, "invalid animation at {id:?}: {why}"),
        }
    }
}
impl std::error::Error for UiError {}
impl From<LayoutError> for UiError {
    fn from(e: LayoutError) -> Self {
        Self::Layout(e)
    }
}

/// Window size, pixel density and clock supplied to [Context::frame].
/// Set the scale and advance the clock when driving a context from a custom host.
#[derive(Clone, Copy, Debug)]
pub struct FrameInput {
    /// Full client size in logical pixels, including any [Context::safe_area].
    pub viewport: Size<Logical>,
    /// Physical pixels per logical pixel for text and rendering.
    pub scale: ScaleFactor,
    /// Monotonic time since the host started. Tests can supply a fixed clock.
    pub time: Duration,
}
impl FrameInput {
    /// Use the given logical size, a scale of one and a clock starting at zero.
    pub fn new(width: f64, height: f64) -> Self {
        Self {
            viewport: Size::new(width, height),
            scale: ScaleFactor::default(),
            time: Duration::ZERO,
        }
    }
}
impl From<Size<Logical>> for FrameInput {
    fn from(size: Size<Logical>) -> Self {
        Self::new(size.width, size.height)
    }
}

/// CPU work and output counts for one completed [Frame].
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct FrameStats {
    /// Changes to the retained scene since the last declaration.
    pub scene: UpdateStats,
    /// Aggregate changes sent to the layout tree across all passes.
    pub sync: SyncStats,
    /// Whether layout ran and how many leaves were measured across all passes.
    pub layout: ComputeStats,
    /// Number of fresh text shapes created on cache misses.
    pub shaped: usize,
    /// Number of new paragraph or tile bitmaps rasterized this frame.
    pub rasterized: usize,
    /// Number of primitives in [Frame::display_list] before GPU batching.
    pub primitives: usize,
    /// Number of distinct CPU textures available through [Frame::textures].
    pub textures: usize,
    /// Total RGBA byte length of those textures, counting each ID once.
    pub texture_bytes: usize,
}

type TextureMap = HashMap<ImageId, Texture>;

// A frame may be dropped on the presentation thread, long after a resize
// or trim. Only the context owns the spare slot. Neither thread waits for
// the other and no lock is held while accessing pixels.
#[derive(Default)]
struct TexturePool(Option<Arc<Mutex<TextureMap>>>);

impl TexturePool {
    fn acquire(&mut self) -> FrameTextures {
        let spare = self.0.get_or_insert_with(Arc::default);
        let entries = spare
            .try_lock()
            .map(|mut slot| std::mem::take(&mut *slot))
            .unwrap_or_default();
        FrameTextures {
            entries,
            spare: Arc::downgrade(spare),
        }
    }
}

#[derive(Clone, Default)]
struct FrameTextures {
    entries: TextureMap,
    spare: Weak<Mutex<TextureMap>>,
}

impl Drop for FrameTextures {
    fn drop(&mut self) {
        let Some(spare) = self.spare.upgrade() else {
            return;
        };
        // Release image storage before taking the lock. Keep at most one
        // empty table, even if several retained frames go away together.
        self.entries.clear();
        if let Ok(mut slot) = spare.try_lock()
            && self.entries.capacity() > slot.capacity()
        {
            std::mem::swap(&mut *slot, &mut self.entries);
        }
    }
}

/// An owned frame. Textures referenced by its display list live at least as long
/// as this snapshot, even if controls are removed or the context changes DPI.
#[derive(Clone)]
pub struct Frame {
    /// Window operations for the host to process after declaration.
    pub window_commands: WindowCommands,
    /// Widget geometry, clip bounds and scroll ranges used for this frame.
    pub layout: LayoutSnapshot,
    /// Immutable paint commands. The context can hold an additional reference
    /// for buffer reuse. Retained snapshots are never rewritten.
    pub display_list: Arc<DisplayList>,
    /// Work performed to produce this frame.
    pub stats: FrameStats,
    /// Pixel density used for this layout and its text bitmaps.
    pub scale: ScaleFactor,
    /// Earliest requested delay before another frame. Zero requests an immediate
    /// redraw. With `None`, the host can wait for input or a [RepaintSignal].
    pub repaint_after: Option<Duration>,
    /// Text to put on the host clipboard, including an explicit empty string.
    pub clipboard: Option<String>,
    /// Whether the host should close this window.
    pub close_requested: bool,
    /// Whether the host should minimize the window. Closing takes priority.
    pub minimize_requested: bool,
    /// Pointer cursor requested for the current interaction.
    pub cursor: Cursor,
    /// Whether a text field has focus and the host should enable text input.
    pub wants_text_input: bool,
    /// Visible caret rectangle in logical window coordinates for IME placement.
    pub ime_cursor: Option<Rect<Logical>>,
    textures: FrameTextures,
}
impl Frame {
    /// Resolve a CPU-side image. Upload its straight-alpha sRGB bytes once per
    /// image identity. Unresolved handles can be host-supplied canvas images.
    pub fn texture(&self, id: ImageId) -> Option<&Texture> {
        self.textures.entries.get(&id)
    }
    /// Iterate the CPU textures registered for this frame, once per image ID.
    pub fn textures(&self) -> impl Iterator<Item = (ImageId, &Texture)> {
        self.textures.entries.iter().map(|(id, p)| (*id, p))
    }
}

// Only empty maps survive between frames. In particular, never retain a
// canvas callback, application image or stale text selection in scratch.
// Paragraphs are double-buffered so the previous layout remains readable
// throughout declaration and is only replaced after a successful paint.
#[derive(Default)]
struct FrameBuffers {
    lists: DisplayLists,
    textures: TexturePool,
    nodes: HashMap<WidgetId, Node>,
    paragraphs: HashMap<WidgetId, Positioned>,
    layers: HashMap<WidgetId, zest_paint::Layer>,
    images: HashMap<ImageId, Texture>,
    animations: HashMap<zest_core::ScopedKey, Motion>,
}

/// Persistent state for one window or offscreen UI. Keep it between frames.
/// No native handles, event loop or renderer are required.
pub struct Context {
    /// Physical screen position of the client area, when known by the host.
    pub screen_origin: Option<[f64; 2]>,
    pub(crate) inspector: Inspector,
    popup: Option<crate::popup::Popup>,
    pub(crate) wake: Arc<crate::background::Wake>,
    /// Default styling inherited by controls outside [Ui::with_theme] scopes.
    pub theme: Theme,
    /// The outer panel below the window background. Defaults to a scrolling
    /// column. Use `Panel::column().fill()` for an edge-to-edge application.
    pub root: Panel,
    /// Reserved logical pixels for system bars, display cutouts and keyboards.
    /// The host keeps using full-window coordinates for paint and input.
    /// Non-zero insets constrain the root to a scrollable, clipped rectangle.
    pub safe_area: Edges,
    last_area: Edges,
    pub(crate) scene: Scene,
    pub(crate) layout: LayoutTree,
    pub(crate) input: Input,
    cache: TextCache,
    buffers: Option<FrameBuffers>,
    paragraphs: HashMap<WidgetId, Positioned>,
    motion: HashMap<WidgetId, Motion>,
    animations: HashMap<zest_core::ScopedKey, Motion>,
    edited_strings: crate::inspect::EditedStrings,
    stats: FrameStats,
}

#[cfg(feature = "default-fonts")]
impl Default for Context {
    fn default() -> Self {
        Self::new()
    }
}

impl Context {
    /// Create a light-themed context with the bundled Noto font stack.
    #[cfg(feature = "default-fonts")]
    pub fn new() -> Self {
        Self::with_fonts(&[
            include_bytes!("../../../assets/fonts/NotoSans.ttf"),
            include_bytes!("../../../assets/fonts/NotoSansArabic.ttf"),
        ])
        .expect("bundled Noto fonts")
    }
    /// Register a trusted TTF/OTF fallback list in order. The context owns
    /// the font data and resolves font families once.
    pub fn with_fonts(fonts: &[&[u8]]) -> Result<Self, RasterError> {
        let theme = Theme::default();
        Ok(Self {
            screen_origin: None,
            inspector: Inspector::default(),
            popup: None,
            wake: Arc::default(),
            theme,
            root: Panel::column().fill().scroll().padding(20.0).gap(theme.gap),
            safe_area: Edges::default(),
            last_area: Edges::default(),
            scene: Scene::default(),
            layout: LayoutTree::default(),
            input: Input::default(),
            cache: TextCache::new(fonts)?,
            buffers: None,
            paragraphs: HashMap::new(),
            motion: HashMap::new(),
            animations: HashMap::new(),
            edited_strings: HashMap::new(),
            stats: FrameStats::default(),
        })
    }

    /// Set the CPU glyph mask budget (default 1 MiB). This is separate from
    /// the current frame's text tiles and the renderer's texture atlas.
    pub fn set_glyph_cache_budget(&mut self, bytes: usize) {
        self.cache.set_glyph_cache_budget(bytes);
    }

    /// Read CPU glyph cache hits, misses, storage and budget.
    pub fn glyph_cache_stats(&self) -> zest_text::raster::GlyphCacheStats {
        self.cache.glyph_cache_stats()
    }

    /// Drop cached text pixels and scratch buffers under memory pressure.
    /// Focus, composition, selection, scroll positions and paragraph geometry
    /// survive. Visible text is rasterized again on the next frame. Previously
    /// returned [Frame]s keep their own references until the caller drops them.
    pub fn trim_memory(&mut self) {
        self.buffers = None;
        self.scene.trim_memory();
        self.layout.trim_memory();
        self.cache.trim_memory();
        self.paragraphs.shrink_to_fit();
        for text in self.paragraphs.values_mut() {
            text.tiles = Default::default();
        }
    }

    /// Replace the font stack without losing widget state or the glyph budget.
    /// Invalid fonts leave the previous stack and measurements intact.
    pub fn set_fonts(&mut self, fonts: &[&[u8]]) -> Result<(), RasterError> {
        let mut cache = TextCache::new(fonts)?;
        cache.set_glyph_cache_budget(self.glyph_cache_stats().budget);
        self.cache = cache;
        // Even with the same text, a new face can change intrinsic sizes.
        self.layout = LayoutTree::default();
        self.paragraphs.clear();
        self.repaint_signal().request();
        Ok(())
    }
    /// Whether the context owns a pointer capture, including outside widget bounds.
    pub fn pointer_captured(&self) -> bool {
        self.input.captured().is_some()
    }
    /// Borrow the retained widget hierarchy and current interaction state.
    pub fn scene(&self) -> &Scene {
        &self.scene
    }
    /// Borrow the latest layout, if one is available for the current font stack.
    pub fn layout(&self) -> Option<&LayoutSnapshot> {
        self.layout.snapshot()
    }
    /// Read the last successful frame's counters, or zeroes before the first.
    pub fn stats(&self) -> FrameStats {
        self.stats
    }
    /// Collect an owned snapshot of the current accessibility tree.
    pub fn semantics(&self) -> SemanticSnapshot {
        self.scene.semantic_snapshot()
    }
    /// Combine current semantics with the latest layout for spatial queries.
    pub fn semantic_view(&self) -> Option<SemanticView> {
        self.layout().map(|l| l.semantic_view(&self.semantics()))
    }

    /// The current committed selection, for host clipboard integration.
    /// Returns `None` during composition. Copy successfully before sending [Key::Cut].
    pub fn selected_text(&self) -> Option<&str> {
        if self.composing() {
            return None;
        }
        let run = self.paragraphs.get(self.scene.focused()?)?;
        let selection = run.editor.as_ref()?.selection.as_ref()?.selection();
        (!selection.is_caret()).then(|| &run.paragraph.text()[selection.range()])
    }
    /// Label or heading string after fitting to the last completed layout.
    /// Offscreen labels with no prepared paragraph return `None`.
    pub fn displayed_label(&self, id: &WidgetId) -> Option<&str> {
        if !matches!(id.role(), SemanticRole::Label | SemanticRole::Heading) {
            return None;
        }
        self.paragraphs.get(id).map(|p| p.paragraph.text())
    }

    /// True for a multiline editor in the last completed frame.
    pub fn is_multiline(&self, id: &WidgetId) -> bool {
        self.paragraphs
            .get(id)
            .and_then(|p| p.editor.as_ref())
            .is_some_and(|e| e.multiline)
    }

    /// Current editor, including its scrolled logical origin. Unmounted fields
    /// and IME compositions have no committed layout for external navigation.
    pub fn editor_snapshot(&self, id: &WidgetId) -> Option<EditorSnapshot<'_>> {
        let text = self.paragraphs.get(id)?;
        let editor = text.editor.as_ref()?;
        if editor.composing || self.input.composition.as_ref() == Some(id) {
            return None;
        }
        Some(EditorSnapshot {
            paragraph: &text.paragraph,
            origin: text.origin,
            selection: editor
                .selection
                .as_ref()
                .map_or(Selection::caret(0), |s| s.selection()),
            placeholder: editor.selection.is_none(),
        })
    }

    /// Whether IME input owns the focused editor, including queued events.
    /// A preedit takes effect before the next frame even if the field is clipped.
    /// A commit, empty preedit, Escape or loss of focus ends composition.
    pub fn composing(&self) -> bool {
        self.input.composition.is_some()
    }

    fn layout_nodes(
        &mut self,
        viewport: Size<Logical>,
        nodes: &HashMap<WidgetId, Node>,
        stats: &mut FrameStats,
    ) -> Result<LayoutSnapshot, UiError> {
        let _layout = zest_core::frame_trace::span(zest_core::frame_trace::Phase::Layout);
        let sync = self.layout.sync_with_text(&self.scene, |id| {
            let node = &nodes[id];
            (
                node.style,
                node.text.as_ref().and_then(|run| run.content.clone()),
            )
        })?;
        stats.sync.created += sync.created;
        stats.sync.removed += sync.removed;
        stats.sync.restyled += sync.restyled;
        stats.sync.content_changed += sync.content_changed;
        stats.sync.children_changed += sync.children_changed;
        let layout = self.layout.compute(viewport)?;
        stats.layout.performed |= layout.stats.performed;
        stats.layout.measured_leaves += layout.stats.measured_leaves;
        Ok(layout.snapshot)
    }

    /// Declare a complete frame. The callback runs exactly once. Changes to
    /// application data are visible to subsequent declarations. A host should
    /// honor [Frame::repaint_after] to refresh earlier siblings or animate.
    pub fn frame(
        &mut self,
        input: impl Into<FrameInput>,
        build_ui: impl FnOnce(&mut Ui<'_>),
    ) -> Result<Frame, UiError> {
        let frame = input.into();
        #[cfg(not(target_arch = "wasm32"))]
        let start = self.inspector.open.then(std::time::Instant::now);
        let area = self.safe_area;
        if [
            frame.viewport.width,
            frame.viewport.height,
            f64::from(area.left),
            f64::from(area.top),
            f64::from(area.right),
            f64::from(area.bottom),
        ]
        .iter()
        .any(|v| *v < 0.0 || !(*v as f32).is_finite())
        {
            return Err(UiError::Layout(LayoutError::InvalidViewport));
        }
        let content = Rect::from_xywh(
            f64::from(area.left).min(frame.viewport.width),
            f64::from(area.top).min(frame.viewport.height),
            (frame.viewport.width - f64::from(area.left) - f64::from(area.right)).max(0.),
            (frame.viewport.height - f64::from(area.top) - f64::from(area.bottom)).max(0.),
        );
        if self.last_area != area {
            self.input.reveal = true;
        }
        // Reset before calling user code, so a wake during the build schedules
        // a following frame even if this frame has not finished yet.
        self.wake
            .pending
            .swap(false, std::sync::atomic::Ordering::AcqRel);
        let playback = self.inspector.playback_step(frame);
        let repaint = playback.and_then(|(events, next)| {
            for event in events {
                self.dispatch_input(event);
            }
            next
        });
        let mut tree = self.scene.begin_update();
        let mut buffers = self.buffers.take().unwrap_or_default();
        let mut build = Build {
            nodes: buffers.nodes,
            layers: buffers.layers,
            images: buffers.images,
            animations: buffers.animations,
            repaint,
            edited_strings: std::mem::take(&mut self.edited_strings),
            dropped_files: std::mem::take(&mut self.input.dropped_files),
            shortcuts: std::mem::take(&mut self.input.shortcuts),
            press: self.input.press.take(),
            menu_release: self.input.menu_release.take(),
            blurred: self.input.blurred,
            input: std::mem::take(&mut self.input.pending),
            escape: std::mem::take(&mut self.input.escape),
            ..Default::default()
        };
        let previous = Previous {
            screen_origin: self.screen_origin,
            content,
            animations: &self.animations,
            hovered_files: &self.input.hovered_files,
            captured: self.input.captured(),
            held_arrows: &self.input.held_arrows,
            pointer: self.input.pointer,
            popup: self.popup.as_ref(),
            wake: &self.wake,
            scene: &self.scene,
            stats: self.stats,
            layout: self.layout.snapshot(),
            text: &self.paragraphs,
            offsets: &self.input.offsets,
        };
        self.cache.begin(frame.scale);
        let mut ui = Ui {
            cache: &mut self.cache,
            tree: &mut tree,
            build: &mut build,
            previous,
            frame,
            theme: self.theme,
            enabled: true,
        };
        let root = if area == Edges::default() {
            self.root
        } else {
            self.root.in_content(content).scroll()
        };
        use zest_core::frame_trace::{self, Phase};
        {
            let _view = frame_trace::span(Phase::View);
            ui.panel_with_ref("window", root, |ui, _| build_ui(ui));
        }
        if ui.build.modal.is_none() {
            ui.finish_overlays(None);
        }
        self.inspector.show(&mut ui);
        if let Some(error) = build.error.take() {
            return Err(error);
        }

        let mut stats = build.stats;
        let model = frame_trace::span(Phase::Model);
        for (id, node) in &mut build.nodes {
            self.cache
                .measure(node, &mut stats)
                .map_err(|e| UiError::Text(id.clone(), e))?;
            if let Some(field) = node.style.invalid_field() {
                return Err(UiError::Layout(LayoutError::InvalidStyle {
                    widget: id.clone(),
                    field,
                }));
            }
        }
        stats.scene = self.scene.commit(tree).map_err(UiError::Scene)?;
        for (id, node) in &build.nodes {
            if self.scene.locally_enabled(id) != Some(node.enabled) {
                self.scene.set_enabled(id, node.enabled);
            }
        }
        let popup = build.popup.as_ref().map(|p| &p.panel);
        if popup.is_none() || self.scene.modal_root() != popup {
            for root in build.modal.iter().chain(popup) {
                if self.scene.modal_root() != Some(root) && self.scene.push_modal(root) {
                    self.input.keyboard_focus = true;
                    self.input.reveal = true;
                }
            }
        }
        self.popup = build.popup.take();
        if let Some(id) = &build.focus
            && id.role().focusable()
            && self.scene.focus(id)
        {
            self.input.reveal = true;
            self.input.keyboard_focus = true;
        }
        if self.input.blurred {
            self.scene.clear_focus();
        }
        drop(model);
        let mut layout = self.layout_nodes(frame.viewport, &build.nodes, &mut stats)?;
        if let Some(popup) = &self.popup
            && let Some(anchor) = layout.bounds(&popup.owner)
            && popup.reposition(anchor, content, &mut build)
        {
            layout = self.layout_nodes(frame.viewport, &build.nodes, &mut stats)?;
        }
        if std::mem::take(&mut self.input.reveal)
            && let Some(id) = self.scene.focused()
            && let Some(plan) = layout.reveal_plan(id)
            && !plan.adjustments.is_empty()
        {
            for item in plan.adjustments {
                build
                    .nodes
                    .get_mut(&item.widget)
                    .unwrap()
                    .style
                    .scroll_offset = item.offset;
            }
            layout = self.layout_nodes(frame.viewport, &build.nodes, &mut stats)?;
        }
        self.input.views = std::mem::take(&mut build.views);
        self.input.navigation = std::mem::take(&mut build.navigation);
        self.input.held_arrows.canvases = std::mem::take(&mut build.held_arrow_canvases);
        if self.input.held_arrows.reconcile(&self.scene, &layout) {
            build.request(Duration::ZERO);
        }
        self.input.drag_sources = std::mem::take(&mut build.drag_sources);
        self.input.context_menus = std::mem::take(&mut build.context_menus);
        self.input.reconcile(&mut self.scene, &layout);
        // The buffer is authoritative after validation. A focus request or a
        // newly opened modal can move focus after the editor has been built.
        self.input.composition = build.composition.take();
        if self.input.cancel_unfocused_composition(&self.scene) {
            build.request(Duration::ZERO);
        }

        let text_trace = frame_trace::span(Phase::Text);
        let focus = self.scene.focused();
        // A frame without CPU textures must leave the spare table available.
        let mut textures = None;
        let mut paragraphs = buffers.paragraphs;
        let mut ime_cursor = None;
        self.input.editors.clear();
        for bounds in layout.boxes() {
            let id = &bounds.id;
            let focused = Some(id) == focus;
            if let Some(text) = self
                .cache
                .position(&build.nodes[id], bounds, focused, &mut stats)
                .map_err(|e| UiError::Text(id.clone(), e))?
            {
                if let Some(edit) = &text.editor {
                    if edit.max.y > 0.0 || edit.max.x > 0.0 {
                        self.input.editors.insert(
                            id.clone(),
                            zest_layout::ScrollMetrics {
                                offset: edit.scroll,
                                max_offset: edit.max,
                            },
                        );
                    }
                    if focused && let Some(r) = edit.caret {
                        ime_cursor = Rect::from_xywh(
                            text.origin.x + r.x,
                            text.origin.y + r.y,
                            r.width,
                            r.height,
                        )
                        .intersection(&text.clip)
                        .and_then(|rect| {
                            bounds.transform.map_rect(rect).intersection(&bounds.clip)
                        });
                    }
                }
                for tile in &text.tiles {
                    textures
                        .get_or_insert_with(|| buffers.textures.acquire())
                        .entries
                        .entry(tile.id)
                        .or_insert_with(|| Texture::Text(tile.bitmap.clone()));
                }
                paragraphs.insert(id.clone(), text);
            }
        }
        self.cache.finish();
        drop(text_trace);
        let paint_trace = frame_trace::span(Phase::Paint);
        let mut ranges =
            (self.inspector.open && self.inspector.damage).then(devtools::PaintRanges::default);
        let list = Paint {
            scene: &self.scene,
            layout: &layout,
            paragraphs: &paragraphs,
            motion: &mut self.motion,
            input: &self.input,
            frame,
            theme: self.theme,
        }
        .draw(&mut build, ranges.as_mut(), &mut buffers.lists)
        .map_err(UiError::Paint)?;
        drop(paint_trace);
        let wants_text_input = focus.is_some_and(|id| id.role() == SemanticRole::TextField);
        std::mem::swap(&mut self.paragraphs, &mut paragraphs);
        if !build.images.is_empty() {
            for image in list.images() {
                if let Some(data) = build.images.remove(&image.id) {
                    textures
                        .get_or_insert_with(|| buffers.textures.acquire())
                        .entries
                        .insert(image.id, data);
                }
            }
        }
        stats.primitives = list.len();
        let textures = textures.unwrap_or_default();
        stats.textures = textures.entries.len();
        stats.texture_bytes = textures.entries.values().map(|p| p.rgba8().len()).sum();
        self.stats = stats;
        self.last_area = area;
        let painted = ranges.map(|ranges| devtools::PaintRecord {
            list: list.clone(),
            ranges,
        });
        self.inspector
            .observe(frame, &layout, &self.scene, &build.nodes, painted);
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(start) = start {
            self.inspector.performance.frame_ms = start.elapsed().as_secs_f32() * 1000.;
        }
        self.scene.clear_paint_invalidation();
        if let Some(theme) = build.theme
            && self.theme != theme
        {
            self.theme = theme;
            build.request(Duration::ZERO);
        }
        std::mem::swap(&mut self.animations, &mut build.animations);
        build
            .edited_strings
            .retain(|_, (id, _)| build.nodes.contains_key(id));
        self.edited_strings = build.edited_strings;

        build.nodes.clear();
        build.layers.clear();
        build.images.clear();
        build.animations.clear();
        paragraphs.clear();
        self.buffers = Some(FrameBuffers {
            lists: buffers.lists,
            textures: buffers.textures,
            nodes: build.nodes,
            layers: build.layers,
            images: build.images,
            animations: build.animations,
            paragraphs,
        });
        Ok(Frame {
            window_commands: build.window_commands,
            layout,
            display_list: list,
            stats,
            scale: frame.scale,
            repaint_after: build.repaint,
            clipboard: build.clipboard,
            close_requested: build.close,
            minimize_requested: build.minimize && !build.close,
            cursor: build.cursor.unwrap_or_else(|| self.input.cursor()),
            wants_text_input,
            ime_cursor,
            textures,
        })
    }
}
