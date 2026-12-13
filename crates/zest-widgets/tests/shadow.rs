#![cfg(feature = "default-fonts")]
use zest_paint::Primitive;
use zest_widgets::prelude::*;

#[test]
fn panel_shadows_do_not_change_layout_scroll_or_hit_regions() {
    let mut ctx = Context::new();
    ctx.root = Panel::column().fill();
    let render = |ctx: &mut Context, blur: f32| {
        ctx.frame(FrameInput::new(120., 90.), |ui| {
            ui.panel(Panel::column().fill().clip_rounded(15.), |ui| {
                let card = Panel::column()
                    .absolute(16., -22.)
                    .width(52.)
                    .height(16.)
                    .clip_rounded(6.)
                    .background(Color::WHITE)
                    .shadow(Shadow::new(blur, [0., 0., 0., 0.5]).offset(0., 4.));
                ui.region(
                    "card",
                    card,
                    SemanticRole::Button,
                    SemanticProperties::default().named("Card"),
                    |_, _| {},
                );
            });
        })
        .unwrap()
    };
    let first = render(&mut ctx, 1.);
    let frame = render(&mut ctx, 10.);
    assert_eq!(first.layout.boxes(), frame.layout.boxes());
    assert!(!frame.stats.layout.performed);
    assert!(
        first
            .display_list
            .primitives()
            .all(|item| !matches!(item, Primitive::Shadow { .. }))
    );
    // The card is entirely above the viewport, yet the bottom of the shadow
    // remains visible through the parent's mask. Never apply the card's mask.
    let visible = frame.display_list.primitives().find_map(|item| match item {
        Primitive::Shadow { visible, .. } => Some(visible),
        _ => None,
    });
    assert_eq!(visible, Some(Rect::from_xywh(6., 0., 72., 8.)));
    let clips = frame.display_list.rounded_clips();
    assert_eq!(clips.len(), 1);
    assert_eq!(clips[0].clip.radius, 15.);
    assert!(ctx.press_target(Point::new(36., 3.)).is_none());
}
