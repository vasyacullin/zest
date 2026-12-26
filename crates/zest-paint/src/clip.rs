//! CPU clipping in local coordinates and window masks for transformed paint.
use super::{Command, DisplayList, PaintError, Painter, Primitive, RoundedClipSpan, finite_rect};
use zest_core::geometry::{Affine, Logical, Rect, RoundedClip};

#[derive(Clone, Copy)]
pub(super) enum Clip {
    Unbounded,
    Bounds(Rect<Logical>),
    Empty,
}

// All rectangles have already passed finite_rect. Intersect the four
// edges directly to avoid checking and reconstructing extents for every mask.
#[derive(Clone, Copy)]
struct Edges {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

impl Edges {
    const UNBOUNDED: Self = Self {
        left: f64::NEG_INFINITY,
        top: f64::NEG_INFINITY,
        right: f64::INFINITY,
        bottom: f64::INFINITY,
    };

    fn intersect(&mut self, bounds: Rect<Logical>) {
        let right = bounds.origin.x + bounds.size.width;
        let bottom = bounds.origin.y + bounds.size.height;
        if bounds.origin.x > self.left {
            self.left = bounds.origin.x;
        }
        if bounds.origin.y > self.top {
            self.top = bounds.origin.y;
        }
        if right < self.right {
            self.right = right;
        }
        if bottom < self.bottom {
            self.bottom = bottom;
        }
    }

    fn is_empty(self) -> bool {
        self.left >= self.right || self.top >= self.bottom
    }

    fn bounds(self) -> Option<Rect<Logical>> {
        self.left.is_finite().then(|| {
            Rect::from_xywh(
                self.left,
                self.top,
                self.right - self.left,
                self.bottom - self.top,
            )
        })
    }
}

impl Clip {
    fn intersect(self, bounds: Rect<Logical>) -> Self {
        match self {
            Self::Unbounded if !bounds.is_empty() => Self::Bounds(bounds),
            Self::Bounds(parent) => parent
                .intersection(&bounds)
                .map_or(Self::Empty, Self::Bounds),
            Self::Empty | Self::Unbounded => Self::Empty,
        }
    }
}

#[inline]
fn mask_extent(mask: &RoundedClip) -> Result<Rect<Logical>, PaintError> {
    if !finite_rect(mask.bounds) {
        return Err(PaintError::InvalidClip);
    }
    if !mask.radius.is_finite() || mask.radius < 0.0 {
        return Err(PaintError::InvalidStroke);
    }
    if mask.transform == Affine::IDENTITY {
        return Ok(mask.bounds);
    }
    let extent = mask.transform.map_rect(mask.bounds);
    if mask.transform.inverse().is_none() || !finite_rect(extent) {
        return Err(PaintError::InvalidClip);
    }
    Ok(extent)
}

// All other masks need their original geometry for fragment coverage.
fn plain_rectangle(mask: &RoundedClip) -> bool {
    mask.radius == 0. && mask.transform == Affine::IDENTITY
}

impl DisplayList {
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
}

impl Painter<'_> {
    /// Clips intersect with every ancestor. Empty or negative extents hide the
    /// child scope. Nonfinite clips return an error without calling the builder.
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
    /// scope. These masks are local to the current transform. Their extents and
    /// composed transforms must be valid even when the clip is empty.
    pub fn with_clips<R>(
        &mut self,
        bounds: Rect<Logical>,
        masks: &[RoundedClip],
        build: impl FnOnce(&mut Painter<'_>) -> Result<R, PaintError>,
    ) -> Result<R, PaintError> {
        if !finite_rect(bounds) {
            return Err(PaintError::InvalidClip);
        }
        let mut clip = self.clip.intersect(bounds);
        for mask in masks {
            clip = clip.intersect(mask_extent(mask)?);
            // The two input transforms may each be invertible while their
            // product overflows or becomes singular. Validate before build.
            if self.transform != Affine::IDENTITY
                && !plain_rectangle(mask)
                && mask_extent(&mask.transformed(self.transform))?.is_empty()
            {
                clip = Clip::Empty;
            }
        }
        let start = self.list.len();
        let result = self.scope(clip, None, build)?;
        self.push_masks(start, masks, self.transform);
        Ok(result)
    }

    /// Apply window-space masks to a group whose children may use different
    /// transforms. Outside a layer these masks cover its composite exactly once.
    /// Empty or disjoint masks still run the builder to validate its inputs.
    pub fn with_screen_masks<R>(
        &mut self,
        masks: &[RoundedClip],
        build: impl FnOnce(&mut Painter<'_>) -> Result<R, PaintError>,
    ) -> Result<R, PaintError> {
        self.screen_scope(self.clip, None, masks, build)
    }

    /// Paint local geometry with the exact ancestor clips of a transformed
    /// layout box. `bounds` is local and `screen` and `masks` are in window space.
    /// Rectangular window masks intersect before the group is composited.
    pub fn with_screen_clips<R>(
        &mut self,
        bounds: Rect<Logical>,
        screen: Rect<Logical>,
        masks: &[RoundedClip],
        build: impl FnOnce(&mut Painter<'_>) -> Result<R, PaintError>,
    ) -> Result<R, PaintError> {
        if !finite_rect(bounds) || !finite_rect(screen) {
            return Err(PaintError::InvalidClip);
        }
        if self.transform == Affine::IDENTITY {
            let visible = bounds
                .intersection(&screen)
                .unwrap_or_else(|| Rect::from_xywh(0., 0., 0., 0.));
            return self.with_clips(visible, masks, build);
        }
        self.screen_scope(self.clip.intersect(bounds), Some(screen), masks, build)
    }

    // Specialize the unbounded group and finite viewport cases at their call sites.
    #[inline(always)]
    fn screen_scope<R>(
        &mut self,
        local: Clip,
        screen: Option<Rect<Logical>>,
        masks: &[RoundedClip],
        build: impl FnOnce(&mut Painter<'_>) -> Result<R, PaintError>,
    ) -> Result<R, PaintError> {
        // Screen rectangles cannot crop local geometry directly. Fold them
        // into one window mask, keeping rounded and transformed masks exact.
        let mut rectangles = Edges::UNBOUNDED;
        if let Some(screen) = screen {
            rectangles.intersect(screen);
        }
        let mut visible = rectangles;
        for mask in masks {
            let extent = mask_extent(mask)?;
            visible.intersect(extent);
            if plain_rectangle(mask) {
                rectangles.intersect(extent);
            }
        }
        if visible.is_empty() {
            return self.scope(Clip::Empty, None, build);
        }
        let bounds = rectangles.bounds();
        if bounds.is_some_and(|b| !finite_rect(b)) {
            return Err(PaintError::InvalidClip);
        }
        let start = self.list.len();
        let result = self.scope(local, None, build)?;
        self.push_masks(start, masks, Affine::IDENTITY);
        if let Some(bounds) = bounds {
            self.list.push_mask(start, RoundedClip::new(bounds, 0.));
        }
        Ok(result)
    }

    // Local and window-space callers pass different transforms.
    #[inline(always)]
    fn push_masks(
        &mut self,
        start: usize,
        masks: &[RoundedClip],
        transform: Affine<Logical, Logical>,
    ) {
        if start == self.list.len() {
            return;
        }
        for &mask in masks.iter().rev().filter(|mask| !plain_rectangle(mask)) {
            let clip = if transform == Affine::IDENTITY {
                mask
            } else {
                mask.transformed(transform)
            };
            self.list.push_mask(start, clip);
        }
    }
}
