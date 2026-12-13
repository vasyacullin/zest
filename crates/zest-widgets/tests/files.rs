#![cfg(feature = "default-fonts")]
use std::path::PathBuf;
use zest_widgets::prelude::*;

#[test]
fn drag_hover_and_drop_work_over_a_non_focused_window_and_clear_after_delivery() {
    let mut ctx = Context::new();
    let size = Size::new(420., 280.);
    ctx.frame(size, |_| {}).unwrap();
    ctx.handle_event(Event::Focus(false));
    let a = PathBuf::from("Тема.json");
    let b = PathBuf::from("Second.json");
    assert!(ctx.handle_event(Event::HoveredFile(a.clone())));
    assert!(!ctx.handle_event(Event::HoveredFile(a.clone())));
    assert!(ctx.handle_event(Event::HoveredFile(b.clone())));
    ctx.frame(size, |ui| {
        assert_eq!(ui.hovered_files(), [a.clone(), b.clone()]);
        assert!(ui.take_dropped_files().is_empty());
    })
    .unwrap();
    assert!(ctx.handle_event(Event::HoveredFileCancelled));
    assert!(!ctx.handle_event(Event::HoveredFileCancelled));
    ctx.handle_event(Event::HoveredFile(a.clone()));
    assert!(ctx.handle_event(Event::DroppedFile(a.clone())));
    assert!(ctx.handle_event(Event::DroppedFile(b.clone())));
    ctx.frame(size, |ui| {
        assert!(ui.hovered_files().is_empty());
        ui.enabled(false, |ui| assert!(ui.take_dropped_files().is_empty()));
        assert_eq!(ui.take_dropped_files(), [a, b]);
        assert!(ui.take_dropped_files().is_empty());
    })
    .unwrap();
    ctx.frame(size, |ui| assert!(ui.take_dropped_files().is_empty()))
        .unwrap();
}

#[test]
fn background_cannot_consume_files_intended_for_a_dialog() {
    let mut ctx = Context::new();
    let size = Size::new(340., 260.);
    let draw = |ctx: &mut Context, dropped: bool| {
        ctx.frame(size, |ui| {
            assert!(ui.take_dropped_files().is_empty());
            ui.modal("drop", 240.0, |ui| {
                ui.label("Import");
                assert_eq!(ui.take_dropped_files().len(), usize::from(dropped));
            });
        })
        .unwrap();
    };
    draw(&mut ctx, false);
    ctx.handle_event(Event::DroppedFile("data.txt".into()));
    draw(&mut ctx, true);
    draw(&mut ctx, false);
}
