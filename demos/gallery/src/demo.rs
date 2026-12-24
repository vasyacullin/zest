use crate::{
    Result, canvas, colors, controls, dialogs, gradients, icons, images, layers, lists, map, menus,
    text,
};
use std::time::Duration;
use zest::extras::{Command, CommandPalette, CommandRegistry};
use zest::{desktop::FrameRenderer, prelude::*, widgets::Icon};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scheme {
    #[default]
    Light,
    Dark,
    Contrast,
}
impl Scheme {
    fn theme(self) -> Theme {
        match self {
            Self::Light => Theme::light(),
            Self::Dark => Theme::dark(),
            Self::Contrast => Theme::high_contrast(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Controls,
    Text,
    Lists,
    Canvas,
    Images,
    Dialogs,
    Map,
    Colors,
    Gradients,
    Layers,
    Menus,
}
impl Page {
    pub const ALL: [Self; 11] = [
        Self::Controls,
        Self::Text,
        Self::Lists,
        Self::Canvas,
        Self::Images,
        Self::Dialogs,
        Self::Map,
        Self::Colors,
        Self::Gradients,
        Self::Layers,
        Self::Menus,
    ];
    fn name(self) -> &'static str {
        match self {
            Self::Controls => "Controls",
            Self::Text => "Text input",
            Self::Lists => "Virtual list",
            Self::Canvas => "Canvas",
            Self::Images => "Images",
            Self::Dialogs => "Dialogs",
            Self::Map => "Map",
            Self::Colors => "Colors",
            Self::Gradients => "Gradients",
            Self::Layers => "Layers",
            Self::Menus => "Menus",
        }
    }
    fn icon(self) -> Icon {
        match self {
            Self::Controls => icons::controls,
            Self::Text => icons::text,
            Self::Lists => icons::list,
            Self::Canvas => icons::canvas,
            Self::Images => icons::images,
            Self::Dialogs => icons::dialog,
            Self::Map => icons::map,
            Self::Colors => icons::colors,
            Self::Gradients => icons::gradients,
            Self::Layers => icons::layers,
            Self::Menus => icons::menus,
        }
    }
    fn source(self) -> &'static str {
        match self {
            Self::Controls => include_str!("controls.rs"),
            Self::Text => include_str!("text.rs"),
            Self::Lists => include_str!("lists.rs"),
            Self::Canvas => include_str!("canvas.rs"),
            Self::Images => include_str!("images.rs"),
            Self::Dialogs => include_str!("dialogs.rs"),
            Self::Map => include_str!("map.rs"),
            Self::Colors => include_str!("colors.rs"),
            Self::Gradients => include_str!("gradients.rs"),
            Self::Layers => include_str!("layers.rs"),
            Self::Menus => include_str!("menus.rs"),
        }
    }
}
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Preview,
    Source,
    Inspect,
}

const FIND: Shortcut = Shortcut::command('K');

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Show(Page),
    Tab(Tab),
    Theme(Scheme),
    EditTheme,
}

fn commands() -> &'static CommandRegistry<Action> {
    static COMMANDS: std::sync::OnceLock<CommandRegistry<Action>> = std::sync::OnceLock::new();
    COMMANDS.get_or_init(|| {
        let pages = Page::ALL
            .into_iter()
            .zip("1234567890M".chars())
            .map(|(page, key)| {
                Command::new(Action::Show(page), format!("Go to {}", page.name()))
                    .shortcut(Shortcut::command(key))
            });
        CommandRegistry::new(
            pages.chain([
                Command::new(Action::Tab(Tab::Inspect), "Inspect frame")
                    .shortcut(Shortcut::command('I').shift()),
                Command::new(Action::Tab(Tab::Source), "Show source code"),
                Command::new(Action::Tab(Tab::Preview), "Show preview"),
                Command::new(Action::Theme(Scheme::Light), "Light theme"),
                Command::new(Action::Theme(Scheme::Dark), "Dark theme"),
                Command::new(Action::Theme(Scheme::Contrast), "High contrast theme"),
                Command::new(Action::EditTheme, "Edit theme")
                    .shortcut(Shortcut::command('T').shift()),
            ]),
        )
        .expect("unique gallery shortcuts")
    })
}

#[derive(Default)]
pub struct Gallery {
    pub themes: crate::theme::ThemeLab,
    pub show_commands: bool,
    palette: CommandPalette,
    pub page: Page,
    pub scheme: Scheme,
    pub tab: Tab,
    controls: controls::Oscillator,
    document: text::Document,
    records: lists::Records,
    canvas: canvas::Curve,
    images: images::Spectrum,
    dialogs: dialogs::Dialogs,
    map: map::Metro,
    colors: colors::Sunset,
    gradients: gradients::Studio,
    layers: layers::Mixer,
    menus: menus::Rosette,
    menu: bool,
    copied: Option<Duration>,
}

pub fn section(ui: &mut Ui<'_>, title: &str) {
    ui.add(
        Label::new(title)
            .font(Font::new(18.0, 680))
            .single_line()
            .heading(),
    );
}

pub fn surface(ui: &Ui<'_>) -> Panel {
    let colors = ui.theme().colors;
    let padding = if ui.viewport().width < 540.0 {
        15.0
    } else {
        24.0
    };
    Panel::column()
        .background(colors.surface)
        .border(1.0, colors.border)
        .padding(padding)
        .radius(14.0)
        .gap(16.0)
}

impl Gallery {
    fn apply(&mut self, ui: &mut Ui<'_>, action: Action) {
        match action {
            Action::Show(page) => {
                self.page = page;
                self.tab = Tab::Preview;
            }
            Action::Tab(tab) => self.tab = tab,
            Action::Theme(scheme) => {
                self.scheme = scheme;
                self.themes = Default::default();
                ui.set_theme(scheme.theme());
            }
            Action::EditTheme => self.themes.requested = true,
        }
        self.menu = false;
        self.copied = None;
    }

    pub fn context(&self) -> Context {
        let mut ctx = Context::new();
        ctx.theme = self.scheme.theme();
        ctx.root = Panel::column().fill();
        ctx
    }

    fn navigation(&mut self, ui: &mut Ui<'_>, compact: bool) {
        let mut nav = Theme::dark();
        if self.scheme == Scheme::Contrast {
            nav = Theme::high_contrast();
        } else {
            nav.colors.surface = Color::rgb(0x162444);
            nav.colors.selection = Color::rgb(0x2c426f);
            nav.colors.accent = Color::WHITE;
            nav.colors.muted = Color::rgb(0xc2cde3);
            nav.colors.border = Color::rgb(0x30436a);
            nav.colors.control = Color::rgb(0x8c9fbe);
            nav.colors.on_accent = Color::rgb(0x162444);
        }
        let short = !compact && ui.viewport().height < 888.;
        let panel = if compact {
            Panel::column().padding_xy(14.0, 10.0).gap(10.0)
        } else {
            Panel::column()
                .width(216.0)
                .padding_xy(16.0, if short { 14. } else { 26. })
                .gap(if short { 2. } else { 6. })
                .scroll()
        };
        ui.with_theme(nav, |ui| {
            ui.panel(panel.background(nav.colors.surface), |ui| {
                ui.panel(Panel::row().gap(10.0).padding_xy(5.0, 0.0), |ui| {
                    icons::mark(ui);
                    ui.add(Label::new("Zest").font(Font::new(27.0, 760)).single_line());
                    if compact {
                        ui.spacer();
                        if ui
                            .add(
                                Button::new(if self.menu { "Close" } else { "Menu" })
                                    .style(ButtonStyle::Quiet),
                            )
                            .clicked()
                        {
                            self.menu = !self.menu;
                        }
                    }
                });
                if compact && !self.menu {
                    return;
                }
                ui.panel(
                    Panel::column().padding_xy(13.0, if short { 6. } else { 14. }),
                    |ui| ui.caption("Component gallery"),
                );
                for page in Page::ALL {
                    let entry = Button::new(page.name())
                        .selected(self.page == page)
                        .icon(page.icon())
                        .height(if short { 36. } else { 44. });
                    let entry = if page == Page::Layers {
                        entry.named("Layers page")
                    } else {
                        entry
                    };
                    if ui.add_keyed(page.name(), entry).clicked() {
                        self.apply(ui, Action::Show(page));
                    }
                }
                if !compact {
                    ui.spacer();
                }
                let find = ui.add(
                    Button::new(format!("Find       {FIND}"))
                        .named("Command palette")
                        .icon(icons::search)
                        .style(ButtonStyle::Quiet),
                );
                ui.tooltip(&find, "Search pages and commands");
                if find.clicked() {
                    self.show_commands = true;
                }
                ui.panel(Panel::column().padding_xy(10.0, 4.0).gap(4.0), |ui| {
                    ui.separator();
                    ui.panel(Panel::row().padding_xy(4.0, 0.0), |ui| {
                        ui.caption(if self.themes.custom {
                            "Custom"
                        } else {
                            "Appearance"
                        });
                        ui.spacer();
                        let edit = ui.add(
                            Button::new("Edit")
                                .named("Edit theme")
                                .width(58.0)
                                .height(32.0)
                                .style(ButtonStyle::Quiet),
                        );
                        if edit.clicked() {
                            self.apply(ui, Action::EditTheme);
                        }
                    });
                    let before = (!self.themes.custom).then_some(self.scheme);
                    let mut selected = before;
                    ui.radio(&mut selected, Some(Scheme::Light), "Light");
                    ui.radio(&mut selected, Some(Scheme::Dark), "Dark");
                    ui.radio(&mut selected, Some(Scheme::Contrast), "High contrast");
                    if let Some(scheme) = selected
                        && selected != before
                    {
                        self.apply(ui, Action::Theme(scheme));
                    }
                });
            })
        });
    }

    pub fn ui(&mut self, ui: &mut Ui<'_>) {
        self.themes.update(ui);
        if let Some(&action) = commands().take_shortcut(ui) {
            self.apply(ui, action);
        }
        let compact = ui.viewport().width < 780.0;
        let narrow = ui.viewport().width < 540.0 || (ui.viewport().width < 862.0 && !compact);
        let shell = if compact {
            Panel::column()
        } else {
            Panel::row().align(Align::Stretch)
        };
        ui.panel(shell.fill(), |ui| {
            if compact && self.menu {
                ui.panel(Panel::column().fill().scroll(), |ui| {
                    self.navigation(ui, true)
                });
                return;
            }
            self.navigation(ui, compact);
            let margin = if narrow { 14.0 } else { 32.0 };
            let mut body =
                Panel::column()
                    .grow()
                    .padding(margin)
                    .gap(if narrow { 14.0 } else { 22.0 });
            if !compact {
                body.style.width = Length::Px(0.0);
            }
            ui.panel(body, |ui| {
                let header = if narrow {
                    Panel::column().gap(8.0)
                } else {
                    Panel::row().justify(Justify::SpaceBetween)
                };
                ui.panel(header, |ui| {
                    ui.heading(self.page.name());
                    ui.panel(
                        Panel::row()
                            .gap(3.0)
                            .padding(4.0)
                            .radius(10.0)
                            .background(ui.theme().colors.raised),
                        |ui| {
                            for (title, tab) in [
                                ("Preview", Tab::Preview),
                                ("Source", Tab::Source),
                                ("Inspect", Tab::Inspect),
                            ] {
                                let variant = if self.tab == tab {
                                    ButtonStyle::Secondary
                                } else {
                                    ButtonStyle::Quiet
                                };
                                let button = Button::new(title).style(variant).height(34.0);
                                if ui.add_keyed(title, button).clicked() {
                                    self.apply(ui, Action::Tab(tab));
                                }
                            }
                        },
                    );
                });
                ui.push_id(self.page.name(), |ui| {
                    ui.panel_with(
                        "body",
                        Panel::column().height(0.0).grow().scroll().gap(14.0),
                        |ui, body| {
                            self.themes.status(ui);
                            if self.tab == Tab::Source {
                                self.source(ui);
                                return;
                            }
                            if self.tab == Tab::Inspect {
                                ui.frame_inspector(body);
                            }
                            match self.page {
                                Page::Controls => self.controls.ui(ui),
                                Page::Text => self.document.ui(ui),
                                Page::Lists => self.records.ui(ui),
                                Page::Canvas => self.canvas.ui(ui),
                                Page::Images => self.images.ui(ui),
                                Page::Dialogs => self.dialogs.ui(ui),
                                Page::Map => self.map.ui(ui),
                                Page::Colors => self.colors.ui(ui),
                                Page::Gradients => self.gradients.ui(ui),
                                Page::Layers => self.layers.ui(ui),
                                Page::Menus => self.menus.ui(ui),
                            }
                        },
                    );
                });
            });
        });
        self.themes.dialog(ui);
        if std::mem::take(&mut self.show_commands) || ui.take_shortcut(FIND) {
            self.palette.open(ui);
        }
        if let Some(&action) = self.palette.show(ui, commands()) {
            self.apply(ui, action);
        }
    }

    fn source(&mut self, ui: &mut Ui<'_>) {
        let source = self.page.source();
        ui.panel(surface(ui), |ui| {
            ui.panel(Panel::row().justify(Justify::SpaceBetween), |ui| {
                let file = match self.page {
                    Page::Controls => "controls.rs",
                    Page::Text => "text.rs",
                    Page::Lists => "lists.rs",
                    Page::Canvas => "canvas.rs",
                    Page::Images => "images.rs",
                    Page::Dialogs => "dialogs.rs",
                    Page::Map => "map.rs",
                    Page::Colors => "colors.rs",
                    Page::Gradients => "gradients.rs",
                    Page::Layers => "layers.rs",
                    Page::Menus => "menus.rs",
                };
                section(ui, file);
                let copied = self.copied.is_some_and(|t| ui.time() < t);
                if let Some(until) = self.copied.filter(|_| copied) {
                    ui.request_repaint_after(until.saturating_sub(ui.time()));
                }
                if ui
                    .button(if copied { "Copied" } else { "Copy code" })
                    .clicked()
                {
                    ui.copy_text(source);
                    self.copied = Some(ui.time() + Duration::from_secs(2));
                }
            });
            ui.separator();
            let header = if ui.viewport().width < 540.0 {
                319.0
            } else {
                274.0
            };
            let height = (ui.viewport().height - header).max(120.0) as f32;
            let colors = ui.theme().colors;
            ui.panel(
                Panel::column()
                    .scroll()
                    .height(height)
                    .align(Align::Start)
                    .background(colors.background)
                    .radius(8.0)
                    .padding(14.0),
                |ui| {
                    // One reflowed paragraph. Only visible tiles become textures.
                    ui.add(Label::new(source).font(Font::new(13.0, 470)).no_wrap());
                },
            );
        });
    }
}

pub fn smoke(renderer: &mut FrameRenderer) -> Result {
    use zest::semantics::SemanticQuery;
    let mut gallery = Gallery::default();
    let mut ctx = gallery.context();
    let input = FrameInput::new(1100.0, 740.0);
    let first = ctx.frame(input, |ui| gallery.ui(ui))?;
    let before = renderer.capture(&first)?;
    let uploads = renderer.renderer().upload_stats().staged_bytes;
    let repeated = ctx.frame(input, |ui| gallery.ui(ui))?;
    let after = renderer.capture(&repeated)?;
    assert!(before.rgba8 == after.rgba8, "an idle frame changed pixels");
    assert_eq!(uploads, renderer.renderer().upload_stats().staged_bytes);
    assert_eq!(repeated.stats.shaped, 0);
    assert_eq!(repeated.stats.rasterized, 0);
    assert!(!repeated.stats.layout.performed);
    let grid = ctx
        .semantics()
        .find_target(SemanticQuery::new().named("Show grid"))?;
    assert!(ctx.activate(&grid));
    ctx.frame(input, |ui| gallery.ui(ui))?;
    let changed = ctx.frame(input, |ui| gallery.ui(ui))?;
    let updated = renderer.capture(&changed)?;
    assert!(before.rgba8 != updated.rgba8);
    for (width, height) in [(1100.0, 740.0), (360.0, 640.0)] {
        for page in Page::ALL {
            gallery.page = page;
            for tab in [Tab::Preview, Tab::Source, Tab::Inspect] {
                gallery.tab = tab;
                let frame = ctx.frame(FrameInput::new(width, height), |ui| gallery.ui(ui))?;
                assert!(frame.stats.textures > 0);
                let image = renderer.capture(&frame)?;
                if page == Page::Layers && tab == Tab::Preview && width == 1100. {
                    let stats = renderer.renderer().last_frame_stats();
                    assert!(stats.layer_count >= 1);
                    assert!(
                        stats.layer_bytes < u64::from(image.width) * u64::from(image.height) * 4
                    );
                }
                if page == Page::Gradients && tab == Tab::Preview && width == 1100. {
                    // Track, panel and three discs share the same seven stops.
                    assert_eq!(frame.display_list.gradients().len(), 5);
                    assert_eq!(
                        renderer.renderer().last_frame_stats().gradient_bytes,
                        4 + 7 * 20
                    );
                }
                assert!(image.rgba8.as_chunks::<4>().0.iter().any(|px| px[0] > 200));
            }
        }
    }
    assert!(!grid.is_live(ctx.scene()));
    assert!(renderer.capture(&first)?.rgba8 == before.rgba8);
    println!(
        "Gallery smoke passed on {}. Cached frames, semantic activation, {} pages at two sizes and retained snapshots.",
        renderer.renderer().adapter_name(),
        Page::ALL.len()
    );
    Ok(())
}
