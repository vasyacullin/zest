mod support;

use zest_widgets::prelude::*;
#[test]
fn embedded_tree_excludes_its_own_rows() {
    let mut ctx = support::context();
    let mut previous = None;
    for i in 0..8 {
        let frame = ctx
            .frame(FrameInput::new(800., 600.), |ui| {
                ui.panel_with("body", Panel::column(), |ui, root| {
                    ui.button("Example");
                    ui.frame_inspector(root);
                });
            })
            .unwrap();
        if i > 2 {
            assert_eq!(previous, Some(frame.layout.boxes().len()));
        }
        previous = Some(frame.layout.boxes().len());
    }
}
fn screen(ui: &mut Ui<'_>, count: &mut usize) {
    if ui.button("Action").clicked() {
        *count += 1;
    }
}
#[test]
fn inspect_and_record() {
    let mut ctx = support::context();
    let mut count = 0;
    let input = FrameInput::new(1000., 700.);
    ctx.start_recording();
    let first = ctx.frame(input, |ui| screen(ui, &mut count)).unwrap();
    let id = first.layout.boxes()[1].id.clone();
    let point = Point::new(36., 36.);
    ctx.handle_event(Event::press(point));
    ctx.handle_event(Event::Release(point));
    ctx.frame(input, |ui| screen(ui, &mut count)).unwrap();
    assert_eq!(count, 1);
    let recording = ctx.stop_recording().unwrap();
    let mut other = 0;
    recording
        .replay(&mut support::context(), |ui| screen(ui, &mut other))
        .unwrap();
    assert_eq!(other, 1);
    assert!(ctx.handle_event(Event::Shortcut(Shortcut::function(12))));
    ctx.frame(input, |ui| screen(ui, &mut count)).unwrap();
    assert!(ctx.inspector().open);
    ctx.inspector_mut().picking = true;
    ctx.inspector_mut().damage = true;
    ctx.handle_event(Event::press(point));
    ctx.handle_event(Event::Release(point));
    ctx.frame(input, |ui| screen(ui, &mut count)).unwrap();
    assert_eq!(ctx.inspector().selected.as_ref(), Some(&id));
    assert_eq!(count, 1);
    ctx.frame(input, |ui| {
        ui.button("A different name");
    })
    .unwrap();
    assert!(!ctx.inspector().changes().is_empty());
    ctx.handle_event(Event::Shortcut(Shortcut::function(12)));
    assert!(!ctx.inspector().open);
}

#[test]
fn inspector_ignores_background_keys_and_pointer_picks() {
    let mut ctx = support::context();
    let input = FrameInput::new(960., 720.);
    ctx.frame(input, |ui| {
        ui.button("Action");
    })
    .unwrap();
    ctx.start_recording();
    assert!(ctx.handle_event(Event::Focus(false)));
    assert!(!ctx.handle_event(Event::Text("ignored".into())));
    let toggle = || Event::Shortcut(Shortcut::function(12));
    assert!(!ctx.handle_event(toggle()));
    assert!(!ctx.inspector().open);
    ctx.frame(input, |_| {}).unwrap();
    let trace = ctx.stop_recording().unwrap();
    assert_eq!(trace.frames()[0].1, [Event::Focus(false)]);
    assert!(ctx.handle_event(Event::Focus(true)));
    assert!(ctx.handle_event(toggle()));
    ctx.inspector_mut().picking = true;
    assert!(ctx.handle_event(Event::Focus(false)));
    assert!(!ctx.handle_event(Event::press(Point::new(30., 30.))));
    assert!(ctx.inspector().selected.is_none());
}

#[test]
fn interrupted_pick_does_not_swallow_the_next_release() {
    let mut ctx = support::context();
    let input = FrameInput::new(960., 720.);
    let mut clicks = 0;
    let mut draw = |ctx: &mut Context| {
        ctx.frame(input, |ui| {
            if ui.button("Action").clicked() {
                clicks += 1;
            }
        })
        .unwrap()
    };
    let frame = draw(&mut ctx);
    let button = &frame.layout.boxes()[1];
    let point = Point::new(button.bounds.origin.x + 4., button.bounds.origin.y + 4.);
    ctx.inspector_mut().open = true;
    ctx.inspector_mut().picking = true;
    assert!(!ctx.handle_event(Event::press(Point::new(f64::NAN, point.y))));
    assert!(ctx.inspector().picking);
    assert!(ctx.handle_event(Event::press(point)));
    assert!(ctx.inspector().selected.is_some());
    ctx.handle_event(Event::Focus(false));
    ctx.handle_event(Event::Focus(true));
    ctx.inspector_mut().open = false;
    draw(&mut ctx);
    assert!(ctx.handle_event(Event::press(point)));
    assert!(ctx.pointer_captured());
    assert!(ctx.handle_event(Event::Release(point)));
    assert!(!ctx.pointer_captured());
    draw(&mut ctx);
    assert_eq!(clicks, 1);
}

#[test]
fn ime_handles_shortcut_and_escape_before_the_inspector() {
    let mut ctx = support::context();
    let input = FrameInput::new(960., 720.);
    let mut text = TextBuffer::new("Draft");
    let mut draw = |ctx: &mut Context, focus| {
        ctx.frame(input, |ui| {
            let edit = ui.text_edit(&mut text, "Title");
            if focus {
                ui.request_focus(&edit.id);
            }
        })
        .unwrap()
    };
    draw(&mut ctx, true);
    assert!(ctx.handle_event(Event::Preedit("私".into(), None)));
    draw(&mut ctx, false);
    assert!(ctx.composing());
    assert!(!ctx.handle_event(Event::Shortcut(Shortcut::function(12))));
    assert!(!ctx.inspector().open);
    ctx.inspector_mut().open = true;
    ctx.inspector_mut().picking = true;
    ctx.start_recording();
    assert!(ctx.handle_event(Event::key(Key::Escape, true)));
    assert!(ctx.inspector().picking);
    draw(&mut ctx, false);
    assert!(!ctx.composing());
    assert_eq!(text.text(), "Draft");
    let trace = ctx.stop_recording().unwrap();
    assert_eq!(trace.frames()[0].1, [Event::key(Key::Escape, true)]);
    assert!(ctx.handle_event(Event::key(Key::Escape, true)));
    assert!(!ctx.inspector().picking);
}

#[test]
fn live_recording_preserves_delays_and_allows_cancellation() {
    use std::time::Duration;
    use zest_widgets::testing::{Harness, Query};
    let mut app = Harness::new(
        support::context(),
        FrameInput::new(1100., 820.),
        0,
        |count, ui| screen(ui, count),
    )
    .unwrap();
    let toggle = || Event::Shortcut(Shortcut::function(12));
    app.send([toggle()]).unwrap();
    let q = |s| Query::new().named(s);
    app.find(q("Record until F12")).unwrap().click().unwrap();
    assert!(app.context().inspector().is_recording());
    app.advance(Duration::from_millis(200)).unwrap();
    app.find(q("Action")).unwrap().click().unwrap();
    assert_eq!(app.state, 1);
    app.send([toggle()]).unwrap();
    assert!(!app.context().inspector().is_recording());
    assert!(app.context().inspector().last_recording().is_some());
    app.find(q("Replay")).unwrap().click().unwrap();
    assert!(app.context().inspector().is_replaying());
    app.advance(Duration::from_millis(180)).unwrap();
    assert_eq!(app.state, 1);
    app.advance(Duration::from_millis(20)).unwrap();
    assert_eq!(app.state, 2);
    assert!(!app.context().inspector().is_replaying());
    app.find(q("Replay")).unwrap().click().unwrap();
    app.send([toggle()]).unwrap();
    app.advance(Duration::from_millis(250)).unwrap();
    assert_eq!(app.state, 2);
    app.find(q("Replay")).unwrap().click().unwrap();
    app.resize(Size::new(1000., 800.), ScaleFactor::new(1.).unwrap())
        .unwrap();
    app.advance(Duration::from_millis(250)).unwrap();
    assert_eq!(app.state, 2);
    app.find(q("Discard")).unwrap().click().unwrap();
    assert!(app.context().inspector().last_recording().is_none());
}

#[test]
fn replay_distinguishes_recorded_focus_loss_from_real_window_focus() {
    use std::time::Duration;
    use zest_widgets::testing::{Harness, Query};
    let mut app = Harness::new(
        support::context(),
        FrameInput::new(1100., 820.),
        0,
        |count, ui| screen(ui, count),
    )
    .unwrap();
    let toggle = || Event::Shortcut(Shortcut::function(12));
    let q = |s| Query::new().named(s);
    app.send([toggle()]).unwrap();
    app.find(q("Record until F12")).unwrap().click().unwrap();
    app.send([Event::Focus(false)]).unwrap();
    app.advance(Duration::from_millis(300)).unwrap();
    app.send([Event::Focus(true)]).unwrap();
    app.send([toggle()]).unwrap();

    // The trace puts the simulated window in the background. F12 still
    // belongs to the real host and cancellation must release the simulated blur.
    app.find(q("Replay")).unwrap().click().unwrap();
    app.advance(Duration::from_millis(100)).unwrap();
    assert!(app.context().inspector().is_replaying());
    app.send([toggle()]).unwrap();
    assert!(!app.context().inspector().is_replaying());
    app.find(q("Action")).unwrap().click().unwrap();
    assert_eq!(app.state, 1);

    // A resize also stops playback before the recorded gain.
    let input = app.input();
    app.find(q("Replay")).unwrap().click().unwrap();
    app.advance(Duration::from_millis(100)).unwrap();
    app.resize(Size::new(1120., 820.), input.scale).unwrap();
    assert!(!app.context().inspector().is_replaying());
    app.find(q("Action")).unwrap().click().unwrap();
    assert_eq!(app.state, 2);
    app.resize(input.viewport, input.scale).unwrap();

    // Real focus loss must keep input blocked even past the trace's focus gain.
    app.find(q("Replay")).unwrap().click().unwrap();
    app.advance(Duration::from_millis(100)).unwrap();
    assert!(app.context().inspector().is_replaying());
    app.send([Event::Focus(false)]).unwrap();
    assert!(!app.context().inspector().is_replaying());
    app.advance(Duration::from_millis(400)).unwrap();
    app.send([toggle()]).unwrap();
    assert!(app.context().inspector().open);
    app.send([Event::Focus(true)]).unwrap();
    app.send([toggle()]).unwrap();
    assert!(!app.context().inspector().open);
}

#[test]
fn picking_reaches_covered_widgets_and_moves_the_inspector_aside() {
    use zest_widgets::testing::{Harness, Query};
    let mut app = Harness::new(
        support::context(),
        FrameInput::new(1024., 720.),
        0,
        |count, ui| {
            ui.panel(Panel::column().absolute(772., 200.).width(180.), |ui| {
                if ui.button("Under inspector").clicked() {
                    *count += 1;
                }
            });
        },
    )
    .unwrap();
    let q = |s| Query::new().named(s);
    let target = app
        .find(q("Under inspector"))
        .unwrap()
        .target()
        .id()
        .clone();
    let point = Point::new(801., 215.);
    app.send([Event::Shortcut(Shortcut::function(12))]).unwrap();
    assert!(app.find(q("Close")).unwrap().bounds().unwrap().origin.x > 512.);
    app.find(q("Pick widget")).unwrap().click().unwrap();
    app.send([Event::Move(point)]).unwrap();
    assert!(app.context().inspector().picking);
    app.send([Event::press(point), Event::Release(point)])
        .unwrap();
    assert_eq!(app.state, 0);
    assert_eq!(app.context().inspector().selected.as_ref(), Some(&target));
    assert!(app.find(q("Close")).unwrap().bounds().unwrap().origin.x < 512.);
    app.find(q("Pick widget")).unwrap().click().unwrap();
    app.key(Key::Escape).unwrap();
    assert!(!app.context().inspector().picking);
    assert_eq!(app.context().inspector().selected.as_ref(), Some(&target));
}

#[test]
fn damage_detects_paint_changes_without_layout_and_clears_when_stable() {
    let mut ctx = support::context();
    ctx.inspector_mut().open = true;
    ctx.inspector_mut().damage = true;
    let render = |ctx: &mut Context, color| {
        ctx.frame(FrameInput::new(940., 760.), |ui| {
            ui.panel(
                Panel::column().width(185.).height(71.).background(color),
                |_| {},
            );
        })
        .unwrap()
    };
    let first = render(&mut ctx, Color::WHITE);
    let area = first.layout.boxes()[1].bounds;
    let draw_changed = |ctx: &Context| {
        ctx.inspector()
            .changes()
            .iter()
            .any(|(rect, reason)| *rect == area && reason.starts_with("Draw commands changed"))
    };
    render(&mut ctx, Color::BLACK);
    assert!(draw_changed(&ctx));
    render(&mut ctx, Color::BLACK);
    assert!(!draw_changed(&ctx));
    ctx.inspector_mut().damage = false;
    render(&mut ctx, Color::WHITE);
    assert!(!draw_changed(&ctx));
}

#[test]
fn picked_outline_uses_the_current_transform_instead_of_a_bounding_box() {
    use zest_paint::Primitive;
    let mut ctx = support::context();
    ctx.inspector_mut().open = true;
    let render = |ctx: &mut Context, angle| {
        ctx.frame(FrameInput::new(940., 760.), |ui| {
            ui.panel(
                Panel::column()
                    .absolute(60., 110.)
                    .width(150.)
                    .height(64.)
                    .rotate(angle),
                |_| {},
            );
        })
        .unwrap()
    };
    let first = render(&mut ctx, 0.3);
    let id = first.layout.boxes()[1].id.clone();
    ctx.inspector_mut().selected = Some(id.clone());
    let frame = render(&mut ctx, 0.6);
    let panel = frame.layout.path_to_root(&id).next().unwrap();
    let mut matrix = Affine::IDENTITY;
    let mut found = false;
    for command in frame.display_list.primitives() {
        match command {
            Primitive::Transform(t) => matrix = t,
            Primitive::RoundedRect { rect, .. }
                if rect.border_color == Color::rgb(0x00a1ff).linear() =>
            {
                assert_eq!(matrix, panel.transform);
                assert_eq!(rect.bounds, panel.bounds);
                found = true;
            }
            _ => {}
        }
    }
    assert!(found);
    assert_eq!(matrix, Affine::IDENTITY);
}
