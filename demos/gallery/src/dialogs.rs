//! Modal focus and a reusable widget that borrows application state.
use crate::demo::{section, surface};
use zest::prelude::*;

pub struct Dialogs {
    name: String,
    draft: Option<TextBuffer>,
    step: u8,
}

enum Action {
    CopyName,
    CopySetup,
    ResetChannels,
}

impl Default for Dialogs {
    fn default() -> Self {
        Self {
            name: "Studio".into(),
            draft: None,
            step: 3,
        }
    }
}

/// Compose built-in controls. No custom input handling is needed.
struct Counter<'a>(&'a mut u8);

impl Widget for Counter<'_> {
    fn ui(self, ui: &mut Ui<'_>) -> Response {
        ui.row(|ui| {
            let mut lower =
                ui.add_enabled(*self.0 > 1, Button::new("−").width(42.0).named("Decrease"));
            ui.label(format!("{:02}", self.0));
            let mut raise =
                ui.add_enabled(*self.0 < 12, Button::new("+").width(42.0).named("Increase"));
            if lower.clicked() {
                *self.0 -= 1;
                lower.mark_changed();
                lower
            } else {
                if raise.clicked() {
                    *self.0 += 1;
                    raise.mark_changed();
                }
                raise
            }
        })
    }
}

impl Dialogs {
    fn actions(&self) -> [MenuItem<Action>; 3] {
        [
            MenuItem::new("Copy name", Action::CopyName).key(&self.name),
            MenuItem::new("Copy setup", Action::CopySetup).key(self.step),
            MenuItem::new("Reset channels", Action::ResetChannels).enabled(self.step != 3),
        ]
    }

    pub fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.panel(surface(ui), |ui| {
            let actions = ui.row(|ui| {
                section(ui, "Workspace");
                ui.spacer();
                ui.menu_button("Actions", self.actions())
            });
            ui.caption("Name");
            let name = ui.label(&self.name);
            let context = ui.context_menu(&name, self.actions());
            match actions.or(context) {
                Some(Action::CopyName) => ui.copy_text(&self.name),
                Some(Action::CopySetup) => {
                    ui.copy_text(format!("{} · {} channels", self.name, self.step))
                }
                Some(Action::ResetChannels) => self.step = 3,
                None => {}
            }
            ui.panel(Panel::row(), |ui| {
                let rename = ui.primary_button("Rename workspace");
                ui.tooltip(&rename, "Open the name editor");
                if rename.clicked() {
                    self.draft = Some(TextBuffer::new(&self.name));
                }
            });
            ui.separator();
            ui.label("Active channels");
            let channels = [1, 2, 4, 6, 8, 12];
            let mut preset = channels
                .iter()
                .position(|n| *n == self.step)
                .unwrap_or(usize::MAX);
            let options = [
                "Mono",
                "Stereo",
                "Quad",
                "5.1 surround",
                "7.1 surround",
                "7.1.4 surround",
            ];
            if ui
                .add(ComboBox::new("Channel preset", &mut preset, options).placeholder("Custom"))
                .changed()
            {
                self.step = channels[preset];
            }
            ui.add(Counter(&mut self.step));
            ui.progress(f32::from(self.step) / 12.0);
            ui.caption("Tab stays inside the dialog. Escape returns focus to Rename.");
        });
        if let Some(name) = self.draft.as_mut() {
            let dismissed = ui.modal("rename", 420.0, |ui| {
                section(ui, "Rename workspace");
                ui.caption("Workspace name");
                let editor = ui.add(
                    TextEdit::new(name)
                        .named("Workspace name")
                        .placeholder("Enter a name"),
                );
                let trimmed = name.text().trim();
                let valid = !trimmed.is_empty() && trimmed.chars().count() <= 48;
                if !valid {
                    ui.caption("Use between 1 and 48 characters.");
                }
                ui.panel(Panel::row().justify(Justify::End).gap(8.0), |ui| {
                    let cancel = ui.button("Cancel").clicked();
                    let save = ui
                        .add_enabled(valid, Button::new("Save").primary())
                        .clicked();
                    if ui.escape_pressed() || cancel {
                        return true;
                    }
                    if valid && (save || editor.submitted()) {
                        self.name = trimmed.to_owned();
                        return true;
                    }
                    false
                })
            });
            if dismissed {
                self.draft = None;
                ui.request_repaint();
            }
        }
    }
}
