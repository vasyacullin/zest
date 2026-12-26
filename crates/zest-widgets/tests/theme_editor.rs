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
fn a_save_supersedes_pending_reads_and_an_immediate_external_revert_is_seen() {
    use std::{
        sync::mpsc,
        time::{Duration, Instant},
    };
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("theme.json");
    let original = Theme::light().to_json().unwrap();
    std::fs::write(&path, &original).unwrap();
    let mut ctx = Context::new();
    let (tx, rx) = mpsc::channel();
    ctx.set_repaint_callback(move || {
        let _ = tx.send(());
    });
    let mut editor = ThemeEditor::open(&path, ctx.repaint_signal()).unwrap();
    // Wait for the first observation but do not deliver it to the editor.
    rx.recv_timeout(Duration::from_secs(8)).unwrap();
    ctx.frame(Size::new(100., 100.), |_| {}).unwrap();

    editor.draft = Theme::dark();
    editor.save().unwrap();
    assert!(!editor.poll());
    assert_eq!(editor.draft, Theme::dark());
    assert!(!editor.is_dirty());
    std::fs::write(&path, original).unwrap();
    // An in-place writer can wake us twice, first on truncate, then on
    // completion. Reset the coalescing signal before polling in the frame
    // so a concurrent completion always reaches this frame or the next.
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        rx.recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .unwrap();
        let mut changed = false;
        ctx.frame(Size::new(100., 100.), |_| changed = editor.poll())
            .unwrap();
        if changed {
            break;
        }
        assert!(editor.error().is_some());
        assert_eq!(editor.draft, Theme::dark());
        assert!(!editor.is_dirty());
    }
    assert_eq!(editor.draft, Theme::light());
    assert!(!editor.is_dirty());
    assert!(editor.error().is_none());
}

#[cfg(windows)]
#[test]
fn an_external_file_lock_preserves_the_draft_and_allows_a_later_save() {
    use std::os::windows::fs::OpenOptionsExt;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("locked.json");
    std::fs::write(&path, Theme::light().to_json().unwrap()).unwrap();
    let ctx = Context::new();
    let mut editor = ThemeEditor::open(&path, ctx.repaint_signal()).unwrap();
    editor.draft = Theme::dark();
    let reader = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(1 | 2) // FILE_SHARE_READ | FILE_SHARE_WRITE, no replacement.
        .open(&path)
        .unwrap();
    assert!(editor.save().is_err());
    assert!(editor.is_dirty());
    assert_eq!(editor.draft, Theme::dark());
    assert_eq!(Theme::read_json(&path).unwrap(), Theme::light());
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    drop(reader);
    editor.save().unwrap();
    assert_eq!(Theme::read_json(&path).unwrap(), Theme::dark());
    assert!(!editor.is_dirty());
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

#[test]
fn a_partial_external_write_preserves_the_saved_theme_and_recovers() {
    use std::io::Write;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("partial.json");
    let ctx = Context::new();
    let mut editor = ThemeEditor::new(Theme::dark());
    editor.save_as(&path, ctx.repaint_signal()).unwrap();

    // Force a read between truncation and the first byte of JSON.
    let mut writer = std::fs::File::create(&path).unwrap();
    wait_for(&mut editor, |e| e.error().is_some());
    assert_eq!(editor.draft, Theme::dark());
    assert!(!editor.is_dirty());

    writer
        .write_all(Theme::light().to_json().unwrap().as_bytes())
        .unwrap();
    drop(writer);
    wait_for(&mut editor, |e| e.draft == Theme::light());
    assert!(editor.error().is_none());
    assert!(!editor.is_dirty());
}

#[test]
fn watcher_applies_clean_changes_and_protects_dirty_edits() {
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
