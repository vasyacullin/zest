use super::{Clip, Command, PaintError, Painter, Primitive, Quad};
use zest_core::geometry::{Logical, Point, Rect};

/// A logical rounded box with a uniform inside stroke. Colors are straight
/// linear RGBA. Radius and stroke are clamped to the smaller half-extent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoundedRect {
    /// Outer rectangle in logical pixels, including the stroke.
    pub bounds: Rect<Logical>,
    /// Requested corner radius in logical pixels.
    pub radius: f32,
    /// Straight linear RGBA fill color.
    pub color: [f32; 4],
    /// Thickness of the inward stroke in logical pixels.
    pub border_width: f32,
    /// Straight linear RGBA stroke color.
    pub border_color: [f32; 4],
}

impl RoundedRect {
    /// Create a filled rectangle without a border. Use zero radius for square corners.
    pub const fn new(bounds: Rect<Logical>, radius: f32, color: [f32; 4]) -> Self {
        Self {
            bounds,
            radius,
            color,
            border_width: 0.0,
            border_color: [0.0; 4],
        }
    }

    /// Set an inside stroke with the given logical width and linear RGBA color.
    #[must_use]
    pub const fn border(mut self, width: f32, color: [f32; 4]) -> Self {
        self.border_width = width;
        self.border_color = color;
        self
    }

    /// Check the outer rectangle, both colors, and finite nonnegative radius and width.
    pub fn validate(&self) -> Result<(), PaintError> {
        for color in [self.color, self.border_color] {
            Quad {
                bounds: self.bounds,
                color,
            }
            .validate()?;
        }
        if [self.radius, self.border_width]
            .iter()
            .any(|n| !n.is_finite() || *n < 0.0)
        {
            return Err(PaintError::InvalidStroke);
        }
        Ok(())
    }
}

/// Round-capped stroke between two logical points. Coincident points draw a disc.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    /// Center of the first round cap.
    pub start: Point<Logical>,
    /// Center of the last round cap.
    pub end: Point<Logical>,
    /// Positive stroke diameter in logical pixels.
    pub width: f32,
    /// Straight linear RGBA stroke color.
    pub color: [f32; 4],
}

impl Line {
    /// Connect two logical points with a round-capped stroke.
    pub const fn new(
        start: Point<Logical>,
        end: Point<Logical>,
        width: f32,
        color: [f32; 4],
    ) -> Self {
        Self {
            start,
            end,
            width,
            color,
        }
    }

    /// Validate the stroke and its color and return an enclosing box including both caps.
    pub fn bounds(&self) -> Result<Rect<Logical>, PaintError> {
        if self.width <= 0.0 || !self.width.is_finite() {
            return Err(PaintError::InvalidStroke);
        }
        let r = f64::from(self.width) * 0.5;
        let bounds = Rect::from_xywh(
            self.start.x.min(self.end.x) - r,
            self.start.y.min(self.end.y) - r,
            (self.end.x - self.start.x).abs() + 2.0 * r,
            (self.end.y - self.start.y).abs() + 2.0 * r,
        );
        Quad {
            bounds,
            color: self.color,
        }
        .validate()?;
        Ok(bounds)
    }
}

impl Painter<'_> {
    pub(super) fn visible_bounds(&self, bounds: Rect<Logical>) -> Option<Rect<Logical>> {
        match self.clip {
            Clip::Empty => None,
            Clip::Bounds(clip) => bounds.intersection(&clip),
            Clip::Unbounded => Some(bounds),
        }
    }

    pub(super) fn shape(
        &mut self,
        bounds: Rect<Logical>,
        make: impl FnOnce(Rect<Logical>) -> Primitive,
    ) {
        let Some(visible) = self.visible_bounds(bounds) else {
            return;
        };
        self.push_shape(make(visible));
    }

    pub(super) fn push_shape(&mut self, shape: Primitive) {
        self.list.order.push(Command::Shape(self.list.shapes.len()));
        self.list.shapes.push(shape);
    }

    /// Paint the fill and inside border, clamping both radius and stroke to half
    /// the shorter side before clipping.
    ///
    /// ```
    /// use zest_core::geometry::Rect;
    /// use zest_paint::{DisplayList, PaintError, RoundedRect};
    ///
    /// let bounds = Rect::from_xywh(8., 4., 120., 32.);
    /// let panel = RoundedRect::new(bounds, 6., [0.1, 0.2, 0.4, 1.])
    ///     .border(1., [1., 1., 1., 0.3]);
    /// let list = DisplayList::build(|p| p.rounded_rect(panel))?;
    /// assert_eq!(list.len(), 1);
    /// # Ok::<(), PaintError>(())
    /// ```
    pub fn rounded_rect(&mut self, mut rect: RoundedRect) -> Result<(), PaintError> {
        rect.validate()?;
        if rect.color[3] == 0.0 && (rect.border_width == 0.0 || rect.border_color[3] == 0.0) {
            return Ok(());
        }
        let max = (rect.bounds.size.width.min(rect.bounds.size.height) * 0.5) as f32;
        rect.radius = rect.radius.min(max);
        rect.border_width = rect.border_width.min(max);
        self.shape(rect.bounds, |visible| Primitive::RoundedRect {
            rect,
            visible,
        });
        Ok(())
    }

    /// Paint a round-capped stroke, retaining the original caps when clipped.
    pub fn line(&mut self, line: Line) -> Result<(), PaintError> {
        let bounds = line.bounds()?;
        if line.color[3] != 0.0 {
            self.shape(bounds, |visible| Primitive::Line { line, visible });
        }
        Ok(())
    }

    /// Paint a filled disc with positive logical radius and straight linear RGBA color.
    pub fn circle(
        &mut self,
        center: Point<Logical>,
        radius: f32,
        color: [f32; 4],
    ) -> Result<(), PaintError> {
        self.line(Line::new(center, center, radius * 2.0, color))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DisplayList;

    #[test]
    fn crop_preserves_original_shape_and_failed_scope_rolls_back() {
        let full = Rect::from_xywh(0.0, 0.0, 60.0, 20.0);
        let crop = Rect::from_xywh(25.0, 5.0, 8.0, 10.0);
        let line = Line::new(Point::new(0.0, 10.0), Point::new(60.0, 10.0), 4.0, [1.0; 4]);
        let list = DisplayList::build(|p| {
            let result = p.with_clip(full, |p| {
                p.line(line)?;
                p.circle(line.start, 0.0, [1.0; 4])
            });
            assert_eq!(result, Err(PaintError::InvalidStroke));
            p.with_clip(crop, |p| {
                p.rounded_rect(RoundedRect::new(full, 80.0, [0.0; 4]).border(1.0, [1.0; 4]))?;
                p.line(line)?;
                p.circle(line.end, 1.0, [1.0; 4])?;
                p.line(Line {
                    color: [0.0; 4],
                    ..line
                })
            })
        })
        .unwrap();
        assert_eq!(
            list.primitives().collect::<Vec<_>>(),
            [
                Primitive::RoundedRect {
                    rect: RoundedRect::new(full, 10.0, [0.0; 4]).border(1.0, [1.0; 4]),
                    visible: crop,
                },
                Primitive::Line {
                    line,
                    visible: Rect::from_xywh(25.0, 8.0, 8.0, 4.0)
                },
            ]
        );
    }

    #[test]
    fn invalid_shapes_are_rejected_even_when_invisible() {
        let rect = Rect::from_xywh(0.0, 0.0, 2.0, 1.0);
        for width in [-0.5, f32::NAN, f32::INFINITY] {
            assert_eq!(
                DisplayList::build(|p| {
                    p.with_clip(Rect::from_xywh(5.0, 5.0, 1.0, 1.0), |p| {
                        p.rounded_rect(RoundedRect::new(rect, width, [0.0; 4]))
                    })
                }),
                Err(PaintError::InvalidStroke)
            );
        }
        assert_eq!(
            DisplayList::build(|p| p.line(Line::new(
                Point::new(f64::NAN, 0.0),
                Point::new(1.0, 1.0),
                2.0,
                [1.0; 4]
            ))),
            Err(PaintError::InvalidBounds)
        );
    }
}
