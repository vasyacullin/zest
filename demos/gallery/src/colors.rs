//! Live palette editing. The selection, draft text and final colors belong
//! to the application. The illustration is evaluated in logical coordinates.
use crate::demo::{section, surface};
use std::time::Duration;
use zest::prelude::*;

const NAMES: [&str; 5] = ["Sky", "Rose", "Horizon", "Water", "Sun"];
const BASE: [Color; 5] = [
    Color::rgb(0x362789),
    Color::rgb(0xd74184),
    Color::rgb(0xff995b),
    Color::rgb(0x15529e),
    Color::rgb(0xffefae),
];

pub struct Sunset {
    colors: [Color; 5],
    selected: usize,
    picker: ColorPicker,
    copied: Option<Duration>,
}

impl Default for Sunset {
    fn default() -> Self {
        Self {
            colors: BASE,
            selected: 1,
            picker: ColorPicker::new("Swatch", BASE[1]),
            copied: None,
        }
    }
}

impl Sunset {
    pub fn ui(&mut self, ui: &mut Ui<'_>) {
        let width = ui.viewport().width;
        let side_by_side = width >= 950. || (720.0..780.0).contains(&width);
        let small = width < 540.;
        let panel = if small {
            surface(ui).padding(12.).gap(10.)
        } else {
            surface(ui)
        };
        ui.panel(panel, |ui| {
            ui.panel(Panel::row().wrap().gap(8.), |ui| {
                section(ui, if small { "Palette" } else { "Sunset palette" });
                ui.spacer();
                if ui
                    .add(Button::new("Reset").style(ButtonStyle::Quiet))
                    .clicked()
                {
                    *self = Self::default();
                }
                let recent = self.copied.filter(|deadline| ui.time() < *deadline);
                if let Some(until) = recent {
                    ui.request_repaint_after(until - ui.time());
                }
                let copy = Button::new(if recent.is_some() {
                    "Copied"
                } else {
                    "Copy CSS"
                })
                .width(108.)
                .named("Copy palette CSS");
                if ui.add(copy).clicked() {
                    let lines = NAMES
                        .iter()
                        .zip(self.colors)
                        .map(|(name, color)| {
                            format!("  --{}: {};", name.to_ascii_lowercase(), color.to_hex())
                        })
                        .collect::<Vec<_>>()
                        .join("\n");
                    ui.copy_text(format!(":root {{\n{lines}\n}}"));
                    self.copied = Some(ui.time() + Duration::from_millis(1400));
                }
            });
            self.swatches(ui);
            if side_by_side {
                ui.separator();
                ui.panel(Panel::row().align(Align::Start).gap(22.), |ui| {
                    let column = Panel::column().width(0.).grow();
                    ui.panel(column, |ui| self.editor(ui));
                    ui.panel(column.gap(16.), |ui| {
                        section(ui, "Live preview");
                        artwork(ui, self.colors, 267.);
                    });
                });
            } else {
                artwork(ui, self.colors, if small { 128. } else { 180. });
                self.editor(ui);
            }
        });
    }

    fn editor(&mut self, ui: &mut Ui<'_>) {
        ui.panel(Panel::column().gap(6.), |ui| {
            ui.row(|ui| {
                section(ui, NAMES[self.selected]);
                ui.spacer();
                ui.caption("sRGB");
            });
            if ui.add(&mut self.picker).changed() {
                self.colors[self.selected] = self.picker.color();
                self.copied = None;
            }
        });
    }

    fn swatches(&mut self, ui: &mut Ui<'_>) {
        let rich = ui.viewport().width >= 600.;
        ui.panel(Panel::row().gap(if rich { 12. } else { 6. }), |ui| {
            for (index, (&ink, name)) in self.colors.iter().zip(NAMES).enumerate() {
                let chosen = index == self.selected;
                let mut panel = Panel::column()
                    .height(if rich { 74. } else { 52. })
                    .width(0.)
                    .grow()
                    .background(ink)
                    .radius(9.)
                    .align(Align::Center)
                    .justify(Justify::Center);
                let contrast = ui.theme().colors.text;
                if chosen {
                    panel = panel.border(3., contrast);
                }
                let props = SemanticProperties::default()
                    .named(format!("Edit {name}"))
                    .described(ink.to_hex())
                    .value(SemanticValue::Selected(chosen));
                let (chip, ()) = ui.region(name, panel, SemanticRole::Radio, props, |ui, _| {
                    if rich {
                        let [r, g, b, a] = ink.linear();
                        let light = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                        let text = if a < 0.55 {
                            contrast
                        } else if light > 0.179 {
                            Color::BLACK
                        } else {
                            Color::WHITE
                        };
                        ui.add(
                            Label::new(ink.to_hex())
                                .named("")
                                .font(Font::new(13., 640))
                                .color(text)
                                .ellipsize(),
                        );
                    }
                });
                ui.tooltip(&chip, name);
                if chip.clicked() {
                    self.selected = index;
                    self.picker.set_color(ink);
                }
            }
        });
    }
}

fn artwork(ui: &mut Ui<'_>, palette: [Color; 5], height: f32) {
    ui.panel(
        Panel::column()
            .height(height)
            .clip_rounded(11.)
            .shadow(Shadow::new(19., Color::BLACK.alpha(69).linear()).offset(0., 5.)),
        |ui| {
            ui.canvas(
                "Sunset over water",
                Style {
                    height: Length::Percent(1.),
                    ..Style::default()
                },
                false,
                move |p, info| paint(p, info.bounds, palette),
            );
        },
    );
}

fn paint(p: &mut Painter<'_>, b: Rect<Logical>, palette: [Color; 5]) -> Result<(), PaintError> {
    let [sky, rose, horizon, water, sun] = palette;
    let (w, h) = (b.size.width, b.size.height);
    let at = |x: f64, y: f64| Point::new(b.origin.x + x * w, b.origin.y + y * h);
    let area = |y, height| Rect::new(at(0., y), Size::new(w, h * height));
    p.srgb_gradient(SrgbGradient::new(
        area(0., 0.63),
        [sky.0, rose.0, rose.0, horizon.0],
    ))?;
    let center = at(0.65, 0.505);
    let radius = w.min(h) * 0.195;
    let disc = Rect::from_xywh(
        center.x - radius,
        center.y - radius,
        2. * radius,
        2. * radius,
    );
    p.shadow(
        disc,
        radius as f32,
        Shadow::new(radius as f32, sun.alpha(sun.0[3] / 2).linear()),
    )?;
    p.circle(center, radius as f32, sun.linear())?;
    for i in 0..16 {
        let t = f64::from(i);
        let y = 0.53 + 0.055 * (t * 1.234).cos() - 0.013 * t;
        let x = (t * 0.317).fract();
        p.line(Line::new(
            at(x, y),
            at(x + 0.15, y),
            (2. + t % 4.) as f32,
            sun.alpha(sun.0[3] / 4).linear(),
        ))?;
    }
    // A headland on each side. Use solid triangles to keep the example
    // usable with only the default widget features.
    for (points, color) in [
        ([(0., 0.38), (0.54, 0.63), (0., 0.63)], sky.mix(rose, 0.22)),
        ([(0., 0.63), (0.20, 0.44), (0.5, 0.63)], sky.mix(rose, 0.22)),
        ([(0., 0.48), (0.34, 0.63), (0., 0.63)], sky),
        ([(1., 0.44), (1., 0.63), (0.74, 0.63)], sky.mix(rose, 0.34)),
        ([(1., 0.54), (1., 0.63), (0.82, 0.63)], sky),
    ] {
        p.triangle(Triangle::new(points.map(|(x, y)| at(x, y)), color.linear()))?;
    }
    p.srgb_gradient(SrgbGradient::new(
        area(0.63, 0.37),
        [rose.0, horizon.0, sky.0, water.0],
    ))?;
    for i in 0..18 {
        let t = f64::from(i);
        let y = 0.643 + 0.019 * t;
        let x = 0.65 + 0.036 * (t * 2.).sin();
        let d = (0.106 + 0.036 * t.cos()) * (1. - t * 0.047);
        let light = sun.alpha((f32::from(sun.0[3]) * (1. - 0.045 * t as f32)) as u8);
        p.line(Line::new(at(x - d, y), at(x + d, y), 2., light.linear()))?;
    }
    Ok(())
}
