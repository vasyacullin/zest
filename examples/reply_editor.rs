//! Run with `cargo run --example reply_editor --features desktop`.
//! Load the template, type over the selected name, then undo and redo.
use zest::{desktop::Result, prelude::*, text::Selection};

const TEMPLATE: &str = "Hi Kai,\n\nYour workspace is ready. Open the invitation in your inbox to join the project.\n\nThanks,\nThe support team";
const SUBJECT_LIMIT: usize = 120;
const MESSAGE_LIMIT: usize = 8_192;

struct Reply {
    subject: TextBuffer,
    message: TextBuffer,
    notice: Option<&'static str>,
}

impl Reply {
    fn new() -> Self {
        Self {
            subject: TextBuffer::new("Your workspace is ready"),
            message: TextBuffer::new(""),
            notice: None,
        }
    }

    fn message_toolbar(&mut self, ui: &mut Ui<'_>, compact: bool) -> bool {
        let history = self.message.history_stats();
        let toolbar = if compact {
            Panel::column()
        } else {
            Panel::row()
                .align(Align::Center)
                .justify(Justify::SpaceBetween)
        };
        ui.panel(toolbar.gap(8.), |ui| {
            ui.label("Message");
            ui.panel(Panel::row().wrap().gap(6.), |ui| {
                let template = ui.button("Use template");
                let undo = ui.enabled(history.undo_edits > 0, |ui| ui.button("Undo"));
                let redo = ui.enabled(history.redo_edits > 0, |ui| ui.button("Redo"));
                let edit = if template.clicked() {
                    // Native field updates use the same atomic replacement.
                    let name = Selection::new("Hi Kai".len(), "Hi ".len());
                    self.message.replace_all(TEMPLATE, name)
                } else if undo.clicked() {
                    self.message.undo()
                } else if redo.clicked() {
                    self.message.redo()
                } else {
                    return false;
                };
                let focus = edit.is_ok();
                self.notice = edit.err().map(|_| "Finish composing text first");
                ui.request_repaint();
                focus
            })
        })
    }

    fn ui(&mut self, ui: &mut Ui<'_>) {
        let compact = ui.viewport().width < 500.;
        let colors = ui.theme().colors;
        let page = Panel::column()
            .width(0.)
            .grow()
            .max_width(620.)
            .margin_xy(if compact { 12. } else { 32. }, 28.)
            .gap(18.);
        ui.panel(page, |ui| {
            ui.panel(
                Panel::row()
                    .align(Align::Center)
                    .justify(Justify::SpaceBetween)
                    .wrap()
                    .gap(8.),
                |ui| {
                    ui.heading("Reply editor");
                    if ui
                        .enabled(!self.message.text().is_empty(), |ui| {
                            ui.primary_button("Copy reply")
                        })
                        .clicked()
                    {
                        ui.copy_text(format!(
                            "{}\n\n{}",
                            self.subject.text(),
                            self.message.text()
                        ));
                        self.notice = Some("Copied subject and message");
                    }
                },
            );
            let form = Panel::column()
                .padding(if compact { 16. } else { 24. })
                .gap(20.)
                .background(colors.surface)
                .border(1., colors.border)
                .radius(12.);
            ui.panel(form, |ui| {
                ui.panel(Panel::column().gap(8.), |ui| {
                    ui.label("Subject");
                    let subject = ui.add(
                        TextEdit::new(&mut self.subject)
                            .named("Reply subject")
                            .placeholder("Subject")
                            .byte_limit(SUBJECT_LIMIT),
                    );
                    if subject.input_rejected() {
                        self.notice = Some("Check the subject and its 120-byte limit");
                    } else if subject.changed() {
                        self.notice = None;
                    }
                });

                ui.panel(Panel::column().gap(8.), |ui| {
                    let focus = self.message_toolbar(ui, compact);
                    let height = ((ui.viewport().height as f32 - 320.) * 0.8).clamp(140., 320.);
                    let message = ui.add(
                        TextEdit::new(&mut self.message)
                            .named("Reply message")
                            .placeholder("Write a reply or use the template.")
                            .multiline(height)
                            .byte_limit(MESSAGE_LIMIT),
                    );
                    if focus {
                        ui.request_focus(&message.id);
                    }
                    if message.input_rejected() {
                        self.notice = Some("Check the message and its 8192-byte limit");
                    } else if message.changed() {
                        self.notice = None;
                    }
                    ui.caption(format!(
                        "{} / {MESSAGE_LIMIT} bytes",
                        self.message.text().len()
                    ));
                });
            });
            ui.caption(
                self.notice
                    .unwrap_or("Use the template, then type a name over the selection."),
            );
        });
    }
}

fn context() -> Context {
    let mut context = Context::new();
    context.root = Panel::row()
        .fill()
        .align(Align::Start)
        .justify(Justify::Center)
        .scroll();
    context
}

fn main() -> Result {
    let mut reply = Reply::new();
    let mut options = WindowOptions::new("Reply editor");
    options.size = Size::new(720., 620.);
    run_with(options, context(), move |ui| reply.ui(ui))
}

#[cfg(test)]
mod tests {
    use super::*;
    use zest::widgets::testing::{Harness, Query};

    #[test]
    fn template_selection_is_editable_and_survives_history_and_resize() -> Result {
        let mut app = Harness::new(
            context(),
            FrameInput::new(720., 620.),
            Reply::new(),
            Reply::ui,
        )?;
        app.find_visible(Query::new().named("Use template"))?
            .click()?;
        assert_eq!(app.state.message.selected_text(), "Kai");
        assert!(app.frame().wants_text_input);
        app.send([Event::Text("Мира".into())])?;
        assert!(app.state.message.text().starts_with("Hi Мира,"));
        app.find_visible(Query::new().named("Undo"))?.click()?;
        assert_eq!(app.state.message.selected_text(), "Kai");
        app.find_visible(Query::new().named("Undo"))?.click()?;
        assert_eq!(app.state.message.text(), "");
        app.resize(Size::new(360., 800.), ScaleFactor::new(1.25)?)?;
        app.find_visible(Query::new().named("Redo"))?.click()?;
        assert_eq!(app.state.message.selected_text(), "Kai");
        app.find_visible(Query::new().named("Reply subject"))?
            .replace_text("Ready\u{2028}today")?;
        app.find_visible(Query::new().named("Copy reply"))?
            .click()?;
        assert_eq!(
            app.clipboard(),
            Some(format!("Ready today\n\n{TEMPLATE}").as_str())
        );
        Ok(())
    }
}
