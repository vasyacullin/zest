use zest_core::{
    FocusDirection, NodeKind, ReconcileError, Scene, Ui,
    semantics::{
        SemanticProperties, SemanticQuery, SemanticRange, SemanticRole as Role,
        SemanticValue as Value,
    },
};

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
