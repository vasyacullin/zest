#![cfg(feature = "default-fonts")]
use zest_core::semantics::SemanticQuery;
use zest_widgets::prelude::*;

fn insets(bottom: f32) -> Edges {
    Edges {
        left: 17.,
        top: 29.,
        right: 23.,
        bottom,
    }
}

#[test]
fn changing_insets_preserves_ime_identity_and_reveals_the_focused_field() {
    let mut ctx = Context::new();
    ctx.root = Panel::column().fill().scroll();
    let mut model = TextBuffer::new("Draft");
    let mut frame = |ctx: &mut Context, bottom: f32, focus: bool| {
        ctx.safe_area = insets(bottom);
        ctx.frame(FrameInput::new(400., 640.), |ui| {
            let b = Rect::from_xywh(17., 29., 360., 611. - f64::from(bottom));
            assert_eq!(ui.content_rect(), b);
            assert_eq!(ui.viewport(), b.size);
            ui.panel(Panel::column().height(410.), |_| {});
            let edit = ui.text_edit(&mut model, "Title");
            if focus {
                ui.request_focus(&edit.id);
            }
        })
        .unwrap()
    };
    let full = frame(&mut ctx, 19., true);
    let target = ctx
        .semantics()
        .find_target(SemanticQuery::new().named("Title"))
        .unwrap();
    let id = target.id();
    let before = full.layout.bounds(id).unwrap();
    assert_eq!(before.origin, Point::new(17., 439.));
    assert_eq!(ctx.scene().focused(), Some(id));
    let keyboard = frame(&mut ctx, 288., false);
    let b = keyboard.layout.bounds(id).unwrap();
    assert!(b.origin.y + b.size.height <= 352.);
    assert_eq!(keyboard.layout.visible_bounds(id), Some(b));
    assert_eq!(keyboard.layout.viewport(), Size::new(400., 640.));
    assert_eq!(
        ctx.press_target(Point::new(48., b.origin.y + 10.)).as_ref(),
        Some(&target)
    );
    assert!(
        ctx.press_target(Point::new(12., b.origin.y + 10.))
            .is_none()
    );
    assert!(ctx.press_target(Point::new(45., 385.)).is_none());
    assert!(keyboard.wants_text_input);
    assert!(target.is_live(ctx.scene()));
    assert_eq!(full.layout.bounds(id), Some(before));
    let back = frame(&mut ctx, 19., false);
    assert_eq!(back.layout.bounds(id), Some(before));
    assert_eq!(ctx.scene().focused(), Some(id));
}

#[test]
fn menu_is_positioned_in_window_coordinates_and_respects_the_bottom_inset() {
    let mut ctx = Context::new();
    ctx.root = Panel::column().fill().padding(16.);
    let mut index = 0;
    let mut draw = |ctx: &mut Context, bottom: f32| {
        ctx.safe_area = insets(bottom);
        ctx.frame(FrameInput::new(400., 640.), |ui| {
            ui.panel(Panel::column().height(186.), |_| {});
            ui.combo_box("Cover", &mut index, ["Sunset", "Forest", "Night"]);
        })
        .unwrap()
    };
    let full = draw(&mut ctx, 19.);
    let owner = ctx
        .semantics()
        .find_target(SemanticQuery::new().named("Cover"))
        .unwrap();
    assert!(ctx.activate(&owner));
    let open = draw(&mut ctx, 19.);
    let anchor = full.layout.bounds(owner.id()).unwrap();
    let menu = ctx.scene().modal_root().unwrap().clone();
    let below = open.layout.bounds(&menu).unwrap();
    assert_eq!(below.origin.x, anchor.origin.x);
    assert_eq!(below.origin.y, anchor.origin.y + anchor.size.height + 4.);
    let cramped = draw(&mut ctx, 315.);
    let above = cramped.layout.bounds(&menu).unwrap();
    assert!(above.origin.y >= 29.);
    assert!(above.origin.y + above.size.height < anchor.origin.y);
    assert_eq!(above.origin.x, anchor.origin.x);
}

#[test]
fn invalid_safe_area_does_not_enter_the_builder() {
    let mut ctx = Context::new();
    for n in [-1., f32::INFINITY, f32::NAN] {
        for area in [
            Edges::all(n),
            Edges {
                top: n,
                ..Edges::default()
            },
        ] {
            ctx.safe_area = area;
            assert!(ctx.frame(FrameInput::new(10., 10.), |_| panic!()).is_err());
        }
    }
    ctx.safe_area = Edges::all(28.);
    ctx.frame(FrameInput::new(10., 10.), |ui| {
        assert_eq!(ui.viewport(), Size::new(0., 0.));
        assert_eq!(ui.content_rect().origin, Point::new(10., 10.));
        ui.label("Hidden");
    })
    .unwrap();
    for width in [f32::NAN, f32::INFINITY, -1.] {
        ctx.root = Panel::column().width(width);
        assert!(ctx.frame(FrameInput::new(160., 240.), |_| {}).is_err());
    }
}

#[test]
fn window_requests_are_one_shot_and_close_takes_priority() {
    let mut ctx = Context::new();
    let input = FrameInput::new(320., 480.);
    let frame = ctx.frame(input, |ui| ui.minimize()).unwrap();
    assert!(frame.minimize_requested);
    assert!(!frame.close_requested);
    let frame = ctx.frame(input, |_| {}).unwrap();
    assert!(!frame.minimize_requested);
    let frame = ctx
        .frame(input, |ui| {
            ui.minimize();
            ui.close();
        })
        .unwrap();
    assert!(frame.close_requested);
    assert!(!frame.minimize_requested);
}
