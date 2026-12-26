use super::*;
use std::collections::HashSet;

#[test]
fn structure_revision_tracks_order_across_full_and_partial_updates() {
    let mut scene = Scene::default();
    assert_ne!(
        scene.structure_revision(),
        Scene::default().structure_revision()
    );
    let empty = scene.structure_revision();
    scene.update(|_| {}).unwrap();
    assert_eq!(scene.structure_revision(), empty);
    scene
        .update(|ui| {
            ui.container("list", |ui| {
                ui.button("a", "A");
                ui.button("b", "B");
            });
        })
        .unwrap();
    let root = scene.roots()[0].clone();
    let first = scene.structure_revision();
    assert_ne!(first, empty);
    scene
        .update_children(&root, |ui| {
            ui.button("a", "New label");
            ui.button("b", "B");
        })
        .unwrap();
    scene.set_enabled(&root, false);
    assert_eq!(scene.structure_revision(), first);

    // A second update before the first invalidation is drained must still
    // invalidate consumers that already processed the first hierarchy.
    scene
        .update_children(&root, |ui| {
            ui.button("b", "B");
            ui.button("a", "A");
        })
        .unwrap();
    let reordered = scene.structure_revision();
    assert_ne!(first, reordered);
    assert!(scene.take_paint_invalidation().structure_changed);
    assert!(
        scene
            .update_children(&root, |ui| {
                ui.button("a", "A");
                ui.button("a", "Duplicate");
            })
            .is_err()
    );
    assert_eq!(scene.structure_revision(), reordered);
    scene.update_children(&root, |_| {}).unwrap();
    assert_ne!(scene.structure_revision(), reordered);
}

#[test]
fn overlay_order_survives_inline_and_detailed_values() -> Result<(), ReconcileError> {
    use semantics::{SemanticProperties, SemanticRole, SemanticValue};

    let mut scene = Scene::default();
    let mut focused = None;
    for (count, detailed) in [(1, false), (4, true), (0, true), (0, false), (2, false)] {
        let declare = |ui: &mut Ui| {
            let choice = ui.overlay("tools", |ui| {
                let choice = ui.leaf_ref(SemanticRole::Checkbox, "all", "All");
                ui.button_ref("cancel", "Cancel");
                choice
            });
            let mut properties = SemanticProperties::default().value(SemanticValue::Mixed);
            if detailed {
                properties = properties.test_id("group");
            }
            assert!(ui.set_semantics(&choice, properties));
            for i in 0..count {
                ui.button(i.to_string(), "Page");
            }
        };
        scene.update(declare)?;
        assert_eq!(scene.update(declare)?, UpdateStats::default());
        check_hierarchy(&scene);
        let id = scene.roots()[count].clone();
        if focused.is_none() {
            assert!(scene.focus(&id));
            focused = Some(id.clone());
        }
        assert_eq!(scene.focused(), focused.as_ref());
        let snapshot = scene.semantic_snapshot();
        let item = snapshot.node(&id).unwrap();
        assert_eq!(item.value, Some(SemanticValue::Mixed));
        assert_eq!(item.test_id.as_deref(), detailed.then_some("group"));
        assert_eq!(scene.label(&scene.roots()[count + 1]), Some("Cancel"));
    }
    Ok(())
}

#[test]
fn a_replaced_builder_keeps_its_own_sibling_order() -> Result<(), ReconcileError> {
    let mut scene = Scene::default();
    scene.update(|ui| {
        ui.container_ref("discarded", |ui| {
            *ui = Ui::default();
            ui.button_ref("a", "A");
            ui.button_ref("b", "B");
        });
        ui.button_ref("c", "C");
    })?;
    assert_eq!(scene.roots().len(), 3);
    check_hierarchy(&scene);
    Ok(())
}

#[test]
fn hierarchy_buffers_follow_a_sliding_window_and_release_unused_space() -> Result<(), ReconcileError>
{
    fn rows(ui: &mut Ui, keys: &[&str]) {
        for &key in keys {
            ui.container_ref(key, |ui| {
                ui.button_ref("select", key);
            });
        }
    }

    let mut scene = Scene::default();
    scene.update(|ui| {
        ui.container_ref("list", |ui| rows(ui, &["a", "b", "c", "d"]));
        ui.button_ref("other", "Other");
    })?;
    let list = scene.roots()[0].clone();
    let original = scene.children(&list).unwrap().to_vec();
    let list_storage = scene.children(&list).unwrap().as_ptr();
    let mut cells = original
        .iter()
        .map(|id| scene.children(id).unwrap().as_ptr())
        .collect::<Vec<_>>();
    let focused = scene.children(&original[1]).unwrap()[0].clone();
    assert!(scene.focus(&focused));
    scene.clear_paint_invalidation();

    scene.update_children(&list, |ui| rows(ui, &["b", "c", "d", "e"]))?;
    let next = scene.children(&list).unwrap();
    assert_eq!(next.as_ptr(), list_storage);
    assert_eq!(&next[..3], &original[1..]);
    // The entering row can reuse the one outgoing row's child buffer.
    cells.rotate_left(1);
    for (row, cell) in next.iter().zip(cells) {
        assert_eq!(scene.children(row).unwrap().as_ptr(), cell);
    }
    assert!(scene.children(&original[0]).is_none());
    assert_eq!(scene.focused(), Some(&focused));
    assert!(scene.state(&list).unwrap().paint_dirty());
    assert!(!scene.state(&scene.roots()[1]).unwrap().paint_dirty());
    check_hierarchy(&scene);

    scene.update_children(&list, |ui| rows(ui, &["d", "b"]))?;
    assert_eq!(
        scene.children(&list).unwrap(),
        &[original[3].clone(), original[1].clone()]
    );
    assert_eq!(scene.focused(), Some(&focused));
    check_hierarchy(&scene);
    scene.update_children(&list, |_| {})?;
    assert!(scene.focused().is_none());
    assert!(scene.children(&list).unwrap().is_empty());
    let pending = scene.paint_invalidation();
    scene.trim_memory();
    assert_eq!(scene.children[&Some(list)].capacity(), 0);
    assert_eq!(scene.paint_invalidation(), pending);
    check_hierarchy(&scene);
    Ok(())
}

#[test]
fn scrolling_reuses_shifted_scopes_and_preserves_focus() -> Result<(), ReconcileError> {
    fn window(ui: &mut Ui, keys: &[&str]) -> Vec<WidgetId> {
        let mut rows = Vec::new();
        ui.container_ref("list", |ui| {
            ui.button_ref("pinned", "Pinned");
            // The spacer between pinned and visible rows changes too.
            ui.container_ref(&format!("gap:{}", keys[0]), |_| {});
            for &key in keys {
                ui.push_id_ref(key, |ui| rows.push(ui.button_ref("select", key)));
            }
        });
        rows
    }

    let mut scene = Scene::default();
    let mut ui = scene.begin_update();
    let first = window(&mut ui, &["a", "b", "c", "d"]);
    scene.commit(ui)?;
    assert!(scene.focus(&first[2]));

    let mut ui = scene.begin_update();
    let second = window(&mut ui, &["b", "c", "d", "e"]);
    for (a, b) in first[1..].iter().zip(&second) {
        assert!(Arc::ptr_eq(&a.0, &b.0));
    }
    let stats = scene.commit(ui)?;
    assert_eq!((stats.created, stats.removed, stats.updated), (2, 2, 3));
    assert_eq!(scene.focused(), Some(&second[1]));

    let mut ui = scene.begin_update();
    let back = window(&mut ui, &["a", "b", "c", "d"]);
    for (a, b) in second[..3].iter().zip(&back[1..]) {
        assert!(Arc::ptr_eq(&a.0, &b.0));
    }
    assert_eq!(scene.commit(ui)?, stats);
    let revision = scene.structure_revision();
    let mut ui = scene.begin_update();
    window(&mut ui, &["b", "c", "d", "c"]);
    assert_eq!(
        scene.commit(ui),
        Err(ReconcileError::DuplicateId(first[2].clone()))
    );
    assert_eq!(scene.structure_revision(), revision);
    assert_eq!(scene.focused(), Some(&first[2]));
    check_hierarchy(&scene);
    Ok(())
}

#[test]
fn full_declarations_reuse_order_and_identities_without_retaining_metadata() {
    use semantics::SemanticProperties;

    fn build(ui: &mut Ui, label: &str) -> WidgetId {
        let id = ui.push_id("toolbar", |ui| ui.button("action", label));
        ui.overlay("menu", |ui| ui.button("dismiss", "Close"));
        id
    }

    let mut scene = Scene::default();
    scene
        .update(|ui| {
            let id = build(ui, "Open");
            assert!(ui.set_semantics(&id, SemanticProperties::default().named("Open file")));
        })
        .unwrap();
    let id = scene.roots()[0].clone();
    let revision = scene.structure_revision();
    let order = scene.roots().as_ptr();
    let storage = scene.reusable.declarations.as_ptr();
    assert!(scene.focus(&id));
    assert!(scene.set_hovered(&id, true));
    scene.take_paint_invalidation();

    let mut ui = scene.begin_update();
    assert!(ui.parent().is_none());
    assert!(!ui.set_semantics(&id, SemanticProperties::default()));
    let next = build(&mut ui, "Open");
    assert!(Arc::ptr_eq(&id.0, &next.0));
    assert_eq!(scene.commit(ui).unwrap().updated, 1);
    assert!(
        !scene.needs_paint(),
        "metadata alone must not trigger paint"
    );
    assert_eq!(scene.semantic_snapshot().node(&id).unwrap().name, "Open");
    assert_eq!(scene.roots().as_ptr(), order);
    assert_eq!(scene.reusable.declarations.as_ptr(), storage);

    let stats = scene
        .update(|ui| {
            build(ui, "Save");
        })
        .unwrap();
    assert_eq!(
        stats,
        UpdateStats {
            updated: 1,
            ..Default::default()
        }
    );
    assert_eq!(
        scene.take_paint_invalidation().widgets,
        std::slice::from_ref(&id)
    );
    assert_eq!(scene.structure_revision(), revision);
    scene.trim_memory();
    assert_eq!(scene.reusable.declarations.capacity(), 0);
    assert_eq!(scene.focused(), Some(&id));
    assert!(scene.state(&id).unwrap().hovered());
    assert_eq!(
        scene
            .update(|ui| {
                build(ui, "Save");
            })
            .unwrap(),
        UpdateStats::default()
    );
    check_hierarchy(&scene);
}

#[test]
fn sparse_updates_dirty_only_changed_labels_including_overlays() -> Result<(), ReconcileError> {
    use semantics::{SemanticProperties, SemanticRole, SemanticValue};

    let mut scene = Scene::default();
    let declare = |first, mixed, last| {
        move |ui: &mut Ui| {
            ui.overlay("menu", |ui| ui.button("close", last));
            ui.button_ref("a", first);
            ui.button("b", "Stable");
            let choice = ui.leaf_ref(SemanticRole::Checkbox, "c", "All");
            if mixed {
                assert!(ui.set_semantics(
                    &choice,
                    SemanticProperties::default().value(SemanticValue::Mixed)
                ));
            }
            ui.button_ref("d", "Stable");
        }
    };
    scene.update(declare("A", false, "Close"))?;
    let roots = scene.roots().to_vec();
    let revision = scene.structure_revision();
    for (first, mixed, last, updates, dirty) in [
        ("Änderung", false, "Close", 1, &[0][..]),
        ("Änderung", true, "Close", 1, &[]),
        ("Änderung", true, "完了", 1, &[4]),
        ("A", true, "Close", 2, &[0, 4]),
        ("A", false, "Close", 1, &[]),
    ] {
        scene.clear_paint_invalidation();
        let stats = scene.update(declare(first, mixed, last))?;
        assert_eq!(
            stats,
            UpdateStats {
                updated: updates,
                ..Default::default()
            }
        );
        assert_eq!(scene.structure_revision(), revision);
        assert_eq!(scene.label(&roots[0]), Some(first));
        assert_eq!(scene.label(&roots[4]), Some(last));
        assert_eq!(
            scene.semantic_snapshot().node(&roots[2]).unwrap().value,
            mixed.then_some(SemanticValue::Mixed)
        );
        for (i, id) in roots.iter().enumerate() {
            assert_eq!(scene.state(id).unwrap().paint_dirty(), dirty.contains(&i));
        }
        assert!(scene.reusable.declarations.is_empty());
        assert!(scene.reusable.overlays.is_empty());
        assert!(scene.reusable.labels.is_empty());
        scene.clear_paint_invalidation();
        assert_eq!(
            scene.update(declare(first, mixed, last))?,
            UpdateStats::default()
        );
        assert!(!scene.needs_paint());
    }
    Ok(())
}

#[test]
fn duplicate_at_the_end_of_a_warm_update_rolls_back_the_whole_declaration() {
    let mut scene = Scene::default();
    scene
        .update(|ui| {
            ui.button("a", "A");
            ui.button("b", "B");
            ui.button("c", "C");
        })
        .unwrap();
    let roots = scene.roots().to_vec();
    let revision = scene.structure_revision();
    assert!(scene.focus(&roots[2]));
    scene.take_paint_invalidation();
    let fault = scene.update(|ui| {
        ui.button("a", "Edited");
        ui.button("b", "B");
        ui.button("a", "Duplicate");
    });
    assert_eq!(fault, Err(ReconcileError::DuplicateId(roots[0].clone())));
    assert_eq!(scene.label(&roots[0]), Some("A"));
    assert_eq!(scene.focused(), Some(&roots[2]));
    assert_eq!(scene.roots(), roots);
    assert_eq!(scene.structure_revision(), revision);
    assert!(!scene.needs_paint());
}

#[test]
fn detached_full_declarations_validate_against_the_destination_scene_and_revision() {
    fn declare(ui: &mut Ui, label: &str) {
        ui.container("root", |ui| {
            ui.button("value", label);
        });
    }

    let mut scene = Scene::default();
    scene.update(|ui| declare(ui, "before")).unwrap();
    let mut detached = scene.begin_update();
    declare(&mut detached, "after");
    let root = scene.roots()[0].clone();
    let button = scene.children(&root).unwrap()[0].clone();
    let stale = scene.entities[&button];
    scene.update_children(&root, |_| {}).unwrap();
    scene
        .update_children(&root, |ui| {
            ui.button("value", "recreated");
        })
        .unwrap();
    assert_ne!(scene.entities[&button], stale);
    assert_eq!(scene.commit(detached).unwrap().updated, 1);
    assert_eq!(scene.label(&button), Some("after"));
    check_hierarchy(&scene);

    let mut other = Scene::default();
    other
        .update(|ui| {
            ui.button("other", "Other");
        })
        .unwrap();
    let mut foreign = scene.begin_update();
    declare(&mut foreign, "moved");
    let stats = other.commit(foreign).unwrap();
    assert_eq!(
        stats,
        UpdateStats {
            created: 2,
            updated: 0,
            removed: 1
        }
    );
    assert_eq!(other.label(&button), Some("moved"));
    assert_eq!(scene.label(&button), Some("after"));
    check_hierarchy(&other);
}

#[test]
fn removing_a_subtree_drops_old_identity_paths_before_the_next_full_update() {
    let mut scene = Scene::default();
    scene
        .update(|ui| {
            ui.container("root", |ui| {
                ui.button("item", "Value");
            });
        })
        .unwrap();
    let root = scene.roots()[0].clone();
    let key = Arc::downgrade(&scene.children(&root).unwrap()[0].0);
    scene.update_children(&root, |_| {}).unwrap();
    assert!(key.upgrade().is_none());
    let stats = scene
        .update(|ui| {
            ui.container("root", |_| {});
        })
        .unwrap();
    assert_eq!(stats, UpdateStats::default());
    check_hierarchy(&scene);
}

fn check_hierarchy(scene: &Scene) {
    let mut visited = HashSet::new();
    let mut pending = vec![None];
    while let Some(parent) = pending.pop() {
        let children = match &parent {
            None => scene.roots(),
            Some(id) => scene.children(id).expect("existing container"),
        };
        for (order, id) in children.iter().enumerate() {
            assert!(visited.insert(id.clone()), "each node occurs exactly once");
            let node = scene.world.get::<Node>(scene.entities[id]).unwrap();
            assert_eq!(node.parent, parent);
            assert_eq!(node.metadata.order(), order);
            if id.kind() == NodeKind::Container {
                assert!(scene.children.contains_key(&Some(id.clone())));
                pending.push(Some(id.clone()));
            } else {
                assert_eq!(scene.children(id), Some(&[][..]));
            }
        }
    }
    assert_eq!(visited.len(), scene.entities.len());
    for id in scene.children.keys().flatten() {
        assert!(visited.contains(id), "no stale container entries");
        assert_eq!(id.kind(), NodeKind::Container);
    }
}

struct Fixture {
    scene: Scene,
    outer: WidgetId,
    target: WidgetId,
    first: WidgetId,
    nested: WidgetId,
    leaf: WidgetId,
    sibling: WidgetId,
    other: WidgetId,
}

fn fixture() -> Fixture {
    let mut scene = Scene::default();
    let (mut outer, mut target, mut first, mut nested, mut leaf, mut sibling, mut other) =
        (None, None, None, None, None, None, None);
    scene
        .update(|ui| {
            ui.push_id("window", |ui| {
                outer = Some(ui.container("outer", |ui| {
                    ui.push_id("scope", |ui| {
                        target = Some(ui.container("tools", |ui| {
                            first = Some(ui.button("first", "First"));
                            nested = Some(ui.container("nested", |ui| {
                                ui.push_id("items", |ui| {
                                    leaf = Some(ui.button("leaf", "Leaf"));
                                });
                            }));
                        }));
                    });
                    sibling = Some(ui.button("status", "Ready"));
                }));
                other = Some(ui.container("other", |ui| {
                    ui.button("first", "Other branch");
                }));
            });
        })
        .unwrap();
    check_hierarchy(&scene);
    Fixture {
        scene,
        outer: outer.unwrap(),
        target: target.unwrap(),
        first: first.unwrap(),
        nested: nested.unwrap(),
        leaf: leaf.unwrap(),
        sibling: sibling.unwrap(),
        other: other.unwrap(),
    }
}

#[test]
fn scoped_update_preserves_ancestors_siblings_ids_and_interaction() {
    let mut f = fixture();
    let before = f.scene.entities.clone();
    let roots = f.scene.roots().to_vec();
    let outer_children = f.scene.children(&f.outer).unwrap().to_vec();
    let first_entity = before[&f.first];
    f.scene.focus(&f.first);
    f.scene.set_hovered(&f.sibling, true);
    let stats = f
        .scene
        .update_children(&f.target, |ui| {
            ui.container("nested", |ui| {
                ui.push_id("items", |ui| {
                    assert_eq!(ui.button("leaf", "Leaf"), f.leaf);
                });
            });
            assert_eq!(ui.button("first", "Renamed"), f.first);
        })
        .unwrap();
    assert_eq!(
        stats,
        UpdateStats {
            updated: 2,
            ..UpdateStats::default()
        }
    );
    assert_eq!(f.scene.entities, before);
    assert_eq!(f.scene.entities[&f.first], first_entity);
    assert_eq!(f.scene.focused(), Some(&f.first));
    assert!(f.scene.state(&f.first).unwrap().focused());
    assert!(f.scene.state(&f.sibling).unwrap().hovered());
    assert_eq!(f.scene.label(&f.sibling), Some("Ready"));
    assert_eq!(f.scene.label(&f.first), Some("Renamed"));
    assert_eq!(f.scene.roots(), roots);
    assert_eq!(f.scene.children(&f.outer).unwrap(), outer_children);
    assert_eq!(f.scene.children(&f.target).unwrap(), [f.nested, f.first]);
    check_hierarchy(&f.scene);
}

#[test]
fn empty_partial_update_removes_descendants_and_clears_their_focus() {
    let mut f = fixture();
    let entity = f.scene.entities[&f.leaf];
    f.scene.focus(&f.leaf);
    f.scene.set_hovered(&f.leaf, true);
    let before = f.scene.stats();
    assert_eq!(
        f.scene.update_children(&f.target, |_| {}).unwrap().removed,
        3
    );
    assert_eq!(f.scene.stats().nodes, before.nodes - 3);
    assert_eq!(f.scene.focused(), None);
    assert_eq!(f.scene.state(&f.leaf), None);
    assert_eq!(f.scene.children(&f.nested), None);
    assert_eq!(f.scene.children(&f.target), Some(&[][..]));
    check_hierarchy(&f.scene);

    let stats = f
        .scene
        .update_children(&f.target, |ui| {
            ui.container("nested", |ui| {
                ui.push_id("items", |ui| {
                    assert_eq!(ui.button("leaf", "New leaf"), f.leaf);
                });
            });
        })
        .unwrap();
    assert_eq!(stats.created, 2);
    assert_ne!(f.scene.entities[&f.leaf], entity);
    assert!(!f.scene.state(&f.leaf).unwrap().focused());
    assert!(!f.scene.state(&f.leaf).unwrap().hovered());
    check_hierarchy(&f.scene);
}

#[test]
fn omitted_nested_container_is_pruned_and_retained_empty_container_is_reset() {
    let mut f = fixture();
    f.scene.focus(&f.target);
    assert_eq!(
        f.scene
            .update_children(&f.target, |ui| {
                ui.button("first", "First");
                ui.container("nested", |_| {});
            })
            .unwrap(),
        UpdateStats {
            removed: 1,
            ..UpdateStats::default()
        }
    );
    assert_eq!(f.scene.children(&f.nested), Some(&[][..]));
    assert_eq!(f.scene.focused(), Some(&f.target));
    check_hierarchy(&f.scene);

    assert_eq!(
        f.scene
            .update_children(&f.target, |ui| {
                ui.button("first", "First");
            })
            .unwrap()
            .removed,
        1
    );
    assert_eq!(f.scene.children(&f.nested), None);
    assert_eq!(f.scene.focused(), Some(&f.target));
    check_hierarchy(&f.scene);
}

#[test]
fn duplicate_partial_declaration_is_atomic_including_hierarchy_and_focus() {
    let mut f = fixture();
    f.scene.focus(&f.leaf);
    let entities = f.scene.entities.clone();
    let hierarchy = f.scene.children.clone();
    let states: HashMap<_, _> = entities
        .keys()
        .map(|id| (id.clone(), f.scene.state(id)))
        .collect();
    let error = f.scene.update_children(&f.target, |ui| {
        ui.button("first", "Changed");
        ui.container("duplicate", |_| {});
        ui.container("duplicate", |_| {});
    });
    assert!(matches!(error, Err(ReconcileError::DuplicateId(_))));
    assert_eq!(f.scene.entities, entities);
    assert_eq!(f.scene.children, hierarchy);
    assert_eq!(f.scene.label(&f.first), Some("First"));
    assert_eq!(f.scene.focused(), Some(&f.leaf));
    for (id, state) in states {
        assert_eq!(f.scene.state(&id), state);
    }
    check_hierarchy(&f.scene);
}

#[test]
fn invalid_targets_are_rejected_before_the_builder_runs() {
    let mut f = fixture();
    let mut ran = false;
    assert_eq!(
        f.scene.update_children(&f.first, |_| ran = true),
        Err(ReconcileError::NotContainer(f.first.clone()))
    );
    assert!(!ran);
    let mut unknown = None;
    Scene::default()
        .update(|ui| unknown = Some(ui.container("missing", |_| {})))
        .unwrap();
    let unknown = unknown.unwrap();
    assert_eq!(
        f.scene.update_children(&unknown, |_| ran = true),
        Err(ReconcileError::UnknownWidget(unknown))
    );
    assert!(!ran);
    f.scene.update_children(&f.target, |_| {}).unwrap();
    assert_eq!(
        f.scene.update_children(&f.nested, |_| ran = true),
        Err(ReconcileError::UnknownWidget(f.nested))
    );
    assert!(!ran);
    check_hierarchy(&f.scene);
}

#[test]
fn full_and_partial_updates_can_be_interleaved_without_stale_hierarchy() {
    let mut f = fixture();
    assert_eq!(
        f.scene
            .update_children(&f.target, |ui| {
                ui.button("first", "First");
                ui.container("nested", |ui| {
                    ui.push_id("items", |ui| {
                        ui.button("leaf", "Leaf");
                    });
                });
            })
            .unwrap(),
        UpdateStats::default()
    );

    let mut replacement = None;
    f.scene
        .update(|ui| {
            replacement = Some(ui.container("replacement", |ui| {
                ui.button("child", "Child");
            }));
        })
        .unwrap();
    assert_eq!(f.scene.children(&f.outer), None);
    check_hierarchy(&f.scene);
    let replacement = replacement.unwrap();
    f.scene.update_children(&replacement, |_| {}).unwrap();
    assert_eq!(f.scene.roots(), [replacement]);
    assert_eq!(f.scene.stats().nodes, 1);
    check_hierarchy(&f.scene);
    f.scene.update(|_| {}).unwrap();
    assert!(f.scene.roots().is_empty());
    check_hierarchy(&f.scene);
}

#[test]
fn independent_branch_updates_preserve_external_focus_and_archetypes() {
    let mut f = fixture();
    f.scene.focus(&f.sibling);
    let archetypes = f.scene.stats().archetypes;
    let sibling_entity = f.scene.entities[&f.sibling];
    for index in 0..20 {
        f.scene
            .update_children(&f.target, |ui| {
                if index % 2 == 0 {
                    ui.container("branch", |ui| {
                        ui.button("item", "Item");
                    });
                }
            })
            .unwrap();
        f.scene
            .update_children(&f.other, |ui| {
                ui.button("first", format!("Other {index}"));
            })
            .unwrap();
        assert_eq!(f.scene.focused(), Some(&f.sibling));
        assert_eq!(f.scene.entities[&f.sibling], sibling_entity);
        assert_eq!(f.scene.stats().archetypes, archetypes);
        check_hierarchy(&f.scene);
    }
}

#[test]
fn hierarchy_changes_dirty_the_parent_without_archetype_migration() {
    let mut f = fixture();
    let entity = f.scene.entities[&f.target];
    let archetype = f.scene.world.entity(entity).archetype().id();
    f.scene
        .world
        .get_mut::<WidgetState>(entity)
        .unwrap()
        .set(WidgetState::PAINT_DIRTY, false);
    f.scene
        .update_children(&f.target, |ui| {
            ui.button("first", "First");
            ui.container("nested", |ui| {
                ui.push_id("items", |ui| {
                    ui.button("leaf", "Leaf");
                });
            });
        })
        .unwrap();
    assert!(!f.scene.state(&f.target).unwrap().paint_dirty());
    f.scene.update_children(&f.target, |_| {}).unwrap();
    assert!(f.scene.state(&f.target).unwrap().paint_dirty());
    assert_eq!(f.scene.world.entity(entity).archetype().id(), archetype);
    check_hierarchy(&f.scene);
}

#[test]
fn panicking_partial_builder_leaves_the_scene_unchanged() {
    let mut f = fixture();
    let entities = f.scene.entities.clone();
    let hierarchy = f.scene.children.clone();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = f.scene.update_children(&f.target, |ui| {
            ui.button("first", "Changed");
            panic!("application builder failed");
        });
    }));
    assert!(result.is_err());
    assert_eq!(f.scene.entities, entities);
    assert_eq!(f.scene.children, hierarchy);
    assert_eq!(f.scene.label(&f.first), Some("First"));
    check_hierarchy(&f.scene);
}

#[test]
fn replacing_the_builder_cannot_escape_the_updated_subtree() {
    let mut f = fixture();
    f.scene.focus(&f.leaf);
    let entities = f.scene.entities.clone();
    let hierarchy = f.scene.children.clone();
    let mut escaped = None;
    let result = f.scene.update_children(&f.target, |ui| {
        *ui = Ui::default();
        escaped = Some(ui.button("outside", "Outside"));
    });
    assert_eq!(result, Err(ReconcileError::OutsideScope(escaped.unwrap())));
    assert_eq!(f.scene.entities, entities);
    assert_eq!(f.scene.children, hierarchy);
    assert_eq!(f.scene.focused(), Some(&f.leaf));
    check_hierarchy(&f.scene);
}
