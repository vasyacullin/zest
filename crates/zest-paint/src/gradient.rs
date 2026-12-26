use super::{PaintError, Painter, Primitive, validate_color};
use std::sync::Arc;
use zest_core::geometry::{Logical, Rect};

/// A straight linear RGBA color at a position in the unit interval.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GradientStop {
    /// Position in `0..=1`. Equal offsets can create a sharp color transition.
    pub offset: f32,
    /// Straight linear RGBA channels in `0..=1`.
    pub color: [f32; 4],
}

impl GradientStop {
    /// Pair a position and color. [Gradient::validate] checks them with the other stops.
    pub const fn new(offset: f32, color: [f32; 4]) -> Self {
        Self { offset, color }
    }
}

impl<C: Into<[f32; 4]>> From<(f32, C)> for GradientStop {
    fn from((offset, color): (f32, C)) -> Self {
        Self::new(offset, color.into())
    }
}

/// Coordinates and radii are fractions of the original width and height.
/// Angles increase clockwise from the positive x axis, in radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GradientKind {
    /// Project onto the line segment, accounting for the box's aspect ratio.
    Linear {
        /// Point at gradient coordinate zero, relative to the original box.
        start: [f32; 2],
        /// Distinct point at coordinate one. Either point may lie outside the box.
        end: [f32; 2],
    },
    /// Span the full box in the specified direction.
    Angled {
        /// Clockwise direction of increasing gradient coordinates.
        radians: f32,
    },
    /// The ellipse through the two radii has gradient coordinate one.
    Radial {
        /// Center of the ellipse at gradient coordinate zero.
        center: [f32; 2],
        /// Positive horizontal and vertical radii relative to width and height.
        radii: [f32; 2],
    },
    /// One clockwise turn, starting at the specified angle.
    Conic {
        /// Pivot relative to the original box.
        center: [f32; 2],
        /// Starting angle of the ramp, measured clockwise from the positive x axis.
        radians: f32,
    },
}

/// How a gradient continues outside its unit interval.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum GradientSpread {
    /// Extend the endpoint colors.
    #[default]
    Pad,
    /// Restart at zero after every unit.
    Repeat,
    /// Reverse direction after every unit.
    Reflect,
}

/// A reusable fill for panels and custom drawing. Cloning shares the stops.
/// Supply at least two stops in nondecreasing order. Equal offsets create
/// hard edges, with the last stop at that offset winning an exact tie.
///
/// ```
/// use zest_core::geometry::Rect;
/// use zest_paint::{DisplayList, Gradient, PaintError};
///
/// let glow = Gradient::radial([0.4, 0.5], [0.5, 0.8], [
///     (0., [1., 0.8, 0.2, 1.]),
///     (0.6, [1., 0.2, 0.1, 0.5]),
///     (1., [0.; 4]),
/// ]);
/// let list = DisplayList::build(|p| {
///     p.fill_gradient(Rect::from_xywh(0., 0., 160., 100.), 12., &glow)
/// })?;
/// assert_eq!(list.gradients(), &[glow]);
/// # Ok::<(), PaintError>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[must_use]
pub struct Gradient {
    /// Mapping from points in the original bounds to positions on the color ramp.
    pub kind: GradientKind,
    /// How to sample outside the ramp's unit interval.
    pub spread: GradientSpread,
    stops: Arc<[GradientStop]>,
}

impl Gradient {
    /// Collect the stops in input order with [GradientSpread::Pad] at both ends.
    /// The painter calls [Self::validate] before drawing. Build once and clone
    /// the gradient to share its stop storage.
    pub fn new(
        kind: GradientKind,
        stops: impl IntoIterator<Item = impl Into<GradientStop>>,
    ) -> Self {
        Self {
            kind,
            spread: GradientSpread::Pad,
            stops: stops.into_iter().map(Into::into).collect(),
        }
    }

    /// The endpoints may lie outside the box, but must be distinct.
    pub fn linear(
        start: [f32; 2],
        end: [f32; 2],
        stops: impl IntoIterator<Item = impl Into<GradientStop>>,
    ) -> Self {
        Self::new(GradientKind::Linear { start, end }, stops)
    }

    /// Zero runs left to right. A quarter turn runs top to bottom.
    pub fn angled(radians: f32, stops: impl IntoIterator<Item = impl Into<GradientStop>>) -> Self {
        Self::new(GradientKind::Angled { radians }, stops)
    }

    /// Build an elliptical ramp. Both radii must be positive fractions of the box
    /// dimensions and the center gives the zero position.
    pub fn radial(
        center: [f32; 2],
        radii: [f32; 2],
        stops: impl IntoIterator<Item = impl Into<GradientStop>>,
    ) -> Self {
        Self::new(GradientKind::Radial { center, radii }, stops)
    }

    /// Build an angular ramp starting at `radians` clockwise from the positive x axis.
    /// The center is relative to the original box.
    pub fn conic(
        center: [f32; 2],
        radians: f32,
        stops: impl IntoIterator<Item = impl Into<GradientStop>>,
    ) -> Self {
        Self::new(GradientKind::Conic { center, radians }, stops)
    }

    /// Choose how to extend the ramp outside `0..=1`.
    ///
    /// ```
    /// use zest_paint::{Gradient, GradientSpread, PaintError};
    ///
    /// let ramp = Gradient::angled(0., [(0., [0., 0., 0., 1.]), (1., [1.; 4])])
    ///     .spread(GradientSpread::Reflect);
    /// assert_eq!(ramp.sample(1.25)?, ramp.sample(0.75)?);
    /// # Ok::<(), PaintError>(())
    /// ```
    pub fn spread(mut self, spread: GradientSpread) -> Self {
        self.spread = spread;
        self
    }

    /// Borrow the stops in input order, preserving equal offsets.
    pub fn stops(&self) -> &[GradientStop] {
        &self.stops
    }

    /// Edit a ramp in place. Copies are made only if another fill or an
    /// earlier display list shares the colors. Keep offsets in sorted order.
    pub fn stops_mut(&mut self) -> &mut [GradientStop] {
        Arc::make_mut(&mut self.stops)
    }

    /// Paint validates the geometry, positions and colors even when clipped.
    pub fn validate(&self) -> Result<(), PaintError> {
        let finite = |v: [f32; 2]| v.into_iter().all(f32::is_finite);
        let valid = match self.kind {
            GradientKind::Linear { start, end } => finite(start) && finite(end) && start != end,
            GradientKind::Angled { radians } => radians.is_finite(),
            GradientKind::Radial { center, radii } => {
                finite(center) && finite(radii) && radii.into_iter().all(|r| r > 0.)
            }
            GradientKind::Conic { center, radians } => finite(center) && radians.is_finite(),
        };
        if !valid || self.stops.len() < 2 {
            return Err(PaintError::InvalidGradient);
        }
        let mut previous = 0.;
        for stop in self.stops() {
            if !(previous..=1.).contains(&stop.offset) {
                return Err(PaintError::InvalidGradient);
            }
            validate_color(stop.color)?;
            previous = stop.offset;
        }
        Ok(())
    }

    /// Sample the color ramp at a gradient coordinate. Interpolation uses
    /// premultiplied linear light. The result is straight RGBA for painting.
    pub fn sample(&self, t: f32) -> Result<[f32; 4], PaintError> {
        self.validate()?;
        if !t.is_finite() {
            return Err(PaintError::InvalidGradient);
        }
        let t = match self.spread {
            GradientSpread::Pad => t.clamp(0., 1.),
            GradientSpread::Repeat => t - t.floor(),
            GradientSpread::Reflect => {
                // Leave coordinates in the first period unchanged. Subtracting
                // from one twice can move an exact hard stop to its left.
                let phase = t.abs() % 2.;
                phase.min(2. - phase)
            }
        };
        let i = self.stops.partition_point(|s| s.offset <= t);
        if i == 0 || i == self.stops.len() {
            return Ok(self.stops[i.saturating_sub(1)].color);
        }
        let a = self.stops[i - 1];
        let b = self.stops[i];
        if a.offset == t {
            return Ok(a.color);
        }
        let f = (t - a.offset) / (b.offset - a.offset);
        let wa = (1. - f) * a.color[3];
        let wb = f * b.color[3];
        let alpha = wa + wb;
        let mut result = [0., 0., 0., alpha];
        if alpha > 0. {
            for (i, value) in result[..3].iter_mut().enumerate() {
                *value = (a.color[i] * wa + b.color[i] * wb) / alpha;
            }
        }
        Ok(result)
    }
}

/// Axis of interpolation for a two-color [LinearGradient].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GradientDirection {
    /// Interpolate from the left edge to the right edge.
    Horizontal,
    /// Interpolate from the top edge to the bottom edge.
    Vertical,
}

/// Bilinear gradient specified in sRGB bytes, useful for color controls.
/// The four corners are top-left, top-right, bottom-left and bottom-right.
/// Interpolation is alpha-weighted in display space. The result is converted
/// to linear light for normal compositing with the rest of the display list.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct SrgbGradient {
    /// Rectangle in logical pixels before clipping.
    pub bounds: Rect<Logical>,
    /// Straight sRGB RGBA bytes in top-left, top-right, bottom-left, bottom-right order.
    pub corners: [[u8; 4]; 4],
    /// Corner radius in logical pixels. Zero gives square corners.
    pub radius: f32,
}

impl SrgbGradient {
    /// Build a square-cornered fill from two rows of sRGB corner colors.
    pub const fn new(bounds: Rect<Logical>, corners: [[u8; 4]; 4]) -> Self {
        Self {
            bounds,
            corners,
            radius: 0.,
        }
    }
    /// Interpolate from left to right with identical colors on both rows.
    pub const fn horizontal(bounds: Rect<Logical>, left: [u8; 4], right: [u8; 4]) -> Self {
        Self::new(bounds, [left, right, left, right])
    }
    /// Set a nonnegative radius in logical pixels, clamped when painted.
    pub const fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }
    /// Check for a finite nonempty rectangle and a finite nonnegative radius.
    pub fn validate(&self) -> Result<(), PaintError> {
        validate_box(self.bounds, self.radius)
    }
}

pub(super) fn validate_box(bounds: Rect<Logical>, radius: f32) -> Result<(), PaintError> {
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
    /// Rectangle in logical pixels before clipping.
    pub bounds: Rect<Logical>,
    /// Straight linear RGBA color at the left or top edge.
    pub start: [f32; 4],
    /// Straight linear RGBA color at the right or bottom edge.
    pub end: [f32; 4],
    /// Axis along which to interpolate between the two colors.
    pub direction: GradientDirection,
    /// Corner radius in logical pixels. Zero gives square corners.
    pub radius: f32,
}

impl LinearGradient {
    /// Interpolate linear RGBA from the top edge to the bottom edge.
    pub const fn vertical(bounds: Rect<Logical>, top: [f32; 4], bottom: [f32; 4]) -> Self {
        Self {
            bounds,
            start: top,
            end: bottom,
            direction: GradientDirection::Vertical,
            radius: 0.,
        }
    }
    /// Interpolate linear RGBA from the left edge to the right edge.
    pub const fn horizontal(bounds: Rect<Logical>, left: [f32; 4], right: [f32; 4]) -> Self {
        Self {
            direction: GradientDirection::Horizontal,
            ..Self::vertical(bounds, left, right)
        }
    }
    /// Set a nonnegative radius in logical pixels, clamped when painted.
    #[must_use]
    pub const fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }
    /// Check both colors, the original rectangle and the corner radius.
    pub fn validate(&self) -> Result<(), PaintError> {
        validate_box(self.bounds, self.radius)?;
        validate_color(self.start)?;
        validate_color(self.end)
    }
}

impl Painter<'_> {
    /// Draw a reusable fill as one primitive. Cropping preserves the original
    /// coordinate system, including the center and radii of a radial fill.
    pub fn fill_gradient(
        &mut self,
        bounds: Rect<Logical>,
        radius: f32,
        gradient: &Gradient,
    ) -> Result<(), PaintError> {
        validate_box(bounds, radius)?;
        gradient.validate()?;
        if let Some(visible) = self.visible_bounds(bounds)
            && gradient.stops.iter().any(|s| s.color[3] != 0.)
        {
            let index = self.list.gradients.len();
            self.list.gradients.push(gradient.clone());
            self.push_shape(Primitive::GradientFill {
                bounds,
                visible,
                radius: radius.min((bounds.size.width.min(bounds.size.height) * 0.5) as f32),
                gradient: index,
            });
        }
        Ok(())
    }

    /// Draw a bilinear sRGB fill. Clipping preserves the original four corners.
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

    /// Draw a two-color linear fill without rescaling the ramp to the clip.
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

    const RED: [f32; 4] = [1., 0., 0., 1.];
    const BLUE: [f32; 4] = [0., 0., 1., 1.];
    const STOPS: [(f32, [f32; 4]); 2] = [(0., RED), (1., BLUE)];

    #[test]
    fn hard_stops_and_transparent_colors_use_the_same_ramp() {
        let gradient = Gradient::angled(
            0.,
            [(0.2, RED), (0.5, RED), (0.5, BLUE), (0.9, [1., 0., 0., 0.])],
        );
        for t in [-2., 0., 0.2, 0.4999] {
            assert_eq!(gradient.sample(t), Ok(RED));
        }
        assert_eq!(gradient.sample(0.5), Ok(BLUE));
        assert_eq!(gradient.sample(0.7), Ok([0., 0., 1., 0.5]));
        assert_eq!(gradient.sample(1.).unwrap()[3], 0.);
        assert_eq!(gradient.sample(f32::NAN), Err(PaintError::InvalidGradient));
    }

    #[test]
    fn spread_is_defined_before_zero_and_at_period_boundaries() {
        let line = Gradient::linear([0., 0.], [0.25, 0.], STOPS);
        let repeat = line.clone().spread(GradientSpread::Repeat);
        let reflect = line.clone().spread(GradientSpread::Reflect);
        for t in [-1.25, -0.25, 0.75, 1.75] {
            assert_eq!(repeat.sample(t), line.sample(0.75));
        }
        for t in [-2.25, -0.25, 0.25, 1.75] {
            assert_eq!(reflect.sample(t), line.sample(0.25));
        }
        assert_eq!(line.sample(1.25), Ok(BLUE));
        assert_eq!(repeat.sample(1.), Ok(RED));
        assert_eq!(reflect.sample(1.), Ok(BLUE));
        assert_eq!(reflect.sample(2.), Ok(RED));
        let edge = Gradient::angled(0., [(0.2, RED), (0.2, BLUE)]).spread(GradientSpread::Reflect);
        for t in [0.2_f32, -0.2] {
            assert_eq!(edge.sample(t), Ok(BLUE));
            assert_eq!(edge.sample(t.abs().next_down()), Ok(RED));
        }
    }

    #[test]
    fn invalid_gradients_fail_inside_an_empty_clip() {
        let bounds = Rect::from_xywh(10., 20., 60., 80.);
        let paint = |fill| {
            DisplayList::build(|p| {
                p.with_clip(Rect::from_xywh(0., 0., 0., 0.), |p| {
                    p.fill_gradient(bounds, 0., &fill)
                })
            })
        };
        for fill in [
            Gradient::linear([0.; 2], [0.; 2], STOPS),
            Gradient::linear([f32::NAN, 0.], [1.; 2], STOPS),
            Gradient::angled(f32::INFINITY, STOPS),
            Gradient::conic([0., f32::NAN], 0., STOPS),
            Gradient::conic([0.; 2], f32::NAN, STOPS),
            Gradient::radial([0.; 2], [0., 1.], STOPS),
            Gradient::radial([0.; 2], [1., -1.], STOPS),
            Gradient::angled(0., std::iter::empty::<GradientStop>()),
            Gradient::angled(0., [(0., RED)]),
            Gradient::angled(0., [(0.3, RED), (0.1, BLUE)]),
            Gradient::angled(0., [(0., RED), (f32::NAN, BLUE)]),
            Gradient::angled(0., [(-0.1, RED), (1., BLUE)]),
            Gradient::angled(0., [(0., RED), (1.1, BLUE)]),
        ] {
            assert_eq!(paint(fill), Err(PaintError::InvalidGradient));
        }
        assert_eq!(
            paint(Gradient::angled(0., [(0., RED), (1., [f32::NAN; 4])])),
            Err(PaintError::InvalidColor)
        );
    }

    #[test]
    fn failed_scopes_and_culled_fills_leave_no_orphaned_stops() {
        let bounds = Rect::from_xywh(8., 10., 100., 50.);
        let crop = Rect::from_xywh(32., 15., 48., 30.);
        let first = Gradient::conic([0.3, 0.4], -1., STOPS);
        let last = Gradient::radial([0.5; 2], [0.5; 2], STOPS);
        let list = DisplayList::build(|p| {
            p.fill_gradient(bounds, 0., &first)?;
            let result = p.with_rounded_clip(crop, 8., |p| {
                p.fill_gradient(bounds, 2., &first)?;
                p.fill_gradient(bounds, -1., &last)
            });
            assert_eq!(result, Err(PaintError::InvalidStroke));
            p.with_clip(Rect::from_xywh(500., 0., 200., 100.), |p| {
                p.fill_gradient(bounds, 2., &first)
            })?;
            let clear = Gradient::angled(0., [(0., [0.; 4]), (1., [0.; 4])]);
            p.fill_gradient(bounds, 0., &clear)?;
            p.with_rounded_clip(crop, 4., |p| p.fill_gradient(bounds, 100., &last))
        })
        .unwrap();
        assert_eq!(list.gradients(), &[first, last]);
        assert_eq!(list.len(), 2);
        assert_eq!(list.rounded_clips().len(), 1);
        assert_eq!(list.rounded_clips()[0].range, 1..2);
        assert_eq!(
            list.primitives().next_back(),
            Some(Primitive::GradientFill {
                bounds,
                visible: crop,
                radius: 25.,
                gradient: 1,
            })
        );
    }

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
