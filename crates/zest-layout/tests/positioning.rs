use zest_core::{
    Scene,
    geometry::{Point, Size},
};
use zest_layout::{Axis, LayoutTree, Length, ScrollMetrics, Style};

#[test]
fn wrapped_items_advance_rows_and_overlay_does_not_take_space() {
    let mut scene = Scene::default();
    scene
        .update(|ui| {
            ui.container("bar", |ui| {
                for i in 0..3 {
                    ui.button(i.to_string(), i.to_string());
                }
                ui.button("badge", "Badge");
            });
        })
        .unwrap();
    let root = &scene.roots()[0];
    let items = scene.children(root).unwrap();
    let mut layout = LayoutTree::default();
    layout
        .sync(&scene, |id| {
            if id == root {
                Style {
                    axis: Axis::Row,
                    wrap: true,
                    width: Length::Px(140.0),
                    ..Default::default()
                }
            } else {
                Style {
                    width: Length::Px(70.0),
                    height: Length::Px(30.0),
                    shrink: 0.0,
                    absolute: (id == &items[3]).then_some(Point::new(95.0, 7.0)),
                    ..Default::default()
                }
            }
        })
        .unwrap();
    let frame = layout.compute(Size::new(260.0, 160.0)).unwrap().snapshot;
    for (id, (x, y)) in items
        .iter()
        .zip([(0.0, 0.0), (70.0, 0.0), (0.0, 30.0), (95.0, 7.0)])
    {
        assert_eq!(frame.bounds(id).unwrap().origin, Point::new(x, y));
    }
    assert_eq!(
        frame.hit_test(Point::new(133.0, 17.0), |_| true),
        Some(&items[3])
    );
    assert!(
        Style {
            absolute: Some(Point::new(f64::NAN, 0.0)),
            ..Default::default()
        }
        .invalid_field()
        .is_some()
    );
}

#[test]
fn scroll_deltas_split_between_inner_and_outer_on_both_axes() {
    let inner = ScrollMetrics {
        offset: Point::new(10.0, 35.0),
        max_offset: Point::new(25.0, 40.0),
    };
    assert_eq!(
        inner.consume(Point::new(-15.0, 12.0)),
        Some((Point::new(0.0, 40.0), Point::new(-5.0, 7.0)))
    );
    assert!(inner.consume(Point::new(0.0, f64::NAN)).is_none());
    let invalid = ScrollMetrics {
        offset: Point::new(100.0, 0.0),
        ..inner
    };
    assert!(invalid.consume(Point::new(-1.0, 0.0)).is_none());
}
