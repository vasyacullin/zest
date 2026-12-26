//! A persistent HSV editor. Its latent hue and partially typed hex input
//! belong to the application, so hiding a panel doesn't discard either.
use crate::{input::Action, prelude::*, ui::Visual};
mod draw;
pub(crate) use draw::checker;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Hsv {
    hue: f32,
    saturation: f32,
    value: f32,
}

impl Hsv {
    fn set(&mut self, color: Color) {
        let [r, g, b, _] = color.0.map(|byte| f32::from(byte) / 255.);
        self.value = r.max(g).max(b);
        let delta = self.value - r.min(g).min(b);
        // Black has no defined saturation. Gray has no defined hue. Retain
        // both coordinates so dragging out of black or gray is reversible.
        if self.value > 0. {
            self.saturation = delta / self.value;
        }
        if delta > 0. {
            let sector = if r == self.value {
                (g - b) / delta
            } else if g == self.value {
                2. + (b - r) / delta
            } else {
                4. + (r - g) / delta
            };
            self.hue = 60. * sector.rem_euclid(6.);
        }
    }

    fn color(self, alpha: u8) -> Color {
        let channel = |phase: f32| {
            let k = (self.hue / 60. + phase).rem_euclid(6.);
            let scale = k.min(4. - k).clamp(0., 1.);
            (255. * self.value * (1. - self.saturation * scale)).round() as u8
        };
        Color([channel(5.), channel(3.), channel(1.), alpha])
    }

    fn pure(hue: f32) -> Color {
        Self {
            hue,
            saturation: 1.,
            value: 1.,
        }
        .color(255)
    }

    fn edit(&mut self, field: &Response) {
        for action in &field.input.actions {
            match action {
                Action::Press(p, ..) | Action::Drag(p) | Action::Release(p) => {
                    let Some(b) = field.rect.map(draw::field_rect).filter(|r| !r.is_empty()) else {
                        continue;
                    };
                    self.saturation = ((p.x - b.origin.x) / b.size.width) as f32;
                    self.value = 1. - ((p.y - b.origin.y) / b.size.height) as f32;
                }
                Action::Key(key, mods) => {
                    let step = if mods.shift { 0.1 } else { 0.01 };
                    match key {
                        Key::Left => self.saturation -= step,
                        Key::Right => self.saturation += step,
                        Key::Up => self.value += step,
                        Key::Down => self.value -= step,
                        Key::Home => self.saturation = 0.,
                        Key::End => self.saturation = 1.,
                        Key::PageUp => self.value = 1.,
                        Key::PageDown => self.value = 0.,
                        _ => continue,
                    }
                }
                _ => continue,
            }
            self.saturation = self.saturation.clamp(0., 1.);
            self.value = self.value.clamp(0., 1.);
        }
    }
}

/// Bind with `ui.add(&mut picker)`. The response changes only when the
/// resulting sRGB color changes. The picker preserves hue on gray, offers
/// keyboard control and accepts hex text with an optional leading #.
#[derive(Clone, Debug)]
pub struct ColorPicker {
    name: String,
    color: Color,
    hsv: Hsv,
    hex: TextBuffer,
    alpha: bool,
    valid: bool,
}

impl ColorPicker {
    /// Create a named picker initialized to the supplied color, with opacity controls enabled.
    pub fn new(name: impl Into<String>, color: Color) -> Self {
        let mut hsv = Hsv::default();
        hsv.set(color);
        Self {
            name: name.into(),
            color,
            hsv,
            hex: TextBuffer::new(color.to_hex()),
            alpha: true,
            valid: true,
        }
    }

    /// Hide opacity controls and accept only six-digit hex colors.
    #[must_use]
    pub fn opaque(mut self) -> Self {
        self.alpha = false;
        self.set_color(self.color);
        self
    }

    /// Last complete color, including when the user is partway through an edit.
    pub fn color(&self) -> Color {
        self.color
    }

    /// Replace the current color and discard any unfinished hex input.
    pub fn set_color(&mut self, color: Color) {
        self.color = if self.alpha { color } else { color.alpha(255) };
        self.hsv.set(self.color);
        self.sync_hex();
    }

    /// An application may choose to disable its Apply button while false.
    pub fn has_valid_input(&self) -> bool {
        self.valid
    }

    fn sync_hex(&mut self) {
        self.hex = TextBuffer::new(self.color.to_hex());
        self.valid = true;
    }

    fn parse_hex(&self) -> Option<Color> {
        let text = self.hex.text();
        let digits = text.strip_prefix('#').unwrap_or(text);
        if digits.len() != 6 && (!self.alpha || digits.len() != 8) {
            return None;
        }
        Color::from_hex(&format!("#{digits}"))
    }

    fn edit(&mut self, ui: &mut Ui<'_>) -> Response {
        let initial = self.hsv;
        let field = ui.interact(
            SemanticRole::InteractiveCanvas,
            &format!("{} saturation and value", self.name),
        );
        if field.hovered() || field.captured() {
            ui.set_cursor(Cursor::Crosshair);
        }
        self.hsv.edit(&field);
        ui.add(
            Slider::new(&mut self.hsv.hue, 0.0..=360.0)
                .step(1.)
                .named(format!("{} hue", self.name))
                .paint(draw::hue),
        );

        let color = self.hsv.color(255);
        let mut alpha = f32::from(self.color.0[3]);
        if self.alpha {
            ui.add(
                Slider::new(&mut alpha, 0.0..=255.)
                    .step(1.)
                    .named(format!("{} opacity", self.name))
                    .paint(move |p, info| draw::opacity(p, info, color)),
            );
        }
        if self.hsv != initial || alpha as u8 != self.color.0[3] {
            self.color = color.alpha(alpha as u8);
            self.sync_hex();
            ui.request_repaint();
        }
        let editor = ui.panel(Panel::row().gap(8.), |ui| {
            let edit = ui.add(
                TextEdit::new(&mut self.hex)
                    .named(format!("{} hex", self.name))
                    .byte_limit(if self.alpha { 9 } else { 7 })
                    .grow(),
            );
            if edit.changed() {
                let parsed = self.parse_hex();
                self.valid = parsed.is_some();
                if let Some(color) = parsed {
                    self.color = color;
                    self.hsv.set(color);
                }
                ui.request_repaint();
            }
            if edit.submitted() && self.valid {
                self.sync_hex();
                ui.request_repaint();
            }
            let color = self.color;
            let size = ui.theme().control_height;
            ui.canvas(
                "",
                Style {
                    width: Length::Px(size),
                    height: Length::Px(size),
                    shrink: 0.,
                    ..Style::default()
                },
                false,
                move |p, info| draw::preview(p, info, color),
            );
            let copy = ui.add(Button::new("Copy").named(format!("Copy {} hex", self.name)));
            ui.tooltip(&copy, color.to_hex());
            if copy.clicked() {
                ui.copy_text(color.to_hex());
            }
            edit
        });
        if !self.valid {
            let message = if self.alpha {
                "Use #RRGGBB or #RRGGBBAA"
            } else {
                "Use #RRGGBB"
            };
            ui.add(
                Label::new(message)
                    .color(ui.theme().colors.danger)
                    .font(ui.theme().caption),
            );
        }

        let hsv = self.hsv;
        ui.semantics(
            &field.id,
            SemanticProperties::default()
                .value(SemanticValue::Text(format!(
                    "{:.0}% saturation, {:.0}% value",
                    hsv.saturation * 100.,
                    hsv.value * 100.
                )))
                .described("Left and Right adjust saturation. Up and Down adjust value."),
        );
        ui.install(
            &field.id,
            Style {
                height: Length::Px(154.),
                shrink: 0.,
                ..Style::default()
            },
            Visual::Canvas(Box::new(move |p, info| draw::field(p, info, hsv))),
            None,
        );
        editor
    }
}

impl Widget for &mut ColorPicker {
    fn ui(self, ui: &mut Ui<'_>) -> Response {
        let before = self.color;
        let (mut response, editor) = ui.region_ref(
            "picker",
            Panel::column().gap(3.),
            SemanticRole::Group,
            SemanticProperties::default(),
            |ui, _| self.edit(ui),
        );
        ui.semantics(
            &response.id,
            SemanticProperties::default()
                .named(&self.name)
                .value(SemanticValue::Text(self.color.to_hex())),
        );
        response.submitted = editor.submitted() && self.valid;
        response.input_rejected = editor.input_rejected();
        if self.color != before {
            response.mark_changed();
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_colors_across_every_hue_sector() {
        let mut hsv = Hsv::default();
        for r in (0..=255).step_by(15) {
            for g in (0..=255).step_by(15) {
                for b in (0..=255).step_by(15) {
                    let color = Color([r, g, b, r.wrapping_add(b)]);
                    hsv.set(color);
                    assert_eq!(hsv.color(color.0[3]), color);
                    assert_eq!(Color::from_hex(&color.to_hex()), Some(color));
                }
            }
        }
        assert_eq!(Hsv::pure(0.), Hsv::pure(360.));
        for text in [
            "#ff",
            "00aaff",
            "#+12345",
            "#набор!",
            "#ffeeddccff",
            " #010101",
        ] {
            assert_eq!(Color::from_hex(text), None);
        }
    }
}
