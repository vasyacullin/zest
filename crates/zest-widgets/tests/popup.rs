#![cfg(feature = "default-fonts")]
use zest_core::semantics::{SemanticQuery as Query, SemanticTarget, SemanticValue as Value};
use zest_widgets::prelude::*;

#[derive(Default)]
struct Form {
    open: bool,
    selected: usize,
    changed: bool,
    clicks: usize,
    replace: bool,
}

fn target(ctx: &Context, name: &str) -> SemanticTarget {
    ctx.semantics()
        .find_target(Query::new().named(name))
        .unwrap()
}

fn center(ctx: &Context, name: &str) -> Point<Logical> {
    let b = ctx
        .layout()
        .unwrap()
        .visible_bounds(target(ctx, name).id())
        .unwrap();
    Point::new(
        b.origin.x + b.size.width / 2.0,
        b.origin.y + b.size.height / 2.0,
    )
}
impl Form {
    fn draw(&mut self, ctx: &mut Context) -> Frame {
        ctx.frame(FrameInput::new(420.0, 380.0), |ui| {
            let open = ui.button("Settings");
            ui.tooltip(&open, "Open the settings dialog");
            if open.clicked() {
                self.open = true;
            }
            if self.open {
                ui.modal("edit", 300.0, |ui| {
                    let first = if self.replace { "New" } else { "One" };
                    let response = ui.combo_box(
                        "Mode",
                        &mut self.selected,
                        [
                            first, "Two", "Three", "Four", "Five", "Six", "Seven", "Eight",
                        ],
                    );
                    self.changed = response.changed();
                    if ui.button("Count").clicked() {
                        self.clicks += 1;
                    }
                    if ui.escape_pressed() {
                        self.open = false;
                        ui.request_repaint();
                    }
                });
            }
        })
        .unwrap()
    }
    fn activate(&mut self, ctx: &mut Context, name: &str) {
        assert!(ctx.activate(&target(ctx, name)), "cannot activate {name}");
        self.draw(ctx);
    }
    fn key(&mut self, ctx: &mut Context, key: Key) {
        ctx.handle_event(Event::key(key, true));
        self.draw(ctx);
        ctx.handle_event(Event::key(key, false));
        self.draw(ctx);
    }
}

#[test]
fn nested_modal_scopes_and_keyboard_selection_use_the_same_active_item() {
    let mut ctx = Context::new();
    let mut form = Form::default();
    form.draw(&mut ctx);
    form.activate(&mut ctx, "Settings");
    let outer = ctx.scene().modal_root().unwrap().clone();
    let combo = target(&ctx, "Mode");
    assert_eq!(ctx.scene().focused(), Some(combo.id()));
    form.activate(&mut ctx, "Mode");
    assert!(ctx.scene().modal_root().unwrap().is_descendant_of(&outer));
    assert_eq!(ctx.scene().focused(), Some(target(&ctx, "One").id()));
    assert!(!ctx.activate(&target(&ctx, "Count")));
    form.key(&mut ctx, Key::End);
    let last = target(&ctx, "Eight");
    assert_eq!(ctx.scene().focused(), Some(last.id()));
    assert!(ctx.layout().unwrap().visible_bounds(last.id()).is_some());
    form.key(&mut ctx, Key::Down);
    assert_eq!(ctx.scene().focused(), Some(target(&ctx, "One").id()));
    form.key(&mut ctx, Key::Down);
    form.key(&mut ctx, Key::Enter);
    assert_eq!(form.selected, 1);
    assert_eq!(ctx.scene().focused(), Some(combo.id()));
    assert_eq!(ctx.scene().modal_root(), Some(&outer));
    assert_eq!(
        ctx.semantics().node(combo.id()).unwrap().value,
        Some(Value::Choice {
            selected: Some("Two".into()),
            expanded: false
        })
    );
    form.activate(&mut ctx, "Mode");
    form.key(&mut ctx, Key::Escape);
    assert!(form.open);
    assert_eq!(ctx.scene().modal_root(), Some(&outer));
    form.key(&mut ctx, Key::Escape);
    assert!(ctx.scene().modal_root().is_none());
    assert_eq!(ctx.scene().focused(), Some(target(&ctx, "Settings").id()));
}

#[test]
fn hover_tip_click_away_and_changed_choices_do_not_leak_actions() {
    let mut ctx = Context::new();
    let mut form = Form::default();
    form.draw(&mut ctx);
    ctx.handle_event(Event::Move(center(&ctx, "Settings")));
    form.draw(&mut ctx);
    target(&ctx, "Open the settings dialog");
    form.activate(&mut ctx, "Settings");
    form.activate(&mut ctx, "Mode");
    let outside = Point::new(2.0, 2.0);
    assert!(ctx.handle_event(Event::press(outside)));
    form.draw(&mut ctx);
    ctx.handle_event(Event::Release(outside));
    form.draw(&mut ctx);
    assert!(form.open && form.clicks == 0);
    assert_eq!(ctx.scene().focused(), Some(target(&ctx, "Mode").id()));
    form.activate(&mut ctx, "Mode");
    assert!(ctx.activate(&target(&ctx, "Two")));
    form.replace = true;
    form.draw(&mut ctx);
    assert_eq!(form.selected, 0);
    assert!(!form.changed);
    form.activate(&mut ctx, "Mode");
    let p = center(&ctx, "Two");
    ctx.handle_event(Event::press(p));
    form.draw(&mut ctx);
    ctx.handle_event(Event::Release(p));
    form.draw(&mut ctx);
    assert!(form.changed);
    assert_eq!(form.selected, 1);
    form.draw(&mut ctx);
    assert!(!form.changed);
}

#[test]
fn empty_choices_are_disabled_and_opening_at_bottom_flips_above_the_anchor() {
    let mut ctx = Context::new();
    let mut chosen = 0;
    let mut empty = 0;
    let mut frame = |ctx: &mut Context| {
        ctx.frame(Size::new(300.0, 240.0), |ui| {
            ui.combo_box("Empty", &mut empty, [""; 0]);
            ui.spacer();
            ui.combo_box("Lower", &mut chosen, ["Alpha", "Beta"]);
        })
        .unwrap()
    };
    frame(&mut ctx);
    assert!(!ctx.activate(&target(&ctx, "Empty")));
    assert!(ctx.activate(&target(&ctx, "Lower")));
    frame(&mut ctx);
    assert!(center(&ctx, "Beta").y < center(&ctx, "Lower").y);
    assert!(ctx.handle_event(Event::Focus(false)));
    frame(&mut ctx);
    assert!(ctx.scene().modal_root().is_none());
    assert!(ctx.scene().focused().is_none());
}
