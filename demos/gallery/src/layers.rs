//! Group several shapes, then apply a filter to the finished pixels.
use crate::demo::{section, surface};
use std::time::Duration;
use zest::prelude::*;

const PARTS: [&str; 4] = ["Scene", "Sky", "Peaks", "Boats"];

pub struct Mixer {
    parts: [Layer; 4],
    selected: usize,
    original: bool,
    copied: Option<Duration>,
}

impl Default for Mixer {
    fn default() -> Self {
        Self {
            parts: [
                Layer::IDENTITY.saturation(1.08),
                Layer::IDENTITY,
                Layer::opacity(0.84),
                Layer::IDENTITY,
            ],
            selected: 2,
            original: false,
            copied: None,
        }
    }
}

impl Mixer {
    pub fn ui(&mut self, ui: &mut Ui<'_>) {
        let mut theme = ui.theme();
        theme.control_height = 44.;
        ui.with_theme(theme, |ui| self.content(ui));
    }

    fn content(&mut self, ui: &mut Ui<'_>) {
        let width = ui.viewport().width;
        let small = width < 540.;
        let wide = width >= 952. || (720.0..780.0).contains(&width);
        let card = if small {
            surface(ui).padding(12.).gap(10.)
        } else {
            surface(ui)
        };
        let before = (self.parts, self.selected, self.original);
        ui.panel(card, |ui| {
            let copy = ui.panel(Panel::row().gap(8.), |ui| {
                if !small {
                    section(ui, "Layer mixer");
                    ui.spacer();
                }
                ui.checkbox(&mut self.original, "Original");
                if small {
                    ui.spacer();
                }
                let reset = ui.add(Button::new("Reset").style(ButtonStyle::Quiet).padding(6.));
                ui.tooltip(&reset, "Restore all four layers");
                if reset.clicked() {
                    *self = Self::default();
                }
                let recent = self.copied.filter(|t| *t > ui.time());
                if let Some(until) = recent {
                    ui.request_repaint_after(until - ui.time());
                }
                let label = if recent.is_some() { "Copied" } else if small { "Copy" } else { "Copy Rust" };
                let copy = ui.add(Button::new(label)
                    .primary().named("Copy layer Rust")
                    .width(if small { 76. } else { 112. }).padding(6.));
                ui.tooltip(&copy, "Copy the selected layer's settings as Rust");
                copy.clicked()
            });
            let [scene, sky, peaks, boats] = if self.original { [Layer::IDENTITY; 4] } else { self.parts };
            let height = if small { 182. } else if wide { 264. } else { 212. };
            let base = Panel::column().height(height).background(Color::rgb(0x101733)).clip_rounded(12.);
            ui.panel(base, |ui| {
                ui.layer_panel(Panel::column().fill(), scene, |ui| {
                    ui.canvas(
                        "Sailboats beneath a mountain sunset",
                        Style { height: Length::Percent(1.), ..Default::default() },
                        false,
                        move |p, info| {
                            let art = Lake(info.bounds);
                            p.with_layer(sky, |p| art.sky(p))?;
                            art.water(p)?;
                            p.with_layer(peaks, |p| art.peaks(p))?;
                            art.shore(p)?;
                            p.with_layer(boats, |p| art.boats(p))
                        },
                    );
                });
            });
            ui.panel(Panel::row().gap(if small { 2. } else { 8. }), |ui| {
                for (i, name) in PARTS.into_iter().enumerate() {
                    let tab = Button::new(name).selected(self.selected == i)
                        .align(Align::Center).padding(4.).grow();
                    if ui.add_keyed(name, tab).clicked() {
                        self.selected = i;
                    }
                }
            });
            let layer = &mut self.parts[self.selected];
            let left = |ui: &mut Ui<'_>| {
                setting(ui, "Opacity", &mut layer.opacity, 100.);
                setting(ui, "Saturation", &mut layer.saturation, 200.);
            };
            let right = |ui: &mut Ui<'_>| {
                setting(ui, "Brightness", &mut layer.brightness, 200.);
                setting(ui, "Contrast", &mut layer.contrast, 200.);
            };
            if wide {
                ui.panel(Panel::row().gap(28.), |ui| {
                    let column = Panel::column().width(0.).grow().gap(6.);
                    ui.panel(column, left);
                    ui.panel(column, right);
                });
            } else {
                ui.panel(Panel::column().gap(4.), left);
                ui.panel(Panel::column().gap(4.), right);
            }
            if before.0 != self.parts {
                self.original = false;
            }
            if before != (self.parts, self.selected, self.original) {
                self.copied = None;
                ui.request_repaint();
            }
            if copy {
                let layer = self.parts[self.selected];
                ui.copy_text(format!(
                    "let layer = Layer::opacity({:.2})\n    .saturation({:.2})\n    .brightness({:.2})\n    .contrast({:.2});",
                    layer.opacity, layer.saturation, layer.brightness, layer.contrast
                ));
                self.copied = Some(ui.time() + Duration::from_millis(1500));
                ui.request_repaint();
            }
        });
    }
}

fn setting(ui: &mut Ui<'_>, name: &str, factor: &mut f32, max: f32) {
    ui.panel_with(name, Panel::row().gap(6.), |ui, _| {
        ui.panel(Panel::column().width(88.), |ui| ui.label(name));
        let mut percent = (*factor * 100.).round();
        ui.panel(Panel::column().width(0.).grow(), |ui| {
            if ui
                .add(Slider::new(&mut percent, 0.0..=max).named(name).step(1.))
                .changed()
            {
                *factor = percent / 100.;
            }
        });
        ui.panel(Panel::column().width(44.).align(Align::End), |ui| {
            ui.caption(format!("{percent:.0}%"));
        });
    });
}

type Draw = Result<(), PaintError>;
type P = Point<Logical>;

// Positions use a 1000 × 340 view box. The sun and boats keep their aspect
// ratio while the coastline stretches to fit the preview.
struct Lake(Rect<Logical>);

impl Lake {
    fn at(&self, x: f64, y: f64) -> P {
        P::new(
            self.0.origin.x + self.0.size.width * x / 1000.,
            self.0.origin.y + self.0.size.height * y / 340.,
        )
    }

    fn area(&self, x: f64, y: f64, w: f64, h: f64) -> Rect<Logical> {
        let start = self.at(x, y);
        let end = self.at(x + w, y + h);
        Rect::from_xywh(start.x, start.y, end.x - start.x, end.y - start.y)
    }

    fn scale(&self) -> f64 {
        (self.0.size.height / 340.).min(self.0.size.width / 640.)
    }

    fn sky(&self, p: &mut Painter<'_>) -> Draw {
        let sky = Gradient::linear(
            [0., 0.],
            [0., 1.],
            [
                (0., Color::rgb(0x252060)),
                (0.28, Color::rgb(0x7852a4)),
                (0.57, Color::rgb(0xe5768a)),
                (0.8, Color::rgb(0xffac70)),
                (1., Color::rgb(0xffdd98)),
            ],
        );
        let bounds = self.area(0., 0., 1000., 210.);
        p.fill_gradient(bounds, 0., &sky)?;
        let glow = Gradient::radial(
            [0.615, 0.72],
            [0.29, 0.78],
            [
                (0., Color::rgb(0xffdb79).alpha(240)),
                (0.45, Color::rgb(0xff9262).alpha(134)),
                (1., Color::rgb(0xff455b).alpha(0)),
            ],
        );
        p.fill_gradient(bounds, 0., &glow)?;
        let center = self.at(615., 150.);
        let r = 57. * self.scale();
        let sun = Rect::from_xywh(center.x - r, center.y - r, 2. * r, 2. * r);
        p.fill_gradient(
            sun,
            r as f32,
            &Gradient::linear(
                [0., 0.],
                [0., 1.],
                [(0., Color::rgb(0xfffce2)), (1., Color::rgb(0xffd052))],
            ),
        )?;
        self.clouds(p)
    }

    fn clouds(&self, p: &mut Painter<'_>) -> Draw {
        let streak = Gradient::linear(
            [0., 0.],
            [1., 0.],
            [
                (0., Color::rgb(0xffb485).alpha(0)),
                (0.55, Color::rgb(0xffc997).alpha(136)),
                (1., Color::rgb(0xffb485).alpha(0)),
            ],
        );
        for (x, y, w, h) in [
            (0., 72., 204., 5.),
            (86., 64., 176., 3.),
            (190., 72., 156., 2.),
            (322., 104., 160., 3.),
            (361., 111., 75., 2.),
            (490., 147., 126., 3.),
            (649., 80., 187., 4.),
            (726., 73., 190., 2.),
            (795., 87., 112., 3.),
            (844., 51., 156., 4.),
            (597., 157., 106., 2.),
        ] {
            let bounds = self.area(x, y, w, h);
            p.fill_gradient(bounds, h as f32, &streak)?;
        }
        for i in 0..36 {
            let x = (i * 277 + 13 * i * i + 81) % 997;
            let y = (i * i * 173 + i * 67 + 23) % 71;
            let pt = self.at(f64::from(x), f64::from(y));
            let r = if i % 5 == 0 { 1.25 } else { 0.7 };
            p.rounded_rect(RoundedRect::new(
                Rect::from_xywh(pt.x - r, pt.y - r, 2. * r, 2. * r),
                r as f32,
                Color::WHITE.alpha(185).linear(),
            ))?;
        }
        // A few distant gulls above the horizon.
        for (x, y, size) in [(421., 84., 1.), (456., 72., 0.72), (474., 91., 0.55)] {
            let point = self.at(x, y);
            let k = size * self.scale();
            for dir in [-1., 1.] {
                let tip = P::new(point.x + 11. * k * dir, point.y - 5. * k);
                let wing = P::new(point.x + 4.5 * k * dir, point.y - 5.5 * k);
                p.triangle(Triangle::new(
                    [point, wing, tip],
                    Color::rgb(0x311e58).linear(),
                ))?;
            }
        }
        Ok(())
    }

    fn water(&self, p: &mut Painter<'_>) -> Draw {
        let water = self.area(0., 208., 1000., 132.);
        p.fill_gradient(
            water,
            0.,
            &Gradient::linear(
                [0., 0.],
                [0., 1.],
                [
                    (0., Color::rgb(0xf78e89)),
                    (0.28, Color::rgb(0xb75a90)),
                    (0.68, Color::rgb(0x574591)),
                    (1., Color::rgb(0x222862)),
                ],
            ),
        )?;
        p.fill_gradient(
            water,
            0.,
            &Gradient::radial(
                [0.615, 0.],
                [0.23, 1.3],
                [
                    (0., Color::rgb(0xffee92)),
                    (0.55, Color::rgb(0xff9366).alpha(157)),
                    (1., Color::rgb(0xf35779).alpha(0)),
                ],
            ),
        )?;
        for i in 0..80 {
            let x = ((i * 191 + 71) % 1000) as f64;
            let y = 210. + ((i * i * 41 + 13 * i) % 129) as f64;
            let width = 4. + ((i * 17) % 58) as f64;
            let color = if i % 3 == 0 { 0xffbfad } else { 0x392572 };
            p.quad(Quad {
                bounds: self.area(x, y, width, 1.3),
                color: Color::rgb(color).alpha(78).linear(),
            })?;
        }
        for i in 0..32 {
            let t = i as f64 / 32.;
            let x = 615. + (t * 99.).sin() * (6. + t * 34.);
            let w = 10. + (1. - t) * (1. + (t * 59.).cos()) * 58.;
            let bounds = self.area(x - w * 0.5, 209. + 101. * t, w, 2. + (i % 3) as f64);
            p.rounded_rect(RoundedRect::new(
                bounds,
                3.,
                Color::rgb(0xffefaa).alpha((246. - t * 200.) as u8).linear(),
            ))?;
        }
        Ok(())
    }

    fn ridge(
        &self,
        p: &mut Painter<'_>,
        outline: &[[f64; 2]],
        base: f64,
        colors: [u32; 2],
    ) -> Draw {
        let faces = outline.windows(2).flat_map(|pair| {
            let [[x, y], [u, v]] = [pair[0], pair[1]];
            let (a, b) = (self.at(x, y), self.at(u, v));
            let (c, d) = (self.at(x, base), self.at(u, base));
            [[a, b, c], [b, d, c]]
        });
        let top = outline.iter().map(|pt| pt[1]).fold(base, f64::min);
        let fill = Gradient::linear(
            [0., 0.],
            [0., 1.],
            [(0., Color::rgb(colors[0])), (1., Color::rgb(colors[1]))],
        );
        p.fill_triangles_gradient(faces, self.area(0., top, 1000., base - top), &fill)
    }

    fn peaks(&self, p: &mut Painter<'_>) -> Draw {
        self.ridge(
            p,
            &[
                [0., 116.],
                [71., 141.],
                [130., 103.],
                [208., 143.],
                [282., 88.],
                [307., 114.],
                [330., 109.],
                [395., 158.],
                [426., 132.],
                [485., 175.],
                [555., 188.],
                [605., 203.],
                [677., 174.],
                [726., 128.],
                [742., 137.],
                [781., 102.],
                [840., 151.],
                [926., 90.],
                [1000., 134.],
            ],
            209.,
            [0x5d3c91, 0xdd6b81],
        )?;
        let facets = [
            [[282., 88.], [307., 114.], [325., 161.]],
            [[282., 88.], [325., 161.], [282., 124.]],
            [[330., 109.], [395., 158.], [347., 144.]],
            [[781., 102.], [742., 137.], [757., 139.]],
            [[726., 128.], [677., 174.], [706., 160.]],
        ];
        p.fill_triangles(
            facets.map(|face| face.map(|[x, y]| self.at(x, y))),
            Color::rgb(0xffb185).alpha(148).linear(),
        )?;
        self.ridge(
            p,
            &[
                [0., 106.],
                [94., 155.],
                [146., 134.],
                [207., 164.],
                [230., 158.],
                [304., 184.],
                [358., 166.],
                [430., 190.],
                [468., 192.],
                [536., 212.],
            ],
            212.,
            [0x251e62, 0x6b3987],
        )?;
        self.ridge(
            p,
            &[
                [644., 211.],
                [696., 198.],
                [721., 198.],
                [813., 150.],
                [848., 164.],
                [938., 115.],
                [1000., 131.],
            ],
            211.,
            [0x342473, 0x763a7f],
        )?;
        Ok(())
    }

    fn shore(&self, p: &mut Painter<'_>) -> Draw {
        let coast = [0x19194a, 0x211846];
        self.ridge(
            p,
            &[
                [0., 140.],
                [65., 153.],
                [112., 183.],
                [169., 189.],
                [251., 216.],
                [332., 222.],
                [361., 230.],
            ],
            230.,
            coast,
        )?;
        self.ridge(
            p,
            &[
                [769., 224.],
                [803., 215.],
                [878., 205.],
                [925., 178.],
                [1000., 166.],
            ],
            224.,
            coast,
        )?;
        for i in 0..43 {
            let t = i as f64 / 43.;
            let h = (1. - t) * (14. + (i * 937 % 53) as f64);
            self.pine(p, 268. * t, 151. + 72. * t + 8. * (4. * t).sin(), h)?;
            self.pine(p, 1000. - 193. * t, 178. + 41. * t, h * 0.84)?;
        }
        Ok(())
    }

    fn pine(&self, p: &mut Painter<'_>, x: f64, y: f64, h: f64) -> Draw {
        let foot = self.at(x, y);
        let size = h * self.scale();
        let branches = (0..3).map(|i| {
            let w = size * (0.12 + i as f64 * 0.034);
            let tip = foot.y - size * (1. - i as f64 * 0.24);
            [
                P::new(foot.x, tip),
                P::new(foot.x + w, tip + 0.56 * size),
                P::new(foot.x - w, tip + 0.56 * size),
            ]
        });
        p.fill_triangles(branches, Color::rgb(0x141842).linear())
    }

    fn boats(&self, p: &mut Painter<'_>) -> Draw {
        for (x, y, scale) in [(751., 241., 0.52), (433., 281., 1.16)] {
            let pos = self.at(x, y);
            let k = self.scale() * scale;
            let at = |u: f64, v: f64| P::new(pos.x + u * k, pos.y + v * k);
            let triangle = |p: &mut Painter<'_>, points, rgb| {
                p.triangle(Triangle::new(points, Color::rgb(rgb).linear()))
            };
            let line = |p: &mut Painter<'_>, a, b, w: f64, color: Color| {
                p.line(Line::new(a, b, (k * w) as f32, color.linear()))
            };
            let dark = Color::rgb(0x171538);
            for i in 0..10 {
                let y = 4. + 3.8 * i as f64;
                let x = (i as f64 * 33.).sin() * 7.;
                let half = 33. - 2.7 * i as f64;
                let shade = if i < 3 { dark } else { Color::rgb(0xffb591) };
                line(
                    p,
                    at(x - half, y),
                    at(x + half, y),
                    2.,
                    shade.alpha(125 - 10 * i),
                )?;
            }
            line(p, at(-59., 1.), at(49., 1.), 2., Color::rgb(0xffbd90))?;
            line(p, at(1., -3.), at(1., -102.), 2.4, dark)?;
            triangle(p, [at(-3., -94.), at(-42., -16.), at(-3., -16.)], 0xfff3cd)?;
            triangle(p, [at(-3., -94.), at(-14., -16.), at(-3., -16.)], 0xffc777)?;
            triangle(p, [at(5., -80.), at(5., -16.), at(36., -16.)], 0xff714c)?;
            triangle(p, [at(5., -80.), at(26., -16.), at(36., -16.)], 0xffad58)?;
            triangle(p, [at(1., -103.), at(-17., -97.), at(1., -93.)], 0xff4e41)?;
            let [a, b, c, d] = [at(-43., -10.), at(48., -10.), at(32., 0.), at(-31., 0.)];
            p.fill_triangles([[a, b, c], [c, d, a]], dark.linear())?;
            line(p, a, b, 2., Color::rgb(0xffebc6))?;
        }
        Ok(())
    }
}
