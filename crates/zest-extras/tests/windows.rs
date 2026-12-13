use zest_extras::{Dock, DockWindows};
use zest_widgets::prelude::*;
#[test]
fn drag_between_independent_contexts_with_different_dpi() {
    let mut windows = DockWindows::default();
    windows.insert(1, Dock::new(["A", "B"]).unwrap());
    windows.insert(2, Dock::new(["C"]).unwrap());
    let mut one = Context::new();
    one.screen_origin = Some([0., 0.]);
    let mut two = Context::new();
    two.screen_origin = Some([600., 0.]);
    let mut draw = |ctx: &mut Context, key| {
        let mut input = FrameInput::new(500., 400.);
        input.scale = ScaleFactor::new(if key == 2 { 2. } else { 1. }).unwrap();
        ctx.frame(input, |ui| {
            windows.show(ui, key, Size::new(440., 340.), |ui, tab, _| {
                ui.label(*tab);
            });
        })
        .unwrap()
    };
    for _ in 0..2 {
        draw(&mut one, 1);
        draw(&mut two, 2);
    }
    let start = Point::new(38., 40.);
    let dest = Point::new(1000., 300.);
    one.handle_event(Event::press(start));
    draw(&mut one, 1);
    one.handle_event(Event::Leave);
    one.handle_event(Event::Move(dest));
    draw(&mut one, 1);
    one.handle_event(Event::Release(dest));
    draw(&mut one, 1);
    assert!(windows.dock(1).unwrap().pane_of(&"A").is_none());
    let dock = windows.dock(2).unwrap();
    assert_eq!(dock.active(dock.first_pane()), Some(&"A"));
    assert!(two.repaint_requested());
}

#[test]
fn rotated_destinations_reject_empty_corners_and_accept_the_last_tab() {
    let mut windows = DockWindows::default();
    windows.insert(1, Dock::new(["A"]).unwrap());
    windows.insert(2, Dock::new(["B"]).unwrap());
    let mut source = Context::new();
    source.screen_origin = Some([0., 0.]);
    let mut target = Context::new();
    target.screen_origin = Some([720., 0.]);
    let draw = |windows: &mut DockWindows<&str>, ctx: &mut Context, key| {
        ctx.frame(FrameInput::new(640., 520.), |ui| {
            let panel = Panel::column()
                .absolute(120., 110.)
                .width(400.)
                .height(300.);
            let panel = if key == 1 {
                panel.scale(0.7)
            } else {
                panel.rotate(0.45)
            };
            ui.panel(panel, |ui| {
                windows.show(ui, key, Size::new(400., 300.), |ui, tab, _| {
                    ui.label(*tab);
                });
            });
        })
        .unwrap()
    };
    draw(&mut windows, &mut source, 1);
    draw(&mut windows, &mut target, 2);
    let one = draw(&mut windows, &mut source, 1);
    let two = draw(&mut windows, &mut target, 2);
    let tab = |frame: &Frame| {
        frame
            .layout
            .boxes()
            .iter()
            .find(|b| b.id.role() == SemanticRole::Tab)
            .unwrap()
            .id
            .clone()
    };
    let pane = two.layout.path_to_root(&tab(&two)).nth(2).unwrap();
    let b = pane.transformed_bounds();
    let outside = Point::new(b.origin.x + b.size.width - 1., b.origin.y + 1.);
    assert!(b.contains(outside) && !pane.contains(outside));
    let center = |r: Rect<Logical>| {
        Point::new(
            r.origin.x + r.size.width / 2.,
            r.origin.y + r.size.height / 2.,
        )
    };
    let start = center(one.layout.visible_bounds(&tab(&one)).unwrap());
    let drag = |windows: &mut DockWindows<&str>, ctx: &mut Context, p: Point<Logical>| {
        let point = Point::new(p.x + 720., p.y);
        for event in [Event::press(start), Event::Leave, Event::Move(point)] {
            ctx.handle_event(event);
            draw(windows, ctx, 1);
        }
        ctx.handle_event(Event::Release(point));
        draw(windows, ctx, 1)
    };
    assert!(!drag(&mut windows, &mut source, outside).close_requested);
    assert!(windows.dock(1).unwrap().pane_of(&"A").is_some());
    assert!(windows.dock(2).unwrap().pane_of(&"A").is_none());
    assert!(drag(&mut windows, &mut source, center(b)).close_requested);
    assert!(windows.dock(1).is_none());
    let dock = windows.dock(2).unwrap();
    assert_eq!(dock.panes().len(), 1);
    assert_eq!(dock.active(dock.first_pane()), Some(&"A"));
    assert!(target.repaint_requested());
}

#[test]
fn clipped_dock_does_not_request_frames_forever() {
    let mut ctx = Context::new();
    let mut windows = DockWindows::default();
    windows.insert(1, Dock::new(["A"]).unwrap());
    let mut next = None;
    for _ in 0..4 {
        let frame = ctx
            .frame(FrameInput::new(400., 300.), |ui| {
                ui.panel(Panel::column().absolute(600., 600.), |ui| {
                    windows.show(ui, 1, Size::new(300., 260.), |_, _, _| {});
                });
            })
            .unwrap();
        next = frame.repaint_after;
    }
    assert!(next.is_none());
}
