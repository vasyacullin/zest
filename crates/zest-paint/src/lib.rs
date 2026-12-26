//! Backend-independent paint snapshots. Nested rectangular clips intersect on
//! the CPU. Rounded masks retain their original bounds for fragment coverage.
//! Cropping a shape preserves the original corners and stroke.
mod cache;
mod gradient;
mod layer;
#[cfg(feature = "paths")]
pub mod path;
mod shadow;
mod shape;
mod triangle;
pub use cache::DisplayListCache;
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ImageResource {}
pub type ImageId = ResourceId<ImageResource>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Uv {}

/// Normalized UVs address texture pixels. Tint is straight linear RGBA.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Image {
    pub id: ImageId,
    pub bounds: Rect<Logical>,
    pub uv: Rect<Uv>,
    pub tint: [f32; 4],
    /// Set for a host texture with RGB multiplied by alpha in linear light.
    /// Automatic widget images carry their own sampling convention.
    pub premultiplied: bool,
}
impl Image {
    pub fn new(id: ImageId, bounds: Rect<Logical>) -> Self {
        Self {
            id,
            bounds,
            uv: Rect::from_xywh(0.0, 0.0, 1.0, 1.0),
            tint: [1.0; 4],
            premultiplied: false,
        }
    }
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Primitive {
    /// Composite the next `count` commands as one isolated [Layer].
    /// The count includes nested layer markers and transform changes.
    /// A mask surrounding the layer applies to this command only. Inner
    /// masks are encoded on the child commands in their own ranges.
    Layer {
        layer: Layer,
        count: usize,
    },
    Backdrop {
        bounds: Rect<Logical>,
        visible: Rect<Logical>,
        radius: f32,
        blur: f32,
    },
    /// Set the logical transform for subsequent geometry. Has no area.
    Transform(zest_core::geometry::Affine<Logical, Logical>),
    Quad(Quad),
    Image(Image),
    Triangle(Triangle),
    /// A filtered silhouette. The offset is applied relative to the original
    /// bounds. Only the padded, clipped support in `visible` needs rasterizing.
    Shadow {
        bounds: Rect<Logical>,
        radius: f32,
        shadow: Shadow,
        visible: Rect<Logical>,
    },
    Gradient {
        gradient: LinearGradient,
        visible: Rect<Logical>,
    },
    /// A multi-stop fill. The index belongs to [DisplayList::gradients] in
    /// this snapshot. The gradient is positioned relative to the full bounds.
    GradientFill {
        bounds: Rect<Logical>,
        visible: Rect<Logical>,
        radius: f32,
        gradient: usize,
    },
    /// Clipped triangle with a common gradient coordinate system across
    /// the entire mesh. `bounds` positions the fill and does not crop it.
    GradientTriangle {
        points: [Point<Logical>; 3],
        bounds: Rect<Logical>,
        gradient: usize,
    },
    SrgbGradient {
        gradient: SrgbGradient,
        visible: Rect<Logical>,
    },
    /// The rasterizer draws only `visible` but evaluates coverage on `rect`.
    RoundedRect {
        rect: RoundedRect,
        visible: Rect<Logical>,
    },
    /// Round-capped line, clipped without creating new caps at clip edges.
    Line {
        line: Line,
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
    pub bounds: Rect<Logical>,
    pub color: [f32; 4],
}

impl Quad {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaintError {
    InvalidBounds,
    InvalidColor,
    InvalidClip,
    InvalidUv,
    InvalidStroke,
    InvalidGradient,
    InvalidLayer,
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

fn validate_mask(mask: &RoundedClip) -> Result<(), PaintError> {
    if !finite_rect(mask.bounds)
        || (mask.transform != Affine::IDENTITY && mask.transform.inverse().is_none())
    {
        return Err(PaintError::InvalidClip);
    }
    if !mask.radius.is_finite() || mask.radius < 0.0 {
        return Err(PaintError::InvalidStroke);
    }
    Ok(())
}

/// One rounded mask over a contiguous range of painter-order primitives.
#[derive(Clone, Debug, PartialEq)]
pub struct RoundedClipSpan {
    pub clip: RoundedClip,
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
    // Keep the parent's antialiased coverage on the resolved layer. Masking
    // each child would compound the opacity where their edges overlap.
    fn push_mask(&mut self, mut start: usize, clip: RoundedClip) {
        let mut index = start;
        while index < self.len() {
            if let Command::Shape(i) = self.order[index]
                && let Primitive::Layer { count, .. } = self.shapes[i]
            {
                self.masks.push(RoundedClipSpan {
                    clip,
                    range: start..index + 1,
                });
                start = index + 1 + count;
                index = start;
            } else {
                index += 1;
            }
        }
        if start < self.len() {
            self.masks.push(RoundedClipSpan {
                clip,
                range: start..self.len(),
            });
        }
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

#[derive(Clone, Copy)]
enum Clip {
    Unbounded,
    Bounds(Rect<Logical>),
    Empty,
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

    /// Invalid input is rejected even in a fully clipped region. Fully clipped
    /// or transparent quads emit no geometry; all other calls retain their order.
    /// Blur only the content painted before this command.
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

    /// Clips intersect with every ancestor. Empty/negative extents hide the
    /// child scope; nonfinite clips return an error without calling its builder.
    /// On a returned error, commands from this child scope are rolled back.
    pub fn with_clip<R>(
        &mut self,
        bounds: Rect<Logical>,
        build: impl FnOnce(&mut Painter<'_>) -> Result<R, PaintError>,
    ) -> Result<R, PaintError> {
        self.with_clips(bounds, &[], build)
    }

    /// Clip every primitive in this scope to the same antialiased corners.
    /// The radius is in logical pixels, clamped to half the shorter side.
    pub fn with_rounded_clip<R>(
        &mut self,
        bounds: Rect<Logical>,
        radius: f32,
        build: impl FnOnce(&mut Painter<'_>) -> Result<R, PaintError>,
    ) -> Result<R, PaintError> {
        self.with_clips(bounds, &[RoundedClip::new(bounds, radius)], build)
    }

    /// Apply a rectangular clip and an outer-to-inner stack of masks in one
    /// scope. Useful when painting a flat layout snapshot in declaration order.
    pub fn with_clips<R>(
        &mut self,
        bounds: Rect<Logical>,
        masks: &[RoundedClip],
        build: impl FnOnce(&mut Painter<'_>) -> Result<R, PaintError>,
    ) -> Result<R, PaintError> {
        self.clip_scope(bounds, None, masks, build)
    }

    /// Apply window-space masks to a group whose children may use different
    /// transforms. Leaves the current CPU clipping rectangle unchanged.
    /// Outside a layer these masks cover its composite exactly once.
    pub fn with_screen_masks<R>(
        &mut self,
        masks: &[RoundedClip],
        build: impl FnOnce(&mut Painter<'_>) -> Result<R, PaintError>,
    ) -> Result<R, PaintError> {
        for mask in masks {
            validate_mask(mask)?;
        }
        let start = self.list.len();
        let result = self.scope(self.clip, None, build)?;
        for &mask in masks.iter().rev() {
            self.list.push_mask(start, mask);
        }
        Ok(result)
    }

    /// Paint local geometry with the exact ancestor clips of a transformed
    /// layout box. `bounds` is local and `screen` and `masks` are in window space.
    pub fn with_screen_clips<R>(
        &mut self,
        bounds: Rect<Logical>,
        screen: Rect<Logical>,
        masks: &[RoundedClip],
        build: impl FnOnce(&mut Painter<'_>) -> Result<R, PaintError>,
    ) -> Result<R, PaintError> {
        if self.transform == Affine::IDENTITY {
            if !finite_rect(bounds) || !finite_rect(screen) {
                return Err(PaintError::InvalidClip);
            }
            let visible = bounds
                .intersection(&screen)
                .unwrap_or_else(|| Rect::from_xywh(0., 0., 0., 0.));
            return self.with_clips(visible, masks, build);
        }
        self.clip_scope(bounds, Some(screen), masks, build)
    }

    fn clip_scope<R>(
        &mut self,
        bounds: Rect<Logical>,
        screen: Option<Rect<Logical>>,
        masks: &[RoundedClip],
        build: impl FnOnce(&mut Painter<'_>) -> Result<R, PaintError>,
    ) -> Result<R, PaintError> {
        if !finite_rect(bounds) || screen.is_some_and(|s| !finite_rect(s)) {
            return Err(PaintError::InvalidClip);
        }
        let mut clip = if bounds.is_empty() || screen.is_some_and(|s| s.is_empty()) {
            Clip::Empty
        } else {
            match self.clip {
                Clip::Empty => Clip::Empty,
                Clip::Unbounded => Clip::Bounds(bounds),
                Clip::Bounds(parent) => parent
                    .intersection(&bounds)
                    .map_or(Clip::Empty, Clip::Bounds),
            }
        };
        for mask in masks {
            validate_mask(mask)?;
            if screen.is_none()
                && let Clip::Bounds(b) = clip
            {
                clip = b
                    .intersection(&mask.extent())
                    .map_or(Clip::Empty, Clip::Bounds);
            }
        }
        let start = self.list.len();
        let result = self.scope(clip, None, build)?;
        if start < self.list.len() {
            for &mask in masks
                .iter()
                .rev()
                .filter(|m| m.radius > 0. || m.transform != Affine::IDENTITY)
            {
                let clip = if screen.is_none() && self.transform != Affine::IDENTITY {
                    mask.transformed(self.transform)
                } else {
                    mask
                };
                self.list.push_mask(start, clip);
            }
            if let Some(screen) = screen {
                self.list.push_mask(start, RoundedClip::new(screen, 0.));
            }
        }
        Ok(result)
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
