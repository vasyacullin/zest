use crate::{input::Action, text::lines, ui::Visual, *};
use std::{borrow::Cow, ops::RangeInclusive};
use zest_core::semantics::{
    SemanticProperties, SemanticRange, SemanticRole as Role, SemanticValue as Value,
};
use zest_paint::{PaintError, Painter};

/// The selection represented by a [checkbox](Ui::checkbox_state).
///
/// Use [Self::Mixed] for an aggregate whose children disagree. An
/// activation selects all children of a mixed or unchecked group.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CheckState {
    /// No items are selected.
    #[default]
    Unchecked,
    /// Some, but not all, items are selected.
    Mixed,
    /// Every item is selected.
    Checked,
}

impl CheckState {
    /// Summarize a selection without walking the collection.
    /// An empty collection is unchecked. Counts above `total` are clamped.
    pub const fn from_counts(selected: usize, total: usize) -> Self {
        if total == 0 || selected == 0 {
            Self::Unchecked
        } else if selected >= total {
            Self::Checked
        } else {
            Self::Mixed
        }
    }
}

impl From<bool> for CheckState {
    fn from(checked: bool) -> Self {
        if checked {
            Self::Checked
        } else {
            Self::Unchecked
        }
    }
}

fn control(height: f32, horizontal: f32) -> Style {
    Style {
        height: Length::Px(height),
        shrink: 0.0,
        padding: Edges {
            left: horizontal,
            right: horizontal,
            ..Default::default()
        },
        ..Default::default()
    }
}

/// A text label that wraps to the assigned width by default.
#[derive(Clone, Debug)]
#[must_use]
pub struct Label<T = String> {
    text: T,
    name: Option<String>,
    font: Option<Font>,
    color: Option<Color>,
    wrap: bool,
    single_line: bool,
    ellipsis: bool,
    heading: bool,
    grow: bool,
    align: Align,
}
impl Label {
    /// Display a UTF-8 string using the theme's body font and text color.
    pub fn new(text: impl Into<String>) -> Self {
        Self::with_text(text.into())
    }

    /// Borrow UTF-8 text until the label is added. The frame can outlive
    /// the string. All styling, wrapping and fitting options remain available.
    pub fn borrowed(text: &str) -> Label<&str> {
        Label::with_text(text)
    }
}

impl<T> Label<T> {
    fn with_text(text: T) -> Self {
        Self {
            text,
            name: None,
            font: None,
            color: None,
            wrap: true,
            single_line: false,
            ellipsis: false,
            heading: false,
            grow: false,
            align: Align::Start,
        }
    }
    /// Override the spoken/searchable name. An empty name is useful when the
    /// enclosing region already describes the same text.
    pub fn named(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
    /// Override the size and weight of the label's font.
    pub fn font(mut self, font: Font) -> Self {
        self.font = Some(font);
        self
    }
    /// Override the text color.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
    /// Use heading semantics and the theme's heading style.
    pub fn heading(mut self) -> Self {
        self.heading = true;
        self
    }
    /// Replace hard line breaks with spaces and disable soft wrapping.
    /// CRLF becomes a single space. Use [Self::no_wrap] to retain breaks.
    pub fn single_line(mut self) -> Self {
        self.single_line = true;
        self.no_wrap()
    }
    /// Fit a single line to the assigned width, replacing the hidden suffix
    /// with an ellipsis. Keeps the full accessible name and allows shrinking.
    pub fn ellipsize(mut self) -> Self {
        self.wrap = false;
        self.ellipsis = true;
        self
    }
    /// Preserve explicit newlines and disable soft wrapping, e.g. for source.
    pub fn no_wrap(mut self) -> Self {
        self.wrap = false;
        self
    }
    /// Share available space with other growing siblings.
    pub fn grow(mut self) -> Self {
        self.grow = true;
        self
    }
    /// Align the text horizontally inside the label.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }
}
impl<'a, T: Into<Cow<'a, str>>> Widget for Label<T> {
    fn ui(self, ui: &mut Ui<'_>) -> Response {
        let (role, font) = if self.heading {
            (Role::Heading, ui.theme.heading)
        } else {
            (Role::Label, ui.theme.body)
        };
        let mut string = self.text.into();
        if self.single_line {
            string = lines::single_line(string);
        }
        // Ellipsis alone keeps the original hard breaks in the accessible name.
        let response = ui.interact(role, self.name.as_deref().unwrap_or(&string));
        if self.ellipsis && !self.single_line {
            string = lines::single_line(string);
        }
        let mut text = ui.cache.run(string, self.font.unwrap_or(font));
        text.wrap = self.wrap;
        text.ellipsis = self.ellipsis;
        text.align = self.align;
        text.color = self.color.or(if self.heading {
            ui.theme.components.heading_text
        } else {
            ui.theme.components.label_text
        });
        let style = Style {
            grow: if self.grow { 1.0 } else { 0.0 },
            shrink: if self.grow || self.ellipsis { 1.0 } else { 0.0 },
            ..Default::default()
        };
        ui.install(&response.id, style, Visual::Label, Some(text));
        response
    }
}

/// Appearance and interaction role for a [Button].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonStyle {
    /// Standard action.
    #[default]
    Secondary,
    /// Emphasized action.
    Primary,
    /// Low-emphasis action, useful in toolbars.
    Quiet,
    /// Destructive action.
    Danger,
    /// An item with a selection state, controlled by [Button::selected].
    Selectable,
}

/// A stateless icon painter receiving a square and the current button ink.
pub type Icon =
    fn(&mut zest_paint::Painter<'_>, Rect<Logical>, Color) -> Result<(), zest_paint::PaintError>;

/// A clickable control with an optional icon, selected state and semantic name.
#[derive(Clone, Debug)]
#[must_use]
pub struct Button<T = String> {
    bg: Option<Color>,
    radius: Option<f32>,
    padding: Option<f32>,
    shadow: Option<zest_paint::Shadow>,
    transition: Option<u64>,
    icon: Option<Icon>,
    text: T,
    style: ButtonStyle,
    selected: bool,
    width: Option<f32>,
    height: Option<f32>,
    grow: bool,
    align: Align,
    semantics: SemanticProperties,
}
impl Button {
    /// Create a secondary button that owns its caption.
    pub fn new(text: impl Into<String>) -> Self {
        Self::with_text(text.into())
    }

    /// Borrow a caption until the button is added. Use this for repeated
    /// controls backed by application strings or string literals.
    pub fn borrowed(text: &str) -> Button<&str> {
        Button::with_text(text)
    }
}

impl<T> Button<T> {
    fn with_text(text: T) -> Self {
        Self {
            text,
            bg: None,
            radius: None,
            padding: None,
            shadow: None,
            transition: None,
            style: ButtonStyle::Secondary,
            icon: None,
            selected: false,
            width: None,
            height: None,
            grow: false,
            align: Align::Center,
            semantics: SemanticProperties::default(),
        }
    }
    /// Override the button background color.
    pub fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }
    /// Override the corner radius in logical pixels.
    pub fn rounded(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }
    /// Use the same logical padding on all four sides.
    pub fn padding(mut self, px: f32) -> Self {
        self.padding = Some(px);
        self
    }
    /// Paint a shadow outside the button without changing its hit area.
    pub fn shadow(mut self, shadow: zest_paint::Shadow) -> Self {
        self.shadow = Some(shadow);
        self
    }
    /// Set the state transition duration in milliseconds. A theme with
    /// motion disabled keeps the transition disabled.
    pub fn transition(mut self, ms: u64) -> Self {
        self.transition = Some(ms);
        self
    }
    /// Emphasize the main action using the primary style.
    pub fn primary(self) -> Self {
        self.style(ButtonStyle::Primary)
    }
    /// Paint a leading icon and align the caption to the start. Use
    /// [Self::named] to describe a button whose caption is empty.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self.align = Align::Start;
        self
    }
    /// Choose a button appearance from the current theme.
    pub fn style(mut self, style: ButtonStyle) -> Self {
        self.style = style;
        self
    }
    /// Show this button as a selectable item and expose its selection
    /// state to accessibility tools.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self.style = ButtonStyle::Selectable;
        self.align = Align::Start;
        self
    }
    /// Set horizontal alignment inside the button.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }
    /// Request a width in logical pixels.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
    /// Request a height in logical pixels.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }
    /// Use spare space in a flex container and allow the button to shrink.
    pub fn grow(mut self) -> Self {
        self.grow = true;
        self
    }
    /// Override the accessible name without changing the visible caption.
    pub fn named(mut self, name: impl Into<String>) -> Self {
        self.semantics = self.semantics.named(name);
        self
    }
    /// Assign a stable identifier for semantic queries in tests.
    pub fn test_id(mut self, id: impl Into<String>) -> Self {
        self.semantics = self.semantics.test_id(id);
        self
    }
    /// Provide additional accessible help for this action.
    pub fn description(mut self, hint: impl Into<String>) -> Self {
        self.semantics = self.semantics.described(hint);
        self
    }
}
impl<'a, T: Into<Cow<'a, str>>> Widget for Button<T> {
    fn ui(self, ui: &mut Ui<'_>) -> Response {
        let selectable = self.style == ButtonStyle::Selectable;
        let role = if selectable {
            Role::Selectable
        } else {
            Role::Button
        };
        let caption = self.text.into();
        let response = ui.interact(role, &caption);
        let mut properties = self.semantics;
        if selectable {
            properties = properties.value(Value::Selected(self.selected));
        }
        ui.semantics(&response.id, properties);
        let mut theme = ui.theme;
        let c = theme.components;
        theme.components.button_background = self.bg.or(c.button_background);
        theme.radius = self.radius.or(c.button_radius).unwrap_or(theme.radius);
        if let Some(ms) = self.transition
            && !theme.transition.is_zero()
        {
            theme.transition = std::time::Duration::from_millis(ms);
        }
        let mut style = control(
            self.height.unwrap_or(theme.control_height),
            if theme.is_macos() { 10. } else { 14. },
        );
        if let Some(pad) = self.padding.or(c.button_padding) {
            style.padding = Edges::all(pad);
            if self.height.is_none() {
                style.height =
                    Length::Px(theme.control_height.max(theme.body.size * 1.4 + 2. * pad));
            }
        }
        if let Some(width) = self.width {
            style.width = Length::Px(width);
        }
        if self.grow {
            style.grow = 1.0;
            style.shrink = 1.0;
        }
        let icon_only = self.icon.is_some() && caption.is_empty();
        if icon_only {
            if self.width.is_none() && !self.grow {
                style.width = style.height;
            }
            style.padding = Edges::all(0.0);
        } else if self.icon.is_some() {
            style.padding.left = if theme.is_macos() { 34. } else { 42. };
        }
        let weight = if theme.is_macos() {
            if self.style == ButtonStyle::Primary || self.selected {
                550
            } else {
                400
            }
        } else if selectable {
            550
        } else {
            620
        };
        let font = Font::new(ui.theme.body.size, weight);
        let mut text = ui.cache.run(caption, font);
        text.align = self.align;
        ui.install(
            &response.id,
            style,
            Visual::Button(self.style, self.selected, self.icon, self.shadow),
            (!icon_only).then_some(text),
        );
        ui.build.nodes.get_mut(&response.id).unwrap().theme = theme;
        response
    }
}

/// The same track and value used for input are available to a custom painter.
#[derive(Clone, Copy, Debug)]
pub struct SliderInfo {
    /// Canvas bounds, clip, input state and style for this slider.
    pub canvas: CanvasInfo,
    /// Current value in the slider's application units.
    pub value: f32,
    /// Normalized position between zero and one, or zero for a constant range.
    pub fraction: f32,
}

impl SliderInfo {
    /// Center a track of the requested height on the slider's input axis.
    pub fn track(&self, height: f64) -> Rect<Logical> {
        let b = self.canvas.bounds;
        let (x, width) = slider_track(b);
        Rect::from_xywh(
            x,
            b.origin.y + (b.size.height - height) * 0.5,
            width,
            height,
        )
    }
    /// Center of the thumb in logical coordinates along the input track.
    pub fn thumb(&self) -> Point<Logical> {
        let axis = self.track(0.);
        Point::new(
            axis.origin.x + axis.size.width * f64::from(self.fraction),
            axis.origin.y,
        )
    }
}

pub(crate) type SliderPaint = dyn Fn(&mut Painter<'_>, SliderInfo) -> Result<(), PaintError>;

/// A scalar control. Press or drag anywhere on the track. Arrow keys step,
/// Page Up/Down take ten steps and Home/End select exact endpoints.
#[must_use]
pub struct Slider<'a> {
    value: &'a mut f32,
    range: RangeInclusive<f32>,
    step: Option<f32>,
    name: String,
    width: Option<f32>,
    paint: Option<Box<SliderPaint>>,
}
impl<'a> Slider<'a> {
    /// Bind a finite value to an inclusive range with finite, ordered endpoints.
    /// Equal endpoints produce a constant slider.
    pub fn new(value: &'a mut f32, range: RangeInclusive<f32>) -> Self {
        Self {
            value,
            range,
            step: None,
            name: String::new(),
            width: None,
            paint: None,
        }
    }
    /// Replace the track and thumb drawing. Input, focus ring, keyboard
    /// stepping, accessibility actions and clipping stay built in.
    pub fn paint(
        mut self,
        draw: impl Fn(&mut Painter<'_>, SliderInfo) -> Result<(), PaintError> + 'static,
    ) -> Self {
        self.paint = Some(Box::new(draw));
        self
    }
    /// Set a finite positive increment for dragging and keyboard navigation.
    /// Interior values snap to steps measured from the lower endpoint.
    pub fn step(mut self, step: f32) -> Self {
        self.step = Some(step);
        self
    }
    /// Set the accessible name independently of the numeric value.
    pub fn named(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }
    /// Set the control width in logical pixels.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

pub(crate) fn slider_track(rect: Rect<Logical>) -> (f64, f64) {
    let inset = 10.0_f64.min(rect.size.width / 2.0);
    (
        rect.origin.x + inset,
        (rect.size.width - 2.0 * inset).max(0.0),
    )
}

impl Widget for Slider<'_> {
    fn ui(self, ui: &mut Ui<'_>) -> Response {
        let mut response = ui.interact(Role::Slider, &self.name);
        let (lo, hi) = self.range.into_inner();
        if !lo.is_finite()
            || !hi.is_finite()
            || lo > hi
            || !self.value.is_finite()
            || self.step.is_some_and(|s| s <= 0.0 || !s.is_finite())
        {
            ui.build.error = Some(UiError::InvalidWidget(
                response.id.clone(),
                "slider range, value or step",
            ));
            return response;
        }
        let (lo, hi) = (f64::from(lo), f64::from(hi));
        let span = hi - lo;
        let step = self.step.map(f64::from).unwrap_or(span / 100.0);
        let mut value = f64::from(*self.value).clamp(lo, hi);
        for action in &response.input.actions {
            let next = match action {
                Action::Press(p, ..) | Action::Drag(p) | Action::Release(p) => {
                    let Some(rect) = response.rect else { continue };
                    let (x, width) = slider_track(rect);
                    if width == 0.0 {
                        continue;
                    }
                    lo + span * ((p.x - x) / width).clamp(0.0, 1.0)
                }
                Action::Key(key, _) => match key {
                    Key::Left | Key::Down => value - step,
                    Key::Right | Key::Up => value + step,
                    Key::PageUp => value + step * 10.0,
                    Key::PageDown => value - step * 10.0,
                    Key::Home => lo,
                    Key::End => hi,
                    _ => continue,
                },
                Action::SetValue(v) => *v,
                _ => continue,
            };
            value = if self.step.is_some() && next > lo && next < hi {
                (lo + ((next - lo) / step).round() * step).clamp(lo, hi)
            } else {
                next.clamp(lo, hi)
            };
        }
        if response.enabled() && value as f32 != *self.value {
            *self.value = value as f32;
            response.mark_changed();
            ui.request_repaint();
        }
        let range = SemanticRange::new(lo, hi, value).expect("finite clamped range");
        ui.semantics(
            &response.id,
            SemanticProperties::default().value(Value::Range(range)),
        );
        let fraction = if span == 0.0 {
            0.0
        } else {
            ((value - lo) / span) as f32
        };
        let mut style = control(ui.theme.control_height, 0.0);
        style.intrinsic_size = Size::new(160.0, 0.0);
        if let Some(width) = self.width {
            style.width = Length::Px(width);
        }
        ui.install(
            &response.id,
            style,
            Visual::Slider {
                fraction,
                value: value as f32,
                paint: self.paint,
            },
            None,
        );
        response
    }
}

/// Read-only progress indicator exposing its fraction to accessibility tools.
#[derive(Clone, Debug)]
#[must_use]
pub struct ProgressBar {
    fraction: f32,
    height: f32,
    name: String,
}
impl ProgressBar {
    /// Display a finite fraction clamped to the interval from zero to one.
    pub fn new(fraction: f32) -> Self {
        Self {
            fraction,
            height: 8.0,
            name: String::new(),
        }
    }
    /// Set the bar height in logical pixels. The default is eight.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
    /// Set an accessible name describing the operation being tracked.
    pub fn named(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }
}
impl Widget for ProgressBar {
    fn ui(self, ui: &mut Ui<'_>) -> Response {
        let response = ui.interact(Role::ProgressBar, &self.name);
        if !self.fraction.is_finite() {
            ui.build.error = Some(UiError::InvalidWidget(
                response.id.clone(),
                "nonfinite progress",
            ));
            return response;
        }
        let fraction = self.fraction.clamp(0.0, 1.0);
        let range = SemanticRange::new(0.0, 1.0, f64::from(fraction)).unwrap();
        ui.semantics(
            &response.id,
            SemanticProperties::default().value(Value::Range(range)),
        );
        let mut style = control(self.height, 0.0);
        style.intrinsic_size = Size::new(120.0, 0.0);
        ui.install(&response.id, style, Visual::Progress(fraction), None);
        response
    }
}

impl Ui<'_> {
    /// Display text using the body font and wrap it to the available width.
    #[track_caller]
    pub fn label(&mut self, text: impl Into<String>) -> Response {
        self.add(Label::new(text))
    }

    /// Display a [borrowed label](Label::borrowed) with the same ID as
    /// [Self::label] at the same source location.
    #[track_caller]
    pub fn label_ref(&mut self, text: &str) -> Response {
        self.add(Label::borrowed(text))
    }
    /// Display a heading using the current heading style and semantic role.
    #[track_caller]
    pub fn heading(&mut self, text: impl Into<String>) -> Response {
        self.add(Label::new(text).heading())
    }
    /// Display muted text using the theme's caption font.
    #[track_caller]
    pub fn caption(&mut self, text: impl Into<String>) -> Response {
        self.add(
            Label::new(text)
                .font(self.theme.caption)
                .color(self.theme.colors.muted),
        )
    }
    /// Add a secondary button with the supplied caption.
    #[track_caller]
    pub fn button(&mut self, text: impl Into<String>) -> Response {
        self.add(Button::new(text))
    }

    /// Add a [button with a borrowed caption](Button::borrowed). The text
    /// can be modified again as soon as this method returns.
    #[track_caller]
    pub fn button_ref(&mut self, text: &str) -> Response {
        self.add(Button::borrowed(text))
    }
    /// Add an emphasized button for the main action.
    #[track_caller]
    pub fn primary_button(&mut self, text: impl Into<String>) -> Response {
        self.add(Button::new(text).primary())
    }
    /// Display a selectable item. Update application selection on [Response::clicked].
    #[track_caller]
    pub fn selectable(&mut self, selected: bool, text: impl Into<String>) -> Response {
        self.add(Button::new(text).selected(selected))
    }
    /// Edit a finite value within the given inclusive range using [Slider].
    #[track_caller]
    pub fn slider(&mut self, value: &mut f32, range: RangeInclusive<f32>) -> Response {
        self.add(Slider::new(value, range))
    }
    /// Display a [ProgressBar] with the default height.
    #[track_caller]
    pub fn progress(&mut self, fraction: f32) -> Response {
        self.add(ProgressBar::new(fraction))
    }
    /// Toggle a boolean using a labeled checkbox. For a partial selection,
    /// use [Self::checkbox_state].
    #[track_caller]
    pub fn checkbox(&mut self, checked: &mut bool, text: impl Into<String>) -> Response {
        self.toggle(Role::Checkbox, checked, text.into())
    }
    /// Show a checkbox that can also represent a partial selection.
    ///
    /// Activating a mixed checkbox checks it. Further activations alternate
    /// between unchecked and checked. [Response::changed] reports a change
    /// to the final value. The caption can be borrowed for this call alone.
    ///
    /// ```
    /// use zest_widgets::prelude::*;
    /// fn select_all(ui: &mut Ui<'_>, rows: &mut [bool]) {
    ///     let selected = rows.iter().filter(|&&on| on).count();
    ///     let mut state = CheckState::from_counts(selected, rows.len());
    ///     let response = ui.enabled(!rows.is_empty(), |ui| {
    ///         ui.checkbox_state(&mut state, "Select all")
    ///     });
    ///     if response.changed() {
    ///         rows.fill(state == CheckState::Checked);
    ///     }
    /// }
    /// ```
    #[track_caller]
    pub fn checkbox_state<'a>(
        &mut self,
        state: &mut CheckState,
        text: impl Into<Cow<'a, str>>,
    ) -> Response {
        self.toggle_state(Role::Checkbox, state, text.into())
    }
    /// Toggle a boolean using a labeled switch.
    #[track_caller]
    pub fn switch(&mut self, checked: &mut bool, text: impl Into<String>) -> Response {
        self.toggle(Role::Switch, checked, text.into())
    }
    /// Select `choice` on activation. Bind related options to the same `current` value.
    #[track_caller]
    pub fn radio<T: PartialEq>(
        &mut self,
        current: &mut T,
        choice: T,
        text: impl Into<String>,
    ) -> Response {
        let mut active = *current == choice;
        let response = self.toggle(Role::Radio, &mut active, text.into());
        if response.changed() {
            *current = choice;
        }
        response
    }
    /// Toggle an expansion flag and expose its state to accessibility tools.
    #[track_caller]
    pub fn disclosure(&mut self, expanded: &mut bool, text: impl Into<String>) -> Response {
        self.toggle(Role::Disclosure, expanded, text.into())
    }
    /// Build an indented body only when the disclosure is expanded.
    /// Return its result, or `None` when collapsed.
    #[track_caller]
    pub fn collapsing<R>(
        &mut self,
        expanded: &mut bool,
        title: impl Into<String>,
        body: impl FnOnce(&mut Ui<'_>) -> R,
    ) -> Option<R> {
        self.push_id_ref(&crate::ui::call_site(), |ui| {
            ui.disclosure(expanded, title);
            (*expanded).then(|| {
                ui.panel(
                    Panel::column().gap(ui.theme.gap).edges(Edges {
                        left: 24.0,
                        ..Default::default()
                    }),
                    body,
                )
            })
        })
    }
    #[track_caller]
    fn toggle(&mut self, role: Role, value: &mut bool, text: String) -> Response {
        let mut state = CheckState::from(*value);
        let response = self.toggle_state(role, &mut state, Cow::Owned(text));
        *value = state == CheckState::Checked;
        response
    }
    #[track_caller]
    fn toggle_state(&mut self, role: Role, value: &mut CheckState, text: Cow<'_, str>) -> Response {
        self.push_id_ref(&crate::ui::call_site(), |ui| {
            let mut response = ui.interact(role, &text);
            let before = *value;
            if response.clicked() {
                let odd = response.activations().len() % 2 == 1;
                let checked = (before == CheckState::Checked) ^ odd;
                *value = CheckState::from(role == Role::Radio || checked);
            }
            if before != *value {
                response.mark_changed();
            }
            let state = match *value {
                CheckState::Mixed => Value::Mixed,
                v if role == Role::Disclosure => Value::Expanded(v == CheckState::Checked),
                v => Value::Checked(v == CheckState::Checked),
            };
            ui.semantics(&response.id, SemanticProperties::default().value(state));
            let mut style = control(ui.theme.control_height, 4.0);
            if ui.theme.is_macos() {
                if role == Role::Switch {
                    style.padding.left = 0.;
                    style.padding.right = 42.;
                } else {
                    style.padding.left = 24.;
                }
            } else {
                style.padding.left = if role == Role::Switch { 54.0 } else { 32.0 };
            }
            let text = ui.cache.run(text, ui.theme.body);
            ui.install(&response.id, style, Visual::Toggle(*value), Some(text));
            response
        })
    }
}
