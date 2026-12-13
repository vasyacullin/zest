use super::{PaintError, Painter, Primitive, validate_color};
use zest_core::geometry::{Logical, Rect};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GradientDirection {
    Horizontal,
    Vertical,
}

/// Bilinear gradient specified in sRGB bytes, useful for color controls.
/// The four corners are top-left, top-right, bottom-left and bottom-right.
/// Interpolation is alpha-weighted in display space. The result is converted
/// to linear light for normal compositing with the rest of the display list.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct SrgbGradient {
    pub bounds: Rect<Logical>,
    pub corners: [[u8; 4]; 4],
    pub radius: f32,
}

impl SrgbGradient {
    pub const fn new(bounds: Rect<Logical>, corners: [[u8; 4]; 4]) -> Self {
        Self {
            bounds,
            corners,
            radius: 0.,
        }
    }
    pub const fn horizontal(bounds: Rect<Logical>, left: [u8; 4], right: [u8; 4]) -> Self {
        Self::new(bounds, [left, right, left, right])
    }
    pub const fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }
    pub fn validate(&self) -> Result<(), PaintError> {
        validate_box(self.bounds, self.radius)
    }
}

fn validate_box(bounds: Rect<Logical>, radius: f32) -> Result<(), PaintError> {
    if bounds.is_empty() || !super::finite_rect(bounds) {
        return Err(PaintError::InvalidBounds);
    }
    if !radius.is_finite() || radius < 0.0 {
        return Err(PaintError::InvalidStroke);
    }
    Ok(())
}

/// Two linear RGBA stops. The renderer interpolates premultiplied colors
/// across the original rectangle, even when only a small part is visible.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinearGradient {
    pub bounds: Rect<Logical>,
    pub start: [f32; 4],
    pub end: [f32; 4],
    pub direction: GradientDirection,
    pub radius: f32,
}

impl LinearGradient {
    pub const fn vertical(bounds: Rect<Logical>, top: [f32; 4], bottom: [f32; 4]) -> Self {
        Self {
            bounds,
            start: top,
            end: bottom,
            direction: GradientDirection::Vertical,
            radius: 0.,
        }
    }
    pub const fn horizontal(bounds: Rect<Logical>, left: [f32; 4], right: [f32; 4]) -> Self {
        Self {
            direction: GradientDirection::Horizontal,
            ..Self::vertical(bounds, left, right)
        }
    }
    #[must_use]
    pub const fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }
    pub fn validate(&self) -> Result<(), PaintError> {
        validate_box(self.bounds, self.radius)?;
        validate_color(self.start)?;
        validate_color(self.end)
    }
}

impl Painter<'_> {
    pub fn srgb_gradient(&mut self, mut gradient: SrgbGradient) -> Result<(), PaintError> {
        gradient.validate()?;
        if gradient.corners.iter().any(|stop| stop[3] != 0) {
            let size = gradient.bounds.size;
            gradient.radius = gradient
                .radius
                .min((size.width.min(size.height) * 0.5) as f32);
            self.shape(gradient.bounds, |visible| Primitive::SrgbGradient {
                gradient,
                visible,
            });
        }
        Ok(())
    }

    pub fn gradient(&mut self, mut gradient: LinearGradient) -> Result<(), PaintError> {
        gradient.validate()?;
        if gradient.start[3] != 0. || gradient.end[3] != 0. {
            let size = gradient.bounds.size;
            gradient.radius = gradient
                .radius
                .min((size.width.min(size.height) * 0.5) as f32);
            self.shape(gradient.bounds, |visible| Primitive::Gradient {
                gradient,
                visible,
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DisplayList;
    #[test]
    fn srgb_gradient_keeps_translucent_corners_and_culls_empty_fields() {
        let bounds = Rect::from_xywh(8., 12., 70., 40.);
        let crop = Rect::from_xywh(40., 30., 20., 20.);
        let fill = SrgbGradient::new(bounds, [[0; 4], [255; 4], [0; 4], [55, 0, 33, 90]]);
        let list = DisplayList::build(|p| {
            p.with_clip(crop, |p| {
                p.srgb_gradient(fill.radius(120.))?;
                p.srgb_gradient(SrgbGradient::new(bounds, [[0; 4]; 4]))
            })
        })
        .unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(
            list.primitives().next(),
            Some(Primitive::SrgbGradient {
                gradient: fill.radius(20.),
                visible: crop,
            })
        );
        assert_eq!(fill.radius(-1.).validate(), Err(PaintError::InvalidStroke));
    }
    #[test]
    fn crop_keeps_stops_and_radius_is_clamped_before_clipping() {
        let bounds = Rect::from_xywh(0., 0., 80., 40.);
        let crop = Rect::from_xywh(15., 12., 4., 3.);
        let fill = LinearGradient::horizontal(bounds, [0.; 4], [1.; 4]);
        let list = DisplayList::build(|p| {
            p.with_clip(crop, |p| {
                p.gradient(fill.radius(100.))?;
                p.gradient(LinearGradient::vertical(bounds, [0.; 4], [0.; 4]))
            })
        })
        .unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(
            list.primitives().next(),
            Some(Primitive::Gradient {
                gradient: fill.radius(20.),
                visible: crop
            })
        );
        assert_eq!(
            DisplayList::build(|p| p.gradient(fill.radius(-1.))),
            Err(PaintError::InvalidStroke)
        );
        assert_eq!(
            DisplayList::build(|p| p.gradient(LinearGradient {
                end: [f32::NAN; 4],
                ..fill
            })),
            Err(PaintError::InvalidColor)
        );
    }
}
