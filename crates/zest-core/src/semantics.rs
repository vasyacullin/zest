//! Semantic observations, queries and instance-bound focus/event targets.
//! Platform accessibility bridges, custom roles and additional actions are separate.
use crate::{Node, Scene, WidgetId};
use bevy_ecs::{entity::Entity, world::WorldId};
use std::{collections::HashMap, fmt, sync::Arc};
mod diff;
pub use diff::SemanticChanges;
mod target;
pub use target::SemanticTarget;

/// Purpose of a node as exposed to input, inspection and accessibility adapters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SemanticRole {
    /// A container for related controls.
    Group,
    /// Tabular data arranged in rows and columns.
    Table,
    /// An interactive row of a table.
    Row,
    /// A hierarchical collection of items.
    Tree,
    /// An entry in a tree, optionally expandable.
    TreeItem,
    /// Selects one page in a set of tabbed views.
    Tab,
    /// Triggers a discrete action.
    Button,
    /// Displays a text caption.
    Label,
    /// Introduces a section of content.
    Heading,
    /// An independently checkable option.
    Checkbox,
    /// A control for turning a setting on or off.
    Switch,
    /// One choice in a mutually exclusive group.
    Radio,
    /// An item with a selection state, such as a list entry.
    Selectable,
    /// A choice control with an expandable list of options.
    ComboBox,
    /// A strip of top-level menus.
    MenuBar,
    /// A collection of menu items.
    Menu,
    /// An actionable entry inside a menu.
    MenuItem,
    /// A control that reveals or hides related content.
    Disclosure,
    /// Adjusts a numeric value within a range.
    Slider,
    /// Reports progress within a range.
    ProgressBar,
    /// A control for editing text.
    TextField,
    /// A divider between regions or groups of controls.
    Separator,
    /// An image with a semantic description.
    Image,
    /// A custom drawing surface without default keyboard interaction.
    Canvas,
    /// A focusable custom drawing surface that can receive input.
    InteractiveCanvas,
}
impl SemanticRole {
    /// Default keyboard traversal and primary input eligibility.
    pub fn focusable(self) -> bool {
        matches!(
            self,
            Self::Button
                | Self::Row
                | Self::TreeItem
                | Self::Tab
                | Self::Checkbox
                | Self::Switch
                | Self::Radio
                | Self::Selectable
                | Self::ComboBox
                | Self::MenuItem
                | Self::Disclosure
                | Self::Slider
                | Self::TextField
                | Self::InteractiveCanvas
        )
    }
}

/// Persistent control data, independent of the published name and input flags.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SemanticValue {
    /// On or off state of a checkable control.
    Checked(bool),
    /// Partial selection in a checkable group.
    Mixed,
    /// Position and interaction state of one hierarchical item.
    TreeItem {
        /// Nesting level, with root items at level one.
        level: usize,
        /// Whether this item is selected.
        selected: bool,
        /// Branch state, or `None` when the item is a leaf.
        expanded: Option<bool>,
    },
    /// Whether this item is selected in its collection.
    Selected(bool),
    /// Selection and popup state of a choice control.
    Choice {
        /// Published label of the selected option, if any.
        selected: Option<String>,
        /// Whether the list of options is open.
        expanded: bool,
    },
    /// Whether the associated content is expanded.
    Expanded(bool),
    /// Textual value exposed to semantic queries and platform adapters.
    Text(String),
    /// Numeric value together with its inclusive bounds.
    Range(SemanticRange),
}

/// Finite, ordered numeric data for sliders and progress indicators.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SemanticRange {
    min: f64,
    max: f64,
    current: f64,
}
// All constructors exclude NaN.
impl Eq for SemanticRange {}
impl SemanticRange {
    /// Construct a range only when both limits are finite and `current` lies
    /// between them, including the endpoints. Equal limits are allowed.
    ///
    /// ```
    /// use zest_core::semantics::SemanticRange;
    ///
    /// assert!(SemanticRange::new(0., 100., 100.).is_some());
    /// assert!(SemanticRange::new(0., 100., 120.).is_none());
    /// assert!(SemanticRange::new(0., 100., f64::NAN).is_none());
    /// ```
    pub fn new(min: f64, max: f64, current: f64) -> Option<Self> {
        (min.is_finite() && max.is_finite() && (min..=max).contains(&current)).then_some(Self {
            min,
            max,
            current,
        })
    }
    /// Return the inclusive lower bound.
    pub fn min(self) -> f64 {
        self.min
    }
    /// Return the inclusive upper bound.
    pub fn max(self) -> f64 {
        self.max
    }
    /// Return the observed value in the same units as the bounds.
    pub fn current(self) -> f64 {
        self.current
    }
}
/// Optional declaration metadata. None uses the scene label as the semantic
/// name; Some("") explicitly supplies an empty name. Test IDs do not affect
/// WidgetId and may repeat across components; scope queries to disambiguate.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[must_use]
pub struct SemanticProperties {
    /// Optional accessible name overriding the widget label.
    pub name: Option<String>,
    /// Additional context or usage instructions for the control.
    pub description: Option<String>,
    /// Application-defined selector independent of the widget's identity.
    pub test_id: Option<String>,
    /// Typed value exposed to semantic consumers.
    pub value: Option<SemanticValue>,
}
impl SemanticProperties {
    /// Override the semantic name, including with an explicitly empty string.
    pub fn named(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
    /// Provide additional information alongside the accessible name.
    pub fn described(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
    /// Set a test selector without changing widget identity.
    pub fn test_id(mut self, id: impl Into<String>) -> Self {
        self.test_id = Some(id.into());
        self
    }
    /// Publish a value independently of the node's label.
    pub fn value(mut self, value: SemanticValue) -> Self {
        self.value = Some(value);
        self
    }
}
// The common checkbox states live directly in the declaration and the
// retained node. Only controls with additional metadata need a box.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) enum Properties {
    #[default]
    Empty,
    Checked(bool),
    Mixed,
    Selected(bool),
    Expanded(bool),
    Full(Box<SemanticProperties>),
}

impl From<SemanticProperties> for Properties {
    fn from(properties: SemanticProperties) -> Self {
        if let SemanticProperties {
            name: None,
            description: None,
            test_id: None,
            value,
        } = &properties
        {
            match value {
                None => return Self::Empty,
                Some(SemanticValue::Checked(on)) => return Self::Checked(*on),
                Some(SemanticValue::Mixed) => return Self::Mixed,
                Some(SemanticValue::Selected(on)) => return Self::Selected(*on),
                Some(SemanticValue::Expanded(on)) => return Self::Expanded(*on),
                _ => {}
            }
        }
        Self::Full(Box::new(properties))
    }
}

impl Properties {
    fn snapshot(&self) -> SemanticProperties {
        let value = match self {
            Self::Empty => return SemanticProperties::default(),
            Self::Checked(on) => SemanticValue::Checked(*on),
            Self::Mixed => SemanticValue::Mixed,
            Self::Selected(on) => SemanticValue::Selected(*on),
            Self::Expanded(on) => SemanticValue::Expanded(*on),
            Self::Full(properties) => return (**properties).clone(),
        };
        SemanticProperties::default().value(value)
    }
}

/// Interaction state captured when the semantic snapshot was taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SemanticState {
    /// Effective availability after accounting for disabled ancestors.
    pub enabled: bool,
    /// Whether this node held keyboard focus.
    pub focused: bool,
    /// Whether the scene marked this node as hovered.
    pub hovered: bool,
    /// Whether the node showed a pressed gesture.
    pub pressed: bool,
    /// Effective availability and membership in the innermost modal scope.
    /// Geometry/visibility is not included; combine with current layout bounds.
    pub input_allowed: bool,
}
/// One observed widget, its metadata and links within a [SemanticSnapshot].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SemanticNode {
    /// Scoped identity of the observed widget.
    pub id: WidgetId,
    /// Control kind used for queries and default focus traversal.
    pub role: SemanticRole,
    /// Declared semantic name, or the current scene label when not overridden.
    pub name: String,
    /// Additional description supplied by the declaration, if present.
    pub description: Option<String>,
    /// Optional application-defined test selector.
    pub test_id: Option<String>,
    /// Control data at the time of observation.
    pub value: Option<SemanticValue>,
    /// Direct parent identity, or `None` at the scene root.
    pub parent: Option<WidgetId>,
    /// Direct child identities in declaration order.
    pub children: Vec<WidgetId>,
    /// Interaction flags at the time of observation.
    pub state: SemanticState,
}

/// Exact, case-sensitive filters combined with AND. Missing filters match any
/// value. within includes the scope node itself; an unknown scope matches none.
/// Disabled/modal-blocked nodes are included unless explicitly filtered out.
#[derive(Clone, Copy, Debug, Default)]
pub struct SemanticQuery<'a> {
    role: Option<SemanticRole>,
    name: Option<&'a str>,
    value: Option<&'a SemanticValue>,
    test_id: Option<&'a str>,
    id: Option<&'a WidgetId>,
    scope: Option<&'a WidgetId>,
    enabled: Option<bool>,
    input_allowed: Option<bool>,
}
impl<'a> SemanticQuery<'a> {
    /// Start an unrestricted query that matches every observed node.
    pub fn new() -> Self {
        Self::default()
    }
    /// Require the specified role.
    pub fn role(mut self, role: SemanticRole) -> Self {
        self.role = Some(role);
        self
    }
    /// Match the full published name, including case.
    pub fn named(mut self, name: &'a str) -> Self {
        self.name = Some(name);
        self
    }
    /// Require a matching typed control value.
    pub fn value(mut self, value: &'a SemanticValue) -> Self {
        self.value = Some(value);
        self
    }
    /// Require this exact test selector.
    pub fn test_id(mut self, id: &'a str) -> Self {
        self.test_id = Some(id);
        self
    }
    /// Restrict the query to one scoped widget path.
    pub fn id(mut self, id: &'a WidgetId) -> Self {
        self.id = Some(id);
        self
    }
    /// Search a node and its descendants. An unknown scope yields no matches.
    ///
    /// ```
    /// use zest_core::{Scene, semantics::{FindError, SemanticQuery}};
    ///
    /// let mut scene = Scene::default();
    /// scene.update(|ui| {
    ///     ui.button("save", "Save");
    ///     ui.container("dialog", |ui| { ui.button("save", "Save"); });
    /// })?;
    /// let dialog = scene.roots()[1].clone();
    /// assert!(scene.push_modal(&dialog));
    /// let snapshot = scene.semantic_snapshot();
    /// let save = SemanticQuery::new().named("Save");
    /// assert!(matches!(snapshot.find(save.enabled(true)), Err(FindError::Ambiguous(_))));
    /// let inside = snapshot.find(save.within(&dialog))?;
    /// assert_eq!(snapshot.find(save.input_allowed(true))?.id, inside.id);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn within(mut self, scope: &'a WidgetId) -> Self {
        self.scope = Some(scope);
        self
    }
    /// Filter by effective availability, including inherited disablement.
    /// Use [Self::input_allowed] to account for modal scopes as well.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = Some(enabled);
        self
    }
    /// Filter by the snapshot's enabled and modal rules. A match still requires
    /// a geometry check for positional input.
    pub fn input_allowed(mut self, allowed: bool) -> Self {
        self.input_allowed = Some(allowed);
        self
    }
}
/// A semantic query did not identify exactly one node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FindError {
    /// No observed node satisfied every filter.
    NotFound,
    /// Matching identities in declaration preorder; never silently picks one.
    Ambiguous(Vec<WidgetId>),
}
impl fmt::Display for FindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => f.write_str("semantic query matched no widgets"),
            Self::Ambiguous(ids) => {
                write!(f, "semantic query matched {} widgets: {ids:?}", ids.len())
            }
        }
    }
}
impl std::error::Error for FindError {}

struct SnapshotData {
    nodes: Vec<SemanticNode>,
    index: HashMap<WidgetId, usize>,
    roots: Vec<WidgetId>,
    modal_root: Option<WidgetId>,
    world: WorldId,
    entities: Vec<Entity>,
}
impl fmt::Debug for SnapshotData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SemanticData")
            .field("nodes", &self.nodes)
            .field("roots", &self.roots)
            .field("modal_root", &self.modal_root)
            .finish_non_exhaustive()
    }
}
/// An immutable semantic observation. Clones share owned data, with no borrow of
/// the scene and no ECS entities exposed. Old snapshots remain readable after
/// reconciliation. Private generation stamps support change comparison; returned
/// IDs still identify paths, not action handles. Query a fresh snapshot before
/// input/actions and validate current eligibility and geometry separately.
/// Use SemanticTarget to bind an observed instance for focus/event operations.
/// This is not an OS accessibility tree or an input/activation implementation.
#[derive(Clone, Debug)]
pub struct SemanticSnapshot(Arc<SnapshotData>);
impl SemanticSnapshot {
    /// Borrow all observed nodes in declaration preorder.
    pub fn nodes(&self) -> &[SemanticNode] {
        &self.0.nodes
    }
    /// Borrow the root identities in declaration order.
    pub fn roots(&self) -> &[WidgetId] {
        &self.0.roots
    }
    /// Borrow the innermost modal root captured in this snapshot, if any.
    pub fn modal_root(&self) -> Option<&WidgetId> {
        self.0.modal_root.as_ref()
    }
    /// Look up a node by path in this observation, even if the live scene has changed.
    pub fn node(&self, id: &WidgetId) -> Option<&SemanticNode> {
        self.0.index.get(id).map(|&index| &self.0.nodes[index])
    }
    /// Shared storage identity, rather than equality of observed data.
    pub fn same_snapshot(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
    /// All matches in declaration preorder. This initial query scans the nodes.
    pub fn find_all(&self, query: SemanticQuery<'_>) -> Vec<&SemanticNode> {
        if query.scope.is_some_and(|scope| self.node(scope).is_none()) {
            return Vec::new();
        }
        self.nodes()
            .iter()
            .filter(|node| {
                query.role.is_none_or(|role| role == node.role)
                    && query.name.is_none_or(|name| name == node.name)
                    && query
                        .value
                        .is_none_or(|value| Some(value) == node.value.as_ref())
                    && query
                        .test_id
                        .is_none_or(|id| node.test_id.as_deref() == Some(id))
                    && query.id.is_none_or(|id| id == &node.id)
                    && query.scope.is_none_or(|scope| node.id.is_within(scope))
                    && query
                        .enabled
                        .is_none_or(|enabled| enabled == node.state.enabled)
                    && query
                        .input_allowed
                        .is_none_or(|allowed| allowed == node.state.input_allowed)
            })
            .collect()
    }
    /// Require exactly one match. No matches or ambiguity return a diagnostic
    /// error rather than falling back to the first widget.
    pub fn find(&self, query: SemanticQuery<'_>) -> Result<&SemanticNode, FindError> {
        let matches = self.find_all(query);
        match matches.as_slice() {
            [] => Err(FindError::NotFound),
            [node] => Ok(node),
            _ => Err(FindError::Ambiguous(
                matches.into_iter().map(|node| node.id.clone()).collect(),
            )),
        }
    }
}
impl Scene {
    /// Copy the current hierarchy, role/name and interaction state in declaration
    /// preorder. Buttons map to Button and containers to Group; optional
    /// declaration metadata overrides names and adds descriptions/test IDs. Identity-only
    /// scopes are omitted. Disabled/modal-blocked nodes remain in the tree.
    /// Reads do not consume paint flags or alter input/layout state.
    ///
    /// ```
    /// use zest_core::{Scene, semantics::{SemanticQuery, SemanticRole}};
    /// let mut scene = Scene::default();
    /// scene.update(|ui| { ui.container("toolbar", |ui| { ui.button("save", "Save"); }); })?;
    /// let snapshot = scene.semantic_snapshot();
    /// let save = snapshot.find(SemanticQuery::new().role(SemanticRole::Button).named("Save"))?;
    /// assert!(save.state.enabled && save.state.input_allowed);
    /// assert_eq!(snapshot.node(save.parent.as_ref().unwrap()).unwrap().role, SemanticRole::Group);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn semantic_snapshot(&self) -> SemanticSnapshot {
        let roots = self.roots().to_vec();
        let mut pending: Vec<_> = roots.iter().rev().cloned().collect();
        let mut nodes = Vec::with_capacity(self.entities.len());
        let mut index = HashMap::with_capacity(self.entities.len());
        let mut entities = Vec::with_capacity(self.entities.len());
        while let Some(id) = pending.pop() {
            let entity = self.entities[&id];
            let node = self.world.get::<Node>(entity).unwrap();
            let children = self.children(&id).unwrap().to_vec();
            pending.extend(children.iter().rev().cloned());
            let state = self.state(&id).unwrap();
            let properties = node.semantics.snapshot();
            index.insert(id.clone(), nodes.len());
            entities.push(entity);
            nodes.push(SemanticNode {
                role: id.role(),
                value: properties.value,
                name: properties.name.unwrap_or_else(|| node.label.clone()),
                description: properties.description,
                test_id: properties.test_id,
                parent: node.parent.clone(),
                children,
                state: SemanticState {
                    enabled: state.enabled(),
                    focused: state.focused(),
                    hovered: state.hovered(),
                    pressed: state.pressed(),
                    input_allowed: self.input_allowed(&id),
                },
                id,
            });
        }
        SemanticSnapshot(Arc::new(SnapshotData {
            nodes,
            index,
            roots,
            modal_root: self.modal_root().cloned(),
            world: self.world.id(),
            entities,
        }))
    }
}

#[cfg(test)]
mod properties_tests;
#[cfg(test)]
mod tests;
