//! Optional, reusable tessellation for Bézier paths. Build a [Path] with
//! [Path::builder], then keep a [PathMesh] in application or asset state.
//! The mesh owns neither a device nor a window. Cloning shares the buffers.
use super::{Gradient, PaintError, Painter, triangle::TriangleFill};
use lyon_tessellation::{
    BuffersBuilder, FillOptions, FillTessellator, FillVertex, LineCap, LineJoin, StrokeOptions,
    StrokeTessellator, StrokeVertex, VertexBuffers, math, path::Event,
};
pub use lyon_tessellation::{FillRule, math::point, path::Path};
use std::sync::Arc;
use zest_core::geometry::{Canvas, CanvasTransform, Logical, Point, Rect};

type Geometry = VertexBuffers<Point<Canvas>, u32>;

/// A fill or a round stroke in canvas units. The tolerance is the allowed
/// flattening error in these units, before [CanvasTransform] or device scale.
/// Choose a tolerance resolvable by the f32 source coordinates (at least
/// 1e-8). For a 2× view at 2× DPI, 0.0625 gives a quarter-pixel tolerance.
#[derive(Clone, Debug)]
pub struct PathMesh(Arc<Geometry>);

impl PathMesh {
    /// Fill with the even-odd rule. Nested contours create holes.
    pub fn fill(path: &Path, tolerance: f32) -> Result<Self, PaintError> {
        Self::fill_with_rule(path, tolerance, FillRule::EvenOdd)
    }

    /// Tessellate a fill using the supplied winding rule and canvas-space tolerance.
    /// Invalid coordinates, insufficient precision or tessellation failure return
    /// [PaintError::InvalidPath].
    pub fn fill_with_rule(path: &Path, tolerance: f32, rule: FillRule) -> Result<Self, PaintError> {
        validate(path, tolerance, 0.)?;
        let mut geometry = Geometry::with_capacity(0, 0);
        let options = FillOptions::default()
            .with_tolerance(tolerance)
            .with_fill_rule(rule);
        FillTessellator::new()
            .tessellate_path(
                path,
                &options,
                &mut BuffersBuilder::new(&mut geometry, |v: FillVertex<'_>| canvas(v.position())),
            )
            .map_err(|_| PaintError::InvalidPath)?;
        Self::finish(geometry)
    }

    /// Stroke width is in canvas units. Caps and joins are round.
    pub fn stroke(path: &Path, width: f32, tolerance: f32) -> Result<Self, PaintError> {
        if !width.is_finite() || width <= 0. {
            return Err(PaintError::InvalidStroke);
        }
        validate(path, tolerance, width)?;
        let mut geometry = Geometry::with_capacity(0, 0);
        let options = StrokeOptions::default()
            .with_tolerance(tolerance)
            .with_line_width(width)
            .with_line_join(LineJoin::Round)
            .with_line_cap(LineCap::Round);
        StrokeTessellator::new()
            .tessellate_path(
                path,
                &options,
                &mut BuffersBuilder::new(&mut geometry, |v: StrokeVertex<'_, '_>| {
                    canvas(v.position())
                }),
            )
            .map_err(|_| PaintError::InvalidPath)?;
        Self::finish(geometry)
    }

    /// Number of triangles in the shared mesh before transformation and clipping.
    pub fn triangle_count(&self) -> usize {
        self.0.indices.len() / 3
    }

    fn finish(geometry: Geometry) -> Result<Self, PaintError> {
        if geometry
            .vertices
            .iter()
            .any(|p| !p.x.is_finite() || !p.y.is_finite())
        {
            return Err(PaintError::InvalidPath);
        }
        Ok(Self(Arc::new(geometry)))
    }
}

fn canvas(p: math::Point) -> Point<Canvas> {
    Point::new(p.x.into(), p.y.into())
}

fn validate(path: &Path, tolerance: f32, width: f32) -> Result<(), PaintError> {
    // Lyon's flatteners require at least geom::Scalar::EPSILON squared.
    // Keep squared distances finite and reject sub-precision tolerances before
    // they cause an excessive number of subdivisions for ordinary UI paths.
    let limit = (tolerance / f32::EPSILON).min(f32::MAX.sqrt() / 16.);
    let fits = |p: math::Point| p.x.abs() <= limit && p.y.abs() <= limit;
    if !tolerance.is_finite()
        || tolerance < 1e-8
        || width > limit
        || !path.iter().all(|e| match e {
            Event::Begin { at } => fits(at),
            Event::Line { to, .. } => fits(to),
            Event::Quadratic { ctrl, to, .. } => fits(ctrl) && fits(to),
            Event::Cubic {
                ctrl1, ctrl2, to, ..
            } => fits(ctrl1) && fits(ctrl2) && fits(to),
            Event::End { .. } => true,
        })
    {
        return Err(PaintError::InvalidPath);
    }
    Ok(())
}

impl Painter<'_> {
    /// Apply the transform, clip triangles and append them in paint order.
    /// If a transform overflows, no part of the mesh remains in the list.
    pub fn mesh(
        &mut self,
        mesh: &PathMesh,
        transform: CanvasTransform,
        color: [f32; 4],
    ) -> Result<(), PaintError> {
        self.paint_mesh(mesh, transform, TriangleFill::Solid(color))
    }

    /// Apply one continuous gradient to a filled or stroked path. The view
    /// maps the mesh to logical space. `bounds` positions the gradient in
    /// that space, independently of clipping and tessellation.
    pub fn mesh_gradient(
        &mut self,
        mesh: &PathMesh,
        transform: CanvasTransform,
        bounds: Rect<Logical>,
        gradient: &Gradient,
    ) -> Result<(), PaintError> {
        self.paint_mesh(mesh, transform, TriangleFill::Gradient(bounds, gradient))
    }

    fn paint_mesh(
        &mut self,
        mesh: &PathMesh,
        transform: CanvasTransform,
        fill: TriangleFill<'_>,
    ) -> Result<(), PaintError> {
        if !transform.is_finite() {
            return Err(PaintError::InvalidPath);
        }
        let triangles = mesh
            .0
            .indices
            .as_chunks::<3>()
            .0
            .iter()
            .map(|indices| indices.map(|i| transform.map(mesh.0.vertices[i as usize])));
        self.triangles(triangles, fill)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DisplayList, Primitive};

    fn nested() -> Path {
        let mut b = Path::builder();
        for (lo, hi) in [(0., 10.), (2., 8.)] {
            b.begin(point(lo, lo));
            b.line_to(point(hi, lo));
            b.line_to(point(hi, hi));
            b.line_to(point(lo, hi));
            b.close();
        }
        b.build()
    }

    #[test]
    fn fill_rules_survive_scaling_reflection_and_clipping() {
        let path = nested();
        let even = PathMesh::fill(&path, 0.1).unwrap();
        let nonzero = PathMesh::fill_with_rule(&path, 0.1, FillRule::NonZero).unwrap();
        let map = CanvasTransform::new([-2., 0., 0., 2., 20., 0.]);
        for (mesh, expected) in [(even, 128.), (nonzero, 200.)] {
            let list = DisplayList::build(|p| {
                p.with_clip(Rect::from_xywh(0., 0., 10., 20.), |p| {
                    p.mesh(&mesh, map, [1.; 4])
                })
            })
            .unwrap();
            let mut area = 0.;
            for primitive in list.primitives() {
                let Primitive::Triangle(t) = primitive else {
                    panic!()
                };
                let [a, b, c] = t.points;
                area += ((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)).abs() * 0.5;
            }
            assert!((area - expected).abs() < 1e-6);
        }
    }

    #[test]
    fn meshes_share_one_ramp_across_clipped_triangles_and_roll_back_on_error() {
        let path = nested();
        let bounds = Rect::from_xywh(0., 0., 20., 20.);
        let crop = Rect::from_xywh(2., 2., 16., 16.);
        let view = CanvasTransform::new([-2., 0., 0., 2., 20., 0.]);
        let fill = Gradient::angled(0.3, [(0., [1.; 4]), (1., [0.; 4])]);
        let clear = Gradient::angled(0.3, [(0., [0.; 4]), (1., [0.; 4])]);
        let invalid = Gradient::angled(0., [(0., [1.; 4])]);
        for mesh in [
            PathMesh::fill(&path, 0.1).unwrap(),
            PathMesh::stroke(&path, 1., 0.1).unwrap(),
        ] {
            let list = DisplayList::build(|p| {
                p.mesh_gradient(&mesh, view, bounds, &clear)?;
                p.with_clip(Rect::from_xywh(30., 30., 2., 2.), |p| {
                    assert_eq!(
                        p.mesh_gradient(&mesh, view, bounds, &invalid),
                        Err(PaintError::InvalidGradient)
                    );
                    p.mesh_gradient(&mesh, view, bounds, &fill)
                })?;
                p.with_rounded_clip(crop, 2., |p| p.mesh_gradient(&mesh, view, bounds, &fill))?;
                let overflow = CanvasTransform::new([1e308, 0., 0., 1., 0., 0.]);
                assert_eq!(
                    p.mesh_gradient(&mesh, overflow, bounds, &fill),
                    Err(PaintError::InvalidBounds)
                );
                Ok(())
            })
            .unwrap();
            let solid = DisplayList::build(|p| {
                p.with_rounded_clip(crop, 2., |p| p.mesh(&mesh, view, [1.; 4]))
            })
            .unwrap();
            assert!(list.len() > 1);
            assert_eq!(list.len(), solid.len());
            assert_eq!(list.gradients(), std::slice::from_ref(&fill));
            assert_eq!(list.rounded_clips(), solid.rounded_clips());
            for (a, b) in list.primitives().zip(solid.primitives()) {
                let Primitive::Triangle(t) = b else { panic!() };
                assert_eq!(
                    a,
                    Primitive::GradientTriangle {
                        points: t.points,
                        bounds,
                        gradient: 0
                    }
                );
            }
        }
    }

    #[test]
    fn reusable_curves_strokes_and_invalid_parameters() {
        let mut b = Path::builder();
        b.begin(point(0., 0.));
        b.quadratic_bezier_to(point(10., -10.), point(20., 0.));
        b.cubic_bezier_to(point(30., 10.), point(40., -10.), point(50., 0.));
        b.end(false);
        let path = b.build();
        let mesh = PathMesh::stroke(&path, 2., 0.1).unwrap();
        assert!(mesh.triangle_count() > 8);
        assert!(PathMesh::fill(&path, 0.1).unwrap().triangle_count() > 1);
        for t in [0., -1., f32::INFINITY, f32::NAN, 1e-35] {
            assert_eq!(
                PathMesh::fill(&path, t).unwrap_err(),
                PaintError::InvalidPath
            );
        }
        assert_eq!(
            PathMesh::stroke(&path, 0., 0.1).unwrap_err(),
            PaintError::InvalidStroke
        );
        let map = CanvasTransform::new([1., 0., 0., 1., 10., 10.]);
        let list = DisplayList::build(|p| {
            p.mesh(&mesh, map, [1.; 4])?;
            assert_eq!(
                p.mesh(&mesh, CanvasTransform::new([f64::NAN; 6]), [1.; 4]),
                Err(PaintError::InvalidPath)
            );
            let overflow = CanvasTransform::new([1e307, 0., 0., 1., 0., 0.]);
            assert_eq!(
                p.mesh(&mesh, overflow, [1.; 4]),
                Err(PaintError::InvalidBounds)
            );
            Ok(())
        })
        .unwrap();
        let once = DisplayList::build(|p| p.mesh(&mesh, map, [1.; 4])).unwrap();
        assert_eq!(list, once);
        assert!(!list.is_empty());
    }
}
