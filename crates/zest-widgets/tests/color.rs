#![cfg(feature = "default-fonts")]
use zest_widgets::{
    prelude::*,
    testing::{Harness, Query},
};

struct Sample {
    picker: ColorPicker,
    changes: Vec<Color>,
    enabled: bool,
}
fn example(color: Color, opaque: bool) -> Harness<Sample> {
    let picker = ColorPicker::new("Ink", color);
    let state = Sample {
        picker: if opaque { picker.opaque() } else { picker },
        changes: vec![],
        enabled: true,
    };
    Harness::new(
        Context::new(),
        FrameInput::new(340., 440.),
        state,
        |state, ui| {
            if ui.add_enabled(state.enabled, &mut state.picker).changed() {
                state.changes.push(state.picker.color());
            }
        },
    )
    .unwrap()
}

fn q(name: &str) -> Query<'_> {
    Query::new().named(name)
}

fn replace(app: &mut Harness<Sample>, text: &str) {
    app.find(q("Ink hex")).unwrap().focus().unwrap();
    app.key(Key::SelectAll).unwrap();
    app.find(q("Ink hex")).unwrap().type_text(text).unwrap();
}

#[test]
fn hue_is_remembered_on_gray_and_reported_only_when_the_color_changes() {
    let mut app = example(Color::WHITE, false);
    app.find(q("Ink hue").role(SemanticRole::Slider))
        .unwrap()
        .set_value(240.)
        .unwrap();
    assert!(app.state.changes.is_empty());
    let field = q("Ink saturation and value");
    app.find(field).unwrap().focus().unwrap();
    app.key(Key::End).unwrap();
    let blue = Color::rgb(0x0000ff);
    assert_eq!(app.state.changes, [blue]);
    app.key(Key::PageDown).unwrap();
    assert_eq!(app.state.picker.color(), Color::BLACK);
    app.find(q("Ink hue")).unwrap().set_value(120.).unwrap();
    assert_eq!(app.state.changes.len(), 2);
    app.find(field).unwrap().focus().unwrap();
    app.key(Key::PageUp).unwrap();
    assert_eq!(app.state.picker.color(), Color::rgb(0x00ff00));
    app.find(q("Ink opacity")).unwrap().set_value(128.).unwrap();
    app.key(Key::Left).unwrap();
    assert_eq!(app.state.picker.color().to_hex(), "#00ff007f");
    app.find(q("Copy Ink hex")).unwrap().click().unwrap();
    assert_eq!(app.clipboard(), Some("#00ff007f"));
    let id = app.find(q("Ink")).unwrap().target().id().clone();
    assert_eq!(
        app.context().semantics().node(&id).unwrap().value,
        Some(SemanticValue::Text("#00ff007f".into()))
    );
}

#[test]
fn unfinished_hex_edits_preserve_last_color_and_undo_keeps_the_picker_in_sync() {
    let mut app = example(Color::BLACK, false);
    replace(&mut app, "#d37");
    assert!(!app.state.picker.has_valid_input());
    assert_eq!(app.state.picker.color(), Color::BLACK);
    assert!(app.state.changes.is_empty());
    app.find(q("Ink hex")).unwrap().type_text("0fa80").unwrap();
    assert!(app.state.picker.has_valid_input());
    assert_eq!(app.state.picker.color(), Color([211, 112, 250, 128]));
    replace(&mut app, "aaff44");
    assert_eq!(app.state.picker.color(), Color::rgb(0xaaff44));
    app.key(Key::Undo).unwrap();
    assert_eq!(app.state.picker.color().to_hex(), "#d370fa80");
    app.key(Key::Redo).unwrap();
    assert_eq!(app.state.picker.color().to_hex(), "#aaff44");
    replace(&mut app, "zzzzzz");
    assert!(!app.state.picker.has_valid_input());
    app.state.picker.set_color(Color::WHITE);
    app.send([]).unwrap();
    assert!(app.state.picker.has_valid_input());
    assert_eq!(app.state.picker.color(), Color::WHITE);
}

#[test]
fn pointer_and_touch_use_the_same_plane_and_disabled_controls_ignore_edits() {
    let mut app = example(Color::rgb(0xff0000).alpha(77), true);
    assert!(app.find(q("Ink opacity")).is_err());
    let field = q("Ink saturation and value");
    let b = app.find(field).unwrap().bounds().unwrap();
    let at = |x: f64, y: f64| {
        Point::new(
            b.origin.x + 10. + x * (b.size.width - 20.),
            b.origin.y + 10. + y * (b.size.height - 20.),
        )
    };
    app.send([
        Event::press(at(1., 0.)),
        Event::Move(at(0.5, 0.5)),
        Event::Release(at(0.5, 0.5)),
    ])
    .unwrap();
    assert_eq!(app.state.picker.color(), Color::rgb(0x804040));
    for (phase, position) in [
        (TouchPhase::Start, at(0.2, 0.5)),
        (TouchPhase::Move, at(1.1, -0.2)),
        (TouchPhase::End, at(1.1, -0.2)),
    ] {
        app.send([Event::Touch {
            id: 1,
            phase,
            position,
        }])
        .unwrap();
    }
    assert_eq!(app.state.picker.color(), Color::rgb(0xff0000));
    app.state.enabled = false;
    app.send([]).unwrap();
    assert!(app.find(field).unwrap().click().is_err());
    assert!(app.find(q("Ink hue")).unwrap().set_value(80.).is_err());
    assert!(app.find(q("Ink hex")).unwrap().type_text("00").is_err());
    assert_eq!(
        app.state.changes,
        [
            Color::rgb(0x804040),
            Color::rgb(0x806666),
            Color::rgb(0xff0000)
        ]
    );
}
