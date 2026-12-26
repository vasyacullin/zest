//! Run with `cargo run --example bulk_selection --features desktop`.
//! Choose runners, jump to the end of the fleet and toggle the whole group
//! with a click, a tap or Space. Only visible rows and overscan are built.
use std::{collections::HashSet, fmt::Write};
use zest::{desktop::Result, prelude::*};

const COUNT: usize = 100_000;

// A global selection plus the IDs whose state differs. Selecting the whole
// fleet never builds or visits 100,000 checkboxes.
struct Selection {
    all: bool,
    exceptions: HashSet<usize>,
}

impl Selection {
    fn count(&self) -> usize {
        if self.all {
            COUNT - self.exceptions.len()
        } else {
            self.exceptions.len()
        }
    }

    fn contains(&self, id: usize) -> bool {
        self.all ^ self.exceptions.contains(&id)
    }

    fn set(&mut self, id: usize, selected: bool) {
        if selected == self.all {
            self.exceptions.remove(&id);
        } else {
            self.exceptions.insert(id);
        }
    }
}

struct Fleet {
    rows: ListLayout,
    selection: Selection,
    label: String,
}

impl Fleet {
    fn new() -> Result<Self> {
        Ok(Self {
            rows: ListLayout::fixed(COUNT, 48.).ok_or("invalid runner list")?,
            selection: Selection {
                all: false,
                exceptions: HashSet::from([1, 3, 4]),
            },
            label: String::with_capacity(32),
        })
    }

    fn ui(&mut self, ui: &mut Ui<'_>) {
        let compact = ui.viewport().width < 600.;
        let theme = ui.theme();
        let colors = theme.colors;
        let page = Panel::column()
            .width(0.)
            .grow()
            .max_width(840.)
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
                    ui.add(Label::borrowed("Build runners").heading());
                    ui.add(
                        Label::borrowed("100,000 simulated machines")
                            .font(theme.caption)
                            .color(colors.muted),
                    );
                });
                ui.panel(Panel::row().gap(8.).wrap(), |ui| {
                    if ui.button_ref("First").clicked() {
                        self.rows.scroll_to(0);
                    }
                    if ui.button_ref("Last").clicked() {
                        self.rows.scroll_to(COUNT - 1);
                    }
                });
            });

            let body = Panel::column()
                .padding(12.)
                .gap(8.)
                .background(colors.surface)
                .border(1., colors.border)
                .radius(12.);
            ui.panel(body, |ui| {
                ui.panel(
                    Panel::row()
                        .padding_xy(8., 0.)
                        .gap(8.)
                        .justify(Justify::SpaceBetween),
                    |ui| {
                        let mut state = CheckState::from_counts(self.selection.count(), COUNT);
                        if ui.checkbox_state(&mut state, "Select all").changed() {
                            self.selection.all = state == CheckState::Checked;
                            self.selection.exceptions.clear();
                        }
                        self.label.clear();
                        let _ = write!(self.label, "{} selected", self.selection.count());
                        ui.add(
                            Label::borrowed(&self.label)
                                .font(Font::new(14., 600))
                                .color(colors.muted)
                                .ellipsize(),
                        );
                    },
                );
                ui.separator();
                // Round the header and toolbar up so fractional glyph metrics
                // don't create a second scrollbar on the page.
                let reserved = if compact { 253. } else { 203. };
                let height = (ui.viewport().height - reserved).clamp(144., 960.) as f32;
                self.rows.show_keyed_ref(
                    ui,
                    "runners",
                    height,
                    |row| row + 1,
                    |ui, _, id| {
                        self.label.clear();
                        let _ = write!(self.label, "Runner {id:06}");
                        let selected = self.selection.contains(id);
                        let mut state = CheckState::from(selected);
                        let row = Panel::row()
                            .height(44.)
                            .padding_xy(8., 0.)
                            .radius(7.)
                            .justify(Justify::SpaceBetween)
                            .gap(8.);
                        let row = if selected {
                            row.background(colors.selection)
                        } else {
                            row
                        };
                        ui.panel(row, |ui| {
                            ui.panel(Panel::column().width(160.), |ui| {
                                if ui.checkbox_state(&mut state, self.label.as_str()).changed() {
                                    self.selection.set(id, state == CheckState::Checked);
                                    // The group count and row background were already declared.
                                    ui.request_repaint();
                                }
                            });
                            let system = ["Linux", "Windows", "macOS"][id % 3];
                            if !compact {
                                let region =
                                    ["Dublin", "Mumbai", "Seoul", "Toronto", "Sydney"][id % 5];
                                let cores = ["4 cores", "8 cores", "16 cores", "32 cores"][id % 4];
                                ui.panel(Panel::column().width(96.), |ui| {
                                    ui.add(Label::borrowed(region).color(colors.muted));
                                });
                                ui.panel(Panel::column().width(70.), |ui| {
                                    ui.add(Label::borrowed(cores).color(colors.muted));
                                });
                            }
                            ui.panel(Panel::column().width(0.).grow().max_width(78.), |ui| {
                                ui.add(
                                    Label::borrowed(system)
                                        .font(Font::new(13., 600))
                                        .align(Align::End)
                                        .ellipsize(),
                                );
                            });
                        });
                    },
                );
            });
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
    let mut fleet = Fleet::new()?;
    let mut options = WindowOptions::new("Build runners");
    options.size = Size::new(920., 680.);
    run_with(options, context(), move |ui| fleet.ui(ui))
}

#[cfg(test)]
mod tests {
    use super::*;
    use zest::widgets::testing::{Harness, Query};

    #[test]
    fn bulk_selection_survives_jumps_and_individual_exceptions() -> Result {
        let mut app = Harness::new(
            context(),
            FrameInput::new(920., 680.),
            Fleet::new()?,
            Fleet::ui,
        )?;
        let group = Query::new()
            .role(SemanticRole::Checkbox)
            .named("Select all");
        app.find_visible(group.value(&SemanticValue::Mixed))?
            .click()?;
        assert_eq!(app.state.selection.count(), COUNT);
        assert!(app.state.selection.exceptions.is_empty());
        app.find_visible(Query::new().named("Last"))?.click()?;
        app.find_visible(
            Query::new()
                .named("Runner 100000")
                .value(&SemanticValue::Checked(true)),
        )?
        .focus()?;
        app.key(Key::Space)?;
        app.find_visible(Query::new().named("99999 selected"))?;
        assert_eq!(app.state.selection.exceptions.len(), 1);
        app.find_visible(Query::new().named("First"))?.click()?;
        app.find_visible(
            Query::new()
                .named("Runner 000001")
                .value(&SemanticValue::Checked(true)),
        )?;
        app.find_visible(group.value(&SemanticValue::Mixed))?
            .activate()?;
        app.find_visible(group.value(&SemanticValue::Checked(true)))?
            .tap()?;
        app.find_visible(Query::new().named("0 selected"))?;
        assert!(!app.state.selection.contains(COUNT));
        assert!(app.frame().layout.boxes().len() < 160);
        assert_eq!(
            app.frame().layout.boxes()[0].scroll.max_offset,
            Point::new(0., 0.)
        );
        Ok(())
    }

    #[test]
    fn compact_layout_recovers_from_minimize_and_keeps_the_group_in_sync() -> Result {
        let mut app = Harness::new(context(), FrameInput::new(0., 0.), Fleet::new()?, Fleet::ui)?;
        app.resize(Size::new(320., 690.), ScaleFactor::new(1.25)?)?;
        app.find_visible(Query::new().named("3 selected"))?;
        app.find_visible(Query::new().named("Runner 000001"))?
            .tap()?;
        app.find_visible(Query::new().named("2 selected"))?;
        app.find_visible(Query::new().named("Last"))?.tap()?;
        app.find_visible(Query::new().named("Runner 100000"))?
            .tap()?;
        app.find_visible(Query::new().named("3 selected"))?;
        assert_eq!(
            app.frame().layout.boxes()[0].scroll.max_offset,
            Point::new(0., 0.)
        );
        assert!(app.frame().layout.boxes().len() < 110);
        for width in [320., 360., 599., 600., 920.] {
            app.resize(Size::new(width, 700.5), ScaleFactor::new(1.5)?)?;
            assert_eq!(
                app.frame().layout.boxes()[0].scroll.max_offset,
                Point::new(0., 0.)
            );
        }
        Ok(())
    }
}
