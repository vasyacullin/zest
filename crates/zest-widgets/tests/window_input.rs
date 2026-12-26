mod support;
use std::path::PathBuf;
use zest_widgets::prelude::*;

fn draw(ctx: &mut Context, request_focus: bool) -> Frame {
    let mut text = TextBuffer::new("Draft");
    ctx.frame(FrameInput::new(420., 240.), |ui| {
        let editor = ui.text_edit(&mut text, "Title");
        if request_focus {
            ui.request_focus(&editor.id);
        }
    })
    .unwrap()
}

fn replace_fonts(ctx: &mut Context) {
    ctx.set_fonts(&[include_bytes!("../../../assets/fonts/NotoSans.ttf")])
        .unwrap();
    assert!(ctx.layout().is_none());
}

#[test]
fn inactive_window_blocks_focus_and_input_from_the_first_frame() {
    let mut ctx = support::context();
    assert!(ctx.handle_event(Event::Focus(false)));
    assert!(!ctx.handle_event(Event::Focus(false)));
    assert!(!draw(&mut ctx, true).wants_text_input);
    assert!(ctx.scene().focused().is_none());
    assert!(!ctx.handle_event(Event::Text("ignored".into())));
    assert!(ctx.handle_event(Event::Focus(true)));
    assert!(ctx.scene().focused().is_none());
    assert!(ctx.handle_event(Event::key(Key::Tab, true)));
    assert!(draw(&mut ctx, false).wants_text_input);
}

#[test]
fn file_events_reach_the_next_frame_even_before_layout() {
    let mut ctx = support::context();
    let size = FrameInput::new(420., 240.);
    let a = PathBuf::from("Тема.json");
    let b = PathBuf::from("Draft.txt");
    for _ in 0..2 {
        assert!(ctx.layout().is_none());
        assert!(ctx.handle_event(Event::HoveredFile(a.clone())));
        assert!(!ctx.handle_event(Event::HoveredFile(a.clone())));
        assert!(ctx.handle_event(Event::HoveredFileCancelled));
        assert!(!ctx.handle_event(Event::HoveredFileCancelled));
        assert!(ctx.handle_event(Event::Focus(false)));
        assert!(ctx.handle_event(Event::DroppedFile(a.clone())));
        assert!(ctx.handle_event(Event::DroppedFile(b.clone())));
        assert!(ctx.handle_event(Event::HoveredFile(b.clone())));
        ctx.frame(size, |ui| {
            assert_eq!(ui.take_dropped_files(), [a.clone(), b.clone()]);
            assert_eq!(ui.hovered_files(), std::slice::from_ref(&b));
        })
        .unwrap();
        assert!(ctx.handle_event(Event::Focus(true)));
        assert!(ctx.handle_event(Event::Cancel));
        ctx.frame(size, |ui| {
            assert!(ui.take_dropped_files().is_empty());
            assert!(ui.hovered_files().is_empty());
        })
        .unwrap();
        replace_fonts(&mut ctx);
    }
}

#[test]
fn losing_layout_does_not_strand_capture_or_hover() {
    for event in [Event::Focus(false), Event::Cancel] {
        let mut ctx = support::context();
        let frame = draw(&mut ctx, true);
        let id = ctx.scene().focused().unwrap().clone();
        let origin = frame.layout.visible_bounds(&id).unwrap().origin;
        let point = Point::new(origin.x + 4., origin.y + 4.);
        assert!(ctx.handle_event(Event::press(point)));
        assert!(ctx.pointer_captured());
        replace_fonts(&mut ctx);
        assert!(!ctx.handle_event(Event::press(point)));
        let blur = event == Event::Focus(false);
        assert!(ctx.handle_event(event));
        assert!(!ctx.pointer_captured());
        assert_eq!(ctx.cursor(), Cursor::Default);
        assert_eq!(ctx.scene().focused().is_none(), blur);
        assert_eq!(draw(&mut ctx, false).wants_text_input, !blur);
        if blur {
            assert!(ctx.handle_event(Event::Focus(true)));
            assert_eq!(ctx.scene().focused(), Some(&id));
        }
        assert!(ctx.handle_event(Event::press(point)));
    }
}

#[test]
fn focus_return_during_font_change_rechecks_the_new_layout_and_instance() {
    for change in ["unchanged", "recreated", "hidden", "disabled"] {
        let mut ctx = support::context();
        let mut editor = TextBuffer::new("Draft");
        let mut show = |ctx: &mut Context, request: bool| {
            let height = if !request && change == "hidden" {
                0.
            } else {
                240.
            };
            ctx.frame(FrameInput::new(420., height), |ui| {
                ui.enabled(request || change != "disabled", |ui| {
                    let response = ui.text_edit(&mut editor, "Title");
                    if request {
                        ui.request_focus(&response.id);
                    }
                });
            })
            .unwrap()
        };
        assert!(show(&mut ctx, true).wants_text_input);
        let id = ctx.scene().focused().unwrap().clone();
        assert!(ctx.handle_event(Event::Focus(false)));
        replace_fonts(&mut ctx);
        assert!(ctx.handle_event(Event::Focus(true)));
        assert!(ctx.scene().focused().is_none());
        assert!(!ctx.handle_event(Event::Text("stale".into())));
        if change == "recreated" {
            ctx.frame(FrameInput::new(420., 240.), |_| {}).unwrap();
        }
        let current = show(&mut ctx, false);
        let restore = change == "unchanged";
        assert_eq!(ctx.scene().focused(), restore.then_some(&id), "{change}");
        assert_eq!(current.wants_text_input, restore);
    }
}

#[test]
fn releases_without_layout_end_the_matching_gesture_without_clicking() {
    for kind in ["mouse", "tap", "cancelled", "space", "enter"] {
        let mut ctx = support::context();
        let mut clicks = 0;
        let draw = |ctx: &mut Context, clicks: &mut usize| {
            ctx.frame(FrameInput::new(420., 240.), |ui| {
                let button = ui.button("Save");
                *clicks += usize::from(button.clicked());
            })
            .unwrap()
        };
        let frame = draw(&mut ctx, &mut clicks);
        assert!(ctx.handle_event(Event::key(Key::Tab, true)));
        let id = ctx.scene().focused().unwrap().clone();
        let origin = frame.layout.visible_bounds(&id).unwrap().origin;
        let position = Point::new(origin.x + 4., origin.y + 4.);
        let touch = |id, phase| Event::Touch {
            id,
            phase,
            position,
        };
        let (down, up) = match kind {
            "mouse" => (Event::press(position), Event::Release(position)),
            "tap" => (touch(5, TouchPhase::Start), touch(5, TouchPhase::End)),
            "cancelled" => (touch(5, TouchPhase::Start), touch(5, TouchPhase::Cancel)),
            _ => {
                let key = if kind == "space" {
                    Key::Space
                } else {
                    Key::Enter
                };
                (Event::key(key, true), Event::key(key, false))
            }
        };
        ctx.handle_event(down.clone());
        draw(&mut ctx, &mut clicks);
        replace_fonts(&mut ctx);
        if matches!(kind, "tap" | "cancelled") {
            assert_eq!(ctx.active_touch(), Some(5));
            assert!(!ctx.handle_event(touch(9, TouchPhase::End)));
            assert_eq!(ctx.active_touch(), Some(5));
        }
        ctx.handle_event(up.clone());
        assert_eq!(ctx.active_touch(), None, "{kind}");
        assert!(!ctx.pointer_captured(), "{kind}");
        assert!(!ctx.scene().state(&id).unwrap().pressed(), "{kind}");
        draw(&mut ctx, &mut clicks);
        assert_eq!(clicks, 0);
        ctx.handle_event(down);
        ctx.handle_event(if kind == "cancelled" {
            touch(5, TouchPhase::End)
        } else {
            up
        });
        draw(&mut ctx, &mut clicks);
        assert_eq!(clicks, 1, "{kind}");
    }
}

#[test]
fn leaving_between_layouts_disarms_hover_without_ending_capture() {
    let mut ctx = support::context();
    let frame = draw(&mut ctx, true);
    let id = ctx.scene().focused().unwrap().clone();
    let start = frame.layout.visible_bounds(&id).unwrap().origin;
    let point = Point::new(start.x + 4., start.y + 4.);
    assert!(ctx.handle_event(Event::press(point)));
    assert!(ctx.scene().state(&id).unwrap().hovered());
    replace_fonts(&mut ctx);
    assert!(ctx.handle_event(Event::Leave));
    assert!(ctx.pointer_captured());
    let state = ctx.scene().state(&id).unwrap();
    assert!(!state.hovered() && !state.pressed());
    draw(&mut ctx, false);
    assert!(!ctx.scene().state(&id).unwrap().hovered());
    assert!(ctx.handle_event(Event::Move(point)));
    assert!(ctx.scene().state(&id).unwrap().pressed());
    assert!(ctx.handle_event(Event::Release(point)));
}
