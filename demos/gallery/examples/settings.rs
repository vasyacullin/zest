//! macOS-style controls and a live, in-memory preferences window.
#![cfg_attr(
    all(windows, feature = "windows-gui", not(test)),
    windows_subsystem = "windows"
)]
#[path = "settings/art.rs"]
mod art;
#[cfg(test)]
#[path = "settings/tests.rs"]
mod tests;

use std::time::Duration;
use zest::prelude::*;
use zest_demo::{Options, Result};

const PAGES: [(&str, &str); 5] = [
    (
        "Оформление",
        "тема светлая тёмная авто цвет акцента размер элементов",
    ),
    ("Боковая панель", "значки версия разделы навигация"),
    ("Текст и ввод", "шрифт размер заметка редактор"),
    (
        "Универсальный доступ",
        "доступность контраст движение анимация",
    ),
    ("О Zest", "версия библиотека"),
];
const ACCENTS: [(&str, u32); 9] = [
    ("Системный", 0),
    ("Синий", 0x0069da),
    ("Фиолетовый", 0x9143c5),
    ("Розовый", 0xe42a79),
    ("Красный", 0xe33232),
    ("Оранжевый", 0xff8500),
    ("Жёлтый", 0xffc100),
    ("Зелёный", 0x28b64b),
    ("Графитовый", 0x85858d),
];
const AUTO: usize = 2;
const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Copy, PartialEq)]
struct Preferences {
    appearance: usize,
    accent: usize,
    size: usize,
    font: f32,
    icons: bool,
    version: bool,
    spacing: usize,
    reduce_motion: bool,
    contrast: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            appearance: AUTO,
            accent: 0,
            size: 1,
            font: 13.,
            icons: true,
            version: true,
            spacing: 1,
            reduce_motion: false,
            contrast: false,
        }
    }
}

impl Preferences {
    fn theme(&self, system: Theme) -> Theme {
        let mut t = system;
        let dark = self.appearance == 1;
        if self.appearance != AUTO && system.is_dark() != dark {
            t.colors = Theme::macos(dark).with_accent(system.colors.accent).colors;
        }
        if self.accent != 0 {
            t = t.with_accent(Color::rgb(ACCENTS[self.accent].1));
        }
        if self.contrast || system.colors.muted == system.colors.text {
            t.colors.border = t.colors.text.mix(t.colors.surface, 0.4);
            t.colors.muted = t.colors.text;
            t.colors.control = t.colors.border;
        }
        if self.reduce_motion {
            t.transition = Duration::ZERO;
        }
        let delta = self.font - 13.;
        t.body.size += delta;
        t.caption.size += delta * 0.6;
        t.control_height = [24., 28., 32.][self.size] + delta.max(0.);
        t
    }
}

#[derive(Clone, Copy)]
enum Dialog {
    Preview,
    Reset,
}

struct Settings {
    prefs: Preferences,
    page: usize,
    search: TextBuffer,
    note: TextBuffer,
    dialog: Option<Dialog>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            prefs: Preferences::default(),
            page: 0,
            search: TextBuffer::new(""),
            note: TextBuffer::new("Встреча в пятницу в 10:00"),
            dialog: None,
        }
    }
}

fn context() -> Context {
    let mut ctx = Context::new();
    ctx.theme = Theme::macos(false);
    ctx.root = Panel::row().fill().align(Align::Stretch);
    ctx
}

#[track_caller]
fn group(ui: &mut Ui<'_>, body: impl FnOnce(&mut Ui<'_>)) {
    let c = ui.theme().colors;
    ui.panel(
        Panel::column()
            .padding_xy(15., 11.)
            .gap(10.)
            .radius(10.)
            .background(c.surface)
            .border(0.8, c.border),
        body,
    );
}

#[track_caller]
fn setting(ui: &mut Ui<'_>, title: &str, body: impl FnOnce(&mut Ui<'_>)) {
    ui.panel(Panel::row().gap(8.), |ui| {
        ui.add(Label::new(title).grow());
        body(ui);
    });
}

impl Settings {
    fn search_field(&mut self, ui: &mut Ui<'_>) -> Response {
        ui.panel(Panel::row().gap(2.), |ui| {
            let composing = self.search.preedit_range().is_some();
            let search = ui.add(
                TextEdit::search(&mut self.search)
                    .named("Поиск настроек")
                    .placeholder("Поиск")
                    .grow(),
            );
            let clear = !self.search.text().is_empty()
                && ui
                    .add(
                        Button::new("")
                            .icon(art::clear)
                            .named("Очистить поиск")
                            .style(ButtonStyle::Quiet),
                    )
                    .clicked();
            if clear
                || (search.has_focus()
                    && ui.escape_pressed()
                    && !composing
                    && self.dialog.is_none())
            {
                self.search = TextBuffer::new("");
                ui.request_focus(&search.id);
                ui.request_repaint();
            }
            if ui.take_shortcut(Shortcut::command('f')) {
                ui.request_focus(&search.id);
            }
            search
        })
    }

    fn sidebar(&mut self, ui: &mut Ui<'_>) {
        let c = ui.theme().colors;
        let side = Panel::column()
            .width(214. + (ui.theme().body.size - 13.).max(0.) * 9.)
            .padding_xy(12., 16.)
            .gap(14.)
            .background(c.background.mix(c.text, 0.05))
            .scroll();
        ui.panel(side, |ui| {
            ui.panel(Panel::row().gap(10.).padding_xy(6., 0.), |ui| {
                art::logo(ui, 38.);
                ui.panel(Panel::column().gap(1.), |ui| {
                    ui.add(Label::new("Zest").font(Font::new(17., 650)));
                    if self.prefs.version {
                        ui.caption(format!("Версия {VERSION}"));
                    }
                });
            });
            let search = self.search_field(ui);
            let query = self.search.text().trim().to_lowercase().replace('ё', "е");
            let mut targets = Vec::with_capacity(PAGES.len());
            let mut selected = (search.submitted() || search.key_pressed(Key::Down)).then_some(0);
            ui.panel(
                Panel::column().gap([0., 3., 6.][self.prefs.spacing]),
                |ui| {
                    for (i, (name, keywords)) in PAGES.iter().enumerate() {
                        let shortcut =
                            ui.take_shortcut(Shortcut::command((b'1' + i as u8) as char));
                        if !query.is_empty()
                            && !format!("{name} {keywords}")
                                .to_lowercase()
                                .replace('ё', "е")
                                .contains(&query)
                            && !shortcut
                        {
                            continue;
                        }
                        let mut button = Button::new(*name).selected(i == self.page).height(33.);
                        if self.prefs.icons {
                            button = button.icon(art::ICONS[i]);
                        }
                        let item = ui.add_keyed(i, button);
                        let row = targets.len();
                        if item.clicked() || shortcut {
                            selected = Some(row);
                        } else if item.key_pressed(Key::Up) {
                            selected = row.checked_sub(1);
                        } else if item.key_pressed(Key::Down) {
                            selected = Some(row + 1);
                        }
                        targets.push((i, item.id));
                    }
                    if targets.is_empty() {
                        ui.caption("Ничего не найдено");
                    }
                },
            );
            if let Some((page, id)) = selected.and_then(|row| targets.get(row)) {
                self.page = *page;
                self.search = TextBuffer::new("");
                ui.request_focus(id);
                ui.request_repaint();
            }
        });
        ui.panel(Panel::column().width(1.).background(c.border), |_| {});
    }

    fn appearance(&mut self, ui: &mut Ui<'_>) {
        group(ui, |ui| {
            ui.panel(Panel::row().gap(12.), |ui| {
                for (i, name) in ["Светлая", "Тёмная", "Авто"].iter().enumerate() {
                    let selected = self.prefs.appearance == i;
                    let item = Panel::column().width(0.).grow().gap(5.).radius(8.);
                    let (response, ()) = ui.region(
                        i,
                        item,
                        SemanticRole::Selectable,
                        SemanticProperties::default()
                            .named(*name)
                            .value(SemanticValue::Selected(selected)),
                        |ui, _| {
                            art::thumbnail(ui, i, selected);
                            ui.add(Label::new(*name).named("").align(Align::Center));
                        },
                    );
                    if response.clicked() {
                        self.prefs.appearance = i;
                    }
                }
            });
            ui.separator();
            setting(ui, "Цвет акцента", |ui| {
                ui.panel(Panel::row().gap(3.), |ui| {
                    for (i, &(name, color)) in ACCENTS.iter().enumerate() {
                        let selected = self.prefs.accent == i;
                        let (response, ()) = ui.region(
                            i,
                            Panel::column().width(27.).height(27.).radius(14.),
                            SemanticRole::Selectable,
                            SemanticProperties::default()
                                .named(name)
                                .value(SemanticValue::Selected(selected)),
                            |ui, _| art::swatch(ui, color, selected),
                        );
                        if response.clicked() {
                            self.prefs.accent = i;
                        }
                    }
                });
            });
        });
        group(ui, |ui| {
            setting(ui, "Размер элементов", |ui| {
                ui.segmented(
                    "Размер элементов",
                    &mut self.prefs.size,
                    &["Малый", "Обычный", "Крупный"],
                );
            });
            ui.separator();
            self.font(ui);
            ui.separator();
            ui.switch(&mut self.prefs.icons, "Значки в боковой панели");
        });
        self.accessibility(ui);
    }

    fn font(&mut self, ui: &mut Ui<'_>) {
        setting(ui, "Размер текста", |ui| {
            ui.add(
                Slider::new(&mut self.prefs.font, 11.0..=16.0)
                    .step(1.)
                    .width(170.)
                    .named("Размер текста"),
            );
            ui.label(format!("{:.0} пт", self.prefs.font));
        });
    }

    fn accessibility(&mut self, ui: &mut Ui<'_>) {
        group(ui, |ui| {
            ui.switch(&mut self.prefs.contrast, "Повысить контраст");
            ui.separator();
            ui.switch(&mut self.prefs.reduce_motion, "Уменьшить движение");
        });
    }

    fn text(&mut self, ui: &mut Ui<'_>) {
        group(ui, |ui| self.font(ui));
        group(ui, |ui| {
            ui.label("Текст для предпросмотра");
            ui.add(
                TextEdit::new(&mut self.note)
                    .named("Текст заметки")
                    .multiline(110.),
            );
            ui.caption("Измените текст и откройте предпросмотр.");
        });
    }

    fn page(&mut self, ui: &mut Ui<'_>) {
        match self.page {
            0 => self.appearance(ui),
            1 => group(ui, |ui| {
                ui.switch(&mut self.prefs.icons, "Значки разделов");
                ui.separator();
                ui.switch(&mut self.prefs.version, "Показывать версию");
                ui.separator();
                setting(ui, "Интервал между разделами", |ui| {
                    ui.add(
                        ComboBox::new(
                            "Интервал",
                            &mut self.prefs.spacing,
                            ["Малый", "Обычный", "Большой"],
                        )
                        .width(137.),
                    );
                });
            }),
            2 => self.text(ui),
            3 => {
                self.accessibility(ui);
                group(ui, |ui| {
                    ui.label("Размер шрифта");
                    for value in [11, 12, 13, 14, 15, 16] {
                        ui.push_id(value, |ui| {
                            ui.radio(&mut self.prefs.font, value as f32, format!("{value} пт"))
                        });
                    }
                });
            }
            _ => {
                group(ui, |ui| {
                    ui.panel(
                        Panel::column().align(Align::Center).gap(8.).padding(16.),
                        |ui| {
                            art::logo(ui, 64.);
                            ui.heading("Zest");
                            ui.caption(format!("Версия {VERSION}"));
                            ui.label("Библиотека интерфейсов на Rust");
                            if ui.button("Скопировать версию").clicked() {
                                ui.copy_text(format!("Zest {VERSION}"));
                            }
                        },
                    );
                    ui.separator();
                    ui.label("Эти настройки действуют только в окне примера и сбрасываются при закрытии.");
                    ui.caption("Лицензия Apache 2.0");
                })
            }
        }
    }

    fn dialog(&mut self, ui: &mut Ui<'_>, dialog: Dialog) {
        ui.modal("settings-dialog", 400., |ui| {
            match dialog {
                Dialog::Preview => {
                    ui.heading("Предпросмотр");
                    ui.add(TextEdit::new(&mut self.note).named("Заметка").multiline(90.));
                    ui.checkbox(&mut self.prefs.icons, "Значки в боковой панели");
                    ui.checkbox(&mut self.prefs.contrast, "Повысить контраст");
                    ui.row(|ui| {
                        ui.spacer();
                        if ui.primary_button("Готово").clicked() || ui.escape_pressed() {
                            self.dialog = None;
                        }
                    });
                }
                Dialog::Reset => {
                    ui.heading("Сбросить оформление?");
                    ui.label("Цвета, размеры и параметры боковой панели вернутся к исходным значениям. Текст заметки сохранится.");
                    ui.row(|ui| {
                        ui.spacer();
                        if ui.button("Отмена").clicked() || ui.escape_pressed() { self.dialog = None; }
                        if ui.add(Button::new("Сбросить").style(ButtonStyle::Danger)).clicked() {
                            self.prefs = Preferences::default();
                            self.dialog = None;
                        }
                    });
                }
            }
        });
    }

    fn ui(&mut self, ui: &mut Ui<'_>) {
        let before = self.prefs;
        let theme = before.theme(ui.theme());
        ui.with_theme(theme, |ui| {
            self.sidebar(ui);
            let mut content = Panel::column()
                .width(0.)
                .grow()
                .padding_xy(24., 18.)
                .gap(15.)
                .background(theme.colors.background);
            const SCROLL_GUTTER: f32 = 10.;
            content.style.padding.right -= SCROLL_GUTTER;
            ui.panel(content, |ui| {
                ui.heading(PAGES[self.page].0);
                let mut body = Panel::column().height(0.).grow().gap(16.).scroll();
                body.style.padding.right = SCROLL_GUTTER;
                ui.panel_with(self.page, body, |ui, _| self.page(ui));
                let mut footer = Panel::row().gap(8.);
                footer.style.padding.right = SCROLL_GUTTER;
                ui.panel(footer, |ui| {
                    if ui.button("Сбросить…").clicked() {
                        self.dialog = Some(Dialog::Reset);
                    }
                    ui.spacer();
                    if ui.primary_button("Предпросмотр").clicked() {
                        self.dialog = Some(Dialog::Preview);
                    }
                });
            });
            if let Some(dialog) = self.dialog {
                self.dialog(ui, dialog);
                if self.dialog.is_none() {
                    ui.request_repaint();
                }
            }
        });
        if self.prefs != before {
            ui.request_repaint();
        }
    }
}

fn main() -> Result {
    let mut settings = Settings::default();
    let mut opts = Options::new(840., 580.);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--dark" => settings.prefs.appearance = 1,
            "--light" => settings.prefs.appearance = 0,
            "--page" => {
                let page = args.next().ok_or("Missing page number")?.parse::<usize>()?;
                if !(1..=PAGES.len()).contains(&page) {
                    return Err("Choose a page from 1 to 5".into());
                }
                settings.page = page - 1;
            }
            "--preview" => settings.dialog = Some(Dialog::Preview),
            "--help" | "-h" => {
                println!(
                    "settings [--dark | --light] [--page 1..5] [--preview] {}",
                    zest_demo::USAGE
                );
                return Ok(());
            }
            _ => opts.parse(&arg, || {
                args.next()
                    .ok_or_else(|| format!("Missing value for {arg}"))
            })?,
        }
    }
    let mut ctx = context();
    if opts.offscreen() {
        #[cfg(target_os = "macos")]
        zest::desktop::apply_native_theme(&mut ctx, settings.prefs.appearance == 1);
        let (input, mut gpu) = opts.headless()?;
        let frame = ctx.frame(input, |ui| settings.ui(ui))?;
        opts.capture(&mut gpu, &ctx, &frame)?;
        return Ok(gpu.wait_idle()?);
    }
    let mut window = opts.window("Настройки Zest", 720., 440.);
    if cfg!(target_os = "macos") {
        window = window.with_platform_style(PlatformStyle::Native);
    }
    run_with(window, ctx, |ui| {
        settings.ui(ui);
        opts.tick(ui);
    })
}
