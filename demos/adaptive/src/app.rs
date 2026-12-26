use crate::{
    art::{self, Art},
    editor::{Draft, Intent},
    journal::{self, Entry},
};
use std::{rc::Rc, time::Duration};
use zest::prelude::*;

/// Build a full-width journal context with touch-sized controls and a light palette.
pub fn context() -> Context {
    let mut ctx = Context::new();
    let c = Color::rgb;
    let t = &mut ctx.theme;
    t.colors.background = c(0xf4f4ec);
    t.colors.surface = c(0xfffef9);
    t.colors.raised = c(0xe8ece4);
    t.colors.border = c(0xd4dcd2);
    t.colors.text = c(0x16362f);
    t.colors.muted = c(0x556961);
    t.colors.selection = c(0xdceadf);
    t.colors.accent = c(0x185846);
    t.colors.focus = c(0x08775a);
    t.colors.control = c(0x81968b);
    t.control_height = 48.;
    t.radius = 12.;
    t.body = Font::new(15., 490);
    t.caption = Font::new(13.5, 500);
    t.heading = Font::new(24., 750);
    ctx.root = Panel::row().align(Align::Stretch).fill();
    ctx
}

// The draft and the list retain their own state when a pane disappears.
#[derive(Default)]
struct Browser {
    query: TextBuffer,
    query_rejected: bool,
    favorites: bool,
    anchor: Option<ListAnchor<usize>>,
    remount: bool,
    reveal: bool,
    focus_search: bool,
    focus_row: bool,
}

/// State shared by the journal's list, entry details and draft editor.
pub struct Journal {
    art: Rc<Art>,
    entries: Vec<Entry>,
    order: Vec<usize>,
    selected: usize,
    /// Show the selected entry on narrow screens when no draft is open.
    pub detail: bool,
    browser: Browser,
    draft: Option<Draft>,
    copied_until: Duration,
}

impl Journal {
    /// Load the sample entries and shared artwork, returning any paint error.
    pub fn new() -> Result<Self, PaintError> {
        let entries = journal::samples();
        Ok(Self {
            art: Art::new()?,
            order: (0..entries.len()).collect(),
            entries,
            selected: 0,
            detail: false,
            browser: Browser::default(),
            draft: None,
            copied_until: Duration::ZERO,
        })
    }

    /// Start a fresh draft of the selected entry, replacing any unsaved draft.
    pub fn edit_selected(&mut self) {
        self.draft = Some(Draft::edit(&self.entries[self.selected]));
    }

    fn start_new(&mut self) {
        self.draft = Some(Draft::new());
    }

    fn save(&mut self) {
        let draft = self.draft.take().unwrap();
        if draft.is_new() {
            self.selected = self.entries.len();
            self.order.insert(0, self.selected);
            self.entries.push(draft.entry());
            self.browser = Browser::default();
        } else {
            self.entries[self.selected] = draft.entry();
        }
        self.browser.reveal = true;
        self.copied_until = Duration::ZERO;
        self.detail = true;
    }

    /// Declare the current view. At 780 logical pixels the list and detail panes fit side by side.
    pub fn ui(&mut self, ui: &mut Ui<'_>) {
        let wide = ui.viewport().width >= 780.;
        let column = (ui.viewport().width as f32 * 0.32).clamp(330., 390.);
        if self.draft.is_none() {
            if cfg!(target_os = "android") && ui.escape_pressed() && (wide || !self.detail) {
                ui.minimize();
            }
            if ui.take_shortcut(Shortcut::command('N')) {
                self.start_new();
            } else if ui.take_shortcut(Shortcut::command('F')) {
                self.browser.focus_search = true;
                self.detail = false;
            }
        }
        let show_list = wide || (!self.detail && self.draft.is_none());
        let show_detail = wide || !show_list;
        if show_list {
            let panel = if wide {
                Panel::column().width(column)
            } else {
                Panel::column().width(0.).grow()
            };
            ui.panel_with(
                "browser",
                panel.scroll().background(ui.theme().colors.background),
                |ui, _| {
                    ui.enabled(self.draft.is_none(), |ui| self.list(ui, wide));
                },
            );
            if wide {
                ui.panel(
                    Panel::column()
                        .width(1.)
                        .background(ui.theme().colors.border),
                    |_| {},
                );
            }
        } else {
            self.browser.remount = true;
        }
        if show_detail {
            let width = if wide {
                ui.viewport().width as f32 - column - 1.
            } else {
                ui.viewport().width as f32
            };
            let inset = (width * 0.063).clamp(16., 64.);
            // Read the live palette after the host has applied system appearance.
            let page = Panel::column()
                .width(0.)
                .grow()
                .scroll()
                .background(ui.theme().colors.surface);
            ui.panel_with("page", page, |ui, _| {
                if let Some(draft) = &mut self.draft {
                    match draft.ui(ui, inset, &self.art) {
                        Intent::Keep => return,
                        Intent::Save => self.save(),
                        Intent::Cancel => self.draft = None,
                    }
                    ui.request_repaint();
                } else {
                    self.page(ui, wide, width, inset);
                }
            });
        }
    }

    fn list(&mut self, ui: &mut Ui<'_>, wide: bool) {
        let height = ui.viewport().height as f32;
        let bar = if height >= 470. { 72. } else { 0. };
        let cover = if !wide && height >= 650. {
            (height * 0.18).min(176.)
        } else {
            0.
        };
        let show_error = self.browser.query_rejected;
        let theme = ui.theme();
        let filters = theme.control_height * 2.
            + 28.
            + if show_error {
                (theme.caption.size * 1.4 + 8.).max(26.)
            } else {
                0.
            };
        let top = bar + cover + filters;
        let footer = theme.control_height.max(52.) + 24.;
        if bar > 0. {
            ui.panel(
                Panel::row().height(bar).padding_xy(20., 0.).gap(12.),
                |ui| {
                    art::brand(ui);
                    ui.add(
                        Label::new("Полевой дневник")
                            .heading()
                            .font(Font::new(22., 760))
                            .single_line(),
                    );
                },
            );
        }
        if cover > 0. {
            self.art.cover(ui, 0, cover);
        }
        let b = &mut self.browser;
        let c = ui.theme().colors;
        let favorites = self.entries.iter().filter(|e| e.favorite).count();
        let mut reset = false;
        ui.panel(
            Panel::column().height(filters).padding_xy(16., 10.).gap(8.),
            |ui| {
                let search = ui.add(
                    TextEdit::new(&mut b.query)
                        .named("Поиск")
                        .placeholder("Поиск по записям")
                        .byte_limit(256),
                );
                if std::mem::take(&mut b.focus_search) {
                    ui.request_focus(&search.id);
                }
                reset = search.changed();
                if search.input_rejected() {
                    b.query_rejected = true;
                } else if reset || !search.has_focus() {
                    b.query_rejected = false;
                }
                if b.query_rejected != show_error {
                    ui.request_repaint();
                }
                if show_error {
                    ui.add(
                        Label::new("Слишком длинный запрос")
                            .font(ui.theme().caption)
                            .color(c.danger)
                            .ellipsize(),
                    );
                }
                ui.panel(Panel::row().gap(2.), |ui| {
                    // Keep both counts legible with the system text scale.
                    let separator = if theme.body.size > 16. {
                        " · "
                    } else {
                        "  ·  "
                    };
                    for (flag, label) in [
                        (false, format!("Все{separator}{}", self.entries.len())),
                        (true, format!("Избранное{separator}{favorites}")),
                    ] {
                        let label = if flag && theme.body.size > 20. {
                            "Избранное".to_owned()
                        } else {
                            label
                        };
                        let tab = ui.add_keyed(
                            flag,
                            Button::new(label)
                                .named(if flag {
                                    "Избранное"
                                } else {
                                    "Все записи"
                                })
                                .selected(b.favorites == flag)
                                .padding(4.)
                                .align(Align::Center)
                                .width(0.)
                                .grow(),
                        );
                        if tab.clicked() && flag != b.favorites {
                            b.favorites = flag;
                            reset = true;
                        }
                    }
                });
            },
        );
        let query = b.query.text().trim().to_lowercase();
        let ids: Vec<_> = self
            .order
            .iter()
            .copied()
            .filter(|&i| {
                let e = &self.entries[i];
                (!b.favorites || e.favorite) && e.matches(&query)
            })
            .collect();
        // When the landscape keyboard occupies most of the screen, allow
        // the whole column to scroll instead of collapsing the list to 1 px.
        let room = (height - top - footer).max(78.);
        let mut clicked = None;
        if ids.is_empty() {
            ui.panel(
                Panel::column()
                    .height(room)
                    .scroll()
                    .padding_xy(18., 4.)
                    .gap(8.),
                |ui| {
                    ui.label(if query.is_empty() {
                        "Нет избранных записей"
                    } else {
                        "Записей не найдено"
                    });
                    if ui.button("Сбросить фильтры").clicked() {
                        *b = Browser::default();
                    }
                },
            );
        } else {
            let mut rows = ListLayout::fixed(ids.len(), 78.).unwrap();
            if reset {
                rows.scroll_to(0);
            } else if b.reveal {
                if let Some(i) = ids.iter().position(|id| *id == self.selected) {
                    rows.reveal(i);
                }
            } else if b.remount
                && let Some(anchor) = &b.anchor
            {
                rows.restore(anchor, |key| ids.iter().position(|id| id == key));
            }
            let range = ui.panel(Panel::column().padding_xy(10., 0.), |ui| {
                rows.show(
                    ui,
                    "entries",
                    room,
                    |i| ids[i],
                    |ui, i| {
                        let id = ids[i];
                        let e = &self.entries[id];
                        let active = id == self.selected;
                        let color = if active && wide {
                            c.selection
                        } else {
                            Color::TRANSPARENT
                        };
                        let props = SemanticProperties::default()
                            .named(&e.title)
                            .described(&e.place)
                            .test_id(format!("entry-{id}"))
                            .value(SemanticValue::Selected(active && wide));
                        let (row, _) = ui.region(
                            "record",
                            Panel::row()
                                .height(74.)
                                .padding_xy(10., 0.)
                                .gap(12.)
                                .background(color)
                                .radius(14.),
                            SemanticRole::Row,
                            props,
                            |ui, _| {
                                art::thumb(ui, e.cover);
                                ui.panel(Panel::column().width(0.).grow().gap(4.), |ui| {
                                    ui.add(
                                        Label::new(&e.title)
                                            .font(Font::new(15.5, 680))
                                            .ellipsize()
                                            .named(""),
                                    );
                                    ui.add(
                                        Label::new(if e.place.is_empty() {
                                            e.date
                                        } else {
                                            &e.place
                                        })
                                        .font(ui.theme().caption)
                                        .color(c.muted)
                                        .ellipsize()
                                        .named(""),
                                    );
                                });
                                if e.favorite {
                                    art::icon(ui, 16., move |p, r| art::bookmark(p, r, c.text));
                                }
                            },
                        );
                        if active && b.focus_row {
                            ui.request_focus(&row.id);
                        }
                        if row.clicked() {
                            clicked = Some(id);
                        }
                    },
                )
            });
            b.anchor = rows.anchor(range.offset, |i| ids[i]);
        }
        b.remount = false;
        b.reveal = false;
        b.focus_row = false;
        if let Some(id) = clicked {
            self.selected = id;
            self.detail = true;
            self.copied_until = Duration::ZERO;
        }
        ui.panel(Panel::column().height(footer).padding_xy(16., 12.), |ui| {
            if ui
                .add(
                    Button::new("Новая запись")
                        .icon(art::plus)
                        .primary()
                        .height(footer - 24.)
                        .align(Align::Center),
                )
                .clicked()
            {
                self.start_new();
            }
        });
    }

    fn page(&mut self, ui: &mut Ui<'_>, wide: bool, width: f32, inset: f32) {
        let c = ui.theme().colors;
        let entry = &mut self.entries[self.selected];
        let mut back = false;
        ui.panel(
            Panel::row()
                .height(68.)
                .padding_xy(if wide { inset } else { 6. }, 0.),
            |ui| {
                if wide {
                    ui.add(
                        Label::new(entry.date)
                            .font(Font::new(15., 610))
                            .color(c.muted)
                            .single_line(),
                    );
                } else {
                    back = ui
                        .add(
                            Button::new("Назад")
                                .icon(art::back)
                                .style(ButtonStyle::Quiet),
                        )
                        .clicked()
                        || ui.escape_pressed();
                }
                ui.spacer();
                let (name, icon): (&str, zest::widgets::Icon) = if entry.favorite {
                    ("В избранном", art::bookmark)
                } else {
                    ("В избранное", art::outline)
                };
                if ui
                    .add(
                        Button::new(name)
                            .icon(icon)
                            .style(ButtonStyle::Quiet)
                            .test_id("favorite"),
                    )
                    .clicked()
                {
                    entry.favorite = !entry.favorite;
                }
            },
        );
        if back {
            self.detail = false;
            self.browser.focus_row = true;
            ui.request_repaint();
        }
        let article = if ui.viewport().height < 220. {
            // Scroll the header, note and actions together on a short viewport.
            Panel::column()
        } else {
            Panel::column().height(0.).grow().scroll()
        };
        ui.panel_with(format!("note-{}", self.selected), article, |ui, _| {
            let short = ui.viewport().height < 460.;
            if !short {
                let height = (width * 0.41)
                    .clamp(160., (ui.viewport().height as f32 * 0.38).clamp(160., 370.));
                self.art.cover(ui, entry.cover, height);
            }
            ui.panel(
                Panel::column()
                    .padding_xy(
                        inset,
                        if short {
                            6.
                        } else if width >= 540. {
                            28.
                        } else {
                            21.
                        },
                    )
                    .gap(9.),
                |ui| {
                    if !wide {
                        ui.caption(entry.date);
                    }
                    ui.add(Label::new(&entry.title).heading().font(Font::new(
                        if short {
                            26.
                        } else {
                            (width * 0.06).clamp(28., 40.)
                        },
                        780,
                    )));
                    if !entry.place.is_empty() {
                        ui.panel(Panel::row().gap(6.), |ui| {
                            art::marker(ui);
                            ui.add(
                                Label::new(&entry.place)
                                    .font(Font::new(15., 610))
                                    .color(c.accent)
                                    .grow(),
                            );
                        });
                    }
                    if !entry.note.is_empty() {
                        ui.panel(
                            Panel::column().edges(Edges {
                                top: 12.,
                                ..Default::default()
                            }),
                            |ui| {
                                ui.add(
                                    Label::new(&entry.note)
                                        .font(Font::new(if width >= 540. { 18. } else { 16. }, 440))
                                        .color(c.text),
                                );
                            },
                        );
                    }
                },
            );
        });
        ui.separator();
        let remaining = self.copied_until.saturating_sub(ui.time());
        if !remaining.is_zero() {
            ui.request_repaint_after(remaining);
        }
        let mut edit = false;
        ui.panel(
            Panel::row()
                .height(75.)
                .padding_xy(if width > 540. { inset } else { 12. }, 0.)
                .gap(4.),
            |ui| {
                let text = if remaining.is_zero() {
                    "Копировать"
                } else {
                    "Скопировано"
                };
                if ui
                    .add(
                        Button::new(text)
                            .icon(art::copy)
                            .style(ButtonStyle::Quiet)
                            .named("Копировать"),
                    )
                    .clicked()
                {
                    ui.copy_text(entry.export());
                    self.copied_until = ui.time() + Duration::from_millis(1500);
                }
                ui.spacer();
                edit = ui
                    .add(Button::new("Изменить").icon(art::pencil).primary())
                    .clicked();
            },
        );
        if edit {
            self.edit_selected();
        }
    }
}
