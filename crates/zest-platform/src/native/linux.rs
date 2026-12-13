//! Optional GNOME preferences and fontconfig. The host also works in a
//! minimal Wayland or X11 session without either command-line tool.
use super::{Appearance, Color, Font, Theme};
use std::{path::PathBuf, process::Command, time::Duration};

fn read(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    let value = std::str::from_utf8(&output.stdout)
        .ok()?
        .trim()
        .trim_matches('\'');
    (output.status.success() && !value.is_empty()).then(|| value.to_owned())
}
fn setting(key: &str) -> Option<String> {
    read("gsettings", &["get", "org.gnome.desktop.interface", key])
}
pub(super) fn appearance() -> Option<Appearance> {
    if let Ok(theme) = std::env::var("GTK_THEME") {
        if theme.to_ascii_lowercase().contains("dark") {
            return Some(Appearance::Dark);
        }
        if theme.ends_with(":light") {
            return Some(Appearance::Light);
        }
    }
    match setting("color-scheme").as_deref() {
        Some("prefer-dark") => Some(Appearance::Dark),
        Some("prefer-light") => Some(Appearance::Light),
        _ => None,
    }
}
fn font() -> Option<(String, f32)> {
    let setting = setting("font-name")?;
    let (family, points) = setting.rsplit_once(' ')?;
    let size = points.parse::<f32>().ok()?;
    (size.is_finite() && size > 0. && !family.is_empty()).then(|| (family.to_owned(), size))
}
pub(super) fn font_path() -> Option<PathBuf> {
    let family = font().map_or_else(|| "sans-serif".into(), |f| f.0);
    read("fc-match", &["-f", "%{file}", "--", &family])
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
}
pub(super) fn customize(t: &mut Theme) {
    if let Some((_, size)) = font() {
        let scale = setting("text-scaling-factor")
            .and_then(|v| v.parse::<f32>().ok())
            .filter(|s| s.is_finite() && *s > 0.)
            .unwrap_or(1.);
        t.body = Font::new((size * 96. / 72. * scale).clamp(8., 96.), 400);
    }
    if setting("enable-animations").as_deref() == Some("false") {
        t.transition = Duration::ZERO;
    }
    if let Some(color) = setting("accent-color") {
        t.colors.accent = Color::rgb(match color.as_str() {
            "teal" => 0x2190a4,
            "green" => 0x3a944a,
            "yellow" => 0xc88800,
            "orange" => 0xed5b00,
            "red" => 0xe62d42,
            "pink" => 0xd56199,
            "purple" => 0x9141ac,
            "slate" => 0x6f8396,
            _ => 0x3584e4,
        });
    }
}
