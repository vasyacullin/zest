#![cfg(feature = "default-fonts")]
use zest_widgets::{
    prelude::*,
    testing::{Harness, Query},
};

fn context(dark: bool) -> Context {
    let mut ctx = Context::new();
    ctx.theme = Theme::macos(dark);
    ctx.theme.transition = std::time::Duration::ZERO;
    ctx
}

#[test]
fn mac_colors_and_contrast_follow_the_selected_appearance() {
    for dark in [false, true] {
        let theme = Theme::macos(dark);
        assert_eq!(theme.is_dark(), dark);
        for (accent, ink) in [
            (Color::rgb(0xffc100), Color::BLACK),
            (Color::rgb(0x0069da), Color::WHITE),
        ] {
            let c = theme.with_accent(accent).colors;
            assert_eq!(c.focus, accent);
            assert_eq!(c.on_accent, ink);
            assert_eq!(c.selection, c.surface.mix(accent, 0.18));
        }
    }
}

#[test]
fn segmented_choice_is_immediate_and_follows_keyboard_focus() {
    let mut h = Harness::new(
        context(false),
        FrameInput::new(420., 250.),
        (0, 0),
        |state, ui| {
            if ui
                .segmented("Size", &mut state.0, &["Small", "Medium", "Large"])
                .changed()
            {
                state.1 += 1;
            }
        },
    )
    .unwrap();
    h.find(Query::new().named("Medium"))
        .unwrap()
        .click()
        .unwrap();
    assert_eq!(h.state, (1, 1));
    h.find(
        Query::new()
            .named("Medium")
            .value(&SemanticValue::Selected(true)),
    )
    .unwrap();
    h.find(
        Query::new()
            .named("Small")
            .value(&SemanticValue::Selected(false)),
    )
    .unwrap();
    h.key(Key::Right).unwrap();
    assert_eq!(h.state, (2, 2));
    let large = h
        .context()
        .semantics()
        .find_target(Query::new().named("Large"))
        .unwrap();
    assert_eq!(h.context().scene().focused(), Some(large.id()));
    h.key(Key::Right).unwrap();
    assert_eq!(h.state, (2, 2));
    h.key(Key::Home).unwrap();
    assert_eq!(h.state, (0, 3));
    h.key(Key::End).unwrap();
    h.key(Key::Left).unwrap();
    assert_eq!(h.state, (1, 5));
}

#[test]
fn segmented_groups_are_independent_and_can_be_empty_or_disabled() {
    let mut h = Harness::new(
        context(true),
        FrameInput::new(420., 250.),
        [8, 0, 1],
        |state, ui| {
            ui.segmented("Empty", &mut state[0], &[] as &[&str]);
            ui.enabled(false, |ui| {
                ui.segmented("Locked", &mut state[1], &["One", "Two"])
            });
            ui.segmented("Page", &mut state[2], &["First", "Second"]);
        },
    )
    .unwrap();
    assert!(
        h.find(Query::new().named("Two"))
            .unwrap()
            .activate()
            .is_err()
    );
    h.find(Query::new().named("First"))
        .unwrap()
        .activate()
        .unwrap();
    assert_eq!(h.state, [8, 0, 0]);
}

#[test]
fn mac_controls_keep_input_roles_and_classic_subtrees() {
    for dark in [false, true] {
        let mut h = Harness::new(
            context(dark),
            FrameInput::new(460., 520.),
            (false, false, 0, 0., TextBuffer::new("")),
            |state, ui| {
                ui.switch(&mut state.0, "Enabled");
                ui.checkbox(&mut state.1, "Pinned");
                ui.radio(&mut state.2, 1, "One");
                ui.add(Slider::new(&mut state.3, 0.0..=10.).named("Zoom"));
                ui.add(
                    TextEdit::search(&mut state.4)
                        .named("Find")
                        .placeholder("Find"),
                );
                ui.with_theme(Theme::light(), |ui| ui.button("Classic"));
                ui.primary_button("Mac");
            },
        )
        .unwrap();
        for name in ["Enabled", "Pinned", "One"] {
            h.find(Query::new().named(name)).unwrap().tap().unwrap();
        }
        h.find(Query::new().named("Zoom"))
            .unwrap()
            .set_value(7.)
            .unwrap();
        h.find(Query::new().named("Find").role(SemanticRole::TextField))
            .unwrap()
            .replace_text("Цвет")
            .unwrap();
        assert!(h.state.0 && h.state.1);
        assert_eq!((h.state.2, h.state.3, h.state.4.text()), (1, 7., "Цвет"));
        for (name, height) in [("Classic", 38.), ("Mac", 28.)] {
            let target = h
                .context()
                .semantics()
                .find_target(Query::new().named(name))
                .unwrap();
            assert_eq!(
                h.frame().layout.bounds(target.id()).unwrap().size.height,
                height
            );
        }
    }
}

#[cfg(feature = "theme-files")]
#[test]
fn control_style_round_trips_without_changing_legacy_exports() {
    for dark in [false, true] {
        let theme = Theme::macos(dark);
        let json = theme.to_json().unwrap();
        assert_eq!(Theme::from_json(&json).unwrap(), theme);
    }
    assert!(!Theme::light().to_json().unwrap().contains("control_style"));
    let legacy = Theme::from_json(r#"{"version":1,"components":{"button_radius":3}}"#).unwrap();
    assert_eq!(legacy.components.control_style, ControlStyle::Classic);
}
