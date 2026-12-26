# Vector graphics in Zest

[Zest](../README.md) · [Documentation](index.md) · **English** · [Русский](ru/paths.md) · [简体中文](zh-CN/paths.md) · [Español](es/paths.md) · [日本語](ja/paths.md) · [Português (Brasil)](pt-BR/paths.md)

**On this page** · [Vector drawing](#vector-drawing) · [Multi-stop gradients](#multi-stop-gradients) · [Isolated layers](#isolated-layers) · [Clipping](#clipping)

## Vector drawing

`Painter::triangle`, `Painter::gradient`, `Painter::fill_gradient` and the
typed `CanvasTransform` are available in the default build. `paths` adds
reusable [Lyon](https://docs.rs/lyon_tessellation/1.0.23/lyon_tessellation/)
meshes for filled and stroked paths. It works with or without the widget and
GPU features. The [field journal](../demos/adaptive/src/art.rs) caches its
illustrations and fits the same geometry to several viewports.

> **Copying Rust examples.** Lines starting with `# ` (a hash and a space) support rustdoc tests. For use in an existing function, copy the visible logic and keep your own error handling. Leave Rust attributes such as `#[derive(...)]` intact.

```rust
use zest::{
    geometry::{Canvas, CanvasTransform, Point, Rect},
    paint::{DisplayList, Gradient, LinearGradient, PaintError, path::{Path, PathMesh, point}},
};

let mut curve = Path::builder();
curve.begin(point(4., 40.));
curve.cubic_bezier_to(point(24., 8.), point(48., 48.), point(76., 10.));
curve.end(false);
let mesh = PathMesh::stroke(&curve.build(), 3., 0.1)?;

let bounds = Rect::from_xywh(12., 8., 320., 180.);
let view = CanvasTransform::fit(Rect::from_xywh(0., 0., 80., 45.), bounds).unwrap();
let ink = Gradient::angled(0., [
    (0., [0.37, 0.94, 0.53, 1.]),
    (0.5, [0.15, 0.79, 1., 1.]),
    (1., [0.88, 0.52, 1., 1.]),
]);
let list = DisplayList::build(|p| p.with_clip(bounds, |p| {
    p.gradient(LinearGradient::vertical(
        bounds, [0.04, 0.10, 0.15, 1.], [0.01, 0.02, 0.06, 1.],
    ).radius(12.))?;
    p.mesh_gradient(&mesh, view, bounds, &ink)
}))?;
assert!(!list.is_empty());
assert_eq!(list.gradients().len(), 1);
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

Use `p.mesh(&mesh, view, color)` for a solid fill. With `mesh_gradient`,
the view maps the path into logical pixels. The gradient uses one rectangle
in that same space for the entire path, including all contours and holes.
The rectangle positions the fill. Use `with_clip` to trim the geometry.
For individual triangles, `p.triangle_gradient(points, bounds, &ink)` also
works without the `paths` feature. Share `bounds` across adjacent triangles
to align their colors.

`CanvasTransform::fit` scales the axes independently. Use `Affine::scale`,
`rotation`, `translation` and `then` to compose another view. The inverse maps
logical pointer positions back to document space. Check the rectangular
viewport clip before picking. DPI is applied once by the renderer.

### Multi-stop gradients

`LinearGradient` draws a two-color horizontal or vertical fill. Use `Gradient`
for more stops, arbitrary directions and repeated patterns. Both take straight
linear RGBA and interpolate in premultiplied linear light.
The [widget prelude](widgets.md#editing-gradients) also accepts sRGB `Color` values in
`(offset, color)` pairs.

```rust
use zest::{
    geometry::Rect,
    paint::{DisplayList, Gradient, GradientSpread, PaintError},
};

let stripes = Gradient::linear([0., 0.], [0.25, 0.], [
    (0., [0.02, 0.06, 0.2, 1.]),
    (0.5, [0.05, 0.8, 0.6, 1.]),
    (0.5, [1., 0.6, 0.1, 1.]),
    (1., [0.4, 0.1, 0.3, 1.]),
]).spread(GradientSpread::Reflect);
let bounds = Rect::from_xywh(12., 8., 320., 180.);
let list = DisplayList::build(|p| p.fill_gradient(bounds, 16., &stripes))?;
assert_eq!(list.len(), 1);
assert_eq!(stripes.sample(0.5)?, [1., 0.6, 0.1, 1.]);
# Ok::<(), PaintError>(())
```

| Constructor | How Zest places the stops |
| --- | --- |
| `Gradient::angled(radians, stops)` | Span the box in the given direction. Zero points right. Positive angles turn clockwise. |
| `Gradient::linear(start, end, stops)` | Project onto the segment between two distinct points. The physical aspect ratio determines the direction. |
| `Gradient::radial(center, radii, stops)` | Start at the center and reach one at the ellipse with the given positive radii. |
| `Gradient::conic(center, radians, stops)` | Travel clockwise for one turn from the given angle. Match the first and last colors for a seamless join. |

Points and radii use fractions of the original width and height. A center of
`[0.5, 0.5]` stays in the middle when the panel resizes. Supply at least two
stops in nondecreasing order between 0 and 1. Adjacent stops with the same
offset create a hard edge. The last one at that offset wins. The first and
last colors extend into any gaps at the ends. Outside the unit interval,
`Pad` holds the endpoint colors, `Repeat` starts over and `Reflect` reverses
direction. `sample(t)` returns straight linear RGBA for a ramp coordinate.

Cloning a gradient shares its colors. `stops_mut()` copies them on the first
write if a clone or an earlier frame still holds them. Call `validate()` to
check edits before painting. One visible fill emits one
`Primitive::GradientFill`. Its `gradient` index resolves in
`DisplayList::gradients()` on the same snapshot. For a mesh, all visible
`Primitive::GradientTriangle` commands share a single entry.

For an existing triangle list, `fill_triangles` takes one linear RGBA color
and `fill_triangles_gradient` takes one bounding rectangle and gradient for
the whole iterator. Both skip degenerate faces and roll back the call if a
later vertex is invalid. Neither requires the `paths` feature.

### Isolated layers

Use `with_opacity` to fade a drawing as one object. In the example the
right square covers the left one completely where they overlap. The group
then blends with the background at half opacity.

```rust
use zest::{geometry::Rect, paint::{DisplayList, PaintError, Quad}};

let list = DisplayList::build(|p| {
    p.with_opacity(0.5, |p| {
        p.quad(Quad {
            bounds: Rect::from_xywh(0., 0., 40., 40.),
            color: [1., 0., 0., 1.],
        })?;
        p.quad(Quad {
            bounds: Rect::from_xywh(20., 0., 40., 40.),
            color: [0., 0., 1., 1.],
        })
    })
})?;
assert_eq!(list.quads().len(), 2);
# Ok::<(), PaintError>(())
```

For color adjustments use `p.with_layer(Layer::opacity(0.5).saturation(0.), draw)`.
Nested groups resolve from the inside out. A nonidentity layer starts
transparent. A blur in it samples only earlier draws in that group. A rounded
clip around it masks the completed image, so overlapping shapes have the
same edge coverage as a single shape. A clip inside the layer masks its
individual children. `with_screen_masks` accepts masks in window coordinates
even if the children change transforms.

The renderer computes luminance with linear RGB weights 0.2126, 0.7152 and
0.0722. It adjusts saturation about that luminance, multiplies brightness,
then applies contrast about linear 0.5. The result is clamped to the color
range before opacity scales both premultiplied RGB and alpha. Opacity ranges
from 0 to 1. Each filter ranges from 0 to 16 with a neutral value of 1.
All settings must be finite.

`Layer::IDENTITY` inlines the commands, including any backdrop operations.
Zero opacity runs and validates the closure without recording geometry.
A failed scope rolls back its commands, images, gradients and masks.
Both scopes restore the incoming transform.

### Clipping

A clip trims the visible part without moving stops or corners. Rounded corners affect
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
