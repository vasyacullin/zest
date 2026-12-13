//! Edit a local preview, export it, or follow a versioned JSON theme on disk.
use crate::demo::section;
use std::{path::PathBuf, time::Duration};
use zest::prelude::*;

#[derive(Default)]
pub struct ThemeLab {
    pub requested: bool,
    pub custom: bool,
    file: Option<(String, ThemeWatcher)>,
    error: Option<String>,
    edit: Option<Edit>,
}

struct Edit {
    initial: Theme,
    current: Theme,
    picker: ColorPicker,
    custom_color: bool,
    copied: bool,
}

impl ThemeLab {
    pub fn watch(&mut self, path: PathBuf, fallback: Theme, wake: RepaintSignal) {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        match ThemeWatcher::watch(path, fallback, wake) {
            Ok(watch) => {
                self.file = Some((name, watch));
                self.error = None;
                self.custom = true;
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }

    pub fn update(&mut self, ui: &mut Ui<'_>) {
        if self.edit.is_some() {
            return;
        }
        if let Some(path) = ui.take_dropped_files().pop() {
            if path
                .extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("json"))
            {
                self.watch(path, ui.theme(), ui.repaint_signal());
            } else {
                self.error = Some("Drop a JSON theme file.".to_owned());
            }
        }
        if let Some((_, watcher)) = &mut self.file
            && watcher.poll()
        {
            ui.set_theme(watcher.theme());
            self.error = watcher.error().map(str::to_owned);
        }
    }

    pub fn status(&self, ui: &mut Ui<'_>) {
        if !ui.hovered_files().is_empty() {
            ui.caption("Drop a JSON theme to preview it here.");
        } else if let Some(error) = &self.error {
            let message: String = error.chars().take(240).collect();
            ui.add(Label::new(message).color(ui.theme().colors.danger));
        } else if let Some((name, _)) = &self.file {
            ui.caption(format!("Live theme    /    {name}"));
        }
    }

    pub fn dialog(&mut self, ui: &mut Ui<'_>) {
        if std::mem::take(&mut self.requested) {
            self.edit = Some(Edit {
                initial: ui.theme(),
                current: ui.theme(),
                picker: ColorPicker::new("Accent color", ui.theme().colors.accent).opaque(),
                custom_color: false,
                copied: false,
            });
        }
        let Some(edit) = &mut self.edit else {
            return;
        };
        let before = edit.current;
        // Keep the slider tracks stationary while the surrounding UI resizes.
        let result = ui.with_theme(
            Theme {
                colors: edit.current.colors,
                radius: edit.current.radius,
                transition: edit.current.transition,
                ..Theme::light()
            },
            |ui| ui.modal("theme-editor", 448.0, |ui| edit.show(ui)),
        );
        if edit.current != before {
            edit.copied = false;
            ui.set_theme(edit.current);
        }
        if let Some(apply) = result {
            if !apply {
                ui.set_theme(edit.initial);
            } else if edit.initial != edit.current {
                self.file = None;
                self.error = None;
                self.custom = true;
            }
            self.edit = None;
            ui.request_repaint();
        }
    }
}

impl Edit {
    fn accent(&mut self, ink: Color) {
        let colors = &mut self.current.colors;
        colors.accent = ink;
        let [r, g, b, _] = ink.linear();
        colors.on_accent = if 0.2126 * r + 0.7152 * g + 0.0722 * b > 0.179 {
            Color::BLACK
        } else {
            Color::WHITE
        };
        colors.selection = colors.surface.mix(ink, 0.16);
        colors.focus = ink;
    }

    fn show(&mut self, ui: &mut Ui<'_>) -> Option<bool> {
        ui.panel(Panel::row().justify(Justify::SpaceBetween), |ui| {
            section(ui, "Theme editor");
            if ui
                .add(Button::new("Reset").style(ButtonStyle::Quiet))
                .clicked()
            {
                self.current = self.initial;
                self.picker.set_color(self.current.colors.accent);
            }
        });
        ui.row(|ui| {
            ui.caption("Accent");
            ui.spacer();
            ui.disclosure(&mut self.custom_color, "Custom color");
        });
        if let Some(ink) = swatches(ui, self.current.colors.accent) {
            self.picker.set_color(ink);
            self.accent(ink);
        }
        if self.custom_color && ui.add(&mut self.picker).changed() {
            self.accent(self.picker.color());
        }
        let valid = !self.custom_color || self.picker.has_valid_input();
        ui.separator();
        setting(ui, "Corner radius", &mut self.current.radius, 0.0, 22.0);
        setting(
            ui,
            "Control height",
            &mut self.current.control_height,
            28.0,
            56.0,
        );
        setting(ui, "Spacing", &mut self.current.gap, 4.0, 20.0);
        let mut motion = !self.current.transition.is_zero();
        if ui.switch(&mut motion, "Animate transitions").changed() {
            self.current.transition = if motion {
                if self.initial.transition.is_zero() {
                    Theme::light().transition
                } else {
                    self.initial.transition
                }
            } else {
                Duration::ZERO
            };
        }
        ui.separator();
        ui.panel(Panel::row().gap(8.0).wrap(), |ui| {
            let title = if self.copied {
                "Copied"
            } else if ui.viewport().width < 390.0 {
                "Copy"
            } else {
                "Copy JSON"
            };
            let copy = ui.add_enabled(valid, Button::new(title).named("Copy JSON"));
            ui.tooltip(&copy, "Copy the complete JSON theme");
            if copy.clicked()
                && let Ok(json) = self.current.to_json()
            {
                ui.copy_text(json);
                self.copied = true;
            }
            ui.spacer();
            let cancel = ui.button("Cancel");
            let apply = ui.add_enabled(valid, Button::new("Apply").primary());
            if cancel.clicked() || ui.escape_pressed() {
                Some(false)
            } else if apply.clicked() {
                Some(true)
            } else {
                None
            }
        })
    }
}

fn setting(ui: &mut Ui<'_>, name: &str, value: &mut f32, min: f32, max: f32) {
    ui.push_id(name, |ui| {
        ui.panel(Panel::column().gap(1.0), |ui| {
            ui.panel(Panel::row().justify(Justify::SpaceBetween), |ui| {
                ui.add(Label::new(name).named(""));
                ui.caption(format!("{value:.0} px"));
            });
            let range = min.min(*value)..=max.max(*value);
            ui.add(Slider::new(value, range).named(name).step(1.0));
        })
    });
}

fn swatches(ui: &mut Ui<'_>, accent: Color) -> Option<Color> {
    let mut picked = None;
    ui.panel(Panel::row().gap(8.0).wrap(), |ui| {
        for (name, rgb) in [
            ("Iris", 0x3459d5),
            ("Plum", 0x8953c2),
            ("Raspberry", 0xd03963),
            ("Citrus", 0xffc531),
            ("Jade", 0x008765),
            ("Mint", 0x60dfbf),
        ] {
            let ink = Color::rgb(rgb);
            let selected = accent == ink;
            let mut chip = Panel::column()
                .width(32.0)
                .height(32.0)
                .radius(16.0)
                .background(ink);
            if selected {
                chip = chip.border(3.0, ui.theme().colors.text);
            }
            let props = SemanticProperties::default()
                .named(format!("Accent {name}"))
                .value(SemanticValue::Selected(selected));
            let (response, _) = ui.region(name, chip, SemanticRole::Radio, props, |_, _| {});
            ui.tooltip(&response, name);
            if response.clicked() {
                picked = Some(ink);
            }
        }
    });
    picked
}
