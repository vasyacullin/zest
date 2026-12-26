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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Change {
    Metadata,
    Label,
    Position,
}

impl Node<Label> {
    fn change(&self, previous: &Node, labels: &str) -> Option<Change> {
        if self.parent != previous.parent || self.metadata.order() != previous.metadata.order() {
            Some(Change::Position)
        } else if self.label.text(labels) != previous.label {
            Some(Change::Label)
        } else if self.metadata != previous.metadata {
            Some(Change::Metadata)
        } else {
            None
        }
    }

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
    // One byte per entry in a separate buffer avoids padding the identity table.
    // A failed validation discards this plan without mutating the scene.
    changes: Vec<Option<Change>>,
    // Next candidate and lookahead for out-of-order ID reuse. This hint
    // never participates in validation or the committed scene.
    shift: Option<(usize, usize)>,
}

impl Previous {
    fn get(&self, index: usize) -> Option<WidgetId> {
        self.entries.get(index)?.0.upgrade().map(WidgetId)
    }

    // A scrolled list usually keeps a contiguous run at a new offset.
    // Try the next old item without consuming it on insertion. An ID scope
    // only peeks at the item, a declaration advances past it.
    //
    // Successful scans move through at most N entries in total. Halving
    // the lookahead on each miss bounds failed scans by N + N/2 + ...,
    // plus a constant per call, even when every key changes.
    #[cold]
    fn shifted<T>(
        &mut self,
        index: usize,
        advance: bool,
        reuse: impl Fn(WidgetId) -> Option<T>,
    ) -> Option<T> {
        if self.entries.is_empty() {
            return None;
        }
        let (start, ahead) = self.shift.unwrap_or((index, self.entries.len()));
        let end = (start + ahead + 1).min(self.entries.len());
        for pos in start..end {
            if pos != index
                && let Some(item) = self.get(pos).and_then(&reuse)
            {
                self.shift = Some((pos + usize::from(advance), ahead));
                return Some(item);
            }
        }
        self.shift = Some((start, (ahead / 2).max(1)));
        None
    }

    pub(super) fn scope(&mut self, index: usize, depth: usize, key: &str) -> Segment {
        let scope = |id: WidgetId| {
            let Segment::Scope(old) = id.0.path.get(depth)? else {
                return None;
            };
            (old.as_ref() == key).then(|| Segment::Scope(Arc::clone(old)))
        };
        self.get(index)
            .and_then(scope)
            .or_else(|| self.shifted(index, false, scope))
            .unwrap_or_else(|| Segment::Scope(key.into()))
    }

    pub(super) fn identity(
        &mut self,
        index: usize,
        path: &[Segment],
        kind: NodeKind,
        key: &str,
    ) -> Option<WidgetId> {
        let identity = |id: WidgetId| {
            let (Segment::Node(old_kind, old_key), parent) = id.0.path.split_last()? else {
                return None;
            };
            (*old_kind == kind && old_key.as_ref() == key && parent == path).then_some(id)
        };
        self.get(index)
            .and_then(identity)
            .or_else(|| self.shifted(index, true, identity))
    }

    // The last successful declaration proves uniqueness only when all
    // identities and positions still agree. Verify the full sequence before
    // allowing any mutation. Keep the first and last changed positions
    // while each ECS node is already in hand.
    fn plan_changes(
        &mut self,
        scene: &Scene,
        declarations: &[Declaration],
        labels: &str,
    ) -> Option<std::ops::Range<usize>> {
        if self.revision != Some(scene.structure_revision())
            || self.entries.len() != declarations.len()
            || self.changes.len() != declarations.len()
        {
            return None;
        }
        let mut range = 0..0;
        let entries = self.entries.iter().zip(declarations).zip(&mut self.changes);
        for (index, (((id, entity), d), change)) in entries.enumerate() {
            if !std::ptr::eq(id.as_ptr(), Arc::as_ptr(&d.id.0)) && WidgetId(id.upgrade()?) != d.id {
                return None;
            }
            let old = scene.world.get::<Node>(*entity)?;
            *change = d.node.change(old, labels);
            if *change == Some(Change::Position) {
                return None;
            }
            if change.is_some() {
                if range.is_empty() {
                    range.start = index;
                }
                range.end = index + 1;
            }
        }
        Some(range)
    }
}

impl Scene {
    fn apply_change(
        &mut self,
        entity: Entity,
        node: Node<Label>,
        labels: &str,
        change: Change,
    ) -> bool {
        let Some(mut current) = self.world.get_mut::<Node>(entity) else {
            return false;
        };
        if change == Change::Metadata {
            current.metadata = node.metadata;
        } else {
            let storage = std::mem::take(&mut current.label);
            *current = node.into_stored(labels, storage);
            if let Some(mut state) = self.world.get_mut::<WidgetState>(entity) {
                self.paint.mark(entity, &mut state);
            }
        }
        true
    }

    fn recycle(&mut self, mut ui: Ui) {
        ui.path.clear();
        ui.labels.clear();
        ui.parent = None;
        ui.order = 0;
        ui.previous.revision = Some(self.structure_revision());
        ui.previous.shift = None;
        self.reusable = ui;
    }

    // The declaration is fully validated before either table is changed.
    // Truncate at removal points before replaying sibling order, so even
    // deleting only the tail (or emptying a subtree) leaves no stale IDs.
    fn remove_missing(&mut self, removed: &[WidgetId], unmarked: &mut HashSet<&WidgetId>) -> usize {
        let mut count = 0;
        for id in removed {
            let Some(entity) = self.entities.remove(id) else {
                continue;
            };
            if let Some(node) = self.world.get::<Node>(entity)
                && let Some(children) = self.children.get_mut(&node.parent)
                && children.len() > node.metadata.order()
            {
                children.truncate(node.metadata.order());
                if let Some(parent) = node.parent.clone()
                    && unmarked.remove(&parent)
                {
                    self.invalidate_paint(&parent);
                }
            }
            self.world.despawn(entity);
            count += 1;
            if self.focused.as_ref() == Some(id) {
                self.focused = None;
            }
        }
        count
    }

    // Parents precede their descendants. Retain each live list, handing
    // cleared vectors from removed containers directly to newly mounted ones.
    fn sync_children(
        &mut self,
        declarations: &[Declaration],
        removed: Vec<WidgetId>,
        mut unmarked: HashSet<&WidgetId>,
    ) -> bool {
        let mut changed = !removed.is_empty();
        let mut retired = removed.into_iter().filter(|id| id.kind().is_container());
        for Declaration { id, node } in declarations {
            let index = node.metadata.order();
            if let Some(children) = self.children.get_mut(&node.parent)
                && children.get(index) != Some(id)
            {
                if let Some(old) = children.get_mut(index) {
                    *old = id.clone();
                } else {
                    children.push(id.clone());
                }
                changed = true;
                if let Some(parent) = &node.parent
                    && unmarked.remove(parent)
                {
                    self.invalidate_paint(parent);
                }
            }
            if id.kind().is_container() {
                let key = Some(id.clone());
                if !self.children.contains_key(&key) {
                    let mut slots = retired
                        .next()
                        .and_then(|id| self.children.remove(&Some(id)))
                        .unwrap_or_default();
                    slots.clear();
                    self.children.insert(key, slots);
                }
            }
        }
        for id in retired {
            self.children.remove(&Some(id));
        }
        changed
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
        if scope.is_none()
            && let Some(changes) = ui.previous.plan_changes(self, &ui.declarations, &ui.labels)
        {
            let mut stats = UpdateStats::default();
            // Draining the whole buffer also drops the untouched ends, even
            // when the range is empty. Keep its capacity for the next frame.
            let start = changes.start;
            for (index, d) in changes.zip(ui.declarations.drain(..).skip(start)) {
                if let Some(change) = ui.previous.changes[index] {
                    let entity = ui.previous.entries[index].1;
                    stats.updated +=
                        usize::from(self.apply_change(entity, d.node, &ui.labels, change));
                }
            }
            self.recycle(ui);
            self.reconcile_modals();
            return Ok(stats);
        }

        let mut seen = HashSet::with_capacity(ui.declarations.len() + usize::from(scope.is_some()));
        for d in &ui.declarations {
            if !seen.insert(&d.id) {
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

        // The membership table can now track parents that still need a
        // paint mark, including the retained root of a partial declaration.
        if let Some(parent) = &scope {
            seen.insert(parent);
        }
        self.children.entry(scope.clone()).or_default();
        let mut stats = UpdateStats {
            removed: self.remove_missing(&removed, &mut seen),
            ..UpdateStats::default()
        };
        let structure_changed = self.sync_children(&ui.declarations, removed, seen);
        let full = scope.is_none();
        if full {
            ui.previous.entries.clear();
            ui.previous.entries.reserve(ui.declarations.len());
            ui.previous.changes.resize(ui.declarations.len(), None);
        }
        for Declaration { id, node } in ui.declarations.drain(..) {
            if let Some((canonical, &entity)) = self.entities.get_key_value(&id) {
                if full {
                    ui.previous
                        .entries
                        .push((Arc::downgrade(&canonical.0), entity));
                }
                if let Some(previous) = self.world.get::<Node>(entity)
                    && let Some(change) = node.change(previous, &ui.labels)
                {
                    stats.updated +=
                        usize::from(self.apply_change(entity, node, &ui.labels, change));
                }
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
        if structure_changed {
            self.paint.structural_change();
            self.structure_revision = self.structure_revision.wrapping_add(1);
        }
        if full {
            self.recycle(ui);
        }
        self.reconcile_modals();
        Ok(stats)
    }
}

#[test]
fn stable_ranges_cover_only_the_span_between_changes() -> Result<(), ReconcileError> {
    use semantics::SemanticProperties;

    let mut scene = Scene::default();
    scene.update(|ui| {
        for key in ["a", "b", "c", "d"] {
            ui.button_ref(key, key);
        }
    })?;
    let mut ui = scene.begin_update();
    let changed = |ui: &mut Ui| {
        ui.previous
            .plan_changes(&scene, &ui.declarations, &ui.labels)
    };
    assert_eq!(changed(&mut ui), None);
    ui.button_ref("a", "a");
    ui.button("b", "b");
    let third = ui.button_ref("c", "c");
    ui.button_ref("d", "d");
    assert_eq!(changed(&mut ui), Some(0..0));
    assert!(ui.set_semantics(&third, SemanticProperties::default().named("Third")));
    assert_eq!(changed(&mut ui), Some(2..3));
    ui.declarations[0].node.label = Label::Owned("First".into());
    assert_eq!(changed(&mut ui), Some(0..3));
    ui.declarations[3].node.label = Label::Owned("Last".into());
    assert_eq!(changed(&mut ui), Some(0..4));
    assert_eq!(
        ui.previous.changes,
        [
            Some(Change::Label),
            None,
            Some(Change::Metadata),
            Some(Change::Label)
        ]
    );
    ui.declarations.swap(2, 3);
    assert_eq!(changed(&mut ui), None);
    Ok(())
}
