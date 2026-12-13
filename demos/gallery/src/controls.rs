//! A small signal viewer. Only a running animation requests a frame clock.
use crate::demo::{section, surface};
use std::{f64::consts::TAU, time::Duration};
use zest::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Sine,
    Triangle,
    Square,
}

#[derive(Clone, Copy)]
pub struct Oscillator {
    shape: Shape,
    frequency: f32,
    amplitude: f32,
    grid: bool,
    reference: bool,
    cursor: f64,
    phase: f64,
    running: Option<Duration>,
}

impl Default for Oscillator {
    fn default() -> Self {
        Self {
            shape: Shape::Sine,
            frequency: 3.0,
            amplitude: 76.0,
            grid: true,
            reference: true,
            cursor: 0.39,
            phase: 0.0,
            running: None,
        }
    }
}

impl Oscillator {
    pub fn ui(&mut self, ui: &mut Ui<'_>) {
        let compact = ui.viewport().width < 540.0;
        ui.panel(surface(ui), |ui| {
            ui.panel(Panel::row().wrap().gap(8.0), |ui| {
                section(ui, "Waveform");
                ui.spacer();
                if ui
                    .add(Button::new("Reset").style(ButtonStyle::Quiet))
                    .clicked()
                {
                    *self = Self::default();
                }
                let now = ui.time();
                if let Some(last) = self.running {
                    self.phase =
                        (self.phase + now.saturating_sub(last).as_secs_f64() * 0.55).fract();
                    self.running = Some(now);
                }
                let title = if self.running.is_some() {
                    "Pause"
                } else {
                    "Animate"
                };
                if ui.primary_button(title).clicked() {
                    self.running = self.running.is_none().then_some(now);
                }
                if self.running.is_some() {
                    ui.request_repaint_after(Duration::from_millis(16));
                }
            });
            let signal = *self;
            let style = Style {
                height: Length::Px(if compact { 154.0 } else { 216.0 }),
                shrink: 0.0,
                ..Default::default()
            };
            let graph = ui.canvas("Waveform cursor", style, true, move |p, info| {
                signal.plot(p, info)
            });
            let before = self.cursor;
            if let (Some(pos), Some(rect)) = (graph.pointer_position(), graph.rect) {
                self.cursor = (pos.x - rect.origin.x - 16.0) / (rect.size.width - 32.0).max(1.0);
            }
            if graph.key_pressed(Key::Left) {
                self.cursor -= 0.01;
            }
            if graph.key_pressed(Key::Right) {
                self.cursor += 0.01;
            }
            self.cursor = self.cursor.clamp(0.0, 1.0);
            if self.cursor != before {
                ui.request_repaint();
            }
            ui.panel(Panel::row().wrap().gap(14.0), |ui| {
                ui.radio(&mut self.shape, Shape::Sine, "Sine");
                ui.radio(&mut self.shape, Shape::Triangle, "Triangle");
                ui.radio(&mut self.shape, Shape::Square, "Square");
                ui.spacer();
                ui.caption(format!(
                    "{:.0} ms    /    {:+.2} V",
                    self.cursor * 1000.0,
                    self.signal(self.cursor)
                ));
            });
            ui.separator();
            let (row, group) = if compact {
                (Panel::column().gap(8.0), Panel::column())
            } else {
                (Panel::row().gap(36.0), Panel::column().width(0.0).grow())
            };
            ui.panel(row, |ui| {
                ui.panel(group, |ui| {
                    let hz = format!("{:.1} Hz", self.frequency);
                    parameter(
                        ui,
                        "Frequency",
                        hz,
                        Slider::new(&mut self.frequency, 0.5..=8.0).step(0.1),
                    );
                });
                ui.panel(group, |ui| {
                    let percent = format!("{:.0}%", self.amplitude);
                    parameter(
                        ui,
                        "Amplitude",
                        percent,
                        Slider::new(&mut self.amplitude, 0.0..=100.0).step(1.0),
                    );
                });
            });
            ui.panel(Panel::row().wrap().gap(24.0), |ui| {
                ui.checkbox(&mut self.grid, "Show grid");
                ui.switch(&mut self.reference, "Reference trace");
            });
        });
        ui.caption(
            "Drag the yellow marker to sample the signal. Use the arrow keys for fine adjustments.",
        );
    }

    fn signal(self, t: f64) -> f64 {
        let sine = ((t * f64::from(self.frequency) - self.phase) * TAU).sin();
        let v = match self.shape {
            Shape::Sine => sine,
            Shape::Triangle => sine.asin() * 4.0 / TAU,
            Shape::Square => sine.signum(),
        };
        v * f64::from(self.amplitude) / 100.0
    }

    fn plot(self, p: &mut Painter<'_>, info: CanvasInfo) -> Result<(), PaintError> {
        let b = info.bounds;
        let bg = Color::rgb(0x101f3e);
        p.rounded_rect(RoundedRect::new(b, 10.0, bg.linear()))?;
        let w = (b.size.width - 32.0).max(1.0);
        let h = b.size.height - 26.0;
        let pt = |x: f64, y: f64| {
            Point::new(
                b.origin.x + 16.0 + x * w,
                b.origin.y + 13.0 + (1.0 - y) * 0.5 * h,
            )
        };
        if self.grid {
            let grid = Color::rgb(0x253959).linear();
            let n = if w < 470.0 { 10 } else { 20 };
            for i in 0..=n {
                let t = f64::from(i) / f64::from(n);
                p.line(Line::new(pt(t, -1.0), pt(t, 1.0), 1.0, grid))?;
            }
            for j in -4..=4 {
                let y = f64::from(j) / 4.0;
                p.line(Line::new(pt(0.0, y), pt(1.0, y), 1.0, grid))?;
            }
        }
        p.line(Line::new(
            pt(0.0, 0.0),
            pt(1.0, 0.0),
            1.0,
            Color::rgb(0x526c96).linear(),
        ))?;
        let count = (w * 0.45).clamp(160.0, 1024.0) as usize;
        let reference = |t: f64| (TAU * (t * 2.0 + 0.08)).cos() * 0.53;
        for i in 0..count {
            let x = i as f64 / count as f64;
            let next = (i + 1) as f64 / count as f64;
            if self.reference {
                p.line(Line::new(
                    pt(x, reference(x)),
                    pt(next, reference(next)),
                    1.9,
                    Color::rgb(0x738ef7).linear(),
                ))?;
            }
            let color = Color::rgb(0x52dfd0).mix(Color::rgb(0xa3f5bf), x as f32);
            p.line(Line::new(
                pt(x, self.signal(x)),
                pt(next, self.signal(next)),
                3.1,
                color.linear(),
            ))?;
        }
        let marker = Color::rgb(0xffd655);
        let t = self.cursor;
        let sample = pt(t, self.signal(t));
        p.line(Line::new(pt(t, -1.0), pt(t, 1.0), 1.5, marker.linear()))?;
        p.circle(
            sample,
            if info.state.hovered() { 13.0 } else { 10.0 },
            marker.alpha(48).linear(),
        )?;
        p.circle(sample, 6.6, bg.linear())?;
        p.circle(sample, 4.8, marker.linear())
    }
}

fn parameter(ui: &mut Ui<'_>, name: &str, value: String, slider: Slider<'_>) {
    ui.panel(Panel::row().justify(Justify::SpaceBetween), |ui| {
        ui.label(name);
        ui.add(
            Label::new(value)
                .color(ui.theme().colors.accent)
                .font(Font::new(15.0, 650)),
        );
    });
    ui.add(slider.named(name));
}
