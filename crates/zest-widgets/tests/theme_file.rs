#![cfg(feature = "theme-files")]
use zest_widgets::{ThemeError, prelude::*};

#[test]
fn partial_dark_theme_round_trips_as_explicit_tokens() {
    let json = r##"{
        "version": 1, "base": "dark",
        "colors": {"accent":"#50ce9d", "selection":"#22009B40"},
        "caption": {"weight": 600, "size": 12.5},
        "gap": 4, "transition_ms": 85.5
    }"##;
    let theme = Theme::from_json(json).unwrap();
    assert_eq!(theme.colors.text, Theme::dark().colors.text);
    assert_eq!(theme.colors.accent, Color::rgb(0x50ce9d));
    assert_eq!(theme.colors.selection, Color::rgb(0x22009b).alpha(64));
    assert_eq!(theme.caption, Font::new(12.5, 600));
    assert_eq!(theme.transition.as_micros(), 85500);
    assert_eq!(theme.gap, 4.0);
    for value in [theme, Theme::light(), Theme::dark(), Theme::high_contrast()] {
        let output = value.to_json().unwrap();
        assert!(output.contains("on_accent"));
        assert_eq!(Theme::from_json(&output).unwrap(), value);
    }
    assert_eq!(Theme::from_json(&format!("\u{feff}{json}")).unwrap(), theme);
}

#[test]
fn rejects_bad_tokens_unknown_versions_and_invalid_exports() {
    for json in [
        "{}",
        r#"{"version":1,"base":"blue"}"#,
        r#"{"version":1,"version":1}"#,
        r#"{"version":1,"typo":1}"#,
        r#"{"version":1,"gap":-1}"#,
        r#"{"version":1,"transition_ms":-42}"#,
        r#"{"version":1,"control_height":0}"#,
        r#"{"version":1,"body":{"size":16,"weight":0}}"#,
        r##"{"version":1,"colors":{"foreground":"#112233"}}"##,
        r##"{"version":1,"colors":{"accent":"#ff00z1"}}"##,
        r##"{"version":1,"colors":{"accent":"#++3344"}}"##,
    ] {
        assert!(Theme::from_json(json).is_err(), "{json}");
    }
    assert!(matches!(
        Theme::from_json(r#"{"version":12}"#),
        Err(ThemeError::Version(12))
    ));
    let too_large = format!(r#"{{"version":1}}{}"#, " ".repeat(65536));
    assert!(Theme::from_json(&too_large).is_err());
    let invalid = Theme {
        radius: f32::NAN,
        ..Theme::dark()
    };
    assert!(invalid.to_json().is_err());
}

#[cfg(feature = "default-fonts")]
#[test]
fn background_reload_preserves_last_valid_values_and_recovers_from_deletion() {
    use std::{fs, sync::mpsc, time::Duration};
    let mut ctx = Context::new();
    let (tx, rx) = mpsc::channel();
    ctx.set_repaint_callback(move || {
        let _ = tx.send(());
    });
    let path = std::env::temp_dir().join(format!(
        "zest-theme-{}-{}.json",
        std::process::id(),
        std::time::UNIX_EPOCH.elapsed().unwrap().as_nanos()
    ));
    fs::File::create_new(&path).unwrap();
    fs::write(&path, Theme::dark().to_json().unwrap()).unwrap();
    let mut watch =
        ThemeWatcher::watch(path.clone(), Theme::light(), ctx.repaint_signal()).unwrap();
    let mut receive = |watch: &mut ThemeWatcher| {
        rx.recv_timeout(Duration::from_secs(8)).unwrap();
        assert!(watch.poll());
        assert!(!watch.poll());
        ctx.frame(Size::new(200., 160.), |_| {}).unwrap();
    };
    receive(&mut watch);
    assert_eq!(watch.theme(), Theme::dark());
    assert!(watch.error().is_none());
    fs::write(&path, "invalid").unwrap();
    receive(&mut watch);
    assert_eq!(watch.theme(), Theme::dark());
    assert!(watch.error().is_some());
    fs::remove_file(&path).unwrap();
    receive(&mut watch);
    assert!(watch.error().is_some());
    assert_eq!(watch.theme(), Theme::dark());
    fs::write(&path, Theme::high_contrast().to_json().unwrap()).unwrap();
    receive(&mut watch);
    assert_eq!(watch.theme(), Theme::high_contrast());
    assert!(watch.error().is_none());
    drop(watch);
    fs::remove_file(path).unwrap();
}
