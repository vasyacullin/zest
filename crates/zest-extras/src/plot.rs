use zest_widgets::prelude::*;

use std::sync::Arc;
/// An equally spaced series. Click or drag to inspect samples, use arrows for
/// precise navigation. Non-finite values break the line.
#[derive(Default)]
pub struct Plot {
    values: Arc<[f64]>,
    bars: bool,
    selected: Option<usize>,
}
impl Plot {
    pub fn new(values: impl Into<Arc<[f64]>>) -> Self {
        Self {
            values: values.into(),
            ..Self::default()
        }
    }
    pub fn bars(mut self) -> Self {
        self.bars = true;
        self
    }
    pub fn set_values(&mut self, values: impl Into<Arc<[f64]>>) {
        self.values = values.into();
        self.selected = self
            .selected
            .filter(|&i| self.values.get(i).is_some_and(|v| v.is_finite()));
    }
    pub fn selection(&self) -> Option<(usize, f64)> {
        let i = self.selected?;
        Some((i, self.values[i]))
    }
    pub fn show(&mut self, ui: &mut Ui<'_>, name: impl Into<String>, height: f32) -> Response {
        let name = name.into();
        let values = self.values.clone();
        let bars = self.bars;
        let selected = self.selected;
        let n = values.len();
        let mut response = ui.push_id(&name, |ui| {
            ui.canvas(
                &name,
                Style {
                    height: Length::Px(height),
                    shrink: 0.,
                    ..Default::default()
                },
                true,
                move |p, info| {
                    let b = info.bounds;
                    if b.is_empty() || n == 0 {
                        return Ok(());
                    }
                    let c = info.theme.colors;
                    let mut min = if bars { 0. } else { f64::INFINITY };
                    let mut max = if bars { 0. } else { f64::NEG_INFINITY };
                    for &v in values.iter().filter(|v| v.is_finite()) {
                        min = min.min(v);
                        max = max.max(v);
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
                    let mut last = None;
                    for (i, &v) in values.iter().enumerate() {
                        if !v.is_finite() {
                            last = None;
                            continue;
                        }
                        let x = b.origin.x + dx * (i as f64 + 0.5);
                        let at = Point::new(x, y(v));
                        let active = selected == Some(i);
                        if bars {
                            p.quad(Quad {
                                bounds: Rect::from_xywh(
                                    x - dx * 0.4,
                                    y(0.).min(at.y),
                                    dx * 0.8,
                                    (y(0.) - at.y).abs().max(1.),
                                ),
                                color: if active { c.focus } else { c.accent }.linear(),
                            })?;
                        } else {
                            if let Some(from) = last {
                                p.line(Line::new(from, at, 2., c.accent.linear()))?;
                            }
                            if active || n <= 48 {
                                p.circle(
                                    at,
                                    if active { 5. } else { 2.5 },
                                    if active { c.focus } else { c.accent }.linear(),
                                )?;
                            }
                            last = Some(at);
                        }
                    }
                    Ok(())
                },
            )
        });
        if n > 0 {
            if let (Some(rect), Some(pos)) = (response.rect, response.pointer_position()) {
                let i =
                    (((pos.x - rect.origin.x) / rect.size.width * n as f64) as usize).min(n - 1);
                self.selected = self.values[i].is_finite().then_some(i);
            } else if response.key_pressed(Key::Left) {
                if let Some(i) = (0..self.selected.unwrap_or(n))
                    .rev()
                    .find(|&i| self.values[i].is_finite())
                {
                    self.selected = Some(i);
                }
            } else if response.key_pressed(Key::Right)
                && let Some(i) =
                    (self.selected.map_or(0, |i| i + 1)..n).find(|&i| self.values[i].is_finite())
            {
                self.selected = Some(i);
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
}
