#![cfg(feature = "default-fonts")]
use zest_paint::Primitive;
use zest_widgets::{
    prelude::*,
    testing::{Harness, Query},
};

const RED: Color = Color::rgb(0xff0000);
const BLUE: Color = Color::rgb(0x0000ff);

fn ramp() -> Gradient {
    Gradient::angled(
        0.3,
        [
            (0., RED),
            (0.25, Color::WHITE),
            (0.5, Color::BLACK),
            (1., BLUE),
        ],
    )
}

#[test]
fn color_conversion_and_insertions_keep_linear_values() {
    for byte in 0..=255 {
        let color = Color([byte, byte.wrapping_add(1), 255 - byte, byte]);
        assert_eq!(Color::from_linear(color.linear()), Some(color));
    }
    assert_eq!(Color::from_linear([f32::NAN; 4]), None);
    assert_eq!(Color::from_linear([1.01; 4]), None);
    let original = Gradient::radial([0.5; 2], [0.4; 2], [(0., RED), (1., BLUE)])
        .spread(GradientSpread::Reflect);
    let mut editor = GradientEditor::new("Ink", original.clone()).unwrap();
    editor.add_stop();
    assert_eq!(editor.selected(), 1);
    assert_eq!(editor.selected_color(), Color::rgb(0xbc00bc));
    assert_eq!(editor.selected_stop().color, [0.5, 0., 0.5, 1.]);
    for t in [-0.25, 0., 0.125, 0.375, 0.5, 0.875, 1., 1.375] {
        assert_eq!(editor.gradient().sample(t), original.sample(t));
    }
    assert!(editor.remove_selected());
    assert_eq!(editor.gradient(), &original);
    assert!(!editor.remove_selected());
    let bad = Gradient::angled(0., [(0., RED)]);
    assert_eq!(editor.set_gradient(bad), Err(PaintError::InvalidGradient));
    assert!(!editor.insert_stop(f32::NAN));
    assert!(!editor.set_selected_offset(f32::INFINITY));
    assert!(!editor.select(8));
    assert_eq!(editor.gradient(), &original);
}

struct State {
    editor: GradientEditor,
    changes: usize,
    enabled: bool,
}

fn example() -> Harness<State> {
    let state = State {
        editor: GradientEditor::new("Sky", ramp()).unwrap(),
        changes: 0,
        enabled: true,
    };
    Harness::new(
        Context::new(),
        FrameInput::new(420., 300.),
        state,
        |s, ui| {
            if ui.add_enabled(s.enabled, &mut s.editor).changed() {
                s.changes += 1;
            }
            ui.gradient_panel(
                Panel::column()
                    .height(88.)
                    .radius(18.)
                    .border(2., Color::BLACK),
                s.editor.gradient(),
                |ui| {
                    ui.label("Preview");
                },
            );
        },
    )
    .unwrap()
}

fn slider() -> Query<'static> {
    Query::new().role(SemanticRole::Slider).named("Sky")
}

#[test]
fn keyboard_and_semantic_position_follow_a_stop_through_its_neighbors() {
    let mut app = example();
    let first = app.frame().clone();
    app.find(slider()).unwrap().focus().unwrap();
    app.key(Key::PageDown).unwrap();
    assert_eq!(app.state.editor.selected_color(), Color::WHITE);
    assert_eq!(app.state.changes, 0);
    app.find(slider()).unwrap().set_value(75.).unwrap();
    assert_eq!(app.state.editor.selected_stop().offset, 0.75);
    assert_eq!(app.state.editor.selected(), 2);
    assert_eq!(app.state.editor.selected_color(), Color::WHITE);
    assert_eq!(app.state.changes, 1);
    app.key(Key::Home).unwrap();
    let editor = &app.state.editor;
    assert_eq!(editor.selected(), 1);
    assert_eq!(editor.gradient().sample(0.).unwrap(), Color::WHITE.linear());
    app.key(Key::Right).unwrap();
    assert_eq!(app.state.editor.selected_stop().offset, 0.01);
    app.key(Key::Enter).unwrap();
    assert_eq!(app.state.editor.gradient().stops().len(), 5);
    for _ in 0..4 {
        app.key(Key::Delete).unwrap();
    }
    assert_eq!(app.state.editor.gradient().stops().len(), 2);
    assert_eq!(app.state.changes, 7);
    assert!(app.frame().layout.same_snapshot(&first.layout));
    assert_eq!(first.display_list.gradients()[1], ramp());
    assert_eq!(
        app.frame().display_list.gradients()[1],
        *app.state.editor.gradient()
    );
    assert!(app.frame().display_list.primitives().any(|item| matches!(
        item,
        Primitive::GradientFill {
            gradient: 1,
            radius: 18.,
            ..
        }
    )));
}

#[test]
fn keyboard_steps_land_on_exact_hard_stops_without_rounding_dragged_offsets() {
    let mut app = example();
    app.find(slider()).unwrap().set_value(20.).unwrap();
    for _ in 0..5 {
        app.key(Key::Right).unwrap();
    }
    let editor = &app.state.editor;
    assert_eq!(editor.selected(), 0);
    assert_eq!(editor.selected_stop().offset, 0.25);
    assert_eq!(editor.gradient().sample(0.25), Ok(Color::WHITE.linear()));
    assert_eq!(
        editor.gradient().sample(0.25_f32.next_down()),
        Ok(RED.linear())
    );
    app.key(Key::Right).unwrap();
    assert_eq!(app.state.editor.selected(), 1);
    assert_eq!(app.state.editor.selected_stop().offset, 0.26);
    app.find(slider()).unwrap().set_value(12.5).unwrap();
    app.key(Key::Left).unwrap();
    assert_eq!(app.state.editor.selected_stop().offset, 0.115);
}

#[test]
fn pointer_preserves_grab_offset_and_touch_can_edit_without_dragging() {
    let mut app = example();
    let b = app.find(slider()).unwrap().bounds().unwrap();
    let at = |t: f64| {
        Point::new(
            b.origin.x + 16. + (b.size.width - 32.) * t,
            b.origin.y + 24.,
        )
    };
    let grab = at(0.27);
    app.send([Event::press(grab), Event::Release(grab)])
        .unwrap();
    assert_eq!(app.state.editor.selected(), 1);
    assert_eq!(app.state.changes, 0);
    app.send([Event::press(grab)]).unwrap();
    app.send([Event::Move(at(0.77))]).unwrap();
    app.send([Event::Release(at(0.77))]).unwrap();
    assert_eq!(app.state.editor.selected_stop().offset, 0.75);
    assert_eq!(app.state.editor.selected_color(), Color::WHITE);
    assert_eq!(app.state.changes, 1);
    for phase in [TouchPhase::Start, TouchPhase::End] {
        app.send([Event::Touch {
            id: 2,
            phase,
            position: at(0.125),
        }])
        .unwrap();
    }
    assert_eq!(app.state.editor.selected_stop().offset, 0.125);
    assert_eq!(app.state.changes, 2);
    app.state.enabled = false;
    app.send([]).unwrap();
    assert!(app.find(slider()).unwrap().set_value(77.).is_err());
    app.send([Event::press(at(0.4)), Event::Release(at(0.4))])
        .unwrap();
    assert_eq!(app.state.changes, 2);
}

#[test]
fn shift_click_inserts_a_sample_and_touch_drags_through_a_hard_stop() {
    let mut app = example();
    let b = app.find(slider()).unwrap().bounds().unwrap();
    let at = |t: f64| {
        Point::new(
            b.origin.x + 16. + (b.size.width - 32.) * t,
            b.origin.y + 24.,
        )
    };
    let position = at(0.375);
    app.send([
        Event::Press {
            position,
            modifiers: Modifiers {
                shift: true,
                ..Default::default()
            },
            clicks: 1,
        },
        Event::Release(position),
    ])
    .unwrap();
    let inserted = app.state.editor.selected_stop();
    assert_eq!(inserted, GradientStop::new(0.375, [0.5, 0.5, 0.5, 1.]));
    assert_eq!(app.state.changes, 1);
    for (phase, t) in [
        (TouchPhase::Start, 0.375),
        (TouchPhase::Move, 0.5),
        (TouchPhase::Move, 0.75),
        (TouchPhase::End, 1.125),
    ] {
        app.send([Event::Touch {
            id: 4,
            phase,
            position: at(t),
        }])
        .unwrap();
        let editor = &app.state.editor;
        assert_eq!(editor.selected_stop().offset, t.min(1.) as f32);
        assert_eq!(editor.selected_stop().color, inserted.color);
        editor.gradient().validate().unwrap();
    }
    assert_eq!(app.state.changes, 4);
    // The selected marker stays on top when it shares the last position.
    app.send([Event::press(at(1.)), Event::Release(at(1.))])
        .unwrap();
    assert_eq!(app.state.editor.selected_stop().color, inserted.color);
    assert_eq!(app.state.changes, 4);
    app.send([
        Event::press(at(1.)),
        Event::Move(at(-0.1)),
        Event::Release(at(-0.1)),
    ])
    .unwrap();
    assert_eq!(app.state.editor.selected_stop().offset, 0.);
    assert_eq!(app.state.editor.selected_stop().color, inserted.color);
    assert_eq!(app.state.changes, 5);
}

#[test]
fn inspector_resolves_gradient_colors_and_ignores_table_renumbering() {
    let mut ctx = Context::new();
    ctx.inspector_mut().open = true;
    ctx.inspector_mut().damage = true;
    let render = |ctx: &mut Context, first, color| {
        ctx.frame(FrameInput::new(940., 760.), |ui| {
            let panel = Panel::column().height(40.).width(150.);
            if first {
                ui.gradient_panel(panel, &ramp(), |_| {});
            } else {
                ui.panel(panel.background(Color::WHITE), |_| {});
            }
            ui.gradient_panel(
                panel,
                &Gradient::angled(0., [(0., RED), (1., color)]),
                |_| {},
            );
        })
        .unwrap()
    };
    let area = render(&mut ctx, false, RED).layout.boxes()[2].bounds;
    let changed = |ctx: &Context| {
        ctx.inspector()
            .changes()
            .iter()
            .any(|(b, why)| *b == area && why.starts_with("Draw commands changed"))
    };
    render(&mut ctx, false, BLUE);
    assert!(changed(&ctx));
    render(&mut ctx, true, BLUE);
    assert!(!changed(&ctx));
}
