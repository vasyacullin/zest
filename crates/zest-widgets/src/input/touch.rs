use super::*;

/// Stage of a finger contact delivered by [Event::Touch].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TouchPhase {
    /// The finger made contact and received its identifier.
    Start,
    /// The contact moved while remaining on the surface.
    Move,
    /// The finger lifted normally. A pending tap may activate its target.
    End,
    /// The host interrupted the gesture. Discard any pending tap.
    Cancel,
}

const TAP_SLOP: f64 = 6.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Pending,
    Direct,
    Transform,
    Pan,
    Discard,
}

pub(super) struct Contact {
    id: u64,
    start: Point<Logical>,
    last: Point<Logical>,
    second: Option<(u64, Point<Logical>)>,
    mode: Mode,
    target: Option<SemanticTarget>,
    owner: Option<SemanticTarget>,
    scope: Option<SemanticTarget>,
}

impl Contact {
    pub(super) fn owns(&self, id: u64) -> bool {
        self.id == id || self.second.is_some_and(|(other, _)| other == id)
    }

    pub(super) fn reconcile(&mut self, scene: &Scene) {
        // A virtualized row may disappear while panning. Only the scrolling
        // viewport has to survive. Never retarget a pending tap by key alone.
        let current = match self.mode {
            Mode::Pending | Mode::Transform => &self.target,
            Mode::Pan => &self.owner,
            // Pointer capture performs its own generation checks.
            Mode::Direct | Mode::Discard => return,
        };
        if current.as_ref().is_some_and(|t| !t.input_allowed(scene))
            || self.scope.as_ref().map(SemanticTarget::id) != scene.modal_root()
            || self.scope.as_ref().is_some_and(|t| !t.is_live(scene))
        {
            self.mode = Mode::Discard;
        }
    }

    // Measure both the changing distance and the moving midpoint. Continuing
    // with one finger should pan without starting a new press or click.
    fn measure(&self, layout: &LayoutSnapshot) -> (Point<Logical>, f64) {
        let local = |p| {
            self.target
                .as_ref()
                .map_or(p, |target| layout.local_point(target.id(), p))
        };
        let a = local(self.last);
        let Some((_, b)) = self.second else {
            return (a, 1.);
        };
        let b = local(b);
        let center = Point::new(a.x.midpoint(b.x), a.y.midpoint(b.y));
        (center, (a.x - b.x).hypot(a.y - b.y).max(1.))
    }

    fn transform(&mut self, layout: &LayoutSnapshot, id: u64, p: Point<Logical>) -> Option<Action> {
        let (from, before) = self.measure(layout);
        if self.id == id {
            self.last = p;
        } else {
            self.second = Some((id, p));
        }
        let (to, after) = self.measure(layout);
        let factor = after / before;
        (factor.is_finite() && factor > 0. && (from != to || factor != 1.))
            .then_some(Action::Transform { from, to, factor })
    }

    fn resolve(
        &self,
        scene: &Scene,
        layout: &LayoutSnapshot,
        p: Point<Logical>,
        end: bool,
    ) -> Mode {
        let dx = (p.x - self.start.x).abs();
        let dy = (p.y - self.start.y).abs();
        let tap = dx.hypot(dy) < TAP_SLOP;
        if tap && !end {
            return Mode::Pending;
        }
        let target = self.target.as_ref().map(SemanticTarget::id);
        let slide = target.is_some_and(|t| {
            if t.role() != Role::Slider {
                return false;
            }
            let from = layout.local_point(t, self.start);
            let to = layout.local_point(t, p);
            (to.x - from.x).abs() > (to.y - from.y).abs()
        });
        if !tap && !slide {
            return Mode::Pan;
        }
        if bar_at(layout, scene, self.start).is_some()
            || hit(layout, scene, self.start).as_ref() != target
            || (tap && hit(layout, scene, p).as_ref() != target)
        {
            return Mode::Discard;
        }
        Mode::Direct
    }
}

impl Input {
    fn start_touch(
        &mut self,
        scene: &mut Scene,
        layout: &LayoutSnapshot,
        id: u64,
        p: Point<Logical>,
    ) -> bool {
        if let Some(contact) = &mut self.touch {
            let Some(target) = &contact.target else {
                return false;
            };
            if contact.id == id
                || contact.second.is_some()
                || !matches!(contact.mode, Mode::Direct | Mode::Transform)
                || !target.input_allowed(scene)
                || !self.views.contains(target.id())
                || (contact.mode == Mode::Direct && self.activation.captured() != Some(target.id()))
                || bar_at(layout, scene, p).is_some()
                || hit(layout, scene, p).as_ref() != Some(target.id())
            {
                return false;
            }
            contact.mode = Mode::Transform;
            contact.second = Some((id, p));
            self.activation.reset(scene);
            self.pointer = None;
            self.press = None;
            self.hover(scene, layout);
            return true;
        }
        if self.activation.pointer_down() || self.bar_drag.is_some() {
            return false;
        }
        let target = hit(layout, scene, p).and_then(|id| scene.semantic_target(&id));
        let owner = layout
            .hit_test(p, |id| scene.input_allowed(id))
            .and_then(|leaf| {
                layout
                    .path_to_root(leaf)
                    .take_while(|node| scene.input_allowed(&node.id))
                    .find(|node| {
                        self.editors.contains_key(&node.id)
                            || node.scroll.max_offset.x > 0.0
                            || node.scroll.max_offset.y > 0.0
                    })
                    .and_then(|node| scene.semantic_target(&node.id))
            });
        let direct = bar_at(layout, scene, p).is_some()
            || target
                .as_ref()
                .is_some_and(|t| matches!(t.id().role(), Role::InteractiveCanvas | Role::Tab));
        let changed = self.handle(
            scene,
            Some(layout),
            if direct {
                Event::press(p)
            } else {
                Event::Leave
            },
        );
        self.touch = Some(Contact {
            id,
            start: p,
            last: p,
            second: None,
            target,
            owner,
            scope: scene.modal_root().and_then(|id| scene.semantic_target(id)),
            mode: if direct { Mode::Direct } else { Mode::Pending },
        });
        changed
    }

    pub(super) fn touch_event(
        &mut self,
        scene: &mut Scene,
        layout: &LayoutSnapshot,
        id: u64,
        phase: TouchPhase,
        p: Point<Logical>,
    ) -> bool {
        let valid = p.x.is_finite() && p.y.is_finite();
        if phase == TouchPhase::Start {
            return valid && self.start_touch(scene, layout, id, p);
        }
        // Take the primary contact out while routing its own pointer events.
        // External mouse events stay suppressed for the duration of the touch.
        let Some(mut contact) = self.touch.take_if(|c| c.owns(id)) else {
            return false;
        };
        if !valid || phase == TouchPhase::Cancel {
            return contact.mode == Mode::Transform
                || (contact.mode == Mode::Direct
                    && self.handle(scene, Some(layout), Event::Cancel));
        }
        let end = phase == TouchPhase::End;
        let mut changed = false;
        if contact.mode == Mode::Pending {
            contact.mode = contact.resolve(scene, layout, p, end);
            if contact.mode == Mode::Direct {
                changed |= self.handle(scene, Some(layout), Event::press(contact.start));
            }
        }
        match contact.mode {
            Mode::Direct if end => {
                changed |= self.handle(scene, Some(layout), Event::Release(p));
                changed |= self.handle(scene, Some(layout), Event::Leave);
            }
            Mode::Direct => {
                contact.last = p;
                changed |= self.move_pointer(scene, layout, p);
            }
            Mode::Transform => {
                if let Some(action) = contact.transform(layout, id, p)
                    && let Some(target) = &contact.target
                    && target.input_allowed(scene)
                    && self.views.contains(target.id())
                {
                    self.action(target.id(), action);
                    changed = true;
                }
                if end && let Some((other, position)) = contact.second.take() {
                    if contact.id == id {
                        contact.id = other;
                        contact.last = position;
                    }
                    self.touch = Some(contact);
                    return changed;
                }
            }
            Mode::Pan => {
                let delta = Point::new(contact.last.x - p.x, contact.last.y - p.y);
                contact.last = p;
                if let Some(owner) = &contact.owner
                    && owner.input_allowed(scene)
                {
                    changed |= self.scroll(scene, layout, owner.id(), delta);
                }
            }
            Mode::Pending | Mode::Discard => {}
        }
        if !end {
            self.touch = Some(contact);
        }
        changed
    }
}

impl Context {
    /// Primary touch currently tracked, including an undecided tap.
    pub fn active_touch(&self) -> Option<u64> {
        self.input.touch.as_ref().map(|c| c.id)
    }
}
