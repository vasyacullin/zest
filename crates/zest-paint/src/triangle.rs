use super::{Clip, Command, PaintError, Painter, Primitive, validate_color};
use zest_core::geometry::{Logical, Point, Rect};

type P = Point<Logical>;

/// One filled triangle in logical coordinates. Both winding orders are valid.
/// Coincident or collinear vertices emit no geometry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Triangle {
    pub points: [P; 3],
    pub color: [f32; 4],
}

impl Triangle {
    pub const fn new(points: [P; 3], color: [f32; 4]) -> Self {
        Self { points, color }
    }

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

impl Painter<'_> {
    pub fn triangle(&mut self, triangle: Triangle) -> Result<(), PaintError> {
        triangle.validate()?;
        if triangle.color[3] == 0.0 || area(triangle.points) == 0.0 {
            return Ok(());
        }
        match self.clip {
            Clip::Empty => {}
            Clip::Unbounded => self.emit_triangle(triangle),
            Clip::Bounds(clip) => {
                clip_triangle(triangle.points, clip, |points| {
                    self.emit_triangle(Triangle::new(points, triangle.color));
                });
            }
        }
        Ok(())
    }

    fn emit_triangle(&mut self, triangle: Triangle) {
        self.list.order.push(Command::Shape(self.list.shapes.len()));
        self.list.shapes.push(Primitive::Triangle(triangle));
    }
}

// Sutherland–Hodgman. Clipping a convex polygon by one half plane adds at
// most one vertex, so a triangle clipped by a rectangle needs at most seven.
// The common fully visible and fully rejected cases need no intersections.
fn clip_triangle(points: [P; 3], clip: Rect<Logical>, mut emit: impl FnMut([P; 3])) {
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
        return;
    }
    let mask = a | b | c;
    if mask == 0 {
        emit(points);
        return;
    }

    let mut polygon = [points[0]; 7];
    polygon[..3].copy_from_slice(&points);
    let mut len = 3;
    for (edge, limit) in [left, right, top, bottom].into_iter().enumerate() {
        if mask & (1 << edge) == 0 {
            continue;
        }
        let input = polygon;
        let mut prev = input[len - 1];
        let end = len;
        len = 0;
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
                let t = (limit - axis(lo)) / (axis(hi) - axis(lo));
                polygon[len] = if edge < 2 {
                    P::new(limit, lo.y + (hi.y - lo.y) * t)
                } else {
                    P::new(lo.x + (hi.x - lo.x) * t, limit)
                };
                len += 1;
            }
            if code(p) & (1 << edge) == 0 {
                polygon[len] = p;
                len += 1;
            }
            prev = p;
        }
        if len < 3 {
            return;
        }
    }
    for i in 2..len {
        let triangle = [polygon[0], polygon[i - 1], polygon[i]];
        if area(triangle) != 0.0 {
            emit(triangle);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DisplayList;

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
