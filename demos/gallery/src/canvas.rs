//! A draggable Bézier curve. Painter uses logical pixels at every scale.
use crate::demo::{section, surface};
use std::time::Duration;
use zest::prelude::*;

#[derive(Clone, Copy)]
pub struct Curve {
    handles: [[f64; 2]; 2],
    active: usize,
    forward: bool,
    spring: bool,
}

impl Default for Curve {
    fn default() -> Self {
        Self {
            handles: [[0.22, 0.80], [0.48, 0.94]],
            active: 0,
            forward: false,
            spring: false,
        }
    }
}

impl Curve {
    pub fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.panel(surface(ui), |ui| {
            section(ui, "Cubic Bézier");
            let compact = ui.viewport().width < 540.;
            ui.panel(Panel::row().wrap().gap(8.0), |ui| {
                for (name, handles) in [
                    ("Ease out", Self::default().handles),
                    ("Ease in", [[0.55, 0.04], [0.86, 0.39]]),
                    ("Ease both", [[0.68, 0.0], [0.32, 1.0]]),
                    ("Linear", [[0.25, 0.25], [0.75, 0.75]]),
                ] {
                    let mut button = Button::new(name).selected(self.handles == handles);
                    if compact {
                        button = button.width(((ui.viewport().width - 66.) * 0.5).max(100.) as f32);
                    }
                    if ui.add_keyed(name, button).clicked() {
                        self.handles = handles;
                    }
                }
            });
            let curve = *self;
            let h =
                (ui.viewport().height - if compact { 627. } else { 447. }).clamp(176., 500.) as f32;
            let response = ui.canvas(
                "Bézier control points",
                Style {
                    height: Length::Px(h),
                    shrink: 0.0,
                    ..Default::default()
                },
                true,
                move |p, info| curve.paint(p, info),
            );
            if let (Some(point), Some(b)) = (response.pointer_position(), response.rect) {
                if let Some(press) = response.press_position() {
                    let dist = |pt| {
                        let q = Self::project(b, pt);
                        (press.x - q.x).hypot(press.y - q.y)
                    };
                    self.active = usize::from(dist(self.handles[1]) < dist(self.handles[0]));
                }
                self.handles[self.active] = [
                    ((point.x - b.origin.x - 20.0) / (b.size.width - 40.0).max(1.0))
                        .clamp(0.0, 1.0),
                    (1.0 - (point.y - b.origin.y - 20.0) / (b.size.height - 40.0).max(1.0))
                        .clamp(0.0, 1.0),
                ];
                ui.request_repaint();
            }
            if response.key_pressed(Key::Space) {
                self.active = 1 - self.active;
                ui.request_repaint();
            }
            for (key, axis, delta) in [
                (Key::Left, 0, -0.01),
                (Key::Right, 0, 0.01),
                (Key::Down, 1, -0.01),
                (Key::Up, 1, 0.01),
            ] {
                if response.key_pressed(key) {
                    let value = &mut self.handles[self.active][axis];
                    *value = (*value + delta).clamp(0.0, 1.0);
                    ui.request_repaint();
                }
            }
            ui.panel(Panel::row().gap(16.), |ui| {
                let title = if self.forward { "Reverse" } else { "Play" };
                if ui.add(Button::new(title).primary().width(102.)).clicked() {
                    self.forward = !self.forward;
                    ui.request_repaint();
                }
                ui.switch(&mut self.spring, "Spring");
                if !compact {
                    self.preview(ui);
                }
            });
            if compact {
                self.preview(ui);
            }
            let [[x1, y1], [x2, y2]] = self.handles;
            let css = format!("cubic-bezier({x1:.2}, {y1:.2}, {x2:.2}, {y2:.2})");
            ui.panel(Panel::row().wrap().gap(8.0), |ui| {
                ui.label(&css);
                ui.spacer();
                if ui.button("Copy CSS").clicked() {
                    ui.copy_text(css);
                }
            });
            ui.caption("Drag a point or use the arrow keys. Press Space to switch points.");
        });
    }

    fn preview(self, ui: &mut Ui<'_>) {
        let transition = if self.spring {
            Transition::SPRING
        } else {
            Transition::cubic_bezier(Duration::from_millis(900), self.handles).unwrap()
        };
        let t = ui.animate("preview", if self.forward { 1. } else { 0. }, transition);
        ui.canvas(
            "",
            Style {
                height: Length::Px(34.),
                grow: 1.,
                ..Default::default()
            },
            false,
            move |p, info| {
                let c = info.theme.colors;
                let b = info.bounds;
                let y = b.origin.y + b.size.height / 2.;
                // Leave a little room past both ends to make overshoot visible.
                let margin = (10. + b.size.width * 0.05).min(b.size.width * 0.5);
                let at = |x| Point::new(b.origin.x + margin + (b.size.width - margin * 2.) * x, y);
                p.line(Line::new(at(0.), at(1.), 4., c.border.linear()))?;
                for x in [0., 0.25, 0.5, 0.75, 1.] {
                    p.circle(at(x), 3.4, c.border.linear())?;
                }
                let current = at(f64::from(t));
                p.line(Line::new(at(0.), current, 4., c.accent.linear()))?;
                p.circle(current, 14., c.accent.alpha(40).linear())?;
                p.circle(current, 8., c.accent.linear())?;
                p.circle(current, 3., c.surface.linear())
            },
        );
    }

    fn project(b: Rect<Logical>, [x, y]: [f64; 2]) -> Point<Logical> {
        Point::new(
            b.origin.x + 20.0 + x * (b.size.width - 40.0),
            b.origin.y + 20.0 + (1.0 - y) * (b.size.height - 40.0),
        )
    }

    fn paint(self, p: &mut Painter<'_>, info: CanvasInfo) -> Result<(), PaintError> {
        let b = info.bounds;
        let c = info.theme.colors;
        let pt = |xy| Self::project(b, xy);
        p.rounded_rect(RoundedRect::new(b, 10.0, c.background.linear()))?;
        for i in 0..=8 {
            let v = f64::from(i) / 8.0;
            p.line(Line::new(
                pt([v, 0.0]),
                pt([v, 1.0]),
                1.0,
                c.border.linear(),
            ))?;
            p.line(Line::new(
                pt([0.0, v]),
                pt([1.0, v]),
                1.0,
                c.border.linear(),
            ))?;
        }
        let sample = |t: f64| {
            let u = 1.0 - t;
            pt(std::array::from_fn(|i| {
                3.0 * u * t * (u * self.handles[0][i] + t * self.handles[1][i]) + t * t * t
            }))
        };
        let mut last = sample(0.0);
        for i in 1..=200 {
            let point = sample(f64::from(i) / 200.0);
            p.line(Line::new(last, point, 3.6, c.accent.linear()))?;
            last = point;
        }
        for (i, handle) in self.handles.into_iter().enumerate() {
            let start = pt([i as f64; 2]);
            let end = pt(handle);
            p.line(Line::new(start, end, 1.6, c.muted.linear()))?;
            p.circle(start, 4.0, c.text.linear())?;
            if self.active == i {
                p.circle(end, 15.0, c.accent.alpha(36).linear())?;
            }
            p.circle(end, 8.0, c.accent.linear())?;
            p.circle(end, 5.0, c.surface.linear())?;
        }
        Ok(())
    }
}
