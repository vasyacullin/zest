use crate::{Result, gpu::Preview, model::Recipe};
use std::time::Duration;
use zest::{desktop::FrameRenderer, paint::Image as PaintImage, prelude::*};

const HOME: [f32; 2] = [-0.38, 0.55];

pub struct Viewport {
    pub preview: Preview,
    angles: [f32; 2],
    drag: Option<(Point<Logical>, [f32; 2])>,
    spin: bool,
    last: Option<Duration>,
}
impl Default for Viewport {
    fn default() -> Self {
        Self {
            preview: Preview::default(),
            angles: HOME,
            drag: None,
            spin: false,
            last: None,
        }
    }
}

impl Viewport {
    pub fn reset(&mut self) {
        self.angles = HOME;
        self.drag = None;
        self.spin = false;
    }

    pub fn show(
        &mut self,
        ui: &mut Ui<'_>,
        gpu: Option<&mut FrameRenderer>,
        room: Size<Logical>,
        recipe: Recipe,
    ) -> Result<Option<Response>> {
        let time = ui.time();
        ui.panel(
            Panel::row().height(44.0).padding_xy(12.0, 0.0).gap(14.0),
            |ui| {
                ui.switch(&mut self.spin, "Rotate");
                ui.spacer();
                if room.width >= 390.0 {
                    ui.caption("Drag to orbit");
                }
                if ui
                    .add(Button::new("Reset view").style(ButtonStyle::Quiet))
                    .clicked()
                {
                    self.reset();
                }
            },
        );
        if self.spin {
            let seconds = time
                .saturating_sub(self.last.unwrap_or(time))
                .as_secs_f32()
                .min(0.1);
            self.angles[0] = (self.angles[0] + seconds * 0.6).rem_euclid(std::f32::consts::TAU);
            ui.request_repaint_after(Duration::from_millis(16));
        }
        self.last = Some(time);
        let room = Size::new((room.width - 2.0).max(0.0), (room.height - 45.0).max(0.0));
        if room.width < 1.0 || room.height < 1.0 {
            return Ok(None);
        }
        let angles = self.angles;
        let texture = gpu
            .map(|gpu| self.preview.draw(gpu, room, ui.scale(), recipe, angles))
            .transpose()?;
        let style = Style {
            width: Length::Px(room.width as f32),
            height: Length::Px(room.height as f32),
            shrink: 0.0,
            ..Default::default()
        };
        let response = ui.panel(Panel::row().padding_xy(1.0, 0.0), |ui| {
            ui.canvas("Material viewport", style, true, move |p, info| {
                if let Some(id) = texture {
                    p.image(PaintImage::new(id, info.bounds))?;
                }
                let b = info.bounds;
                let origin = Point::new(b.origin.x + 32.0, b.origin.y + b.size.height - 32.0);
                let (a, b) = f64::from(angles[0]).sin_cos();
                let (c, d) = f64::from(angles[1]).sin_cos();
                for (x, y, ink) in [
                    (b, 0.0, 0xff7a82),
                    (-a * c, d, 0x69e1b2),
                    (a * d, c, 0x619bf7),
                ] {
                    let tip = Point::new(origin.x + x * 20.0, origin.y - y * 20.0);
                    p.line(Line::new(origin, tip, 1.7, Color::rgb(ink).linear()))?;
                    p.circle(tip, 3.0, Color::rgb(ink).linear())?;
                }
                p.circle(origin, 2.8, Color::WHITE.linear())
            })
        });
        if response.captured() {
            ui.set_cursor(Cursor::Grabbing);
        } else if response.hovered() {
            ui.set_cursor(Cursor::Grab);
        }
        if response.press_count() == Some(2) {
            self.reset();
        } else if let Some(start) = response.press_position() {
            self.drag = Some((start, self.angles));
            self.spin = false;
        }
        if let (Some((p, start)), Some(to)) = (self.drag, response.pointer_position()) {
            self.angles = [
                start[0] + (to.x - p.x) as f32 * 0.009,
                start[1] + (to.y - p.y) as f32 * 0.009,
            ];
        }
        if !response.captured() {
            self.drag = None;
        }
        for (key, index, delta) in [
            (Key::Left, 0, -0.08),
            (Key::Right, 0, 0.08),
            (Key::Up, 1, -0.08),
            (Key::Down, 1, 0.08),
        ] {
            if response.key_pressed(key) {
                self.angles[index] += delta;
            }
        }
        if response.key_pressed(Key::Home) {
            self.reset();
        }
        if self.angles != angles {
            ui.request_repaint();
        }
        Ok(Some(response))
    }
}
