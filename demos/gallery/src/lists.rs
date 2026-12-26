//! A fixed-height list with stable row identities and no backing allocation.
use crate::demo::{section, surface};
use zest::prelude::*;

const COUNT: usize = 100_000;

pub struct Records {
    list: ListLayout,
    selected: usize,
    reverse: bool,
}

impl Default for Records {
    fn default() -> Self {
        Self {
            list: ListLayout::fixed(COUNT, 42.0).unwrap(),
            selected: 2,
            reverse: false,
        }
    }
}

impl Records {
    pub fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.panel(surface(ui), |ui| {
            ui.panel(Panel::row().gap(8.0).wrap(), |ui| {
                section(ui, "100,000 samples");
                ui.spacer();
                ui.switch(&mut self.reverse, "Reverse order");
            });
            let reverse = self.reverse;
            let key = |i: usize| if reverse { COUNT - 1 - i } else { i };
            ui.panel(Panel::row().gap(8.0).wrap(), |ui| {
                if ui.button("First").clicked() {
                    self.list.scroll_to(0);
                }
                if ui.button("Selected").clicked() {
                    self.list.scroll_to(key(self.selected));
                }
                if ui.button("Last").clicked() {
                    self.list.scroll_to(COUNT - 1);
                }
                ui.spacer();
                ui.caption(format!("Selected    #{:06}", self.selected + 1));
            });
            ui.separator();
            let tall = ((ui.viewport().height - 380.0) / 42.0)
                .floor()
                .clamp(4.0, 17.0) as f32
                * 42.0;
            let visible = self
                .list
                .show_keyed(ui, "samples", tall, key, |ui, _, sample| {
                    let fraction = ((sample * 73 + 31) % 101) as f32 / 100.0;
                    ui.row(|ui| {
                        if ui
                            .add(
                                Button::new(format!("Sample {:06}", sample + 1))
                                    .selected(self.selected == sample)
                                    .width(160.0),
                            )
                            .clicked()
                        {
                            self.selected = sample;
                        }
                        ui.panel(Panel::column().width(0.0).grow(), |ui| {
                            ui.add(
                                ProgressBar::new(fraction).named(format!("Level {}", sample + 1)),
                            );
                        });
                        ui.panel(Panel::column().width(40.0), |ui| {
                            ui.add(
                                Label::new(format!("{:.0}%", fraction * 100.0))
                                    .align(Align::End)
                                    .font(ui.theme().caption),
                            );
                        });
                    });
                });
            ui.separator();
            ui.caption(format!(
                "{} rows built this frame    /    {} to {} including overscan",
                visible.rows.len(),
                visible.rows.start + 1,
                visible.rows.end
            ));
        });
    }
}
