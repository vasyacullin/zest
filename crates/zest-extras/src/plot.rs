use std::sync::Arc;
use zest_widgets::prelude::*;

mod series;
use series::Series;

/// An equally spaced series. Click or drag to inspect samples, use arrows for
/// precise navigation. Home and End select the first and last finite samples.
/// Non-finite values break the line.
///
/// Dense plots retain the extrema of each horizontal group. The visible
/// geometry depends on the viewport and DPI. Selection always addresses the
/// original series, including readings omitted from the simplified line.
#[derive(Clone, Default)]
pub struct Plot {
    series: Series,
    bars: bool,
    selected: Option<usize>,
}

impl Plot {
    /// Index a series in linear time. Keep the plot between frames to reuse
    /// its range and levels of detail.
    pub fn new(values: impl Into<Arc<[f64]>>) -> Self {
        Self {
            series: Series::new(values.into()),
            ..Self::default()
        }
    }

    /// Draw bars from zero. Dense groups preserve positive and negative peaks.
    pub fn bars(mut self) -> Self {
        self.bars = true;
        self
    }

    /// Replace the series, retaining the selected index if it is still finite.
    /// Passing the same shared slice again skips rebuilding the index.
    pub fn set_values(&mut self, values: impl Into<Arc<[f64]>>) {
        let values = values.into();
        if !Arc::ptr_eq(&self.series.values, &values) {
            self.series = Series::new(values);
            self.set_selection(self.selected);
        }
    }

    /// Original readings in source order, including non-finite values.
    pub fn values(&self) -> &[f64] {
        &self.series.values
    }

    /// Highlight one source index. `None`, a missing value or an out-of-range
    /// index clears the selection. Returns whether the selection changed.
    pub fn set_selection(&mut self, index: Option<usize>) -> bool {
        let next = index.filter(|&i| self.values().get(i).is_some_and(|v| v.is_finite()));
        let changed = next != self.selected;
        self.selected = next;
        changed
    }

    /// Selected zero-based source index and its finite value.
    pub fn selection(&self) -> Option<(usize, f64)> {
        let i = self.selected?;
        self.values().get(i).map(|&v| (i, v))
    }

    /// Add the interactive plot and the current sample readout, if any.
    pub fn show(&mut self, ui: &mut Ui<'_>, name: impl Into<String>, height: f32) -> Response {
        let name = name.into();
        let snapshot = self.clone();
        let selected = self.selected;
        let n = self.values().len();
        let mut response = ui.push_id(&name, |ui| {
            ui.canvas(
                &name,
                Style {
                    height: Length::Px(height),
                    shrink: 0.,
                    ..Default::default()
                },
                true,
                move |p, info| snapshot.paint(p, info),
            )
        });
        if let Some((first, last)) = self.series.endpoints {
            if let (Some(rect), Some(pos)) = (response.rect, response.pointer_position())
                && rect.size.width > 0.
                && pos.x.is_finite()
            {
                let i =
                    (((pos.x - rect.origin.x) / rect.size.width * n as f64) as usize).min(n - 1);
                self.set_selection(Some(i));
            } else if response.key_pressed(Key::Home) {
                self.selected = Some(first);
            } else if response.key_pressed(Key::End) {
                self.selected = Some(last);
            } else if response.key_pressed(Key::Left) || response.key_pressed(Key::Right) {
                let forward = !response.key_pressed(Key::Left);
                self.selected = match self.selected {
                    Some(i) => self.series.adjacent(i, forward).or(Some(i)),
                    None => Some(if forward { first } else { last }),
                };
            }
        }
        if selected != self.selected {
            response.mark_changed();
            ui.request_repaint();
        }
        if let Some((i, v)) = self.selection() {
            let label = if v.abs() > 1e8 || (v != 0. && v.abs() < 0.001) {
                format!("{v:.3e}")
            } else {
                format!("{v:.3}")
            };
            ui.add_keyed(
                format!("{name}:sample"),
                Label::new(format!("{}  {label}", i + 1)),
            );
        }
        response
    }

    fn paint(&self, p: &mut Painter<'_>, info: CanvasInfo) -> Result<(), PaintError> {
        let Some((mut min, mut max)) = self.series.limits else {
            return Ok(());
        };
        let b = info.bounds;
        if b.is_empty() {
            return Ok(());
        }
        let c = info.theme.colors;
        let values = self.values();
        let n = values.len();
        if self.bars {
            min = min.min(0.);
            max = max.max(0.);
        }
        let dx = b.size.width / n as f64;
        // Finite data can span more than f64::MAX across zero.
        let factor = if (max - min).is_finite() { 1. } else { 0.5 };
        let (min, max) = (min * factor, max * factor);
        let y = |v: f64| {
            b.origin.y
                + b.size.height
                    * (0.95
                        - 0.9
                            * if max > min {
                                (v * factor - min) / (max - min)
                            } else {
                                0.5
                            })
        };
        let point = |i: usize| Point::new(b.origin.x + dx * (i as f64 + 0.5), y(values[i]));
        let dpi = info.scale.get();
        let window = self.series.visible(b, info.clip, dpi, self.bars);
        let accent = c.accent.linear();
        let focus = c.focus.linear();
        if self.bars {
            let base = y(0.);
            let bar = |p: &mut Painter<'_>, x, width: f64, value, color| {
                let top = y(value);
                p.quad(Quad {
                    bounds: Rect::from_xywh(
                        x - width * 0.5,
                        base.min(top),
                        width,
                        (base - top).abs().max(1.),
                    ),
                    color,
                })
            };
            if window.stride == 1 {
                for i in window.range {
                    if values[i].is_finite() {
                        let color = if self.selected == Some(i) {
                            focus
                        } else {
                            accent
                        };
                        bar(p, point(i).x, dx * 0.8, values[i], color)?;
                    }
                }
                return Ok(());
            }
            let mut highlight = None;
            for (range, group) in window.groups() {
                let width = dx * range.len() as f64;
                let x = b.origin.x + dx * (range.start as f64 + range.len() as f64 * 0.5);
                if let Some(i) = self.selected
                    && range.contains(&i)
                {
                    if range.len() == 1 {
                        bar(p, x, width * 0.8, values[i], focus)?;
                        continue;
                    }
                    highlight = Some(i);
                }
                let low = values[group.low.index];
                let high = values[group.high.index];
                if high > 0. || low >= 0. {
                    bar(p, x, width * 0.8, high, accent)?;
                }
                if low < 0. {
                    bar(p, x, width * 0.8, low, accent)?;
                }
            }
            if let Some(i) = highlight {
                bar(
                    p,
                    point(i).x,
                    (dx * 0.8).max(1. / dpi).min(b.size.width),
                    values[i],
                    focus,
                )?;
            }
        } else if window.stride == 1 {
            let mut last = None;
            for i in window.range {
                if !values[i].is_finite() {
                    last = None;
                    continue;
                }
                let at = point(i);
                if let Some(from) = last {
                    p.line(Line::new(from, at, 2., accent))?;
                }
                let active = self.selected == Some(i);
                if active || n <= 48 {
                    p.circle(
                        at,
                        if active { 5. } else { 2.5 },
                        if active { focus } else { accent },
                    )?;
                }
                last = Some(at);
            }
        } else {
            let mut last = None;
            for (_, group) in window.groups() {
                for sample in group.points() {
                    let at = point(sample.index);
                    if let Some((run, from)) = last
                        && run == sample.run
                    {
                        p.line(Line::new(from, at, 2., accent))?;
                    }
                    last = Some((sample.run, at));
                }
            }
            if let Some(i) = self.selected {
                p.circle(point(i), 5., focus)?;
            }
        }
        Ok(())
    }
}
