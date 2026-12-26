//! Coordinates carry their space in the type. Physical coordinates retain
//! subpixel precision; a platform adapter must choose how to round surface sizes.
//!
//! ```compile_fail
//! use zest_core::geometry::{Logical, Physical, Point, Rect};
//! let bounds = Rect::<Logical>::from_xywh(0.0, 0.0, 100.0, 50.0);
//! bounds.contains(Point::<Physical>::new(10.0, 10.0));
//! ```
//!
//! ```compile_fail
//! use zest_core::geometry::{Canvas, Logical, Point, Rect};
//! let bounds = Rect::<Logical>::from_xywh(0.0, 0.0, 100.0, 50.0);
//! bounds.contains(Point::<Canvas>::new(10.0, 10.0));
//! ```

use std::{fmt, marker::PhantomData};
mod affine;
pub use affine::{Affine, CanvasTransform};

/// Device-independent window coordinates, before the window's DPI scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Logical {}

/// Device pixels, including fractional positions used during rendering.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Physical {}

/// Document coordinates, before canvas pan/zoom and the window's DPI scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Canvas {}

/// A two-dimensional position in the coordinate system named by `Space`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point<Space> {
    /// Horizontal coordinate in the declared space.
    pub x: f64,
    /// Vertical coordinate in the declared space.
    pub y: f64,
    space: PhantomData<Space>,
}

impl<Space> Point<Space> {
    /// Construct a position without rounding either component.
    pub const fn new(x: f64, y: f64) -> Self {
        Self {
            x,
            y,
            space: PhantomData,
        }
    }
}

/// A two-dimensional extent in the units of `Space`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size<Space> {
    /// Horizontal extent.
    pub width: f64,
    /// Vertical extent.
    pub height: f64,
    space: PhantomData<Space>,
}

impl<Space> Size<Space> {
    /// Store both dimensions as supplied. [Rect::is_empty] validates bounds.
    pub const fn new(width: f64, height: f64) -> Self {
        Self {
            width,
            height,
            space: PhantomData,
        }
    }
}

/// Axis-aligned bounds. Containment includes the minimum edges and excludes the
/// maximum edges, so adjacent rectangles do not both own their shared edge.
/// Nonpositive extents or nonfinite coordinates/edges describe empty bounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect<Space> {
    /// Minimum corner of a nonempty rectangle.
    pub origin: Point<Space>,
    /// Extents measured from the origin.
    pub size: Size<Space>,
}

impl<Space> Rect<Space> {
    /// Combine a point and dimensions from the same coordinate space.
    pub const fn new(origin: Point<Space>, size: Size<Space>) -> Self {
        Self { origin, size }
    }

    /// Build bounds from the minimum corner and the two extents.
    pub const fn from_xywh(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self::new(Point::new(x, y), Size::new(width, height))
    }

    /// Whether the rectangle lacks a finite, strictly positive span on either
    /// axis, including cases where adding the extent rounds back to the origin.
    pub fn is_empty(&self) -> bool {
        !self.origin.x.is_finite()
            || !self.origin.y.is_finite()
            || !self.size.width.is_finite()
            || !self.size.height.is_finite()
            || self.size.width <= 0.0
            || self.size.height <= 0.0
            || !self.max_x().is_finite()
            || !self.max_y().is_finite()
            || self.max_x() <= self.origin.x
            || self.max_y() <= self.origin.y
    }

    /// Test membership, including the minimum edges and excluding the maximum edges.
    ///
    /// ```
    /// use zest_core::geometry::{Logical, Point, Rect, ScaleFactor};
    ///
    /// let left = Rect::<Logical>::from_xywh(0., 0., 20., 10.);
    /// let right = Rect::<Logical>::from_xywh(20., 0., 20., 10.);
    /// let edge = Point::new(20., 5.);
    /// assert!(!left.contains(edge));
    /// assert!(right.contains(edge));
    /// let scale = ScaleFactor::new(1.25)?;
    /// assert_eq!(edge.to_physical(scale), Point::new(25., 6.25));
    /// # Ok::<(), zest_core::geometry::InvalidScaleFactor>(())
    /// ```
    pub fn contains(&self, point: Point<Space>) -> bool {
        !self.is_empty()
            && point.x >= self.origin.x
            && point.y >= self.origin.y
            && point.x < self.max_x()
            && point.y < self.max_y()
    }

    /// Returns no rectangle for disjoint, touching or empty bounds.
    pub fn intersection(&self, other: &Self) -> Option<Self> {
        if self.is_empty() || other.is_empty() {
            return None;
        }
        let x = self.origin.x.max(other.origin.x);
        let y = self.origin.y.max(other.origin.y);
        let max_x = self.max_x().min(other.max_x());
        let max_y = self.max_y().min(other.max_y());
        (max_x > x && max_y > y).then(|| Self::from_xywh(x, y, max_x - x, max_y - y))
    }

    fn max_x(&self) -> f64 {
        self.origin.x + self.size.width
    }

    fn max_y(&self) -> f64 {
        self.origin.y + self.size.height
    }
}

/// Logical clipping shape shared by layout, hit testing and paint. The radius
/// is limited to half the shorter side before applying any ancestor clips.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoundedClip {
    /// Original rectangle before applying the clip transform.
    pub bounds: Rect<Logical>,
    /// Requested corner radius in local logical pixels.
    pub radius: f32,
    /// Map the original shape to the window, including ancestor transforms.
    pub transform: Affine<Logical, Logical>,
}

impl RoundedClip {
    /// Create a rounded clip in window coordinates with an identity transform.
    pub const fn new(bounds: Rect<Logical>, radius: f32) -> Self {
        Self {
            bounds,
            radius,
            transform: Affine::IDENTITY,
        }
    }

    /// Apply another transformation after the current mapping to the window.
    pub fn transformed(mut self, transform: Affine<Logical, Logical>) -> Self {
        self.transform = self.transform.then(transform);
        self
    }

    /// Return the axis-aligned bounds of the transformed clip rectangle.
    pub fn extent(self) -> Rect<Logical> {
        if self.transform == Affine::IDENTITY {
            self.bounds
        } else {
            self.transform.map_rect(self.bounds)
        }
    }

    /// Limit the local corner radius to half the shorter side, with a floor of zero.
    pub fn effective_radius(self) -> f64 {
        let size = self.bounds.size;
        f64::from(self.radius)
            .min(0.5 * size.width.min(size.height))
            .max(0.0)
    }

    /// Inherits the rectangle's half-open edges. Invalid radii reject all hits.
    pub fn contains(self, point: Point<Logical>) -> bool {
        let point = if self.transform == Affine::IDENTITY {
            point
        } else if let Some(inverse) = self.transform.inverse() {
            inverse.map(point)
        } else {
            return false;
        };
        let b = self.bounds;
        if !b.contains(point) || !self.radius.is_finite() || self.radius < 0.0 {
            return false;
        }
        let radius = self.effective_radius();
        let dx = (radius - (point.x - b.origin.x).min(b.max_x() - point.x)).max(0.0);
        let dy = (radius - (point.y - b.origin.y).min(b.max_y() - point.y)).max(0.0);
        dx * dx + dy * dy <= radius * radius
    }
}

/// Physical pixels per logical pixel. Must be finite and strictly positive.
/// Canvas pan/zoom is a separate transform and never an implicit DPI conversion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScaleFactor(f64);

impl ScaleFactor {
    /// Validate a finite, strictly positive ratio of physical to logical pixels.
    pub fn new(value: f64) -> Result<Self, InvalidScaleFactor> {
        if value.is_finite() && value > 0.0 {
            Ok(Self(value))
        } else {
            Err(InvalidScaleFactor)
        }
    }

    /// Return the number of physical pixels per logical pixel.
    pub const fn get(self) -> f64 {
        self.0
    }
}

impl Default for ScaleFactor {
    fn default() -> Self {
        Self(1.0)
    }
}

/// The supplied DPI scale was nonpositive or nonfinite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidScaleFactor;

impl fmt::Display for InvalidScaleFactor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DPI scale factor must be finite and strictly positive")
    }
}

impl std::error::Error for InvalidScaleFactor {}

impl Point<Logical> {
    /// Scale a window position into device pixels, preserving fractional coordinates.
    pub fn to_physical(self, scale: ScaleFactor) -> Point<Physical> {
        Point::new(self.x * scale.get(), self.y * scale.get())
    }
}

impl Point<Physical> {
    /// Convert a device position back to logical window coordinates.
    pub fn to_logical(self, scale: ScaleFactor) -> Point<Logical> {
        Point::new(self.x / scale.get(), self.y / scale.get())
    }
}

impl Size<Logical> {
    /// Scale both dimensions into device pixels without rounding to a surface size.
    pub fn to_physical(self, scale: ScaleFactor) -> Size<Physical> {
        Size::new(self.width * scale.get(), self.height * scale.get())
    }
}

impl Size<Physical> {
    /// Divide both device dimensions by the window scale.
    pub fn to_logical(self, scale: ScaleFactor) -> Size<Logical> {
        Size::new(self.width / scale.get(), self.height / scale.get())
    }
}

impl Rect<Logical> {
    /// Scale the origin and extents into device pixels without snapping the edges.
    pub fn to_physical(self, scale: ScaleFactor) -> Rect<Physical> {
        Rect::new(self.origin.to_physical(scale), self.size.to_physical(scale))
    }
}

impl Rect<Physical> {
    /// Convert the origin and extents of device bounds to logical units.
    pub fn to_logical(self, scale: ScaleFactor) -> Rect<Logical> {
        Rect::new(self.origin.to_logical(scale), self.size.to_logical(scale))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractional_dpi_preserves_subpixels_and_round_trips() {
        let rect = Rect::<Logical>::from_xywh(-10.5, 2.25, 101.5, 50.25);
        for factor in [1.0, 1.25, 1.5, 2.0] {
            let scale = ScaleFactor::new(factor).unwrap();
            let physical = rect.to_physical(scale);
            assert_eq!(physical.origin.x, -10.5 * factor);
            assert_eq!(physical.origin.y, 2.25 * factor);
            assert_eq!(physical.size.width, 101.5 * factor);
            assert_eq!(physical.size.height, 50.25 * factor);
            assert_eq!(physical.to_logical(scale), rect);
        }
    }

    #[test]
    fn invalid_dpi_is_rejected() {
        for factor in [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(ScaleFactor::new(factor), Err(InvalidScaleFactor));
        }
        assert_eq!(ScaleFactor::default().get(), 1.0);
    }

    #[test]
    fn adjacent_rectangles_have_unambiguous_hit_edges() {
        let left = Rect::<Logical>::from_xywh(-10.0, 0.0, 10.0, 10.0);
        let right = Rect::<Logical>::from_xywh(0.0, 0.0, 10.0, 10.0);
        let edge = Point::new(0.0, 5.0);
        assert!(!left.contains(edge));
        assert!(right.contains(edge));
        assert!(left.contains(Point::new(-10.0, 0.0)));
        assert!(!right.contains(Point::new(5.0, 10.0)));
        assert_eq!(left.intersection(&right), None);
        assert!(!right.contains(Point::new(f64::NAN, 5.0)));
    }

    #[test]
    fn nested_clips_intersect_in_the_same_space() {
        let outer = Rect::<Canvas>::from_xywh(-10.0, -10.0, 30.0, 30.0);
        let inner = Rect::<Canvas>::from_xywh(5.0, -20.0, 30.0, 30.0);
        let expected = Rect::from_xywh(5.0, -10.0, 15.0, 20.0);
        assert_eq!(outer.intersection(&inner), Some(expected));
        assert_eq!(inner.intersection(&outer), Some(expected));
        assert_eq!(outer.intersection(&outer), Some(outer));
        assert_eq!(
            outer.intersection(&Rect::from_xywh(50.0, 50.0, 1.0, 1.0)),
            None
        );
    }

    #[test]
    fn empty_and_invalid_bounds_cannot_receive_hits_or_clips() {
        let valid = Rect::<Physical>::from_xywh(0.0, 0.0, 10.0, 10.0);
        for invalid in [
            Rect::from_xywh(0.0, 0.0, 0.0, 10.0),
            Rect::from_xywh(0.0, 0.0, 10.0, -1.0),
            Rect::from_xywh(f64::NAN, 0.0, 10.0, 10.0),
            Rect::from_xywh(0.0, f64::INFINITY, 10.0, 10.0),
            Rect::from_xywh(0.0, 0.0, f64::INFINITY, 10.0),
            Rect::from_xywh(f64::MAX, 0.0, f64::MAX, 10.0),
            Rect::from_xywh(f64::MAX, 0.0, 1.0, 10.0),
        ] {
            assert!(invalid.is_empty());
            assert!(!invalid.contains(Point::new(1.0, 1.0)));
            assert_eq!(invalid.intersection(&valid), None);
            assert_eq!(valid.intersection(&invalid), None);
        }
    }
}
