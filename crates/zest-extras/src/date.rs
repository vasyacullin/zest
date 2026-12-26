use zest_widgets::prelude::*;

pub use chrono::NaiveDate as Date;
use chrono::{Datelike, Months};

/// Monday-first Gregorian calendar. A second click completes a range.
pub struct DatePicker {
    month: Date,
    range: bool,
    start: Option<Date>,
    end: Option<Date>,
}
impl DatePicker {
    /// Show the month containing `month` with no initial selection.
    pub fn new(month: Date) -> Self {
        Self {
            month: month.with_day(1).unwrap(),
            range: false,
            start: None,
            end: None,
        }
    }
    /// Require two selections to complete an inclusive date range.
    pub fn range(mut self) -> Self {
        self.range = true;
        self
    }
    /// Return both endpoints in chronological order, or `None` while incomplete.
    /// A single selected day has two identical endpoints.
    pub fn selection(&self) -> Option<(Date, Date)> {
        Some((self.start?, self.end?))
    }
    /// Discard both endpoints while keeping the displayed month.
    pub fn clear(&mut self) {
        self.start = None;
        self.end = None;
    }
    /// Navigate to the date and select it. In range mode a third selection
    /// starts a new range.
    pub fn select(&mut self, date: Date) {
        self.month = date.with_day(1).unwrap();
        if self.range
            && let Some(first) = self.start
            && self.end.is_none()
        {
            self.start = Some(first.min(date));
            self.end = Some(first.max(date));
        } else {
            self.start = Some(date);
            self.end = (!self.range).then_some(date);
        }
    }
    /// Show the calendar and report a day click. Month navigation alone returns `false`.
    pub fn show(&mut self, ui: &mut Ui<'_>, key: impl ToString) -> bool {
        ui.push_id(key, |ui| {
            let mut changed = false;
            ui.row(|ui| {
                let previous = self.month.checked_sub_months(Months::new(1));
                let next = self.month.checked_add_months(Months::new(1));
                if ui
                    .add_enabled(previous.is_some(), Button::new("‹").named("Previous month"))
                    .clicked()
                    && let Some(m) = previous
                {
                    self.month = m;
                    ui.request_repaint();
                }
                ui.add(
                    Label::new(self.month.format("%B %Y").to_string())
                        .align(Align::Center)
                        .grow(),
                );
                if ui
                    .add_enabled(next.is_some(), Button::new("›").named("Next month"))
                    .clicked()
                    && let Some(m) = next
                {
                    self.month = m;
                    // The heading above was already emitted in this frame.
                    ui.request_repaint();
                }
            });
            ui.panel(Panel::grid(&[Track::Fr(1.); 7], &[]).gap(2.), |ui| {
                for day in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"] {
                    ui.add_keyed(day, Label::new(day).align(Align::Center));
                }
                for i in 0..self.month.weekday().num_days_from_monday() {
                    ui.panel_with(format!("empty{i}"), Panel::column(), |_, _| {});
                }
                for day in 1..=31 {
                    let Some(date) = self.month.with_day(day) else {
                        break;
                    };
                    let selected = self.start == Some(date)
                        || self
                            .selection()
                            .is_some_and(|(a, b)| (a..=b).contains(&date));
                    if ui
                        .add_keyed(
                            date,
                            Button::new(day.to_string())
                                .selected(selected)
                                .align(Align::Center)
                                .named(date.to_string()),
                        )
                        .clicked()
                    {
                        self.select(date);
                        changed = true;
                    }
                }
            });
            if changed {
                ui.request_repaint();
            }
            changed
        })
    }
}
