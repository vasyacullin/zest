//! One pixel buffer shared by a canvas and an ordinary image widget.
use crate::demo::{section, surface};
use zest::{paint::Image as PaintImage, prelude::*};

pub struct Spectrum {
    image: Option<ImageData>,
    x: u32,
    y: u32,
    fit: ImageFit,
}

impl Default for Spectrum {
    fn default() -> Self {
        Self {
            image: None,
            x: 295,
            y: 80,
            fit: ImageFit::Contain,
        }
    }
}

const WIDTH: u32 = 384;
const HEIGHT: u32 = 128;

fn color(x: u32, y: u32) -> Color {
    let hue = 6.0 * x as f32 / (WIDTH - 1) as f32;
    let light = 0.96 - 0.86 * y as f32 / (HEIGHT - 1) as f32;
    let saturation = 0.82;
    let channel = |n: f32| {
        let k = (n + hue * 2.0) % 12.0;
        let v =
            light - saturation * light.min(1.0 - light) * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0);
        (v * 255.0).round() as u8
    };
    Color([channel(0.0), channel(8.0), channel(4.0), 255])
}
fn generate() -> ImageData {
    let mut rgba = Vec::with_capacity((WIDTH * HEIGHT * 4) as usize);
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            rgba.extend_from_slice(&color(x, y).0);
        }
    }
    ImageData::from_rgba8(WIDTH, HEIGHT, rgba).unwrap()
}

impl Spectrum {
    pub fn ui(&mut self, ui: &mut Ui<'_>) {
        let image = self.image.get_or_insert_with(generate);
        let compact = ui.viewport().width < 540.;
        let height = if compact { 156. } else { 220. };
        ui.panel(surface(ui), |ui| {
            section(ui, "Sample a color");
            let texture = ui.image_id(image);
            let (x, y) = (self.x, self.y);
            let style = Style {
                height: Length::Px(height),
                shrink: 0.0,
                ..Default::default()
            };
            let response = ui.panel(Panel::column().height(height).clip_rounded(12.), |ui| {
                ui.canvas("Color spectrum", style, true, move |p, info| {
                    let b = info.bounds;
                    p.image(PaintImage::new(texture, b))?;
                    let center = Point::new(
                        b.origin.x + (f64::from(x) + 0.5) * b.size.width / f64::from(WIDTH),
                        b.origin.y + (f64::from(y) + 0.5) * b.size.height / f64::from(HEIGHT),
                    );
                    p.circle(center, 10.0, Color::BLACK.alpha(140).linear())?;
                    p.circle(center, 8.6, Color::WHITE.linear())?;
                    p.circle(center, 6.0, color(x, y).linear())
                })
            });
            if let (Some(p), Some(b)) = (response.pointer_position(), response.rect) {
                self.x =
                    (((p.x - b.origin.x) / b.size.width * f64::from(WIDTH)) as u32).min(WIDTH - 1);
                self.y = (((p.y - b.origin.y) / b.size.height * f64::from(HEIGHT)) as u32)
                    .min(HEIGHT - 1);
            }
            if response.key_pressed(Key::Right) {
                self.x = (x + 1).min(WIDTH - 1);
            }
            if response.key_pressed(Key::Left) {
                self.x = x.saturating_sub(1);
            }
            if response.key_pressed(Key::Down) {
                self.y = (y + 1).min(HEIGHT - 1);
            }
            if response.key_pressed(Key::Up) {
                self.y = y.saturating_sub(1);
            }
            if (x, y) != (self.x, self.y) {
                ui.request_repaint();
            }
            let picked = color(self.x, self.y);
            let [r, g, b, _] = picked.0;
            let hex = format!("#{r:02X}{g:02X}{b:02X}");
            ui.panel(Panel::row().wrap().gap(12.0), |ui| {
                ui.panel(
                    Panel::column()
                        .width(42.0)
                        .height(42.0)
                        .radius(9.0)
                        .background(picked)
                        .border(1.0, ui.theme().colors.border),
                    |_| {},
                );
                ui.add(Label::new(&hex).font(Font::new(18.0, 680)));
                if ui.viewport().width >= 540.0 {
                    ui.caption(format!("RGB   {r}   {g}   {b}"));
                }
                ui.spacer();
                if ui.button("Copy hex").clicked() {
                    ui.copy_text(&hex);
                }
            });
            ui.separator();
            let strip = Panel::row().wrap().gap(20.0);
            ui.panel(strip, |ui| {
                ui.panel(
                    Panel::column()
                        .padding(10.0)
                        .radius(8.0)
                        .background(ui.theme().colors.raised),
                    |ui| {
                        ui.add(
                            Image::new(image)
                                .alt("Spectrum thumbnail")
                                .fit(self.fit)
                                .radius(6.)
                                .size(142., if compact { 56. } else { 96. }),
                        );
                    },
                );
                ui.panel(Panel::column().gap(5.0), |ui| {
                    ui.caption("Thumbnail fit");
                    ui.panel(Panel::row().wrap().gap(10.0), |ui| {
                        ui.radio(&mut self.fit, ImageFit::Contain, "Contain");
                        ui.radio(&mut self.fit, ImageFit::Cover, "Cover");
                        ui.radio(&mut self.fit, ImageFit::Stretch, "Stretch");
                    });
                    let mut smooth = image.filter() == ImageFilter::Linear;
                    if ui.switch(&mut smooth, "Smooth sampling").changed() {
                        *image = image.clone().with_filter(if smooth {
                            ImageFilter::Linear
                        } else {
                            ImageFilter::Nearest
                        });
                        ui.request_repaint();
                    }
                });
            });
        });
        ui.caption("Drag or use the arrow keys. The picker and thumbnail share one 384 × 128 RGBA texture.");
    }
}
