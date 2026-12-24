#![cfg(feature = "default-fonts")]
use zest_widgets::prelude::*;

#[test]
fn only_opted_in_active_canvas_gets_letters_and_wheel() {
    let mut ctx = Context::new();
    let draw = |ctx: &mut Context, navigation: bool, events: bool| {
        ctx.frame(FrameInput::new(320., 240.), |ui| {
            let response = ui.canvas(
                "Viewport",
                Style {
                    width: Length::Px(320.),
                    height: Length::Px(240.),
                    ..Default::default()
                },
                true,
                |_, _| Ok(()),
            );
            if navigation {
                ui.enable_canvas_navigation(&response);
            }
            assert_eq!(response.canvas_key('F'), events);
            assert!(!ui.take_shortcut(Shortcut::canvas('F')));
            assert_eq!(response.canvas_transforms().count(), usize::from(events));
        })
        .unwrap();
    };
    let point = Point::new(100., 100.);
    let wheel = Event::Scroll {
        position: point,
        delta: Point::new(0., -36.),
    };
    let key = Event::Shortcut(Shortcut::canvas('f'));
    draw(&mut ctx, false, false);
    ctx.handle_event(Event::press(point));
    draw(&mut ctx, false, false);
    ctx.handle_event(Event::Release(point));
    draw(&mut ctx, false, false);
    assert!(!ctx.accepts_canvas_keys());
    assert!(!ctx.handle_event(key.clone()));
    assert!(!ctx.handle_event(wheel.clone()));

    draw(&mut ctx, true, false);
    assert!(ctx.accepts_canvas_keys());
    assert!(ctx.handle_event(key.clone()));
    assert!(ctx.handle_event(wheel.clone()));
    draw(&mut ctx, true, true);
    draw(&mut ctx, false, false);
    assert!(!ctx.accepts_canvas_keys());
    assert!(!ctx.handle_event(key));
    assert!(!ctx.handle_event(wheel));
}

#[test]
fn batched_motion_keeps_latest_coordinates_and_separate_release() {
    let mut ctx = Context::new();
    let draw = |ctx: &mut Context, navigation: bool| {
        let mut sample = None;
        ctx.frame(FrameInput::new(320., 240.), |ui| {
            let response = ui.canvas(
                "Viewport",
                Style {
                    width: Length::Px(320.),
                    height: Length::Px(240.),
                    ..Default::default()
                },
                true,
                |_, _| Ok(()),
            );
            if navigation {
                ui.enable_canvas_navigation(&response);
            }
            sample = Some((
                response.pointer_position(),
                response.dragged(),
                response.drag_stopped(),
            ));
        })
        .unwrap();
        sample.unwrap()
    };
    let start = Point::new(50., 50.);
    let latest = Point::new(170., 120.);
    draw(&mut ctx, false);
    assert!(ctx.can_batch_pointer_motion());
    assert!(ctx.handle_event(Event::press(start)));
    assert!(!ctx.can_batch_pointer_motion());
    draw(&mut ctx, true);
    assert!(ctx.can_batch_pointer_motion());
    for p in [Point::new(100., 100.), Point::new(140., 110.), latest] {
        assert!(ctx.handle_event(Event::Move(p)));
    }
    assert_eq!(draw(&mut ctx, true), (Some(latest), true, false));
    assert!(ctx.handle_event(Event::Release(latest)));
    assert_eq!(draw(&mut ctx, true), (Some(latest), false, true));
}
