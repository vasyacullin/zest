#![cfg(feature = "default-fonts")]
use zest_core::semantics::{SemanticQuery, SemanticTarget};
use zest_widgets::{TouchPhase::*, prelude::*};

fn touch(id: u64, phase: TouchPhase, x: f64, y: f64) -> Event {
    Event::Touch {
        id,
        phase,
        position: Point::new(x, y),
    }
}

fn target(ctx: &Context, name: &str) -> SemanticTarget {
    ctx.semantics()
        .find_target(SemanticQuery::new().named(name))
        .unwrap()
}

fn form(ctx: &mut Context, enabled: bool) -> bool {
    let mut clicked = false;
    ctx.frame(FrameInput::new(320.0, 160.0), |ui| {
        clicked = ui.enabled(enabled, |ui| ui.button("Save").clicked());
    })
    .unwrap();
    clicked
}

#[test]
fn rounded_panel_uses_its_paint_masks_for_touch_and_pointer_clicks() {
    let mut ctx = Context::new();
    ctx.root = Panel::column().fill();
    let render = |ctx: &mut Context| {
        let mut clicked = false;
        let frame = ctx
            .frame(FrameInput::new(100., 100.), |ui| {
                ui.panel(Panel::column().fill().clip_rounded(50.), |ui| {
                    clicked = ui
                        .canvas(
                            "round",
                            Style {
                                width: Length::Percent(1.),
                                height: Length::Percent(1.),
                                ..Default::default()
                            },
                            true,
                            |p, info| {
                                p.quad(Quad {
                                    bounds: info.bounds,
                                    color: [1.; 4],
                                })
                            },
                        )
                        .clicked();
                });
            })
            .unwrap();
        let mask = frame.display_list.rounded_clips().last().unwrap().clip;
        assert_eq!(
            mask,
            RoundedClip::new(Rect::from_xywh(0., 0., 100., 100.), 50.)
        );
        clicked
    };
    assert!(!render(&mut ctx));
    for (p, expected) in [(1., false), (15., true), (50., true), (99., false)] {
        let point = Point::new(p, p);
        assert_eq!(ctx.press_target(point).is_some(), expected);
        ctx.handle_event(touch(1, Start, p, p));
        ctx.handle_event(touch(1, End, p, p));
        assert_eq!(render(&mut ctx), expected);
        ctx.handle_event(Event::press(point));
        ctx.handle_event(Event::Release(point));
        assert_eq!(render(&mut ctx), expected);
    }
}

#[test]
fn a_tap_is_deferred_fires_once_and_leaves_no_hover() {
    let mut ctx = Context::new();
    form(&mut ctx, true);
    let save = target(&ctx, "Save");
    ctx.handle_event(touch(7, Start, 40.0, 36.0));
    assert_eq!(ctx.active_touch(), Some(7));
    assert!(!ctx.handle_event(touch(8, Start, 45.0, 36.0)));
    assert!(!ctx.handle_event(touch(8, End, 45.0, 36.0)));
    assert!(!ctx.handle_event(Event::press(Point::new(40.0, 36.0))));
    assert!(!ctx.handle_event(touch(7, Move, 41.0, 35.0)));
    assert!(!form(&mut ctx, true));
    assert!(ctx.scene().focused().is_none());
    assert!(ctx.handle_event(touch(7, End, 42.0, 35.0)));
    assert!(form(&mut ctx, true));
    assert_eq!(ctx.scene().focused(), Some(save.id()));
    assert_eq!(ctx.active_touch(), None);
    let state = ctx.scene().state(save.id()).unwrap();
    assert!(!state.pressed() && !state.hovered());
    assert!(!ctx.handle_event(touch(7, End, 42.0, 35.0)));
    assert!(!form(&mut ctx, true));
}

#[test]
fn cancelled_and_stale_contacts_do_not_activate_a_replacement() {
    let mut ctx = Context::new();
    form(&mut ctx, true);
    for case in 0..6 {
        ctx.handle_event(touch(1, Start, 45.0, 36.0));
        match case {
            0 => {
                ctx.frame(FrameInput::new(320.0, 160.0), |_| {}).unwrap();
            }
            1 => {
                form(&mut ctx, false);
            }
            2 => {
                ctx.handle_event(touch(1, Cancel, 45.0, 36.0));
            }
            3 => {
                ctx.handle_event(Event::Focus(false));
                ctx.handle_event(Event::Focus(true));
            }
            4 => {
                ctx.handle_event(touch(1, Move, f64::NAN, 36.0));
            }
            _ => {
                // Passing the slop threshold at an edge disarms the tap
                // even if no scroll was possible and the finger returns.
                ctx.handle_event(touch(1, Move, 45.0, 56.0));
            }
        }
        form(&mut ctx, true);
        ctx.handle_event(touch(1, End, 45.0, 36.0));
        assert!(!form(&mut ctx, true), "case {case}");
        assert!(ctx.active_touch().is_none());
    }
}

#[test]
fn scrolling_survives_virtualized_rows_and_a_pointer_leaving_the_clip() {
    let mut ctx = Context::new();
    let mut list = ListLayout::fixed(100_000, 40.0).unwrap().overscan(0);
    let mut draw = |ctx: &mut Context| {
        let mut offset = 0.0;
        ctx.frame(FrameInput::new(320.0, 260.0), |ui| {
            offset = list
                .show(
                    ui,
                    "items",
                    160.0,
                    |i| i,
                    |ui, i| {
                        assert!(!ui.button(format!("Item {i}")).clicked());
                    },
                )
                .offset;
            ui.panel(Panel::column().height(800.0), |_| {});
        })
        .unwrap();
        offset
    };
    assert_eq!(draw(&mut ctx), 0.0);
    let row = target(&ctx, "Item 2");
    ctx.handle_event(touch(1, Start, 44.0, 120.0));
    assert!(ctx.handle_event(touch(1, Move, 44.0, -60.0)));
    assert_eq!(draw(&mut ctx), 180.0);
    assert!(!row.is_live(ctx.scene()));
    assert!(ctx.handle_event(touch(1, Move, 44.0, -120.0)));
    assert_eq!(draw(&mut ctx), 240.0);
    assert!(ctx.handle_event(touch(1, End, 44.0, -160.0)));
    assert_eq!(draw(&mut ctx), 280.0);
    assert!(ctx.scene().focused().is_none());
    let root = &ctx.scene().roots()[0];
    assert_eq!(ctx.layout().unwrap().scroll(root).unwrap().offset.y, 0.0);
}

fn slider(ctx: &mut Context, value: &mut f32) -> f64 {
    let frame = ctx
        .frame(FrameInput::new(320.0, 220.0), |ui| {
            ui.add(Slider::new(value, 0.0..=1.0).named("Volume"));
            ui.panel(Panel::column().height(700.0), |_| {});
        })
        .unwrap();
    frame
        .layout
        .scroll(&ctx.scene().roots()[0])
        .unwrap()
        .offset
        .y
}

#[test]
fn horizontal_slider_drag_and_vertical_pan_are_mutually_exclusive() {
    let mut ctx = Context::new();
    let mut volume = 0.25;
    slider(&mut ctx, &mut volume);
    ctx.handle_event(touch(1, Start, 45.0, 36.0));
    assert!(ctx.handle_event(touch(1, Move, 260.0, 38.0)));
    assert_eq!(slider(&mut ctx, &mut volume), 0.0);
    assert!(volume > 0.7);
    assert!(ctx.handle_event(touch(1, End, 350.0, -60.0)));
    assert_eq!(slider(&mut ctx, &mut volume), 0.0);
    assert_eq!(volume, 1.0);
    ctx.handle_event(touch(2, Start, 45.0, 36.0));
    // Some hosts coalesce the final move into the release event.
    assert!(ctx.handle_event(touch(2, End, 46.0, -44.0)));
    assert_eq!(slider(&mut ctx, &mut volume), 80.0);
    assert_eq!(volume, 1.0);
}

#[test]
fn editor_scroll_chains_to_the_root_and_tapping_places_the_caret() {
    let mut ctx = Context::new();
    let mut text = TextBuffer::new("one\ntwo\nthree\nfour\nfive\nsix\nseven\neight");
    let mut draw = |ctx: &mut Context| {
        let frame = ctx
            .frame(FrameInput::new(320.0, 220.0), |ui| {
                ui.add(TextEdit::new(&mut text).named("Draft").multiline(86.0));
                ui.panel(Panel::column().height(700.0), |_| {});
            })
            .unwrap();
        frame
            .layout
            .scroll(&ctx.scene().roots()[0])
            .unwrap()
            .offset
            .y
    };
    draw(&mut ctx);
    ctx.handle_event(touch(1, Start, 44.0, 50.0));
    assert!(ctx.handle_event(touch(1, Move, 44.0, 32.0)));
    assert_eq!(draw(&mut ctx), 0.0);
    assert!(ctx.handle_event(touch(1, End, 44.0, -140.0)));
    let after = draw(&mut ctx);
    assert!(after > 0.0 && after < 172.0);
    assert!(ctx.scene().focused().is_none());
    ctx.handle_event(touch(2, Start, 44.0, 40.0));
    ctx.handle_event(touch(2, End, 44.0, 300.0));
    assert_eq!(draw(&mut ctx), 0.0);
    ctx.handle_event(touch(3, Start, 44.0, 40.0));
    assert!(ctx.handle_event(touch(3, End, 44.0, 40.0)));
    draw(&mut ctx);
    assert_eq!(ctx.scene().focused(), Some(target(&ctx, "Draft").id()));
    assert!(text.selection().is_caret());
}
