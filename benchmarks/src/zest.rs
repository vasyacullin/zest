use frame_bench::{Adapter, Case, HEIGHT, Scene, WIDTH, run};
use std::{hint::black_box, time::Duration};
use zest::prelude::*;

struct Zest(Context);

impl Adapter for Zest {
    fn new(_: Case) -> Self {
        let mut ctx = Context::new();
        ctx.root = Panel::column().fill();
        ctx.theme.colors.background = Color::TRANSPARENT;
        Self(ctx)
    }

    fn frame(&mut self, scene: Scene, check: bool) {
        let mut input = FrameInput::new(WIDTH.into(), HEIGHT.into());
        input.time = Duration::from_secs_f64(scene.frame as f64 / 60.);
        let frame = self
            .0
            .frame(input, |ui| {
                if scene.is_canvas() {
                    let style = Style {
                        width: Length::Px(WIDTH),
                        height: Length::Px(HEIGHT),
                        ..Default::default()
                    };
                    ui.canvas("Grid", style, false, move |p, _| {
                        for cell in scene.all() {
                            let [x, y, w, h] = cell.bounds.map(f64::from);
                            p.quad(Quad {
                                bounds: Rect::from_xywh(x, y, w, h),
                                color: Color::rgb(cell.rgb).linear(),
                            })?;
                        }
                        Ok(())
                    });
                } else {
                    for row in 0..scene.rows() {
                        ui.panel_with(scene.row_id(row), Panel::row(), |ui, _| {
                            for cell in scene.cells(row) {
                                let [_, _, w, h] = cell.bounds;
                                let tile = Panel::column()
                                    .width(w)
                                    .height(h)
                                    .background(Color::rgb(cell.rgb));
                                let (response, _) = ui.region(
                                    cell.id,
                                    tile,
                                    SemanticRole::Button,
                                    SemanticProperties::default(),
                                    |_, _| (),
                                );
                                if response.clicked() {
                                    black_box(cell.id);
                                }
                            }
                        });
                    }
                }
            })
            .unwrap();
        black_box(&frame);
        if check {
            let quads = frame.display_list.quads();
            assert_eq!(frame.stats.primitives, quads.len());
            scene.verify(
                quads.iter().map(|q| {
                    let b = q.bounds;
                    (
                        [b.origin.x, b.origin.y, b.size.width, b.size.height].map(|n| n as f32),
                        q.color,
                    )
                }),
                |rgb| Color::rgb(rgb).linear(),
            );
        }
    }
}

fn main() {
    run::<Zest>();
}
