use crate::prelude::*;
use std::{
    io::{self, Write},
    path::PathBuf,
    time::Duration,
};

/// Editor for a watched JSON file. The caller can also preview the draft with
/// [Ui::with_theme]. Incoming edits never overwrite unsaved local changes.
pub struct ThemeEditor {
    file: Option<(PathBuf, ThemeWatcher)>,
    /// The editable, unsaved values used for live previews.
    pub draft: Theme,
    saved: Theme,
    token: usize,
    picker: ColorPicker,
    error: Option<String>,
}
impl ThemeEditor {
    /// Load a theme and start watching the file for external changes.
    pub fn open(path: impl Into<PathBuf>, signal: RepaintSignal) -> io::Result<Self> {
        let path = path.into();
        let saved = Theme::read_json(&path).map_err(io::Error::other)?;
        let watcher = ThemeWatcher::watch(&path, saved, signal)?;
        Ok(Self {
            file: Some((path, watcher)),
            ..Self::new(saved)
        })
    }
    /// Start an in-memory editor. Only explicit saves write to disk.
    pub fn new(saved: Theme) -> Self {
        Self {
            file: None,
            draft: saved,
            saved,
            token: 0,
            picker: ColorPicker::new("Theme color", saved.colors.background),
            error: None,
        }
    }
    /// Create a new theme file and watch it. Never replace an existing file.
    pub fn save_as(&mut self, path: impl Into<PathBuf>, signal: RepaintSignal) -> io::Result<()> {
        let path = path.into();
        let text = self.draft.to_json().map_err(io::Error::other)?;
        let folder = path.parent().unwrap_or(std::path::Path::new("."));
        let mut tmp = tempfile::NamedTempFile::new_in(folder)?;
        tmp.write_all(text.as_bytes())?;
        tmp.persist_noclobber(&path).map_err(|e| e.error)?;
        self.file = Some((
            path.clone(),
            ThemeWatcher::watch(&path, self.draft, signal)?,
        ));
        self.saved = self.draft;
        self.error = None;
        Ok(())
    }
    /// File associated with the draft, if opened or saved to disk.
    pub fn path(&self) -> Option<&std::path::Path> {
        self.file.as_ref().map(|(p, _)| p.as_path())
    }
    /// Save through a temporary file in the same directory. A conflicting
    /// theme on disk or a failed replacement leaves the local draft intact.
    pub fn save(&mut self) -> io::Result<()> {
        let text = self.draft.to_json().map_err(io::Error::other)?;
        let (path, watcher) = self
            .file
            .as_mut()
            .ok_or_else(|| io::Error::other("Choose a theme file first."))?;
        let path = path.as_path();
        let folder = path.parent().unwrap_or(std::path::Path::new("."));
        let mut tmp = tempfile::NamedTempFile::new_in(folder)?;
        tmp.write_all(text.as_bytes())?;
        self.saved = watcher.sync_file(|| {
            if Theme::read_json(path).map_err(io::Error::other)? != self.saved {
                return Err(io::Error::other("File has changed. Reload before saving."));
            }
            tmp.persist(path).map_err(|e| e.error)?;
            Ok((self.draft, text.into_bytes()))
        })?;
        self.error = None;
        Ok(())
    }
    /// Replace a draft only when the entire file is valid.
    pub fn reload(&mut self) -> io::Result<()> {
        let (path, watcher) = self
            .file
            .as_mut()
            .ok_or_else(|| io::Error::other("Choose a theme file first."))?;
        let theme = watcher.sync_file(|| Theme::read_source(path).map_err(io::Error::other))?;
        self.saved = theme;
        self.draft = theme;
        self.error = None;
        Ok(())
    }
    /// The latest reported load, conflict or editor action error.
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }
    /// Whether the local draft differs from the last accepted theme.
    pub fn is_dirty(&self) -> bool {
        self.draft != self.saved
    }
    /// Accept an available external edit if it does not conflict with local
    /// changes. Returns true when the accepted theme changes.
    pub fn poll(&mut self) -> bool {
        let Some((_, watcher)) = &mut self.file else {
            return false;
        };
        if !watcher.poll() {
            return false;
        }
        if let Some(e) = watcher.error() {
            self.error = Some(e.to_owned());
            return false;
        }
        let next = watcher.theme();
        if self.is_dirty() && next != self.saved && next != self.draft {
            self.error = Some("External changes detected. Reload discards local edits.".into());
            return false;
        }
        if next == self.saved {
            self.error = None;
            return false;
        }
        self.saved = next;
        self.draft = next;
        self.error = None;
        true
    }
    /// Put this view in a scroll panel. Applies the live preview to the host.
    pub fn show(&mut self, ui: &mut Ui<'_>) {
        self.poll();
        if let Some((path, _)) = &self.file {
            ui.caption(path.display().to_string());
            ui.row(|ui| {
                if ui.button("Save theme").clicked()
                    && let Err(e) = self.save()
                {
                    self.error = Some(e.to_string());
                }
                if ui.button("Reload").clicked()
                    && let Err(e) = self.reload()
                {
                    self.error = Some(e.to_string());
                }
            });
        }
        if let Some(msg) = &self.error {
            ui.label(msg);
        }
        let p = &mut self.draft.colors;
        let tokens = [
            ("Background", &mut p.background),
            ("Surface", &mut p.surface),
            ("Raised", &mut p.raised),
            ("Text", &mut p.text),
            ("Muted", &mut p.muted),
            ("Border", &mut p.border),
            ("Control", &mut p.control),
            ("Accent", &mut p.accent),
            ("On accent", &mut p.on_accent),
            ("Selection", &mut p.selection),
            ("Focus", &mut p.focus),
            ("Danger", &mut p.danger),
        ];
        ui.panel(Panel::row().wrap().gap(4.), |ui| {
            for (i, (name, _)) in tokens.iter().enumerate() {
                if ui
                    .add_keyed(i, Button::new(*name).selected(i == self.token))
                    .clicked()
                {
                    self.token = i;
                }
            }
        });
        let color = &mut *tokens[self.token].1;
        if self.picker.color() != *color {
            self.picker.set_color(*color);
        }
        if ui.add(&mut self.picker).changed() {
            *color = self.picker.color();
        }
        ui.heading("Components");
        let component = &mut self.draft.components;
        for (name, slot, inherited) in [
            ("Button fill", &mut component.button_background, p.surface),
            ("Button label", &mut component.button_text, p.text),
            ("Label text", &mut component.label_text, p.text),
            ("Heading text", &mut component.heading_text, p.text),
        ] {
            ui.push_id(name, |ui| {
                let mut custom = slot.is_some();
                if ui.checkbox(&mut custom, name).changed() {
                    *slot = custom.then_some(inherited);
                }
                if let Some(v) = slot {
                    ui.row(|ui| {
                        ui.panel(
                            Panel::column()
                                .width(28.)
                                .height(28.)
                                .background(*v)
                                .radius(4.),
                            |_| {},
                        );
                        if ui.button("Use selected color").clicked() {
                            *v = self.picker.color();
                        }
                        ui.caption(v.to_hex());
                    });
                }
            });
        }
        for (name, slot, default, min) in [
            (
                "Button radius",
                &mut component.button_radius,
                self.draft.radius,
                0.,
            ),
            ("Button padding", &mut component.button_padding, 12., 0.),
            (
                "Editor height",
                &mut component.editor_height,
                self.draft.control_height,
                1.,
            ),
        ] {
            ui.push_id(name, |ui| {
                let mut custom = slot.is_some();
                if ui.checkbox(&mut custom, name).changed() {
                    *slot = custom.then_some(default);
                }
                if let Some(value) = slot {
                    let max = value.max(128.);
                    ui.label(format!("{value:.1} px"));
                    ui.add(Slider::new(value, min..=max).named(format!("{name} value")));
                }
            });
        }
        ui.heading("Metrics");
        for (name, v, range) in [
            ("Gap", &mut self.draft.gap, 0.0..=64.0),
            ("Radius", &mut self.draft.radius, 0.0..=64.0),
            ("Height", &mut self.draft.control_height, 1.0..=128.0),
            ("Body", &mut self.draft.body.size, 1.0..=128.0),
            ("Caption", &mut self.draft.caption.size, 1.0..=128.0),
            ("Heading", &mut self.draft.heading.size, 1.0..=128.0),
        ] {
            ui.push_id(name, |ui| {
                ui.label(format!("{name}  {v:.1}"));
                // Preserve valid imported sizes outside the common editing range.
                let max = v.max(*range.end());
                ui.add(Slider::new(v, *range.start()..=max).named(name));
            });
        }
        for (name, font) in [
            ("Body weight", &mut self.draft.body),
            ("Caption weight", &mut self.draft.caption),
            ("Heading weight", &mut self.draft.heading),
        ] {
            ui.push_id(name, |ui| {
                ui.label(format!("{name}  {}", font.weight));
                let mut weight = f32::from(font.weight);
                if ui
                    .add(Slider::new(&mut weight, 1.0..=1000.).step(1.).named(name))
                    .changed()
                {
                    font.weight = weight as u16;
                }
            });
        }
        let mut ms = self.draft.transition.as_secs_f32() * 1000.;
        let max = ms.max(1000.);
        ui.label(format!("Transition  {ms:.0} ms"));
        if ui
            .add(Slider::new(&mut ms, 0.0..=max).named("Transition (ms)"))
            .changed()
        {
            self.draft.transition = Duration::from_millis(ms.round() as u64);
        }
        if ui.theme() != self.draft {
            ui.set_theme(self.draft);
            ui.request_repaint();
        }
    }
}
