//! Run with `cargo run --example build_history --features desktop`.
//! Open a build with the mouse, touch or Space. Jump between the ends
//! of the list and the expanded row without declaring the other builds.
use zest::{desktop::Result, prelude::*};

const COUNT: usize = 100_000;
const CLOSED: f32 = 52.;
const OPEN: f32 = 116.;
const WORKFLOWS: [&str; 5] = [
    "Desktop release",
    "Integration tests",
    "Web bundle",
    "Android package",
    "Documentation",
];

struct History {
    rows: ListLayout,
    expanded: Option<usize>,
}

impl History {
    fn new() -> Result<Self> {
        let rows = ListLayout::dynamic((0..COUNT).map(|row| if row == 1 { OPEN } else { CLOSED }))
            .ok_or("invalid build heights")?;
        Ok(Self {
            rows,
            expanded: Some(1),
        })
    }

    fn toggle(&mut self, row: usize, offset: f64, height: f64) {
        // Closing an old record above the viewport would otherwise make
        // everything on screen jump by the height of its details.
        let anchor = self.rows.anchor(offset, |i| i);
        let old = self.expanded.take();
        if let Some(old) = old {
            self.rows.set_row_height(old, CLOSED);
        }
        if old != Some(row) && self.rows.set_row_height(row, OPEN) {
            self.expanded = Some(row);
        }
        if let Some(anchor) = anchor {
            self.rows.restore(&anchor, |&i| Some(i));
            let top = self.rows.position(anchor.key) + anchor.offset;
            if self.expanded == Some(row)
                && (self.rows.position(row) < top || self.rows.position(row + 1) > top + height)
            {
                self.rows.reveal(row);
            }
        }
    }

    fn ui(&mut self, ui: &mut Ui<'_>) {
        let compact = ui.viewport().width < 640.;
        let colors = ui.theme().colors;
        let page = Panel::column()
            .width(0.)
            .grow()
            .max_width(880.)
            .margin_xy(if compact { 12. } else { 32. }, 24.)
            .gap(18.);
        ui.panel(page, |ui| {
            let header = if compact {
                Panel::column()
            } else {
                Panel::row()
            };
            ui.panel(header.gap(12.).justify(Justify::SpaceBetween), |ui| {
                ui.panel(Panel::column().gap(4.), |ui| {
                    ui.heading("Build history");
                    ui.caption("100,000 simulated builds");
                });
                ui.panel(Panel::row().gap(6.).wrap(), |ui| {
                    if ui.button_ref("Latest").clicked() {
                        self.rows.scroll_to(0);
                    }
                    if ui
                        .enabled(self.expanded.is_some(), |ui| ui.button_ref("Expanded"))
                        .clicked()
                        && let Some(row) = self.expanded
                    {
                        self.rows.scroll_to(row);
                    }
                    if ui.button_ref("Oldest").clicked() {
                        self.rows.scroll_to(COUNT - 1);
                    }
                });
            });
            let body = Panel::column()
                .background(colors.surface)
                .border(1., colors.border)
                .radius(12.)
                .padding(12.)
                .gap(10.);
            ui.panel(body, |ui| {
                let height = (ui.viewport().height - if compact { 248. } else { 198. })
                    .clamp(160., 960.) as f32;
                let expanded = self.expanded;
                let mut toggle = None;
                let range = self.rows.show_keyed_ref(
                    ui,
                    "builds",
                    height,
                    |i| COUNT - i,
                    |ui, row, number| {
                        if build_row(ui, number, expanded == Some(row), compact).clicked() {
                            toggle = Some(row);
                        }
                    },
                );
                if let Some(row) = toggle {
                    self.toggle(row, range.offset, f64::from(height));
                    ui.request_repaint();
                }
                ui.separator();
                let first = self.rows.index_at(range.offset).unwrap_or(0);
                ui.panel(
                    Panel::row().justify(Justify::SpaceBetween).gap(8.).wrap(),
                    |ui| {
                        ui.caption(format!("Top build  #{}", COUNT - first));
                        ui.caption(format!("{} rows mounted", range.rows.len()));
                    },
                );
            });
        });
    }
}

fn build_row(ui: &mut Ui<'_>, number: usize, open: bool, compact: bool) -> Response {
    let colors = ui.theme().colors;
    let caption = ui.theme().caption;
    let failed = (COUNT - number) % 7 == 1;
    let show_duration = ui.viewport().width >= 384.;
    let seconds = 40 + (number * 73) % 420;
    let duration = || format!("{}m {:02}s", seconds / 60, seconds % 60);
    let workflow = WORKFLOWS[(COUNT - number) % WORKFLOWS.len()];
    let name = format!("Build {number}");
    let props = SemanticProperties::default()
        .named(name)
        .value(SemanticValue::Selected(open))
        .described(workflow);
    ui.region_ref(
        "build",
        Panel::column(),
        SemanticRole::Selectable,
        props,
        |ui, response| {
            let fill = if open || response.pressed() {
                colors.selection
            } else if response.hovered() {
                colors.raised
            } else {
                colors.surface
            };
            let mut box_style = Panel::column().background(fill).radius(8.);
            if response.has_focus() {
                box_style = box_style.border(2., colors.focus);
            }
            ui.panel(box_style, |ui| {
                let row = Panel::row()
                    .height(CLOSED - 4.)
                    .padding_xy(10., 0.)
                    .gap(if compact { 8. } else { 14. });
                ui.panel(row, |ui| {
                    let indicator = Panel::row()
                        .width(24.)
                        .height(24.)
                        .radius(6.)
                        .justify(Justify::Center)
                        .background(if open { colors.accent } else { colors.raised });
                    ui.panel(indicator, |ui| {
                        ui.add(
                            Label::borrowed(if open { "−" } else { "+" })
                                .font(Font::new(17., 600))
                                .color(if open { colors.on_accent } else { colors.text }),
                        );
                    });
                    let id = Label::new(format!("#{number}")).font(Font::new(15., 650));
                    if compact {
                        ui.panel(Panel::column().width(0.).grow(), |ui| {
                            ui.add(id.ellipsize());
                            ui.add(
                                Label::borrowed(workflow)
                                    .font(caption)
                                    .color(colors.muted)
                                    .ellipsize(),
                            );
                        });
                    } else {
                        ui.panel(Panel::column().width(94.), |ui| {
                            ui.add(id);
                        });
                        ui.add(Label::borrowed(workflow).grow().ellipsize());
                    }
                    let (status, ink, tint) = if failed {
                        ("Failed", colors.danger, Color::rgb(0xffe7ec))
                    } else {
                        ("Passed", Color::rgb(0x136748), Color::rgb(0xdff5ec))
                    };
                    ui.panel(
                        Panel::row()
                            .width(72.)
                            .height(26.)
                            .radius(13.)
                            .justify(Justify::Center)
                            .background(tint),
                        |ui| {
                            ui.add(Label::borrowed(status).font(Font::new(13., 650)).color(ink));
                        },
                    );
                    if show_duration {
                        ui.panel(Panel::column().width(54.), |ui| {
                            ui.add(
                                Label::new(duration())
                                    .font(caption)
                                    .align(Align::End)
                                    .color(colors.muted),
                            );
                        });
                    }
                });
                if open {
                    ui.panel(
                        Panel::column()
                            .height(OPEN - CLOSED)
                            .padding_xy(if compact { 12. } else { 48. }, 6.)
                            .gap(3.),
                        |ui| {
                            let detail = if failed {
                                "Timeout during artifact upload"
                            } else {
                                "All checks passed"
                            };
                            ui.add(Label::new(detail).ellipsize().font(Font::new(14., 600)));
                            let agent = if number.is_multiple_of(2) {
                                "Linux"
                            } else {
                                "Windows"
                            };
                            let info = if show_duration {
                                format!("{agent}  /  main  /  job {number}")
                            } else {
                                format!("{agent}  /  main  /  {}", duration())
                            };
                            ui.add(
                                Label::new(info)
                                    .font(caption)
                                    .color(colors.muted)
                                    .ellipsize(),
                            );
                        },
                    );
                }
            });
        },
    )
    .0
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
    let mut history = History::new()?;
    let mut options = WindowOptions::new("Build history");
    options.size = Size::new(920., 680.);
    run_with(options, context(), move |ui| history.ui(ui))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use zest::widgets::testing::{Harness, Query};

    #[test]
    fn expand_anchor_jump_and_resize_the_virtual_history() -> Result {
        let mut app = Harness::new(
            context(),
            FrameInput::new(920., 680.),
            History::new()?,
            History::ui,
        )?;
        assert!(app.frame().layout.boxes().len() < 280);
        app.find_visible(Query::new().named("Timeout during artifact upload"))?;
        app.state.rows.scroll_to(50_000);
        app.advance(Duration::from_millis(20))?;
        let top = app
            .find_visible(Query::new().named("Build 50000"))?
            .bounds();
        app.find_visible(Query::new().named("Build 49999"))?
            .click()?;
        assert_eq!(app.state.expanded, Some(50_001));
        assert_eq!(app.state.rows.row_height(1), Some(CLOSED));
        assert_eq!(app.state.rows.row_height(50_001), Some(OPEN));
        assert_eq!(
            app.find_visible(Query::new().named("Build 50000"))?
                .bounds(),
            top
        );

        app.find_visible(Query::new().named("Oldest"))?.click()?;
        app.find_visible(Query::new().named("Build 1"))?;
        app.find_visible(Query::new().named("Expanded"))?.click()?;
        app.find_visible(Query::new().named("Build 49999"))?
            .focus()?;
        app.key(Key::Space)?;
        assert_eq!(app.state.expanded, None);
        assert_eq!(
            app.state.rows.position(COUNT),
            COUNT as f64 * f64::from(CLOSED)
        );

        app.resize(Size::new(0., 0.), ScaleFactor::default())?;
        app.resize(Size::new(360., 800.), ScaleFactor::new(1.25)?)?;
        app.find_visible(Query::new().named("Latest"))?.click()?;
        app.find_visible(Query::new().named("Build 100000"))?
            .tap()?;
        assert_eq!(app.state.expanded, Some(0));
        app.find_visible(Query::new().named("All checks passed"))?;
        assert_eq!(
            app.frame().layout.boxes()[0].scroll.max_offset,
            Point::new(0., 0.)
        );
        assert!(app.frame().layout.boxes().len() < 280);
        app.find_visible(Query::new().named("Linux  /  main  /  7m 20s"))?;
        app.find_visible(Query::new().named("Oldest"))?.click()?;
        app.find_visible(Query::new().named("Build 1"))?.tap()?;
        assert_eq!(app.state.expanded, Some(COUNT - 1));
        app.find_visible(Query::new().named("Windows  /  main  /  1m 53s"))?;
        Ok(())
    }
}
