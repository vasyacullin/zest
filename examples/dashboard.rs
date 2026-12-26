//! Run with `cargo run --example dashboard --features desktop,extras`.
//! Resize the window or change the time range to explore the simulated data.
use zest::{desktop::Result, extras::Plot, prelude::*};

struct Dashboard {
    minutes: usize,
    chart: Plot,
    readings: [String; 3],
}

impl Dashboard {
    fn new(minutes: usize) -> Self {
        // One synthetic reading per second. Recompute only on range changes.
        let count = minutes * 60;
        let samples: Vec<_> = (0..count)
            .map(|i| {
                let t = (count - i) as f64;
                64. + 8. * (t / 11.).sin()
                    + 5. * (t / 3.).cos()
                    + 36. * (-((t % 93. - 42.) / 6.).powi(2)).exp()
            })
            .collect();
        let mean = samples.iter().sum::<f64>() / count as f64;
        let peak = samples.iter().copied().fold(0., f64::max);
        let slow = samples.iter().filter(|&&v| v > 90.).count();
        Self {
            minutes,
            chart: Plot::new(samples),
            readings: [
                format!("{mean:.1} ms"),
                format!("{peak:.1} ms"),
                format!("{:.1}%", 100. * slow as f64 / count as f64),
            ],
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
                    ui.caption("Checkout API  /  simulated traffic");
                });
                ui.panel(Panel::row().wrap().gap(6.), |ui| {
                    for (minutes, label) in [(1, "1 min"), (5, "5 min"), (15, "15 min")] {
                        let select = Button::new(label).selected(self.minutes == minutes);
                        if ui.add_keyed(minutes, select).clicked() && self.minutes != minutes {
                            *self = Self::new(minutes);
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
                for (label, value) in labels.into_iter().zip(&self.readings) {
                    ui.panel_with(label, surface(tile), |ui, _| {
                        ui.caption(label);
                        ui.add(Label::new(value).heading().ellipsize());
                    });
                }
            });

            ui.panel(surface(Panel::column().padding(18.).gap(12.)), |ui| {
                ui.label("Response time in milliseconds");
                let fraction = if compact { 0.30 } else { 0.34 };
                let height = (ui.viewport().height as f32 * fraction).clamp(136., 320.);
                self.chart.show(ui, "Latency samples", height);
                ui.panel(Panel::row().justify(Justify::SpaceBetween), |ui| {
                    ui.caption(format!("{} min ago", self.minutes));
                    ui.caption("Now");
                });
            });
            ui.caption("Click the chart and use the arrow keys to inspect adjacent readings.");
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
    let mut dashboard = Dashboard::new(5);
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
    fn dashboard_reflows_and_preserves_range_across_resize() -> Result {
        let mut app = Harness::new(
            context(),
            FrameInput::new(1400., 760.),
            Dashboard::new(5),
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
        assert_eq!(app.state.minutes, 15);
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
        assert_eq!(app.state.minutes, 15);
        app.find_visible(Query::new().named("1 min"))?.click()?;
        assert_eq!(app.state.minutes, 1);
        Ok(())
    }
}
