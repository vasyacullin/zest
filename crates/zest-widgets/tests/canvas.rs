#![cfg(feature = "default-fonts")]
use std::{cell::Cell, rc::Rc};
use zest_widgets::{TouchPhase::*, prelude::*};

fn near(a: Point<Canvas>, b: Point<Canvas>) {
    assert!(
        (a.x - b.x).abs() < 1e-8 && (a.y - b.y).abs() < 1e-8,
        "{a:?} != {b:?}"
    );
}

#[test]
fn canvas_labels_share_the_widget_atlas_and_frames_retain_old_dpi_pixels() {
    let mut ctx = Context::new();
    let mut draw = |scale: f64, offset: f64, visible: bool| {
        let mut input = FrameInput::new(480., 240.);
        input.scale = ScaleFactor::new(scale).unwrap();
        ctx.frame(input, |ui| {
            let name = "Озеро · شمال";
            let font = ui.theme().body;
            let text = ui.canvas_text(name, font).unwrap();
            let copy = ui.canvas_text(name, font).unwrap();
            assert_eq!(text.size(), copy.size());
            assert!(text.size().width > 20. && text.size().height > 0.);
            if visible {
                ui.add(Label::new(name).font(font).no_wrap());
            }
            ui.canvas(
                "Names",
                Style {
                    height: Length::Px(120.),
                    ..Style::default()
                },
                false,
                move |p, info| {
                    let y = info.bounds.origin.y;
                    text.paint(p, Point::new(offset, y + 2.3), Color::BLACK)?;
                    copy.paint(p, Point::new(offset, y + 60.4), Color::rgb(0x998833))
                },
            );
        })
        .unwrap()
    };
    let first = draw(1.25, 31.1, true);
    assert_eq!(
        (
            first.stats.shaped,
            first.stats.rasterized,
            first.stats.textures
        ),
        (1, 1, 1)
    );
    assert_eq!(first.display_list.images().len(), 3);
    let (id, pixels) = first.textures().next().unwrap();
    assert!(pixels.as_text().is_some());
    assert!(
        first
            .display_list
            .images()
            .iter()
            .all(|image| image.id == id)
    );
    let bytes = pixels.rgba8().to_vec();
    let moved = draw(1.25, 40.4, true);
    assert_eq!((moved.stats.shaped, moved.stats.rasterized), (0, 0));
    assert_eq!(moved.texture(id).unwrap().rgba8(), bytes);
    let clipped = draw(1.25, -900., false);
    assert_eq!(clipped.stats.textures, 0);
    let zoomed = draw(2., 38., false);
    assert!(zoomed.texture(id).is_none());
    assert_eq!(zoomed.stats.rasterized, 1);
    assert!(zoomed.textures().next().unwrap().1.width() > pixels.width());
    assert_eq!(first.texture(id).unwrap().rgba8(), bytes);
}

#[test]
fn clipped_projection_preserves_the_unclipped_center_and_half_open_cells() {
    let mut camera = CanvasView::default();
    let bounds = Rect::from_xywh(20., 40., 300., 180.);
    let clip = Rect::from_xywh(0., 0., 110., 100.);
    camera.set_center(Point::new(150., 90.));
    let p = camera.project(bounds, clip).unwrap();
    assert_eq!(p.visible, Rect::from_xywh(0., 0., 90., 60.));
    assert_eq!(
        p.screen_rect(p.visible),
        Rect::from_xywh(20., 40., 90., 60.)
    );
    let grid = |x, y| p.visible_cells(Point::new(x, y), Size::new(30., 15.), 1_000, 1_000);
    assert_eq!(grid(0., 0.), (0..3, 0..4));
    assert_eq!(grid(-1., -15.), (0..4, 1..5));
    assert!(grid(-30_000., 0.).0.is_empty());
    assert!(grid(0., 60.).1.is_empty());
    assert!(
        camera
            .project(bounds, Rect::from_xywh(320., 0., 6., 240.))
            .is_none()
    );
    assert!(
        camera
            .project(bounds, Rect::from_xywh(20., 0., f64::NAN, 5.))
            .is_none()
    );
}

#[test]
fn zoom_limits_do_not_move_the_anchor_or_allow_poisoned_coordinates() {
    let mut view = CanvasView::default();
    assert!(view.set_zoom_range(0.25, 8.));
    view.set_center(Point::new(-140.5, 48.75));
    let bounds = Rect::from_xywh(46., 122., 712., 278.);
    let anchor = Point::new(93.5, 360.);
    let point = |v: &CanvasView| v.project(bounds, bounds).unwrap().inverse.map(anchor);
    let initial = point(&view);
    for (factor, expected) in [(2., 2.), (40., 8.), (0.25, 2.), (0.001, 0.25)] {
        assert!(view.zoom_at(bounds, anchor, factor));
        assert_eq!(view.zoom(), expected);
        near(point(&view), initial);
    }
    assert!(!view.zoom_at(bounds, anchor, 0.5));
    assert!(!view.set_zoom_range(5., 2.));
    for x in [0., -1., f64::NAN, f64::INFINITY] {
        assert!(!view.set_zoom(x));
        assert!(!view.set_zoom_range(x, 1.));
        assert!(!view.zoom_at(bounds, anchor, x));
    }
    assert!(!view.zoom_at(bounds, Point::new(f64::INFINITY, 2.), 2.));
    assert!(!view.pan(Point::new(f64::NAN, 3.)));
    assert_eq!(view.zoom_range(), (0.25, 8.));
    near(point(&view), initial);
}

struct App {
    ctx: Context,
    view: CanvasView,
    projection: Rc<Cell<Option<CanvasProjection>>>,
}
impl App {
    fn new() -> Self {
        let mut ctx = Context::new();
        ctx.root = Panel::column().fill().padding(20.).scroll();
        let mut app = Self {
            ctx,
            view: CanvasView::default(),
            projection: Rc::new(Cell::new(None)),
        };
        app.draw(true);
        app
    }
    fn draw(&mut self, enabled: bool) -> Response {
        let mut out = None;
        let projection = self.projection.clone();
        self.ctx
            .frame(FrameInput::new(340., 220.), |ui| {
                out = Some(ui.enabled(enabled, |ui| {
                    ui.canvas_view(
                        "Map",
                        Style {
                            height: Length::Px(180.),
                            shrink: 0.,
                            ..Default::default()
                        },
                        &mut self.view,
                        move |_, _, p| {
                            projection.set(Some(p));
                            Ok(())
                        },
                    )
                }));
                ui.panel(Panel::column().height(400.), |_| {});
            })
            .unwrap();
        out.unwrap()
    }
    fn pick(&self, x: f64, y: f64) -> Point<Canvas> {
        self.projection.get().unwrap().inverse.map(Point::new(x, y))
    }
    fn send(&mut self, e: Event) -> bool {
        self.ctx.handle_event(e)
    }
    fn touch(&mut self, id: u64, phase: TouchPhase, x: f64, y: f64) -> bool {
        self.send(Event::Touch {
            id,
            phase,
            position: Point::new(x, y),
        })
    }
}

#[test]
fn camera_changes_apply_before_paint_and_scroll_still_goes_to_the_parent() {
    let mut app = App::new();
    let anchor = Point::new(80., 80.);
    let before = app.pick(80., 80.);
    assert!(!app.send(Event::Zoom {
        position: Point::new(4., 4.),
        factor: 2.
    }));
    assert!(app.send(Event::Zoom {
        position: anchor,
        factor: 2.
    }));
    assert!(app.draw(true).changed());
    near(app.pick(80., 80.), before);
    assert!(!app.draw(true).changed());
    assert!(app.send(Event::press(anchor)));
    assert_eq!(app.ctx.cursor(), Cursor::Grabbing);
    app.send(Event::Move(Point::new(88., 80.)));
    app.send(Event::Release(Point::new(110., 113.)));
    assert!(app.draw(true).changed());
    near(app.pick(110., 113.), before);
    assert_eq!(app.ctx.cursor(), Cursor::Grab);
    app.send(Event::key(Key::Right, true));
    app.send(Event::key(Key::PageUp, true));
    let center = app.view.center();
    assert!(app.draw(true).changed());
    near(app.view.center(), Point::new(center.x + 12., center.y));
    assert_eq!(app.view.zoom(), 2.5);
    let before = app.projection.get().unwrap().visible;
    assert!(app.send(Event::Scroll {
        position: anchor,
        delta: Point::new(0., 65.)
    }));
    assert!(!app.draw(true).changed());
    let after = app.projection.get().unwrap().visible;
    assert!(after.size.height < before.size.height);
    assert_eq!(app.view.zoom(), 2.5);
    app.draw(false);
    assert!(!app.send(Event::Zoom {
        position: anchor,
        factor: 2.
    }));
}

#[test]
fn pinch_maintains_both_points_and_promotes_the_other_finger_without_clicks() {
    for lift_primary in [true, false] {
        let mut app = App::new();
        app.touch(1, Start, 60., 100.);
        app.touch(1, Move, 80., 100.);
        app.draw(true);
        let left = app.pick(80., 100.);
        let right = app.pick(180., 100.);
        assert!(!app.touch(2, Start, 15., 50.));
        assert!(app.touch(2, Start, 180., 100.));
        assert!(!app.touch(3, Start, 150., 100.));
        assert!(app.touch(2, Move, 280., 100.));
        let r = app.draw(true);
        assert!(r.changed() && !r.clicked());
        assert_eq!(app.view.zoom(), 2.);
        near(app.pick(80., 100.), left);
        near(app.pick(280., 100.), right);
        let (lift, x, keep, y) = if lift_primary {
            (1, 80., 2, 280.)
        } else {
            (2, 280., 1, 80.)
        };
        app.touch(lift, End, x, 100.);
        assert_eq!(app.ctx.active_touch(), Some(keep));
        app.touch(keep, Move, y, 130.);
        app.touch(keep, End, y, 140.);
        let r = app.draw(true);
        assert!(r.changed() && !r.clicked());
        near(app.pick(80., 140.), left);
        assert_eq!(app.ctx.active_touch(), None);
        assert!(app.send(Event::press(Point::new(82., 142.))));
    }
}

#[test]
fn disabling_or_losing_focus_during_a_pinch_cancels_the_gesture() {
    let mut app = App::new();
    for cancel in [false, true] {
        app.touch(1, Start, 90., 100.);
        app.touch(2, Start, 190., 100.);
        if cancel {
            app.send(Event::Focus(false));
            app.send(Event::Focus(true));
        } else {
            app.draw(false);
        }
        app.draw(true);
        app.touch(2, Move, 120., 100.);
        app.touch(1, End, 120., 100.);
        app.touch(2, End, 120., 100.);
        let r = app.draw(true);
        assert!(!r.changed() && !r.clicked());
        near(app.view.center(), Point::new(0., 0.));
        assert_eq!(app.view.zoom(), 1.);
        assert_eq!(app.ctx.active_touch(), None);
    }
}
