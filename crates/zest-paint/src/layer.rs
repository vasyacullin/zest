use super::{Clip, Command, DisplayList, PaintError, Painter, Primitive};

/// Compositing settings for a group of drawing commands.
///
/// A nonidentity layer starts with transparent black. Its children blend in
/// paint order, including nested layers. Backdrop blur inside the group only
/// sees earlier children. Saturation, brightness and contrast are applied in
/// that order in linear RGB, then opacity scales the premultiplied result.
/// The default settings inline the commands without allocating a target.
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct Layer {
    /// Fraction of the final color and alpha to keep, in 0..=1.
    pub opacity: f32,
    /// 0 gives grayscale, 1 preserves the original colors. Range 0..=16.
    pub saturation: f32,
    /// Linear multiplier in 0..=16. A factor of 1 is neutral.
    pub brightness: f32,
    /// Contrast about 0.5 in linear RGB, in 0..=16. A factor of 1 is neutral.
    pub contrast: f32,
}

impl Default for Layer {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Layer {
    /// Neutral compositing settings. [Painter::with_layer] inlines this group.
    pub const IDENTITY: Self = Self {
        opacity: 1.,
        saturation: 1.,
        brightness: 1.,
        contrast: 1.,
    };

    /// Set group opacity in `0..=1` with neutral color filters.
    pub const fn opacity(opacity: f32) -> Self {
        Self {
            opacity,
            ..Self::IDENTITY
        }
    }

    /// Scale saturation in `0..=16`. Zero produces grayscale.
    pub const fn saturation(mut self, factor: f32) -> Self {
        self.saturation = factor;
        self
    }

    /// Scale linear RGB in `0..=16` after saturation.
    pub const fn brightness(mut self, factor: f32) -> Self {
        self.brightness = factor;
        self
    }

    /// Scale contrast in `0..=16` around linear gray at 0.5.
    pub const fn contrast(mut self, factor: f32) -> Self {
        self.contrast = factor;
        self
    }

    /// Reject nonfinite or out-of-range opacity and filter factors.
    pub fn validate(self) -> Result<(), PaintError> {
        if !(0.0..=1.0).contains(&self.opacity)
            || [self.saturation, self.brightness, self.contrast]
                .into_iter()
                .any(|factor| !(0.0..=16.0).contains(&factor))
        {
            return Err(PaintError::InvalidLayer);
        }
        Ok(())
    }
}

impl Painter<'_> {
    /// Fade the contents together. Opaque overlapping shapes stay opaque
    /// relative to each other until the group is composited.
    pub fn with_opacity<R>(
        &mut self,
        opacity: f32,
        build: impl FnOnce(&mut Painter<'_>) -> Result<R, PaintError>,
    ) -> Result<R, PaintError> {
        self.with_layer(Layer::opacity(opacity), build)
    }

    /// Draw an isolated group with the current clip and transform. Changes
    /// to the transform stay local to the group. Failed scopes are rolled
    /// back. At zero opacity the closure still runs and validates its inputs.
    ///
    /// ```
    /// use zest_core::geometry::Rect;
    /// use zest_paint::{DisplayList, Layer, Quad};
    /// let scene = DisplayList::build(|p| {
    ///     p.with_layer(Layer::opacity(0.6).saturation(0.0), |p| {
    ///         for x in [0., 12.] {
    ///             p.quad(Quad {
    ///                 bounds: Rect::from_xywh(x, 0., 20., 20.),
    ///                 color: [1., 0., 0., 1.],
    ///             })?;
    ///         }
    ///         Ok(())
    ///     })
    /// })?;
    /// assert_eq!(scene.quads().len(), 2);
    /// # Ok::<(), zest_paint::PaintError>(())
    /// ```
    pub fn with_layer<R>(
        &mut self,
        layer: Layer,
        build: impl FnOnce(&mut Painter<'_>) -> Result<R, PaintError>,
    ) -> Result<R, PaintError> {
        layer.validate()?;
        let clip = if layer.opacity == 0. {
            Clip::Empty
        } else {
            self.clip
        };
        let isolate = layer != Layer::IDENTITY && !matches!(clip, Clip::Empty);
        self.scope(clip, isolate.then_some(layer), build)
    }

    pub(super) fn scope<R>(
        &mut self,
        clip: Clip,
        layer: Option<Layer>,
        build: impl FnOnce(&mut Painter<'_>) -> Result<R, PaintError>,
    ) -> Result<R, PaintError> {
        let mut checkpoint = Checkpoint::new(self.list);
        let mut child = Painter {
            list: checkpoint.list,
            clip,
            transform: self.transform,
        };
        if let Some(layer) = layer {
            child.push_shape(Primitive::Layer { layer, count: 0 });
        }
        let result = build(&mut child)?;
        if child.transform != self.transform {
            child.set_transform(self.transform)?;
        }
        if let Some(layer) = layer {
            let start = checkpoint.order + 1;
            let empty = child.list.order[start..].iter().all(|command| {
                matches!(*command, Command::Shape(i) if matches!(child.list.shapes[i], Primitive::Transform(_)))
            });
            if empty {
                return Ok(result);
            }
            child.list.shapes[checkpoint.shapes] = Primitive::Layer {
                layer,
                count: child.primitive_count() - start,
            };
        }
        checkpoint.committed = true;
        Ok(result)
    }
}

// Unwinding through a caught panic must never leave a half-written layer
// marker or make later clip spans refer to discarded primitives.
struct Checkpoint<'a> {
    list: &'a mut DisplayList,
    quads: usize,
    images: usize,
    gradients: usize,
    shapes: usize,
    order: usize,
    masks: usize,
    committed: bool,
}

impl<'a> Checkpoint<'a> {
    fn new(list: &'a mut DisplayList) -> Self {
        Self {
            quads: list.quads.len(),
            images: list.images.len(),
            gradients: list.gradients.len(),
            shapes: list.shapes.len(),
            order: list.order.len(),
            masks: list.masks.len(),
            list,
            committed: false,
        }
    }
}

impl Drop for Checkpoint<'_> {
    fn drop(&mut self) {
        if !self.committed {
            self.list.quads.truncate(self.quads);
            self.list.images.truncate(self.images);
            self.list.gradients.truncate(self.gradients);
            self.list.shapes.truncate(self.shapes);
            self.list.order.truncate(self.order);
            self.list.masks.truncate(self.masks);
        }
    }
}
