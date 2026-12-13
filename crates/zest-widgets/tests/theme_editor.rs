#![cfg(all(feature = "theme-files", feature = "default-fonts"))]
use zest_widgets::prelude::*;

#[test]
fn preview_save_and_detect_external_change() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("theme.json");
    std::fs::write(&path, Theme::light().to_json().unwrap()).unwrap();
    let mut ctx = Context::new();
    let mut editor = ThemeEditor::open(&path, ctx.repaint_signal()).unwrap();
    editor.draft.components.button_background = Some(Color::rgb(0x123456));
    editor.draft.components.button_padding = Some(16.);
    editor.draft.components.heading_text = Some(Color::WHITE);
    editor.save().unwrap();
    assert_eq!(Theme::read_json(&path).unwrap(), editor.draft);
    let mut id = None;
    ctx.frame(FrameInput::new(640., 1100.), |ui| {
        editor.show(ui);
        id = Some(
            ui.add(
                Button::new("Save")
                    .bg(Color::BLACK)
                    .rounded(12.)
                    .padding(16.)
                    .shadow(Shadow::medium())
                    .transition(150),
            )
            .id,
        );
    })
    .unwrap();
    assert!(id.is_some());
    std::fs::write(&path, Theme::dark().to_json().unwrap()).unwrap();
    assert!(editor.save().is_err());
    assert_eq!(Theme::read_json(&path).unwrap(), Theme::dark());
}

#[test]
fn new_file_never_overwrites_a_theme_and_bad_reload_preserves_the_draft() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("new.json");
    let ctx = Context::new();
    let mut editor = ThemeEditor::new(Theme::light());
    assert!(editor.save().is_err());
    assert!(editor.reload().is_err());
    editor.save_as(&path, ctx.repaint_signal()).unwrap();
    assert_eq!(editor.path(), Some(path.as_path()));
    editor.draft = Theme::dark();
    assert!(editor.is_dirty());
    assert!(editor.save_as(&path, ctx.repaint_signal()).is_err());
    assert_eq!(Theme::read_json(&path).unwrap(), Theme::light());
    std::fs::write(&path, b"{").unwrap();
    assert!(editor.reload().is_err());
    assert_eq!(editor.draft, Theme::dark());
    std::fs::write(&path, Theme::light().to_json().unwrap()).unwrap();
    editor.reload().unwrap();
    assert!(!editor.is_dirty());
    assert_eq!(editor.draft, Theme::light());
}

#[test]
fn watcher_applies_clean_changes_and_protects_dirty_edits() {
    fn wait_for(editor: &mut ThemeEditor, ready: impl Fn(&ThemeEditor) -> bool) {
        let start = std::time::Instant::now();
        loop {
            editor.poll();
            if ready(editor) {
                return;
            }
            assert!(start.elapsed().as_secs() < 8, "theme watcher timed out");
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("watch.json");
    let ctx = Context::new();
    let mut editor = ThemeEditor::new(Theme::light());
    editor.save_as(&path, ctx.repaint_signal()).unwrap();
    std::fs::write(&path, Theme::dark().to_json().unwrap()).unwrap();
    wait_for(&mut editor, |e| e.draft == Theme::dark());
    editor.draft.radius = 31.;
    std::fs::write(&path, Theme::light().to_json().unwrap()).unwrap();
    wait_for(&mut editor, |e| e.error().is_some());
    assert_eq!(editor.draft.radius, 31.);
    assert!(editor.save().is_err());
    editor.reload().unwrap();
    assert!(!editor.is_dirty());
    assert!(editor.error().is_none());
    assert_eq!(editor.draft, Theme::light());
}

#[test]
fn opening_the_editor_does_not_clamp_an_imported_theme() {
    let mut ctx = Context::new();
    let source = Theme::from_json(
        r#"{"version":1,"radius":97,"gap":70,"transition_ms":3000,
        "components":{"button_radius":200,"editor_height":150}}"#,
    )
    .unwrap();
    let mut editor = ThemeEditor::new(source);
    ctx.frame(FrameInput::new(960., 800.), |ui| editor.show(ui))
        .unwrap();
    assert_eq!(editor.draft, source);
    assert!(!editor.is_dirty());
    assert!(Theme::from_json(r#"{"version":1,"components":{"editor_height":0}}"#).is_err());
}
