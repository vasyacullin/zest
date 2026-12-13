//! A two-way splitter with keyboard adjustment and pointer capture.
use zest_widgets::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    First,
    Second,
}

/// Persistent divider state. Moving the divider changes its fraction. Resizing
/// its parent only clamps the displayed lengths, retaining the preferred ratio.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SplitPane {
    #[serde(with = "axis_format")]
    axis: Axis,
    ratio: f64,
    initial: f64,
    minimum: [f64; 2],
    #[serde(skip)]
    drag: Option<(f64, f64)>,
}

mod axis_format {
    use super::Axis;
    use serde::{Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(value: &Axis, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_bool(*value == Axis::Row)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Axis, D::Error> {
        Ok(if bool::deserialize(d)? {
            Axis::Row
        } else {
            Axis::Column
        })
    }
}

impl SplitPane {
    pub(crate) fn valid(&self) -> bool {
        [self.initial, self.ratio]
            .iter()
            .all(|v| (0.0..=1.0).contains(v))
            && self.minimum.iter().all(|&v| v >= 0.0)
            && self.minimum.iter().sum::<f64>().is_finite()
    }
    /// [Axis::Row] divides left and right. [Axis::Column] divides top and bottom.
    pub fn new(axis: Axis, fraction: f64) -> Self {
        let ratio = if fraction.is_finite() {
            fraction.clamp(0.0, 1.0)
        } else {
            0.5
        };
        Self {
            axis,
            ratio,
            initial: ratio,
            minimum: [64.0; 2],
            drag: None,
        }
    }
    #[must_use]
    pub fn min_lengths(mut self, first: f64, second: f64) -> Self {
        self.minimum = [first, second].map(|n| if n.is_finite() { n.max(0.0) } else { 0.0 });
        self
    }
    pub fn fraction(&self) -> f64 {
        self.ratio
    }
    pub fn reset(&mut self) {
        self.ratio = self.initial;
        self.drag = None;
    }

    /// Show both sides. The callback receives the exact logical size available
    /// to its contents. Returns true on an interactive change of the ratio.
    pub fn show(
        &mut self,
        ui: &mut Ui<'_>,
        key: impl ToString,
        size: Size<Logical>,
        mut pane: impl FnMut(&mut Ui<'_>, Side, Size<Logical>),
    ) -> bool {
        let horizontal = self.axis == Axis::Row;
        let extent = if horizontal { size.width } else { size.height };
        let thickness = 8.0_f64.min(extent.max(0.0));
        let free = (extent - thickness).max(0.0);
        let [a, b] = self.minimum;
        let (min, max) = if free >= a + b {
            (a, free - b)
        } else {
            let share = free * (a / (a + b));
            (share, share)
        };
        let first = (free * self.ratio).clamp(min, max);
        let resized = |length| {
            if horizontal {
                Size::new(length, size.height)
            } else {
                Size::new(size.width, length)
            }
        };
        let outer = if horizontal {
            Panel::row().align(Align::Stretch)
        } else {
            Panel::column()
        };
        let previous = self.ratio;
        ui.panel_with(key, sized(outer, size), |ui, _| {
            for (side, length) in [(Side::First, first), (Side::Second, free - first)] {
                let size = resized(length);
                ui.panel_with(
                    if side == Side::First {
                        "first"
                    } else {
                        "second"
                    },
                    sized(Panel::column(), size).scroll(),
                    |ui, _| pane(ui, side, size),
                );
                if side == Side::Second {
                    break;
                }
                let response = divider(ui, resized(thickness), horizontal);
                if response.hovered() || response.captured() {
                    ui.set_cursor(if horizontal {
                        Cursor::ResizeHorizontal
                    } else {
                        Cursor::ResizeVertical
                    });
                }
                let along = |p: Point<Logical>| if horizontal { p.x } else { p.y };
                let point = response.pointer_position().map(along);
                let back = if horizontal { Key::Left } else { Key::Up };
                let forward = if horizontal { Key::Right } else { Key::Down };
                let mut desired = None;
                if response.press_count() == Some(2)
                    || response.clicked() && response.pointer_position().is_none()
                {
                    self.reset();
                } else if let Some(start) = response.press_position().map(along) {
                    self.drag = Some((start, first));
                }
                if let (Some((start, initial)), Some(point)) = (self.drag, point)
                    && (response.dragged() || response.drag_stopped())
                {
                    desired = Some(initial + point - start);
                } else if response.key_pressed(back) {
                    desired = Some(first - 12.0);
                } else if response.key_pressed(forward) {
                    desired = Some(first + 12.0);
                } else if response.key_pressed(Key::Home) {
                    desired = Some(min);
                } else if response.key_pressed(Key::End) {
                    desired = Some(max);
                }
                if !response.captured() {
                    self.drag = None;
                }
                if let Some(value) = desired
                    && free > 0.0
                    && max > min
                {
                    self.ratio = value.clamp(min, max) / free;
                }
            }
        });
        if self.ratio != previous {
            ui.request_repaint();
            true
        } else {
            false
        }
    }
}

pub(crate) fn sized(panel: Panel, size: Size<Logical>) -> Panel {
    panel.width(size.width as f32).height(size.height as f32)
}

fn divider(ui: &mut Ui<'_>, size: Size<Logical>, horizontal: bool) -> Response {
    let name = if horizontal {
        "Resize columns"
    } else {
        "Resize rows"
    };
    let style = Style {
        width: Length::Px(size.width as f32),
        height: Length::Px(size.height as f32),
        shrink: 0.0,
        ..Default::default()
    };
    ui.canvas(name, style, true, move |p, info| {
        let b = info.bounds;
        let center = Point::<Logical>::new(
            b.origin.x + b.size.width / 2.0,
            b.origin.y + b.size.height / 2.0,
        );
        let active = info.state.hovered() || info.state.pressed();
        let ink = if active {
            info.theme.colors.accent
        } else {
            info.theme.colors.control
        };
        let length = if horizontal {
            b.size.height
        } else {
            b.size.width
        };
        let half = if active {
            (length / 2.0 - 6.0).max(0.0)
        } else {
            (length / 4.0).min(12.0)
        };
        let point = |offset| {
            if horizontal {
                Point::new(center.x, center.y + offset)
            } else {
                Point::new(center.x + offset, center.y)
            }
        };
        p.line(Line::new(
            point(-half),
            point(half),
            if active { 3.0 } else { 2.0 },
            ink.linear(),
        ))
    })
}
