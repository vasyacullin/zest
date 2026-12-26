//! Application-owned color stops with one keyboard and accessibility focus.
use crate::{input::Action, prelude::*, ui::Visual};
use zest_core::semantics::SemanticRange;

#[derive(Clone, Copy, Debug)]
struct Drag {
    x: f64,
    offset: f32,
    started: bool,
}

/// An interactive color ramp. Use `ui.add(&mut editor)` to select, insert,
/// move and remove stops. Pair it with a [ColorPicker] to edit the active
/// color. [Response::changed] only reports changes to the gradient.
///
/// Tap a marker to select it. Drag it or tap empty space to move it. Shift
/// click inserts a sampled stop. Page Up/Down select the previous/next stop,
/// arrows move by 1% (Shift for 10%), Home/End go to the edges. Enter inserts
/// in the widest gap and Delete removes the selection down to two stops.
#[derive(Clone, Debug)]
pub struct GradientEditor {
    name: String,
    gradient: Gradient,
    selected: usize,
    drag: Option<Drag>,
}

impl GradientEditor {
    /// Validate the gradient and select its first stop. Invalid ramps return a paint error.
    pub fn new(name: impl Into<String>, gradient: Gradient) -> Result<Self, PaintError> {
        gradient.validate()?;
        Ok(Self {
            name: name.into(),
            gradient,
            selected: 0,
            drag: None,
        })
    }

    /// Borrow the current gradient with any edits applied.
    pub fn gradient(&self) -> &Gradient {
        &self.gradient
    }

    /// Preserve the selected index if possible. Invalid replacements leave
    /// the existing selection and ramp untouched.
    pub fn set_gradient(&mut self, gradient: Gradient) -> Result<(), PaintError> {
        gradient.validate()?;
        self.selected = self.selected.min(gradient.stops().len() - 1);
        self.gradient = gradient;
        self.drag = None;
        Ok(())
    }

    /// Zero-based index of the active stop.
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// Returns true if the selection moved to another existing stop.
    pub fn select(&mut self, index: usize) -> bool {
        if index == self.selected || index >= self.gradient.stops().len() {
            return false;
        }
        self.selected = index;
        self.drag = None;
        true
    }

    /// Copy the active stop, including its offset and linear RGBA color.
    pub fn selected_stop(&self) -> GradientStop {
        self.gradient.stops()[self.selected]
    }

    /// Convert the active stop to straight-alpha sRGB bytes for a [ColorPicker].
    pub fn selected_color(&self) -> Color {
        Color::from_linear(self.selected_stop().color).expect("validated gradient color")
    }

    /// Assign a new sRGB color to the active stop. Returns whether its linear color changed.
    pub fn set_selected_color(&mut self, color: Color) -> bool {
        let linear = color.linear();
        if self.selected_stop().color == linear {
            return false;
        }
        self.gradient.stops_mut()[self.selected].color = linear;
        true
    }

    /// Clamp a finite position to 0..=1 and follow the same color when it
    /// crosses another stop. Equal positions keep their relative order.
    pub fn set_selected_offset(&mut self, offset: f32) -> bool {
        if !offset.is_finite() {
            return false;
        }
        let offset = offset.clamp(0., 1.);
        if offset == self.selected_stop().offset {
            return false;
        }
        let stops = self.gradient.stops_mut();
        let i = &mut self.selected;
        stops[*i].offset = offset;
        while *i > 0 && stops[*i - 1].offset > offset {
            stops.swap(*i, *i - 1);
            *i -= 1;
        }
        while *i + 1 < stops.len() && stops[*i + 1].offset < offset {
            stops.swap(*i, *i + 1);
            *i += 1;
        }
        true
    }

    fn nudge(&mut self, percent: f32) {
        let current = self.selected_stop().offset;
        let whole = (current * 100.).round();
        // Keep whole percentage steps exact so landing on another stop
        // creates a hard edge. Preserve fractional positions from drags.
        let next = if whole / 100. == current {
            (whole + percent) / 100.
        } else {
            current + percent / 100.
        };
        self.set_selected_offset(next);
    }

    fn ramp(&self) -> Gradient {
        let mut ramp = self.gradient.clone();
        ramp.kind = GradientKind::Linear {
            start: [0., 0.],
            end: [1., 0.],
        };
        ramp.spread = GradientSpread::Pad;
        ramp
    }

    fn replace_stops(&mut self, stops: Vec<GradientStop>) {
        self.gradient = Gradient::new(self.gradient.kind, stops).spread(self.gradient.spread);
        self.drag = None;
    }

    /// Insert a sample without quantizing its color to sRGB bytes.
    pub fn insert_stop(&mut self, offset: f32) -> bool {
        if !(0.0..=1.0).contains(&offset) {
            return false;
        }
        let color = self.ramp().sample(offset).expect("validated ramp");
        let mut stops = self.gradient.stops().to_vec();
        self.selected = stops.partition_point(|s| s.offset <= offset);
        stops.insert(self.selected, GradientStop::new(offset, color));
        self.replace_stops(stops);
        true
    }

    /// Insert and select a stop in the widest remaining gap.
    pub fn add_stop(&mut self) {
        let (mut previous, mut width, mut center) = (0., 0., 0.);
        for end in self.gradient.stops().iter().map(|s| s.offset).chain([1.]) {
            if end - previous > width {
                width = end - previous;
                center = previous + width * 0.5;
            }
            previous = end;
        }
        self.insert_stop(center);
    }

    /// Keep at least two stops so the result always remains paintable.
    pub fn remove_selected(&mut self) -> bool {
        if self.gradient.stops().len() <= 2 {
            return false;
        }
        let mut stops = self.gradient.stops().to_vec();
        stops.remove(self.selected);
        self.selected = self.selected.min(stops.len() - 1);
        self.replace_stops(stops);
        true
    }

    fn press(&mut self, x: f64, width: f64, insert: bool) {
        let offset = (x / width).clamp(0., 1.) as f32;
        let distances = self
            .gradient
            .stops()
            .iter()
            .enumerate()
            .map(|(i, s)| (i, (f64::from(s.offset) * width - x).abs()));
        if insert {
            self.insert_stop(offset);
        } else if let Some((i, _)) = distances.filter(|(_, d)| *d <= 14.).min_by(|a, b| {
            a.1.total_cmp(&b.1)
                .then_with(|| (a.0 != self.selected).cmp(&(b.0 != self.selected)))
        }) {
            self.select(i);
        } else {
            self.set_selected_offset(offset);
        }
        // Retain the grab offset. Selecting a handle by its edge must not
        // move it when the pointer is released without a drag.
        self.drag = Some(Drag {
            x,
            offset: self.selected_stop().offset,
            started: false,
        });
    }

    fn edit(&mut self, response: &Response) {
        let track = response.rect.map(track).filter(|b| !b.is_empty());
        for action in &response.input.actions {
            match *action {
                Action::Press(p, mods, _) => {
                    if let Some(b) = track {
                        self.press(p.x - b.origin.x, b.size.width, mods.shift);
                    }
                }
                Action::Drag(p) | Action::Release(p) => {
                    if let (Some(b), Some(drag)) = (track, &mut self.drag) {
                        let dx = p.x - b.origin.x - drag.x;
                        drag.started |= dx.abs() >= 2.;
                        if drag.started {
                            let next = drag.offset + (dx / b.size.width) as f32;
                            self.set_selected_offset(next);
                        }
                    }
                    if matches!(action, Action::Release(_)) {
                        self.drag = None;
                    }
                }
                Action::SetValue(value) => {
                    self.set_selected_offset((value / 100.).clamp(0., 1.) as f32);
                }
                Action::Key(key, mods) if !mods.command && !mods.alt => {
                    let step = if mods.shift { 10. } else { 1. };
                    match key {
                        Key::Left | Key::Down => self.nudge(-step),
                        Key::Right | Key::Up => self.nudge(step),
                        Key::Home => {
                            self.set_selected_offset(0.);
                        }
                        Key::End => {
                            self.set_selected_offset(1.);
                        }
                        Key::PageUp => {
                            self.select(self.selected.saturating_sub(1));
                        }
                        Key::PageDown => {
                            self.select(self.selected + 1);
                        }
                        Key::Enter => self.add_stop(),
                        Key::Delete | Key::Backspace => {
                            self.remove_selected();
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        if !response.captured() {
            self.drag = None;
        }
    }
}

impl Widget for &mut GradientEditor {
    fn ui(self, ui: &mut Ui<'_>) -> Response {
        let mut response = ui.interact(SemanticRole::Slider, &self.name);
        let selected = self.selected;
        if !response.input.actions.is_empty() {
            let before = self.gradient.clone();
            self.edit(&response);
            if self.gradient != before {
                response.mark_changed();
            }
            if response.changed() || self.selected != selected {
                ui.request_repaint();
            }
        } else if !response.captured() {
            self.drag = None;
        }
        let selected = self.selected;
        let value = f64::from(self.selected_stop().offset) * 100.;
        ui.semantics(&response.id, SemanticProperties::default()
            .value(SemanticValue::Range(SemanticRange::new(0., 100., value).unwrap()))
            .described(format!(
                "Stop {} of {}, {}. Page Up or Page Down selects a stop. Arrows change its position. Enter adds and Delete removes.",
                selected + 1, self.gradient.stops().len(), self.selected_color().to_hex()
            )));
        let ramp = self.ramp();
        ui.install(
            &response.id,
            Style {
                height: Length::Px(48.),
                intrinsic_size: Size::new(160., 0.),
                shrink: 0.,
                ..Style::default()
            },
            Visual::Canvas(Box::new(move |p, info| draw(p, info, &ramp, selected))),
            None,
        );
        response
    }
}

fn track(bounds: Rect<Logical>) -> Rect<Logical> {
    Rect::from_xywh(
        bounds.origin.x + 16.,
        bounds.origin.y + 8.,
        bounds.size.width - 32.,
        32.,
    )
}

fn draw(
    p: &mut Painter<'_>,
    info: CanvasInfo,
    ramp: &Gradient,
    selected: usize,
) -> Result<(), PaintError> {
    let b = track(info.bounds);
    if b.is_empty() {
        return Ok(());
    }
    let radius = info.theme.radius.min(8.);
    p.with_rounded_clip(b, radius, |p| {
        if ramp.stops().iter().any(|s| s.color[3] < 1.) {
            crate::color_picker::checker(p, b)?;
        }
        p.fill_gradient(b, 0., ramp)
    })?;
    p.rounded_rect(
        RoundedRect::new(b, radius, [0.; 4]).border(1., info.theme.colors.text.alpha(72).linear()),
    )?;
    let stops = ramp.stops();
    // Paint the active marker last so it remains visible at a hard edge.
    for i in (0..stops.len())
        .filter(|i| *i != selected)
        .chain([selected])
    {
        let stop = stops[i];
        let point = Point::new(
            b.origin.x + f64::from(stop.offset) * b.size.width,
            b.origin.y + b.size.height * 0.5,
        );
        let r = if i == selected {
            if info.state.pressed() { 14. } else { 13. }
        } else {
            8.
        };
        p.circle(point, r, Color::BLACK.linear())?;
        p.circle(point, r - 1.5, Color::WHITE.linear())?;
        p.circle(point, r - 4., stop.color)?;
    }
    if !info.state.enabled() {
        p.quad(Quad {
            bounds: info.bounds,
            color: info.theme.colors.surface.alpha(160).linear(),
        })?;
    }
    Ok(())
}
