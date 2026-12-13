#![cfg(feature = "default-fonts")]
use zest_widgets::prelude::*;

const OPEN: Shortcut = Shortcut::command('k');
const HELP: Shortcut = Shortcut::function(1);

#[test]
fn shortcut_order_disabled_scopes_focus_loss_and_consumption() {
    let mut ctx = Context::new();
    let size = FrameInput::new(500.0, 300.0);
    assert_eq!(OPEN, Shortcut::command('K'));
    assert_ne!(OPEN, OPEN.shift());
    assert_eq!(HELP.shift().to_string(), "Shift+F1");
    ctx.frame(size, |_| {}).unwrap();
    assert!(!ctx.handle_event(Event::Shortcut(Shortcut::function(0))));
    assert!(!ctx.handle_event(Event::Shortcut(Shortcut::command('#'))));
    for key in [HELP, OPEN, OPEN.shift()] {
        assert!(ctx.handle_event(Event::Shortcut(key)));
    }
    let frame = ctx
        .frame(size, |ui| {
            ui.enabled(false, |ui| assert!(!ui.take_shortcut(OPEN)));
            assert!(ui.take_shortcut(OPEN));
            assert!(!ui.take_shortcut(OPEN));
            assert_eq!(ui.take_shortcut_if(|_| true), Some(HELP));
            assert_eq!(ui.take_shortcut_if(|_| true), Some(OPEN.shift()));
        })
        .unwrap();
    assert_eq!(frame.repaint_after, Some(std::time::Duration::ZERO));
    assert!(ctx.handle_event(Event::Shortcut(OPEN)));
    ctx.handle_event(Event::Focus(false));
    ctx.handle_event(Event::Focus(true));
    ctx.frame(size, |ui| assert!(!ui.take_shortcut(OPEN)))
        .unwrap();
}

#[test]
fn modal_owns_shortcuts_and_ime_cancellation_takes_precedence() {
    let mut ctx = Context::new();
    let mut editor = TextBuffer::new("abc");
    let mut draw = |ctx: &mut Context, shortcuts, escape| {
        ctx.frame(FrameInput::new(500.0, 300.0), |ui| {
            assert!(!ui.take_shortcut(OPEN));
            ui.modal("dialog", 320.0, |ui| {
                ui.text_edit(&mut editor, "Search");
                assert_eq!(ui.take_shortcut(OPEN), shortcuts);
                assert_eq!(ui.escape_pressed(), escape);
            });
            assert!(!ui.take_shortcut(OPEN));
        })
        .unwrap();
    };
    draw(&mut ctx, false, false);
    for c in "acvxyz".chars() {
        assert!(!ctx.handle_event(Event::Shortcut(Shortcut::command(c))));
    }
    assert!(ctx.handle_event(Event::Shortcut(OPEN)));
    draw(&mut ctx, true, false);
    assert!(ctx.handle_event(Event::Preedit("字".into(), None)));
    draw(&mut ctx, false, false);
    assert!(ctx.composing());
    assert!(!ctx.handle_event(Event::Shortcut(HELP)));
    assert!(ctx.handle_event(Event::key(Key::Escape, true)));
    draw(&mut ctx, false, false);
    assert!(!ctx.composing());
    ctx.handle_event(Event::key(Key::Escape, false));
    ctx.handle_event(Event::key(Key::Escape, true));
    draw(&mut ctx, false, true);
    assert_eq!(editor.text(), "abc");
}
