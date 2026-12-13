use crate::{
    art::{self, Art},
    journal::{COVERS, Entry},
};
use std::rc::Rc;
use zest::prelude::*;

pub enum Intent {
    Keep,
    Save,
    Cancel,
}

pub struct Draft {
    original: Option<Entry>,
    title: TextBuffer,
    place: TextBuffer,
    note: TextBuffer,
    cover: usize,
    favorite: bool,
    first: bool,
    rejected: bool,
    confirm: bool,
}

impl Draft {
    pub fn new() -> Self {
        Self {
            original: None,
            ..Self::edit(&Entry::default())
        }
    }

    pub fn edit(e: &Entry) -> Self {
        Self {
            original: Some(e.clone()),
            title: TextBuffer::new(&e.title),
            place: TextBuffer::new(&e.place),
            note: TextBuffer::new(&e.note),
            cover: e.cover,
            favorite: e.favorite,
            first: true,
            rejected: false,
            confirm: false,
        }
    }

    pub fn is_new(&self) -> bool {
        self.original.is_none()
    }

    pub fn entry(&self) -> Entry {
        Entry {
            title: self.title.text().trim().into(),
            place: self.place.text().trim().into(),
            note: self.note.text().trim().into(),
            date: self.original.as_ref().map_or("Сегодня", |e| e.date),
            cover: self.cover,
            favorite: self.favorite,
        }
    }

    pub fn ui(&mut self, ui: &mut Ui<'_>, inset: f32, art: &Rc<Art>) -> Intent {
        let mut cancel = false;
        let mut save = false;
        let c = ui.theme().colors;
        ui.panel(
            Panel::column()
                .height(0.)
                .grow()
                .scroll()
                .padding_xy(inset, 20.)
                .gap(14.),
            |ui| {
                ui.heading(if self.is_new() {
                    "Новая запись"
                } else {
                    "Изменить запись"
                });
                ui.panel(Panel::column().gap(6.), |ui| {
                    ui.label("Название");
                    let title = ui.add(
                        TextEdit::new(&mut self.title)
                            .named("Название")
                            .placeholder("Как запомнился день?")
                            .byte_limit(160),
                    );
                    self.check(&title);
                    if std::mem::take(&mut self.first) {
                        ui.request_focus(&title.id);
                    }
                    if self.title.text().trim().is_empty() {
                        ui.caption("Для сохранения укажите название");
                    }
                });
                ui.panel(Panel::column().gap(6.), |ui| {
                    ui.label("Место");
                    let place = ui.add(
                        TextEdit::new(&mut self.place)
                            .named("Место")
                            .placeholder("Где вы были?")
                            .byte_limit(180),
                    );
                    self.check(&place);
                });
                ui.panel(Panel::column().gap(6.), |ui| {
                    ui.label("Обложка");
                    ui.panel(Panel::row().gap(10.), |ui| {
                        art::thumb(ui, self.cover);
                        ui.panel(Panel::column().width(0.).grow(), |ui| {
                            ui.combo_box("Обложка", &mut self.cover, COVERS);
                        });
                    });
                });
                ui.panel(Panel::column().gap(6.), |ui| {
                    ui.label("Заметка");
                    let note = ui.add(
                        TextEdit::new(&mut self.note)
                            .named("Заметка")
                            .placeholder("Что удалось заметить?")
                            .multiline((ui.viewport().height as f32 - 566.).clamp(142., 280.))
                            .byte_limit(16 * 1024),
                    );
                    self.check(&note);
                });
                ui.switch(&mut self.favorite, "В избранном");
                if self.rejected {
                    ui.add(
                        Label::new("Текст слишком длинный. Вставьте меньше текста.")
                            .color(c.danger),
                    );
                }
                if ui.viewport().height > 1024. {
                    art.cover(ui, self.cover, 158.);
                }
            },
        );
        ui.separator();
        ui.panel(Panel::row().height(75.).padding_xy(inset, 0.), |ui| {
            cancel = ui
                .add(Button::new("Отмена").style(ButtonStyle::Quiet))
                .clicked()
                || ui.escape_pressed();
            ui.spacer();
            let valid = !self.title.text().trim().is_empty();
            let clicked = ui
                .add_enabled(valid, Button::new("Сохранить").primary())
                .clicked();
            save = valid && (clicked || ui.take_shortcut(Shortcut::command('S')));
        });
        if self.confirm {
            return ui.modal("discard", 388., |ui| {
                ui.heading("Отменить изменения?");
                ui.label("Всё, что вы изменили в этой записи, будет потеряно.");
                if ui.primary_button("Продолжить правку").clicked() || ui.escape_pressed()
                {
                    self.confirm = false;
                    ui.request_repaint();
                } else if ui
                    .add(Button::new("Не сохранять").style(ButtonStyle::Danger))
                    .clicked()
                {
                    return Intent::Cancel;
                }
                Intent::Keep
            });
        }
        if save {
            return Intent::Save;
        }
        if cancel {
            if self.entry() == self.original.clone().unwrap_or_default() {
                return Intent::Cancel;
            }
            self.confirm = true;
            ui.request_repaint();
        }
        Intent::Keep
    }

    fn check(&mut self, r: &Response) {
        if r.changed() || r.input_rejected() {
            self.rejected = r.input_rejected();
        }
    }
}
