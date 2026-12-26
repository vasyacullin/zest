//! Browser sample. The same view can be rendered in a desktop or headless context.
use zest_widgets::prelude::*;
#[cfg(target_arch = "wasm32")]
mod browser;

/// Persistent color, opacity and palette order for the browser studio sample.
pub struct Studio {
    picker: ColorPicker,
    strength: f32,
    swapped: bool,
}
impl Default for Studio {
    fn default() -> Self {
        Self {
            picker: ColorPicker::new("Ink", Color::rgb(0x4240ad)).opaque(),
            strength: 0.72,
            swapped: false,
        }
    }
}
impl Studio {
    /// Build the responsive controls and preview using the current content width.
    pub fn ui(&mut self, ui: &mut Ui<'_>) {
        let area = ui.content_rect().size;
        let width = (area.width - 48.).clamp(240., 1100.) as f32;
        let compact = width < 700.;
        let paper = Color::rgb(0xfff8e7);
        let coral = Color::rgb(0xff805f);
        let heading = ui.theme().colors.text;
        let font = |size, weight| Font::new(size, weight);
        let content = if compact {
            Panel::column()
        } else {
            Panel::row().align(Align::Start)
        };
        ui.panel(Panel::column().width(width).gap(22.), |ui| {
            ui.row(|ui| {
                ui.add(
                    Label::new("Zest   /   Ink study")
                        .font(font(20., 720))
                        .grow(),
                );
                if ui.button("Reset").clicked() {
                    *self = Self::default();
                }
            });
            ui.panel(content.gap(24.), |ui| {
                let poster_w = if compact { width } else { width - 330. };
                let h = if compact {
                    (poster_w * 0.79).min(390.)
                } else {
                    520.
                };
                let ink = self.picker.color();
                let swapped = self.swapped;
                let (bg, fg) = if self.swapped {
                    (ink, paper)
                } else {
                    (paper, ink)
                };
                let opacity = self.strength;
                ui.canvas(
                    "Print preview",
                    Style {
                        width: Length::Px(poster_w),
                        height: Length::Px(h),
                        shrink: 0.,
                        ..Default::default()
                    },
                    false,
                    move |p, info| {
                        let b = info.bounds;
                        p.quad(Quad {
                            bounds: b,
                            color: bg.linear(),
                        })?;
                        let w = b.size.width;
                        let h = b.size.height;
                        let mid = Point::<Logical>::new(b.origin.x + w * 0.5, b.origin.y + h * 0.5);
                        let radius = w.min(h) * 0.33;
                        p.circle(
                            Point::new(mid.x + radius * 0.6, mid.y - radius * 0.18),
                            radius as f32,
                            coral.linear(),
                        )?;
                        for i in 0..18 {
                            let a = i as f64 * std::f64::consts::TAU / 18.;
                            let point = |r: f64| {
                                Point::new(
                                    mid.x - radius * 0.55 + r * a.cos(),
                                    mid.y + radius * 0.12 + r * a.sin(),
                                )
                            };
                            p.line(Line::new(
                                point(radius * 0.24),
                                point(radius),
                                radius as f32 * 0.146,
                                fg.alpha((opacity * 255.) as u8).linear(),
                            ))?;
                        }
                        Ok(())
                    },
                );
                ui.panel(
                    Panel::column()
                        .width(if compact { width } else { 306. })
                        .gap(10.),
                    |ui| {
                        ui.add(
                            Label::new("Mix your inks")
                                .font(font(29., 720))
                                .color(heading),
                        );
                        ui.add(&mut self.picker);
                        ui.label(format!("Ink opacity   {:.0}%", self.strength * 100.));
                        ui.add(Slider::new(&mut self.strength, 0.05..=1.).named("Ink opacity"));
                        ui.switch(&mut self.swapped, "Reverse paper and ink");
                        if ui.primary_button("Copy CSS colors").clicked() {
                            ui.copy_text(format!(
                                "--paper: {};\n--ink: {};\n--coral: {};",
                                bg.to_hex(),
                                fg.alpha((opacity * 255.) as u8).to_hex(),
                                coral.to_hex()
                            ));
                        }
                    },
                );
                if self.picker.color() != ink || self.swapped != swapped || self.strength != opacity
                {
                    ui.request_repaint();
                }
            });
        });
    }
}
/// Create the studio's scrollable root and paper-colored theme.
pub fn context() -> Context {
    let mut ctx = Context::new();
    ctx.root = Panel::column()
        .fill()
        .align(Align::Center)
        .scroll()
        .padding(24.);
    ctx.theme.colors.background = Color::rgb(0xf1eee8);
    ctx.theme.colors.accent = Color::rgb(0x4240ad);
    ctx.theme.colors.text = Color::rgb(0x27243a);
    ctx
}
#[test]
fn responsive() {
    for w in [360., 1080.] {
        let mut ctx = context();
        let mut app = Studio::default();
        let frame = ctx
            .frame(FrameInput::new(w, 720.), |ui| app.ui(ui))
            .unwrap();
        assert!(frame.stats.primitives > 18);
    }
}
