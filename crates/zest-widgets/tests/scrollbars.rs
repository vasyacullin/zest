mod support;

use zest_widgets::prelude::*;

fn scroll_frame(ctx: &mut Context, leading: usize, overflow: bool) -> Frame {
    ctx.frame(FrameInput::new(480., 640.), |ui| {
        for n in 0..leading {
            ui.push_id(n, |ui| {
                ui.panel(Panel::column().height(2.), |_| {});
            });
        }
        ui.panel_with(
            "viewport",
            Panel::column()
                .width(240.)
                .height(140.)
                .scroll()
                .clip_rounded(30.)
                .transform(Affine::translation(32., 14.)),
            |ui, _| {
                ui.canvas(
                    "chart",
                    Style {
                        width: Length::Px(if overflow { 520. } else { 240. }),
                        height: Length::Px(if overflow { 460. } else { 140. }),
                        shrink: 0.,
                        ..Style::default()
                    },
                    true,
                    |_, _| Ok(()),
                );
            },
        );
    })
    .unwrap()
}

#[test]
fn scrollbars_follow_clips_transforms_and_reordered_boxes() {
    for horizontal in [false, true] {
        for touch in [false, true] {
            let mut ctx = support::context();
            ctx.root = Panel::column().fill();
            for (leading, overflow) in [(0, false), (9, true), (2, false), (0, true)] {
                let frame = scroll_frame(&mut ctx, leading, overflow);
                let viewport = &frame.layout.boxes()[1 + leading];
                let b = viewport.transformed_bounds();
                let point = |x, y| Point::new(b.origin.x + x, b.origin.y + y);
                let track = |t| {
                    if horizontal {
                        point(t, b.size.height - 6.)
                    } else {
                        point(b.size.width - 6., t)
                    }
                };
                ctx.trim_memory();
                assert!(ctx.press_target(track(3.)).is_none());
                assert!(ctx.press_target(point(50., 50.)).is_some());
                let start = track(24.);
                assert_eq!(ctx.press_target(start).is_none(), overflow);
                if !overflow {
                    continue;
                }
                let end = track(72.);
                let motion = |phase, position| Event::Touch {
                    id: 4,
                    phase,
                    position,
                };
                if touch {
                    assert!(ctx.handle_event(motion(TouchPhase::Start, start)));
                } else {
                    assert!(ctx.handle_event(Event::press(start)));
                }
                assert!(ctx.pointer_captured());
                // Move the panel to a new slot without replacing its identity.
                let shifted = scroll_frame(&mut ctx, leading + 1, true);
                assert_eq!(shifted.layout.boxes()[2 + leading].id, viewport.id);
                assert!(ctx.pointer_captured());
                if touch {
                    assert!(ctx.handle_event(motion(TouchPhase::Move, end)));
                    assert!(ctx.handle_event(motion(TouchPhase::End, end)));
                } else {
                    assert!(ctx.handle_event(Event::Move(end)));
                    assert!(ctx.handle_event(Event::Release(end)));
                }
                assert!(!ctx.pointer_captured());
                let next = scroll_frame(&mut ctx, leading, true);
                let offset = next.layout.scroll(&viewport.id).unwrap().offset;
                assert_eq!(offset.x > 0., horizontal);
                assert_eq!(offset.y > 0., !horizontal);
            }
        }
    }
}

#[test]
fn scrollbar_capture_ends_on_release_interruption_or_loss_of_the_track() {
    for route in [
        "release", "cancel", "focus", "escape", "shrink", "unmount", "fonts",
    ] {
        let mut ctx = support::context();
        ctx.root = Panel::column().fill();
        let frame = scroll_frame(&mut ctx, 0, true);
        let b = frame.layout.boxes()[1].transformed_bounds();
        let point = Point::new(b.origin.x + b.size.width - 6., b.origin.y + 24.);
        assert!(ctx.handle_event(Event::press(point)));
        assert!(ctx.pointer_captured());
        if route != "release" {
            ctx.handle_event(Event::Leave);
            assert!(ctx.pointer_captured());
        }
        match route {
            "release" => assert!(ctx.handle_event(Event::Release(point))),
            "cancel" => assert!(ctx.handle_event(Event::Cancel)),
            "focus" => assert!(ctx.handle_event(Event::Focus(false))),
            "escape" => assert!(ctx.handle_event(Event::key(Key::Escape, true))),
            "shrink" => {
                scroll_frame(&mut ctx, 0, false);
            }
            "unmount" => {
                ctx.frame(FrameInput::new(480., 640.), |_| {}).unwrap();
            }
            _ => {
                ctx.set_fonts(&[include_bytes!("../../../assets/fonts/NotoSans.ttf")])
                    .unwrap();
                assert!(ctx.handle_event(Event::Release(point)));
            }
        }
        assert!(!ctx.pointer_captured(), "{route}");
        assert!(ctx.can_batch_pointer_motion());
    }
}

#[test]
fn clicking_the_scroll_track_pages_without_capturing_the_thumb() {
    let mut ctx = support::context();
    ctx.root = Panel::column().fill();
    let frame = scroll_frame(&mut ctx, 0, true);
    let b = frame.layout.boxes()[1].transformed_bounds();
    let point = Point::new(b.origin.x + b.size.width - 6., b.origin.y + 90.);
    assert!(ctx.handle_event(Event::press(point)));
    assert!(!ctx.pointer_captured());
    ctx.handle_event(Event::Release(point));
    let after = scroll_frame(&mut ctx, 0, true);
    assert!(after.layout.boxes()[1].scroll.offset.y > 0.);
}
