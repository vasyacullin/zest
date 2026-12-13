use zest_core::{
    Scene,
    geometry::{Point, Size},
};
use zest_layout::{Grid, GridCell, LayoutTree, Length, Style, Track};
#[test]
fn nested_grid_uses_tracks_gaps_and_spans() {
    let mut scene = Scene::default();
    scene
        .update(|ui| {
            ui.container("grid", |ui| {
                for i in 0..3 {
                    ui.button(i.to_string(), "cell");
                }
            });
        })
        .unwrap();
    let root = &scene.roots()[0];
    let items = scene.children(root).unwrap();
    let mut tree = LayoutTree::default();
    tree.sync(&scene, |id| {
        if id == root {
            Style {
                grid: Some(Grid {
                    columns: &[Track::Px(50.), Track::Fr(1.)],
                    rows: &[Track::Px(20.), Track::Px(60.)],
                }),
                gap: 10.,
                width: Length::Px(200.),
                ..Default::default()
            }
        } else if id == &items[0] {
            Style {
                cell: GridCell {
                    row: 1,
                    column: 1,
                    columns: 2,
                    rows: 1,
                },
                ..Default::default()
            }
        } else {
            Style::default()
        }
    })
    .unwrap();
    let snapshot = tree.compute(Size::new(200., 100.)).unwrap().snapshot;
    assert_eq!(
        snapshot.bounds(&items[0]).unwrap().size,
        Size::new(200., 20.)
    );
    assert_eq!(
        snapshot.bounds(&items[2]).unwrap().origin,
        Point::new(60., 30.)
    );
    assert_eq!(
        snapshot.bounds(&items[2]).unwrap().size,
        Size::new(140., 60.)
    );
    assert!(
        Style {
            grid: Some(Grid {
                columns: &[Track::Fr(-1.)],
                rows: &[]
            }),
            ..Default::default()
        }
        .invalid_field()
        .is_some()
    );
}

#[test]
fn transformed_scroll_routes_only_the_unused_screen_delta_to_the_parent() {
    use zest_core::geometry::Affine;
    let mut scene = Scene::default();
    scene
        .update(|ui| {
            ui.container("outer", |ui| {
                ui.container("inner", |ui| {
                    ui.button("row", "row");
                });
            });
        })
        .unwrap();
    let outer = scene.roots()[0].clone();
    let inner = scene.children(&outer).unwrap()[0].clone();
    let row = scene.children(&inner).unwrap()[0].clone();
    let mut tree = LayoutTree::default();
    tree.sync(&scene, |id| Style {
        width: Length::Px(160.),
        height: Length::Px(if id == &outer {
            80.
        } else if id == &inner {
            120.
        } else {
            240.
        }),
        shrink: 0.,
        clip_children: id != &row,
        transform: if id == &inner {
            Affine::scale(2., 2.)
        } else {
            Affine::IDENTITY
        },
        ..Default::default()
    })
    .unwrap();
    let layout = tree.compute(Size::new(160., 80.)).unwrap().snapshot;
    let plan = layout
        .scroll_plan(&row, Point::new(0., 270.), None)
        .unwrap();
    assert_eq!(plan.adjustments.len(), 2);
    assert_eq!(plan.adjustments[0].widget, inner);
    assert_eq!(plan.adjustments[0].offset.y, 120.);
    assert_eq!(plan.adjustments[1].widget, outer);
    assert_eq!(plan.adjustments[1].offset.y, 30.);
    assert_eq!(plan.remaining, Point::new(0., 0.));
}
