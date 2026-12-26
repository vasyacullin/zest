//! Complete declarations can reuse a verified order. Partial updates and
//! structural changes still validate every ID before touching the ECS.
use super::*;
use std::{collections::HashSet, sync::Weak};

/// Only declarations use offsets. Committed nodes own their text and never
/// reference mutable scratch storage, even when a builder is dropped.
pub(super) enum Label {
    Owned(String),
    Buffered(std::ops::Range<usize>),
}

impl Label {
    pub(super) fn stage(buffer: &mut String, label: Cow<'_, str>) -> Self {
        match label {
            Cow::Owned(text) => Self::Owned(text),
            Cow::Borrowed(text) => {
                let start = buffer.len();
                buffer.push_str(text);
                Self::Buffered(start..buffer.len())
            }
        }
    }

    pub(super) fn rebase(&mut self, offset: usize) {
        if let Self::Buffered(range) = self {
            range.start += offset;
            range.end += offset;
        }
    }

    fn text<'a>(&'a self, buffer: &'a str) -> &'a str {
        match self {
            Self::Owned(text) => text,
            Self::Buffered(range) => &buffer[range.clone()],
        }
    }
}

impl Node<Label> {
    fn into_stored(self, buffer: &str, mut storage: String) -> Node {
        let label = match self.label {
            Label::Owned(text) => text,
            Label::Buffered(range) => {
                buffer[range].clone_into(&mut storage);
                storage
            }
        };
        Node {
            label,
            parent: self.parent,
            metadata: self.metadata,
        }
    }
}

/// A record of the last successful full declaration, in builder order.
/// A small subtree update must not scan the full scene to retire old keys.
/// Weak references let the paths of removed widgets go immediately.
#[derive(Default)]
pub(super) struct Previous {
    revision: Option<StructureRevision>,
    entries: Vec<(Weak<Identity>, Entity)>,
}

impl Previous {
    fn get(&self, index: usize) -> Option<WidgetId> {
        self.entries.get(index)?.0.upgrade().map(WidgetId)
    }

    pub(super) fn scope(&self, index: usize, depth: usize, key: &str) -> Segment {
        if let Some(next) = self.get(index)
            && let Some(Segment::Scope(old)) = next.0.path.get(depth)
            && old.as_ref() == key
        {
            return Segment::Scope(Arc::clone(old));
        }
        Segment::Scope(key.into())
    }

    pub(super) fn identity(
        &self,
        index: usize,
        path: &[Segment],
        kind: NodeKind,
        key: &str,
    ) -> Option<WidgetId> {
        let id = self.get(index)?;
        let (Segment::Node(old_kind, old_key), parent) = id.0.path.split_last()? else {
            return None;
        };
        (*old_kind == kind && old_key.as_ref() == key && parent == path).then_some(id)
    }

    fn matches(&self, scene: &Scene, declarations: &[Declaration]) -> bool {
        // Comparing only counts, digests or sibling positions could let a
        // duplicate slip through. Exact, ordered equality with a validated
        // full declaration proves uniqueness before any label is updated.
        self.revision == Some(scene.structure_revision())
            && self.entries.len() == declarations.len()
            && self
                .entries
                .iter()
                .zip(declarations)
                .all(|((id, entity), d)| {
                    (std::ptr::eq(id.as_ptr(), Arc::as_ptr(&d.id.0))
                        || id.upgrade().is_some_and(|old| WidgetId(old) == d.id))
                        && scene.world.get::<Node>(*entity).is_some_and(|old| {
                            old.parent == d.node.parent
                                && old.metadata.order() == d.node.metadata.order()
                        })
                })
    }
}

impl Scene {
    fn replace_node(&mut self, entity: Entity, node: Node<Label>, labels: &str) -> bool {
        let Some(previous) = self.world.get::<Node>(entity) else {
            return false;
        };
        let paint_changed = previous.label != node.label.text(labels)
            || previous.parent != node.parent
            || previous.metadata.order() != node.metadata.order();
        if !paint_changed && previous.metadata == node.metadata {
            return false;
        }
        if let Some(mut current) = self.world.get_mut::<Node>(entity) {
            if paint_changed {
                let storage = std::mem::take(&mut current.label);
                *current = node.into_stored(labels, storage);
            } else {
                current.metadata = node.metadata;
            }
        }
        if paint_changed && let Some(mut state) = self.world.get_mut::<WidgetState>(entity) {
            self.paint.mark(entity, &mut state);
        }
        true
    }

    fn recycle(&mut self, mut ui: Ui) {
        ui.path.clear();
        ui.labels.clear();
        ui.parent = None;
        ui.order = 0;
        ui.previous.revision = Some(self.structure_revision());
        self.reusable = ui;
    }

    pub(super) fn reconcile(
        &mut self,
        mut ui: Ui,
        scope: Option<WidgetId>,
    ) -> Result<UpdateStats, ReconcileError> {
        for mut declaration in ui.overlays.drain(..) {
            if declaration.node.parent.is_none() {
                declaration.node.metadata.set_order(ui.order);
                ui.order += 1;
            }
            ui.declarations.push(declaration);
        }
        if scope.is_none() && ui.previous.matches(self, &ui.declarations) {
            let mut stats = UpdateStats::default();
            for ((_, entity), d) in ui.previous.entries.iter().zip(ui.declarations.drain(..)) {
                stats.updated += usize::from(self.replace_node(*entity, d.node, &ui.labels));
            }
            self.recycle(ui);
            self.reconcile_modals();
            return Ok(stats);
        }

        let mut seen = HashSet::with_capacity(ui.declarations.len());
        for d in &ui.declarations {
            if !seen.insert(d.id.clone()) {
                return Err(ReconcileError::DuplicateId(d.id.clone()));
            }
            // Ui is publicly Default: application code can replace the builder.
            // Never let a replacement escape the selected subtree.
            if scope
                .as_ref()
                .is_some_and(|container| !d.id.is_descendant_of(container))
                || d.node
                    .parent
                    .as_ref()
                    .is_some_and(|parent| Some(parent) != scope.as_ref() && !seen.contains(parent))
            {
                return Err(ReconcileError::OutsideScope(d.id.clone()));
            }
        }

        // Capture the old subtree before replacing any hierarchy entries. An
        // iterative walk also handles removal of arbitrarily nested containers.
        let removed: Vec<_> = if let Some(container) = &scope {
            let mut pending = self
                .children
                .get(&Some(container.clone()))
                .cloned()
                .unwrap_or_default();
            let mut removed = Vec::new();
            while let Some(id) = pending.pop() {
                if let Some(children) = self.children.get(&Some(id.clone())) {
                    pending.extend(children.iter().cloned());
                }
                if !seen.contains(&id) {
                    removed.push(id);
                }
            }
            removed
        } else {
            self.entities
                .keys()
                .filter(|id| !seen.contains(*id))
                .cloned()
                .collect()
        };

        let mut next_children = HashMap::new();
        next_children.insert(scope.clone(), Vec::new());
        for Declaration { id, node } in &ui.declarations {
            next_children
                .entry(node.parent.clone())
                .or_default()
                .push(id.clone());
            if id.kind().is_container() {
                next_children.entry(Some(id.clone())).or_default();
            }
        }

        let mut stats = UpdateStats::default();
        let full = scope.is_none();
        if full {
            ui.previous.entries.clear();
            ui.previous.entries.reserve(ui.declarations.len());
        }
        for Declaration { id, node } in ui.declarations.drain(..) {
            if let Some((canonical, &entity)) = self.entities.get_key_value(&id) {
                if full {
                    ui.previous
                        .entries
                        .push((Arc::downgrade(&canonical.0), entity));
                }
                stats.updated += usize::from(self.replace_node(entity, node, &ui.labels));
            } else {
                let mut state = WidgetState(WidgetState::PAINT_DIRTY);
                if node
                    .parent
                    .as_ref()
                    .is_some_and(|parent| self.state(parent).is_some_and(|state| !state.enabled()))
                {
                    state.set(WidgetState::DISABLED, true);
                }
                let node = node.into_stored(&ui.labels, String::new());
                let entity = self.world.spawn((node, state)).id();
                if full {
                    ui.previous.entries.push((Arc::downgrade(&id.0), entity));
                }
                self.entities.insert(id, entity);
                stats.created += 1;
            }
        }
        for id in removed {
            if let Some(entity) = self.entities.remove(&id) {
                self.world.despawn(entity);
                stats.removed += 1;
            }
            self.children.remove(&Some(id.clone()));
            if self.focused.as_ref() == Some(&id) {
                self.focused = None;
            }
        }

        // Mark containers whose child sequence changed, including a partial
        // update's retained root. No interaction components are added/removed.
        let mut structure_changed = stats.created != 0 || stats.removed != 0;
        for (parent, children) in &next_children {
            if self.children.get(parent).map_or(&[][..], Vec::as_slice) == children.as_slice() {
                continue;
            }
            structure_changed = true;
            if let Some(parent) = parent {
                self.invalidate_paint(parent);
            }
        }
        if structure_changed {
            self.paint.structural_change();
            self.structure_revision = self.structure_revision.wrapping_add(1);
        }
        if scope.is_some() {
            self.children.extend(next_children);
        } else {
            self.children = next_children;
            self.recycle(ui);
        }
        self.reconcile_modals();
        Ok(stats)
    }
}
