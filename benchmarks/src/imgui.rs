use dear_imgui_rs::{Condition, Context, WindowFlags, draw::ImColor32};
use frame_bench::{Adapter, Case, HEIGHT, Scene, WIDTH, run};
use std::hint::black_box;

struct DearImGui(Context);

fn color(rgb: u32) -> ImColor32 {
    let [_, r, g, b] = rgb.to_be_bytes();
    ImColor32::from_rgb(r, g, b)
}

impl Adapter for DearImGui {
    fn new(_: Case) -> Self {
        let mut ctx = Context::create();
        ctx.set_ini_filename::<std::path::PathBuf>(None).unwrap();
        ctx.io_mut().set_display_size([WIDTH, HEIGHT]);
        ctx.io_mut().set_delta_time(1. / 60.);
        ctx.font_atlas()
            .try_claim_legacy_renderer()
            .unwrap()
            .build();
        let style = ctx.style_mut();
        style.set_window_padding([0.; 2]);
        style.set_window_rounding(0.);
        style.set_window_border_size(0.);
        style.set_item_spacing([0.; 2]);
        Self(ctx)
    }

    fn frame(&mut self, scene: Scene, check: bool) {
        let ui = self.0.frame();
        if scene.is_canvas() {
            let draw = ui.get_background_draw_list();
            for cell in scene.all() {
                let [x, y, w, h] = cell.bounds;
                draw.add_rect([x, y], [x + w, y + h], color(cell.rgb))
                    .filled(true)
                    .build();
            }
        } else {
            ui.window("Grid")
                .position([0., 0.], Condition::Always)
                .size([WIDTH, HEIGHT], Condition::Always)
                .flags(
                    WindowFlags::NO_DECORATION
                        | WindowFlags::NO_BACKGROUND
                        | WindowFlags::NO_SAVED_SETTINGS
                        | WindowFlags::NO_MOVE,
                )
                .build(|| {
                    ui.with_window_draw_list(|draw| {
                        for row in 0..scene.rows() {
                            for (col, cell) in scene.cells(row).enumerate() {
                                if col != 0 {
                                    ui.same_line();
                                }
                                let _id = ui.push_id(cell.id as i32);
                                let [_, _, w, h] = cell.bounds;
                                if ui.invisible_button("##cell", [w, h]) {
                                    black_box(cell.id);
                                }
                                draw.add_rect(
                                    ui.item_rect_min(),
                                    ui.item_rect_max(),
                                    color(cell.rgb),
                                )
                                .filled(true)
                                .build();
                            }
                        }
                    });
                })
                .unwrap();
        }
        let data = self.0.render_legacy();
        black_box(&data);
        if check {
            let n = scene.rows() * scene.columns();
            assert_eq!(data.total_vtx_count(), 4 * n);
            assert_eq!(data.total_idx_count(), 6 * n);
            let mut rects = Vec::with_capacity(n);
            for list in data.draw_lists() {
                let (quads, tail) = list.vtx_buffer().as_chunks::<4>();
                assert!(tail.is_empty());
                for v in quads {
                    let [x, y] = v[0].pos;
                    let [x1, y1] = v[2].pos;
                    assert_eq!(v[1].pos, [x1, y]);
                    assert_eq!(v[3].pos, [x, y1]);
                    assert!(v.iter().all(|p| p.col == v[0].col));
                    rects.push(([x, y, x1 - x, y1 - y], v[0].col));
                }
            }
            scene.verify(rects, |rgb| color(rgb).to_bits());
        }
    }
}

fn main() {
    run::<DearImGui>();
}
