use super::{Canvas, Logical, Point, Rect};
use std::marker::PhantomData;

/// A typed 2D affine map. Coordinates are multiplied by the two columns
/// `[a,b]` and `[c,d]`, then translated by `[tx,ty]`. DPI is separate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Affine<From, To> {
    matrix: [f64; 6],
    space: PhantomData<fn(From) -> To>,
}

/// Map document coordinates to logical window pixels. Apply [Affine::inverse]
/// to pointer positions for picking in the same document.
///
/// ```
/// use zest_core::geometry::{Canvas, CanvasTransform, Point, Rect};
/// let view = CanvasTransform::fit(
///     Rect::from_xywh(0., 0., 100., 100.),
///     Rect::from_xywh(20., 10., 400., 250.),
/// ).unwrap();
/// let p = Point::<Canvas>::new(30., 60.);
/// let screen = view.map(p);
/// assert_eq!(screen, Point::new(140., 160.));
/// assert_eq!(view.inverse().unwrap().map(screen), p);
/// ```
pub type CanvasTransform = Affine<Canvas, Logical>;

impl<From, To> Affine<From, To> {
    /// Build a map from the coefficients `[a, b, c, d, tx, ty]` in column order.
    pub const fn new(matrix: [f64; 6]) -> Self {
        Self {
            matrix,
            space: PhantomData,
        }
    }

    /// Whether all six coefficients are finite. A finite map may still be singular.
    pub fn is_finite(&self) -> bool {
        self.matrix.iter().all(|n| n.is_finite())
    }

    /// Columns of the linear part followed by the translation.
    pub const fn coefficients(&self) -> [f64; 6] {
        self.matrix
    }

    /// The axis-aligned extent of all four transformed corners. An empty
    /// rectangle stays empty, even when rotated.
    pub fn map_rect(&self, rect: Rect<From>) -> Rect<To> {
        let origin = self.map(Point::new(rect.origin.x, rect.origin.y));
        if rect.is_empty() {
            return Rect::from_xywh(origin.x, origin.y, 0., 0.);
        }
        let [a, b, c, d, _, _] = self.matrix;
        let (u, v) = (a * rect.size.width, b * rect.size.width);
        let (s, t) = (c * rect.size.height, d * rect.size.height);
        Rect::from_xywh(
            origin.x + u.min(0.) + s.min(0.),
            origin.y + v.min(0.) + t.min(0.),
            u.abs() + s.abs(),
            v.abs() + t.abs(),
        )
    }

    /// Scale each axis independently to fill the target rectangle.
    pub fn fit(source: Rect<From>, target: Rect<To>) -> Option<Self> {
        if source.is_empty() || target.is_empty() {
            return None;
        }
        let sx = target.size.width / source.size.width;
        let sy = target.size.height / source.size.height;
        let tx = target.origin.x - sx * source.origin.x;
        let ty = target.origin.y - sy * source.origin.y;
        let result = Self::new([sx, 0., 0., sy, tx, ty]);
        (sx > 0. && sy > 0. && result.is_finite()).then_some(result)
    }

    /// Map a displacement (such as a scroll delta) without translating it.
    pub fn map_vector(&self, delta: Point<From>) -> Point<To> {
        let [a, b, c, d, _, _] = self.matrix;
        Point::new(a * delta.x + c * delta.y, b * delta.x + d * delta.y)
    }

    /// Transform a position, including the translation, into the destination space.
    pub fn map(&self, point: Point<From>) -> Point<To> {
        let [a, b, c, d, x, y] = self.matrix;
        Point::new(a * point.x + c * point.y + x, b * point.x + d * point.y + y)
    }

    /// Apply this map first and `next` second.
    pub fn then<End>(&self, next: Affine<To, End>) -> Affine<From, End> {
        let [a, b, c, d, x, y] = self.matrix;
        let [e, f, g, h, u, v] = next.matrix;
        Affine::new([
            e * a + g * b,
            f * a + h * b,
            e * c + g * d,
            f * c + h * d,
            e * x + g * y + u,
            f * x + h * y + v,
        ])
    }

    /// Return None for singular maps or coefficients outside the finite range.
    pub fn inverse(&self) -> Option<Affine<To, From>> {
        let [a, b, c, d, x, y] = self.matrix;
        let det = a * d - b * c;
        if !det.is_finite() || det == 0. {
            return None;
        }
        let (e, f, g, h) = (d / det, -b / det, -c / det, a / det);
        let result = Affine::new([e, f, g, h, -e * x - g * y, -f * x - h * y]);
        result.is_finite().then_some(result)
    }
}

impl<S> Affine<S, S> {
    /// The map that leaves all positions in this space unchanged.
    pub const IDENTITY: Self = Self::new([1., 0., 0., 1., 0., 0.]);

    /// Offset positions by `(x, y)` in the current coordinate space.
    pub const fn translation(x: f64, y: f64) -> Self {
        Self::new([1., 0., 0., 1., x, y])
    }
    /// Scale each axis about the origin. Negative factors reflect coordinates.
    pub const fn scale(x: f64, y: f64) -> Self {
        Self::new([x, 0., 0., y, 0., 0.])
    }
    /// Positive radians turn clockwise when Y points down.
    pub fn rotation(radians: f64) -> Self {
        let (s, c) = radians.sin_cos();
        Self::new([c, s, -s, c, 0., 0.])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transformed_canvas_picking_and_invalid_maps() {
        let base = CanvasTransform::new([3., 0., 0., 2., 20., 40.]);
        let transform = Affine::rotation(1.23)
            .then(base)
            .then(Affine::translation(-20., -40.));
        let p = Point::new(34., -76.);
        let point = transform.inverse().unwrap().map(transform.map(p));
        assert!((point.x - p.x).abs() < 1e-10 && (point.y - p.y).abs() < 1e-10);
        assert!(
            Affine::<Logical, Logical>::scale(0., 1.)
                .inverse()
                .is_none()
        );
        assert!(CanvasTransform::new([f64::NAN; 6]).inverse().is_none());
        assert!(
            CanvasTransform::fit(
                Rect::from_xywh(0., 0., 0., 1.),
                Rect::from_xywh(0., 0., 1., 1.)
            )
            .is_none()
        );
    }
}
