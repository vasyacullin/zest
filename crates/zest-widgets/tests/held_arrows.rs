#![cfg(feature = "default-fonts")]
use zest_widgets::prelude::*;

const CLEAR: [bool; 4] = [false; 4];
const LEFT: [bool; 4] = [true, false, false, false];
const POINT: Point<Logical> = Point::new(40., 40.);

struct Desk {
    ctx: Context,
    text: TextBuffer,
    canvas: bool,
    opt_in: bool,
    enabled: bool,
    modal: bool,
    canvas_id: Option<WidgetId>,
}

#[derive(Default)]
struct Sample {
    arrows: [bool; 4],
    early_arrows: [bool; 4],
    discrete_left: bool,
    canvas_focused: bool,
    text_focused: bool,
}

impl Desk {
    fn new() -> Self {
        Self {
            ctx: Context::new(),
            text: TextBuffer::new("abc"),
            canvas: true,
            opt_in: true,
            enabled: true,
            modal: false,
            canvas_id: None,
        }
    }

    fn canvas_focus(&mut self) {
        self.draw();
        assert!(self.ctx.handle_event(Event::press(POINT)));
        self.ctx.handle_event(Event::Release(POINT));
        assert!(self.draw().canvas_focused);
    }

    fn draw(&mut self) -> Sample {
        let mut sample = Sample::default();
        self.ctx
            .frame(FrameInput::new(320., 240.), |ui| {
                if self.modal {
                    ui.modal("dialog", 200., |ui| {
                        ui.button("OK");
                    });
                }
                if let Some(id) = &self.canvas_id {
                    sample.early_arrows = ui.sample_held_arrows(id);
                }
                if self.canvas {
                    ui.enabled(self.enabled, |ui| {
                        let r = ui.canvas(
                            "Game viewport",
                            Style {
                                width: Length::Px(300.),
                                height: Length::Px(120.),
                                ..Default::default()
                            },
                            true,
                            |_, _| Ok(()),
                        );
                        if self.opt_in {
                            sample.arrows = ui.held_arrows_for(&r.id);
                        }
                        sample.discrete_left = r.key_pressed(Key::Left);
                        sample.canvas_focused = r.has_focus();
                        self.canvas_id = Some(r.id.clone());
                    });
                }
                sample.text_focused = ui.text_edit(&mut self.text, "Name").has_focus();
            })
            .unwrap();
        sample
    }

    fn key(&mut self, key: Key, pressed: bool) -> bool {
        self.ctx.handle_event(Event::key(key, pressed))
    }
}

fn repeat(key: Key) -> Event {
    Event::Key {
        key,
        pressed: true,
        repeat: true,
        modifiers: Modifiers::default(),
    }
}

#[test]
fn holds_require_focus_and_report_only_plain_transitions() {
    let mut desk = Desk::new();
    desk.draw();
    assert!(!desk.key(Key::Left, true));
    desk.canvas_focus();
    assert!(!desk.ctx.handle_event(repeat(Key::Left)));
    assert!(!desk.key(Key::Left, false));
    assert!(desk.key(Key::Left, true));
    let sample = desk.draw();
    assert_eq!(sample.arrows, LEFT);
    assert_eq!(sample.early_arrows, LEFT);
    assert!(!sample.discrete_left);
    assert!(!desk.ctx.handle_event(repeat(Key::Left)));
    assert!(desk.key(Key::Up, true));
    assert_eq!(desk.draw().arrows, [true, false, true, false]);
    assert!(desk.key(Key::Left, false));
    assert_eq!(desk.draw().arrows, [false, false, true, false]);
    assert!(desk.ctx.handle_event(Event::Key {
        key: Key::Left,
        pressed: true,
        repeat: false,
        modifiers: Modifiers {
            command: true,
            ..Default::default()
        },
    }));
    assert_eq!(desk.draw().arrows, CLEAR);
    assert!(desk.key(Key::Down, true));
    assert!(desk.ctx.release_held_arrows());
    assert!(!desk.ctx.release_held_arrows());
    assert_eq!(desk.draw().arrows, CLEAR);
}

#[test]
fn cancelled_and_blurred_holds_do_not_resume_when_focus_returns() {
    let mut desk = Desk::new();
    desk.canvas_focus();
    assert!(desk.key(Key::Left, true));
    assert_eq!(desk.draw().arrows, LEFT);
    assert!(desk.ctx.handle_event(Event::Cancel));
    assert_eq!(desk.draw().arrows, CLEAR);
    assert!(desk.key(Key::Left, true));
    assert!(desk.ctx.handle_event(Event::Focus(false)));
    assert_eq!(desk.draw().arrows, CLEAR);
    assert!(!desk.key(Key::Left, true));
    assert!(desk.ctx.handle_event(Event::Focus(true)));
    assert!(desk.draw().canvas_focused);
    assert!(!desk.ctx.handle_event(repeat(Key::Left)));
    assert_eq!(desk.draw().arrows, CLEAR);
}

#[test]
fn tab_releases_the_hold_without_stealing_editor_navigation_or_text() {
    let mut desk = Desk::new();
    desk.canvas_focus();
    assert!(desk.key(Key::Left, true));
    assert!(desk.key(Key::Tab, true));
    assert!(desk.draw().text_focused);
    assert!(!desk.key(Key::Left, false));
    assert!(desk.key(Key::End, true));
    desk.draw();
    assert!(desk.key(Key::Left, true));
    desk.draw();
    assert!(desk.ctx.handle_event(Event::Text("X".into())));
    assert_eq!(desk.draw().arrows, CLEAR);
    assert_eq!(desk.text.text(), "abXc");
    desk.canvas_focus();
    assert!(!desk.ctx.handle_event(repeat(Key::Left)));
    desk.opt_in = false;
    desk.draw();
    assert!(desk.key(Key::Left, true));
    let sample = desk.draw();
    assert_eq!(sample.arrows, CLEAR);
    assert!(sample.discrete_left);
    assert!(!desk.key(Key::Left, false));
}

#[test]
fn disabled_removed_and_modal_canvases_never_inherit_old_holds() {
    let mut desk = Desk::new();
    let changes: [fn(&mut Desk, bool); 4] = [
        |d: &mut Desk, active| d.enabled = active,
        |d: &mut Desk, active| d.canvas = active,
        |d: &mut Desk, active| d.modal = !active,
        |d: &mut Desk, active| d.opt_in = active,
    ];
    for change in changes {
        desk.canvas_focus();
        assert!(desk.key(Key::Left, true));
        assert_eq!(desk.draw().arrows, LEFT);
        change(&mut desk, false);
        desk.draw();
        change(&mut desk, true);
        desk.canvas_focus();
        assert!(!desk.ctx.handle_event(repeat(Key::Left)));
        assert_eq!(desk.draw().arrows, CLEAR);
    }
}

#[test]
fn early_sampling_rejects_new_modal_and_cannot_keep_a_scope_registered() {
    let mut desk = Desk::new();
    desk.canvas_focus();
    assert!(desk.key(Key::Left, true));
    desk.modal = true;
    assert_eq!(desk.draw().early_arrows, CLEAR);
    desk.modal = false;
    desk.canvas_focus();
    assert!(desk.key(Key::Left, true));
    desk.opt_in = false;
    // The former registration can be read as the view begins, but the read
    // does not register the current frame or keep the focus owner's hold alive.
    assert_eq!(desk.draw().early_arrows, LEFT);
    assert_eq!(desk.draw().early_arrows, CLEAR);
}
