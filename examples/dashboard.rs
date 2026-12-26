//! Run with `cargo run --example dashboard --features desktop,extras`.
//! Resize, change the time range or switch between the chart and raw samples.
use zest::{
    desktop::Result,
    extras::{Column, Plot, Table},
    prelude::*,
};

const RATE: usize = 120;
const ROW_HEIGHT: f32 = 32.;

struct Readings {
    minutes: usize,
    chart: Plot,
    peak_index: usize,
    readings: [String; 3],
}

impl Readings {
    fn new(minutes: usize) -> Self {
        // At 120 readings per second the long view contains 108,000 samples.
        // Generate and index them once per range change.
        let count = minutes * 60 * RATE;
        let samples: Vec<_> = (0..count)
            .map(|i| {
                let t = (count - i) as f64 / RATE as f64;
                64. + 8. * (t / 11.).sin()
                    + 5. * (t / 3.).cos()
                    + 36. * (-((t % 93. - 42.) / 6.).powi(2)).exp()
                    + if (count - i) % 13_927 == 2_091 {
                        47.
                    } else {
                        0.
                    }
            })
            .collect();
        let mean = samples.iter().sum::<f64>() / count as f64;
        let (peak_index, peak) = samples
            .iter()
            .copied()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap_or_default();
        let slow = samples.iter().filter(|&&v| v > 90.).count();
        Self {
            minutes,
            chart: Plot::new(samples),
            peak_index,
            readings: [
                format!("{mean:.1} ms"),
                format!("{peak:.1} ms"),
                format!("{:.1}%", 100. * slow as f64 / count as f64),
            ],
        }
    }
}

struct Dashboard {
    data: Readings,
    rows: ListLayout,
    table: Table<usize>,
    show_rows: bool,
    visible_selection_height: Option<f32>,
}

impl Dashboard {
    fn new(minutes: usize) -> Result<Self> {
        let data = Readings::new(minutes);
        let rows = ListLayout::fixed(data.chart.values().len(), ROW_HEIGHT)
            .ok_or("invalid sample list size")?;
        Ok(Self {
            data,
            rows,
            table: Table::new(
                "Reading",
                [
                    Column::new("Sample"),
                    Column::new("Age (s)").weight(1.1),
                    Column::new("Time (ms)"),
                ],
            ),
            show_rows: false,
            visible_selection_height: None,
        })
    }

    fn change_range(&mut self, minutes: usize) -> bool {
        let next = Readings::new(minutes);
        if !self.rows.resize_fixed(next.chart.values().len()) {
            return false;
        }
        self.data = next;
        self.table.select(None);
        self.visible_selection_height = None;
        self.rows.scroll_to(0);
        true
    }

    fn reveal_selection(&mut self) {
        let selected = self.data.chart.selection().map(|(i, _)| i);
        self.table.select(selected.map(|i| i + 1));
        if let Some(i) = selected {
            self.rows.reveal(i);
        }
    }

    fn samples(&mut self, ui: &mut Ui<'_>, height: f32) {
        let values = self.data.chart.values();
        let header = ui.theme().control_height;
        let visible = ((height - header) / ROW_HEIGHT).floor().max(1.);
        let body = visible * ROW_HEIGHT;
        // Keep a visible selection in view on resize. A user who has scrolled
        // away from it should stay at their current position.
        if self.visible_selection_height.is_some_and(|old| body < old)
            && let Some(&number) = self.table.selected()
        {
            self.rows.reveal(number - 1);
        }
        let response = self.table.show(
            ui,
            "samples",
            header + body,
            &mut self.rows,
            |i| i + 1,
            |ui, &number, column| {
                let i = number - 1;
                let cell = match column {
                    0 => number.to_string(),
                    1 => format!("{:.3}", (values.len() - i) as f64 / RATE as f64),
                    _ => format!("{:.2}", values[i]),
                };
                ui.add(Label::new(cell).font(ui.theme().caption).ellipsize().grow());
            },
        );
        let top = response.range.offset;
        self.visible_selection_height = self.table.selected().and_then(|&number| {
            (self.rows.position(number - 1) >= top
                && self.rows.position(number) <= top + f64::from(body))
            .then_some(body)
        });
        if response.selection_changed {
            self.data
                .chart
                .set_selection(self.table.selected().map(|&number| number - 1));
        }
    }

    fn ui(&mut self, ui: &mut Ui<'_>) {
        let colors = ui.theme().colors;
        let compact = ui.viewport().width < 620.;
        let content = Panel::column()
            .width(0.)
            .grow()
            .max_width(1040.)
            .margin_xy(if compact { 16. } else { 32. }, 24.)
            .gap(16.);
        ui.panel(content, |ui| {
            let header = if compact {
                Panel::column()
            } else {
                Panel::row()
            };
            ui.panel(header.justify(Justify::SpaceBetween).gap(12.), |ui| {
                ui.panel(Panel::column().gap(4.), |ui| {
                    ui.heading("Request latency");
                    ui.caption("Checkout API  /  simulated 120 Hz");
                });
                ui.panel(Panel::row().wrap().gap(6.), |ui| {
                    for (minutes, label) in [(1, "1 min"), (5, "5 min"), (15, "15 min")] {
                        let select = Button::borrowed(label).selected(self.data.minutes == minutes);
                        let response = ui.add_keyed(minutes, select);
                        if response.clicked() && self.data.minutes != minutes {
                            if !self.change_range(minutes) {
                                ui.report_invalid_widget(&response.id, "sample list size");
                                return;
                            }
                            ui.request_repaint();
                        }
                    }
                });
            });

            let surface = |panel: Panel| {
                panel
                    .background(colors.surface)
                    .border(1., colors.border)
                    .radius(12.)
            };
            let (columns, tile): (&'static [Track], Panel) = if compact {
                let row = Panel::row()
                    .justify(Justify::SpaceBetween)
                    .padding_xy(18., 10.)
                    .min_height(56.);
                (&[Track::Fr(1.)], row)
            } else {
                let column = Panel::column().padding(18.).gap(6.).min_height(100.);
                (&[Track::Fr(1.); 3], column)
            };
            ui.panel(Panel::grid(columns, &[]).gap(12.), |ui| {
                let labels = ["Average", "Peak", "Over 90 ms"];
                for (label, value) in labels.into_iter().zip(&self.data.readings) {
                    ui.panel_with_ref(label, surface(tile), |ui, _| {
                        ui.caption(label);
                        ui.add(Label::borrowed(value).heading().ellipsize());
                    });
                }
            });

            ui.panel(surface(Panel::column().padding(18.).gap(12.)), |ui| {
                let toolbar = if compact {
                    Panel::column()
                } else {
                    Panel::row()
                        .align(Align::Center)
                        .justify(Justify::SpaceBetween)
                };
                ui.panel(toolbar.gap(6.), |ui| {
                    ui.label_ref("Response time (ms)");
                    ui.panel(Panel::row().wrap().gap(6.), |ui| {
                        if ui.button_ref("Show peak").clicked() {
                            self.data.chart.set_selection(Some(self.data.peak_index));
                            if self.show_rows {
                                self.reveal_selection();
                            }
                        }
                        let switch = if self.show_rows { "Chart" } else { "Samples" };
                        if ui.add_keyed_ref("view", Button::borrowed(switch)).clicked() {
                            self.show_rows = !self.show_rows;
                            ui.request_repaint();
                            if self.show_rows {
                                self.reveal_selection();
                            }
                        }
                    });
                });
                let fraction = if compact { 0.27 } else { 0.33 };
                let height = (ui.viewport().height as f32 * fraction).clamp(136., 320.);
                if self.show_rows {
                    self.samples(ui, height + 30.);
                } else {
                    self.data.chart.show(ui, "Latency samples", height);
                    ui.panel(Panel::row().justify(Justify::SpaceBetween), |ui| {
                        ui.caption(format!("{} min ago", self.data.minutes));
                        ui.caption("Now");
                    });
                }
            });
            ui.caption(if self.show_rows {
                "Select a row to highlight it on the chart. Use Home or End to jump."
            } else {
                "Click the chart, then use the arrow keys, Home or End."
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
    let mut dashboard = Dashboard::new(5)?;
    run_with(
        WindowOptions::new("Latency monitor"),
        context(),
        move |ui| dashboard.ui(ui),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use zest::widgets::testing::{Harness, Query};

    #[test]
    fn table_and_chart_share_source_indices_without_mounting_all_readings() -> Result {
        let mut app = Harness::new(
            context(),
            FrameInput::new(960., 720.),
            Dashboard::new(15)?,
            Dashboard::ui,
        )?;
        app.find_visible(Query::new().named("Show peak"))?.click()?;
        let peak = app.state.data.peak_index + 1;
        app.find_visible(Query::new().named("Samples"))?.click()?;
        assert_eq!(app.state.table.selected(), Some(&peak));
        assert_eq!(app.state.rows.len(), 108_000);
        assert!(app.frame().layout.boxes().len() < 220);
        // The mounted sample rows are a small window onto the full dataset.
        // Check the actual scrolling container independently of its tree depth.
        assert!(app.frame().layout.scrollable_boxes().any(|node| {
            node.scroll.max_offset.y > 100_000. * f64::from(ROW_HEIGHT) && node.scroll.offset.y > 0.
        }));
        app.find_visible(Query::new().named(&format!("Reading {peak}")))?
            .click()?;
        app.key(Key::End)?;
        app.find_visible(Query::new().named("Reading 108000"))?;
        assert_eq!(app.state.table.selected(), Some(&108_000));
        app.resize(Size::new(1400., 760.), ScaleFactor::default())?;
        app.resize(Size::new(620., 580.), ScaleFactor::default())?;
        app.find_visible(Query::new().named("Reading 108000"))?;
        assert_eq!(
            app.frame().layout.boxes()[0].scroll.max_offset,
            Point::new(0., 0.)
        );
        app.state.rows.scroll_to(0);
        app.advance(std::time::Duration::from_millis(20))?;
        app.resize(Size::new(620., 440.), ScaleFactor::default())?;
        app.find_visible(Query::new().named("Reading 1"))?;
        assert_eq!(app.state.data.chart.selection().map(|s| s.0), Some(107_999));
        app.find_visible(Query::new().named("Chart"))?.click()?;
        app.find_visible(Query::new().named("Latency samples"))?;
        assert_eq!(app.state.data.chart.selection().map(|s| s.0), Some(107_999));
        app.resize(Size::new(360., 820.), ScaleFactor::new(1.25)?)?;
        app.find_visible(Query::new().named("Samples"))?.click()?;
        app.find_visible(Query::new().named("Reading 108000"))?;
        app.find_visible(Query::new().named("1 min"))?.click()?;
        assert_eq!(app.state.rows.len(), 7_200);
        assert_eq!(app.state.table.selected(), None);
        app.find_visible(Query::new().named("Reading 1"))?;
        app.find_visible(Query::new().named("Reading 2"))?.click()?;
        assert_eq!(app.state.data.chart.selection().map(|s| s.0), Some(1));
        assert_eq!(
            app.frame().layout.boxes()[0].scroll.max_offset,
            Point::new(0., 0.)
        );
        Ok(())
    }

    #[test]
    fn dashboard_reflows_and_preserves_range_across_resize() -> Result {
        let mut app = Harness::new(
            context(),
            FrameInput::new(1400., 760.),
            Dashboard::new(5)?,
            Dashboard::ui,
        )?;
        let wide = app
            .find_visible(Query::new().named("Latency samples"))?
            .bounds()
            .ok_or("missing chart")?;
        assert!(wide.size.width <= 1040. && wide.size.width > 950.);
        let average = app
            .find_visible(Query::new().named("Average"))?
            .bounds()
            .ok_or("missing average")?;
        let peak = app
            .find_visible(Query::new().named("Peak"))?
            .bounds()
            .ok_or("missing peak")?;
        assert_eq!(average.origin.y, peak.origin.y);
        app.find_visible(Query::new().named("15 min"))?.click()?;
        assert_eq!(app.state.data.minutes, 15);
        assert_eq!(app.state.data.chart.values().len(), 108_000);
        assert!(app.frame().stats.primitives < 5_000);
        app.resize(Size::new(0., 0.), ScaleFactor::default())?;
        app.resize(Size::new(360., 820.), ScaleFactor::new(1.25)?)?;
        let narrow = app
            .find_visible(Query::new().named("Latency samples"))?
            .bounds()
            .ok_or("missing narrow chart")?;
        assert!(narrow.size.width > 250. && narrow.size.width < 330.);
        app.find_visible(Query::new().named("Now"))?;
        assert_eq!(
            app.frame().layout.boxes()[0].scroll.max_offset,
            Point::new(0., 0.)
        );
        let average = app
            .find_visible(Query::new().named("Average"))?
            .bounds()
            .ok_or("missing average")?;
        let peak = app
            .find_visible(Query::new().named("Peak"))?
            .bounds()
            .ok_or("missing peak")?;
        assert!(peak.origin.y > average.origin.y);
        assert_eq!(app.state.data.minutes, 15);
        app.find_visible(Query::new().named("Show peak"))?.click()?;
        let (index, value) = app
            .state
            .data
            .chart
            .selection()
            .ok_or("peak not selected")?;
        assert_eq!(index, app.state.data.peak_index);
        assert!(app.state.data.chart.values().iter().all(|&v| v <= value));
        app.find_visible(Query::new().named("1 min"))?.click()?;
        assert_eq!(app.state.data.minutes, 1);
        assert!(app.state.data.chart.selection().is_none());
        Ok(())
    }
}
