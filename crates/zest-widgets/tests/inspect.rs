mod support;

use zest_widgets::{
    prelude::*,
    testing::{Harness, Query},
};
#[derive(Inspect)]
struct Material<T> {
    color: Color,
    roughness: f32,
    metallic: f32,
    enabled: bool,
    #[inspect(name = "Count")]
    count: T,
    #[inspect(skip)]
    cache: Vec<u8>,
}
#[test]
fn material_can_be_edited() {
    let data = Material {
        color: Color::WHITE,
        roughness: 0.4,
        metallic: 0.1,
        enabled: false,
        count: 1u32,
        cache: vec![],
    };
    let mut app = Harness::new(
        support::context(),
        FrameInput::new(700., 800.),
        data,
        |m, ui| {
            ui.inspect(m);
        },
    )
    .unwrap();
    app.find(Query::new().named("enabled"))
        .unwrap()
        .tap()
        .unwrap();
    app.find(Query::new().named("Increase Count"))
        .unwrap()
        .tap()
        .unwrap();
    assert!(app.state.enabled);
    assert_eq!(app.state.count, 2);
    assert!(app.state.cache.is_empty());
}

#[test]
fn tuple_inspector_preserves_indices_and_skips_generic_bounds() {
    #[derive(Inspect)]
    struct Flags<T>(
        #[inspect(name = "Show labels")] bool,
        #[inspect(skip)] T,
        bool,
    );

    let mut app = Harness::new(
        support::context(),
        FrameInput::new(320., 240.),
        Flags(false, Vec::new(), false),
        |flags, ui| {
            if ui.inspect(flags) {
                flags.1.push((flags.0, flags.2));
            }
        },
    )
    .unwrap();
    assert!(app.state.1.is_empty());
    app.find(Query::new().named("Show labels"))
        .unwrap()
        .tap()
        .unwrap();
    app.find(Query::new().named("2")).unwrap().tap().unwrap();
    assert_eq!(app.state.1, [(true, false), (true, true)]);
}

#[test]
fn string_selection_survives_frames_and_external_edits_replace_history() {
    #[derive(Inspect)]
    struct Document {
        title: String,
        tag: String,
    }
    let mut app = Harness::new(
        support::context(),
        FrameInput::new(640., 480.),
        Document {
            title: "hello".into(),
            tag: "world".into(),
        },
        |doc, ui| {
            ui.inspect(doc);
        },
    )
    .unwrap();
    let title = || Query::new().named("title").role(SemanticRole::TextField);
    app.find(title())
        .unwrap()
        .select_text(zest_text::Selection::new(1, 4))
        .unwrap();
    app.send([]).unwrap();
    app.find(title()).unwrap().type_text("i").unwrap();
    assert_eq!(app.state.title, "hio");
    app.state.title = "новый".into();
    app.send([]).unwrap();
    app.find(title()).unwrap().replace_text("привет").unwrap();
    assert_eq!(app.state.title, "привет");
    app.key(Key::Undo).unwrap();
    assert_eq!(app.state.title, "новый");
    app.key(Key::Undo).unwrap();
    assert_eq!(app.state.title, "новый");
    assert_eq!(app.state.tag, "world");
}
