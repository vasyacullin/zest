use crate::{Node, Scene, WidgetId, WidgetState};

/// Direction in declaration order, including wraparound at the ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusDirection {
    /// Visit the following eligible widget (Tab).
    Forward,
    /// Visit the preceding eligible widget (Shift+Tab).
    Backward,
}

impl Scene {
    /// The widget's own setting, independent of disabled ancestors. This retained
    /// property survives declarations/reorders and resets when the node is removed.
    pub fn locally_enabled(&self, id: &WidgetId) -> Option<bool> {
        self.state(id)
            .map(|state| state.0 & WidgetState::LOCAL_DISABLED == 0)
    }

    /// Set availability for a widget and recompute only its subtree. Disabled
    /// ancestors override enabled children. Disabling immediately clears hover,
    /// focus, pressed state and capture ownership, even if re-enabled before the
    /// next input event. Re-enabling restores no interaction flags automatically.
    /// Disabling a modal root closes its scope and nested scopes, restoring focus
    /// when possible; that scope transition also invalidates paint scene-wide.
    ///
    /// Returns false for unknown IDs, true for known IDs (including no-ops).
    ///
    /// ```
    /// use zest_core::{FocusDirection, Scene};
    /// let mut scene = Scene::default();
    /// scene.update(|ui| { ui.button("save", "Save"); ui.button("delete", "Delete"); })?;
    /// let delete = scene.roots()[1].clone();
    /// scene.set_enabled(&delete, false);
    /// scene.focus_next(FocusDirection::Forward, |_| true);
    /// assert_eq!(scene.focused(), Some(&scene.roots()[0]));
    /// assert!(!scene.focus(&delete));
    /// # Ok::<(), zest_core::ReconcileError>(())
    /// ```
    pub fn set_enabled(&mut self, id: &WidgetId, enabled: bool) -> bool {
        let Some(&entity) = self.entities.get(id) else {
            return false;
        };
        let Some(mut state) = self.world.get_mut::<WidgetState>(entity) else {
            return false;
        };
        if (state.0 & WidgetState::LOCAL_DISABLED == 0) == enabled {
            return true;
        }
        state.set(WidgetState::LOCAL_DISABLED, !enabled);
        let parent_disabled = self
            .world
            .get::<Node>(entity)
            .and_then(|node| node.parent.as_ref())
            .and_then(|parent| self.state(parent))
            .is_some_and(|state| !state.enabled());
        let mut pending = vec![(id.clone(), parent_disabled)];
        while let Some((id, inherited)) = pending.pop() {
            let Some(&entity) = self.entities.get(&id) else {
                continue;
            };
            let Some(mut state) = self.world.get_mut::<WidgetState>(entity) else {
                continue;
            };
            let disabled = inherited || state.0 & WidgetState::LOCAL_DISABLED != 0;
            let was_disabled = !state.enabled();
            if was_disabled != disabled {
                state.set(WidgetState::DISABLED, disabled);
                self.paint.mark(entity, &mut state);
            }
            if disabled {
                state.0 &= !(WidgetState::HOVERED
                    | WidgetState::FOCUSED
                    | WidgetState::PRESSED
                    | WidgetState::POINTER_CAPTURE
                    | WidgetState::KEY_CAPTURE);
                if self.focused.as_ref() == Some(&id) {
                    self.focused = None;
                }
            }
            if let Some(children) = self.children.get(&Some(id)) {
                pending.extend(children.iter().cloned().map(|id| (id, disabled)));
            }
        }
        self.reconcile_modals();
        true
    }

    /// Cycle enabled controls in scene declaration preorder, wrapping at either
    /// end. The predicate supplies viewport/visibility or application eligibility.
    /// Non-interactive groups are skipped. If the old focus is excluded, start at the first
    /// (or last) eligible node; an empty order clears focus. Returns whether focus
    /// changed. The predicate runs once per enabled, focusable widget, in
    /// preorder for both directions. Traversal uses constant auxiliary space.
    /// When a modal scope is open, traversal stays inside its innermost root.
    pub fn focus_next(
        &mut self,
        direction: FocusDirection,
        mut accepts: impl FnMut(&WidgetId) -> bool,
    ) -> bool {
        let (mut first, mut last, mut previous, mut next) = (None, None, None, None);
        self.visit_preorder(self.modal_root(), |id, state| {
            if state.enabled() && id.role().focusable() && accepts(id) {
                first.get_or_insert(id);
                if self.focused() == Some(id) {
                    previous = last;
                }
                if last.is_some() && self.focused() == last {
                    next = Some(id);
                }
                last = Some(id);
            }
            state.enabled()
        });
        let target = match direction {
            FocusDirection::Forward => next.or(first),
            FocusDirection::Backward => previous.or(last),
        };
        if self.focused() == target {
            return false;
        }
        if let Some(target) = target.cloned() {
            self.focus(&target);
        } else {
            self.clear_focus();
        }
        true
    }
}
