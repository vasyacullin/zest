mod support;

use zest_widgets::prelude::*;

fn scroll_frame(ctx: &mut Context, leading: usize, overflow: bool) -> Frame {
    chart_frame(
        ctx,
        leading,
        if overflow { (520., 460.) } else { (240., 140.) },
    )
}

fn chart_frame(ctx: &mut Context, leading: usize, content: (f32, f32)) -> Frame {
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
                        width: Length::Px(content.0),
                        height: Length::Px(content.1),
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
fn tiny_scroll_tracks_keep_their_half_open_edges_and_leave_the_corner_free() {
    let mut ctx = support::context();
    ctx.root = Panel::column().fill();
    for side in [3., 4., 12., 14., 14.25, 20., 60.] {
        let frame = ctx
            .frame(FrameInput::new(80., 80.), |ui| {
                ui.panel(Panel::column().width(side).height(side).scroll(), |ui| {
                    ui.canvas(
                        "large",
                        Style {
                            width: Length::Px(200.),
                            height: Length::Px(200.),
                            shrink: 0.,
                            ..Style::default()
                        },
                        true,
                        |_, _| Ok(()),
                    );
                });
            })
            .unwrap();
        let actual = frame.layout.boxes()[1].bounds.size.width;
        let content = |x, y| ctx.press_target(Point::new(x, y)).is_some();
        let far = actual - 1.;
        assert!(content(far, far));
        assert_eq!(content(far, 2.), actual <= 14.);
        assert_eq!(content(2., far), actual <= 14.);
        if actual > 14. {
            assert!(content(far, actual - 12.));
            assert!(content(actual - 12., far));
        }
    }
}

fn nested(ctx: &mut Context) -> Frame {
    let port = Panel::column().width(240.).height(140.).scroll();
    ctx.frame(FrameInput::new(300., 200.), |ui| {
        ui.panel_with("outer", port, |ui, _| {
            ui.panel_with("inner", port, |ui, _| {
                ui.canvas(
                    "chart",
                    Style {
                        width: Length::Px(240.),
                        height: Length::Px(500.),
                        shrink: 0.,
                        ..Style::default()
                    },
                    true,
                    |_, _| Ok(()),
                );
            });
            ui.panel(Panel::column().height(280.), |_| {});
        });
    })
    .unwrap()
}

#[test]
fn the_outer_scrollbar_is_painted_above_the_nested_thumb_and_canvas() {
    for touch in [false, true] {
        let mut ctx = support::context();
        ctx.root = Panel::column().fill();
        let f = nested(&mut ctx);
        let outer = &f.layout.boxes()[1];
        let inner = &f.layout.boxes()[2];
        assert_eq!(outer.bounds, inner.bounds);
        assert!(outer.scroll.max_offset.y > 0. && inner.scroll.max_offset.y > 0.);
        let start = Point::new(234., 14.);
        let end = Point::new(234., 70.);
        assert!(ctx.press_target(start).is_none());
        let motion = |phase, position| Event::Touch {
            id: 1,
            phase,
            position,
        };
        if touch {
            assert!(ctx.handle_event(motion(TouchPhase::Start, start)));
            assert!(ctx.handle_event(motion(TouchPhase::Move, end)));
            assert!(ctx.handle_event(motion(TouchPhase::End, end)));
        } else {
            assert!(ctx.handle_event(Event::press(start)));
            assert!(ctx.handle_event(Event::Move(end)));
            assert!(ctx.handle_event(Event::Release(end)));
        }
        let after = nested(&mut ctx);
        assert!(after.layout.scroll(&outer.id).unwrap().offset.y > 0.);
        assert_eq!(after.layout.scroll(&inner.id).unwrap().offset.y, 0.);
    }
}

#[test]
fn wheel_starts_at_the_exposed_scrollbar_or_the_innermost_content() {
    for over_track in [true, false] {
        let mut ctx = support::context();
        ctx.root = Panel::column().fill();
        nested(&mut ctx);
        assert!(ctx.handle_event(Event::Scroll {
            position: Point::new(if over_track { 234. } else { 130. }, 14.),
            delta: Point::new(0., 25.),
        }));
        let f = nested(&mut ctx);
        let outer = f.layout.boxes()[1].scroll.offset.y;
        let inner = f.layout.boxes()[2].scroll.offset.y;
        assert_eq!(
            (outer, inner),
            if over_track { (25., 0.) } else { (0., 25.) }
        );
    }
}

#[test]
fn a_later_enabled_control_can_cover_a_scrollbar() {
    for above in [true, false] {
        for enabled in [true, false] {
            let mut ctx = support::context();
            ctx.root = Panel::column().fill();
            let mut overlay = None;
            let f = ctx
                .frame(FrameInput::new(300., 200.), |ui| {
                    for last in [false, true] {
                        if last == above {
                            ui.enabled(enabled, |ui| {
                                let response = ui.canvas(
                                    "overlay",
                                    Style {
                                        absolute: Some(Point::new(220., 0.)),
                                        width: Length::Px(36.),
                                        height: Length::Px(64.),
                                        ..Style::default()
                                    },
                                    true,
                                    |_, _| Ok(()),
                                );
                                overlay = Some(response.id);
                            });
                        } else {
                            ui.panel(Panel::column().width(240.).height(140.).scroll(), |ui| {
                                ui.panel(Panel::column().height(420.), |_| {});
                            });
                        }
                    }
                })
                .unwrap();
            assert_eq!(f.layout.scrollable_boxes().count(), 1);
            let point = Point::new(234., 14.);
            let visible = above && enabled;
            let id = overlay.as_ref().unwrap();
            assert_eq!(
                ctx.press_target(point).as_ref().map(|target| target.id()),
                visible.then_some(id)
            );
            assert!(ctx.handle_event(Event::press(point)));
            assert_eq!(ctx.scene().focused(), visible.then_some(id));
            assert!(ctx.handle_event(Event::Release(point)));
            assert_eq!(
                ctx.handle_event(Event::Scroll {
                    position: point,
                    delta: Point::new(0., 20.),
                }),
                !visible
            );
        }
    }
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

#[test]
fn dragging_keeps_the_relative_grab_point_when_the_thumb_shrinks_or_grows() {
    for horizontal in [false, true] {
        for grow in [false, true] {
            for touch in [false, true] {
                let mut ctx = support::context();
                ctx.root = Panel::column().fill();
                let (short, long) = ((300., 190.), (2400., 1400.));
                let (before, after) = if grow { (long, short) } else { (short, long) };
                let frame = chart_frame(&mut ctx, 0, before);
                let viewport = &frame.layout.boxes()[1];
                let bounds = viewport.transformed_bounds();
                let track = |distance: f64| {
                    let origin = bounds.origin;
                    if horizontal {
                        Point::new(origin.x + 2. + distance, origin.y + bounds.size.height - 6.)
                    } else {
                        Point::new(origin.x + bounds.size.width - 6., origin.y + 2. + distance)
                    }
                };
                // Both axes have tracks. Their lengths exclude the end cap and corner.
                let extent = if horizontal {
                    bounds.size.width
                } else {
                    bounds.size.height
                };
                let length = extent - 14.;
                let thumb = |size: (f32, f32)| {
                    let content = if horizontal { size.0 } else { size.1 };
                    (length * extent / f64::from(content)).max(24.)
                };
                let press = track(0.75 * thumb(before));
                let motion = |phase, position| Event::Touch {
                    id: 7,
                    phase,
                    position,
                };
                assert!(ctx.handle_event(if touch {
                    motion(TouchPhase::Start, press)
                } else {
                    Event::press(press)
                }));
                assert!(ctx.pointer_captured());
                chart_frame(&mut ctx, 0, after);
                assert!(ctx.pointer_captured());
                // Hold the same point three quarters along the new thumb and
                // drag it to 60% of its available travel.
                let end = track(0.6 * (length - thumb(after)) + 0.75 * thumb(after));
                if touch {
                    assert!(ctx.handle_event(motion(TouchPhase::Move, end)));
                    assert!(ctx.handle_event(motion(TouchPhase::End, end)));
                } else {
                    assert!(ctx.handle_event(Event::Move(end)));
                    assert!(ctx.handle_event(Event::Release(end)));
                }
                let result = chart_frame(&mut ctx, 0, after);
                let metrics = result.layout.scroll(&viewport.id).unwrap();
                let expected: Point<Logical> = if horizontal {
                    Point::new(metrics.max_offset.x * 0.6, 0.)
                } else {
                    Point::new(0., metrics.max_offset.y * 0.6)
                };
                assert!((metrics.offset.x - expected.x).abs() < 1e-8);
                assert!((metrics.offset.y - expected.y).abs() < 1e-8);
                assert!(!ctx.pointer_captured());
            }
        }
    }
}
