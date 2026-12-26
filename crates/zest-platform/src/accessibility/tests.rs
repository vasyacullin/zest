use super::*;
use accesskit_consumer::{Node as ConsumerNode, Tree as Consumer, TreeChangeHandler};
use zest_core::semantics::SemanticQuery;

mod text;

#[derive(Default)]
struct Changes {
    removed: usize,
}
impl TreeChangeHandler for Changes {
    fn node_added(&mut self, _: &ConsumerNode<'_>) {}
    fn node_updated(&mut self, _: &ConsumerNode<'_>, _: &ConsumerNode<'_>) {}
    fn focus_moved(&mut self, _: Option<&ConsumerNode<'_>>, _: Option<&ConsumerNode<'_>>) {}
    fn node_removed(&mut self, _: &ConsumerNode<'_>) {
        self.removed += 1;
    }
}

fn id(bridge: &Bridge, ctx: &Context, name: &str) -> NodeId {
    let target = ctx
        .semantics()
        .find_target(SemanticQuery::new().named(name))
        .unwrap();
    bridge.ids[target.id()]
}

fn request(target_node: NodeId, action: Action, data: Option<ActionData>) -> ActionRequest {
    ActionRequest {
        action,
        data,
        target_node,
        target_tree: TreeId::ROOT,
    }
}
fn scale() -> ScaleFactor {
    ScaleFactor::new(1.5).unwrap()
}

#[test]
fn mixed_checkbox_has_a_stable_accesskit_target_and_toggles_on_click() {
    use accesskit::Toggled;
    let mut ctx = Context::new();
    let mut bridge = Bridge::default();
    let mut state = CheckState::Mixed;
    let mut draw = |ctx: &mut Context, bridge: &mut Bridge| {
        ctx.frame(FrameInput::new(300., 120.), |ui| {
            ui.checkbox_state(&mut state, "Select all");
        })
        .unwrap();
        bridge.update(ctx, scale(), "Targets")
    };
    let mut tree = Consumer::new(draw(&mut ctx, &mut bridge), true);
    let check = id(&bridge, &ctx, "Select all");
    let node = &bridge.published[&check].1;
    assert_eq!(node.role(), Role::CheckBox);
    assert_eq!(node.toggled(), Some(Toggled::Mixed));
    let mut changes = Changes::default();
    for next in [Toggled::True, Toggled::False] {
        assert!(bridge.request(&mut ctx, request(check, Action::Click, None)));
        tree.update_and_process_changes(draw(&mut ctx, &mut bridge), &mut changes);
        assert_eq!(bridge.published[&check].1.toggled(), Some(next));
    }
    assert_eq!(changes.removed, 0);
}

#[test]
fn menu_bar_exposes_branches_checkmarks_and_collapse_to_accesskit() {
    let mut ctx = Context::new();
    let mut bridge = Bridge::default();
    let mut picked = Vec::new();
    let mut draw = |ctx: &mut Context, bridge: &mut Bridge| {
        ctx.frame(FrameInput::new(920., 420.), |ui| {
            let checked = MenuItem::new("Grid", 1).checked(true);
            let guides = MenuItem::submenu("Guides", [checked]);
            if let Some(action) = ui.menu_bar([MenuItem::submenu("View", [guides])]) {
                picked.push(action);
            }
        })
        .unwrap();
        bridge.update(ctx, scale(), "Editor")
    };
    let mut tree = Consumer::new(draw(&mut ctx, &mut bridge), true);
    let mut changes = Changes::default();
    assert!(
        bridge
            .published
            .values()
            .any(|(_, node)| node.role() == Role::MenuBar)
    );
    for name in ["View", "Guides"] {
        let item = id(&bridge, &ctx, name);
        let node = &bridge.published[&item].1;
        assert_eq!(node.is_expanded(), Some(false));
        assert_eq!(node.has_popup(), Some(accesskit::HasPopup::Menu));
        assert!(bridge.request(&mut ctx, request(item, Action::Expand, None)));
        tree.update_and_process_changes(draw(&mut ctx, &mut bridge), &mut changes);
    }
    let guides = id(&bridge, &ctx, "Guides");
    let check = id(&bridge, &ctx, "Grid");
    assert_eq!(bridge.published[&guides].1.is_expanded(), Some(true));
    assert_eq!(bridge.published[&check].1.role(), Role::MenuItemCheckBox);
    assert_eq!(
        bridge.published[&check].1.toggled(),
        Some(accesskit::Toggled::True)
    );
    assert!(bridge.request(&mut ctx, request(guides, Action::Collapse, None)));
    tree.update_and_process_changes(draw(&mut ctx, &mut bridge), &mut changes);
    assert!(!bridge.published.contains_key(&check));
    assert_eq!(bridge.published[&guides].1.is_expanded(), Some(false));
    assert!(!bridge.request(&mut ctx, request(check, Action::Click, None)));
    assert!(bridge.request(&mut ctx, request(guides, Action::Expand, None)));
    tree.update_and_process_changes(draw(&mut ctx, &mut bridge), &mut changes);
    let check = id(&bridge, &ctx, "Grid");
    assert!(bridge.request(&mut ctx, request(check, Action::Click, None)));
    tree.update_and_process_changes(draw(&mut ctx, &mut bridge), &mut changes);
    assert_eq!(picked, [1]);
    assert!(ctx.scene().modal_root().is_none());
}

#[test]
fn context_and_action_menus_share_the_live_accessibility_tree() {
    let mut ctx = Context::new();
    let mut bridge = Bridge::default();
    let mut acted = Vec::new();
    let mut draw = |ctx: &mut Context, bridge: &mut Bridge| {
        ctx.frame(FrameInput::new(480., 320.), |ui| {
            let preview = ui.button("Preview");
            if let Some(action) = ui.context_menu(
                &preview,
                [
                    MenuItem::new("Play", 1),
                    MenuItem::new("Pause", 2).enabled(false),
                ],
            ) {
                acted.push(action);
            }
            if let Some(action) = ui.menu_button("File", [MenuItem::new("Save", 3)]) {
                acted.push(action);
            }
        })
        .unwrap();
        bridge.update(ctx, scale(), "Editor")
    };
    let mut tree = Consumer::new(draw(&mut ctx, &mut bridge), true);
    let mut changes = Changes::default();
    let preview = id(&bridge, &ctx, "Preview");
    let file = id(&bridge, &ctx, "File");
    assert_eq!(
        bridge.published[&file].1.has_popup(),
        Some(accesskit::HasPopup::Menu)
    );
    assert!(bridge.request(&mut ctx, request(preview, Action::ShowContextMenu, None)));
    tree.update_and_process_changes(draw(&mut ctx, &mut bridge), &mut changes);
    let play = id(&bridge, &ctx, "Play");
    let pause = id(&bridge, &ctx, "Pause");
    assert_eq!(bridge.published[&play].1.role(), Role::MenuItem);
    let panel = bridge.ids[ctx.scene().modal_root().unwrap()];
    assert_eq!(bridge.published[&panel].1.role(), Role::Menu);
    assert!(!bridge.request(&mut ctx, request(pause, Action::Click, None)));
    assert!(!bridge.request(&mut ctx, request(file, Action::Expand, None)));
    assert!(bridge.request(&mut ctx, request(play, Action::Click, None)));
    tree.update_and_process_changes(draw(&mut ctx, &mut bridge), &mut changes);
    let file = id(&bridge, &ctx, "File");
    assert!(bridge.request(&mut ctx, request(file, Action::Expand, None)));
    tree.update_and_process_changes(draw(&mut ctx, &mut bridge), &mut changes);
    assert!(!bridge.request(&mut ctx, request(play, Action::Click, None)));
    let save = id(&bridge, &ctx, "Save");
    assert!(bridge.request(&mut ctx, request(save, Action::Click, None)));
    tree.update_and_process_changes(draw(&mut ctx, &mut bridge), &mut changes);
    assert_eq!(acted, [1, 3]);
}

#[test]
fn incremental_tree_preserves_reorders_and_excludes_modal_background() {
    let mut ctx = Context::new();
    let mut bridge = Bridge::default();
    let mut clicks = 0;
    let mut draw = |ctx: &mut Context, bridge: &mut Bridge, swapped, modal| {
        ctx.frame(
            FrameInput {
                scale: scale(),
                ..FrameInput::new(500., 300.)
            },
            |ui| {
                for name in if swapped {
                    ["Second", "First"]
                } else {
                    ["First", "Second"]
                } {
                    if ui.add_keyed(name, Button::new(name)).clicked() {
                        clicks += 1;
                    }
                }
                if modal {
                    ui.modal("dialog", 260., |ui| {
                        ui.button("OK");
                    });
                }
            },
        )
        .unwrap();
        bridge.update(ctx, scale(), "Test")
    };
    let initial = draw(&mut ctx, &mut bridge, false, false);
    assert_eq!(initial.tree.as_ref().unwrap().root, ROOT);
    let mut tree = Consumer::new(initial, true);
    let first = id(&bridge, &ctx, "First");
    let button = &bridge.published[&first].1;
    assert_eq!(button.bounds().unwrap().height(), 57.);
    assert_eq!(button.role(), Role::Button);
    let unchanged = draw(&mut ctx, &mut bridge, false, false);
    assert!(unchanged.nodes.is_empty() && unchanged.tree.is_none());
    let mut changes = Changes::default();
    tree.update_and_process_changes(unchanged, &mut changes);
    let action = request(first, Action::Click, None);
    assert!(bridge.request(&mut ctx, action.clone()));
    let reordered = draw(&mut ctx, &mut bridge, true, false);
    assert_eq!(id(&bridge, &ctx, "First"), first);
    assert_eq!(reordered.focus, first);
    tree.update_and_process_changes(reordered, &mut changes);
    assert_eq!(changes.removed, 0);
    let overlay = draw(&mut ctx, &mut bridge, true, true);
    assert_eq!(overlay.focus, id(&bridge, &ctx, "OK"));
    assert!(overlay.nodes.iter().any(|(_, node)| node.is_modal()));
    tree.update_and_process_changes(overlay, &mut changes);
    assert!(changes.removed >= 2);
    assert!(!bridge.request(&mut ctx, action.clone()));
    let restored = draw(&mut ctx, &mut bridge, true, false);
    tree.update_and_process_changes(restored, &mut changes);
    let current = id(&bridge, &ctx, "First");
    assert_ne!(current, first);
    assert!(!bridge.request(&mut ctx, action));
    bridge.reset();
    assert!(!bridge.request(&mut ctx, request(current, Action::Click, None)));
    let fresh = draw(&mut ctx, &mut bridge, true, false);
    assert!(fresh.tree.is_some());
    assert_ne!(current, id(&bridge, &ctx, "First"));
    assert_eq!(clicks, 1);
}

#[derive(Default)]
struct Form {
    value: f32,
    text: TextBuffer,
    checked: bool,
    rejected: bool,
}
impl Form {
    fn frame(&mut self, ctx: &mut Context, bridge: &mut Bridge) {
        ctx.frame(FrameInput::new(480., 440.), |ui| {
            ui.checkbox(&mut self.checked, "Check");
            ui.add(
                Slider::new(&mut self.value, 0.0..=1.0)
                    .step(0.25)
                    .named("Level"),
            );
            self.rejected = ui
                .add(
                    TextEdit::new(&mut self.text)
                        .named("Message")
                        .byte_limit(24)
                        .multiline(86.),
                )
                .input_rejected();
            ui.add_enabled(false, Button::new("Disabled"));
        })
        .unwrap();
        bridge.update(ctx, ScaleFactor::default(), "Controls");
    }
}

#[test]
fn actions_share_slider_steps_text_limits_undo_ime_and_enabled_checks() {
    let mut ctx = Context::new();
    let mut bridge = Bridge::default();
    let mut form = Form::default();
    form.frame(&mut ctx, &mut bridge);
    let disabled = id(&bridge, &ctx, "Disabled");
    assert!(bridge.published[&disabled].1.is_disabled());
    assert!(!bridge.request(&mut ctx, request(disabled, Action::Click, None)));
    let check = id(&bridge, &ctx, "Check");
    assert!(bridge.request(&mut ctx, request(check, Action::Click, None)));
    let slider = id(&bridge, &ctx, "Level");
    assert!(bridge.request(
        &mut ctx,
        request(
            slider,
            Action::SetValue,
            Some(ActionData::NumericValue(0.61))
        )
    ));
    form.frame(&mut ctx, &mut bridge);
    assert!(form.checked);
    assert_eq!(
        bridge.published[&check].1.toggled(),
        Some(accesskit::Toggled::True)
    );
    assert_eq!(form.value, 0.5);
    assert!(bridge.request(&mut ctx, request(slider, Action::Increment, None)));
    form.frame(&mut ctx, &mut bridge);
    assert_eq!(form.value, 0.75);
    let text = id(&bridge, &ctx, "Message");
    assert_eq!(bridge.published[&text].1.role(), Role::MultilineTextInput);
    let set = |s: &str| request(text, Action::SetValue, Some(ActionData::Value(s.into())));
    assert!(bridge.request(&mut ctx, set("Мир\r\nтекст")));
    form.frame(&mut ctx, &mut bridge);
    assert_eq!(form.text.text(), "Мир\nтекст");
    let selection = form.text.selection();
    assert!(bridge.request(&mut ctx, set("abcdefghijklmnopqrstuvwxyz")));
    form.frame(&mut ctx, &mut bridge);
    assert!(form.rejected);
    assert_eq!(selection, form.text.selection());
    assert!(bridge.request(&mut ctx, set("")));
    form.frame(&mut ctx, &mut bridge);
    assert_eq!(form.text.text(), "");
    ctx.handle_event(Event::key(Key::Undo, true));
    form.frame(&mut ctx, &mut bridge);
    assert_eq!(form.text.text(), "Мир\nтекст");
    ctx.handle_event(Event::Preedit("п".into(), None));
    form.frame(&mut ctx, &mut bridge);
    assert!(ctx.composing());
    assert!(!bridge.request(&mut ctx, set("X")));
}

#[test]
fn scrolling_maps_physical_offsets_and_can_reveal_a_label_without_focus() {
    let mut ctx = Context::new();
    let mut bridge = Bridge::default();
    let draw = |ctx: &mut Context, bridge: &mut Bridge| {
        ctx.frame(
            FrameInput {
                scale: scale(),
                ..FrameInput::new(380., 270.)
            },
            |ui| {
                ui.region(
                    "port",
                    Panel::column().height(160.).scroll(),
                    SemanticRole::Group,
                    SemanticProperties::default().named("Contents"),
                    |ui, _| {
                        ui.panel(Panel::column().height(400.), |_| {});
                        ui.label("Last");
                    },
                );
            },
        )
        .unwrap();
        bridge.update(ctx, scale(), "Scroll")
    };
    draw(&mut ctx, &mut bridge);
    let port = id(&bridge, &ctx, "Contents");
    let last = id(&bridge, &ctx, "Last");
    let offset = Some(ActionData::SetScrollOffset(accesskit::Point::new(0., 123.)));
    assert!(bridge.request(&mut ctx, request(port, Action::SetScrollOffset, offset)));
    draw(&mut ctx, &mut bridge);
    assert_eq!(bridge.published[&port].1.scroll_y(), Some(123.));
    assert!(bridge.request(
        &mut ctx,
        request(
            port,
            Action::ScrollDown,
            Some(ActionData::ScrollUnit(accesskit::ScrollUnit::Page))
        )
    ));
    draw(&mut ctx, &mut bridge);
    assert_eq!(bridge.published[&port].1.scroll_y(), Some(363.));
    assert!(bridge.request(&mut ctx, request(last, Action::ScrollIntoView, None)));
    assert_eq!(draw(&mut ctx, &mut bridge).focus, ROOT);
    let target = &bridge.published[&last].0;
    assert_eq!(
        ctx.layout().unwrap().bounds(target.id()),
        ctx.layout().unwrap().visible_bounds(target.id())
    );
}
