//! Single and multiline editors can share ordinary application state.
use crate::demo::{section, surface};
use zest::prelude::*;

pub struct Document {
    title: TextBuffer,
    draft: TextBuffer,
    expanded: bool,
    copied: bool,
}

impl Default for Document {
    fn default() -> Self {
        Self {
            title: TextBuffer::new("Notes from the studio"),
            draft: TextBuffer::new(
                "A small sketch starts with a single line.\n\n\
                 Попробуйте выделить слово двойным щелчком.\n\n\
                 مرحبا بالعالم\n\nEdit this note in your own language.",
            ),
            expanded: false,
            copied: false,
        }
    }
}

impl Document {
    pub fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.panel(surface(ui), |ui| {
            section(ui, "Draft editor");
            ui.column(|ui| {
                ui.caption("Title");
                let title = ui.add(
                    TextEdit::new(&mut self.title)
                        .named("Title")
                        .placeholder("Untitled note"),
                );
                ui.caption("Note");
                let note = ui.add(
                    TextEdit::new(&mut self.draft)
                        .named("Note")
                        .placeholder("Start typing…")
                        .multiline(208.0),
                );
                if title.submitted() {
                    ui.request_focus(&note.id);
                }
                if title.changed() || note.changed() {
                    self.copied = false;
                }
            });
            ui.caption(format!(
                "{} words    /    {} characters selected",
                self.draft.text().split_whitespace().count(),
                self.draft.selected_text().chars().count()
            ));
            ui.panel(Panel::row().gap(8.0).wrap(), |ui| {
                let editable = self.draft.preedit().is_none();
                let history = self.draft.history_stats();
                if ui
                    .add_enabled(editable && history.undo_edits > 0, Button::new("Undo"))
                    .clicked()
                {
                    let _ = self.draft.undo();
                    self.copied = false;
                }
                if ui
                    .add_enabled(editable && history.redo_edits > 0, Button::new("Redo"))
                    .clicked()
                {
                    let _ = self.draft.redo();
                    self.copied = false;
                }
                ui.spacer();
                if ui
                    .primary_button(if self.copied { "Copied" } else { "Copy note" })
                    .clicked()
                {
                    ui.copy_text(format!("{}\n\n{}", self.title.text(), self.draft.text()));
                    self.copied = true;
                }
            });
            ui.separator();
            ui.collapsing(&mut self.expanded, "Editing shortcuts", |ui| {
                ui.caption(
                    "Double-click a word, triple-click a line, or hold Shift to extend \
                            a selection. Use Ctrl or Command with A, C, V, X and Z to select \
                            all, copy, paste, cut and undo.",
                );
            });
        });
    }
}
