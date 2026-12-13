## Vector drawing

`Painter::triangle`, `Painter::gradient` and the typed `CanvasTransform` are
available in the default build. `paths` adds reusable [Lyon](https://docs.rs/lyon_tessellation/1.0.23/lyon_tessellation/)
meshes for filled and stroked paths. It works with or without the widget and
GPU features. The [field journal](../demos/adaptive/src/art.rs) caches its
illustrations and fits the same geometry to several viewports.

```rust
use zest::{
    geometry::{Canvas, CanvasTransform, Point, Rect},
    paint::{DisplayList, LinearGradient, PaintError, path::{Path, PathMesh, point}},
};

let mut curve = Path::builder();
curve.begin(point(4., 40.));
curve.cubic_bezier_to(point(24., 8.), point(48., 48.), point(76., 10.));
curve.end(false);
let mesh = PathMesh::stroke(&curve.build(), 3., 0.1)?;

let bounds = Rect::from_xywh(12., 8., 320., 180.);
let view = CanvasTransform::fit(Rect::from_xywh(0., 0., 80., 45.), bounds).unwrap();
let list = DisplayList::build(|p| p.with_clip(bounds, |p| {
    p.gradient(LinearGradient::vertical(
        bounds, [0.04, 0.10, 0.15, 1.], [0.01, 0.02, 0.06, 1.],
    ).radius(12.))?;
    p.mesh(&mesh, view, [0.37, 0.94, 0.53, 1.])
}))?;
assert!(!list.is_empty());
let document = Point::<Canvas>::new(24., 16.);
let pointer = view.map(document);
assert_eq!(view.inverse().unwrap().map(pointer), document);
# Ok::<(), PaintError>(())
```

Path vertices, stroke width and curve tolerance are in document units.
`PathMesh::fill` uses even-odd winding. Use `fill_with_rule` for nonzero
winding. `stroke` has round caps and joins. Clone a mesh cheaply, then apply
a new transform or color at paint time. Each visible triangle enters the
display list in painter order. A path is tessellated once per construction.
Rebuild with a smaller tolerance if zooming far enough to expose line segments.
The input is intended for trusted application geometry.

`CanvasTransform::fit` scales the axes independently. Use `Affine::scale`,
`rotation`, `translation` and `then` to compose another view. The inverse maps
logical pointer positions back to document space. Check the rectangular
viewport clip before picking. DPI is applied once by the renderer.

Gradient stops use straight linear RGBA. The shader interpolates premultiplied
values from left to right or top to bottom across the original bounds. A clip
trims the visible part without moving stops or corners. Rounded corners affect
the gradient itself. To mask a group of primitives together, give the painter
the original bounds before cropping or scrolling.

```rust
use zest::{
    geometry::Rect,
    paint::{DisplayList, LinearGradient, PaintError},
};

let bounds = Rect::from_xywh(8., 8., 96., 96.);
let list = DisplayList::build(|p| {
    p.with_rounded_clip(bounds, 48., |p| {
        let sky = [0.04, 0.12, 0.32, 1.0];
        let sun = [1.0, 0.72, 0.18, 1.0];
        p.gradient(LinearGradient::vertical(bounds, sky, sun))?;
        p.circle(bounds.origin, 42., sun)
    })
})?;
assert_eq!(list.rounded_clips()[0].range, 0..2);
# Ok::<(), PaintError>(())
```

The GPU uses the minimum coverage across the chain, so repeated masks keep
the same edge opacity. `with_clips` combines a rectangular crop with a slice
of `RoundedClip` values in outermost-first order. A zero radius takes the
rectangular path. Negative or nonfinite radii fail before the callback runs.

Triangle edges use raster coverage. For a smoother silhouette set
`RendererOptions::sample_count` to 4 in a GPU application. A window or
offscreen capture then reuses a multisampled color attachment at the current
physical size. The default is 1. The gallery, journal and workbench accept
`--samples 1` or `--samples 4`.
