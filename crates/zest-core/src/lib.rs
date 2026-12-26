//! Persistent UI scene. Updates declare a complete scene or the complete children
//! of one container. Widget keys are explicit, independent of labels and order.
pub mod commands;
pub mod event;
mod focus;
#[doc(hidden)]
pub mod frame_trace;
pub mod geometry;
pub mod input;
mod metadata;
mod modal;
mod paint_invalidation;
mod reconcile;
mod traversal;
pub use paint_invalidation::PaintInvalidation;
pub mod resource;
pub mod semantics;
pub use focus::FocusDirection;

use bevy_ecs::prelude::{Component, Entity, World};
use std::{
    borrow::Cow,
    collections::HashMap,
    fmt,
    hash::{DefaultHasher, Hash, Hasher},
    sync::Arc,
};

/// Structural kind encoded in a widget's identity. Changing it creates a distinct widget.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NodeKind {
    /// A grouping node that can contain child declarations.
    Container,
    /// A named region with its own interaction role and child nodes.
    Region(semantics::SemanticRole),
    /// An interactive button leaf.
    Button,
    /// A leaf whose control type participates in identity, independent of text.
    Leaf(semantics::SemanticRole),
}

impl NodeKind {
    fn leaf(role: semantics::SemanticRole) -> Self {
        match role {
            semantics::SemanticRole::Button => Self::Button,
            _ => Self::Leaf(role),
        }
    }

    /// Whether this role can contain other declarations.
    pub fn is_container(self) -> bool {
        matches!(self, Self::Container | Self::Region(_))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Segment {
    Scope(Arc<str>),
    Overlay(Arc<str>),
    Node(NodeKind, Arc<str>),
}

/// A key for state associated with the current declaration path, including
/// identity-only scopes. Obtaining a key creates no scene or layout node.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ScopedKey {
    path: Box<[Segment]>,
    name: String,
}

#[derive(PartialEq, Eq)]
struct Identity {
    digest: u64,
    path: Box<[Segment]>,
}

/// Full scoped identity: hash collisions cannot alias widgets because equality
/// checks the entire path. ECS entities are never exposed to applications.
#[derive(Clone, PartialEq, Eq)]
pub struct WidgetId(Arc<Identity>);

impl fmt::Debug for WidgetId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("WidgetId").field(&self.0.path).finish()
    }
}

impl Hash for WidgetId {
    fn hash<H: Hasher>(&self, state: &mut H) {
        // Layout, input, text and scene maps all reuse this path digest.
        state.write_u64(self.0.digest);
    }
}

impl WidgetId {
    fn child(parent: &[Segment], last: Segment) -> Self {
        let mut path = Vec::with_capacity(parent.len() + 1);
        path.extend_from_slice(parent);
        path.push(last);
        let mut hash = DefaultHasher::new();
        path.hash(&mut hash);
        Self(Arc::new(Identity {
            digest: hash.finish(),
            path: path.into_boxed_slice(),
        }))
    }

    /// The kind encoded in the final segment of the widget's identity.
    pub fn kind(&self) -> NodeKind {
        match self
            .0
            .path
            .last()
            .expect("widget identity has a node segment")
        {
            Segment::Node(kind, _) => *kind,
            Segment::Scope(_) | Segment::Overlay(_) => {
                unreachable!("widget identity ends in a node segment")
            }
        }
    }

    /// The control's semantic role, independent of its current label.
    pub fn role(&self) -> semantics::SemanticRole {
        match self.kind() {
            NodeKind::Container => semantics::SemanticRole::Group,
            NodeKind::Button => semantics::SemanticRole::Button,
            NodeKind::Leaf(role) | NodeKind::Region(role) => role,
        }
    }

    /// A strict ancestor test on the scoped paths. This does not check whether
    /// the nodes are still mounted. A window overlay starts a new root path.
    pub fn is_descendant_of(&self, parent: &Self) -> bool {
        self.0.path.len() > parent.0.path.len() && self.is_within(parent)
    }

    /// Includes both the scope itself and all its descendants.
    pub fn is_within(&self, scope: &Self) -> bool {
        self.0.path.starts_with(&scope.0.path)
    }
}

/// Frequent flags share one component; toggling them never changes archetypes.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WidgetState(u8);
impl WidgetState {
    const HOVERED: u8 = 1;
    const FOCUSED: u8 = 2;
    const PAINT_DIRTY: u8 = 4;
    const PRESSED: u8 = 8;
    const LOCAL_DISABLED: u8 = 16;
    const DISABLED: u8 = 32;
    const POINTER_CAPTURE: u8 = 64;
    const KEY_CAPTURE: u8 = 128;
    /// Effective availability, including disabled ancestors. New nodes are enabled.
    pub fn enabled(self) -> bool {
        self.0 & Self::DISABLED == 0
    }
    /// Whether this node currently has the hover flag.
    pub fn hovered(self) -> bool {
        self.0 & Self::HOVERED != 0
    }
    /// Whether this node owns the scene's keyboard focus.
    pub fn focused(self) -> bool {
        self.0 & Self::FOCUSED != 0
    }
    /// Whether a pointer or keyboard gesture is showing the pressed state.
    pub fn pressed(self) -> bool {
        self.0 & Self::PRESSED != 0
    }
    /// Whether the node has pending paint invalidation.
    pub fn paint_dirty(self) -> bool {
        self.0 & Self::PAINT_DIRTY != 0
    }
    fn set(&mut self, flag: u8, value: bool) {
        if value {
            self.0 |= flag;
        } else {
            self.0 &= !flag;
        }
    }
}

#[derive(Component, Clone, Debug, PartialEq, Eq)]
struct Node<L = String> {
    label: L,
    parent: Option<WidgetId>,
    metadata: metadata::Metadata,
}
struct Declaration {
    id: WidgetId,
    node: Node<reconcile::Label>,
}

/// Immediate builder with explicit keys. Obtain one from [Scene::begin_update]
/// to reuse storage, or use [Ui::default] for an independent declaration.
#[derive(Default)]
pub struct Ui {
    path: Vec<Segment>,
    parent: Option<WidgetId>,
    order: usize,
    declarations: Vec<Declaration>,
    overlays: Vec<Declaration>,
    labels: String,
    previous: reconcile::Previous,
}
impl Ui {
    /// Keys in different containers, overlays or `push_id` scopes are distinct.
    pub fn scoped_key(&self, name: impl Into<String>) -> ScopedKey {
        ScopedKey {
            path: self.path.clone().into_boxed_slice(),
            name: name.into(),
        }
    }

    /// The current container. Identity-only scopes leave it unchanged.
    pub fn parent(&self) -> Option<&WidgetId> {
        self.parent.as_ref()
    }

    /// Emit a window-level layer after all regular roots. Keys are global to
    /// this window. Partial subtree updates cannot insert window roots.
    pub fn overlay<R>(&mut self, key: impl Into<String>, build: impl FnOnce(&mut Self) -> R) -> R {
        let mut layer = Self::default();
        layer.path.push(Segment::Overlay(Arc::from(key.into())));
        let result = build(&mut layer);
        let offset = self.labels.len();
        self.labels.push_str(&layer.labels);
        for mut declaration in layer.declarations.into_iter().chain(layer.overlays) {
            declaration.node.label.rebase(offset);
            self.overlays.push(declaration);
        }
        result
    }

    /// Identity scope only; does not create a scene node.
    pub fn push_id<R>(&mut self, key: impl Into<String>, build: impl FnOnce(&mut Self) -> R) -> R {
        self.push_id_ref(&key.into(), build)
    }

    /// Enter an identity-only scope using an existing key. The key is only
    /// borrowed for this call and has the same identity as [Self::push_id].
    pub fn push_id_ref<R>(&mut self, key: &str, build: impl FnOnce(&mut Self) -> R) -> R {
        let scope = self
            .previous
            .scope(self.declarations.len(), self.path.len(), key);
        self.path.push(scope);
        let result = build(self);
        self.path.pop();
        result
    }
    /// Declares a button; returns identity, not a click response.
    pub fn button(&mut self, key: impl Into<String>, label: impl Into<String>) -> WidgetId {
        self.declare(NodeKind::Button, &key.into(), Cow::Owned(label.into()))
    }

    /// Declare a button from borrowed strings. Repeating a stable list with
    /// [Scene::update] reuses key paths and one buffer for all labels.
    /// The strings may be modified or dropped immediately after the call.
    pub fn button_ref(&mut self, key: &str, label: &str) -> WidgetId {
        self.declare(NodeKind::Button, key, Cow::Borrowed(label))
    }

    /// Declare a typed leaf. Changing its role replaces its identity and drops
    /// any captured input. Button leaves share the identity of [Self::button].
    pub fn leaf(
        &mut self,
        role: semantics::SemanticRole,
        key: impl Into<String>,
        label: impl Into<String>,
    ) -> WidgetId {
        self.declare(NodeKind::leaf(role), &key.into(), Cow::Owned(label.into()))
    }

    /// Declare a typed leaf with the same identity as [Self::leaf], borrowing
    /// its key and copying the label into the shared declaration buffer.
    pub fn leaf_ref(&mut self, role: semantics::SemanticRole, key: &str, label: &str) -> WidgetId {
        self.declare(NodeKind::leaf(role), key, Cow::Borrowed(label))
    }
    /// Declare a group and populate it with children in their display order.
    pub fn container(&mut self, key: impl Into<String>, build: impl FnOnce(&mut Self)) -> WidgetId {
        self.container_with(key, |ui, _| build(ui)).0
    }

    /// Borrow the group key for [Self::container] without constructing an
    /// owned string for an already known identity.
    pub fn container_ref(&mut self, key: &str, build: impl FnOnce(&mut Self)) -> WidgetId {
        self.region_with_ref(key, semantics::SemanticRole::Group, "", |ui, _| build(ui))
            .0
    }

    /// Access the parent's stable path before declaring its children. This
    /// lets virtual lists select a visible range from retained scroll state.
    pub fn container_with<R>(
        &mut self,
        key: impl Into<String>,
        build: impl FnOnce(&mut Self, &WidgetId) -> R,
    ) -> (WidgetId, R) {
        self.region_with(key, semantics::SemanticRole::Group, "", build)
    }

    /// Declare a semantic container. A focusable role makes the whole region
    /// addressable. Its interactive descendants still receive their own input.
    pub fn region_with<R>(
        &mut self,
        key: impl Into<String>,
        role: semantics::SemanticRole,
        label: impl Into<String>,
        build: impl FnOnce(&mut Self, &WidgetId) -> R,
    ) -> (WidgetId, R) {
        self.region(&key.into(), role, Cow::Owned(label.into()), build)
    }

    /// Borrow the key and label of a semantic region. The returned identity
    /// and child order are identical to [Self::region_with].
    pub fn region_with_ref<R>(
        &mut self,
        key: &str,
        role: semantics::SemanticRole,
        label: &str,
        build: impl FnOnce(&mut Self, &WidgetId) -> R,
    ) -> (WidgetId, R) {
        self.region(key, role, Cow::Borrowed(label), build)
    }

    fn region<R>(
        &mut self,
        key: &str,
        role: semantics::SemanticRole,
        label: Cow<'_, str>,
        build: impl FnOnce(&mut Self, &WidgetId) -> R,
    ) -> (WidgetId, R) {
        let kind = if role == semantics::SemanticRole::Group {
            NodeKind::Container
        } else {
            NodeKind::Region(role)
        };
        let id = self.declare(kind, key, label);
        let parent = self.parent.replace(id.clone());
        let order = self.order;
        self.order = 0;
        // The ID was just built from the current path and one node segment.
        self.path.push(id.0.path[self.path.len()].clone());
        let result = build(self, &id);
        // A callback can replace this builder. Only restore the enclosing
        // sibling counter while we are still in the region we opened.
        if self
            .parent
            .as_ref()
            .is_some_and(|current| Arc::ptr_eq(&current.0, &id.0))
        {
            self.path.pop();
            self.parent = parent;
            self.order = order;
        }
        (id, result)
    }
    /// Set semantic metadata on a node already declared in this builder.
    /// Unknown/undeclared IDs return false. Metadata is declarative: omitting
    /// it on a redeclared node restores label-derived defaults. Partial updates
    /// preserve metadata outside the redeclared descendants, including their root.
    /// This changes neither identity nor the visible label/paint/layout inputs.
    ///
    /// ```
    /// use zest_core::{Scene, semantics::{SemanticProperties, SemanticQuery}};
    /// let mut scene = Scene::default();
    /// scene.update(|ui| {
    ///     let save = ui.button("save", "💾");
    ///     assert!(ui.set_semantics(&save, SemanticProperties::default()
    ///         .named("Save document").described("Writes the open document").test_id("save")));
    /// })?;
    /// let snapshot = scene.semantic_snapshot();
    /// let save = snapshot.find(SemanticQuery::new().test_id("save"))?;
    /// assert_eq!(save.name, "Save document");
    /// assert_eq!(scene.label(&save.id), Some("💾"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn set_semantics(
        &mut self,
        id: &WidgetId,
        properties: semantics::SemanticProperties,
    ) -> bool {
        let Some(declaration) = self
            .declarations
            .iter_mut()
            .rev()
            .chain(self.overlays.iter_mut().rev())
            .find(|declaration| &declaration.id == id)
        else {
            return false;
        };
        declaration.node.metadata.set_properties(properties);
        true
    }
    fn declare(&mut self, kind: NodeKind, key: &str, label: Cow<'_, str>) -> WidgetId {
        let id = self
            .previous
            .identity(self.declarations.len(), &self.path, kind, key)
            .unwrap_or_else(|| WidgetId::child(&self.path, Segment::Node(kind, key.into())));
        self.declarations.push(Declaration {
            id: id.clone(),
            node: Node {
                label: reconcile::Label::stage(&mut self.labels, label),
                parent: self.parent.clone(),
                metadata: metadata::Metadata::new(self.order),
            },
        });
        self.order += 1;
        id
    }
}

/// Reason a scene declaration was rejected before changing the live hierarchy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReconcileError {
    /// Two declarations produced the same scoped identity.
    DuplicateId(WidgetId),
    /// The requested update target is absent from this scene.
    UnknownWidget(WidgetId),
    /// A subtree update targeted a leaf.
    NotContainer(WidgetId),
    /// A declaration falls outside the subtree being updated.
    OutsideScope(WidgetId),
}
impl fmt::Display for ReconcileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateId(id) => write!(f, "duplicate widget identity: {id:?}"),
            Self::UnknownWidget(id) => write!(f, "unknown widget identity: {id:?}"),
            Self::NotContainer(id) => write!(f, "widget is not a container: {id:?}"),
            Self::OutsideScope(id) => {
                write!(f, "widget declared outside the updated container: {id:?}")
            }
        }
    }
}
impl std::error::Error for ReconcileError {}

/// Counts declarations created/changed and nodes removed by one update. Changing
/// a container's child sequence dirties it but is not a declaration update.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UpdateStats {
    /// New widget identities inserted by this update.
    pub created: usize,
    /// Surviving nodes whose declared data changed.
    pub updated: usize,
    /// Previously mounted widgets absent from the updated scope.
    pub removed: usize,
}

/// Current scene size and underlying storage statistics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneStats {
    /// Number of live widgets, excluding identity-only scopes.
    pub nodes: usize,
    /// Number of archetypes registered in the scene's ECS world.
    pub archetypes: usize,
}

/// Cache key for the identities, parent links and declaration order of a scene.
/// Different scenes have distinct keys, even when they contain the same widgets.
/// Read with [Scene::structure_revision].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StructureRevision {
    scene: bevy_ecs::world::WorldId,
    revision: u64,
}

/// One persistent scene per window. Declaration errors leave it unchanged.
#[derive(Default)]
pub struct Scene {
    world: World,
    entities: HashMap<WidgetId, Entity>,
    // None is the scene root. Only containers and the scene root have entries.
    children: HashMap<Option<WidgetId>, Vec<WidgetId>>,
    focused: Option<WidgetId>,
    modals: Vec<modal::ModalFrame>,
    paint: paint_invalidation::Pending,
    structure_revision: u64,
    reusable: Ui,
}
impl Scene {
    /// Replaces the complete scene declaration. Omitted nodes are removed.
    pub fn update(&mut self, build: impl FnOnce(&mut Ui)) -> Result<UpdateStats, ReconcileError> {
        let mut ui = self.begin_update();
        build(&mut ui);
        self.commit(ui)
    }

    /// Start an empty full declaration with reusable storage and identities
    /// from the last complete update. The returned builder does not borrow
    /// the scene, so it can be populated while reading focus or input state.
    /// Call [Self::commit] to apply it. Dropping it leaves the scene intact.
    #[must_use]
    pub fn begin_update(&mut self) -> Ui {
        std::mem::take(&mut self.reusable)
    }

    /// Release declaration buffers and unused space in the hierarchy
    /// and paint queue. This may visit every container in the scene.
    /// Pending invalidations, widgets and interaction state are preserved.
    pub fn trim_memory(&mut self) {
        self.reusable = Ui::default();
        self.entities.shrink_to_fit();
        self.children.shrink_to_fit();
        for children in self.children.values_mut() {
            children.shrink_to_fit();
        }
        self.paint.trim_memory();
    }

    /// Apply a separately prepared full declaration. The builder may be
    /// populated while reading the previous scene's input and focus state.
    pub fn commit(&mut self, ui: Ui) -> Result<UpdateStats, ReconcileError> {
        self.reconcile(ui, None)
    }

    /// Replaces all descendants of an existing container. The builder starts
    /// inside the container's identity path; do not redeclare the container.
    ///
    /// The container itself, its ancestors and sibling branches are retained.
    /// Omitted descendants are removed, including their focus. Invalid targets
    /// are rejected before calling the builder; duplicate IDs leave the scene
    /// unchanged. Both declaration and deletion work are local to this subtree.
    /// Removing a modal root also closes its scopes and updates scene-wide input
    /// eligibility, paint and saved focus.
    ///
    /// ```
    /// use zest_core::Scene;
    /// let mut scene = Scene::default();
    /// let mut panel = None;
    /// scene.update(|ui| {
    ///     panel = Some(ui.container("panel", |ui| {
    ///         ui.button("save", "Save");
    ///     }));
    ///     ui.button("status", "Ready");
    /// })?;
    /// scene.update_children(&panel.unwrap(), |ui| {
    ///     ui.button("save", "Save changes");
    /// })?;
    /// assert_eq!(scene.stats().nodes, 3); // status survives
    /// # Ok::<(), zest_core::ReconcileError>(())
    /// ```
    pub fn update_children(
        &mut self,
        container: &WidgetId,
        build: impl FnOnce(&mut Ui),
    ) -> Result<UpdateStats, ReconcileError> {
        if !self.entities.contains_key(container) {
            return Err(ReconcileError::UnknownWidget(container.clone()));
        }
        if !container.kind().is_container() {
            return Err(ReconcileError::NotContainer(container.clone()));
        }
        let mut ui = Ui {
            path: container.0.path.to_vec(),
            parent: Some(container.clone()),
            ..Ui::default()
        };
        build(&mut ui);
        self.reconcile(ui, Some(container.clone()))
    }

    /// A constant-time check for changes to the ordered widget hierarchy.
    /// Label, focus, enabled and paint changes preserve the revision. Draining
    /// paint invalidation is independent of this key. Compare for equality
    /// only, and validate style and content separately when caching layout.
    pub fn structure_revision(&self) -> StructureRevision {
        StructureRevision {
            scene: self.world.id(),
            revision: self.structure_revision,
        }
    }

    /// Scene roots in declaration order. Identity scopes do not create nodes.
    pub fn roots(&self) -> &[WidgetId] {
        self.children.get(&None).map_or(&[], Vec::as_slice)
    }

    /// Direct children in declaration order; buttons have no children. Unknown
    /// IDs return `None`, while an existing empty node returns `Some(&[])`.
    pub fn children(&self, id: &WidgetId) -> Option<&[WidgetId]> {
        self.entities.contains_key(id).then(|| {
            self.children
                .get(&Some(id.clone()))
                .map_or(&[][..], Vec::as_slice)
        })
    }
    /// Copy the current interaction flags for a live widget.
    pub fn state(&self, id: &WidgetId) -> Option<WidgetState> {
        self.entities
            .get(id)
            .and_then(|&e| self.world.get::<WidgetState>(e))
            .copied()
    }
    /// Borrow the declared label. An empty label is distinct from an unknown ID.
    pub fn label(&self, id: &WidgetId) -> Option<&str> {
        self.entities
            .get(id)
            .and_then(|&e| self.world.get::<Node>(e))
            .map(|n| n.label.as_str())
    }
    /// Set or clear a node's hover flag and invalidate changed paint.
    /// Return `false` for unknown nodes or when input rules forbid entering hover.
    pub fn set_hovered(&mut self, id: &WidgetId, hovered: bool) -> bool {
        if hovered && !self.input_allowed(id) {
            return false;
        }
        let Some(&entity) = self.entities.get(id) else {
            return false;
        };
        let Some(mut state) = self.world.get_mut::<WidgetState>(entity) else {
            return false;
        };
        if state.hovered() != hovered {
            state.set(WidgetState::HOVERED, hovered);
            self.paint.mark(entity, &mut state);
        }
        true
    }
    /// Unknown, disabled or modal-blocked targets do not disturb the current focus.
    pub fn focus(&mut self, id: &WidgetId) -> bool {
        if !self.input_allowed(id) {
            return false;
        }
        if self.focused.as_ref() == Some(id) {
            return true;
        }
        let Some(&entity) = self.entities.get(id) else {
            return false;
        };
        self.clear_focus();
        let Some(mut state) = self.world.get_mut::<WidgetState>(entity) else {
            return false;
        };
        state.set(WidgetState::FOCUSED, true);
        self.paint.mark(entity, &mut state);
        self.focused = Some(id.clone());
        true
    }
    /// Clear the current focus and cancel any associated keyboard press.
    pub fn clear_focus(&mut self) {
        if let Some(id) = self.focused.take()
            && let Some(&entity) = self.entities.get(&id)
            && let Some(mut state) = self.world.get_mut::<WidgetState>(entity)
        {
            state.set(WidgetState::FOCUSED, false);
            if state.0 & WidgetState::KEY_CAPTURE != 0 {
                state.set(WidgetState::KEY_CAPTURE, false);
                state.set(WidgetState::PRESSED, false);
            }
            self.paint.mark(entity, &mut state);
        }
    }
    /// Borrow the current focus owner's identity, if any.
    pub fn focused(&self) -> Option<&WidgetId> {
        self.focused.as_ref()
    }
    /// Return node and archetype counts for this scene.
    pub fn stats(&self) -> SceneStats {
        SceneStats {
            nodes: self.entities.len(),
            archetypes: self.world.archetypes().len(),
        }
    }
}

#[cfg(test)]
mod availability_tests;
#[cfg(test)]
mod modal_tests;
#[cfg(test)]
mod reconciliation_tests;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reorder_and_conditional_insertion_preserve_identity_and_state() {
        let mut scene = Scene::default();
        let mut saved = None;
        scene
            .update(|ui| {
                ui.push_id("list", |ui| {
                    saved = Some(ui.button("b", "B"));
                });
            })
            .unwrap();
        let id = saved.unwrap();
        let entity = scene.entities[&id];
        scene.focus(&id);
        scene.set_hovered(&id, true);
        scene
            .update(|ui| {
                ui.button("conditional", "Optional");
                ui.push_id("list", |ui| {
                    ui.button("a", "A");
                    ui.button("b", "Renamed");
                });
            })
            .unwrap();
        assert_eq!(scene.entities[&id], entity);
        assert!(scene.state(&id).unwrap().focused());
        assert!(scene.state(&id).unwrap().hovered());
        assert_eq!(scene.label(&id), Some("Renamed"));
    }
    #[test]
    fn duplicate_validation_is_atomic() {
        let mut scene = Scene::default();
        scene
            .update(|ui| {
                ui.button("save", "Original");
            })
            .unwrap();
        let before = scene.stats();
        assert!(matches!(
            scene.update(|ui| {
                ui.button("save", "Changed");
                ui.button("save", "Duplicate");
            }),
            Err(ReconcileError::DuplicateId(_))
        ));
        assert_eq!(scene.stats(), before);
        assert_eq!(
            scene.label(scene.entities.keys().next().unwrap()),
            Some("Original")
        );
    }
    #[test]
    fn flags_do_not_migrate_archetypes_and_deletion_clears_focus() {
        let mut scene = Scene::default();
        let mut saved = None;
        scene
            .update(|ui| {
                saved = Some(ui.button("save", "Save"));
            })
            .unwrap();
        let id = saved.unwrap();
        let entity = scene.entities[&id];
        let archetype = scene.world.entity(entity).archetype().id();
        let stats = scene.stats();
        for hovered in [true, false, true] {
            scene.set_hovered(&id, hovered);
            scene.focus(&id);
        }
        assert_eq!(scene.stats(), stats);
        assert_eq!(scene.world.entity(entity).archetype().id(), archetype);
        assert_eq!(scene.update(|_| {}).unwrap().removed, 1);
        assert_eq!(scene.focused(), None);
        assert_eq!(scene.state(&id), None);
        scene
            .update(|ui| {
                ui.button("save", "Save");
            })
            .unwrap();
        assert_ne!(scene.entities[&id], entity);
        assert!(!scene.state(&id).unwrap().focused());
        assert!(!scene.state(&id).unwrap().hovered());
    }
    #[test]
    fn nested_scopes_are_stable_and_unchanged_updates_are_noops() {
        fn build(ui: &mut Ui) {
            ui.container("left", |ui| {
                ui.button("save", "Save");
            });
            ui.container("right", |ui| {
                ui.button("save", "Save");
            });
            ui.push_id("overlay", |ui| {
                ui.button("save", "Save");
            });
        }
        let mut scene = Scene::default();
        assert_eq!(scene.update(build).unwrap().created, 5);
        assert_eq!(scene.update(build).unwrap(), UpdateStats::default());
    }
}
