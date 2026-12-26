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

fn compose_frame(
    ctx: &mut Context,
    text: &mut TextBuffer,
    focus_title: Option<bool>,
    size: FrameInput,
) -> Frame {
    ctx.frame(size, |ui| {
        let title = ui.text_edit(text, "Title");
        let save = ui.button("Save");
        if let Some(title_requested) = focus_title {
            ui.request_focus(if title_requested { &title.id } else { &save.id });
        }
    })
    .unwrap()
}

#[test]
fn composition_ends_on_focus_loss_even_if_the_title_regains_focus_before_drawing() {
    for queued in [false, true] {
        for route in ["window", "tab", "semantic", "pointer", "request"] {
            let mut ctx = support::context();
            let size = FrameInput::new(500., 320.);
            let mut text = TextBuffer::new("Draft");
            let frame = compose_frame(&mut ctx, &mut text, Some(true), size);
            let title = ctx
                .scene()
                .semantic_target(ctx.scene().focused().unwrap())
                .unwrap();
            let button = &frame.layout.boxes()[2];
            let save = ctx.scene().semantic_target(&button.id).unwrap();
            assert!(ctx.handle_event(Event::Preedit("字".into(), None)));
            if !queued {
                compose_frame(&mut ctx, &mut text, None, size);
                assert!(ctx.composing());
            }
            match route {
                "window" => {
                    assert!(ctx.handle_event(Event::Focus(false)));
                    assert!(ctx.handle_event(Event::Focus(true)));
                }
                "tab" => {
                    assert!(ctx.handle_event(Event::key(Key::Tab, true)));
                    assert_eq!(ctx.scene().focused(), Some(save.id()));
                    assert!(ctx.handle_event(Event::key(Key::Tab, true)));
                }
                "semantic" => {
                    assert!(ctx.focus(&save));
                    assert!(ctx.focus(&title));
                }
                "pointer" => {
                    let origin = button.bounds.origin;
                    let p = Point::new(origin.x + 4., origin.y + 4.);
                    assert!(ctx.handle_event(Event::press(p)));
                    assert_eq!(ctx.scene().focused(), Some(save.id()));
                    assert!(ctx.handle_event(Event::Cancel));
                    assert!(ctx.focus(&title));
                }
                _ => {
                    compose_frame(&mut ctx, &mut text, Some(false), size);
                    assert_eq!(ctx.scene().focused(), Some(save.id()));
                    assert!(ctx.focus(&title));
                }
            }
            assert_eq!(ctx.scene().focused(), Some(title.id()));
            assert!(!ctx.composing(), "{route}, queued = {queued}");
            assert!(ctx.handle_event(Event::Text("!".into())));
            compose_frame(&mut ctx, &mut text, None, size);
            assert_eq!(text.text(), "Draft!", "{route}, queued = {queued}");
            assert!(text.preedit().is_none());
            assert!(text.undo().unwrap());
            assert_eq!(text.text(), "Draft");
            assert!(!text.undo().unwrap());
        }
    }
}

#[test]
fn ime_ownership_changes_immediately_within_an_event_batch() {
    let mut ctx = support::context();
    let size = FrameInput::new(500., 320.);
    let mut text = TextBuffer::new("Draft");
    text.select_all().unwrap();
    compose_frame(&mut ctx, &mut text, Some(true), size);
    let title = ctx
        .scene()
        .semantic_target(ctx.scene().focused().unwrap())
        .unwrap();
    let toggle = || Event::Shortcut(Shortcut::function(12));
    assert!(ctx.handle_event(Event::Preedit("私".into(), None)));
    assert!(ctx.composing());
    assert!(!ctx.handle_event(toggle()));
    assert!(ctx.editor_snapshot(title.id()).is_none());
    assert!(ctx.selected_text().is_none());
    assert!(!ctx.replace_text(&title, "replacement"));
    assert!(ctx.handle_event(Event::key(Key::Escape, true)));
    assert!(!ctx.composing());
    assert!(ctx.handle_event(toggle()));
    assert!(ctx.inspector().open);
    ctx.inspector_mut().open = false;
    assert!(ctx.handle_event(Event::Preedit("新".into(), None)));
    assert!(ctx.handle_event(Event::Commit("新規".into())));
    assert!(!ctx.composing());
    assert!(ctx.handle_event(Event::Focus(false)));
    assert!(ctx.handle_event(Event::Focus(true)));
    assert!(ctx.handle_event(Event::Preedit("田".into(), None)));
    compose_frame(&mut ctx, &mut text, None, size);
    assert_eq!(text.text(), "新規");
    assert_eq!(text.preedit().unwrap().text(), "田");
    assert!(ctx.composing());
    assert!(ctx.handle_event(Event::Preedit(String::new(), None)));
    assert!(!ctx.composing());
    compose_frame(&mut ctx, &mut text, None, size);
    assert!(text.undo().unwrap());
    assert_eq!(text.text(), "Draft");
    assert_eq!(text.selected_text(), "Draft");
}

#[test]
fn a_clipped_editor_keeps_ime_ownership_without_paragraph_geometry() {
    let mut ctx = support::context();
    let size = FrameInput::new(500., 320.);
    let mut text = TextBuffer::new("Draft");
    compose_frame(&mut ctx, &mut text, Some(true), size);
    assert!(ctx.handle_event(Event::Preedit("字".into(), None)));
    compose_frame(&mut ctx, &mut text, None, FrameInput::new(0., 0.));
    assert!(ctx.composing());
    assert!(!ctx.handle_event(Event::Shortcut(Shortcut::function(12))));
    assert!(ctx.handle_event(Event::key(Key::Escape, true)));
    assert!(!ctx.composing());
    compose_frame(&mut ctx, &mut text, None, size);
    assert!(text.preedit().is_none());
    assert_eq!(text.text(), "Draft");
}

#[test]
fn a_focused_buffer_receives_text_and_ime_notifications_during_font_replacement() {
    let mut ctx = support::context();
    let size = FrameInput::new(500., 320.);
    let mut text = TextBuffer::new("Draft");
    compose_frame(&mut ctx, &mut text, Some(true), size);
    assert!(ctx.handle_event(Event::Preedit("字".into(), None)));
    compose_frame(&mut ctx, &mut text, None, size);
    replace_fonts(&mut ctx);
    assert!(ctx.composing());
    assert!(ctx.handle_event(Event::key(Key::Escape, true)));
    assert!(!ctx.composing());
    assert!(ctx.handle_event(Event::Preedit("日".into(), None)));
    assert!(ctx.handle_event(Event::Commit("日本".into())));
    assert!(ctx.handle_event(Event::Text("!".into())));
    compose_frame(&mut ctx, &mut text, None, size);
    assert!(!ctx.composing());
    assert_eq!(text.text(), "Draft日本!");
    assert!(text.undo().unwrap());
    assert_eq!(text.text(), "Draft日本");
    assert!(text.undo().unwrap());
    assert_eq!(text.text(), "Draft");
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
