use crate::{input::Action, prelude::*, ui::Visual};
use std::ops::Range;

/// Application-owned camera for a [Ui::canvas_view]. The center stays in
/// document units when the panel is resized or the display DPI changes.
/// The default shows one logical pixel per document unit, centered at (0, 0).
#[derive(Clone, Debug)]
pub struct CanvasView {
    center: Point<Canvas>,
    zoom: f64,
    min: f64,
    max: f64,
    drag: Option<Point<Logical>>,
}

impl Default for CanvasView {
    fn default() -> Self {
        Self {
            center: Point::new(0., 0.),
            zoom: 1.,
            min: 1. / 64.,
            max: 64.,
            drag: None,
        }
    }
}

fn midpoint(b: Rect<Logical>) -> Point<Logical> {
    Point::new(
        b.origin.x + b.size.width * 0.5,
        b.origin.y + b.size.height * 0.5,
    )
}

impl CanvasView {
    pub fn center(&self) -> Point<Canvas> {
        self.center
    }
    pub fn zoom(&self) -> f64 {
        self.zoom
    }
    pub fn zoom_range(&self) -> (f64, f64) {
        (self.min, self.max)
    }

    /// Reject invalid ranges and clamp the current zoom to valid new limits.
    pub fn set_zoom_range(&mut self, min: f64, max: f64) -> bool {
        if !min.is_finite()
            || !max.is_finite()
            || min <= 0.
            || min > max
            || !(min * min).recip().is_finite()
            || !(max * max).is_finite()
        {
            return false;
        }
        self.min = min;
        self.max = max;
        self.zoom = self.zoom.clamp(min, max);
        true
    }

    /// Set the scale around the center. Returns true if the camera moved.
    pub fn set_zoom(&mut self, zoom: f64) -> bool {
        if !zoom.is_finite() || zoom <= 0. {
            return false;
        }
        let next = zoom.clamp(self.min, self.max);
        let changed = next != self.zoom;
        self.zoom = next;
        changed
    }

    pub fn set_center(&mut self, center: Point<Canvas>) -> bool {
        if !center.x.is_finite() || !center.y.is_finite() || self.center == center {
            return false;
        }
        self.center = center;
        true
    }

    /// Move the contents by a logical screen delta.
    pub fn pan(&mut self, delta: Point<Logical>) -> bool {
        self.set_center(Point::new(
            self.center.x - delta.x / self.zoom,
            self.center.y - delta.y / self.zoom,
        ))
    }

    /// Multiply the scale and keep the point at `anchor` stationary, even
    /// when the zoom limit is reached. Use the full, unclipped canvas bounds.
    pub fn zoom_at(&mut self, bounds: Rect<Logical>, anchor: Point<Logical>, factor: f64) -> bool {
        self.transform(bounds, anchor, anchor, factor)
    }

    fn transform(
        &mut self,
        bounds: Rect<Logical>,
        from: Point<Logical>,
        to: Point<Logical>,
        factor: f64,
    ) -> bool {
        if bounds.is_empty() || !factor.is_finite() || factor <= 0. {
            return false;
        }
        let next = (self.zoom * factor).clamp(self.min, self.max);
        let origin = midpoint(bounds);
        let adjust = |a: f64, b: f64, c: f64| (a - c) / self.zoom - (b - c) / next;
        let center = Point::new(
            self.center.x + adjust(from.x, to.x, origin.x),
            self.center.y + adjust(from.y, to.y, origin.y),
        );
        if !center.x.is_finite() || !center.y.is_finite() {
            return false;
        }
        let changed = center != self.center || next != self.zoom;
        self.center = center;
        self.zoom = next;
        changed
    }

    /// Transform the whole canvas, then intersect it with its current clip.
    /// A hidden or unrepresentable view has no projection.
    pub fn project(&self, bounds: Rect<Logical>, clip: Rect<Logical>) -> Option<CanvasProjection> {
        let clip = bounds.intersection(&clip)?;
        let p = midpoint(bounds);
        let z = self.zoom;
        let transform = CanvasTransform::new([
            z,
            0.,
            0.,
            z,
            p.x - self.center.x * z,
            p.y - self.center.y * z,
        ]);
        let inverse = transform.inverse()?;
        let visible = Rect::new(
            inverse.map(clip.origin),
            Size::new(clip.size.width / z, clip.size.height / z),
        );
        (!visible.is_empty()).then_some(CanvasProjection {
            transform,
            inverse,
            visible,
            zoom: z,
        })
    }

    fn handle(&mut self, response: &Response) {
        let Some(bounds) = response.rect else {
            self.drag = None;
            return;
        };
        for action in &response.input.actions {
            match *action {
                Action::Press(p, ..) => self.drag = Some(p),
                Action::Drag(p) | Action::Release(p) => {
                    if let Some(previous) = self.drag.replace(p) {
                        self.pan(Point::new(p.x - previous.x, p.y - previous.y));
                    }
                    if matches!(action, Action::Release(_)) {
                        self.drag = None;
                    }
                }
                Action::Transform { from, to, factor } => {
                    self.transform(bounds, from, to, factor);
                }
                Action::Key(key, modifiers) => {
                    let step = if modifiers.shift { 96. } else { 24. };
                    match key {
                        Key::Left => self.pan(Point::new(step, 0.)),
                        Key::Right => self.pan(Point::new(-step, 0.)),
                        Key::Up => self.pan(Point::new(0., step)),
                        Key::Down => self.pan(Point::new(0., -step)),
                        Key::PageUp => self.set_zoom(self.zoom * 1.25),
                        Key::PageDown => self.set_zoom(self.zoom / 1.25),
                        _ => false,
                    };
                }
                _ => {}
            }
        }
        if !response.captured() {
            self.drag = None;
        }
    }
}

/// Projection supplied to the paint callback after layout. `visible` is a
/// conservative document-space query rectangle for a spatial index. The
/// painter still applies exact rectangular and rounded clips.
#[derive(Clone, Copy, Debug)]
pub struct CanvasProjection {
    pub transform: CanvasTransform,
    pub inverse: Affine<Logical, Canvas>,
    pub visible: Rect<Canvas>,
    pub zoom: f64,
}
impl CanvasProjection {
    pub fn screen_rect(&self, rect: Rect<Canvas>) -> Rect<Logical> {
        Rect::new(
            self.transform.map(rect.origin),
            Size::new(rect.size.width * self.zoom, rect.size.height * self.zoom),
        )
    }

    /// Half-open column and row indices intersecting the visible area of a
    /// finite, regular grid. Disjoint grids and invalid cells return empty ranges.
    pub fn visible_cells(
        &self,
        origin: Point<Canvas>,
        cell: Size<Canvas>,
        columns: usize,
        rows: usize,
    ) -> (Range<usize>, Range<usize>) {
        let axis = |start: f64, size: f64, offset: f64, step: f64, count: usize| {
            if !offset.is_finite() || !step.is_finite() || step <= 0. {
                return 0..0;
            }
            let first = ((start - offset) / step).floor() as usize;
            let end = ((start + size - offset) / step).ceil() as usize;
            first.min(count)..end.min(count)
        };
        let r = self.visible;
        (
            axis(r.origin.x, r.size.width, origin.x, cell.width, columns),
            axis(r.origin.y, r.size.height, origin.y, cell.height, rows),
        )
    }
}

impl Ui<'_> {
    /// Pan by dragging or with the arrow keys. Page Up/Down zoom around the
    /// center. A pinch or [Event::Zoom] zooms around the gesture position.
    /// Like [Ui::canvas], drawing is deferred to the current frame's paint pass.
    #[track_caller]
    pub fn canvas_view(
        &mut self,
        name: impl Into<String>,
        style: Style,
        view: &mut CanvasView,
        paint: impl Fn(&mut Painter<'_>, CanvasInfo, CanvasProjection) -> Result<(), PaintError>
        + 'static,
    ) -> Response {
        let mut response = self.canvas_response(SemanticRole::InteractiveCanvas, name);
        let previous = (view.center, view.zoom);
        view.handle(&response);
        if previous != (view.center, view.zoom) {
            response.mark_changed();
            self.request_repaint();
        }
        self.build.views.push(response.id.clone());
        let snapshot = view.clone();
        let visual = Visual::Canvas(Box::new(move |p, info| {
            if let Some(projection) = snapshot.project(info.bounds, info.clip) {
                paint(p, info, projection)?;
            }
            Ok(())
        }));
        self.install(&response.id, style, visual, None);
        response
    }
}
