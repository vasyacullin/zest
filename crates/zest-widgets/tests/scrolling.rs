#![cfg(feature = "default-fonts")]
use std::time::Duration;
use zest_widgets::prelude::*;

fn draw(ctx: &mut Context) -> Frame {
    ctx.frame(FrameInput::new(320.0, 240.0), |ui| {
        ui.panel(Panel::column().width(900.0).height(700.0), |ui| {
            ui.button("Inside");
        });
    })
    .unwrap()
}

#[test]
fn dragging_each_axis_preserves_the_other_offset_and_releases_outside() {
    let mut ctx = Context::new();
    draw(&mut ctx);
    let root = ctx.scene().roots()[0].clone();
    for (start, end) in [
        (Point::new(35.0, 234.0), Point::new(640.0, 234.0)),
        (Point::new(314.0, 20.0), Point::new(314.0, 500.0)),
    ] {
        assert!(ctx.handle_event(Event::press(start)));
        assert!(ctx.handle_event(Event::Move(end)));
        draw(&mut ctx);
        ctx.handle_event(Event::Release(end));
        ctx.handle_event(Event::Move(start));
    }
    let metrics = draw(&mut ctx).layout.scroll(&root).unwrap();
    assert!(metrics.max_offset.x > 0.0 && metrics.max_offset.y > 0.0);
    assert_eq!(metrics.offset, metrics.max_offset);
    assert!(ctx.handle_event(Event::Scroll {
        position: Point::new(40.0, 100.0),
        delta: Point::new(-20.0, 0.0)
    }));
    let offset = draw(&mut ctx).layout.scroll(&root).unwrap().offset;
    assert_eq!(
        offset,
        Point::new(metrics.max_offset.x - 20.0, metrics.max_offset.y)
    );
}

#[test]
fn editor_wheel_passes_only_unconsumed_delta_to_the_parent_without_stealing_focus() {
    let mut ctx = Context::new();
    let mut text = TextBuffer::new("one\ntwo\nthree\nfour\nfive\nsix\nseven\neight");
    let mut frame = |ctx: &mut Context| {
        ctx.frame(FrameInput::new(420.0, 220.0), |ui| {
            ui.add(TextEdit::new(&mut text).named("Draft").multiline(86.0));
            ui.panel(Panel::column().height(600.0), |_| {});
        })
        .unwrap()
    };
    frame(&mut ctx);
    let root = ctx.scene().roots()[0].clone();
    let wheel = |dy| Event::Scroll {
        position: Point::new(46.0, 40.0),
        delta: Point::new(0.0, dy),
    };
    assert!(ctx.handle_event(wheel(8.0)));
    assert_eq!(frame(&mut ctx).layout.scroll(&root).unwrap().offset.y, 0.0);
    assert!(ctx.handle_event(wheel(230.0)));
    let after = frame(&mut ctx).layout.scroll(&root).unwrap().offset.y;
    assert!(after > 0.0 && after < 230.0);
    assert!(ctx.scene().focused().is_none());
}

#[test]
fn theme_setter_settles_even_from_an_overridden_subtree() {
    let mut ctx = Context::new();
    let mut render = || {
        ctx.frame(FrameInput::new(300.0, 240.0), |ui| {
            ui.with_theme(Theme::light(), |ui| ui.set_theme(Theme::dark()));
            ui.label("Paint");
        })
        .unwrap()
    };
    assert_eq!(render().repaint_after, Some(Duration::ZERO));
    assert_eq!(render().repaint_after, None);
    assert_eq!(render().repaint_after, None);
}
