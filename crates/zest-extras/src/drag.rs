use zest_widgets::prelude::*;

struct Drag<T> {
    from: WidgetId,
    origin: Point<Logical>,
    at: Point<Logical>,
    active: bool,
    payload: T,
}
/// Register sources and targets in any order each frame and call finish once.
/// Overlapping targets resolve to the last declared (frontmost) widget.
pub struct DragDrop<T, K> {
    drag: Option<Drag<T>>,
    targets: Vec<(K, WidgetId)>,
    seen: bool,
    released: bool,
}
impl<T, K> Default for DragDrop<T, K> {
    fn default() -> Self {
        Self {
            drag: None,
            targets: Vec::new(),
            seen: false,
            released: false,
        }
    }
}
impl<T, K> DragDrop<T, K> {
    /// Track a source, creating its payload only on an enabled press.
    /// Movement of at least four logical pixels activates the drag.
    pub fn source(&mut self, response: &Response, payload: impl FnOnce() -> T) {
        if !response.enabled() {
            return;
        }
        if let Some(origin) = response.press_position() {
            self.drag = Some(Drag {
                from: response.id.clone(),
                origin,
                at: origin,
                active: false,
                payload: payload(),
            });
        }
        if let Some(d) = &mut self.drag
            && d.from == response.id
        {
            self.released = response.drag_stopped();
            self.seen = response.captured() || self.released;
            if let Some(p) = response.pointer_position() {
                d.at = p;
                d.active |= (p.x - d.origin.x).hypot(p.y - d.origin.y) >= 4.;
            }
        }
    }
    /// Register an enabled, visible target for this frame. Pass a stable
    /// application key to identify it on release.
    pub fn target(&mut self, ui: &Ui<'_>, response: &Response, key: K) {
        if response.enabled()
            && ui
                .previous_layout()
                .is_some_and(|l| l.visible_bounds(&response.id).is_some())
        {
            self.targets.push((key, response.id.clone()));
        }
    }
    /// Borrow the payload once the drag has crossed the movement threshold.
    pub fn payload(&self) -> Option<&T> {
        self.drag.as_ref().filter(|d| d.active).map(|d| &d.payload)
    }
    /// Resolve a release against the previous layout and return the winning
    /// target key and payload. Escape or loss of the source cancels the drag.
    /// Call once per frame after registering all sources and targets.
    pub fn finish(&mut self, ui: &mut Ui<'_>) -> Option<(K, T)> {
        let seen = std::mem::take(&mut self.seen);
        let released = std::mem::take(&mut self.released);
        let mut targets = self.targets.drain(..);
        if !seen || ui.escape_pressed() {
            self.drag = None;
            return None;
        }
        let d = self.drag.as_ref()?;
        if released {
            let d = self.drag.take()?;
            ui.request_repaint();
            if !d.active {
                return None;
            }
            let layout = ui.previous_layout()?;
            let source = layout.path_to_root(&d.from).next()?;
            // The response belongs to the source's local coordinate space.
            // Test each target with the same masks and transform as pointer input.
            let at = source.transform.map(d.at);
            return targets
                .rfind(|(_, id)| {
                    layout
                        .path_to_root(id)
                        .next()
                        .is_some_and(|b| b.contains(at))
                })
                .map(|(key, _)| (key, d.payload));
        }
        if d.active {
            ui.set_cursor(Cursor::Grabbing);
        }
        None
    }
}
