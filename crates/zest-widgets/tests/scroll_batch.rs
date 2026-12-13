#![cfg(feature = "default-fonts")]
use zest_core::semantics::SemanticQuery;
use zest_widgets::prelude::*;

fn draw(ctx: &mut Context) -> (f64, f64) {
    let mut ids = None;
    let frame = ctx
        .frame(FrameInput::new(240., 130.), |ui| {
            let (outer, inner) =
                ui.panel_with("outer", Panel::column().height(100.).scroll(), |ui, _| {
                    let (inner, _) =
                        ui.panel_with("inner", Panel::column().height(140.).scroll(), |ui, _| {
                            ui.button("Read");
                            ui.panel(Panel::column().height(202.), |_| {});
                        });
                    ui.panel(Panel::column().height(100.), |_| {});
                    inner
                });
            ids = Some((inner, outer));
        })
        .unwrap();
    let (inner, outer) = ids.unwrap();
    assert_eq!(frame.layout.scroll(&inner).unwrap().max_offset.y, 100.);
    (
        frame.layout.scroll(&inner).unwrap().offset.y,
        frame.layout.scroll(&outer).unwrap().offset.y,
    )
}

fn context() -> Context {
    let mut ctx = Context::new();
    ctx.root = Panel::column().fill();
    assert_eq!(draw(&mut ctx), (0., 0.));
    ctx
}

#[test]
fn many_wheel_and_touch_events_in_one_frame_consume_the_entire_delta() {
    for touch in [false, true] {
        let mut ctx = context();
        let send = |phase, amount: f64| Event::Touch {
            id: 4,
            phase,
            position: Point::new(14., 16. - amount),
        };
        if touch {
            ctx.handle_event(send(TouchPhase::Start, 0.));
        }
        for i in 1..=6 {
            let event = if touch {
                send(
                    if i == 6 {
                        TouchPhase::End
                    } else {
                        TouchPhase::Move
                    },
                    f64::from(i) * 28.,
                )
            } else {
                Event::Scroll {
                    position: Point::new(14., 16.),
                    delta: Point::new(0., 28.),
                }
            };
            assert!(ctx.handle_event(event));
        }
        assert_eq!(draw(&mut ctx), (100., 68.));
        assert!(ctx.scene().focused().is_none());
    }
}

#[test]
fn semantic_scroll_uses_current_offsets_and_rejects_stale_targets() {
    let mut ctx = context();
    let target = ctx
        .semantics()
        .find_target(SemanticQuery::new().named("Read"))
        .unwrap();
    let motion = |n| Point::new(0., n);
    assert!(ctx.scroll(&target, motion(72.)));
    assert!(ctx.scroll(&target, motion(93.)));
    assert!(!ctx.scroll(&target, motion(f64::NAN)));
    assert!(ctx.scroll(&target, motion(-120.)));
    assert_eq!(draw(&mut ctx), (0., 45.));
    assert!(ctx.scroll(&target, motion(1000.)));
    assert!(!ctx.scroll(&target, motion(1.)));
    assert_eq!(draw(&mut ctx), (100., 140.));
    ctx.frame(FrameInput::new(240., 130.), |_| {}).unwrap();
    assert_eq!(draw(&mut ctx), (0., 0.));
    assert!(!ctx.scroll(&target, motion(50.)));
    assert_eq!(draw(&mut ctx), (0., 0.));
}
