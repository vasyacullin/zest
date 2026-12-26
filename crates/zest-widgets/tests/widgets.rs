#![cfg(feature = "default-fonts")]
use std::time::Duration;
use zest_core::{
    input::ActivationSource,
    semantics::{
        SemanticQuery as Query, SemanticRole as Role, SemanticTarget, SemanticValue as Value,
    },
};
use zest_widgets::prelude::*;

fn target(ctx: &Context, name: &str) -> SemanticTarget {
    ctx.semantics()
        .find_target(Query::new().named(name))
        .unwrap()
}
fn center(ctx: &Context, name: &str) -> Point<Logical> {
    let id = target(ctx, name);
    let b = ctx.layout().unwrap().visible_bounds(id.id()).unwrap();
    Point::new(
        b.origin.x + b.size.width / 2.0,
        b.origin.y + b.size.height / 2.0,
    )
}
fn show(ctx: &mut Context, ui: impl FnOnce(&mut Ui<'_>)) -> Frame {
    ctx.frame(FrameInput::new(460.0, 340.0), ui).unwrap()
}

#[test]
fn borrowed_keys_keep_focus_and_pending_activation_across_reordering() {
    let mut ctx = Context::new();
    show(&mut ctx, |ui| {
        ui.push_id("reports", |ui| {
            ui.add_keyed(42, Button::new("Report"));
            ui.add_keyed(43, Button::new("Archive"));
        });
    });
    let report = target(&ctx, "Report");
    assert!(ctx.focus(&report));
    assert!(ctx.activate(&report));
    show(&mut ctx, |ui| {
        let mut key = String::from("43");
        ui.push_id_ref("reports", |ui| {
            let archive = ui.add_keyed_ref(&key, Button::new("Archive"));
            assert!(!archive.clicked() && !archive.has_focus());
            key.clear();
            key.push_str("42");
            let renamed = ui.add_keyed_ref(&key, Button::new("Сводка"));
            assert_eq!(&renamed.id, report.id());
            assert!(renamed.clicked() && renamed.has_focus());
        });
    });
    assert_eq!(&target(&ctx, "Сводка"), &report);
}

#[test]
fn borrowing_panel_and_region_keys_preserves_semantic_targets() {
    let mut ctx = Context::new();
    let pane = Panel::column().width(180.).height(36.);
    let props = SemanticProperties::default().named("Details");
    show(&mut ctx, |ui| {
        ui.panel_with(42, pane, |ui, _| {
            ui.region("действие", pane, Role::Button, props.clone(), |_, _| {});
        });
    });
    let details = target(&ctx, "Details");
    assert!(ctx.focus(&details));
    assert!(ctx.activate(&details));
    let frame = show(&mut ctx, |ui| {
        let mut key = String::from("42");
        let (parent, child) = ui.panel_with_ref(&key, pane, |ui, parent| {
            let mut name = String::from("действие");
            let (response, id) = ui.region_ref(&name, pane, Role::Button, props, |_, child| {
                assert!(child.id.is_descendant_of(parent));
                assert!(child.has_focus() && child.clicked());
                child.id.clone()
            });
            name.clear();
            assert_eq!(response.id, id);
            id
        });
        key.clear();
        assert!(child.is_descendant_of(&parent));
        assert_eq!(&child, details.id());
    });
    assert_eq!(frame.stats.scene, zest_core::UpdateStats::default());
    assert_eq!(target(&ctx, "Details"), details);
}

#[test]
fn panel_weights_limits_and_outer_spacing_apply_to_real_regions() -> Result<(), UiError> {
    let mut ctx = Context::new();
    ctx.root = Panel::row().fill().align(Align::Start).gap(8.);
    let mut ids = Vec::new();
    let frame = ctx.frame(FrameInput::new(328., 120.), |ui| {
        let panel = Panel::column().width(0.).margin_xy(5., 6.);
        for (name, pane) in [
            (
                "Left",
                panel.grow().min_width(80.).height(20.).min_height(48.),
            ),
            ("Right", panel.grow_by(2.).height(100.).max_height(80.)),
        ] {
            let (region, _) = ui.region(
                name,
                pane,
                Role::Button,
                SemanticProperties::default().named(name),
                |_, _| {},
            );
            ids.push(region.id);
        }
    })?;
    assert_eq!(
        frame.layout.bounds(&ids[0]),
        Some(Rect::from_xywh(5., 6., 100., 48.))
    );
    assert_eq!(
        frame.layout.bounds(&ids[1]),
        Some(Rect::from_xywh(123., 6., 200., 80.))
    );
    assert!(ctx.press_target(Point::new(4., 10.)).is_none());
    assert!(ctx.press_target(Point::new(110., 10.)).is_none());
    assert_eq!(
        ctx.press_target(Point::new(123., 6.))
            .as_ref()
            .map(|t| t.id()),
        Some(&ids[1])
    );
    Ok(())
}

#[test]
fn grid_cells_respect_asymmetric_margins_and_recompute_on_resize() -> Result<(), UiError> {
    let mut ctx = Context::new();
    ctx.root = Panel::grid(&[Track::Fr(1.), Track::Fr(1.)], &[Track::Fr(1.)]).fill();
    for (width, expected) in [(600., 180.), (300., 126.), (600., 180.)] {
        let frame = ctx.frame(FrameInput::new(width, 200.), |ui| {
            let pane = Panel::column().cell(2, 1).max_width(180.).margins(Edges {
                left: 8.,
                right: 16.,
                top: 10.,
                bottom: 12.,
            });
            ui.panel(pane, |_| {});
        })?;
        let bounds = frame.layout.boxes()[1].bounds;
        assert_eq!(
            bounds,
            Rect::from_xywh(width / 2. + 8., 10., expected, 178.)
        );
    }
    Ok(())
}

#[derive(Default)]
struct Form {
    clicks: Vec<ActivationSource>,
    enabled: bool,
    checked: bool,
    slider: f32,
    radio: u8,
    text: TextBuffer,
    changed: bool,
    submitted: bool,
}

impl Form {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.heading("Settings");
        ui.row(|ui| {
            ui.enabled(self.enabled, |ui| {
                let response = ui.add(Button::new("Save").primary().test_id("save"));
                self.clicks.extend_from_slice(response.activations());
            });
            ui.checkbox(&mut self.checked, "Publish");
            ui.radio(&mut self.radio, 1, "Local");
        });
        ui.add(
            Slider::new(&mut self.slider, -5.0..=5.0)
                .named("Gain")
                .step(0.25),
        );
        let text = ui.text_edit(&mut self.text, "Title");
        self.changed = text.changed();
        self.submitted = text.submitted();
    }
    fn frame(&mut self, ctx: &mut Context) -> Frame {
        show(ctx, |ui| self.ui(ui))
    }
}

#[test]
fn keyboard_pointer_semantic_actions_and_disable_share_one_scene() {
    let mut ctx = Context::new();
    let mut f = Form::default();
    let first = f.frame(&mut ctx);
    assert!(first.stats.shaped > 0);
    let save = target(&ctx, "Save");
    assert_eq!(
        ctx.semantics()
            .find(Query::new().test_id("save"))
            .unwrap()
            .id,
        *save.id()
    );
    assert!(!ctx.activate(&save));
    let p = center(&ctx, "Save");
    ctx.handle_event(Event::press(p));
    ctx.handle_event(Event::Release(p));
    f.frame(&mut ctx);
    assert!(f.clicks.is_empty());
    f.enabled = true;
    f.frame(&mut ctx);
    assert!(ctx.handle_event(Event::press(p)));
    let second = f.frame(&mut ctx);
    assert_eq!(second.stats.shaped, 0);
    assert_eq!(second.stats.rasterized, 0);
    assert!(first.layout.same_snapshot(&second.layout));
    assert!(ctx.scene().state(save.id()).unwrap().pressed());
    assert!(ctx.handle_event(Event::Release(p)));
    f.frame(&mut ctx);
    f.frame(&mut ctx);
    assert_eq!(f.clicks, [ActivationSource::Pointer]);
    ctx.handle_event(Event::key(Key::Enter, true));
    ctx.handle_event(Event::Key {
        key: Key::Enter,
        pressed: true,
        repeat: true,
        modifiers: Modifiers::default(),
    });
    ctx.handle_event(Event::key(Key::Enter, false));
    ctx.handle_event(Event::key(Key::Enter, false));
    f.frame(&mut ctx);
    assert_eq!(f.clicks.len(), 2);
    assert!(ctx.activate(&save));
    f.frame(&mut ctx);
    assert_eq!(f.clicks.last(), Some(&ActivationSource::Semantic));
    ctx.handle_event(Event::press(p));
    f.enabled = false;
    f.frame(&mut ctx);
    f.enabled = true;
    f.frame(&mut ctx);
    ctx.handle_event(Event::Release(p));
    f.frame(&mut ctx);
    assert_eq!(f.clicks.len(), 3);
    assert!(ctx.scene().focused().is_none());
    show(&mut ctx, |_| {});
    f.frame(&mut ctx);
    assert!(!ctx.activate(&save));
}

#[test]
fn tabs_skip_static_text_and_disabled_controls_and_value_changes_are_semantic() {
    let mut ctx = Context::new();
    let mut f = Form::default();
    f.frame(&mut ctx);
    ctx.handle_event(Event::key(Key::Tab, true));
    assert_eq!(ctx.scene().focused(), Some(target(&ctx, "Publish").id()));
    let old = ctx.semantics();
    ctx.handle_event(Event::key(Key::Space, true));
    ctx.handle_event(Event::key(Key::Space, false));
    f.frame(&mut ctx);
    assert!(f.checked);
    let new = ctx.semantics();
    let check = new
        .find(
            Query::new()
                .role(Role::Checkbox)
                .value(&Value::Checked(true)),
        )
        .unwrap();
    assert_eq!(
        new.changes_since(&old).changed,
        std::slice::from_ref(&check.id)
    );
    assert!(ctx.activate(&target(&ctx, "Local")));
    f.frame(&mut ctx);
    assert_eq!(f.radio, 1);
    let slider = target(&ctx, "Gain");
    assert!(ctx.set_value(&slider, 1.36));
    f.frame(&mut ctx);
    assert_eq!(f.slider, 1.25);
    ctx.handle_event(Event::key(Key::Right, true));
    f.frame(&mut ctx);
    assert_eq!(f.slider, 1.5);
    let mid = center(&ctx, "Gain");
    ctx.handle_event(Event::press(mid));
    f.frame(&mut ctx);
    assert_eq!(f.slider, 0.0);
    ctx.handle_event(Event::Move(Point::new(-100.0, mid.y)));
    f.frame(&mut ctx);
    assert_eq!(f.slider, -5.0);
    ctx.handle_event(Event::Release(Point::new(999.0, mid.y)));
    f.frame(&mut ctx);
    assert_eq!(f.slider, 5.0);
}

#[test]
fn unicode_selection_composition_undo_and_blur() {
    let mut ctx = Context::new();
    let mut f = Form::default();
    f.frame(&mut ctx);
    let title = target(&ctx, "Title");
    assert!(ctx.type_text(&title, "Привет e\u{301}"));
    let typed = f.frame(&mut ctx);
    assert!(f.changed && typed.wants_text_input && typed.ime_cursor.is_some());
    ctx.handle_event(Event::key(Key::Backspace, true));
    f.frame(&mut ctx);
    assert_eq!(f.text.text(), "Привет ");
    ctx.handle_event(Event::Preedit(
        "م".into(),
        Some(zest_text::Selection::caret(2)),
    ));
    f.frame(&mut ctx);
    assert!(ctx.composing() && !f.changed);
    assert_eq!(f.text.text(), "Привет ");
    ctx.handle_event(Event::Commit("مرحبا".into()));
    f.frame(&mut ctx);
    assert_eq!(f.text.text(), "Привет مرحبا");
    ctx.handle_event(Event::key(Key::SelectAll, true));
    let selected = f.frame(&mut ctx);
    assert_eq!(ctx.selected_text(), Some("Привет مرحبا"));
    assert_eq!(selected.stats.rasterized, 0);
    assert!(!f.changed);
    ctx.handle_event(Event::key(Key::Undo, true));
    f.frame(&mut ctx);
    assert_eq!(f.text.text(), "Привет ");
    ctx.handle_event(Event::key(Key::Enter, true));
    f.frame(&mut ctx);
    assert!(f.submitted);
    ctx.handle_event(Event::Preedit("x".into(), None));
    f.frame(&mut ctx);
    ctx.handle_event(Event::Focus(false));
    assert!(!f.frame(&mut ctx).wants_text_input);
    assert!(f.text.preedit().is_none());
    assert!(!ctx.handle_event(Event::Text("blocked".into())));
    ctx.trim_memory();
    assert!(ctx.handle_event(Event::Focus(true)));
    assert_eq!(ctx.scene().focused(), Some(title.id()));
    assert!(f.frame(&mut ctx).wants_text_input);
    assert!(ctx.handle_event(Event::Text("мир".into())));
    f.frame(&mut ctx);
    assert_eq!(f.text.text(), "Привет мир");
}

#[test]
fn focus_restoration_requires_a_visible_enabled_original_instance() {
    for change in ["recreated", "disabled", "hidden", "unchanged"] {
        let mut ctx = Context::new();
        let mut form = Form {
            enabled: true,
            ..Form::default()
        };
        form.frame(&mut ctx);
        let save = target(&ctx, "Save");
        assert!(ctx.focus(&save));
        form.frame(&mut ctx);
        assert!(ctx.handle_event(Event::Focus(false)));
        assert!(ctx.scene().focused().is_none());
        assert!(!ctx.handle_event(Event::Focus(false)));
        if change == "recreated" {
            show(&mut ctx, |_| {});
        }
        form.enabled = change != "disabled";
        let height = if change == "hidden" { 0.0 } else { 340.0 };
        ctx.frame(FrameInput::new(460., height), |ui| form.ui(ui))
            .unwrap();
        assert_eq!(target(&ctx, "Save").id(), save.id());
        assert!(ctx.handle_event(Event::Focus(true)));
        assert_eq!(
            ctx.scene().focused(),
            (change == "unchanged").then_some(save.id()),
            "{change}"
        );
        form.frame(&mut ctx);
        assert!(form.clicks.is_empty());
    }
}

#[test]
fn virtual_rows_are_bounded_and_keyed_across_scroll_and_jump() {
    let mut ctx = Context::new();
    let mut list = ListLayout::fixed(100_000, 40.0).unwrap().overscan(2);
    fn frame(ctx: &mut Context, list: &mut ListLayout) -> Frame {
        let mut count = 0;
        let output = show(ctx, |ui| {
            let visible = list.show(
                ui,
                "tracks",
                200.0,
                |i| i,
                |ui, i| {
                    count += 1;
                    ui.button(format!("Track {i}"));
                },
            );
            assert_eq!(visible.rows.len(), count);
            assert!(count <= 10);
        });
        assert!(ctx.scene().stats().nodes <= 24);
        output
    }
    let first = frame(&mut ctx, &mut list);
    let retained = target(&ctx, "Track 3");
    assert!(ctx.focus(&retained));
    frame(&mut ctx, &mut list);
    let position = center(&ctx, "Track 3");
    assert!(ctx.handle_event(Event::Scroll {
        position,
        delta: Point::new(0.0, 120.0)
    }));
    let second = frame(&mut ctx, &mut list);
    assert!(retained.is_live(ctx.scene()));
    assert_eq!(ctx.scene().focused(), Some(retained.id()));
    assert_eq!(
        first.layout.bounds(retained.id()).unwrap().origin.y
            - second.layout.bounds(retained.id()).unwrap().origin.y,
        120.0
    );
    list.scroll_to(99_999);
    frame(&mut ctx, &mut list);
    assert!(
        ctx.semantic_view()
            .unwrap()
            .find_visible(Query::new().named("Track 99999"))
            .is_ok()
    );
    assert!(!retained.is_live(ctx.scene()));
    assert!(!ctx.activate(&retained));
}

#[test]
fn variable_height_ranges_are_half_open_and_clamped() {
    let list = ListLayout::variable([5.0, 10.0, 20.0, 15.0])
        .unwrap()
        .overscan(0);
    assert_eq!(list.range(5.0, 10.0).rows, 1..2);
    assert_eq!(list.range(4.5, 11.0).rows, 0..3);
    let end = list.range(100.0, 12.0);
    assert_eq!(end.rows, 3..4);
    assert_eq!(end.offset, 38.0);
    assert_eq!(end.before, 35.0);
    assert_eq!(end.after, 0.0);
    assert_eq!(
        ListLayout::fixed(0, 1.0).unwrap().range(0.0, 10.0).rows,
        0..0
    );
    assert!(ListLayout::fixed(4, 0.0).is_none());
    assert!(ListLayout::variable([1.0, f32::NAN]).is_none());
}

#[test]
fn colors_reuse_text_across_frames_and_motion_settles() {
    let mut ctx = Context::new();
    fn draw(ui: &mut Ui<'_>) {
        ui.label("Same");
        ui.label("Same");
        ui.button("Press");
    }
    let first = show(&mut ctx, draw);
    assert_eq!(first.stats.shaped, 2);
    assert_eq!(first.stats.rasterized, 2);
    assert_eq!(first.repaint_after, None);
    ctx.theme = Theme::dark();
    let next = show(&mut ctx, draw);
    assert_eq!(next.stats.shaped, 0);
    assert_eq!(next.stats.rasterized, 0);
    assert!(next.layout.same_snapshot(&first.layout));
    assert_ne!(next.display_list, first.display_list);
    ctx.handle_event(Event::Move(center(&ctx, "Press")));
    assert!(show(&mut ctx, draw).repaint_after.is_some());
    let mut input = FrameInput::new(460.0, 340.0);
    input.time = Duration::from_millis(200);
    let done = ctx.frame(input, draw).unwrap();
    assert_eq!(done.repaint_after, None);
    assert!(!done.stats.layout.performed);
    input.scale = ScaleFactor::new(1.5).unwrap();
    let dpi = ctx.frame(input, draw).unwrap();
    assert_eq!(dpi.stats.rasterized, 2);
    for (id, t) in first.textures() {
        assert_eq!(t.as_text().unwrap().scale, 1.0);
        assert!(dpi.texture(id).is_none());
    }
}

#[test]
fn invalid_styles_and_duplicate_ids_preserve_the_previous_scene() {
    let mut ctx = Context::new();
    let first = show(&mut ctx, |ui| {
        ui.button("Live");
    });
    let live = target(&ctx, "Live");
    let input = FrameInput::new(460.0, 340.0);
    let result = ctx.frame(input, |ui| {
        for _ in 0..2 {
            ui.button("Collision");
        }
    });
    assert!(matches!(result, Err(UiError::Scene(_))));
    assert!(
        ctx.frame(input, |ui| {
            ui.panel(Panel::row().gap(-1.0), |_| {});
        })
        .is_err()
    );
    assert!(
        ctx.frame(input, |ui| {
            ui.progress(f32::NAN);
        })
        .is_err()
    );
    assert!(live.is_live(ctx.scene()));
    assert!(ctx.layout().unwrap().same_snapshot(&first.layout));
}

#[test]
fn offscreen_pin_preserves_capture_only_for_opted_in_wheel_drag() {
    for mode in 0..3 {
        let mut ctx = Context::new();
        let mut list = ListLayout::fixed(100_000, 40.).unwrap();
        let mut released = false;
        let mut draw = |ctx: &mut Context, list: &mut ListLayout| {
            show(ctx, |ui| {
                let mut count = 0;
                list.show(
                    ui,
                    "pin-demo",
                    200.,
                    |i| i,
                    |ui, i| {
                        count += 1;
                        let name = format!("Entry {i}");
                        let response = if mode == 2 {
                            ui.canvas(
                                name,
                                Style {
                                    height: Length::Px(40.),
                                    ..Style::default()
                                },
                                true,
                                |_, _| Ok(()),
                            )
                        } else {
                            ui.add(Button::new(name))
                        };
                        if mode == 1 {
                            ui.enable_pointer_drag(&response);
                        }
                        if i == 2 {
                            released |= response.drag_stopped();
                        }
                    },
                );
                assert!(count <= 10, "mode {mode} declared {count} rows");
            })
        };
        draw(&mut ctx, &mut list);
        let source = target(&ctx, "Entry 2");
        let start = center(&ctx, "Entry 2");
        assert!(ctx.handle_event(Event::press(start)));
        draw(&mut ctx, &mut list);
        assert!(ctx.pointer_captured());
        assert!(ctx.handle_event(Event::Scroll {
            position: start,
            delta: Point::new(0., 16_800.),
        }));
        list.pin(2);
        let after = draw(&mut ctx, &mut list);
        assert!(source.is_live(ctx.scene()));
        assert!(after.layout.visible_bounds(source.id()).is_none());
        assert!(
            after
                .layout
                .visible_bounds(target(&ctx, "Entry 422").id())
                .is_some()
        );
        assert_eq!(ctx.pointer_captured(), mode == 1);

        ctx.handle_event(Event::Release(start));
        list.pin(2);
        draw(&mut ctx, &mut list);
        assert_eq!(released, mode == 1);
    }
}
