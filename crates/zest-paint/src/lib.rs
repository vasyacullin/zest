//! Backend-independent paint snapshots. Nested rectangular clips intersect on
//! the CPU. Rounded masks retain their original bounds for fragment coverage.
//! Cropping a shape preserves the original corners and stroke.
mod cache;
mod clip;
mod gradient;
mod layer;
#[cfg(feature = "paths")]
pub mod path;
mod shadow;
mod shape;
mod triangle;
pub use cache::DisplayListCache;
use clip::Clip;
pub use gradient::{
    Gradient, GradientDirection, GradientKind, GradientSpread, GradientStop, LinearGradient,
    SrgbGradient,
};
pub use layer::Layer;
pub use shadow::Shadow;
pub use shape::{Line, RoundedRect};
use std::fmt;
pub use triangle::Triangle;
pub use zest_core::geometry::RoundedClip;
use zest_core::geometry::{Affine, Logical, Point, Rect};
use zest_core::resource::ResourceId;

/// Resource tag that distinguishes image handles from other resource IDs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ImageResource {}
/// An opaque image handle resolved by the renderer or host when drawing.
pub type ImageId = ResourceId<ImageResource>;

/// Coordinate space for normalized texture coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Uv {}

/// Normalized UVs address texture pixels. Tint is straight linear RGBA.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Image {
    /// Image to sample. The owner keeps its pixels available for rendering.
    pub id: ImageId,
    /// Destination rectangle in logical pixels.
    pub bounds: Rect<Logical>,
    /// Source rectangle in the unit square, with the origin at the top left.
    pub uv: Rect<Uv>,
    /// Straight linear RGBA multiplier. White with alpha one preserves the sample.
    pub tint: [f32; 4],
    /// Set for a host texture with RGB multiplied by alpha in linear light.
    /// Automatic widget images carry their own sampling convention.
    pub premultiplied: bool,
}
impl Image {
    /// Draw the entire image into `bounds` with white tint and straight alpha.
    pub fn new(id: ImageId, bounds: Rect<Logical>) -> Self {
        Self {
            id,
            bounds,
            uv: Rect::from_xywh(0.0, 0.0, 1.0, 1.0),
            tint: [1.0; 4],
            premultiplied: false,
        }
    }
    /// Check the destination, tint and nonempty normalized source rectangle.
    pub fn validate(&self) -> Result<(), PaintError> {
        Quad {
            bounds: self.bounds,
            color: self.tint,
        }
        .validate()?;
        if self.uv.is_empty()
            || self.uv.origin.x < 0.0
            || self.uv.origin.y < 0.0
            || self.uv.origin.x + self.uv.size.width > 1.0
            || self.uv.origin.y + self.uv.size.height > 1.0
        {
            return Err(PaintError::InvalidUv);
        }
        Ok(())
    }
}

/// One drawing or state command in [DisplayList::primitives] order.
/// Resolve gradient indices and mask ranges against the same snapshot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Primitive {
    /// Composite the next `count` commands as one isolated [Layer].
    /// The count includes nested layer markers and transform changes.
    /// A mask surrounding the layer applies to this command only. Inner
    /// masks are encoded on the child commands in their own ranges.
    Layer {
        /// Filters and opacity to apply once to the composited children.
        layer: Layer,
        /// Number of following commands in this group, excluding this marker.
        count: usize,
    },
    /// Blur previously painted content inside a rounded rectangle.
    Backdrop {
        /// Original filter region in logical pixels.
        bounds: Rect<Logical>,
        /// Part of the region that survives rectangular clipping.
        visible: Rect<Logical>,
        /// Corner radius of the filter region in logical pixels.
        radius: f32,
        /// Positive blur radius in logical pixels.
        blur: f32,
    },
    /// Set the logical transform for subsequent geometry. Has no area.
    Transform(zest_core::geometry::Affine<Logical, Logical>),
    /// Solid rectangle cropped to the rectangular clip.
    Quad(Quad),
    /// Textured rectangle with its UVs adjusted to the cropped destination.
    Image(Image),
    /// One solid triangle after clipping and triangulation.
    Triangle(Triangle),
    /// A filtered silhouette. The offset is applied relative to the original
    /// bounds. Only the padded, clipped support in `visible` needs rasterizing.
    Shadow {
        /// Original silhouette before translation and filtering.
        bounds: Rect<Logical>,
        /// Corner radius of the silhouette in logical pixels.
        radius: f32,
        /// Offset, blur and linear color of the shadow.
        shadow: Shadow,
        /// Clipped region including the shifted filter support.
        visible: Rect<Logical>,
    },
    /// Two-color linear fill evaluated over its original rectangle.
    Gradient {
        /// Original rectangle, colors, direction and clamped corner radius.
        gradient: LinearGradient,
        /// Part of the fill that survives rectangular clipping.
        visible: Rect<Logical>,
    },
    /// A multi-stop fill. The index belongs to [DisplayList::gradients] in
    /// this snapshot. The gradient is positioned relative to the full bounds.
    GradientFill {
        /// Original rectangle defining the gradient's coordinate space.
        bounds: Rect<Logical>,
        /// Clipped region to rasterize.
        visible: Rect<Logical>,
        /// Clamped corner radius in logical pixels.
        radius: f32,
        /// Index into [DisplayList::gradients].
        gradient: usize,
    },
    /// Clipped triangle with a common gradient coordinate system across
    /// the entire mesh. `bounds` positions the fill and does not crop it.
    GradientTriangle {
        /// Three clipped vertices in logical coordinates.
        points: [Point<Logical>; 3],
        /// Coordinate frame shared by triangles in this fill.
        bounds: Rect<Logical>,
        /// Index into [DisplayList::gradients].
        gradient: usize,
    },
    /// Bilinear fill interpolated in sRGB display space.
    SrgbGradient {
        /// Original rectangle, sRGB corner colors and clamped radius.
        gradient: SrgbGradient,
        /// Part of the fill that survives rectangular clipping.
        visible: Rect<Logical>,
    },
    /// The rasterizer draws only `visible` but evaluates coverage on `rect`.
    RoundedRect {
        /// Original box with clamped corner radius and inner stroke.
        rect: RoundedRect,
        /// Clipped region to rasterize using the original corners.
        visible: Rect<Logical>,
    },
    /// Round-capped line, clipped without creating new caps at clip edges.
    Line {
        /// Original segment, stroke width and color.
        line: Line,
        /// Clipped region to rasterize using the original caps.
        visible: Rect<Logical>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Command {
    Quad(usize),
    Image(usize),
    Shape(usize),
}

/// Straight-alpha linear RGBA in [0, 1]. The renderer premultiplies on upload.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quad {
    /// Nonempty rectangle in logical pixels.
    pub bounds: Rect<Logical>,
    /// Straight linear RGBA channels in `0..=1`.
    pub color: [f32; 4],
}

impl Quad {
    /// Check that the rectangle is finite and nonempty and every channel is in range.
    pub fn validate(&self) -> Result<(), PaintError> {
        if !finite_rect(self.bounds) || self.bounds.is_empty() {
            return Err(PaintError::InvalidBounds);
        }
        validate_color(self.color)
    }
}

fn validate_color(color: [f32; 4]) -> Result<(), PaintError> {
    if color
        .iter()
        .any(|c| !c.is_finite() || !(0.0..=1.0).contains(c))
    {
        return Err(PaintError::InvalidColor);
    }
    Ok(())
}

/// Failure to validate geometry, a paint parameter or a recorded operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaintError {
    /// A required extent is empty or coordinates or transforms are invalid.
    InvalidBounds,
    /// A color channel is nonfinite or outside `0..=1`.
    InvalidColor,
    /// A clip has nonfinite edges or an invalid transform.
    InvalidClip,
    /// An image's source rectangle is empty or outside the unit square.
    InvalidUv,
    /// A corner radius, blur radius or stroke width is invalid.
    InvalidStroke,
    /// Gradient geometry, stop count, offsets or sampling coordinate are invalid.
    InvalidGradient,
    /// Opacity is outside `0..=1` or a filter factor is outside `0..=16`.
    InvalidLayer,
    /// A path, transform or tessellation parameter cannot produce a valid mesh.
    #[cfg(feature = "paths")]
    InvalidPath,
}
impl fmt::Display for PaintError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidBounds => "paint coordinates must be finite and bounds nonempty",
            Self::InvalidColor => "RGBA channels must be finite and in [0, 1]",
            Self::InvalidClip => "clip coordinates and edges must be finite",
            Self::InvalidUv => "UV bounds must be finite, nonempty and within [0, 1]",
            Self::InvalidStroke => "invalid corner radius, blur radius or stroke width",
            Self::InvalidGradient => "invalid gradient geometry or stop positions",
            Self::InvalidLayer => "layer opacity must be in [0, 1] and filter factors in [0, 16]",
            #[cfg(feature = "paths")]
            Self::InvalidPath => "invalid vector path, transform or tessellation parameters",
        })
    }
}
impl std::error::Error for PaintError {}

fn finite_rect(rect: Rect<Logical>) -> bool {
    [
        rect.origin.x,
        rect.origin.y,
        rect.size.width,
        rect.size.height,
        rect.origin.x + rect.size.width,
        rect.origin.y + rect.size.height,
    ]
    .iter()
    .all(|n| n.is_finite())
}

/// One rounded mask over a contiguous range of painter-order primitives.
#[derive(Clone, Debug, PartialEq)]
pub struct RoundedClipSpan {
    /// Original mask geometry and its transform into window coordinates.
    pub clip: RoundedClip,
    /// Half-open command range in [DisplayList::primitives] order.
    pub range: std::ops::Range<usize>,
}

/// An immutable, validated sequence of clipped geometry and images. Contains opaque
/// image identities, no native GPU handles/ECS entities; buildable without a GPU.
///
/// ```
/// use zest_paint::{DisplayList, Quad};
/// use zest_core::geometry::{Logical, Rect};
/// let list = DisplayList::build(|painter| {
///     painter.with_clip(Rect::<Logical>::from_xywh(0.0, 0.0, 100.0, 80.0), |painter| {
///         painter.quad(Quad { bounds: Rect::from_xywh(50.0, 10.0, 100.0, 30.0), color: [1.0, 0.0, 0.0, 1.0] })
///     })
/// })?;
/// assert_eq!(list.quads()[0].bounds.size.width, 50.0);
/// # Ok::<(), zest_paint::PaintError>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DisplayList {
    quads: Vec<Quad>,
    images: Vec<Image>,
    gradients: Vec<Gradient>,
    shapes: Vec<Primitive>,
    order: Vec<Command>,
    masks: Vec<RoundedClipSpan>,
}

impl DisplayList {
    /// A failed builder returns no partial display list.
    pub fn build(
        build: impl FnOnce(&mut Painter<'_>) -> Result<(), PaintError>,
    ) -> Result<Self, PaintError> {
        let mut list = Self::default();
        list.record(build)?;
        Ok(list)
    }

    /// Discard previous commands and record a fresh list into the same buffers.
    /// Painting starts with the identity transform and no clip. An error leaves
    /// the list empty and its storage reusable. Unwinding through the builder
    /// also leaves the list empty, releasing the in-progress buffers.
    ///
    /// Use [Self::build] separately when the old contents must survive a failure.
    pub fn rebuild(
        &mut self,
        build: impl FnOnce(&mut Painter<'_>) -> Result<(), PaintError>,
    ) -> Result<(), PaintError> {
        // Keep partial commands private even if the caller catches a panic.
        let mut list = std::mem::take(self);
        list.clear();
        let result = list.record(build);
        if result.is_err() {
            list.clear();
        }
        *self = list;
        result
    }

    fn record(
        &mut self,
        build: impl FnOnce(&mut Painter<'_>) -> Result<(), PaintError>,
    ) -> Result<(), PaintError> {
        build(&mut Painter {
            list: self,
            clip: Clip::Unbounded,
            transform: Affine::IDENTITY,
        })
    }

    fn clear(&mut self) {
        self.quads.clear();
        self.images.clear();
        self.gradients.clear();
        self.shapes.clear();
        self.order.clear();
        self.masks.clear();
    }

    /// Visible solid rectangles in their relative paint order.
    pub fn quads(&self) -> &[Quad] {
        &self.quads
    }
    /// Visible image commands in their relative paint order. Useful when
    /// preparing textures without scanning geometry or copying a display list.
    pub fn images(&self) -> &[Image] {
        &self.images
    }
    /// Multi-stop fills in paint order, indexed by [Primitive::GradientFill]
    /// and [Primitive::GradientTriangle]. One mesh shares a single entry.
    /// Cloned snapshots share the immutable color stops.
    pub fn gradients(&self) -> &[Gradient] {
        &self.gradients
    }
    /// Number of paint commands, including transforms and layer boundaries.
    pub fn len(&self) -> usize {
        self.order.len()
    }
    /// Whether the list contains no drawing or state commands.
    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }
    /// Additional masks over [`Self::primitives`], children before parents.
    /// Two ranges are always nested or disjoint. An empty slice means that all
    /// clipping has already been applied to the geometry.
    pub fn rounded_clips(&self) -> &[RoundedClipSpan] {
        &self.masks
    }
    /// All primitives in painter order. Renderers must also apply
    /// [`Self::rounded_clips`] and resolve [`Self::gradients`] from this list.
    /// [Primitive::Layer] encloses a contiguous group of commands.
    /// `quads()` only includes plain quads.
    pub fn primitives(
        &self,
    ) -> impl ExactSizeIterator<Item = Primitive> + DoubleEndedIterator + '_ {
        self.order.iter().map(|command| match *command {
            Command::Quad(i) => Primitive::Quad(self.quads[i]),
            Command::Image(i) => Primitive::Image(self.images[i]),
            Command::Shape(i) => self.shapes[i],
        })
    }

    /// Resolve logical image handles to a particular renderer without changing
    /// the clip, tint or order of any primitive. The source stays immutable.
    pub fn try_map_images<E>(
        &self,
        mut resolve: impl FnMut(ImageId) -> Result<ImageId, E>,
    ) -> Result<Self, E> {
        let mut mapped = self.clone();
        for image in &mut mapped.images {
            image.id = resolve(image.id)?;
        }
        Ok(mapped)
    }
}

/// Builder for one snapshot. Clip scopes borrow a child painter, so the parent's
/// clip is restored even if application code catches a panic in a child scope.
pub struct Painter<'a> {
    list: &'a mut DisplayList,
    clip: Clip,
    transform: Affine<Logical, Logical>,
}
impl Painter<'_> {
    /// Number of commands emitted so far, in display list order.
    /// Use this to associate a range of primitives with a painted widget.
    pub fn primitive_count(&self) -> usize {
        self.list.len()
    }

    /// Blur only earlier content in this layer, inside a rounded box.
    /// Both radii are in logical pixels. A zero blur emits no command.
    pub fn backdrop_blur(
        &mut self,
        bounds: Rect<Logical>,
        radius: f32,
        blur: f32,
    ) -> Result<(), PaintError> {
        Quad {
            bounds,
            color: [0.; 4],
        }
        .validate()?;
        if !radius.is_finite() || radius < 0. || !blur.is_finite() || blur < 0. {
            return Err(PaintError::InvalidStroke);
        }
        if blur > 0. {
            self.shape(bounds, |visible| Primitive::Backdrop {
                bounds,
                visible,
                radius: radius.min((bounds.size.width.min(bounds.size.height) * 0.5) as f32),
                blur,
            });
        }
        Ok(())
    }
    /// Position subsequent commands in the current scope. Child clips
    /// inherit this transform and restore it when they finish.
    pub fn set_transform(
        &mut self,
        matrix: zest_core::geometry::Affine<Logical, Logical>,
    ) -> Result<(), PaintError> {
        if matrix.inverse().is_none() {
            return Err(PaintError::InvalidBounds);
        }
        if matrix == self.transform {
            return Ok(());
        }
        self.transform = matrix;
        if !matches!(self.clip, Clip::Empty) {
            self.push_shape(Primitive::Transform(matrix));
        }
        Ok(())
    }
    /// Validate and crop a solid rectangle, even when the clip is empty.
    /// Transparent and fully clipped quads emit no geometry.
    pub fn quad(&mut self, mut quad: Quad) -> Result<(), PaintError> {
        quad.validate()?;
        if quad.color[3] == 0.0 {
            return Ok(());
        }
        match self.clip {
            Clip::Empty => return Ok(()),
            Clip::Bounds(bounds) => match quad.bounds.intersection(&bounds) {
                None => return Ok(()),
                Some(bounds) => quad.bounds = bounds,
            },
            Clip::Unbounded => {}
        }
        self.list.order.push(Command::Quad(self.list.quads.len()));
        self.list.quads.push(quad);
        Ok(())
    }

    /// Validate the image and crop its UVs proportionally to the destination.
    /// A fully clipped image or a tint with zero alpha emits no command.
    ///
    /// ```
    /// use zest_core::geometry::Rect;
    /// use zest_paint::{DisplayList, Image, ImageId, PaintError};
    ///
    /// let id = ImageId::standalone();
    /// let list = DisplayList::build(|p| {
    ///     let image = Image::new(id, Rect::from_xywh(0., 0., 80., 40.));
    ///     p.with_clip(Rect::from_xywh(20., 0., 40., 40.), |p| p.image(image))
    /// })?;
    /// assert_eq!(list.images()[0].uv, Rect::from_xywh(0.25, 0., 0.5, 1.));
    /// # Ok::<(), PaintError>(())
    /// ```
    pub fn image(&mut self, mut image: Image) -> Result<(), PaintError> {
        image.validate()?;
        if image.tint[3] == 0.0 {
            return Ok(());
        }
        let bounds = match self.clip {
            Clip::Empty => return Ok(()),
            Clip::Unbounded => image.bounds,
            Clip::Bounds(clip) => match image.bounds.intersection(&clip) {
                Some(bounds) => bounds,
                None => return Ok(()),
            },
        };
        let original = image.bounds;
        let crop = |start: f64,
                    length: f64,
                    source_start: f64,
                    source_length: f64,
                    uv_start: f64,
                    uv_length: f64| {
            // Intersecting edges and subtracting their origins can round an
            // unchanged extent upward (24.8 -> 24.80000000000001). Clamp the
            // normalized edges before mapping, without relaxing input validation.
            let first = ((start - source_start) / source_length).clamp(0.0, 1.0);
            let last = ((start + length - source_start) / source_length).clamp(first, 1.0);
            let a = (uv_start + first * uv_length).clamp(0.0, 1.0);
            let b = (uv_start + last * uv_length).clamp(a, 1.0);
            (a, (b - a).min(1.0 - a))
        };
        let (u, width) = crop(
            bounds.origin.x,
            bounds.size.width,
            original.origin.x,
            original.size.width,
            image.uv.origin.x,
            image.uv.size.width,
        );
        let (v, height) = crop(
            bounds.origin.y,
            bounds.size.height,
            original.origin.y,
            original.size.height,
            image.uv.origin.y,
            image.uv.size.height,
        );
        if width == 0.0 || height == 0.0 {
            return Ok(());
        }
        image.uv = Rect::from_xywh(u, v, width, height);
        image.bounds = bounds;
        self.list.order.push(Command::Image(self.list.images.len()));
        self.list.images.push(image);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fractional_image_edges_remain_valid_after_unchanged_and_nested_clips() {
        let mut source = image();
        source.bounds = Rect::from_xywh(300.0, 280.0, 19.2, 24.8);
        let list = DisplayList::build(|p| {
            p.with_clip(Rect::from_xywh(300.0, 280.0, 320.0, 68.0), |p| {
                p.image(source)
            })
        })
        .unwrap();
        let Primitive::Image(clipped) = list.primitives().next().unwrap() else {
            panic!("image")
        };
        clipped.validate().unwrap();
        assert_eq!(clipped.uv.origin, source.uv.origin);
        assert!((clipped.uv.size.height - 1.0).abs() < 1e-14);
        let list = DisplayList::build(|p| {
            p.with_clip(Rect::from_xywh(304.1, 281.2, 15.1, 23.6), |p| {
                p.with_clip(Rect::from_xywh(307.3, 282.4, 11.9, 22.4), |p| {
                    p.image(source)
                })
            })
        })
        .unwrap();
        for primitive in list.primitives() {
            if let Primitive::Image(image) = primitive {
                image.validate().unwrap();
            }
        }
        let mut invalid = source;
        invalid.uv.size.height = 1.0001;
        assert!(DisplayList::build(|p| p.image(invalid)).is_err());
    }
    fn image() -> Image {
        let mut ids = zest_core::resource::ResourceArena::<ImageResource, _>::default();
        Image::new(ids.insert(()), Rect::from_xywh(0.0, 0.0, 100.0, 80.0))
    }
    #[test]
    fn image_clipping_preserves_uv_mapping_and_mixed_order() {
        let source = image();
        let list = DisplayList::build(|p| {
            p.quad(quad(0.0))?;
            p.with_clip(Rect::from_xywh(25.0, 20.0, 50.0, 40.0), |p| p.image(source))?;
            p.quad(quad(10.0))
        })
        .unwrap();
        let commands: Vec<_> = list.primitives().collect();
        assert!(matches!(commands[0], Primitive::Quad(_)));
        let Primitive::Image(clipped) = commands[1] else {
            panic!("image order")
        };
        assert_eq!(clipped.bounds, Rect::from_xywh(25.0, 20.0, 50.0, 40.0));
        assert_eq!(clipped.uv, Rect::from_xywh(0.25, 0.25, 0.5, 0.5));
        assert!(matches!(commands[2], Primitive::Quad(_)));
        assert_eq!(list.len(), 3);
        assert_eq!(list.quads().len(), 2);
    }
    #[test]
    fn invalid_uv_and_failed_image_scope_do_not_escape() {
        let source = image();
        assert_eq!(
            DisplayList::build(|p| p.image(Image {
                uv: Rect::from_xywh(0.0, 0.0, 2.0, 1.0),
                ..source
            })),
            Err(PaintError::InvalidUv)
        );
        assert_eq!(
            DisplayList::build(|p| p.image(Image {
                uv: Rect::from_xywh(f64::NAN, 0.0, 1.0, 1.0),
                ..source
            })),
            Err(PaintError::InvalidUv)
        );
        let list = DisplayList::build(|p| {
            let result = p.with_clip(source.bounds, |p| {
                p.image(source)?;
                p.quad(quad(0.0))?;
                Err::<(), _>(PaintError::InvalidUv)
            });
            assert_eq!(result, Err(PaintError::InvalidUv));
            p.image(source)
        })
        .unwrap();
        assert_eq!(list.len(), 1);
        assert!(list.quads().is_empty());
    }
    fn quad(x: f64) -> Quad {
        Quad {
            bounds: Rect::from_xywh(x, 0.0, 20.0, 20.0),
            color: [1.0, 0.0, 0.0, 1.0],
        }
    }

    #[test]
    fn rebuilding_reuses_all_command_buffers_and_resets_clips_and_transforms() {
        let source = image();
        let gradient = Gradient::linear([0., 0.], [1., 0.], [(0., [1.; 4]), (1., [0.; 4])]);
        let paint = |p: &mut Painter<'_>| {
            let bounds = quad(0.).bounds;
            p.with_rounded_clip(bounds, 6., |p| {
                p.quad(quad(1.))?;
                p.image(source)?;
                p.with_opacity(0.5, |p| p.fill_gradient(bounds, 0., &gradient))
            })?;
            p.set_transform(Affine::translation(13., 27.))
        };
        let mut list = DisplayList::build(paint).unwrap();
        let saved = list.clone();
        let capacity = |list: &DisplayList| {
            [
                list.quads.capacity(),
                list.images.capacity(),
                list.shapes.capacity(),
                list.gradients.capacity(),
                list.order.capacity(),
                list.masks.capacity(),
            ]
        };
        let allocated = capacity(&list);
        assert!(allocated.iter().all(|&entries| entries > 0));
        list.rebuild(|_| Ok(())).unwrap();
        assert_eq!(list, DisplayList::default());
        assert_eq!(capacity(&list), allocated);
        list.rebuild(paint).unwrap();
        assert_eq!(list, saved);
        assert_eq!(capacity(&list), allocated);

        let result = list.rebuild(|p| {
            paint(p)?;
            Err(PaintError::InvalidStroke)
        });
        assert_eq!(result, Err(PaintError::InvalidStroke));
        assert_eq!(list, DisplayList::default());
        assert_eq!(capacity(&list), allocated);
        list.rebuild(|p| p.quad(quad(80.))).unwrap();
        assert_eq!(list, DisplayList::build(|p| p.quad(quad(80.))).unwrap());

        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            list.rebuild(|p| {
                paint(p)?;
                panic!("caller aborted its draw");
            })
        }));
        assert!(caught.is_err());
        assert_eq!(list, DisplayList::default());
        list.rebuild(paint).unwrap();
        assert_eq!(list, saved);
    }

    #[test]
    fn layer_ranges_include_nested_commands_and_restore_transforms() {
        let shift = Affine::translation(3., 2.);
        let list = DisplayList::build(|p| {
            p.quad(quad(0.))?;
            p.with_opacity(0.4, |p| {
                p.set_transform(shift)?;
                p.with_layer(Layer::default().saturation(0.), |p| p.image(image()))?;
                p.quad(quad(4.))
            })?;
            p.set_transform(Affine::IDENTITY)?;
            p.quad(quad(8.))
        })
        .unwrap();
        let commands = list.primitives().collect::<Vec<_>>();
        assert!(matches!(commands.as_slice(), [
            Primitive::Quad(_),
            Primitive::Layer { count: 5, .. },
            Primitive::Transform(start),
            Primitive::Layer { count: 1, .. },
            Primitive::Image(_),
            Primitive::Quad(_),
            Primitive::Transform(end),
            Primitive::Quad(_)
        ] if *start == shift && *end == Affine::IDENTITY));
        let copy = list.try_map_images::<()>(Ok).unwrap();
        assert_eq!(list, copy);
    }

    #[test]
    fn invalid_and_invisible_layers_validate_without_leaking_commands() {
        let list = DisplayList::build(|p| {
            for invalid in [
                Layer::opacity(1.01),
                Layer::opacity(f32::NAN),
                Layer::default().saturation(-0.1),
                Layer::default().contrast(f32::INFINITY),
                Layer::opacity(0.).brightness(16.01),
            ] {
                assert_eq!(
                    p.with_layer(invalid, |_| panic!()),
                    Err::<(), _>(PaintError::InvalidLayer)
                );
            }
            let mut bad = quad(0.);
            bad.color[0] = f32::NAN;
            assert_eq!(
                p.with_opacity(0., |p| p.quad(bad)),
                Err(PaintError::InvalidColor)
            );
            let value = p.with_opacity(0., |p| {
                p.set_transform(Affine::translation(1., 0.))?;
                p.with_opacity(0.5, |p| p.image(image()))?;
                Ok(42)
            })?;
            assert_eq!(value, 42);
            p.with_opacity(0.1, |p| p.set_transform(Affine::translation(1., 2.)))?;
            p.with_opacity(1., |p| p.quad(quad(8.)))
        })
        .unwrap();
        assert_eq!(
            list.primitives().collect::<Vec<_>>(),
            [Primitive::Quad(quad(8.))]
        );
        assert!(list.images().is_empty());
    }

    #[test]
    fn caught_failures_discard_layers_masks_images_and_gradients() {
        let b = quad(0.).bounds;
        let gradient = Gradient::linear([0., 0.], [1., 0.], [(0., [1.; 4]), (1., [0.; 4])]);
        let list = DisplayList::build(|p| {
            let draw = |p: &mut Painter<'_>| {
                p.with_rounded_clip(b, 5., |p| {
                    p.quad(quad(0.))?;
                    p.image(image())?;
                    p.fill_gradient(b, 0., &gradient)
                })
            };
            let failure = p.with_opacity(0.2, |p| {
                draw(p)?;
                Err::<(), _>(PaintError::InvalidStroke)
            });
            assert_eq!(failure, Err(PaintError::InvalidStroke));
            let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                p.with_opacity(0.5, |p| -> Result<(), PaintError> {
                    draw(p)?;
                    panic!("application scope")
                })
            }));
            assert!(caught.is_err());
            p.quad(quad(4.))
        })
        .unwrap();
        assert_eq!(list, DisplayList::build(|p| p.quad(quad(4.))).unwrap());
    }

    #[test]
    fn external_masks_cover_the_composite_once_and_skip_the_children() {
        let b = quad(0.).bounds;
        let list = DisplayList::build(|p| {
            p.with_rounded_clip(b, 8., |p| {
                p.quad(quad(0.))?;
                p.with_opacity(0.5, |p| {
                    p.with_rounded_clip(b, 2., |p| {
                        p.quad(quad(0.))?;
                        p.quad(quad(4.))
                    })
                })?;
                p.quad(quad(6.))
            })
        })
        .unwrap();
        assert_eq!(
            list.rounded_clips()
                .iter()
                .map(|mask| { (mask.clip.radius, mask.range.clone()) })
                .collect::<Vec<_>>(),
            [(2., 2..4), (8., 0..2), (8., 4..5)]
        );
    }

    #[test]
    fn rounded_masks_are_nested_in_paint_order_and_rollback_with_commands() {
        let b = Rect::from_xywh(0., 0., 10., 10.);
        let list = DisplayList::build(|p| {
            p.with_rounded_clip(b, 0., |p| p.quad(quad(0.)))?;
            let failed: Result<(), PaintError> = p.with_clip(b, |p| {
                p.with_rounded_clip(b, 5., |p| p.quad(quad(0.)))?;
                Err(PaintError::InvalidStroke)
            });
            assert!(failed.is_err());
            for r in [-1., f32::NAN, f32::INFINITY] {
                assert_eq!(
                    p.with_rounded_clip(b, r, |_| -> Result<(), PaintError> { panic!() }),
                    Err(PaintError::InvalidStroke)
                );
            }
            p.with_rounded_clip(b, 5., |p| {
                p.quad(quad(0.))?;
                p.with_rounded_clip(b, 3., |p| p.quad(quad(2.)))?;
                p.quad(quad(30.))
            })?;
            p.with_rounded_clip(b, 2., |p| p.quad(quad(30.)))?;
            p.quad(quad(20.))
        })
        .unwrap();
        assert_eq!(list.len(), 4);
        assert_eq!(
            list.rounded_clips(),
            &[
                RoundedClipSpan {
                    clip: RoundedClip::new(b, 3.),
                    range: 2..3
                },
                RoundedClipSpan {
                    clip: RoundedClip::new(b, 5.),
                    range: 1..3
                },
            ]
        );
        assert_eq!(list.quads()[2].bounds.size.width, 8.);
        assert_eq!(list.quads()[3].bounds.size.width, 20.);
        assert_eq!(list.try_map_images(Ok::<_, ()>).unwrap(), list);
    }

    #[test]
    fn nested_clips_intersect_all_ancestors_and_restore_for_siblings() {
        let list = DisplayList::build(|p| {
            p.with_clip(Rect::from_xywh(0.0, 0.0, 10.0, 10.0), |p| {
                p.with_clip(Rect::from_xywh(5.0, -10.0, 20.0, 30.0), |p| {
                    p.quad(quad(0.0))
                })?;
                p.quad(quad(0.0))
            })?;
            p.quad(quad(0.0))
        })
        .unwrap();
        assert_eq!(list.quads()[0].bounds, Rect::from_xywh(5.0, 0.0, 5.0, 10.0));
        assert_eq!(
            list.quads()[1].bounds,
            Rect::from_xywh(0.0, 0.0, 10.0, 10.0)
        );
        assert_eq!(list.quads()[2].bounds, quad(0.0).bounds);
    }

    #[test]
    fn empty_disjoint_and_transparent_quads_emit_no_geometry() {
        let list = DisplayList::build(|p| {
            for width in [0.0, -1.0] {
                p.with_clip(Rect::from_xywh(0.0, 0.0, width, 10.0), |p| {
                    p.quad(quad(0.0))
                })?;
            }
            p.with_clip(Rect::from_xywh(20.0, 0.0, 10.0, 10.0), |p| {
                p.quad(quad(0.0))
            })?;
            p.quad(Quad {
                color: [1.0, 0.0, 0.0, 0.0],
                ..quad(0.0)
            })
        })
        .unwrap();
        assert!(list.is_empty());
    }

    #[test]
    fn painter_order_is_not_sorted_by_color_or_position() {
        let list = DisplayList::build(|p| {
            for x in [10.0, -5.0, 0.0] {
                p.quad(quad(x))?;
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(
            list.quads()
                .iter()
                .map(|q| q.bounds.origin.x)
                .collect::<Vec<_>>(),
            [10.0, -5.0, 0.0]
        );
    }

    #[test]
    fn invalid_data_is_rejected_even_when_clipped_out() {
        assert_eq!(
            DisplayList::build(|p| p.quad(Quad {
                color: [f32::NAN; 4],
                ..quad(0.0)
            })),
            Err(PaintError::InvalidColor)
        );
        assert_eq!(
            DisplayList::build(|p| p.with_clip(Rect::from_xywh(0.0, 0.0, 0.0, 0.0), |p| p
                .quad(quad(f64::NAN)))),
            Err(PaintError::InvalidBounds)
        );
        let mut ran = false;
        assert_eq!(
            DisplayList::build(|p| p.with_clip(
                Rect::from_xywh(f64::INFINITY, 0.0, 1.0, 1.0),
                |_| {
                    ran = true;
                    Ok(())
                }
            )),
            Err(PaintError::InvalidClip)
        );
        assert!(!ran);
    }

    #[test]
    fn failed_scope_rolls_back_its_commands_and_retains_parent_clip() {
        let list = DisplayList::build(|p| {
            p.with_clip(Rect::from_xywh(0.0, 0.0, 10.0, 10.0), |p| {
                assert_eq!(
                    p.with_clip(Rect::from_xywh(0.0, 0.0, 5.0, 5.0), |p| {
                        p.quad(quad(0.0))?;
                        Err::<(), _>(PaintError::InvalidColor)
                    }),
                    Err(PaintError::InvalidColor)
                );
                p.quad(quad(0.0))
            })
        })
        .unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list.quads()[0].bounds.size.width, 10.0);
    }

    #[test]
    fn transformed_paint_combines_screen_rectangles_without_cropping_local_geometry()
    -> Result<(), PaintError> {
        let local = quad(0.).bounds;
        let screen = Rect::from_xywh(1., 2., 13., 12.);
        let masks = [
            RoundedClip::new(Rect::from_xywh(3., 1., 15., 18.), 0.),
            RoundedClip::new(Rect::from_xywh(2., 1., 15., 10.), 0.),
        ];
        let list = DisplayList::build(|p| {
            p.set_transform(Affine::translation(1., 1.))?;
            p.with_screen_clips(local, screen, &masks, |p| p.quad(quad(0.)))
        })?;
        assert_eq!(list.quads(), [quad(0.)]);
        assert_eq!(
            list.rounded_clips(),
            &[RoundedClipSpan {
                clip: RoundedClip::new(Rect::from_xywh(3., 2., 11., 9.), 0.),
                range: 1..2,
            }]
        );
        Ok(())
    }

    #[test]
    fn empty_and_disjoint_masks_validate_children_without_emitting_layers() -> Result<(), PaintError>
    {
        let bounds = quad(0.).bounds;
        let first = RoundedClip::new(bounds, 2.);
        let mut builds = 0;
        let list = DisplayList::build(|p| {
            for other in [
                RoundedClip::new(Rect::from_xywh(0., 0., 0., 5.), 0.),
                first.transformed(Affine::translation(20., 0.)),
            ] {
                p.with_screen_masks(&[first, other], |p| {
                    builds += 1;
                    p.with_opacity(0.5, |p| p.quad(quad(0.)))
                })?;
                assert_eq!(
                    p.with_screen_masks(&[first, other], |p| p.quad(quad(f64::NAN))),
                    Err(PaintError::InvalidBounds)
                );
            }
            p.set_transform(Affine::translation(1., 2.))?;
            p.with_screen_clips(
                bounds,
                bounds,
                &[RoundedClip::new(quad(30.).bounds, 0.)],
                |p| {
                    builds += 1;
                    p.quad(quad(0.))
                },
            )?;
            p.quad(quad(2.))
        })?;
        assert_eq!(builds, 3);
        assert_eq!(list.len(), 2);
        assert_eq!(list.quads(), [quad(2.)]);
        assert!(list.rounded_clips().is_empty());
        Ok(())
    }

    #[test]
    fn mask_extents_and_composed_transforms_are_checked_before_build() -> Result<(), PaintError> {
        let bounds = quad(0.).bounds;
        let mask = RoundedClip::new(bounds, 1.);
        let mut builds = 0;
        let list = DisplayList::build(|p| {
            let huge = mask.transformed(Affine::scale(1e307, 1.));
            assert_eq!(
                p.with_screen_masks(&[huge], |_| {
                    builds += 1;
                    Ok(())
                }),
                Err(PaintError::InvalidClip)
            );
            for factor in [1e180, 1e-180] {
                let transform = Affine::scale(factor, 1.);
                p.set_transform(transform)?;
                let local = mask.transformed(transform);
                assert_eq!(
                    p.with_clips(bounds, &[local], |_| {
                        builds += 1;
                        Ok(())
                    }),
                    Err(PaintError::InvalidClip)
                );
            }
            Ok(())
        })?;
        assert_eq!(builds, 0);
        assert!(list.rounded_clips().is_empty());
        Ok(())
    }

    #[test]
    fn screen_masks_keep_curved_and_transformed_edges_on_the_layer() -> Result<(), PaintError> {
        let outer = RoundedClip::new(quad(0.).bounds, 0.);
        let rounded = RoundedClip::new(quad(2.).bounds, 5.);
        let inner = RoundedClip::new(quad(4.).bounds, 0.);
        let moved = outer.transformed(Affine::translation(6., 0.));
        let list = DisplayList::build(|p| {
            p.with_screen_masks(&[outer, rounded, inner, moved], |p| {
                p.with_opacity(0.5, |p| p.quad(quad(0.)))
            })?;
            p.quad(quad(1.))
        })?;
        let intersection = RoundedClip::new(Rect::from_xywh(4., 0., 16., 20.), 0.);
        assert_eq!(
            list.rounded_clips(),
            [moved, rounded, intersection].map(|clip| RoundedClipSpan { clip, range: 0..1 })
        );
        assert_eq!(list.quads(), [quad(0.), quad(1.)]);
        Ok(())
    }

    #[test]
    fn screen_clip_restricts_untransformed_geometry() {
        let screen = Rect::from_xywh(3., 2., 4., 5.);
        let list = DisplayList::build(|p| {
            p.with_screen_clips(quad(0.).bounds, screen, &[], |p| p.quad(quad(0.)))
        })
        .unwrap();
        assert_eq!(list.quads()[0].bounds, screen);
    }

    #[test]
    fn caught_panic_in_child_does_not_leak_clip_to_next_sibling() {
        let list = DisplayList::build(|p| {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _ = p.with_clip(
                    Rect::from_xywh(0.0, 0.0, 1.0, 1.0),
                    |_| -> Result<(), PaintError> {
                        panic!("application painter");
                    },
                );
            }));
            assert!(result.is_err());
            p.quad(quad(0.0))
        })
        .unwrap();
        assert_eq!(list.quads(), [quad(0.0)]);
    }
}
