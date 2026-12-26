use crate::{Entity, Scene, WidgetId, WidgetState};

// WidgetState remains the source of truth. Only the first clean-to-dirty
// transition on a stable tree queues an entity. Any structural change switches
// the next acknowledgement to a sweep over the surviving entities, so stale
// generations never accumulate across partial updates or removals.
#[derive(Default)]
pub(super) struct Pending {
    structure_changed: bool,
    widgets: Vec<Entity>,
}

impl Pending {
    pub(super) fn mark(&mut self, entity: Entity, state: &mut WidgetState) {
        if !state.paint_dirty() {
            state.set(WidgetState::PAINT_DIRTY, true);
            if !self.structure_changed {
                self.widgets.push(entity);
            }
        }
    }

    pub(super) fn structural_change(&mut self) {
        self.structure_changed = true;
        self.widgets.clear();
    }

    pub(super) fn trim_memory(&mut self) {
        self.widgets.shrink_to_fit();
    }
}

/// Pending CPU paint work. Widgets are current dirty nodes in declaration
/// preorder, including disabled/modal-blocked nodes, without identity-only scopes.
/// Structure changes require repaint even when no nodes remain. This does not
/// contain damage rectangles or a cached display list; choose repaint bounds
/// using current geometry, or redraw the complete frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PaintInvalidation {
    /// Dirty nodes in current declaration order, with each ID appearing once.
    pub widgets: Vec<WidgetId>,
    /// Additions, removals or order changes since the last drain.
    pub structure_changed: bool,
}
impl PaintInvalidation {
    /// Whether both widget flags and structural changes are absent.
    pub fn is_empty(&self) -> bool {
        self.widgets.is_empty() && !self.structure_changed
    }
}

impl Scene {
    /// Check for pending paint work in constant time without consuming it.
    pub fn needs_paint(&self) -> bool {
        self.paint.structure_changed || !self.paint.widgets.is_empty()
    }

    /// Mark a known widget's paint dirty after changing application-owned visual
    /// state (selection, theme, etc.). Enabled/modal eligibility is irrelevant to
    /// invalidation. Returns false for an unknown ID; repeated marks coalesce.
    /// Does not change geometry, focus, input ownership or ECS archetypes.
    pub fn invalidate_paint(&mut self, id: &WidgetId) -> bool {
        let Some(&entity) = self.entities.get(id) else {
            return false;
        };
        let Some(mut state) = self.world.get_mut::<WidgetState>(entity) else {
            return false;
        };
        self.paint.mark(entity, &mut state);
        true
    }

    /// Copy pending invalidation without consuming it. For a dirty scene this
    /// walks the hierarchy in declaration order, including modal-blocked and
    /// disabled nodes. Removed nodes are represented by `structure_changed`.
    pub fn paint_invalidation(&self) -> PaintInvalidation {
        if !self.needs_paint() {
            return PaintInvalidation::default();
        }
        let mut widgets = Vec::with_capacity(self.paint.widgets.len());
        self.visit_preorder(None, |id, state| {
            if state.paint_dirty() {
                widgets.push(id.clone());
            }
            true
        });
        PaintInvalidation {
            widgets,
            structure_changed: self.paint.structure_changed,
        }
    }

    /// Acknowledge all pending paint work without building a list of IDs.
    /// Use this after a successful full repaint if the scene has not changed
    /// since drawing. Use [Self::take_paint_invalidation] to retain work for
    /// retry when acknowledging before rendering.
    ///
    /// This preserves all interaction state and allocates no memory. With a
    /// stable hierarchy it visits only the distinct dirty widgets. Following
    /// a structural change it checks the entire live scene once.
    pub fn clear_paint_invalidation(&mut self) {
        let clear = |entity| {
            if let Some(mut state) = self.world.get_mut::<WidgetState>(entity)
                && state.paint_dirty()
            {
                state.set(WidgetState::PAINT_DIRTY, false);
            }
        };
        if self.paint.structure_changed {
            self.entities.values().copied().for_each(clear);
            self.paint.structure_changed = false;
        } else {
            self.paint.widgets.drain(..).for_each(clear);
        }
    }

    /// Drain current paint flags and structural invalidation, preserving every
    /// other interaction bit. Changes made after this call accumulate normally.
    /// This is a CPU drain, not GPU acknowledgement: retain the returned work if
    /// consuming before rendering, and retry it on failure/suspension. Alternatively
    /// inspect with paint_invalidation and drain only after successful rendering,
    /// with no scene changes between producing that frame and draining its flags.
    /// Window exposure, resize and device recovery can require paint even when
    /// the scene is clean; this API does not schedule redraws automatically.
    ///
    /// ```
    /// use zest_core::Scene;
    /// let mut scene = Scene::default();
    /// scene.update(|ui| { ui.button("save", "Save"); })?;
    /// assert!(scene.needs_paint());
    /// let work = scene.take_paint_invalidation();
    /// assert!(work.structure_changed && work.widgets.len() == 1);
    /// assert!(!scene.needs_paint());
    /// scene.update(|_| {})?;
    /// let work = scene.take_paint_invalidation();
    /// assert!(work.structure_changed && work.widgets.is_empty());
    /// assert!(!work.is_empty()); // The old button still needs clearing.
    /// # Ok::<(), zest_core::ReconcileError>(())
    /// ```
    pub fn take_paint_invalidation(&mut self) -> PaintInvalidation {
        let work = self.paint_invalidation();
        self.clear_paint_invalidation();
        work
    }
}

#[cfg(test)]
mod tests;
