//! Edit a reusable color ramp, preview it on a panel and export the fill.
use crate::demo::{section, surface};
use std::time::Duration;
use zest::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Linear,
    Radial,
    Conic,
}

pub struct Studio {
    editor: GradientEditor,
    picker: ColorPicker,
    mode: Mode,
    angle: f32,
    radius: f32,
    layers: bool,
    copied: Option<Duration>,
}

impl Default for Studio {
    fn default() -> Self {
        let stops = [
            (0., Color::rgb(0x2a166c)),
            (0.2, Color::rgb(0x5548fa)),
            (0.39, Color::rgb(0x11d6d1)),
            (0.56, Color::rgb(0xffec99)),
            (0.72, Color::rgb(0xff735c)),
            (0.87, Color::rgb(0xb42888)),
            (1., Color::rgb(0x2a166c)),
        ];
        let mut editor = GradientEditor::new("Color stops", Gradient::angled(0., stops)).unwrap();
        editor.select(2);
        Self {
            picker: ColorPicker::new("Stop color", editor.selected_color()),
            editor,
            mode: Mode::Conic,
            angle: 138.,
            radius: 62.,
            layers: true,
            copied: None,
        }
    }
}

impl Studio {
    fn fill(&self) -> Gradient {
        let mut fill = self.editor.gradient().clone();
        let radians = self.angle.to_radians();
        fill.kind = match self.mode {
            Mode::Linear => GradientKind::Angled { radians },
            Mode::Radial => GradientKind::Radial {
                center: [0.5; 2],
                radii: [self.radius / 100.; 2],
            },
            Mode::Conic => GradientKind::Conic {
                center: [0.5; 2],
                radians,
            },
        };
        fill
    }

    pub fn ui(&mut self, ui: &mut Ui<'_>) {
        let width = ui.viewport().width;
        let wide = width >= 952. || (720.0..780.0).contains(&width);
        let small = width < 540.;
        let card = if small {
            surface(ui).padding(12.).gap(10.)
        } else {
            surface(ui)
        };
        let before = self.fill();
        let selection = (self.editor.selected(), before.stops().len());
        ui.panel(card, |ui| {
            let copy = ui.panel(Panel::row().wrap().gap(8.), |ui| {
                if !small {
                    section(ui, "Color stops");
                    ui.spacer();
                }
                let action = |text, icon| {
                    let button = if small {
                        Button::new("").icon(icon)
                    } else {
                        Button::new(text)
                    };
                    button.height(44.).named(format!("{text} stop"))
                };
                if ui.add(action("Add", plus)).clicked() {
                    self.editor.add_stop();
                }
                if ui
                    .add_enabled(
                        self.editor.gradient().stops().len() > 2,
                        action("Remove", minus),
                    )
                    .clicked()
                {
                    self.editor.remove_selected();
                }
                if ui
                    .add(
                        Button::new("Reset")
                            .style(ButtonStyle::Quiet)
                            .height(44.)
                            .padding(if small { 6. } else { 14. }),
                    )
                    .clicked()
                {
                    *self = Self::default();
                }
                let recent = self.copied.filter(|until| *until > ui.time());
                if let Some(until) = recent {
                    ui.request_repaint_after(until - ui.time());
                }
                let caption = if recent.is_some() {
                    "Copied"
                } else {
                    "Copy Rust"
                };
                ui.add_enabled(
                    self.picker.has_valid_input(),
                    Button::new(caption)
                        .primary()
                        .named("Copy gradient Rust")
                        .width(if small { 104. } else { 116. })
                        .padding(8.)
                        .height(44.),
                )
                .clicked()
            });
            let ramp = ui.add(&mut self.editor);
            ui.tooltip(
                &ramp,
                "Drag a stop or click to move it. Shift-click to add.",
            );
            if wide {
                ui.separator();
                ui.panel(Panel::row().align(Align::Start).gap(24.), |ui| {
                    let column = Panel::column().width(0.).grow().gap(12.);
                    ui.panel(column, |ui| self.preview(ui, 224.));
                    ui.panel(column, |ui| self.color(ui, selection));
                });
            } else {
                self.preview(ui, if small { 140. } else { 202. });
                self.color(ui, selection);
            }
            let fill = self.fill();
            let valid = self.picker.has_valid_input();
            if before != fill || (!valid && self.copied.is_some()) {
                self.copied = None;
                ui.request_repaint();
            }
            if copy && valid {
                ui.copy_text(rust(&fill));
                self.copied = Some(ui.time() + Duration::from_millis(1500));
                ui.request_repaint();
            }
        });
    }

    fn color(&mut self, ui: &mut Ui<'_>, previous_selection: (usize, usize)) {
        let count = self.editor.gradient().stops().len();
        ui.panel(Panel::row().gap(8.), |ui| {
            let i = self.editor.selected();
            section(ui, &format!("Stop {} of {count}", i + 1));
            ui.caption(format!("{:.0}%", self.editor.selected_stop().offset * 100.));
            ui.spacer();
            let arrow = |name, icon| Button::new("").named(name).icon(icon).height(44.);
            if ui.add(arrow("Previous stop", previous)).clicked() {
                self.editor.select((i + count - 1) % count);
            }
            if ui.add(arrow("Next stop", next)).clicked() {
                self.editor.select((i + 1) % count);
            }
        });
        let color = self.editor.selected_color();
        // A partial hex edit belongs only to its original stop. The first
        // and last colors often match, especially on a conic fill.
        if (self.editor.selected(), count) != previous_selection || color != self.picker.color() {
            self.picker.set_color(color);
            ui.request_repaint();
        }
        if ui.add(&mut self.picker).changed() {
            self.editor.set_selected_color(self.picker.color());
        }
    }

    fn preview(&mut self, ui: &mut Ui<'_>, height: f32) {
        ui.panel(Panel::row().gap(4.), |ui| {
            for (label, mode) in [
                ("Linear", Mode::Linear),
                ("Radial", Mode::Radial),
                ("Conic", Mode::Conic),
            ] {
                let tab = Button::new(label)
                    .selected(self.mode == mode)
                    .align(Align::Center)
                    .height(44.)
                    .padding(8.)
                    .grow();
                if ui.add_keyed(label, tab).clicked() {
                    self.mode = mode;
                }
            }
        });
        let fill = self.fill();
        let panel = Panel::column().height(height).clip_rounded(12.);
        ui.gradient_panel(panel, &fill, |ui| {
            if self.layers {
                let gradient = fill.clone();
                ui.canvas(
                    "Layered gradient",
                    Style {
                        height: Length::Percent(1.),
                        ..Style::default()
                    },
                    false,
                    move |p, info| discs(p, info.bounds, &gradient),
                );
            }
        });
        ui.panel(Panel::row().gap(8.), |ui| {
            let (name, value, range, unit) = match self.mode {
                Mode::Radial => ("Radius", &mut self.radius, 10.0..=100., "%"),
                _ => ("Angle", &mut self.angle, 0.0..=360., "°"),
            };
            // Changing the number of digits must not move the slider under
            // a captured pointer.
            ui.panel(Panel::column().width(86.), |ui| {
                ui.caption(format!("{name}  {value:.0}{unit}"));
            });
            ui.panel(Panel::column().width(0.).grow(), |ui| {
                ui.add(Slider::new(value, range).named(name).step(1.));
            });
            ui.checkbox(&mut self.layers, "Layers");
        });
    }
}

fn discs(p: &mut Painter<'_>, b: Rect<Logical>, gradient: &Gradient) -> Result<(), PaintError> {
    let size = b.size.width.min(b.size.height);
    let center = Point::<Logical>::new(
        b.origin.x + b.size.width * 0.5,
        b.origin.y + b.size.height * 0.5,
    );
    let mut layer = gradient.clone();
    for scale in [0.43, 0.31, 0.18] {
        let r = size * scale;
        let circle = Rect::from_xywh(center.x - r, center.y - r, 2. * r, 2. * r);
        match &mut layer.kind {
            GradientKind::Angled { radians } | GradientKind::Conic { radians, .. } => {
                *radians += 1.8
            }
            GradientKind::Radial { center, .. } => *center = [0.4, 0.32],
            GradientKind::Linear { .. } => {}
        }
        p.shadow(
            circle,
            r as f32,
            Shadow::new(18., Color::BLACK.alpha(94).linear()).offset(0., 6.),
        )?;
        p.fill_gradient(circle, r as f32, &layer)?;
        p.rounded_rect(
            RoundedRect::new(circle, r as f32, [0.; 4]).border(1., Color::WHITE.alpha(96).linear()),
        )?;
    }
    Ok(())
}

fn minus(p: &mut Painter<'_>, b: Rect<Logical>, color: Color) -> Result<(), PaintError> {
    let (x, y) = (b.origin.x + 9., b.origin.y + 9.);
    p.line(Line::new(
        Point::new(x - 6., y),
        Point::new(x + 6., y),
        2.,
        color.linear(),
    ))
}

fn plus(p: &mut Painter<'_>, b: Rect<Logical>, color: Color) -> Result<(), PaintError> {
    let (x, y) = (b.origin.x + 9., b.origin.y + 9.);
    minus(p, b, color)?;
    p.line(Line::new(
        Point::new(x, y - 6.),
        Point::new(x, y + 6.),
        2.,
        color.linear(),
    ))
}

fn previous(p: &mut Painter<'_>, b: Rect<Logical>, color: Color) -> Result<(), PaintError> {
    chevron(p, b, color, -1.)
}

fn next(p: &mut Painter<'_>, b: Rect<Logical>, color: Color) -> Result<(), PaintError> {
    chevron(p, b, color, 1.)
}

fn chevron(
    p: &mut Painter<'_>,
    b: Rect<Logical>,
    color: Color,
    sign: f64,
) -> Result<(), PaintError> {
    let (x, y) = (b.origin.x + 9., b.origin.y + 9.);
    for dy in [-5., 5.] {
        p.line(Line::new(
            Point::new(x - sign * 2.5, y + dy),
            Point::new(x + sign * 2.5, y),
            2.,
            color.linear(),
        ))?;
    }
    Ok(())
}

fn rust(gradient: &Gradient) -> String {
    let constructor = match gradient.kind {
        GradientKind::Angled { radians } => format!("angled({radians:?}"),
        GradientKind::Linear { start, end } => format!("linear({start:?}, {end:?}"),
        GradientKind::Radial { center, radii } => format!("radial({center:?}, {radii:?}"),
        GradientKind::Conic { center, radians } => format!("conic({center:?}, {radians:?}"),
    };
    let mut code = format!("let fill = Gradient::{constructor}, [\n");
    for stop in gradient.stops() {
        let color = Color::from_linear(stop.color).unwrap();
        // Inserting a stop can yield an exact linear color between sRGB bytes.
        let value = if color.linear() == stop.color {
            let [r, g, b, a] = color.0;
            let alpha = if a == 255 {
                String::new()
            } else {
                format!(".alpha({a})")
            };
            format!("Color::rgb(0x{r:02x}{g:02x}{b:02x}){alpha}.linear()")
        } else {
            format!("{:?}", stop.color)
        };
        code.push_str(&format!("    ({:?}, {value}),\n", stop.offset));
    }
    code.push_str("]);");
    code
}
