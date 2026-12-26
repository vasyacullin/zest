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
    /// Document point projected to the midpoint of the full canvas bounds.
    pub fn center(&self) -> Point<Canvas> {
        self.center
    }
    /// Current scale in logical pixels per document unit.
    pub fn zoom(&self) -> f64 {
        self.zoom
    }
    /// Inclusive minimum and maximum scale, initially 1/64 and 64.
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

    /// Move to a finite document point. Returns whether the center changed.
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
    /// Map document points to logical coordinates for drawing.
    pub transform: CanvasTransform,
    /// Map logical input positions back to document coordinates.
    pub inverse: Affine<Logical, Canvas>,
    /// Conservative document-space bounds of the clipped viewport.
    pub visible: Rect<Canvas>,
    /// Logical pixels per document unit at the time of projection.
    pub zoom: f64,
}
impl CanvasProjection {
    /// Project a document rectangle without clipping it to the visible area.
    ///
    /// ```
    /// use zest_widgets::prelude::*;
    ///
    /// let mut view = CanvasView::default();
    /// view.set_center(Point::new(50., 25.));
    /// view.set_zoom(2.);
    /// let bounds = Rect::from_xywh(10., 20., 200., 100.);
    /// let clip = Rect::from_xywh(10., 20., 80., 60.);
    /// let projection = view.project(bounds, clip).unwrap();
    /// let tile = Rect::from_xywh(0., 0., 10., 10.);
    /// assert_eq!(projection.screen_rect(tile), Rect::from_xywh(10., 20., 20., 20.));
    /// let cells = projection.visible_cells(Point::new(0., 0.), tile.size, 10_000, 10_000);
    /// assert_eq!(cells, (0..4, 0..3));
    /// ```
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
    /// Opt this interactive canvas into focus-scoped held arrow input for each
    /// frame it is declared. Read keys as [Left, Right, Up, Down]. Unmodified
    /// presses begin a hold, releases end it, and repeats are not separate
    /// presses. The canvas still needs ordinary click or keyboard focus.
    ///
    /// Held arrows replace discrete arrow actions only for this canvas. Other
    /// shortcuts and text editing keep their existing routing.
    pub fn held_arrows_for(&mut self, id: &WidgetId) -> [bool; 4] {
        if id.role() != SemanticRole::InteractiveCanvas
            || !self.build.nodes.get(id).is_some_and(|node| node.enabled)
        {
            return [false; 4];
        }
        self.build.held_arrow_canvases.push(id.clone());
        self.read_held_arrows(id)
    }

    /// Sample the previous frame's opted-in canvas before declaring the current
    /// view, for example before stepping a simulation. Sampling does not opt in
    /// the current frame and returns no input while a dialog or popup is active.
    /// Use only while the application is keeping the canvas in its active mode.
    pub fn sample_held_arrows(&self, id: &WidgetId) -> [bool; 4] {
        if self.modal_open() {
            return [false; 4];
        }
        self.read_held_arrows(id)
    }

    fn read_held_arrows(&self, id: &WidgetId) -> [bool; 4] {
        if !self.enabled
            || self.build.blurred
            || self.build.focus.as_ref().is_some_and(|focus| focus != id)
        {
            return [false; 4];
        }
        self.previous.held_arrows.read(self.previous.scene, id)
    }

    /// Opt a raw interactive canvas into pointer-centered wheel/pinch zoom,
    /// horizontal trackpad pan and focused physical letter shortcuts. Ordinary
    /// canvases and ancestor scroll areas keep their previous input behavior.
    pub fn enable_canvas_navigation(&mut self, response: &Response) {
        if response.enabled() && response.id.role() == SemanticRole::InteractiveCanvas {
            self.build.views.push(response.id.clone());
            self.build.navigation.push(response.id.clone());
        }
    }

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

impl Response {
    /// Modifier state at the beginning of the most recent press.
    pub fn press_modifiers(&self) -> Option<Modifiers> {
        self.input
            .actions
            .iter()
            .rev()
            .find_map(|action| match action {
                Action::Press(_, modifiers, _) => Some(*modifiers),
                _ => None,
            })
    }

    /// True on a physical letter press routed to this specific canvas.
    pub fn canvas_key(&self, key: char) -> bool {
        self.input
            .actions
            .iter()
            .any(|action| matches!(action, Action::CanvasKey(c) if *c == key.to_ascii_uppercase()))
    }

    /// Gesture anchors in untransformed layout coordinates, followed by the
    /// multiplicative scale. Subtract response.rect.origin for local pixels.
    pub fn canvas_transforms(
        &self,
    ) -> impl Iterator<Item = (Point<Logical>, Point<Logical>, f64)> + '_ {
        self.input.actions.iter().filter_map(|action| match action {
            Action::Transform { from, to, factor } => Some((*from, *to, *factor)),
            _ => None,
        })
    }
}
