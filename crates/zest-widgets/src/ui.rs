use crate::{
    input::{Action, HeldArrows, Pending},
    text::{Positioned, Run},
    *,
};
use std::{collections::HashMap, fmt, panic::Location, time::Duration};
use zest_core::{
    Scene,
    input::ActivationSource,
    semantics::{SemanticProperties, SemanticRole},
};
use zest_layout::LayoutSnapshot;
use zest_paint::{Gradient, Layer, PaintError, Painter, Shadow};

fn caption_strokes(
    p: &mut Painter<'_>,
    b: Rect<Logical>,
    ink: Color,
    lines: &[[f64; 4]],
) -> Result<(), PaintError> {
    let pos = |x, y| Point::new(b.origin.x + x, b.origin.y + y);
    for &[x, y, u, v] in lines {
        p.line(zest_paint::Line::new(
            pos(x, y),
            pos(u, v),
            1.2,
            ink.linear(),
        ))?;
    }
    Ok(())
}

/// Result of declaring a widget. Input is routed against the last completed layout.
/// The ID can also be used to inspect this frame's new bounds after building it.
#[derive(Debug)]
pub struct Response {
    /// Stable widget identity for focus, queries and layout lookup.
    pub id: WidgetId,
    /// Untransformed logical bounds from the preceding layout. A newly mounted
    /// widget has no previous rectangle.
    pub rect: Option<Rect<Logical>>,
    pub(crate) input: Pending,
    pub(crate) changed: bool,
    pub(crate) submitted: bool,
    pub(crate) input_rejected: bool,
    enabled: bool,
    hovered: bool,
    focused: bool,
    pressed: bool,
    captured: bool,
    truncated: bool,
}
impl Response {
    /// An ellipsized label hid some text in the last completed frame.
    pub fn truncated(&self) -> bool {
        self.truncated
    }
    /// Whether the widget can receive input in its current scope.
    pub fn enabled(&self) -> bool {
        self.enabled
    }
    /// Whether the pointer is over this enabled widget.
    pub fn hovered(&self) -> bool {
        self.hovered
    }
    /// Whether the enabled widget is in its pressed visual state.
    pub fn pressed(&self) -> bool {
        self.pressed
    }
    /// Pointer capture survives a drag outside the widget, until release or
    /// cancellation. This is independent of the pressed paint state.
    pub fn captured(&self) -> bool {
        self.captured
    }
    /// Click count of the most recent press delivered this frame, if any.
    pub fn press_count(&self) -> Option<u8> {
        self.input.actions.iter().rev().find_map(|a| match a {
            Action::Press(_, _, count) => Some(*count),
            _ => None,
        })
    }
    /// Whether this widget has keyboard focus.
    pub fn has_focus(&self) -> bool {
        self.focused
    }
    /// Whether the widget received any activation, including by keyboard.
    /// Use [Self::activations] to distinguish individual sources.
    pub fn clicked(&self) -> bool {
        !self.input.activations.is_empty()
    }

    /// This control received a native or semantic context-menu request.
    pub fn context_menu_requested(&self) -> bool {
        self.input
            .actions
            .iter()
            .any(|action| matches!(action, Action::ContextMenu(_)))
    }
    /// Activation sources in delivery order for this frame.
    pub fn activations(&self) -> &[ActivationSource] {
        &self.input.activations
    }
    /// Only a change to the bound application value counts. Hover and cursor
    /// motion do not report a value change.
    pub fn changed(&self) -> bool {
        self.changed
    }
    /// Mark a change to the value bound by a custom widget.
    pub fn mark_changed(&mut self) {
        self.changed = true;
    }
    /// Whether an editor accepted a submit action this frame.
    pub fn submitted(&self) -> bool {
        self.submitted
    }
    /// An insertion or composition exceeded the editor's byte limit.
    /// A rejected edit does not replace the current selection.
    pub fn input_rejected(&self) -> bool {
        self.input_rejected
    }
    /// Whether this frame delivered a pointer press, even before movement.
    pub fn drag_started(&self) -> bool {
        self.press_position().is_some()
    }
    /// Position of the most recent press delivered this frame. This can
    /// differ from [Self::pointer_position] if movement followed the press.
    pub fn press_position(&self) -> Option<Point<Logical>> {
        self.input.actions.iter().rev().find_map(|a| match a {
            Action::Press(p, ..) => Some(*p),
            _ => None,
        })
    }
    /// Whether at least one drag movement was delivered this frame.
    pub fn dragged(&self) -> bool {
        self.input
            .actions
            .iter()
            .any(|a| matches!(a, Action::Drag(_)))
    }
    /// Whether the widget received a pointer release this frame.
    pub fn drag_stopped(&self) -> bool {
        self.input
            .actions
            .iter()
            .any(|a| matches!(a, Action::Release(_)))
    }
    /// Latest pointer action in the untransformed layout coordinates of
    /// this widget. Map through its LayoutBox transform to compare other widgets.
    pub fn pointer_position(&self) -> Option<Point<Logical>> {
        self.input.actions.iter().rev().find_map(|a| match a {
            Action::Press(p, ..) | Action::Drag(p) | Action::Release(p) => Some(*p),
            _ => None,
        })
    }

    /// Whether the widget received a press of this key during the frame.
    pub fn key_pressed(&self, key: Key) -> bool {
        self.key_modifiers(key).is_some()
    }

    /// Modifier state for the newest key press delivered to this widget.
    pub fn key_modifiers(&self, key: Key) -> Option<crate::Modifiers> {
        self.input
            .actions
            .iter()
            .rev()
            .find_map(|action| match action {
                Action::Key(pressed, mods) if *pressed == key => Some(*mods),
                _ => None,
            })
    }
}

/// A component can borrow application state and compose built-in widgets.
/// [Ui::add] automatically gives each call site a separate identity scope.
pub trait Widget {
    /// Declare this control and return its interaction result.
    fn ui(self, ui: &mut Ui<'_>) -> Response;
}

/// A container's layout and optional decoration. Sizes are logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct Panel {
    /// Blur amount for content behind the panel. Zero disables the effect.
    pub blur: f32,
    /// Top and bottom fill colors, taking precedence over the solid background.
    pub gradient: Option<(Color, Color)>,
    /// Layout, scrolling, clipping and transform settings for this container.
    pub style: Style,
    /// Solid fill used in the absence of a gradient.
    pub background: Color,
    /// Color of the panel outline.
    pub border: Color,
    /// Thickness of the painted border in logical pixels.
    pub border_width: f32,
    /// Corner radius of the fill and border. Use [Self::clip_rounded] for children.
    pub radius: f32,
    /// Optional outer shadow, clipped by ancestor panels.
    pub shadow: Option<Shadow>,
}
impl Default for Panel {
    fn default() -> Self {
        Self {
            style: Style {
                shrink: 0.0,
                ..Default::default()
            },
            blur: 0.,
            gradient: None,
            background: Color::TRANSPARENT,
            border: Color::TRANSPARENT,
            border_width: 0.0,
            radius: 0.0,
            shadow: None,
        }
    }
}
impl Panel {
    /// A two-color vertical background. For more stops or other directions
    /// use [Ui::gradient_panel].
    pub fn gradient(mut self, top: Color, bottom: Color) -> Self {
        self.gradient = Some((top, bottom));
        self
    }
    /// Blur previously painted content behind this panel.
    pub fn backdrop_blur(mut self, blur: f32) -> Self {
        self.blur = blur;
        self
    }
    /// Combine a blurred backdrop with the given tint and a thin white outline.
    pub fn glass(self, blur: f32, tint: Color) -> Self {
        self.backdrop_blur(blur)
            .background(tint)
            .border(1., Color::WHITE.alpha(96))
    }
    /// Replace the centered transform used for painting and hit testing.
    /// The panel keeps its untransformed layout size.
    pub fn transform(mut self, t: Affine<Logical, Logical>) -> Self {
        self.style.transform = t;
        self
    }
    /// Append a rotation in radians about the panel center.
    pub fn rotate(mut self, radians: f64) -> Self {
        self.style.transform = self.style.transform.then(Affine::rotation(radians));
        self
    }
    /// Append a uniform scale about the panel center.
    pub fn scale(mut self, factor: f64) -> Self {
        self.style.transform = self.style.transform.then(Affine::scale(factor, factor));
        self
    }
    /// A grid with explicit column and row tracks. Empty slices use implicit tracks.
    pub fn grid(columns: &'static [Track], rows: &'static [Track]) -> Self {
        let mut panel = Self::column();
        panel.style.grid = Some(Grid { columns, rows });
        panel
    }
    /// Set the starting grid lines. Lines start at one and zero selects automatic placement.
    pub fn cell(mut self, column: i16, row: i16) -> Self {
        self.style.cell.column = column;
        self.style.cell.row = row;
        self
    }
    /// Span a number of tracks in the parent grid.
    pub fn span(mut self, columns: u16, rows: u16) -> Self {
        self.style.cell.columns = columns;
        self.style.cell.rows = rows;
        self
    }
    /// Position a window root in the host's usable rectangle without adding
    /// an identity scope as system chrome appears or disappears.
    pub(crate) fn in_content(mut self, content: Rect<Logical>) -> Self {
        // Preserve the user's invalid values for normal layout diagnostics.
        if self.style.invalid_field().is_some() {
            return self;
        }
        let fit = |length, available: f64| match length {
            Length::Px(px) => Length::Px(px.min(available as f32)),
            Length::Percent(ratio) => Length::Px(ratio * available as f32),
            Length::Auto => Length::Px(available as f32),
        };
        let offset = self.style.absolute.unwrap_or(Point::new(0., 0.));
        self.style.width = fit(self.style.width, content.size.width);
        self.style.height = fit(self.style.height, content.size.height);
        self.absolute(content.origin.x + offset.x, content.origin.y + offset.y)
    }
    /// Stack children vertically and stretch them across the available width.
    pub fn column() -> Self {
        Self::default()
    }
    /// Lay out children horizontally, centered along the vertical axis.
    pub fn row() -> Self {
        let mut p = Self::column();
        p.style.axis = Axis::Row;
        p.align(Align::Center)
    }
    /// Preferred width in logical pixels, including padding and excluding margins.
    pub fn width(mut self, width: f32) -> Self {
        self.style.width = Length::Px(width);
        self
    }
    /// Preferred height in logical pixels, including padding and excluding margins.
    pub fn height(mut self, height: f32) -> Self {
        self.style.height = Length::Px(height);
        self
    }
    /// Minimum width in logical pixels, including padding. Takes priority over [Self::max_width].
    pub fn min_width(mut self, width: f32) -> Self {
        self.style.min_size.width = f64::from(width);
        self
    }
    /// Minimum height in logical pixels, including padding. Takes priority over [Self::max_height].
    pub fn min_height(mut self, height: f32) -> Self {
        self.style.min_size.height = f64::from(height);
        self
    }
    /// Limit the panel's width in logical pixels, even when growing or stretched.
    pub fn max_width(mut self, width: f32) -> Self {
        self.style.max_width = Length::Px(width);
        self
    }
    /// Limit the panel's height in logical pixels. Combine with [Self::scroll]
    /// to keep overflowing content reachable.
    pub fn max_height(mut self, height: f32) -> Self {
        self.style.max_height = Length::Px(height);
        self
    }
    /// Request the full width and height of the parent, subject to size limits.
    pub fn fill(mut self) -> Self {
        self.style.height = Length::Percent(1.0);
        self.style.width = Length::Percent(1.0);
        self
    }
    /// Share spare space with other growing flex children and allow shrinking.
    pub fn grow(self) -> Self {
        self.grow_by(1.)
    }
    /// Set the nonnegative flex grow factor and allow shrinking. A factor of
    /// two receives twice the spare space of a sibling with a factor of one.
    pub fn grow_by(mut self, factor: f32) -> Self {
        self.style.grow = factor;
        self.style.shrink = 1.0;
        self
    }
    /// Space between adjacent children or grid tracks in logical pixels.
    pub fn gap(mut self, gap: f32) -> Self {
        self.style.gap = gap;
        self
    }
    /// Uniform space inside the panel on all sides.
    pub fn padding(self, all: f32) -> Self {
        self.edges(Edges::all(all))
    }
    /// Symmetric inner spacing on each axis.
    pub fn padding_xy(self, horizontal: f32, vertical: f32) -> Self {
        self.edges(Edges::xy(horizontal, vertical))
    }
    /// Set the inner padding on each side independently.
    pub fn edges(mut self, edges: Edges) -> Self {
        self.style.padding = edges;
        self
    }
    /// Uniform outer spacing. Margins are outside the painted and interactive bounds.
    pub fn margin(self, all: f32) -> Self {
        self.margins(Edges::all(all))
    }
    /// Symmetric outer spacing on each axis in logical pixels.
    pub fn margin_xy(self, horizontal: f32, vertical: f32) -> Self {
        self.margins(Edges::xy(horizontal, vertical))
    }
    /// Set nonnegative outer spacing independently on each side.
    pub fn margins(mut self, margins: Edges) -> Self {
        self.style.margin = margins;
        self
    }
    /// Align children along the cross axis.
    pub fn align(mut self, align: Align) -> Self {
        self.style.align = align;
        self
    }
    /// Distribute spare space along the main axis.
    pub fn justify(mut self, justify: Justify) -> Self {
        self.style.justify = justify;
        self
    }
    /// Wrap flex children onto additional lines when space runs out.
    pub fn wrap(mut self) -> Self {
        self.style.wrap = true;
        self
    }
    /// Clip descendants and allow scrolling through overflow on both axes.
    pub fn scroll(mut self) -> Self {
        self.style.clip_children = true;
        self
    }
    /// Round the panel and clip child paint, scrollbars and pointer hits
    /// to the same corners. Enables the same overflow handling as `scroll()`.
    pub fn clip_rounded(mut self, radius: f32) -> Self {
        self.style.clip_children = true;
        self.style.clip_radius = radius;
        self.radius = radius;
        self
    }
    /// Remove the panel from normal flow and place it at a logical parent offset.
    pub fn absolute(mut self, x: f64, y: f64) -> Self {
        self.style.absolute = Some(Point::new(x, y));
        self
    }
    /// Set the solid fill color. An assigned gradient still takes precedence.
    pub fn background(mut self, color: Color) -> Self {
        self.background = color;
        self
    }
    /// Paint behind this panel, inside its ancestor clips. Shadows never
    /// participate in layout, scrolling extents or pointer hit testing.
    pub fn shadow(mut self, shadow: Shadow) -> Self {
        self.shadow = Some(shadow);
        self
    }
    /// Paint an outline without changing padding or layout dimensions.
    pub fn border(mut self, width: f32, color: Color) -> Self {
        self.border_width = width;
        self.border = color;
        self
    }
    /// Corner radius for the panel's background and border only.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }
}

/// Geometry and style passed to a canvas painter after layout.
#[derive(Clone, Copy, Debug)]
pub struct CanvasInfo {
    /// Full untransformed canvas rectangle in logical coordinates.
    pub bounds: Rect<Logical>,
    /// Visible bounds in the same coordinates, useful for skipping offscreen work.
    /// The painter also enforces inherited clips and rounded corners.
    pub clip: Rect<Logical>,
    /// Retained interaction state at paint time.
    pub state: WidgetState,
    /// Style inherited by this canvas when it was declared.
    pub theme: Theme,
    /// Physical pixels per logical pixel for this paint pass.
    pub scale: ScaleFactor,
}

type PaintFn = dyn Fn(&mut Painter<'_>, CanvasInfo) -> Result<(), PaintError>;
pub(crate) enum PanelFill {
    Solid(Color),
    Vertical(Color, Color),
    Gradient(Gradient),
}

pub(crate) enum Visual {
    Panel {
        blur: f32,
        fill: PanelFill,
        shadow: Option<Shadow>,
        border: Color,
        width: f32,
        radius: f32,
    },
    Label,
    Button(ButtonStyle, bool, Option<Icon>, Option<Shadow>),
    ComboBox(bool),
    Toggle(CheckState),
    Segment(bool),
    Slider {
        fraction: f32,
        value: f32,
        paint: Option<Box<crate::controls::SliderPaint>>,
    },
    Progress(f32),
    Separator(Color),
    Editor(Box<crate::editor::EditorVisual>),
    Image(crate::image::Picture),
    Canvas(Box<PaintFn>),
}
pub(crate) struct Node {
    pub style: Style,
    pub theme: Theme,
    pub enabled: bool,
    pub visual: Visual,
    pub text: Option<Run>,
}

#[derive(Clone, Copy)]
pub(crate) struct Previous<'a> {
    pub screen_origin: Option<[f64; 2]>,
    pub content: Rect<Logical>,
    pub animations: &'a HashMap<zest_core::ScopedKey, crate::motion::Motion>,
    pub hovered_files: &'a [std::path::PathBuf],
    pub captured: Option<&'a WidgetId>,
    pub held_arrows: &'a HeldArrows,
    pub pointer: Option<Point<Logical>>,
    pub popup: Option<&'a crate::popup::Popup>,
    pub wake: &'a std::sync::Arc<crate::background::Wake>,
    pub scene: &'a Scene,
    pub stats: FrameStats,
    pub layout: Option<&'a LayoutSnapshot>,
    pub text: &'a HashMap<WidgetId, Positioned>,
    pub offsets: &'a HashMap<WidgetId, Point<Logical>>,
}

/// Native window operations requested during a single frame.
#[derive(Default, Clone, Debug)]
pub struct WindowCommands {
    /// New title, or `None` to leave the current title unchanged.
    pub title: Option<String>,
    /// Begin an interactive window move using the current pointer press.
    pub drag: bool,
    /// Toggle between maximized and restored window sizes.
    pub toggle_maximize: bool,
    /// Position for a native window menu, in logical client coordinates.
    pub system_menu: Option<Point<Logical>>,
    /// Custom title-bar grip used by the host for native menu hit testing.
    pub title_region: Option<WidgetId>,
}
#[derive(Default)]
pub(crate) struct Build {
    pub window_commands: WindowCommands,
    pub outline: Option<WidgetId>,
    pub highlights: Vec<(Rect<Logical>, Color)>,
    pub views: Vec<WidgetId>,
    pub navigation: Vec<WidgetId>,
    pub held_arrow_canvases: Vec<WidgetId>,
    pub drag_sources: std::collections::HashSet<WidgetId>,
    pub context_menus: std::collections::HashSet<WidgetId>,
    pub animations: HashMap<zest_core::ScopedKey, crate::motion::Motion>,
    pub edited_strings: crate::inspect::EditedStrings,
    pub dropped_files: Vec<std::path::PathBuf>,
    pub cursor: Option<Cursor>,
    pub shortcuts: Vec<Shortcut>,
    pub menu: Option<crate::popup::Menu>,
    pub popup: Option<crate::popup::Popup>,
    pub tip: Option<crate::popup::Tip>,
    pub press: Option<Point<Logical>>,
    pub menu_release: Option<Point<Logical>>,
    pub blurred: bool,
    pub images: HashMap<zest_paint::ImageId, Texture>,
    pub stats: FrameStats,
    pub escape: bool,
    pub close: bool,
    pub minimize: bool,
    pub nodes: HashMap<WidgetId, Node>,
    pub layers: HashMap<WidgetId, Layer>,
    pub input: HashMap<WidgetId, Pending>,
    pub composition: Option<WidgetId>,
    pub focus: Option<WidgetId>,
    pub repaint: Option<Duration>,
    pub clipboard: Option<String>,
    pub modal: Option<WidgetId>,
    pub theme: Option<Theme>,
    pub error: Option<UiError>,
}
impl Build {
    pub fn request(&mut self, delay: Duration) {
        self.repaint = Some(self.repaint.map_or(delay, |current| current.min(delay)));
    }
}

/// This builder borrows the frame. Keep application data in ordinary Rust values.
pub struct Ui<'a> {
    pub(crate) cache: &'a mut crate::text::TextCache,
    pub(crate) tree: &'a mut zest_core::Ui,
    pub(crate) build: &'a mut Build,
    pub(crate) previous: Previous<'a>,
    pub(crate) frame: FrameInput,
    pub(crate) theme: Theme,
    pub(crate) enabled: bool,
}

// Preserve the complete text of source locations and formatted row keys.
// A formatter may emit the key in several writes and must only run once.
pub(crate) enum KeyText {
    Inline(arrayvec::ArrayString<128>),
    Long(String),
}

impl KeyText {
    pub(crate) fn format(args: fmt::Arguments<'_>) -> Result<Self, fmt::Error> {
        let mut key = Self::Inline(arrayvec::ArrayString::new());
        fmt::write(&mut key, args)?;
        Ok(key)
    }

    fn location(file: &str, line: u32, column: u32) -> Self {
        use std::fmt::Write;
        let mut key = arrayvec::ArrayString::new();
        if write!(key, "{file}:{line}:{column}").is_ok() {
            Self::Inline(key)
        } else {
            Self::Long(format!("{file}:{line}:{column}"))
        }
    }
}

impl fmt::Write for KeyText {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        match self {
            Self::Inline(key) => {
                if key.try_push_str(text).is_err() {
                    let mut full = String::with_capacity(key.len() + text.len());
                    full.push_str(key);
                    full.push_str(text);
                    *self = Self::Long(full);
                }
            }
            Self::Long(key) => key.push_str(text),
        }
        Ok(())
    }
}

impl std::ops::Deref for KeyText {
    type Target = str;

    fn deref(&self) -> &str {
        match self {
            Self::Inline(key) => key,
            Self::Long(key) => key,
        }
    }
}

#[test]
fn source_keys_keep_the_full_file_and_both_coordinates() {
    let short = KeyText::location("src/панели.rs", 123, 4);
    assert!(matches!(short, KeyText::Inline(_)));
    assert_eq!(&*short, "src/панели.rs:123:4");

    // Exactly full, then overflow in the final digits or the file itself.
    let path = "б".repeat(62);
    assert!(matches!(KeyText::location(&path, 1, 1), KeyText::Inline(_)));
    for file in [&path, &"длинный/".repeat(50)] {
        let key = KeyText::location(file, 12, u32::MAX);
        assert!(matches!(key, KeyText::Long(_)));
        assert_eq!(&*key, format!("{file}:12:4294967295"));
    }
}

#[track_caller]
pub(crate) fn call_site() -> KeyText {
    let here = Location::caller();
    KeyText::location(here.file(), here.line(), here.column())
}

impl Ui<'_> {
    /// Render a centered, scrollable dialog in the window overlay. Declare
    /// while open and omit to dismiss. The last active control regains focus.
    pub fn modal<R>(
        &mut self,
        key: impl ToString,
        width: f32,
        build: impl FnOnce(&mut Ui<'_>) -> R,
    ) -> R {
        let area = self.content_rect();
        let overlay = Panel::column()
            .fill()
            .absolute(0., 0.)
            .background(Color::rgb(0x07112b).alpha(132))
            .align(Align::Center)
            .justify(Justify::Center)
            .edges(Edges {
                left: 16. + area.origin.x as f32,
                top: 16. + area.origin.y as f32,
                right: 16.
                    + (self.frame.viewport.width - area.origin.x - area.size.width).max(0.) as f32,
                bottom: 16.
                    + (self.frame.viewport.height - area.origin.y - area.size.height).max(0.)
                        as f32,
            });
        let mut dialog = Panel::column()
            .width(width.min((self.viewport().width as f32 - 32.0).max(0.0)))
            .padding(22.0)
            .gap(self.theme.gap)
            .scroll()
            .radius(self.theme.radius + 4.0)
            .shadow(Shadow::new(36., Color::BLACK.alpha(104).linear()).offset(0., 10.))
            .background(self.theme.colors.surface)
            .border(1.0, self.theme.colors.border);
        dialog.style.shrink = 1.0;
        self.tree.overlay(key.to_string(), |tree| {
            let mut ui = Ui {
                cache: self.cache,
                tree,
                build: self.build,
                previous: self.previous,
                frame: self.frame,
                theme: self.theme,
                enabled: self.enabled,
            };
            ui.panel_with_ref("backdrop", overlay, |ui, id| {
                if ui.build.modal.replace(id.clone()).is_some() {
                    ui.report_invalid_widget(id, "only one window modal may be open");
                }
                let result = ui.panel(dialog, build);
                ui.finish_overlays(Some(id));
                result
            })
            .1
        })
    }
    /// Copy the theme active in the current subtree.
    pub fn theme(&self) -> Theme {
        self.theme
    }
    /// Read the last completed frame's counters during declaration.
    pub fn previous_stats(&self) -> FrameStats {
        self.previous.stats
    }
    /// Read-only access for an inspector or diagnostic tool.
    pub fn previous_scene(&self) -> &Scene {
        self.previous.scene
    }
    /// Borrow the preceding layout, if available, while declaring this frame.
    pub fn previous_layout(&self) -> Option<&LayoutSnapshot> {
        self.previous.layout
    }
    /// Usable size after the host subtracts [`Context::safe_area`].
    pub fn viewport(&self) -> Size<Logical> {
        self.content_rect().size
    }
    /// Usable rectangle in window coordinates, including its origin.
    pub fn content_rect(&self) -> Rect<Logical> {
        self.previous.content
    }
    /// Monotonic timestamp supplied by the host in [FrameInput::time].
    pub fn time(&self) -> Duration {
        self.frame.time
    }
    /// Whether Escape was pressed without an open popup taking precedence.
    pub fn escape_pressed(&self) -> bool {
        self.build.escape && self.previous.popup.is_none()
    }
    /// A press outside this panel's visible area in the last frame. Check
    /// inside a modal to opt into dismissal by clicking the backdrop.
    pub fn pressed_outside(&self) -> bool {
        let Some(parent) = self.tree.parent() else {
            return false;
        };
        self.enabled
            && self.previous.scene.input_allowed(parent)
            && self
                .previous
                .layout
                .and_then(|layout| layout.path_to_root(parent).next())
                .zip(self.build.press)
                .is_some_and(|(node, point)| !node.contains(point))
    }
    /// A dialog or popup is active, or one was already requested this frame.
    pub fn modal_open(&self) -> bool {
        self.previous.scene.modal_root().is_some()
            || self.build.modal.is_some()
            || self.build.menu.is_some()
    }
    pub(crate) fn in_input_scope(&self) -> bool {
        self.enabled
            && self
                .previous
                .scene
                .modal_root()
                .is_none_or(|root| self.tree.parent().is_some_and(|id| id.is_within(root)))
    }
    /// Native paths currently being dragged over the window. Available
    /// only in the active input scope. Hovering does not imply a drop.
    pub fn hovered_files(&self) -> &[std::path::PathBuf] {
        if self.in_input_scope() {
            self.previous.hovered_files
        } else {
            &[]
        }
    }
    /// Take this frame's window-level drops once. Validate paths before
    /// reading them. The host can deliver a separate event for each file.
    pub fn take_dropped_files(&mut self) -> Vec<std::path::PathBuf> {
        if self.in_input_scope() {
            std::mem::take(&mut self.build.dropped_files)
        } else {
            Vec::new()
        }
    }
    /// Ask the host to close this window after processing the current event.
    pub fn close(&mut self) {
        self.build.close = true;
    }
    /// Minimize the current window, or move its Android task to the background.
    /// A simultaneous [close](Self::close) request takes priority.
    pub fn minimize(&mut self) {
        self.build.minimize = true;
    }
    /// Physical screen coordinates of the client origin, when supplied by the host.
    pub fn screen_origin(&self) -> Option<[f64; 2]> {
        self.previous.screen_origin
    }
    /// Ask the host to set the current window title.
    pub fn window_title(&mut self, title: impl Into<String>) {
        self.build.window_commands.title = Some(title.into());
    }
    /// Ask the host to start dragging the window from a pointer press.
    pub fn drag_window(&mut self) {
        self.build.window_commands.drag = true;
    }
    /// Ask the host to maximize the window or restore its previous size.
    pub fn toggle_maximize(&mut self) {
        self.build.window_commands.toggle_maximize = true;
    }
    /// Request the operating system's window menu at a client coordinate.
    /// Currently supported by the Windows host.
    pub fn show_window_menu(&mut self, point: Point<Logical>) {
        if point.x.is_finite() && point.y.is_finite() {
            self.build.window_commands.system_menu = Some(point);
        }
    }
    /// Use with native decorations disabled. Double-click the title to maximize.
    pub fn title_bar(&mut self, title: &str) {
        self.window_title(title);
        self.row(|ui| {
            let grip = ui.add(
                Button::new(title)
                    .style(ButtonStyle::Quiet)
                    .align(Align::Start)
                    .grow(),
            );
            ui.build.window_commands.title_region = Some(grip.id.clone());
            if grip.press_count() == Some(2) {
                ui.toggle_maximize();
            } else if grip.drag_started() {
                ui.drag_window();
            }
            let action = |name: &str, icon| {
                Button::new("")
                    .icon(icon)
                    .width(40.)
                    .named(name)
                    .style(ButtonStyle::Quiet)
            };
            if ui
                .add(action("Minimize", |p, b, ink| {
                    caption_strokes(p, b, ink, &[[4., 9., 14., 9.]])
                }))
                .clicked()
            {
                ui.minimize();
            }
            if ui
                .add(action("Maximize or restore", |p, b, ink| {
                    caption_strokes(
                        p,
                        b,
                        ink,
                        &[
                            [4., 4., 14., 4.],
                            [14., 4., 14., 14.],
                            [14., 14., 4., 14.],
                            [4., 14., 4., 4.],
                        ],
                    )
                }))
                .clicked()
            {
                ui.toggle_maximize();
            }
            if ui
                .add(action("Close window", |p, b, ink| {
                    caption_strokes(p, b, ink, &[[4., 4., 14., 14.], [14., 4., 4., 14.]])
                }))
                .clicked()
            {
                ui.close();
            }
        });
    }
    /// Pixel density supplied in [FrameInput::scale].
    pub fn scale(&self) -> ScaleFactor {
        self.frame.scale
    }

    /// Apply a new window theme at the next frame boundary.
    pub fn set_theme(&mut self, theme: Theme) {
        self.build.theme = Some(theme);
    }
    /// Report an invalid parameter for a custom control or composite widget.
    /// [Context::frame] returns [UiError::InvalidWidget] before committing
    /// the scene. Use a response or panel ID to identify the affected control.
    ///
    /// This does not stop the UI closure or roll back application data.
    /// Return from the widget builder after reporting the problem.
    pub fn report_invalid_widget(&mut self, id: &WidgetId, reason: &'static str) {
        self.build
            .error
            .get_or_insert_with(|| UiError::InvalidWidget(id.clone(), reason));
    }

    /// Request another frame as soon as the host can draw.
    pub fn request_repaint(&mut self) {
        self.request_repaint_after(Duration::ZERO);
    }
    /// Request a redraw after a delay. The earliest request in the frame wins.
    ///
    /// ```
    /// use std::time::Duration;
    /// use zest_widgets::prelude::*;
    /// # #[cfg(feature = "default-fonts")] {
    /// let mut ctx = Context::new();
    /// let wake = ctx.repaint_signal();
    /// assert!(wake.request());
    /// assert!(ctx.repaint_requested());
    /// let frame = ctx.frame(FrameInput::new(320., 160.), |ui| {
    ///     ui.request_repaint_after(Duration::from_secs(1));
    ///     ui.request_repaint_after(Duration::from_millis(80));
    /// })?;
    /// assert!(!ctx.repaint_requested());
    /// assert_eq!(frame.repaint_after, Some(Duration::from_millis(80)));
    /// # }
    /// # Ok::<(), UiError>(())
    /// ```
    pub fn request_repaint_after(&mut self, delay: Duration) {
        self.build.request(delay);
    }
    /// Ask for keyboard focus after declaration. The last request wins and the
    /// target must be enabled, focusable and in the active input scope.
    pub fn request_focus(&mut self, id: &WidgetId) {
        self.build.focus = Some(id.clone());
    }
    /// Queue text for the host clipboard. The last copy in a frame wins.
    pub fn copy_text(&mut self, text: impl Into<String>) {
        self.build.clipboard = Some(text.into());
    }

    /// Replace the automatic cursor for this frame, e.g. on a hovered divider.
    pub fn set_cursor(&mut self, cursor: Cursor) {
        if self.enabled {
            self.build.cursor = Some(cursor);
        }
    }

    /// Change the look of just this subtree. The parent is not mutated.
    pub fn with_theme<R>(&mut self, theme: Theme, build: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        build(&mut Ui {
            cache: self.cache,
            tree: self.tree,
            build: self.build,
            previous: self.previous,
            frame: self.frame,
            theme,
            enabled: self.enabled,
        })
    }

    /// Disable an entire subtree. An enabled child cannot override a disabled ancestor.
    pub fn enabled<R>(&mut self, enabled: bool, build: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        build(&mut Ui {
            cache: self.cache,
            tree: self.tree,
            build: self.build,
            previous: self.previous,
            frame: self.frame,
            theme: self.theme,
            enabled: self.enabled && enabled,
        })
    }

    /// Create a stable identity scope for repeated controls.
    pub fn push_id<R>(&mut self, key: impl ToString, build: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        self.push_id_ref(&key.to_string(), build)
    }

    /// Enter a scope using an existing string key without formatting a copy.
    /// Interchangeable with [Self::push_id] for the same string.
    pub fn push_id_ref<R>(&mut self, key: &str, build: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        self.tree.push_id_ref(key, |tree| {
            build(&mut Ui {
                cache: self.cache,
                tree,
                build: self.build,
                previous: self.previous,
                frame: self.frame,
                theme: self.theme,
                enabled: self.enabled,
            })
        })
    }

    /// Use a source location in a static screen and explicit keys in a loop.
    #[track_caller]
    pub fn add(&mut self, widget: impl Widget) -> Response {
        self.add_keyed_ref(&call_site(), widget)
    }
    /// Declare a widget and replace its paint and hit-test transform.
    #[track_caller]
    pub fn transformed(&mut self, widget: impl Widget, t: Affine<Logical, Logical>) -> Response {
        let r = self.add(widget);
        if let Some(node) = self.build.nodes.get_mut(&r.id) {
            node.style.transform = t;
        }
        r
    }
    /// Declare a control under a stable key, for example a row ID.
    pub fn add_keyed(&mut self, key: impl ToString, widget: impl Widget) -> Response {
        self.add_keyed_ref(&key.to_string(), widget)
    }

    /// Declare a control under an existing string key. The key is borrowed
    /// only for this call. Use [Self::add_keyed] for numeric or formatted IDs.
    pub fn add_keyed_ref(&mut self, key: &str, widget: impl Widget) -> Response {
        self.push_id_ref(key, |ui| widget.ui(ui))
    }
    /// Add a widget with an extra enabled condition inherited by its children.
    #[track_caller]
    pub fn add_enabled(&mut self, enabled: bool, widget: impl Widget) -> Response {
        let key = call_site();
        self.enabled(enabled, |ui| ui.add_keyed_ref(&key, widget))
    }

    /// Group children under a panel identified by the caller’s source location.
    #[track_caller]
    pub fn panel<R>(&mut self, panel: Panel, build: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        self.panel_with_ref(&call_site(), panel, |ui, _| build(ui))
            .1
    }

    /// Composite the panel, shadow, children and scrollbars as one [Layer].
    /// Layout, focus, semantics and hit testing stay active at every opacity.
    /// Use [Self::enabled] to disable input separately.
    #[track_caller]
    pub fn layer_panel<R>(
        &mut self,
        panel: Panel,
        layer: Layer,
        build: impl FnOnce(&mut Ui<'_>) -> R,
    ) -> R {
        let (id, result) = self.panel_with_ref(&call_site(), panel, |ui, _| build(ui));
        self.set_layer(&id, layer);
        result
    }

    /// Apply a visual effect to an existing widget and its subtree for this
    /// frame. Use this with a keyed panel or a control's response ID. The
    /// last call for the same ID wins. [Layer::IDENTITY] removes the effect.
    pub fn set_layer(&mut self, id: &WidgetId, layer: Layer) {
        if layer == Layer::IDENTITY {
            self.build.layers.remove(id);
        } else {
            self.build.layers.insert(id.clone(), layer);
        }
    }

    /// Use a multi-stop gradient in place of the panel's background.
    /// The fill follows the panel's layout, corner radius and transform.
    /// Border, shadow, backdrop blur and child clipping work as in [Self::panel].
    #[track_caller]
    pub fn gradient_panel<R>(
        &mut self,
        panel: Panel,
        gradient: &Gradient,
        build: impl FnOnce(&mut Ui<'_>) -> R,
    ) -> R {
        self.panel_node(
            &call_site(),
            panel,
            Some(gradient),
            SemanticRole::Group,
            |ui, _| build(ui),
        )
        .1
    }

    /// Declare a keyed panel and expose its identity to the child builder.
    /// For an existing string key, [Self::panel_with_ref] avoids copying it.
    pub fn panel_with<R>(
        &mut self,
        key: impl ToString,
        panel: Panel,
        build: impl FnOnce(&mut Ui<'_>, &WidgetId) -> R,
    ) -> (WidgetId, R) {
        self.panel_with_ref(&key.to_string(), panel, build)
    }

    /// Borrow the string key for [Self::panel_with] for the duration of this call.
    /// The ID and child identities are the same for equal key text.
    pub fn panel_with_ref<R>(
        &mut self,
        key: &str,
        panel: Panel,
        build: impl FnOnce(&mut Ui<'_>, &WidgetId) -> R,
    ) -> (WidgetId, R) {
        self.panel_node(key, panel, None, SemanticRole::Group, build)
    }

    /// Let this focusable control receive move samples during its own pointer
    /// capture. Ordinary click handlers and nested controls still keep focus
    /// and activation semantics; the caller decides when a drag starts.
    pub fn enable_pointer_drag(&mut self, response: &Response) {
        if response.enabled() && response.id.role().focusable() {
            self.build.drag_sources.insert(response.id.clone());
        }
    }

    /// A compound widget with real child controls, one semantic identity and
    /// an optional keyboard stop. The role determines focusability. A click on
    /// a nested interactive control belongs to that control alone.
    pub fn region<R>(
        &mut self,
        key: impl ToString,
        panel: Panel,
        role: SemanticRole,
        properties: SemanticProperties,
        build: impl FnOnce(&mut Ui<'_>, &Response) -> R,
    ) -> (Response, R) {
        self.region_ref(&key.to_string(), panel, role, properties, build)
    }

    /// Declare a [region](Self::region) using an existing string key.
    /// The key may be reused or dropped as soon as this call returns.
    pub fn region_ref<R>(
        &mut self,
        key: &str,
        panel: Panel,
        role: SemanticRole,
        properties: SemanticProperties,
        build: impl FnOnce(&mut Ui<'_>, &Response) -> R,
    ) -> (Response, R) {
        self.panel_node(key, panel, None, role, |ui, id| {
            ui.semantics(id, properties);
            let response = ui.response(id.clone());
            let result = build(ui, &response);
            (response, result)
        })
        .1
    }

    pub(crate) fn panel_node<R>(
        &mut self,
        key: &str,
        mut panel: Panel,
        gradient: Option<&Gradient>,
        role: SemanticRole,
        build: impl FnOnce(&mut Ui<'_>, &WidgetId) -> R,
    ) -> (WidgetId, R) {
        self.tree.region_with_ref(key, role, "", |tree, id| {
            if panel.style.clip_children
                && let Some(offset) = self.previous.offsets.get(id)
            {
                panel.style.scroll_offset = *offset;
            }
            self.build.nodes.insert(
                id.clone(),
                Node {
                    style: panel.style,
                    theme: self.theme,
                    enabled: self.enabled,
                    text: None,
                    visual: Visual::Panel {
                        blur: panel.blur,
                        fill: match (gradient, panel.gradient) {
                            (Some(fill), _) => PanelFill::Gradient(fill.clone()),
                            (None, Some((top, bottom))) => PanelFill::Vertical(top, bottom),
                            (None, None) => PanelFill::Solid(panel.background),
                        },
                        shadow: panel.shadow,
                        border: panel.border,
                        width: panel.border_width,
                        radius: panel.radius,
                    },
                },
            );
            build(
                &mut Ui {
                    cache: self.cache,
                    tree,
                    build: self.build,
                    previous: self.previous,
                    frame: self.frame,
                    theme: self.theme,
                    enabled: self.enabled,
                },
                id,
            )
        })
    }

    /// Arrange children horizontally with the current theme's gap.
    #[track_caller]
    pub fn row<R>(&mut self, build: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        self.panel(Panel::row().gap(self.theme.gap), build)
    }
    /// Arrange children vertically with the current theme's gap.
    #[track_caller]
    pub fn column<R>(&mut self, build: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        self.panel(Panel::column().gap(self.theme.gap), build)
    }
    /// Build a clipped, scrollable column with a fixed logical height.
    #[track_caller]
    pub fn scroll_area<R>(&mut self, height: f32, build: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        self.panel(
            Panel::column().scroll().height(height).gap(self.theme.gap),
            build,
        )
    }
    /// Flexible empty space between siblings.
    #[track_caller]
    pub fn spacer(&mut self) {
        self.panel(Panel::column().grow(), |_| {});
    }

    /// Draw a horizontal divider one logical pixel high in the theme's border color.
    #[track_caller]
    pub fn separator(&mut self) {
        let id = self
            .tree
            .leaf_ref(SemanticRole::Separator, &call_site(), "");
        self.install(
            &id,
            Style {
                height: Length::Px(1.0),
                shrink: 0.0,
                ..Default::default()
            },
            Visual::Separator(self.theme.colors.border),
            None,
        );
    }

    /// The painting callback runs after layout with the effective clip already
    /// applied. Move owned paint data into it. The callback lives for one frame.
    #[track_caller]
    pub fn canvas(
        &mut self,
        name: impl Into<String>,
        style: Style,
        interactive: bool,
        paint: impl Fn(&mut Painter<'_>, CanvasInfo) -> Result<(), PaintError> + 'static,
    ) -> Response {
        let role = if interactive {
            SemanticRole::InteractiveCanvas
        } else {
            SemanticRole::Canvas
        };
        let response = self.canvas_response(role, name);
        self.install(&response.id, style, Visual::Canvas(Box::new(paint)), None);
        response
    }

    #[track_caller]
    pub(crate) fn canvas_response(
        &mut self,
        role: SemanticRole,
        name: impl Into<String>,
    ) -> Response {
        let id = self.tree.leaf_ref(role, &call_site(), &name.into());
        self.response(id)
    }

    pub(crate) fn response(&mut self, id: WidgetId) -> Response {
        let state = self.previous.scene.state(&id).unwrap_or_default();
        let enabled = self.enabled
            && self
                .previous
                .scene
                .modal_root()
                .is_none_or(|_| self.previous.scene.input_allowed(&id));
        let input = self
            .build
            .input
            .remove(&id)
            .filter(|_| enabled)
            .unwrap_or_default();
        let changed = false;
        if !input.activations.is_empty() {
            self.request_repaint();
        }
        Response {
            rect: self.previous.layout.and_then(|l| l.bounds(&id)),
            truncated: self.previous.text.get(&id).is_some_and(|t| t.truncated),
            captured: enabled && self.previous.captured == Some(&id),
            id,
            input,
            enabled,
            hovered: enabled && state.hovered(),
            focused: enabled && state.focused(),
            pressed: enabled && state.pressed(),
            changed,
            submitted: false,
            input_rejected: false,
        }
    }
    pub(crate) fn interact(&mut self, role: SemanticRole, label: &str) -> Response {
        let id = self.tree.leaf_ref(role, "control", label);
        self.response(id)
    }
    pub(crate) fn semantics(&mut self, id: &WidgetId, properties: SemanticProperties) {
        self.tree.set_semantics(id, properties);
    }
    pub(crate) fn install(
        &mut self,
        id: &WidgetId,
        style: Style,
        visual: Visual,
        text: Option<Run>,
    ) {
        self.build.nodes.insert(
            id.clone(),
            Node {
                style,
                theme: self.theme,
                enabled: self.enabled,
                visual,
                text,
            },
        );
    }
}
