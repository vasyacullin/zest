use crate::*;
use std::{collections::HashMap, path::PathBuf};
use zest_core::{
    FocusDirection, Scene,
    input::{ActivationKey, ActivationSource, ActivationState, InputResult},
    semantics::{SemanticRole as Role, SemanticTarget},
};
use zest_layout::{LayoutBox, LayoutSnapshot, ScrollAdjustment, ScrollMetrics, ScrollbarGeometry};
use zest_text::Selection;
mod held_arrows;
mod touch;
pub(crate) use held_arrows::HeldArrows;
pub use touch::TouchPhase;

/// Host modifier state sampled with a key or pointer press.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    /// Shift extends text selections and reverses Tab navigation.
    pub shift: bool,
    /// Ctrl on Windows/Linux, Option on macOS for word movement.
    pub word: bool,
    /// The platform's primary shortcut modifier (Ctrl or Command).
    pub command: bool,
    /// Alt or the platform's equivalent alternate modifier.
    pub alt: bool,
}
/// Logical navigation, activation and editing commands. Send entered
/// characters separately with [Event::Text] or [Event::Commit].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Move focus forward, or backward with Shift, within the active scope.
    Tab,
    /// Activate a control, submit a single line or insert a multiline break.
    Enter,
    /// Activate the focused button-like control.
    Space,
    /// Cancel an active interaction or dismiss an overlay.
    Escape,
    /// Move left or decrease the focused slider.
    Left,
    /// Move right or increase the focused slider.
    Right,
    /// Move up or increase the focused slider.
    Up,
    /// Move down or decrease the focused slider.
    Down,
    /// Move to the start of a line, document or control range.
    Home,
    /// Move to the end of a line, document or control range.
    End,
    /// Navigate one page up or increase a slider by ten steps.
    PageUp,
    /// Navigate one page down or decrease a slider by ten steps.
    PageDown,
    /// Delete the selection or the preceding grapheme or word.
    Backspace,
    /// Delete the selection or the following grapheme or word.
    Delete,
    /// Select all committed text in the focused editor.
    SelectAll,
    /// Restore the previous editor state from its undo history.
    Undo,
    /// Reapply the most recently undone edit.
    Redo,
    /// Delete selected text after the host copies [Context::selected_text] successfully.
    Cut,
}
/// Pointer icon for the host window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cursor {
    /// Standard system cursor.
    #[default]
    Default,
    /// Pointing hand over an actionable control.
    Pointer,
    /// Text insertion and selection cursor.
    Text,
    /// Horizontal adjustment, such as a divider between columns.
    ResizeHorizontal,
    /// Vertical adjustment, such as a divider between rows.
    ResizeVertical,
    /// Open hand over content that can be grabbed.
    Grab,
    /// Closed hand while moving captured content.
    Grabbing,
    /// Precision pointer for picking a position on a canvas.
    Crosshair,
}
/// Window-independent input in logical pixels. Positive scroll deltas increase
/// content offsets. Send text separately from navigation and shortcut keys.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// Move the pointer to a logical window position.
    Move(Point<Logical>),
    /// Press the primary pointer button, starting hit testing and capture.
    Press {
        /// Logical window position at the press.
        position: Point<Logical>,
        /// Modifiers held at the start of the press.
        modifiers: Modifiers,
        /// Consecutive click count. Editors use two for words and three or more for lines.
        clicks: u8,
    },
    /// Release the primary button at the given logical window position.
    Release(Point<Logical>),
    /// Request a context menu under the pointer or, with `None`, on the
    /// focused widget. Only registered owners take part in this hit test.
    ContextMenu(Option<Point<Logical>>),
    /// Clear the hover position when the pointer leaves the window.
    Leave,
    /// Cancel pointer capture, touch gestures and held activation keys.
    Cancel,
    /// Window activation. Losing focus cancels gestures and composition.
    /// Returning restores the last visible, enabled widget if the same
    /// instance still belongs to the active modal scope.
    Focus(bool),
    /// A file is being dragged over the window. Paths are never opened by
    /// the input system. Multiple paths can arrive during the same drag.
    HoveredFile(PathBuf),
    /// Clear all paths from the current file hover.
    HoveredFileCancelled,
    /// Deliver one file path for [Ui::take_dropped_files].
    DroppedFile(PathBuf),
    /// Scroll the content under the pointer, propagating unused motion to ancestors.
    /// Over a visible scrollbar, start with the panel that owns the track.
    Scroll {
        /// Logical window position used to choose a scroll target.
        position: Point<Logical>,
        /// Signed change in logical content offsets on both axes.
        delta: Point<Logical>,
    },
    /// Scale an interactive [CanvasView] around a logical pointer position.
    /// A factor of two doubles the scale. Plain scroll is independent.
    Zoom {
        /// Logical window position to keep fixed while scaling.
        position: Point<Logical>,
        /// Positive, finite scale multiplier. One leaves the view unchanged.
        factor: f64,
    },
    /// Send the original touch stream once. The context distinguishes taps,
    /// drags and scrolling. Only a [CanvasView] accepts a second contact.
    Touch {
        /// Host contact identifier shared by all events for this finger.
        id: u64,
        /// Stage of the contact's lifetime.
        phase: TouchPhase,
        /// Logical window position of the contact.
        position: Point<Logical>,
    },
    /// Deliver a navigation, activation or editor command with modifier state.
    Key {
        /// Logical key or editing action selected by the host.
        key: Key,
        /// True for key down, false for key up.
        pressed: bool,
        /// True for automatic repeats of a held key.
        repeat: bool,
        /// Modifiers active at the time of this event.
        modifiers: Modifiers,
    },
    /// Insert typed or pasted text into the focused editor.
    Text(String),
    /// One physical key press. Omit repeats and key releases.
    Shortcut(Shortcut),
    /// Update the IME composition and optional selection in its UTF-8 bytes.
    /// An empty string cancels the preedit.
    Preedit(String, Option<Selection>),
    /// Commit the IME result to the focused editor as one edit.
    Commit(String),
}

impl Event {
    /// Create a single primary press with no modifiers.
    pub fn press(position: Point<Logical>) -> Self {
        Self::Press {
            position,
            modifiers: Modifiers::default(),
            clicks: 1,
        }
    }
    /// Create a key press or release with no modifiers or repeat.
    pub fn key(key: Key, pressed: bool) -> Self {
        Self::Key {
            key,
            pressed,
            repeat: false,
            modifiers: Modifiers::default(),
        }
    }
}

#[derive(Debug)]
pub(crate) enum Action {
    Press(Point<Logical>, Modifiers, u8),
    Drag(Point<Logical>),
    Release(Point<Logical>),
    ContextMenu(Point<Logical>),
    Key(Key, Modifiers),
    SetValue(f64),
    CanvasKey(char),
    Text(String),
    ReplaceAll(String, Option<Selection>),
    SelectText(String, Selection),
    Preedit(String, Option<Selection>),
    Commit(String),
    Scroll(Point<Logical>),
    // Preserve the document point under the moving focus of a pinch.
    Transform {
        from: Point<Logical>,
        to: Point<Logical>,
        factor: f64,
    },
}

#[derive(Debug, Default)]
pub(crate) struct Pending {
    pub activations: Vec<ActivationSource>,
    pub actions: Vec<Action>,
}

// Hit tests only need the track. Defer thumb sizing and positioning
// until a press, a drag or a paint actually needs it.
fn scroll_track(node: &LayoutBox, axis: Axis) -> Option<Rect<Logical>> {
    let b = node.bounds;
    let (w, h) = (b.size.width, b.size.height);
    let (x, y) = (b.origin.x, b.origin.y);
    let max = node.scroll.max_offset;
    match axis {
        Axis::Column if max.y > 0.0 => {
            let side = 12.0_f64.min(w);
            let end = if max.x > 0.0 { 12.0 } else { 2.0 };
            Some(Rect::from_xywh(x + w - side, y + 2.0, side, h - end - 2.0))
        }
        Axis::Row if max.x > 0.0 => {
            let side = 12.0_f64.min(h);
            let end = if max.y > 0.0 { 12.0 } else { 2.0 };
            Some(Rect::from_xywh(x + 2.0, y + h - side, w - end - 2.0, side))
        }
        _ => None,
    }
}

pub(crate) fn scrollbar(node: &LayoutBox, axis: Axis) -> Option<ScrollbarGeometry> {
    let extent = match axis {
        Axis::Column => node.bounds.size.height,
        Axis::Row => node.bounds.size.width,
    };
    ScrollbarGeometry::new(scroll_track(node, axis)?, axis, extent, node.scroll, 24.0)
}

fn with_axis(node: &LayoutBox, axis: Axis, value: f64) -> Point<Logical> {
    match axis {
        Axis::Row => Point::new(value, node.scroll.offset.y),
        Axis::Column => Point::new(node.scroll.offset.x, value),
    }
}

// Store the grab point relative to the thumb. A virtual list can acquire
// more rows between pointer events, shrinking the thumb below an old absolute grab.
struct ThumbDrag {
    owner: WidgetId,
    axis: Axis,
    fraction: f64,
}

impl ThumbDrag {
    fn length(bar: ScrollbarGeometry) -> f64 {
        match bar.axis() {
            Axis::Column => bar.thumb().size.height,
            Axis::Row => bar.thumb().size.width,
        }
    }

    fn start(owner: &WidgetId, bar: ScrollbarGeometry, point: Point<Logical>) -> Option<Self> {
        let grab = bar.grab_offset(point)?;
        // ScrollbarGeometry guarantees a positive, finite thumb length.
        Some(Self {
            owner: owner.clone(),
            axis: bar.axis(),
            fraction: (grab / Self::length(bar)).clamp(0., 1.),
        })
    }

    fn geometry<'a>(
        &self,
        layout: &'a LayoutSnapshot,
    ) -> Option<(&'a LayoutBox, ScrollbarGeometry)> {
        let node = layout.path_to_root(&self.owner).next()?;
        Some((node, scrollbar(node, self.axis)?))
    }

    fn offset(&self, layout: &LayoutSnapshot, point: Point<Logical>) -> Option<Point<Logical>> {
        let (node, bar) = self.geometry(layout)?;
        let grab = self.fraction * Self::length(bar);
        let offset = bar.drag_offset(node.local_point(point), grab)?;
        Some(with_axis(node, self.axis, offset))
    }
}

fn bar_at<'a>(
    layout: &'a LayoutSnapshot,
    scene: &Scene,
    point: Point<Logical>,
) -> Option<(&'a LayoutBox, Axis)> {
    let track = |node: &'a LayoutBox| {
        if !node.contains(point) {
            return None;
        }
        let local = node.local_point(point);
        [Axis::Column, Axis::Row]
            .into_iter()
            .find(|&axis| scroll_track(node, axis).is_some_and(|rect| rect.contains(local)))
            .filter(|_| scene.input_allowed(&node.id))
            .map(|axis| (node, axis))
    };
    // PaintTree draws each scrollbar after its descendants. Once we
    // find a track, only its ancestors can paint another one above it.
    let mut ports = layout.scrollable_boxes().rev();
    let mut top = ports.find_map(track)?;
    if ports.next().is_some() {
        for parent in layout.path_to_root(&top.0.id).skip(1) {
            let max = parent.scroll.max_offset;
            if (max.x > 0. || max.y > 0.)
                && let Some(hit) = track(parent)
            {
                top = hit;
            }
        }
    }
    let (owner, _) = top;
    // A track in the last subtree has no controls above it. Otherwise,
    // stop at the first hit inside that subtree or at an enabled control.
    if !layout.boxes().last()?.id.is_within(&owner.id) {
        let upper = layout.hit_test(point, |id| {
            id.is_within(&owner.id) || (id.role().focusable() && scene.input_allowed(id))
        })?;
        if !upper.is_within(&owner.id) {
            return None;
        }
    }
    Some(top)
}

fn hit(layout: &LayoutSnapshot, scene: &Scene, point: Point<Logical>) -> Option<WidgetId> {
    layout
        .hit_test(point, |id| id.role().focusable() && scene.input_allowed(id))
        .cloned()
}

#[derive(Default)]
pub(crate) struct Input {
    pub views: Vec<WidgetId>,
    pub navigation: Vec<WidgetId>,
    pub held_arrows: HeldArrows,
    pub drag_sources: std::collections::HashSet<WidgetId>,
    pub context_menus: std::collections::HashSet<WidgetId>,
    pub hovered_files: Vec<PathBuf>,
    pub dropped_files: Vec<PathBuf>,
    pub shortcuts: Vec<Shortcut>,
    pub press: Option<Point<Logical>>,
    pub menu_release: Option<Point<Logical>>,
    pub offsets: HashMap<WidgetId, Point<Logical>>,
    pub pending: HashMap<WidgetId, Pending>,
    pub composition: Option<WidgetId>,
    pub hovered: Option<WidgetId>,
    pub pointer: Option<Point<Logical>>,
    pub reveal: bool,
    pub escape: bool,
    pub blurred: bool,
    pub keyboard_focus: bool,
    resume_focus: Option<SemanticTarget>,
    pub editors: HashMap<WidgetId, ScrollMetrics>,
    pub bar: Option<(WidgetId, Axis)>,
    bar_drag: Option<ThumbDrag>,
    touch: Option<touch::Contact>,
    activation: ActivationState,
}

impl Input {
    pub fn captured(&self) -> Option<&WidgetId> {
        self.activation.captured()
    }
    fn action(&mut self, id: &WidgetId, action: Action) {
        self.pending
            .entry(id.clone())
            .or_default()
            .actions
            .push(action);
    }
    fn activation(&mut self, result: InputResult) -> bool {
        if let Some(a) = result.activated {
            self.pending
                .entry(a.widget)
                .or_default()
                .activations
                .push(a.source);
        }
        result.changed
    }
    pub fn cursor(&self) -> Cursor {
        if self.bar.is_some() || self.bar_drag.is_some() {
            return Cursor::Default;
        }
        if let Some(id) = self.activation.captured().or(self.hovered.as_ref())
            && self.views.contains(id)
        {
            return if self.activation.captured().is_some() {
                Cursor::Grabbing
            } else {
                Cursor::Grab
            };
        }
        match self
            .activation
            .captured()
            .or(self.hovered.as_ref())
            .map(|id| id.role())
        {
            Some(Role::TextField) => Cursor::Text,
            Some(Role::Slider) => Cursor::ResizeHorizontal,
            Some(_) => Cursor::Pointer,
            None => Cursor::Default,
        }
    }

    pub fn adjust(&mut self, adjustments: &[ScrollAdjustment]) {
        for item in adjustments {
            self.offsets.insert(item.widget.clone(), item.offset);
        }
    }

    fn hover(&mut self, scene: &mut Scene, layout: &LayoutSnapshot) -> bool {
        let bar = self
            .pointer
            .and_then(|p| bar_at(layout, scene, p).map(|(node, axis)| (node.id.clone(), axis)));
        let next = self
            .pointer
            .filter(|_| self.bar_drag.is_none() && bar.is_none())
            .and_then(|p| hit(layout, scene, p));
        self.apply_hover(scene, bar, next)
    }

    fn apply_hover(
        &mut self,
        scene: &mut Scene,
        bar: Option<(WidgetId, Axis)>,
        next: Option<WidgetId>,
    ) -> bool {
        let mut changed = self.bar != bar;
        self.bar = bar;
        if next != self.hovered {
            if let Some(id) = self.hovered.take() {
                scene.set_hovered(&id, false);
            }
            if let Some(id) = &next {
                scene.set_hovered(id, true);
            }
            self.hovered = next;
            changed = true;
        }
        changed | self.activation.pointer_move(scene, self.hovered.as_ref())
    }

    pub fn reconcile(&mut self, scene: &mut Scene, layout: &LayoutSnapshot) {
        self.restore_focus(scene, layout);
        self.activation.reconcile(scene);
        if let Some(contact) = &mut self.touch {
            contact.reconcile(scene);
        }
        if self.bar_drag.as_ref().is_some_and(|drag| {
            !scene.input_allowed(&drag.owner) || drag.geometry(layout).is_none()
        }) {
            self.bar_drag = None;
        }
        self.offsets.clear();
        for node in layout.scrollable_boxes() {
            self.offsets.insert(node.id.clone(), node.scroll.offset);
        }
        self.hover(scene, layout);
    }

    fn move_pointer(
        &mut self,
        scene: &mut Scene,
        layout: &LayoutSnapshot,
        p: Point<Logical>,
    ) -> bool {
        self.pointer = Some(p);
        // The modal menu owns pointer hits, but an open menu bar also tracks
        // motion along its underlying headers, outside the popup columns.
        let mut changed = self.hover(scene, layout)
            || scene.modal_root().is_some_and(|id| id.role() == Role::Menu);
        if let Some(drag) = &self.bar_drag {
            if let Some(offset) = drag.offset(layout, p) {
                self.offsets.insert(drag.owner.clone(), offset);
                changed = true;
            }
        } else if let Some(id) = self.activation.captured().cloned()
            && (self.drag_sources.contains(&id)
                || matches!(
                    id.role(),
                    Role::Slider | Role::TextField | Role::InteractiveCanvas | Role::Tab
                ))
        {
            self.action(&id, Action::Drag(layout.local_point(&id, p)));
            changed = true;
        }
        changed
    }

    fn key(
        &mut self,
        scene: &mut Scene,
        layout: Option<&LayoutSnapshot>,
        key: Key,
        pressed: bool,
        repeat: bool,
        modifiers: Modifiers,
    ) -> bool {
        if pressed && layout.is_none() {
            return false;
        }
        let plain = modifiers == Modifiers::default();
        let cancelled = !plain && self.held_arrows.clear();
        if let Some(changed) = self.held_arrows.key(scene, key, pressed, repeat, plain) {
            return changed || cancelled;
        }
        if !modifiers.command
            && !modifiers.alt
            && key == Key::Tab
            && pressed
            && let Some(layout) = layout
        {
            self.held_arrows.clear();
            let direction = if modifiers.shift {
                FocusDirection::Backward
            } else {
                FocusDirection::Forward
            };
            scene.focus_next(direction, |id| layout.can_reveal(id));
            self.activation.cancel(scene);
            self.keyboard_focus = true;
            self.reveal = true;
            return true;
        }
        if key == Key::Escape && pressed && !repeat {
            self.held_arrows.clear();
            self.escape = true;
            self.activation.cancel(scene);
            self.bar_drag = None;
        }
        let focused = scene
            .focused()
            .filter(|id| scene.input_allowed(id))
            .cloned();
        if matches!(key, Key::Enter | Key::Space) {
            let trigger = if key == Key::Enter {
                ActivationKey::Enter
            } else {
                ActivationKey::Space
            };
            let eligible = focused.as_ref().filter(|id| {
                layout.is_some()
                    && !modifiers.command
                    && !modifiers.alt
                    && !matches!(id.role(), Role::TextField | Role::Slider)
            });
            let result = self
                .activation
                .key(scene, trigger, pressed, repeat, false, eligible);
            let changed = self.activation(result) || cancelled;
            if pressed
                && !repeat
                && let Some(id) = eligible
                && id.role() == Role::InteractiveCanvas
            {
                self.action(id, Action::Key(key, modifiers));
                return true;
            }
            if eligible.is_some() || !pressed {
                return changed;
            }
        }
        if !pressed {
            return cancelled;
        }
        if let Some(id) = focused {
            self.action(&id, Action::Key(key, modifiers));
            self.reveal = true;
            return true;
        }
        self.escape || cancelled
    }

    fn scroll(
        &mut self,
        scene: &mut Scene,
        layout: &LayoutSnapshot,
        target: &WidgetId,
        delta: Point<Logical>,
    ) -> bool {
        let mut rest = delta;
        let mut moved = false;
        if let Some(editor) = self.editors.get_mut(target)
            && let Some(node) = layout.path_to_root(target).next()
            && let Some(inverse) = node.transform.inverse()
            && let Some((next, remaining)) = editor.consume(inverse.map_vector(delta))
            && next != editor.offset
        {
            let used = Point::new(next.x - editor.offset.x, next.y - editor.offset.y);
            editor.offset = next;
            self.action(target, Action::Scroll(used));
            rest = node.transform.map_vector(remaining);
            moved = true;
        }
        if (rest.x != 0.0 || rest.y != 0.0)
            && let Some(plan) =
                layout.scroll_plan_with_offsets(target, rest, scene.modal_root(), |id| {
                    self.offsets.get(id).copied()
                })
            && !plan.adjustments.is_empty()
        {
            self.adjust(&plan.adjustments);
            moved = true;
        }
        // Only explicitly enabled drag sources can be held while scrolling
        // to a destination. Ordinary click/text/canvas captures still cancel.
        if moved
            && !self
                .activation
                .captured()
                .is_some_and(|id| self.drag_sources.contains(id))
        {
            self.activation.cancel(scene);
        }
        moved
    }

    fn accepts_menu(&self) -> bool {
        !self.blurred
            && self.touch.is_none()
            && !self.activation.pointer_down()
            && self.bar_drag.is_none()
    }

    fn context_menu_owner<'a>(
        &self,
        scene: &Scene,
        layout: &'a LayoutSnapshot,
        position: Option<Point<Logical>>,
    ) -> Option<&'a WidgetId> {
        if !self.accepts_menu() || self.context_menus.is_empty() {
            return None;
        }
        let leaf = match position {
            Some(p) if bar_at(layout, scene, p).is_none() => {
                layout.hit_test(p, |id| scene.input_allowed(id))?
            }
            Some(_) => return None,
            None => scene.focused()?,
        };
        layout
            .path_to_root(leaf)
            .take_while(|node| scene.input_allowed(&node.id))
            .find(|node| {
                self.context_menus.contains(&node.id) && layout.visible_bounds(&node.id).is_some()
            })
            .map(|node| &node.id)
    }

    fn open_context_menu(
        &mut self,
        scene: &mut Scene,
        layout: &LayoutSnapshot,
        id: &WidgetId,
        position: Option<Point<Logical>>,
    ) -> bool {
        let Some(bounds) = layout.visible_bounds(id) else {
            return false;
        };
        let anchor = position.unwrap_or_else(|| {
            Point::new(
                bounds.origin.x + bounds.size.width.min(12.),
                bounds.origin.y + bounds.size.height.min(20.),
            )
        });
        self.activation.cancel(scene);
        if id.role().focusable() {
            scene.focus(id);
        }
        self.action(id, Action::ContextMenu(anchor));
        true
    }

    // A font change may leave the window without a current layout. A lost
    // capture or focus must still release all pressed and hovered state.
    fn cancel_gestures(&mut self, scene: &mut Scene) {
        self.held_arrows.clear();
        self.hovered_files.clear();
        self.activation.reset(scene);
        self.clear_pointer(scene);
    }

    fn clear_pointer(&mut self, scene: &mut Scene) {
        self.touch = None;
        self.press = None;
        self.menu_release = None;
        self.bar_drag = None;
        self.pointer = None;
        self.apply_hover(scene, None, None);
    }

    fn abort_pointer(&mut self, scene: &mut Scene) -> bool {
        self.activation.pointer_release(scene, None);
        self.clear_pointer(scene);
        true
    }

    fn restore_focus(&mut self, scene: &mut Scene, layout: &LayoutSnapshot) {
        // A panel may have changed while the window was inactive. Only the
        // original instance can resume, and an explicit new focus takes priority.
        if !self.blurred
            && let Some(target) = self.resume_focus.take()
            && scene.focused().is_none()
            && layout.visible_bounds(target.id()).is_some()
        {
            target.focus(scene);
        }
    }

    // Keep cancellation in input order. The editor may already have regained
    // focus by the time it sees the next frame's actions.
    pub fn cancel_unfocused_composition(&mut self, scene: &Scene) -> bool {
        let Some(id) = self.composition.take_if(|id| scene.focused() != Some(id)) else {
            return false;
        };
        self.action(&id, Action::Preedit(String::new(), None));
        true
    }

    fn handle(&mut self, scene: &mut Scene, layout: Option<&LayoutSnapshot>, event: Event) -> bool {
        let changed = self.route(scene, layout, event);
        changed
            | self.cancel_unfocused_composition(scene)
            | layout.is_some_and(|layout| self.held_arrows.reconcile(scene, layout))
    }

    fn route(&mut self, scene: &mut Scene, layout: Option<&LayoutSnapshot>, event: Event) -> bool {
        let valid = |p: Point<Logical>| p.x.is_finite() && p.y.is_finite();
        if self.touch.is_some()
            && matches!(
                event,
                Event::Move(_)
                    | Event::Press { .. }
                    | Event::Release(_)
                    | Event::Leave
                    | Event::ContextMenu(_)
                    | Event::Zoom { .. }
                    | Event::Scroll { .. }
            )
        {
            return false;
        }
        match (layout, event) {
            (_, Event::HoveredFile(path)) => {
                if self.hovered_files.contains(&path) {
                    return false;
                }
                self.hovered_files.push(path);
                true
            }
            (_, Event::HoveredFileCancelled) => {
                let changed = !self.hovered_files.is_empty();
                self.hovered_files.clear();
                changed
            }
            (_, Event::DroppedFile(path)) => {
                self.hovered_files.clear();
                self.dropped_files.push(path);
                true
            }
            (layout, Event::Focus(focused)) => {
                self.blurred = !focused;
                if focused {
                    if let Some(layout) = layout {
                        self.restore_focus(scene, layout);
                    }
                } else {
                    if let Some(id) = scene.focused() {
                        self.resume_focus = scene.semantic_target(id);
                    }
                    self.shortcuts.clear();
                    self.cancel_gestures(scene);
                    scene.clear_focus();
                }
                true
            }
            (_, Event::Leave) => {
                self.pointer = None;
                self.apply_hover(scene, None, None)
            }
            (_, Event::Cancel) => {
                self.cancel_gestures(scene);
                true
            }
            (
                layout,
                Event::Key {
                    key,
                    pressed,
                    repeat,
                    modifiers,
                },
            ) => self.key(scene, layout, key, pressed, repeat, modifiers),
            // A release can arrive while fonts are being replaced. Clear the
            // original gesture without activating a target from stale geometry.
            (None, Event::Release(_))
                if self.activation.pointer_down() || self.bar_drag.is_some() =>
            {
                self.abort_pointer(scene)
            }
            (
                None,
                Event::Touch {
                    id,
                    phase: TouchPhase::End | TouchPhase::Cancel,
                    ..
                },
            ) if self.touch.as_ref().is_some_and(|c| c.owns(id)) => self.abort_pointer(scene),
            // Text and IME notifications address the focused buffer and remain
            // valid while the host replaces fonts between frames.
            (_, Event::Text(s)) => self.editor_action(scene, Action::Text(s)),
            (_, Event::Preedit(s, sel)) => self.editor_action(scene, Action::Preedit(s, sel)),
            (_, Event::Commit(s)) => self.editor_action(scene, Action::Commit(s)),
            (None, _) => false,
            (
                Some(layout),
                Event::Touch {
                    id,
                    phase,
                    position,
                },
            ) => self.touch_event(scene, layout, id, phase, position),
            (
                Some(layout),
                Event::Press {
                    position,
                    modifiers,
                    clicks,
                },
            ) => {
                if !valid(position) || self.activation.pointer_down() || self.bar_drag.is_some() {
                    return false;
                }
                self.pointer = Some(position);
                self.press = Some(position);
                if let Some((node, axis)) = bar_at(layout, scene, position)
                    && let Some(bar) = scrollbar(node, axis)
                {
                    self.apply_hover(scene, Some((node.id.clone(), axis)), None);
                    self.activation.cancel(scene);
                    let position = node.local_point(position);
                    if let Some(drag) = ThumbDrag::start(&node.id, bar, position) {
                        self.bar_drag = Some(drag);
                    } else if let Some(part) = bar.hit_test(position) {
                        self.offsets.insert(
                            node.id.clone(),
                            with_axis(node, bar.axis(), bar.page_offset(part)),
                        );
                    }
                    return true;
                }
                let next = hit(layout, scene, position);
                self.apply_hover(scene, None, next);
                self.keyboard_focus = false;
                if let Some(id) = self.hovered.clone() {
                    scene.focus(&id);
                    self.action(
                        &id,
                        Action::Press(layout.local_point(&id, position), modifiers, clicks),
                    );
                } else if scene.modal_root().is_none() {
                    scene.clear_focus();
                }
                self.activation.pointer_press(scene, self.hovered.as_ref());
                true
            }
            (Some(layout), Event::Move(p)) => valid(p) && self.move_pointer(scene, layout, p),
            (Some(layout), Event::Release(p)) => {
                self.pointer = valid(p).then_some(p);
                let menu = scene.modal_root().is_some_and(|id| id.role() == Role::Menu);
                if menu {
                    self.menu_release = self.pointer;
                }
                let released_thumb = self.bar_drag.take().is_some();
                let changed = self.hover(scene, layout);
                let captured = self.activation.captured().cloned();
                if let (Some(id), Some(position)) = (&captured, self.pointer) {
                    self.action(id, Action::Release(layout.local_point(id, position)));
                }
                let result = self
                    .activation
                    .pointer_release(scene, self.hovered.as_ref());
                self.activation(result) || changed || captured.is_some() || released_thumb || menu
            }
            (Some(layout), Event::ContextMenu(position)) => {
                if !self.accepts_menu()
                    || position.is_some_and(|p| !valid(p) || bar_at(layout, scene, p).is_some())
                {
                    return false;
                }
                if let Some(owner) = self.context_menu_owner(scene, layout, position) {
                    self.open_context_menu(scene, layout, owner, position)
                } else if position.is_some() && scene.modal_root().is_some() {
                    self.press = position;
                    true
                } else {
                    false
                }
            }
            (Some(layout), Event::Zoom { position, factor }) => {
                if !valid(position)
                    || !factor.is_finite()
                    || factor <= 0.
                    || factor == 1.
                    || self.bar_drag.is_some()
                    || bar_at(layout, scene, position).is_some()
                {
                    return false;
                }
                let Some(id) = hit(layout, scene, position) else {
                    return false;
                };
                if !self.views.contains(&id) || self.captured().is_some_and(|held| held != &id) {
                    return false;
                }
                let position = layout.local_point(&id, position);
                self.action(
                    &id,
                    Action::Transform {
                        from: position,
                        to: position,
                        factor,
                    },
                );
                true
            }
            (Some(layout), Event::Scroll { position, delta }) => {
                if !valid(position) || !valid(delta) || self.bar_drag.is_some() {
                    return false;
                }
                self.pointer = Some(position);
                if let Some((owner, _)) = bar_at(layout, scene, position) {
                    return self.scroll(scene, layout, &owner.id, delta);
                }
                let Some(target) = layout.hit_test(position, |id| scene.input_allowed(id)) else {
                    return false;
                };
                if self.navigation.contains(target) && self.captured().is_none() {
                    let from = layout.local_point(target, position);
                    let to = Point::new(from.x - delta.x, from.y);
                    let factor = (-delta.y / 144.).clamp(-8., 8.).exp2();
                    self.action(target, Action::Transform { from, to, factor });
                    return true;
                }
                self.scroll(scene, layout, target, delta)
            }
            (Some(_), Event::Shortcut(shortcut)) => {
                if !shortcut.is_supported()
                    || (shortcut.reserved_for_editor()
                        && scene
                            .focused()
                            .is_some_and(|id| id.role() == Role::TextField))
                {
                    return false;
                }
                if let Some(key) = shortcut.canvas_letter() {
                    let Some(id) = scene
                        .focused()
                        .filter(|id| self.navigation.contains(id) && scene.input_allowed(id))
                    else {
                        return false;
                    };
                    self.action(id, Action::CanvasKey(key));
                    return true;
                }
                self.shortcuts.push(shortcut);
                true
            }
        }
    }

    fn editor_action(&mut self, scene: &Scene, action: Action) -> bool {
        let Some(id) = scene
            .focused()
            .filter(|id| id.role() == Role::TextField && scene.input_allowed(id))
        else {
            return false;
        };
        match &action {
            Action::Preedit(s, _) => self.composition = (!s.is_empty()).then(|| id.clone()),
            Action::Commit(_) => self.composition = None,
            _ => {}
        }
        self.action(id, action);
        self.reveal = true;
        true
    }
}

impl Context {
    /// True only when a custom canvas has opted into physical letter bindings.
    pub fn accepts_canvas_keys(&self) -> bool {
        !self.input.blurred
            && self.scene.focused().is_some_and(|id| {
                self.input.navigation.contains(id) && self.scene.input_allowed(id)
            })
    }

    /// Whether a widget or scrollbar thumb owns the pointer, even outside its bounds.
    /// A page step on a scrollbar track does not start a drag.
    pub fn pointer_captured(&self) -> bool {
        self.input.captured().is_some() || self.input.bar_drag.is_some()
    }

    /// Native hosts may defer a rebuild across consecutive mouse moves when
    /// nothing is captured or the captured canvas opted in to navigation.
    /// Tab drags, text selection, sliders, scrollbars and devtools still build
    /// immediately because the layout can change the next motion's meaning.
    pub fn can_batch_pointer_motion(&self) -> bool {
        !self.inspector.open
            && self.input.bar_drag.is_none()
            && self.input.captured().is_none_or(|id| {
                id.role() == Role::InteractiveCanvas && self.input.navigation.contains(id)
            })
    }

    /// Route one event against the last completed layout. Focus, cancellation
    /// and file events work before the first frame and after [Self::set_fonts].
    /// A still-focused editor also receives text and IME events during font changes.
    /// Pointer leave clears hover even when the previous layout is gone.
    /// Releases without a layout end the gesture without activating a widget.
    /// If focus returns without a layout, the next frame checks that the original
    /// widget is still visible and eligible before restoring it.
    ///
    /// If true, build the next frame before the next geometry-dependent event.
    /// Plain moves over an idle widget and ignored events need no redraw.
    /// Background key and pointer events cannot operate the inspector. While
    /// composing text, Escape cancels the preedit before any inspector action.
    pub fn handle_event(&mut self, event: Event) -> bool {
        self.route_event(event, true)
    }

    /// Cancel opt-in canvas held arrows without changing focus or other input.
    /// Native hosts can call this on modifier transitions and rebuild if true.
    pub fn release_held_arrows(&mut self) -> bool {
        self.input.held_arrows.clear()
    }

    // Playback follows the same window and IME rules, bypassing the inspector.
    pub(crate) fn dispatch_input(&mut self, event: Event) -> bool {
        self.route_event(event, false)
    }

    fn route_event(&mut self, event: Event, inspect: bool) -> bool {
        // File drops can come from another application while the window
        // is inactive. They never transfer keyboard focus.
        // A replay may have simulated focus loss. The real host must still
        // be able to stop playback and report its own focus changes.
        if self.input.blurred
            && (!inspect || !self.inspector.is_replaying())
            && !matches!(
                event,
                Event::Focus(true)
                    | Event::Cancel
                    | Event::HoveredFile(_)
                    | Event::DroppedFile(_)
                    | Event::HoveredFileCancelled
            )
        {
            return false;
        }

        let ime_key = matches!(
            event,
            Event::Shortcut(_)
                | Event::Key {
                    key: Key::Escape,
                    pressed: true,
                    ..
                }
        ) && self.composing();
        let layout = self.layout.snapshot();
        if inspect && self.inspector.event(&event, layout, ime_key) {
            self.input.held_arrows.clear();
            return true;
        }
        let event = match event {
            Event::Shortcut(_) if ime_key => return false,
            Event::Key { .. } if ime_key => Event::Preedit(String::new(), None),
            other => other,
        };
        self.input.handle(&mut self.scene, layout, event)
    }

    /// Set focus and reveal a live control by its observed instance.
    pub fn focus(&mut self, target: &SemanticTarget) -> bool {
        if !target.id().role().focusable()
            || self.input.blurred
            || self
                .layout
                .snapshot()
                .and_then(|s| s.reveal_plan(target.id()))
                .is_none()
            || !target.focus(&mut self.scene)
        {
            return false;
        }
        self.input.reveal = true;
        self.input.keyboard_focus = true;
        self.input.activation.cancel(&mut self.scene);
        self.input.cancel_unfocused_composition(&self.scene);
        if let Some(layout) = self.layout.snapshot() {
            self.input.held_arrows.reconcile(&self.scene, layout);
        }
        true
    }

    /// Which interactive widget would receive a new primary press on this
    /// displayed frame? Disabled widgets, scrollbars and held gestures are
    /// excluded. A nested control takes precedence over its parent region.
    /// A scrollbar covers its own descendants. An enabled control painted
    /// later outside that subtree can receive presses on top of the track.
    pub fn press_target(&self, position: Point<Logical>) -> Option<SemanticTarget> {
        let layout = self.layout.snapshot()?;
        if self.input.blurred
            || self.input.touch.is_some()
            || self.input.activation.pointer_down()
            || self.input.bar_drag.is_some()
            || bar_at(layout, &self.scene, position).is_some()
        {
            return None;
        }
        let id = hit(layout, &self.scene, position)?;
        self.scene.semantic_target(&id)
    }

    /// The nearest registered owner at a point or, with `None`, at keyboard
    /// focus. This works with non-focusable content as well as controls.
    pub fn context_menu_target(&self, position: Option<Point<Logical>>) -> Option<SemanticTarget> {
        let id = self
            .input
            .context_menu_owner(&self.scene, self.layout.snapshot()?, position)?;
        self.scene.semantic_target(id)
    }

    /// Whether the last frame attached a context menu to this widget.
    pub fn has_context_menu(&self, id: &WidgetId) -> bool {
        self.input.context_menus.contains(id)
    }

    /// Request a menu on a visible owner without synthesizing a pointer event.
    /// The next frame revalidates the available actions.
    pub fn show_context_menu(&mut self, target: &SemanticTarget) -> bool {
        if !self.input.accepts_menu()
            || !target.input_allowed(&self.scene)
            || !self.has_context_menu(target.id())
        {
            return false;
        }
        let Some(layout) = self.layout.snapshot() else {
            return false;
        };
        let opened = self
            .input
            .open_context_menu(&mut self.scene, layout, target.id(), None);
        if opened {
            self.input.cancel_unfocused_composition(&self.scene);
            self.input.held_arrows.reconcile(&self.scene, layout);
        }
        opened
    }

    /// Activate a button-like control once without synthesizing key presses.
    pub fn activate(&mut self, target: &SemanticTarget) -> bool {
        if matches!(target.id().role(), Role::TextField | Role::Slider) || !self.focus(target) {
            return false;
        }
        self.input
            .pending
            .entry(target.id().clone())
            .or_default()
            .activations
            .push(ActivationSource::Semantic);
        true
    }
    /// Focus a slider and queue a finite value. The slider clamps and applies
    /// its step during the next frame. Returns whether the action was queued.
    pub fn set_value(&mut self, target: &SemanticTarget, value: f64) -> bool {
        if !value.is_finite() || target.id().role() != Role::Slider || !self.focus(target) {
            return false;
        }
        self.input.action(target.id(), Action::SetValue(value));
        true
    }
    /// Focus a text field and queue insertion at its selection. Returns whether
    /// the action was queued. The editor applies its byte limit on the next frame.
    ///
    /// ```
    /// use zest_widgets::{prelude::*, testing::Query};
    /// # #[cfg(feature = "default-fonts")] {
    /// let mut ctx = Context::new();
    /// let mut name = TextBuffer::default();
    /// let viewport = FrameInput::new(360., 160.);
    /// let mut view = |ui: &mut Ui<'_>| {
    ///     ui.text_edit(&mut name, "Name");
    /// };
    /// ctx.frame(viewport, &mut view)?;
    /// let field = ctx.semantics().find_target(Query::new().named("Name"))?;
    /// assert!(ctx.type_text(&field, "Zoë"));
    /// ctx.frame(viewport, view)?;
    /// assert_eq!(name.text(), "Zoë");
    /// # }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn type_text(&mut self, target: &SemanticTarget, text: impl Into<String>) -> bool {
        if target.id().role() != Role::TextField || !self.focus(target) {
            return false;
        }
        self.input.action(target.id(), Action::Text(text.into()));
        true
    }
    /// Queue a whole-field replacement, including clearing the value. The
    /// editor normalizes line endings, enforces its byte limit and records
    /// one undo step. IME composition has priority over external edits.
    pub fn replace_text(&mut self, target: &SemanticTarget, text: impl Into<String>) -> bool {
        if target.id().role() != Role::TextField || self.composing() || !self.focus(target) {
            return false;
        }
        self.input
            .action(target.id(), Action::ReplaceAll(text.into(), None));
        true
    }

    /// Apply a replacement from a UTF-16 editor without splitting a surrogate
    /// pair. The editor still enforces the text buffer's grapheme boundaries.
    pub fn native_edit_utf16(
        &mut self,
        target: &SemanticTarget,
        text: String,
        anchor: usize,
        head: usize,
    ) -> bool {
        fn byte(text: &str, offset: usize) -> Option<usize> {
            let mut n = 0;
            for (i, c) in text.char_indices() {
                if n == offset {
                    return Some(i);
                }
                n += c.len_utf16();
            }
            (n == offset).then_some(text.len())
        }
        let (Some(anchor), Some(head)) = (byte(&text, anchor), byte(&text, head)) else {
            return false;
        };
        self.native_edit(target, text, Selection { anchor, head })
    }

    /// Apply a native editor update and its directional selection together.
    /// The editor remaps both byte offsets through line-ending normalization.
    /// A size violation or a selection that would split a normalized grapheme
    /// rejects the entire update when the editor processes it.
    pub fn native_edit(
        &mut self,
        target: &SemanticTarget,
        text: String,
        selection: Selection,
    ) -> bool {
        if !selection.is_valid_for(&text) || self.composing() {
            return false;
        }
        if self
            .editor_snapshot(target.id())
            .is_some_and(|e| e.text() == text)
        {
            return self.select_text(target, selection);
        }
        if target.id().role() != Role::TextField || !self.focus(target) {
            return false;
        }
        self.input
            .action(target.id(), Action::ReplaceAll(text, Some(selection)));
        true
    }
    /// Focus a field and queue a directional selection in committed UTF-8 bytes.
    /// Endpoints must be grapheme boundaries in the last completed frame.
    /// If text changes before delivery the editor rejects the stale request.
    pub fn select_text(&mut self, target: &SemanticTarget, selection: Selection) -> bool {
        let Some(editor) = self.editor_snapshot(target.id()) else {
            return false;
        };
        let text = editor.text();
        if self.composing() || !selection.is_valid_for(text) {
            return false;
        }
        let action = Action::SelectText(text.to_owned(), selection);
        if !self.focus(target) {
            return false;
        }
        self.input.action(target.id(), action);
        true
    }

    /// Reveal an existing control or label without transferring keyboard
    /// focus. Returns false for a stale or unreachable target, or if already
    /// in view. The next frame commits the adjustment.
    pub fn scroll_into_view(&mut self, target: &SemanticTarget) -> bool {
        if self.input.blurred
            || self.input.touch.is_some()
            || self.input.bar_drag.is_some()
            || !target.input_allowed(&self.scene)
        {
            return false;
        }
        let Some(plan) = self
            .layout
            .snapshot()
            .and_then(|l| l.reveal_plan(target.id()))
        else {
            return false;
        };
        if plan.adjustments.is_empty()
            || plan
                .adjustments
                .iter()
                .any(|a| !self.scene.input_allowed(&a.widget))
        {
            return false;
        }
        self.input.adjust(&plan.adjustments);
        self.input.activation.cancel(&mut self.scene);
        true
    }
    /// Route a logical offset delta starting at an observed widget instance.
    /// Nested scroll areas consume the remainder up to the current modal
    /// boundary. This leaves keyboard focus alone and returns true on movement.
    pub fn scroll(&mut self, target: &SemanticTarget, delta: Point<Logical>) -> bool {
        if self.input.blurred
            || self.input.touch.is_some()
            || self.input.bar_drag.is_some()
            || !target.input_allowed(&self.scene)
        {
            return false;
        }
        let Some(layout) = self.layout.snapshot() else {
            return false;
        };
        self.input
            .scroll(&mut self.scene, layout, target.id(), delta)
    }
    /// Read the cursor inferred from input. A [Ui::set_cursor] override is
    /// reported separately through [Frame::cursor].
    pub fn cursor(&self) -> Cursor {
        self.input.cursor()
    }
}
