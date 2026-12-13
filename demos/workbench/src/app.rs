use crate::{
    Result,
    browser::Browser,
    inspector::{self, Inspector},
    model::{Book, Change},
    viewport::Viewport,
};
use std::time::Duration;
use zest::{
    desktop::FrameRenderer,
    extras::{Command, CommandPalette, CommandRegistry, Dock, Edge, History},
    prelude::*,
    widgets::Palette,
};

fn theme() -> Theme {
    Theme {
        colors: Palette {
            background: Color::rgb(0x0e1118),
            surface: Color::rgb(0x1a1f2a),
            raised: Color::rgb(0x252b38),
            text: Color::rgb(0xf1f5fa),
            muted: Color::rgb(0xaab5c9),
            border: Color::rgb(0x343d4c),
            control: Color::rgb(0x718096),
            accent: Color::rgb(0x69e3c8),
            on_accent: Color::rgb(0x092722),
            selection: Color::rgb(0x1b423f),
            focus: Color::rgb(0x9df5dd),
            danger: Color::rgb(0xff8a8a),
        },
        body: Font::new(14.0, 470),
        caption: Font::new(12.5, 480),
        heading: Font::new(20.0, 690),
        control_height: 33.0,
        radius: 6.0,
        gap: 9.0,
        ..Theme::dark()
    }
}

pub fn context() -> Context {
    let mut ctx = Context::new();
    ctx.root = Panel::column().fill();
    ctx.theme = theme();
    ctx
}

fn layout() -> Dock<&'static str> {
    let mut dock = Dock::new(["Viewport", "WESL"]).unwrap();
    let middle = dock.first_pane();
    dock.split(middle, Edge::Left, 0.176, ["Library"]).unwrap();
    dock.split(middle, Edge::Right, 0.293, ["Inspector", "Frame"])
        .unwrap();
    dock.split(middle, Edge::Bottom, 0.408, ["Materials"])
        .unwrap();
    dock
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Undo,
    Redo,
    Pin,
    ResetView,
    Reveal,
    Search,
    Copy,
    Layout,
}

fn commands() -> CommandRegistry<Action> {
    use Action::*;
    let redo = if cfg!(target_os = "macos") {
        Shortcut::command('Z').shift()
    } else {
        Shortcut::command('Y')
    };
    CommandRegistry::new([
        Command::new(Search, "Filter materials").shortcut(Shortcut::command('F')),
        Command::new(Reveal, "Reveal current material").shortcut(Shortcut::command('L')),
        Command::new(Pin, "Toggle pin").shortcut(Shortcut::command('D')),
        Command::new(ResetView, "Reset camera").shortcut(Shortcut::function(4)),
        Command::new(Layout, "Restore panels").shortcut(Shortcut::function(6)),
        Command::new(Copy, "Copy WESL").keywords("preset pigment parameters"),
        Command::new(Undo, "Undo").shortcut(Shortcut::command('Z')),
        Command::new(Redo, "Redo").shortcut(redo),
    ])
    .unwrap()
}

pub struct Workbench {
    pub book: Book,
    dock: Dock<&'static str>,
    browser: Browser,
    inspector: Inspector,
    history: History<Change>,
    commands: CommandRegistry<Action>,
    palette: CommandPalette,
    pub show_commands: bool,
    pub viewport: Viewport,
    copied: Option<Duration>,
}

impl Default for Workbench {
    fn default() -> Self {
        Self {
            book: Book::default(),
            dock: layout(),
            browser: Browser::default(),
            inspector: Inspector::default(),
            history: History::new(256),
            commands: commands(),
            palette: CommandPalette::default(),
            show_commands: false,
            viewport: Viewport::default(),
            copied: None,
        }
    }
}

impl Workbench {
    fn apply(&mut self, ui: &mut Ui<'_>, action: Action) {
        self.inspector.finish(&self.book, &mut self.history);
        match action {
            Action::Undo | Action::Redo => {
                if action == Action::Undo {
                    self.history.undo(&mut self.book).unwrap();
                } else {
                    self.history.redo(&mut self.book).unwrap();
                }
                self.browser.modified(&self.book);
            }
            Action::Pin => {
                let id = self.book.current;
                let before = self.book.current();
                let mut after = before;
                after.pinned = !after.pinned;
                self.history
                    .execute(&mut self.book, Change { id, before, after })
                    .unwrap();
                self.browser.modified(&self.book);
            }
            Action::Reveal => {
                self.dock.select(&"Materials");
                self.browser.reveal_current();
            }
            Action::Search => {
                self.dock.select(&"Materials");
                self.browser.focus_search = true;
            }
            Action::Layout => self.dock = layout(),
            Action::ResetView => {
                self.viewport.reset();
                self.dock.select(&"Viewport");
            }
            Action::Copy => {
                ui.copy_text(self.book.current().recipe.wesl(self.book.current));
                self.copied = Some(ui.time() + Duration::from_millis(1700));
            }
        }
        ui.request_repaint();
    }

    fn toolbar(&mut self, ui: &mut Ui<'_>) {
        const COMMANDS: Shortcut = Shortcut::command('K');
        self.commands
            .set_enabled(&Action::Undo, self.history.can_undo());
        self.commands
            .set_enabled(&Action::Redo, self.history.can_redo());
        if let Some(&action) = self.commands.take_shortcut(ui) {
            self.apply(ui, action);
        }
        if ui.take_shortcut(COMMANDS) {
            self.show_commands = true;
        }
        ui.panel(
            Panel::row().height(62.0).padding_xy(16.0, 0.0).gap(10.0),
            |ui| {
                mark(ui);
                ui.heading("Material Lab");
                ui.spacer();
                if self.commands.button(ui, &Action::Undo).unwrap().clicked() {
                    self.apply(ui, Action::Undo);
                }
                if self.commands.button(ui, &Action::Redo).unwrap().clicked() {
                    self.apply(ui, Action::Redo);
                }
                let search = ui.add(
                    Button::new(format!("Commands   ·   {COMMANDS}")).named("Command palette"),
                );
                if search.clicked() {
                    self.show_commands = true;
                }
                let copied = self.copied.filter(|until| ui.time() < *until);
                if let Some(until) = copied {
                    ui.request_repaint_after(until.saturating_sub(ui.time()));
                }
                let copy = ui.add(
                    Button::new(if copied.is_some() {
                        "Copied"
                    } else {
                        "Copy WESL"
                    })
                    .primary()
                    .width(115.0)
                    .named("Copy WESL"),
                );
                ui.tooltip(&copy, "Copy the current material constants");
                if copy.clicked() {
                    self.apply(ui, Action::Copy);
                }
            },
        );
    }

    pub fn ui(&mut self, ui: &mut Ui<'_>, mut gpu: Option<&mut FrameRenderer>) -> Result {
        self.toolbar(ui);
        let device = gpu.as_deref().map_or_else(
            || "Headless".into(),
            |g| g.renderer().adapter_name().to_owned(),
        );
        let area = Size::new(
            (ui.viewport().width - 24.0).max(1.0),
            (ui.viewport().height - 94.0).max(1.0),
        );
        let mut viewport = Ok(None);
        ui.panel(Panel::column().padding_xy(12.0, 0.0), |ui| {
            self.dock
                .show(ui, "workspace", area, |ui, &tab, room| match tab {
                    "Library" => self.browser.filters(ui, room),
                    "Materials" => self.browser.catalog(ui, room, &mut self.book),
                    "Inspector" => {
                        if self
                            .inspector
                            .show(ui, room, &mut self.book, &mut self.history)
                        {
                            self.browser.modified(&self.book);
                        }
                    }
                    "Frame" => {
                        inspector::diagnostics(ui, gpu.as_deref(), self.viewport.preview.draws)
                    }
                    "Viewport" => {
                        viewport = self.viewport.show(
                            ui,
                            gpu.as_deref_mut(),
                            room,
                            self.book.current().recipe,
                        )
                    }
                    "WESL" => ui.panel(
                        Panel::column().padding(14.0).gap(10.0).align(Align::Start),
                        |ui| {
                            ui.heading("Material constants");
                            ui.add(
                                Label::new(self.book.current().recipe.wesl(self.book.current))
                                    .font(ui.theme().caption)
                                    .no_wrap(),
                            );
                            ui.heading("surface.wesl");
                            ui.add(
                                Label::new(include_str!("shaders/surface.wesl"))
                                    .font(ui.theme().caption)
                                    .no_wrap(),
                            );
                        },
                    ),
                    _ => unreachable!(),
                });
        });
        if let Some(view) = viewport? {
            use Action::*;
            let commands = [ResetView, Pin, Reveal, Copy].into_iter().map(|action| {
                self.commands
                    .get(&action)
                    .unwrap()
                    .menu_item(Some(&view.id))
                    .key(self.book.current)
            });
            if let Some(&action) = ui.context_menu(&view, commands) {
                self.apply(ui, action);
            }
        }
        ui.panel(
            Panel::row().height(32.0).padding_xy(16.0, 0.0).gap(18.0),
            |ui| {
                ui.caption(self.browser.count("material"));
                ui.caption(format!("{} pinned", self.book.pins.len()));
                ui.caption(format!("{} edited", self.book.overrides.len()));
                ui.spacer();
                ui.caption(device);
            },
        );
        if std::mem::take(&mut self.show_commands) {
            self.palette.open(ui);
        }
        if let Some(&action) = self.palette.show(ui, &self.commands) {
            self.apply(ui, action);
        }
        Ok(())
    }
}

fn mark(ui: &mut Ui<'_>) {
    ui.canvas(
        "",
        Style {
            width: Length::Px(28.0),
            height: Length::Px(32.0),
            shrink: 0.0,
            ..Default::default()
        },
        false,
        |p, info| {
            let origin = info.bounds.origin;
            let point = |x, y| Point::new(origin.x + x, origin.y + y);
            let color = info.theme.colors.accent.linear();
            for (a, b, c, d) in [
                (2., 9., 14., 2.),
                (14., 2., 26., 9.),
                (26., 9., 26., 23.),
                (26., 23., 14., 30.),
                (14., 30., 2., 23.),
                (2., 23., 2., 9.),
                (2., 9., 14., 16.),
                (14., 16., 26., 9.),
                (14., 16., 14., 30.),
                (8., 5.5, 20., 12.5),
                (8., 12.5, 20., 5.5),
            ] {
                p.line(Line::new(point(a, b), point(c, d), 1.8, color))?;
            }
            Ok(())
        },
    );
}
