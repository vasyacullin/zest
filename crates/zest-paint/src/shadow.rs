use super::{PaintError, Painter, Primitive, Quad, RoundedRect};
use zest_core::geometry::{Logical, Point, Rect};

/// A soft shadow cast by a rectangle. The blur radius is the maximum extent
/// of the filter on either side of an edge, in logical pixels. Color is
/// straight-alpha linear RGBA. A zero blur produces a crisp silhouette.
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct Shadow {
    /// Displacement of the silhouette in logical pixels.
    pub offset: Point<Logical>,
    /// Nonnegative extent of the filter on each side, in logical pixels.
    pub blur_radius: f32,
    /// Straight linear RGBA color before filtering.
    pub color: [f32; 4],
}

impl Shadow {
    /// Black at 24% opacity with a 12-pixel blur and a 4-pixel downward offset.
    pub const fn medium() -> Self {
        Self::new(12., [0., 0., 0., 0.24]).offset(0., 4.)
    }
    /// Create a shadow with zero offset and the given blur in logical pixels.
    pub const fn new(blur_radius: f32, color: [f32; 4]) -> Self {
        Self {
            offset: Point::new(0., 0.),
            blur_radius,
            color,
        }
    }

    /// Replace the displacement in logical pixels. Positive y moves the shadow down.
    pub const fn offset(mut self, x: f64, y: f64) -> Self {
        self.offset = Point::new(x, y);
        self
    }

    /// The maximum painted area, including the offset and filter support.
    pub fn paint_bounds(self, bounds: Rect<Logical>) -> Result<Rect<Logical>, PaintError> {
        Quad {
            bounds,
            color: self.color,
        }
        .validate()?;
        let b = f64::from(self.blur_radius);
        if !b.is_finite() || b < 0. {
            return Err(PaintError::InvalidStroke);
        }
        let area = Rect::from_xywh(
            bounds.origin.x + self.offset.x - b,
            bounds.origin.y + self.offset.y - b,
            bounds.size.width + 2. * b,
            bounds.size.height + 2. * b,
        );
        if area.is_empty() {
            return Err(PaintError::InvalidBounds);
        }
        Ok(area)
    }
}

impl Painter<'_> {
    /// Paint the shadow underneath a subsequent fill. The shadow includes
    /// the interior, so it can also be used on its own for glows.
    pub fn shadow(
        &mut self,
        bounds: Rect<Logical>,
        radius: f32,
        shadow: Shadow,
    ) -> Result<(), PaintError> {
        let area = shadow.paint_bounds(bounds)?;
        if !radius.is_finite() || radius < 0. {
            return Err(PaintError::InvalidStroke);
        }
        if shadow.color[3] == 0. {
            return Ok(());
        }
        if shadow.blur_radius == 0. {
            return self.rounded_rect(RoundedRect::new(area, radius, shadow.color));
        }
        let radius = radius.min((bounds.size.width.min(bounds.size.height) * 0.5) as f32);
        self.shape(area, |visible| Primitive::Shadow {
            bounds,
            radius,
            shadow,
            visible,
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DisplayList;

    #[test]
    fn reject_offsets_that_collapse_the_shadow_at_finite_coordinates() {
        let bounds = Rect::from_xywh(2., 3., 16., 20.);
        for blur in [0., 2.] {
            for (x, y) in [(f64::MAX, 0.), (0., -f64::MAX)] {
                let shadow = Shadow::new(blur, [1.; 4]).offset(x, y);
                assert_eq!(shadow.paint_bounds(bounds), Err(PaintError::InvalidBounds));
                assert_eq!(
                    DisplayList::build(|p| p.shadow(bounds, 1., shadow)),
                    Err(PaintError::InvalidBounds)
                );
                assert_eq!(
                    DisplayList::build(|p| p.with_clip(bounds, |p| p.shadow(bounds, 1., shadow))),
                    Err(PaintError::InvalidBounds)
                );
            }
        }
    }

    #[test]
    fn culling_uses_the_shifted_filter_support_and_retains_original_geometry() {
        let bounds = Rect::from_xywh(10., 30., 18., 8.);
        let shadow = Shadow::new(6., [0.5; 4]).offset(-3., 2.);
        assert_eq!(
            shadow.paint_bounds(bounds),
            Ok(Rect::from_xywh(1., 26., 30., 20.))
        );
        let clip = Rect::from_xywh(0., 36., 4., 12.);
        let list = DisplayList::build(|p| {
            p.with_clip(clip, |p| {
                p.shadow(bounds, 18., shadow)?;
                p.shadow(bounds, 18., Shadow::new(5., [0.; 4]).offset(-12., 2.))?;
                p.shadow(bounds, 1., shadow.offset(2., 0.))
            })
        })
        .unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(
            list.primitives().next(),
            Some(Primitive::Shadow {
                bounds,
                radius: 4.,
                shadow,
                visible: Rect::from_xywh(1., 36., 3., 10.),
            })
        );
    }

    #[test]
    fn zero_blur_and_invalid_values_follow_regular_shape_rules() {
        let bounds = Rect::from_xywh(6., 7., 14., 12.);
        let solid = Shadow::new(0., [1.; 4]).offset(4., -6.);
        let list = DisplayList::build(|p| p.shadow(bounds, 8., solid)).unwrap();
        let dst = Rect::from_xywh(10., 1., 14., 12.);
        assert_eq!(
            list.primitives().next(),
            Some(Primitive::RoundedRect {
                rect: RoundedRect::new(dst, 6., [1.; 4]),
                visible: dst,
            })
        );
        for shadow in [
            Shadow::new(-1., [0.; 4]),
            Shadow::new(f32::NAN, [1.; 4]),
            Shadow::new(1., [3.; 4]),
            solid.offset(f64::INFINITY, 0.),
        ] {
            assert!(
                DisplayList::build(|p| p.with_clip(Rect::from_xywh(0., 0., 0., 0.), |p| p
                    .shadow(bounds, 1., shadow)))
                .is_err()
            );
        }
        assert!(DisplayList::build(|p| p.shadow(bounds, f32::NAN, solid)).is_err());
    }
}
