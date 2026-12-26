//! A compact desktop example for native appearance, editor components and F12.
#![cfg_attr(
    all(windows, feature = "windows-gui", not(test)),
    windows_subsystem = "windows"
)]
use std::time::Duration;
use zest::{
    desktop::{self, shell},
    extras::{Column, DataGrid, Date, DatePicker, FileDialog, Plot, RichText, Toast},
    prelude::*,
};
use zest_demo::{Options, Result};

#[derive(Inspect)]
struct Ink {
    color: Color,
    opacity: f32,
    enabled: bool,
}

struct Studio {
    platform: PlatformStyle,
    page: usize,
    data: DataGrid,
    dates: DatePicker,
    plot: Plot,
    code: TextBuffer,
    ink: Ink,
    theme: Option<ThemeEditor>,
    toasts: Toast,
    tray: Option<shell::TrayIcon>,
    note: TextBuffer,
}

impl Studio {
    fn new() -> Self {
        let mut data = DataGrid::new(
            "Editions",
            [
                Column::new("Print").weight(2.).sortable(),
                Column::new("Stock").sortable(),
                Column::new("Run").sortable(),
            ],
        );
        for row in [
            ["Daybreak", "Linen", "120"],
            ["Signal", "Vellum", "235"],
            ["After rain", "Cotton", "105"],
            ["Olive grove", "Hemp", "340"],
            ["Tide", "Bamboo", "175"],
            ["Cloud atlas", "Linen", "225"],
            ["Crossing", "Vellum", "310"],
            ["Pollen", "Hemp", "180"],
            ["Blue hour", "Linen", "210"],
            ["Still water", "Cotton", "250"],
        ] {
            data.push(row);
        }
        let mut dates = DatePicker::new(Date::from_ymd_opt(2026, 12, 1).unwrap()).range();
        dates.select(Date::from_ymd_opt(2026, 12, 8).unwrap());
        dates.select(Date::from_ymd_opt(2026, 12, 14).unwrap());
        Self {
            platform: PlatformStyle::Native,
            page: 0,
            data,
            dates,
            plot: Plot::default().bars(),
            code: TextBuffer::new(
                "// Mix a spot color\nfn ink() -> Color {\n    let blue = 0x2855bf;\n    Color::rgb(blue)\n}\n",
            ),
            ink: Ink {
                color: Color::rgb(0x2855bf),
                opacity: 0.8,
                enabled: true,
            },
            theme: None,
            toasts: Toast::default(),
            tray: None,
            note: TextBuffer::new("First proof"),
        }
    }
    fn report(&mut self, text: impl Into<String>) {
        self.toasts.push(text, Duration::from_secs(3));
    }
    fn install_tray(&mut self) -> Result {
        let icon = ImageData::decode(
            br##"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32">
            <rect rx="8" width="32" height="32" fill="#2855bf"/>
            <path d="M8 8H24L13 21H24V25H6L17 12H8Z" fill="white"/></svg>"##,
        )?;
        self.tray = Some(shell::tray(
            "Zest Studio",
            &icon,
            &[
                ("zest.prints", "Editions"),
                ("zest.theme", "Appearance"),
                ("zest.exit", "Exit"),
            ],
        )?);
        Ok(())
    }
    // The frame belongs to the window for its entire lifetime, even when
    // the theme editor changes the palette or control style.
    fn system_frame(&self) -> bool {
        cfg!(target_os = "macos") && self.platform == PlatformStyle::Native
    }

    fn ui(&mut self, ui: &mut Ui<'_>) {
        let t = ui.theme();
        let c = t.colors;
        if !self.system_frame() {
            ui.panel(Panel::column().padding(10.).background(c.surface), |ui| {
                ui.title_bar("Zest Studio")
            });
        }
        ui.panel(Panel::row().padding_xy(20., 12.).gap(8.), |ui| {
            for (i, name) in ["Editions", "Source", "Appearance"].into_iter().enumerate() {
                if ui
                    .add_keyed(i, Button::new(name).selected(self.page == i))
                    .clicked()
                {
                    self.page = i;
                    ui.request_repaint();
                }
            }
            ui.spacer();
            if ui
                .button(if self.tray.is_some() {
                    "Hide tray icon"
                } else {
                    "Show tray icon"
                })
                .clicked()
            {
                if self.tray.is_some() {
                    self.tray = None;
                } else if let Err(e) = self.install_tray() {
                    self.report(e.to_string());
                }
                ui.request_repaint();
            }
            if ui.button("Notify").clicked() {
                match shell::notify("Zest Studio", "Your proof is ready for review.") {
                    Ok(()) => self.report("Notification requested"),
                    Err(e) => self.report(e.to_string()),
                }
            }
        });
        let height = (ui.viewport().height - 156.).max(420.) as f32;
        let pane = || {
            Panel::column()
                .background(c.surface)
                .padding(20.)
                .gap(10.)
                .radius(t.radius)
                .height(height)
                .scroll()
        };
        ui.panel(Panel::row().padding_xy(20., 0.).gap(16.), |ui| {
            ui.panel(pane().grow(), |ui| match self.page {
                0 => {
                    ui.heading("Print editions");
                    ui.caption("Edit any cell. Enter saves the change and Escape cancels it.");
                    self.data.show(ui, "prints", height - 130.);
                }
                1 => {
                    ui.heading("Ink recipe");
                    ui.caption("Try typing Col or rgb to complete a name.");
                    ui.add(
                        CodeEditor::new(&mut self.code)
                            .completions(["Color", "rgb", "ink", "opacity"])
                            .height(height - 220.),
                    );
                    if ui.button("Copy source").clicked() {
                        ui.copy_text(self.code.text());
                        self.report("Source copied");
                    }
                }
                _ => {
                    ui.heading("Theme editor");
                    let editor = self.theme.get_or_insert_with(|| ThemeEditor::new(t));
                    let mut error = None;
                    ui.row(|ui| {
                        let json = || FileDialog::new().add_filter("Zest theme", &["json"]);
                        if ui.button("Open theme").clicked()
                            && let Some(path) = json().pick_file()
                        {
                            match ThemeEditor::open(path, ui.repaint_signal()) {
                                Ok(next) => *editor = next,
                                Err(e) => error = Some(e),
                            }
                        }
                        if ui.button("Save as").clicked()
                            && let Some(path) = json().set_file_name("theme.json").save_file()
                        {
                            error = editor.save_as(path, ui.repaint_signal()).err();
                        }
                    });
                    editor.show(ui);
                    if let Some(e) = error {
                        self.report(e.to_string());
                    }
                }
            });
            ui.panel(pane().width(418.), |ui| match self.page {
                0 => {
                    ui.heading("Production window");
                    self.dates.show(ui, "production");
                    if let Some((a, b)) = self.dates.selection() {
                        ui.caption(format!("{a}   –   {b}"));
                    } else {
                        ui.caption("Choose the end date");
                    }
                    ui.separator();
                    ui.label("Print runs");
                    let rows = self.data.visible_rows().to_vec();
                    self.plot.set_values(
                        rows.iter()
                            .map(|&r| {
                                self.data
                                    .cell(r, 2)
                                    .and_then(|v| v.parse().ok())
                                    .unwrap_or(0.)
                            })
                            .collect::<Vec<f64>>(),
                    );
                    self.plot.show(ui, "Run sizes", 92.);
                }
                1 => {
                    ui.heading("Properties");
                    ui.inspect(&mut self.ink);
                    let base = if self.ink.enabled {
                        self.ink
                            .color
                            .alpha((self.ink.opacity.clamp(0., 1.) * 255.) as u8)
                    } else {
                        c.muted
                    };
                    ui.panel(
                        Panel::column()
                            .height(128.)
                            .clip_rounded(12.)
                            .gradient(base, c.raised),
                        |ui| {
                            ui.panel(
                                Panel::column()
                                    .absolute(40., 24.)
                                    .width(282.)
                                    .height(74.)
                                    .glass(12., c.surface.alpha(128))
                                    .radius(12.)
                                    .rotate(-0.055)
                                    .padding(18.),
                                |ui| {
                                    ui.label("Spot color");
                                },
                            );
                        },
                    );
                }
                _ => {
                    ui.heading("Live preview");
                    ui.caption("Changes apply to this window as you edit.");
                    ui.text_edit(&mut self.note, "Proof name");
                    ui.checkbox(&mut self.ink.enabled, "Include color");
                    ui.slider(&mut self.ink.opacity, 0.0..=1.);
                    ui.progress(self.ink.opacity);
                    if ui.primary_button("Approve proof").clicked() {
                        self.report("Proof approved");
                    }
                    if ui
                        .add(
                            Button::new("View editions")
                                .rounded(12.)
                                .padding(14.)
                                .shadow(Shadow::medium())
                                .transition(150),
                        )
                        .clicked()
                    {
                        self.page = 0;
                        ui.request_repaint();
                    }
                }
            });
        });
        ui.panel(Panel::row().padding_xy(20., 10.), |ui| {
            if RichText::new()
                .styled("F12   ", Font::new(14., 650), c.accent)
                .text("Inspect this window    ")
                .link("Edit theme", "theme")
                .show(ui, "help")
                .is_some()
            {
                self.page = 2;
                ui.request_repaint();
            }
        });
        self.toasts.show(ui, "messages");
    }
}

fn main() -> Result {
    let mut args = std::env::args().skip(1);
    let mut opts = Options::new(1160., 840.);
    let mut studio = Studio::new();
    let mut start_tray = false;
    let mut inspect = false;
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--help" | "-h" => {
                println!(
                    "studio [--classic] [--source | --theme] [--inspect] [--tray] {}",
                    zest_demo::USAGE
                );
                return Ok(());
            }
            "--inspect" => inspect = true,
            "--classic" => studio.platform = PlatformStyle::Classic,
            "--source" => studio.page = 1,
            "--theme" => studio.page = 2,
            "--tray" => start_tray = true,
            _ => opts.parse(&flag, || {
                args.next()
                    .ok_or_else(|| format!("Missing value for {flag}"))
            })?,
        }
    }
    let mut ctx = Context::new();
    ctx.root = Panel::column().fill().scroll();
    ctx.inspector_mut().open = inspect;
    if opts.offscreen() {
        if studio.platform == PlatformStyle::Native {
            #[cfg(target_os = "macos")]
            desktop::apply_native_theme(&mut ctx, false);
            #[cfg(not(target_os = "macos"))]
            {
                ctx.theme = desktop::native_theme(false);
            }
        }
        if start_tray {
            return Err("--tray requires a window".into());
        }
        let (input, mut gpu) = opts.headless()?;
        if inspect {
            // Supply a preceding scene for the inspector hierarchy.
            ctx.frame(input, |ui| studio.ui(ui))?;
        }
        let frame = ctx.frame(input, |ui| studio.ui(ui))?;
        return opts.capture(&mut gpu, &ctx, &frame);
    }
    let mut options = opts
        .window("Zest Studio", 990., 750.)
        .with_platform_style(studio.platform);
    options.decorations = studio.system_frame();
    let actions = shell::menu_channel(ctx.repaint_signal());
    let mut tray_error = None;
    run_with(options, ctx, |ui| {
        if std::mem::take(&mut start_tray)
            && let Err(error) = studio.install_tray()
        {
            if opts.window_smoke {
                tray_error = Some(error);
                ui.close();
            } else {
                studio.report(error.to_string());
            }
        }
        for event in actions.try_iter() {
            match event.id().as_ref() {
                "zest.prints" => studio.page = 0,
                "zest.theme" => studio.page = 2,
                "zest.exit" => ui.close(),
                _ => {}
            }
        }
        studio.ui(ui);
        opts.tick(ui);
    })?;
    if let Some(error) = tray_error {
        return Err(error);
    }
    Ok(())
}

#[test]
fn only_the_client_frame_adds_a_title_bar_to_the_widget_tree() {
    let mut studio = Studio::new();
    let mut ctx = Context::new();
    ctx.root = Panel::column().fill().scroll();
    for style in [PlatformStyle::Native, PlatformStyle::Classic] {
        studio.platform = style;
        let frame = ctx
            .frame(FrameInput::new(1120., 800.), |ui| studio.ui(ui))
            .unwrap();
        let system_frame = cfg!(target_os = "macos") && style == PlatformStyle::Native;
        assert_eq!(frame.window_commands.title_region.is_none(), system_frame);
    }
}

#[test]
fn every_page_supports_the_inspector() {
    let mut studio = Studio::new();
    let mut ctx = Context::new();
    ctx.root = Panel::column().fill().scroll();
    let input = FrameInput::new(1120., 800.);
    for page in 0..3 {
        studio.page = page;
        for inspector in [false, true, true, false] {
            ctx.inspector_mut().open = inspector;
            let frame = ctx.frame(input, |ui| studio.ui(ui)).unwrap();
            assert!(frame.stats.primitives > 20);
        }
    }
}
