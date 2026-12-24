#![cfg(feature = "default-fonts")]

use zest_paint::Primitive;
use zest_widgets::{
    prelude::*,
    testing::{Harness, Query},
};

#[test]
fn a_panel_owns_its_shadow_nested_text_and_scrollbars_but_not_the_next_sibling() {
    let mut ctx = Context::new();
    ctx.root = Panel::column().fill();
    let frame = ctx
        .frame(FrameInput::new(440., 320.), |ui| {
            ui.panel(
                Panel::column().height(190.).clip_rounded(24.).padding(16.),
                |ui| {
                    let panel = Panel::column()
                        .height(120.)
                        .clip_rounded(12.)
                        .background(Color::WHITE)
                        .shadow(Shadow::medium());
                    let result = ui.layer_panel(panel, Layer::opacity(0.5), |ui| {
                        let button = ui.add(Button::new("Inside"));
                        ui.set_layer(&button.id, Layer::default().saturation(0.));
                        ui.panel(
                            Panel::column().height(240.).background(Color::BLACK),
                            |_| {},
                        );
                        42
                    });
                    assert_eq!(result, 42);
                },
            );
            ui.panel(
                Panel::column().height(20.).background(Color::rgb(0xff0000)),
                |_| {},
            );
        })
        .unwrap();
    let commands = frame.display_list.primitives().collect::<Vec<_>>();
    let groups = commands
        .iter()
        .enumerate()
        .filter_map(|(i, item)| match item {
            Primitive::Layer { layer, count } => Some((i, i + 1 + count, *layer)),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(groups.len(), 2);
    let (start, end, outer) = groups[0];
    let (child, child_end, inner) = groups[1];
    assert_eq!(outer, Layer::opacity(0.5));
    assert_eq!(inner.saturation, 0.);
    assert!(start < child && child_end < end && end < commands.len());
    assert!(matches!(commands[start + 1], Primitive::Shadow { .. }));
    assert!(
        commands[child + 1..child_end]
            .iter()
            .any(|c| matches!(c, Primitive::Image(_)))
    );
    assert!(matches!(commands[end - 1], Primitive::RoundedRect { .. }));
    assert!(
        matches!(commands[end], Primitive::Quad(q) if q.color == Color::rgb(0xff0000).linear())
    );
    let masks = frame.display_list.rounded_clips();
    assert!(
        masks
            .iter()
            .any(|m| m.clip.radius == 24. && m.range == (start..start + 1))
    );
    assert!(
        masks
            .iter()
            .any(|m| m.clip.radius == 12. && m.range == (child..child + 1))
    );
    assert!(
        !masks
            .iter()
            .any(|m| m.clip.radius == 24. && m.range.contains(&child))
    );
}

#[test]
fn opacity_changes_keep_layout_identity_and_pointer_keyboard_and_semantic_input() {
    let mut app = Harness::new(
        Context::new(),
        FrameInput::new(360., 160.),
        (0.5f32, 0),
        |state, ui| {
            let (id, clicked) = ui.panel_with("keyed", Panel::column(), |ui, _| {
                ui.add(Button::new("Action")).clicked()
            });
            ui.set_layer(&id, Layer::opacity(0.1));
            ui.set_layer(&id, Layer::opacity(state.0));
            state.1 += usize::from(clicked);
        },
    )
    .unwrap();
    let first = app.frame().clone();
    let button = Query::new().role(SemanticRole::Button).named("Action");
    app.find(button).unwrap().click().unwrap();
    assert_eq!(app.state.1, 1);
    app.state.0 = 0.;
    app.send([]).unwrap();
    assert!(first.layout.same_snapshot(&app.frame().layout));
    assert!(app.frame().display_list.images().is_empty());
    app.find(button).unwrap().focus().unwrap();
    app.key(Key::Enter).unwrap();
    assert_eq!(app.state.1, 2);
    app.state.0 = 1.;
    app.send([]).unwrap();
    assert!(
        !app.frame()
            .display_list
            .primitives()
            .any(|p| matches!(p, Primitive::Layer { .. }))
    );
    app.find(button).unwrap().activate().unwrap();
    assert_eq!(app.state.1, 3);
    assert!(
        first
            .display_list
            .primitives()
            .any(|p| matches!(p, Primitive::Layer { layer, .. } if layer.opacity == 0.5))
    );
}

#[test]
fn inspector_detects_filter_changes_and_a_failed_scope_does_not_poison_the_next_frame() {
    let mut ctx = Context::new();
    ctx.inspector_mut().open = true;
    ctx.inspector_mut().damage = true;
    let draw = |ctx: &mut Context, contrast| {
        ctx.frame(FrameInput::new(940., 760.), |ui| {
            ui.layer_panel(
                Panel::column()
                    .width(180.)
                    .height(92.)
                    .background(Color::WHITE),
                Layer::opacity(0.7).contrast(contrast),
                |ui| ui.label("Preview"),
            );
        })
    };
    let first = draw(&mut ctx, 1.).unwrap();
    let area = first.layout.boxes()[1].bounds;
    let changed = |ctx: &Context| {
        ctx.inspector()
            .changes()
            .iter()
            .any(|(rect, reason)| *rect == area && reason.starts_with("Draw commands changed"))
    };
    draw(&mut ctx, 1.5).unwrap();
    assert!(changed(&ctx));
    draw(&mut ctx, 1.5).unwrap();
    assert!(!changed(&ctx));
    assert!(matches!(
        draw(&mut ctx, -1.),
        Err(UiError::Paint(PaintError::InvalidLayer))
    ));
    assert!(draw(&mut ctx, 1.).is_ok());
}
