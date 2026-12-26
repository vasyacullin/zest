use super::*;

fn scene() -> Scene {
    let mut scene = Scene::default();
    scene
        .update(|ui| {
            ui.container_ref("outer", |ui| {
                ui.container_ref("inner", |ui| {
                    ui.button_ref("leaf", "Leaf");
                });
            });
        })
        .unwrap();
    scene
}

fn sync(tree: &mut LayoutTree, scene: &Scene, offset: f64, round: bool) {
    let root = &scene.roots()[0];
    tree.sync(scene, |id| {
        let outer = id == root;
        Style {
            width: Length::Px(100.),
            height: Length::Px(if outer { 50. } else { 120. }),
            shrink: 0.,
            clip_children: id.kind().is_container(),
            clip_radius: if round { 8. } else { 0. },
            scroll_offset: Point::new(0., if outer { offset } else { 0. }),
            ..Default::default()
        }
    })
    .unwrap();
}

fn frame(tree: &mut LayoutTree, scene: &Scene, offset: f64, round: bool) -> LayoutSnapshot {
    sync(tree, scene, offset, round);
    tree.compute(Size::new(150., 80.)).unwrap().snapshot
}

#[test]
fn two_slots_recycle_geometry_and_masks_while_the_previous_frame_is_alive() {
    let scene = scene();
    let mut tree = LayoutTree::default();
    let mut addresses = [None; 2];
    let mut previous: Option<LayoutSnapshot> = None;
    for i in 0..12 {
        let offset = i as f64 + 0.5;
        let now = frame(&mut tree, &scene, offset, true);
        let inner = &now.boxes()[1];
        let storage = (
            Arc::as_ptr(&now.0),
            now.boxes().as_ptr(),
            inner.rounded_clips.as_ptr(),
        );
        assert_eq!(*addresses[i % 2].get_or_insert(storage), storage);
        assert_eq!(inner.bounds.origin.y, -offset);
        assert_eq!(inner.rounded_clips[1].bounds, inner.bounds);
        assert!(Arc::ptr_eq(
            &inner.rounded_clips,
            &now.boxes()[2].rounded_clips
        ));
        if let Some(old) = previous.replace(now) {
            assert_eq!(old.boxes()[1].bounds.origin.y, 1. - offset);
            assert_eq!(old.boxes()[1].rounded_clips[1].bounds.origin.y, 1. - offset);
        }
    }
    assert_ne!(addresses[0], addresses[1]);
    assert!(tree.snapshots.spare.is_some());
    tree.trim_memory();
    assert!(tree.snapshots.spare.is_none());
    assert!(tree.snapshot().unwrap().same_snapshot(&previous.unwrap()));
    sync(&mut tree, &scene, 1., false);
    assert!(tree.snapshot().is_none());
    tree.trim_memory();
    assert!(tree.snapshots.current.is_none());
    let clean = frame(&mut tree, &scene, 1., false);
    assert!(clean.boxes().iter().all(|b| b.rounded_clips.is_empty()));
}

#[test]
fn snapshots_and_separately_retained_clip_handles_are_never_rewritten() {
    let scene = scene();
    let mut tree = LayoutTree::default();
    let retained: Vec<_> = (0..5)
        .map(|i| frame(&mut tree, &scene, i as f64, true))
        .collect();
    let detached = frame(&mut tree, &scene, 6., true).boxes()[2]
        .rounded_clips
        .clone();
    let changed = frame(&mut tree, &scene, 15., true);
    assert_eq!(detached[1].bounds.origin.y, -6.);
    assert_eq!(changed.boxes()[2].rounded_clips[1].bounds.origin.y, -15.);
    assert!(!Arc::ptr_eq(&detached, &changed.boxes()[2].rounded_clips));
    drop(changed);
    let weak = Arc::downgrade(&tree.snapshot().unwrap().0);
    let clean = frame(&mut tree, &scene, 20., false);
    assert!(weak.upgrade().is_none());
    assert!(clean.boxes()[1].rounded_clips.is_empty());
    for (i, old) in retained.iter().enumerate() {
        assert_eq!(old.boxes()[2].rounded_clips[1].bounds.origin.y, -(i as f64));
        assert_eq!(old.boxes()[1].bounds.origin.y, -(i as f64));
    }
}

#[test]
fn failed_projection_never_exposes_partial_boxes_and_recovers_from_stale_slots() {
    let scene = scene();
    let mut tree = LayoutTree::default();
    let good = frame(&mut tree, &scene, 1., true);
    drop(frame(&mut tree, &scene, 2., true));
    tree.sync(&scene, |id| Style {
        transform: if id.kind().is_container() {
            Affine::translation(f64::MAX, 0.)
        } else {
            Affine::IDENTITY
        },
        width: Length::Px(90.),
        height: Length::Px(30.),
        ..Default::default()
    })
    .unwrap();
    assert!(matches!(
        tree.compute(Size::new(150., 80.)),
        Err(LayoutError::InvalidGeometry(_))
    ));
    assert!(tree.snapshot().is_none());
    let recovered = frame(&mut tree, &scene, 1., true);
    assert_eq!(good.boxes(), recovered.boxes());
    assert!(!good.same_snapshot(&recovered));
}

#[test]
fn pooled_and_fresh_boxes_match_after_reorder_growth_and_clipping_changes() {
    let mut scene = Scene::default();
    let mut pooled = LayoutTree::default();
    let mut previous = None;
    for i in 0..24 {
        scene
            .update(|ui| {
                for position in 0..(i % 5) {
                    let key = (position + i) % 7;
                    ui.container(key.to_string(), |ui| {
                        ui.button_ref("first", "Row");
                        if i % 3 != 1 {
                            ui.button_ref("second", "Extra");
                        }
                    });
                }
            })
            .unwrap();
        let offset = (i * 3) as f64;
        let mut reference = LayoutTree::default();
        let build = |tree: &mut LayoutTree| {
            if scene.roots().is_empty() {
                tree.sync(&scene, |_| Style::default()).unwrap();
                tree.compute(Size::new(0., 0.)).unwrap().snapshot
            } else {
                frame(tree, &scene, offset, i % 3 != 0)
            }
        };
        let reused = build(&mut pooled);
        let fresh = build(&mut reference);
        assert_eq!(reused.boxes(), fresh.boxes());
        assert!(
            reused
                .scrollable_boxes()
                .eq(fresh.boxes().iter().filter(|node| {
                    node.scroll.max_offset.x > 0. || node.scroll.max_offset.y > 0.
                }))
        );
        assert!(reused.changes_since(&fresh).is_empty());
        drop(previous.replace(reused));
    }
    assert!(previous.unwrap().same_snapshot(pooled.snapshot().unwrap()));
}
