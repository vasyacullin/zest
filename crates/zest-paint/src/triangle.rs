use super::{
    Clip, Gradient, PaintError, Painter, Primitive, gradient::validate_box, validate_color,
};
use zest_core::geometry::{Logical, Point, Rect};

type P = Point<Logical>;

/// One filled triangle in logical coordinates. Both winding orders are valid.
/// Coincident or collinear vertices emit no geometry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Triangle {
    /// Vertices in logical pixels, in either winding order.
    pub points: [P; 3],
    /// Straight linear RGBA color shared by all three vertices.
    pub color: [f32; 4],
}

impl Triangle {
    /// Build a solid triangle for [Painter::triangle].
    pub const fn new(points: [P; 3], color: [f32; 4]) -> Self {
        Self { points, color }
    }

    /// Check the color and signed area. A finite zero area is valid and draws nothing.
    pub fn validate(&self) -> Result<(), PaintError> {
        validate_color(self.color)?;
        if !area(self.points).is_finite() {
            return Err(PaintError::InvalidBounds);
        }
        Ok(())
    }
}

fn area([a, b, c]: [P; 3]) -> f64 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

#[derive(Clone, Copy)]
pub(super) enum TriangleFill<'a> {
    Solid([f32; 4]),
    Gradient(Rect<Logical>, &'a Gradient),
}

impl Painter<'_> {
    /// Clip and paint one solid face. A clipped face may produce several triangles.
    pub fn triangle(&mut self, triangle: Triangle) -> Result<(), PaintError> {
        self.fill_triangles([triangle.points], triangle.color)
    }

    /// Draw a triangle list with a single linear RGBA color. A nonfinite
    /// vertex or area discards the complete list. Degenerate faces are skipped.
    pub fn fill_triangles(
        &mut self,
        triangles: impl IntoIterator<Item = [Point<Logical>; 3]>,
        color: [f32; 4],
    ) -> Result<(), PaintError> {
        self.triangles(triangles, TriangleFill::Solid(color))
    }

    /// Position a fill in logical coordinates independently of the triangle.
    /// Pass the same bounds to adjacent triangles to keep the colors aligned.
    pub fn triangle_gradient(
        &mut self,
        points: [Point<Logical>; 3],
        bounds: Rect<Logical>,
        gradient: &Gradient,
    ) -> Result<(), PaintError> {
        self.fill_triangles_gradient([points], bounds, gradient)
    }

    /// Draw adjacent triangles with one shared gradient and coordinate frame.
    /// The iterator is consumed once. Clipping and triangulation preserve the
    /// fill across edges, and an invalid face rolls back the whole call.
    pub fn fill_triangles_gradient(
        &mut self,
        triangles: impl IntoIterator<Item = [Point<Logical>; 3]>,
        bounds: Rect<Logical>,
        gradient: &Gradient,
    ) -> Result<(), PaintError> {
        self.triangles(triangles, TriangleFill::Gradient(bounds, gradient))
    }

    /// Validate the fill once and add one ramp only if geometry survives
    /// clipping. A late overflow rolls back the complete mesh.
    pub(super) fn triangles(
        &mut self,
        triangles: impl IntoIterator<Item = [P; 3]>,
        fill: TriangleFill<'_>,
    ) -> Result<(), PaintError> {
        self.scope(self.clip, None, |p| p.draw_triangles(triangles, fill))
    }

    fn draw_triangles(
        &mut self,
        triangles: impl IntoIterator<Item = [P; 3]>,
        fill: TriangleFill<'_>,
    ) -> Result<(), PaintError> {
        let visible = match fill {
            TriangleFill::Solid(color) => {
                validate_color(color)?;
                color[3] != 0.
            }
            TriangleFill::Gradient(bounds, gradient) => {
                validate_box(bounds, 0.)?;
                gradient.validate()?;
                gradient.stops().iter().any(|s| s.color[3] != 0.)
            }
        };
        let shapes = self.list.shapes.len();
        let gradient = self.list.gradients.len();
        let clip = self.clip;
        for points in triangles {
            let signed_area = area(points);
            if !signed_area.is_finite() {
                return Err(PaintError::InvalidBounds);
            }
            if !visible || signed_area == 0. {
                continue;
            }
            let mut emit = |points| {
                self.push_shape(match fill {
                    TriangleFill::Solid(color) => Primitive::Triangle(Triangle::new(points, color)),
                    TriangleFill::Gradient(bounds, _) => Primitive::GradientTriangle {
                        points,
                        bounds,
                        gradient,
                    },
                });
            };
            match clip {
                Clip::Empty => {}
                Clip::Unbounded => emit(points),
                Clip::Bounds(bounds) => clip_triangle(points, bounds, emit)?,
            }
        }
        if self.list.shapes.len() != shapes
            && let TriangleFill::Gradient(_, fill) = fill
        {
            self.list.gradients.push(fill.clone());
        }
        Ok(())
    }
}

// Sutherland–Hodgman. Clipping a convex polygon by one half plane adds at
// most one vertex, so a triangle clipped by a rectangle needs at most seven.
// The common fully visible and fully rejected cases need no intersections.
#[inline]
fn clip_triangle(
    points: [P; 3],
    clip: Rect<Logical>,
    mut emit: impl FnMut([P; 3]),
) -> Result<(), PaintError> {
    let left = clip.origin.x;
    let top = clip.origin.y;
    let right = left + clip.size.width;
    let bottom = top + clip.size.height;
    let code = |p: P| {
        u8::from(p.x < left)
            | (u8::from(p.x > right) << 1)
            | (u8::from(p.y < top) << 2)
            | (u8::from(p.y > bottom) << 3)
    };
    let [a, b, c] = points.map(code);
    if a & b & c != 0 {
        return Ok(());
    }
    let mask = a | b | c;
    if mask == 0 {
        emit(points);
        return Ok(());
    }

    clip_edges(points, mask, [left, right, top, bottom], emit)
}

// Only process crossed planes, in left, right, top, bottom order.
fn clip_edges(
    points: [P; 3],
    mut active: u8,
    edges: [f64; 4],
    mut emit: impl FnMut([P; 3]),
) -> Result<(), PaintError> {
    let mut polygon = [points[0]; 7];
    polygon[..3].copy_from_slice(&points);
    let mut len = 3;
    while active != 0 {
        let edge = active.trailing_zeros() as usize;
        let limit = edges[edge];
        active &= active - 1;
        let input = polygon;
        let mut prev = input[len - 1];
        let end = len;
        len = 0;
        // Rounding near a corner can break strict convexity. Treat a
        // polygon that exceeds the geometric bound as invalid input.
        let mut push = |vertex| {
            let slot = polygon.get_mut(len).ok_or(PaintError::InvalidBounds)?;
            *slot = vertex;
            len += 1;
            Ok(())
        };
        let axis = |p: P| if edge < 2 { p.x } else { p.y };
        for &p in &input[..end] {
            // Always intersect the same way along a shared edge, independent
            // of winding. Points on the clip edge are emitted exactly once.
            let (lo, hi) = if axis(prev) <= axis(p) {
                (prev, p)
            } else {
                (p, prev)
            };
            if axis(lo) < limit && limit < axis(hi) {
                let a = axis(lo);
                let b = axis(hi);
                let span = b - a;
                let t = if span.is_finite() {
                    (limit - a) / span
                } else {
                    // Opposite finite endpoints can be more than f64::MAX apart.
                    (limit * 0.5 - a * 0.5) / (b * 0.5 - a * 0.5)
                };
                push(if edge < 2 {
                    P::new(limit, interpolate(lo.y, hi.y, t))
                } else {
                    P::new(interpolate(lo.x, hi.x, t), limit)
                })?;
            }
            let inside = if edge.is_multiple_of(2) {
                axis(p) >= limit
            } else {
                axis(p) <= limit
            };
            if inside {
                push(p)?;
            }
            prev = p;
        }
        if len < 3 {
            return Ok(());
        }
    }
    for i in 2..len {
        let triangle = [polygon[0], polygon[i - 1], polygon[i]];
        let signed_area = area(triangle);
        if !signed_area.is_finite() {
            return Err(PaintError::InvalidBounds);
        }
        if signed_area != 0.0 {
            emit(triangle);
        }
    }
    Ok(())
}

// Keep a rounded intersection on the edge segment so it cannot escape a
// previous clip plane. Only opposite signs can overflow the difference.
fn interpolate(a: f64, b: f64, t: f64) -> f64 {
    let delta = b - a;
    if delta.is_finite() {
        // A nonnegative t moves away from a. Only b can be overshot.
        let value = a + delta * t;
        if b < a { value.max(b) } else { value.min(b) }
    } else {
        a * (1. - t) + b * t
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DisplayList;

    #[test]
    fn extreme_edges_retain_coverage_in_both_windings() -> Result<(), PaintError> {
        let a = P::new(0., 0.);
        let b = P::new(-0.5, -1e308);
        let c = P::new(0.4, 1e308);
        // The far edge crosses the horizontal axis at -0.05. Subtracting
        // its endpoints overflows, even though the input area is finite.
        // The narrow box clips in X first, the wider one only in Y.
        for half_width in [0.25, 1.] {
            let clip = Rect::from_xywh(-half_width, -0.5, half_width * 2., 1.);
            for points in [[a, b, c], [a, c, b]] {
                let face = Triangle::new(points, [1.; 4]);
                face.validate()?;
                let list = DisplayList::build(|p| p.with_clip(clip, |p| p.triangle(face)))?;
                let mut covered = 0.;
                for primitive in list.primitives() {
                    let Primitive::Triangle(triangle) = primitive else {
                        panic!("unexpected primitive");
                    };
                    triangle.validate()?;
                    for point in triangle.points {
                        assert!((-half_width..=half_width).contains(&point.x));
                        assert!((-0.5..=0.5).contains(&point.y));
                    }
                    covered += area(triangle.points).abs() * 0.5;
                }
                assert!((covered - 0.05).abs() < 1e-14, "area {covered}");
            }
        }
        Ok(())
    }

    #[test]
    fn clipped_area_overflow_rolls_back_the_batch() -> Result<(), PaintError> {
        let clip = Rect::from_xywh(-1e154, -1.5e154, 3e154, 3e154);
        let small = [P::new(0., 0.), P::new(1., 0.), P::new(0., 1.)];
        // Clipping changes the fan origin. The cross products of the new
        // edges can overflow even when the original products are finite.
        let large = [
            P::new(0., 0.),
            P::new(1.1e154, 1.1e154),
            P::new(-1.1e154, -1.2e154),
        ];
        assert!(area(large).is_finite());
        let ramp = Gradient::angled(0., [(0., [1.; 4]), (1., [0.; 4])]);
        let list = DisplayList::build(|p| {
            p.with_clip(clip, |p| {
                p.fill_triangles([small], [1.; 4])?;
                assert_eq!(
                    p.fill_triangles([small, large], [1.; 4]),
                    Err(PaintError::InvalidBounds)
                );
                assert_eq!(
                    p.fill_triangles_gradient([small, large], clip, &ramp),
                    Err(PaintError::InvalidBounds)
                );
                Ok(())
            })
        })?;
        assert_eq!(list.len(), 1);
        assert!(list.gradients().is_empty());
        assert_eq!(
            list.primitives().next(),
            Some(Primitive::Triangle(Triangle::new(small, [1.; 4])))
        );
        Ok(())
    }

    #[test]
    fn clip_both_windings_and_exact_vertices_without_gaps_or_double_coverage() {
        let clip = Rect::from_xywh(1., 1., 2., 2.);
        let a = P::new(0., 0.);
        let b = P::new(4., 0.);
        let c = P::new(4., 4.);
        let d = P::new(0., 4.);
        let fill = |points| Triangle::new(points, [1.; 4]);
        let list = DisplayList::build(|p| {
            p.with_clip(clip, |p| {
                for points in [[a, b, c], [a, d, c], [a, a, b], [a, b, P::new(1., 1.)]] {
                    p.triangle(fill(points))?;
                }
                p.triangle(Triangle::new([a, b, c], [0.; 4]))
            })
        })
        .unwrap();
        let mut covered = 0.;
        for primitive in list.primitives() {
            let Primitive::Triangle(t) = primitive else {
                panic!()
            };
            covered += area(t.points).abs() * 0.5;
            for point in t.points {
                assert!((1.0..=3.0).contains(&point.x) && (1.0..=3.0).contains(&point.y));
            }
        }
        assert_eq!(covered, 4.);
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn triangle_lists_share_one_ramp_and_reject_a_late_invalid_vertex_atomically() {
        let a = P::new(2., 1.);
        let b = P::new(12., 1.);
        let c = P::new(12., 9.);
        let d = P::new(2., 9.);
        let bounds = Rect::from_xywh(2., 1., 10., 8.);
        let fill = Gradient::angled(0., [(0., [1.; 4]), (1., [0.; 4])]);
        let bad = [[a, b, c], [a, c, P::new(f64::NAN, 0.)]];
        let list = DisplayList::build(|p| {
            p.fill_triangles_gradient([[a, b, c], [c, d, a]], bounds, &fill)?;
            assert_eq!(
                p.fill_triangles(bad, [1.; 4]),
                Err(PaintError::InvalidBounds)
            );
            assert_eq!(
                p.fill_triangles_gradient(bad, bounds, &fill),
                Err(PaintError::InvalidBounds)
            );
            p.fill_triangles_gradient([[a, b, b]], bounds, &fill)
        })
        .unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list.gradients(), &[fill]);
        assert!(
            list.primitives()
                .all(|p| matches!(p, Primitive::GradientTriangle { gradient: 0, .. }))
        );
    }

    #[test]
    fn clipping_validates_even_in_empty_scopes() {
        let invalid = Triangle::new([P::new(f64::INFINITY, 0.); 3], [1.; 4]);
        assert_eq!(
            DisplayList::build(
                |p| p.with_clip(Rect::from_xywh(0., 0., 0., 0.), |p| p.triangle(invalid))
            ),
            Err(PaintError::InvalidBounds)
        );
    }
}
