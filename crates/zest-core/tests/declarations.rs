use zest_core::{
    FocusDirection, NodeKind, ReconcileError, Scene, Ui,
    semantics::{
        SemanticProperties, SemanticQuery, SemanticRange, SemanticRole as Role,
        SemanticValue as Value,
    },
};

#[test]
fn borrowed_labels_survive_source_reuse_and_nested_overlay_merges() {
    let mut scene = Scene::default();
    let mut ids = Vec::new();
    for prefix in ["☕", "Hello, 🐝", "", "б"] {
        ids.clear();
        let mut scratch = prefix.to_owned();
        let mut ui = scene.begin_update();
        let group = ui
            .region_with_ref("group", Role::Group, prefix, |ui, _| {
                scratch.clear();
                scratch.push('📂');
                ids.push(ui.button_ref("a", &scratch));
                ui.overlay("menu", |ui| {
                    let close = ui.leaf_ref(Role::Button, "close", "Закрыть");
                    assert!(
                        ui.set_semantics(&close, SemanticProperties::default().named("Dismiss"))
                    );
                    ids.push(close);
                    ui.overlay("tip", |ui| {
                        ids.push(ui.leaf_ref(Role::Label, "hint", "e\u{301}"));
                    });
                    ids.push(ui.button("file", "File"));
                });
                ids.push(ui.button_ref("end", "最後"));
            })
            .0;
        scratch.clear();
        ids.push(ui.overlay("other", |ui| ui.button_ref("ok", "OK")));
        scene.commit(ui).unwrap();
        assert_eq!(scene.label(&group), Some(prefix));
        for (id, label) in ids
            .iter()
            .zip(["📂", "Закрыть", "e\u{301}", "File", "最後", "OK"])
        {
            assert_eq!(scene.label(id), Some(label));
        }
        assert_eq!(
            scene.semantic_snapshot().node(&ids[1]).unwrap().name,
            "Dismiss"
        );
        assert_eq!(
            scene.roots(),
            [
                group,
                ids[1].clone(),
                ids[3].clone(),
                ids[2].clone(),
                ids[5].clone()
            ]
        );
    }
}

#[test]
fn borrowed_and_owned_declarations_are_interchangeable_across_partial_edits() {
    let mut scene = Scene::default();
    scene
        .update(|ui| {
            ui.container("root", |ui| {
                ui.push_id("data", |ui| ui.button("item", "Original"));
            });
        })
        .unwrap();
    let root = scene.roots()[0].clone();
    let id = scene.children(&root).unwrap()[0].clone();
    let revision = scene.structure_revision();
    assert!(scene.focus(&id));
    scene.take_paint_invalidation();

    let stats = scene
        .update(|ui| {
            assert_eq!(
                ui.container_ref("root", |ui| {
                    ui.push_id_ref("data", |ui| {
                        assert_eq!(ui.button_ref("item", "Original"), id)
                    });
                }),
                root
            );
        })
        .unwrap();
    assert_eq!(stats, Default::default());
    assert!(!scene.needs_paint());

    for label in ["", "An edited document", "x", "سريع 🚀"] {
        let stats = scene
            .update_children(&root, |ui| {
                ui.push_id_ref("data", |ui| {
                    assert_eq!(ui.leaf_ref(Role::Button, "item", label), id)
                });
            })
            .unwrap();
        assert_eq!(stats.updated, 1);
        assert_eq!(scene.label(&id), Some(label));
        assert_eq!(scene.focused(), Some(&id));
        assert_eq!(scene.structure_revision(), revision);
    }
    let duplicate = scene.update_children(&root, |ui| {
        ui.push_id_ref("data", |ui| {
            ui.button_ref("item", "new");
            ui.button("item", "duplicate");
        });
    });
    assert_eq!(duplicate, Err(ReconcileError::DuplicateId(id.clone())));
    assert_eq!(scene.label(&id), Some("سريع 🚀"));
}

#[test]
fn overlays_are_separate_window_paths_and_follow_normal_content() {
    let mut scene = Scene::default();
    let mut ui = Ui::default();
    let regular = ui.push_id("edit", |ui| ui.button("apply", "Open"));
    let (panel, (slider, floating)) = ui.container_with("panel", |ui, panel| {
        let slider = ui.leaf(Role::Slider, "gain", "Level");
        assert!(slider.is_descendant_of(panel));
        let range = SemanticRange::new(-1.0, 1.0, 0.45).unwrap();
        assert!(ui.set_semantics(
            &slider,
            SemanticProperties::default().value(Value::Range(range))
        ));
        let floating = ui.overlay("edit", |ui| ui.button("apply", "Close"));
        assert!(!floating.is_descendant_of(panel));
        (slider, floating)
    });
    let label = ui.leaf(Role::Label, "name", "Settings");
    assert!(ui.set_semantics(&floating, SemanticProperties::default().test_id("close")));
    scene.commit(ui).unwrap();
    assert_eq!(
        scene.roots(),
        [regular.clone(), panel, label, floating.clone()]
    );
    assert_eq!(slider.kind(), NodeKind::Leaf(Role::Slider));
    assert_eq!(regular.role(), Role::Button);
    let snapshot = scene.semantic_snapshot();
    assert_eq!(
        snapshot
            .find(SemanticQuery::new().test_id("close"))
            .unwrap()
            .id,
        floating
    );
    assert!(matches!(
        snapshot.node(&slider).unwrap().value,
        Some(Value::Range(_))
    ));
    for expected in [regular.clone(), slider, floating, regular] {
        assert!(scene.focus_next(FocusDirection::Forward, |_| true));
        assert_eq!(scene.focused(), Some(&expected));
    }
}

#[test]
fn partial_declarations_cannot_add_window_roots_or_escape_into_a_full_commit() {
    let mut scene = Scene::default();
    scene
        .update(|ui| {
            ui.container("root", |_| {});
        })
        .unwrap();
    let root = scene.roots()[0].clone();
    let result = scene.update_children(&root, |ui| {
        ui.overlay("escape", |ui| ui.button("button", "Button"));
    });
    assert!(matches!(result, Err(ReconcileError::OutsideScope(_))));
    let mut detached = Ui::default();
    scene
        .update_children(&root, |ui| {
            ui.button("orphan", "Orphan");
            detached = std::mem::take(ui);
        })
        .unwrap();
    assert!(matches!(
        scene.commit(detached),
        Err(ReconcileError::OutsideScope(_))
    ));
    assert_eq!(scene.roots(), [root]);
    assert_eq!(scene.stats().nodes, 1);
}

#[test]
fn role_change_replaces_the_instance_but_copy_changes_do_not() {
    let mut scene = Scene::default();
    scene
        .update(|ui| {
            ui.leaf(Role::Checkbox, "flag", "Muted");
        })
        .unwrap();
    let observed = scene
        .semantic_snapshot()
        .find_target(SemanticQuery::new().named("Muted"))
        .unwrap();
    assert!(observed.focus(&mut scene));
    scene
        .update(|ui| {
            ui.leaf(Role::Checkbox, "flag", "Quiet");
        })
        .unwrap();
    assert!(observed.is_live(&scene));
    scene
        .update(|ui| {
            ui.leaf(Role::Switch, "flag", "Quiet");
        })
        .unwrap();
    assert!(!observed.is_live(&scene));
    assert!(scene.focused().is_none());
}

#[test]
fn named_regions_remain_addressable_during_partial_updates() {
    let mut scene = Scene::default();
    let mut tree = Ui::default();
    let (row, label) = tree.region_with("entry", Role::Row, "Entry", |ui, id| {
        assert_eq!(ui.parent(), Some(id));
        ui.leaf(Role::Label, "key", "A")
    });
    assert!(row.is_within(&row));
    assert!(label.is_descendant_of(&row));
    scene.commit(tree).unwrap();
    scene.focus_next(FocusDirection::Forward, |_| true);
    assert_eq!(scene.focused(), Some(&row));
    let target = scene.semantic_snapshot().target(&label).unwrap();
    let stats = scene
        .update_children(&row, |ui| {
            ui.leaf(Role::Label, "key", "B");
        })
        .unwrap();
    assert_eq!((stats.created, stats.removed, stats.updated), (0, 0, 1));
    assert!(target.is_live(&scene));
    assert_eq!(scene.label(&label), Some("B"));
    assert_eq!(scene.focused(), Some(&row));
}
