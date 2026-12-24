//! Compiled unchanged by the GPUI and gpui-fast packages.
use frame_bench::{Adapter, Case, HEIGHT, Scene, WIDTH, run};
use gpui::{
    AnyWindowHandle, AppContext, Bounds, Context, TestAppContext, Window, canvas, div, fill, point,
    prelude::*, px, rgb, size,
};
use std::{cell::Cell, hint::black_box, rc::Rc};

struct Grid(Rc<Cell<Scene>>);

impl Render for Grid {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let scene = self.0.get();
        if scene.is_canvas() {
            return canvas(
                |_, _, _| (),
                move |_, (), window, _| {
                    for cell in scene.all() {
                        let [x, y, w, h] = cell.bounds.map(px);
                        let bounds = Bounds::new(point(x, y), size(w, h));
                        window.paint_quad(fill(bounds, rgb(cell.rgb)));
                    }
                },
            )
            .size_full()
            .into_any_element();
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .children((0..scene.rows()).map(|row| {
                div()
                    .id(scene.row_id(row))
                    .flex()
                    .flex_row()
                    .children(scene.cells(row).map(|cell| {
                        let [_, _, w, h] = cell.bounds;
                        div()
                            .id(cell.id)
                            .w(px(w))
                            .h(px(h))
                            .bg(rgb(cell.rgb))
                            .on_click(move |_, _, _| {
                                black_box(cell.id);
                            })
                    }))
            }))
            .into_any_element()
    }
}

struct Gpui {
    cx: TestAppContext,
    window: AnyWindowHandle,
    data: Rc<Cell<Scene>>,
}

impl Adapter for Gpui {
    fn new(case: Case) -> Self {
        let mut cx = TestAppContext::single();
        let data = Rc::new(Cell::new(Scene { case, frame: 0 }));
        let window = cx.open_window(size(px(WIDTH), px(HEIGHT)), |_, _| Grid(data.clone()));
        let window = window.into();
        // GPUI's test display starts at 2x on Windows.
        cx.simulate_window_scale_factor_change(window, 1.);
        Self { cx, window, data }
    }

    fn frame(&mut self, scene: Scene, check: bool) {
        self.data.set(scene);
        self.cx
            .update_window(self.window, |_, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
                black_box(&window);
                if check {
                    assert_eq!(window.viewport_size(), size(px(WIDTH), px(HEIGHT)));
                    assert_eq!(window.scale_factor(), 1.);
                    scene.verify(
                        window.painted_quads().into_iter().map(|q| {
                            let b = q.bounds;
                            (
                                [b.origin.x.0, b.origin.y.0, b.size.width.0, b.size.height.0],
                                q.background,
                            )
                        }),
                        |n| rgb(n).into(),
                    );
                }
            })
            .unwrap();
    }
}

fn main() {
    run::<Gpui>();
}
