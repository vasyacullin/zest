//! Retained Flexbox layout keyed by scene WidgetId. The scene remains
//! window/GPU independent. Synchronization validates every supplied style before
//! changing the layout tree. Computation publishes immutable logical bounds;
//! paint-only scene changes reuse the retained tree, caches and snapshot.
//!
//! ```
//! use zest_core::{Scene, geometry::{Rect, Size}};
//! use zest_layout::{LayoutTree, Length, Style};
//! let mut scene = Scene::default();
//! let mut button = None;
//! scene.update(|ui| button = Some(ui.button("save", "Save")))?;
//! let mut layout = LayoutTree::default();
//! layout.sync(&scene, |_| Style {
//!     width: Length::Px(100.0), height: Length::Px(24.0), ..Default::default()
//! })?;
//! let first = layout.compute(Size::new(400.0, 200.0))?;
//! assert_eq!(first.snapshot.bounds(&button.unwrap()), Some(Rect::from_xywh(0.0, 0.0, 100.0, 24.0)));
//! let cached = layout.compute(Size::new(400.0, 200.0))?;
//! assert!(cached.snapshot.same_snapshot(&first.snapshot));
//! assert!(!cached.stats.performed);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
mod diff;
mod hierarchy;
mod hit_test;
mod projection;
mod reveal;
mod scroll;
mod scroll_chain;
mod scrollbar;
mod semantic_reveal;
mod semantic_view;
mod style;
#[cfg(feature = "text")]
mod text;
pub use diff::LayoutChanges;
pub use reveal::{RevealPlan, ScrollAdjustment};
pub use scroll::ScrollMetrics;
pub use scroll_chain::ScrollPlan;
pub use scrollbar::{ScrollbarGeometry, ScrollbarPart};
pub use semantic_reveal::{SemanticRevealPlan, SemanticScrollAdjustment};
pub use semantic_view::{SemanticView, SemanticViewNode};
use std::{collections::HashMap, fmt, sync::Arc};
pub use style::{Align, Axis, Edges, Grid, GridCell, Justify, Length, Style, Track};
use taffy::{AvailableSpace, NodeId, TaffyTree};
#[cfg(feature = "text")]
pub use text::TextContent;
use zest_core::{
    Scene, StructureRevision, WidgetId,
    geometry::{Affine, Logical, Point, Rect, RoundedClip, Size},
};

/// Failure while validating inputs, measuring content or computing a layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LayoutError {
    /// A widget's style failed validation before synchronization.
    InvalidStyle {
        /// Identity of the widget with the invalid style.
        widget: WidgetId,
        /// Name of the rejected style field.
        field: &'static str,
    },
    /// A viewport dimension is negative, nonfinite or outside the finite `f32` range.
    InvalidViewport,
    /// A widget's computed bounds or composed transform cannot be projected safely.
    InvalidGeometry(WidgetId),
    /// Measured text was supplied for a node with children.
    #[cfg(feature = "text")]
    TextOnContainer(WidgetId),
    /// The text engine could not measure a leaf.
    #[cfg(feature = "text")]
    TextMeasurement {
        /// Identity of the leaf being measured.
        widget: WidgetId,
        /// Diagnostic from the text engine.
        reason: String,
    },
    /// Diagnostic returned by the underlying layout engine.
    Engine(String),
}
impl fmt::Display for LayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidStyle { widget, field } => {
                write!(f, "invalid layout {field} for {widget:?}")
            }
            Self::InvalidViewport => {
                f.write_str("viewport must fit finite nonnegative f32 logical dimensions")
            }
            Self::InvalidGeometry(widget) => {
                write!(
                    f,
                    "nonfinite coordinates or negative computed size for {widget:?}"
                )
            }
            Self::Engine(error) => write!(f, "layout engine: {error}"),
            #[cfg(feature = "text")]
            Self::TextOnContainer(widget) => {
                write!(f, "measured text requires a leaf node: {widget:?}")
            }
            #[cfg(feature = "text")]
            Self::TextMeasurement { widget, reason } => {
                write!(f, "text measurement for {widget:?}: {reason}")
            }
        }
    }
}
impl std::error::Error for LayoutError {}

/// Changes applied by one synchronization of a [LayoutTree] with a scene.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SyncStats {
    /// New scene nodes inserted into the retained layout.
    pub created: usize,
    /// Nodes removed from the previous layout.
    pub removed: usize,
    /// Retained nodes whose style changed, including projection-only changes.
    pub restyled: usize,
    /// Retained nodes whose measured content identity changed.
    pub content_changed: usize,
    /// Updated child lists, including the private viewport root.
    pub children_changed: usize,
}
/// Layout and measurement work performed by one [LayoutTree::compute] call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComputeStats {
    /// Whether the layout engine ran. Scrolling, transforms and clipping can
    /// produce a new snapshot while this flag stays `false`.
    ///
    /// ```
    /// use zest_core::{Scene, geometry::{Affine, Size}};
    /// use zest_layout::{LayoutTree, Length, Style};
    ///
    /// let mut scene = Scene::default();
    /// scene.update(|ui| { ui.button("retry", "Retry"); })?;
    /// let mut tree = LayoutTree::default();
    /// let style = |x| Style {
    ///     width: Length::Px(60.0),
    ///     height: Length::Px(24.0),
    ///     transform: Affine::translation(x, 0.0),
    ///     ..Style::default()
    /// };
    /// let size = Size::new(200.0, 80.0);
    /// tree.sync(&scene, |_| style(0.0))?;
    /// let first = tree.compute(size)?;
    /// tree.sync(&scene, |_| style(12.5))?;
    /// let shifted = tree.compute(size)?;
    /// assert!(!shifted.stats.performed);
    /// assert!(!shifted.snapshot.same_snapshot(&first.snapshot));
    /// assert_eq!(shifted.snapshot.boxes()[0].transformed_bounds().origin.x, 12.5);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub performed: bool,
    /// Calls to intrinsic content measurement; not total Taffy node visits.
    pub measured_leaves: usize,
}
/// Projected geometry of one widget in logical coordinates.
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutBox {
    /// Map the scrolled bounds into the window, including ancestor transforms.
    pub transform: Affine<Logical, Logical>,
    /// Scene identity associated with this box.
    pub id: WidgetId,
    /// Absolute, unrounded logical bounds after ancestor scrolling, relative to
    /// the viewport origin. Used for painting, clipping and hit testing.
    pub bounds: Rect<Logical>,
    /// Absolute bounds before scrolling. Sizes match `bounds`; positions remain
    /// stable when only clip/scroll properties change.
    pub layout_bounds: Rect<Logical>,
    /// Applied content offset and maximum scroll distances for this node.
    pub scroll: ScrollMetrics,
    /// Rectangular intersection of the viewport and ancestor clips.
    pub clip: Rect<Logical>,
    /// Rounded masks for input, child content and scrollbars, outermost first.
    /// Siblings without additional rounding share this allocation.
    pub rounded_clips: Arc<[RoundedClip]>,
    /// Whether the last rounded mask belongs to this node.
    pub rounds_children: bool,
}
impl LayoutBox {
    /// Conservative screen-space extent for accessibility, picking and damage.
    /// A manually supplied transform without a finite inverse has no visible area.
    pub fn visible_bounds(&self) -> Option<Rect<Logical>> {
        if self.transform != Affine::IDENTITY {
            self.transform.inverse()?;
        }
        self.transformed_bounds().intersection(&self.clip)
    }

    /// Conservative local-space culling rectangle. The painter also applies
    /// the exact screen-space masks after transforming the geometry.
    /// An invalid transform yields an empty clip.
    pub fn local_clip(&self) -> Rect<Logical> {
        if self.transform == Affine::IDENTITY {
            return self.clip;
        }
        self.transform.inverse().map_or_else(
            || Rect::from_xywh(0.0, 0.0, 0.0, 0.0),
            |inverse| inverse.map_rect(self.clip),
        )
    }

    /// Intersect the box with the conservative local clip, returning `None`
    /// when the intersection is empty.
    pub fn local_visible_bounds(&self) -> Option<Rect<Logical>> {
        self.bounds.intersection(&self.local_clip())
    }

    /// Effective masks for painting the node's own background and border.
    pub fn ancestor_clips(&self) -> &[RoundedClip] {
        if self.rounds_children
            && let Some((_, ancestors)) = self.rounded_clips.split_last()
        {
            ancestors
        } else {
            &self.rounded_clips
        }
    }

    /// Test a window position against the transformed bounds and all clip masks.
    /// A transform without a finite inverse cannot receive input.
    pub fn contains(&self, point: Point<Logical>) -> bool {
        self.clip.contains(point)
            && self
                .try_local_point(point)
                .is_some_and(|p| self.bounds.contains(p))
            && self.rounded_clips.iter().all(|mask| mask.contains(point))
    }

    /// Map a window point into the coordinate space of [Self::bounds].
    /// If a manually modified box has no inverse, return the supplied point
    /// unchanged. Use [Self::contains] to decide whether to deliver input.
    pub fn local_point(&self, point: Point<Logical>) -> Point<Logical> {
        self.try_local_point(point).unwrap_or(point)
    }

    fn try_local_point(&self, point: Point<Logical>) -> Option<Point<Logical>> {
        if self.transform == Affine::IDENTITY {
            return Some(point);
        }
        Some(self.transform.inverse()?.map(point))
    }

    /// Return the axis-aligned window extent before clipping, including transforms.
    pub fn transformed_bounds(&self) -> Rect<Logical> {
        if self.transform == Affine::IDENTITY {
            return self.bounds;
        }
        self.transform.map_rect(self.bounds)
    }
}
#[derive(Debug)]
struct SnapshotData {
    viewport: Size<Logical>,
    boxes: Vec<LayoutBox>,
    index: Arc<HashMap<WidgetId, usize>>,
    hierarchy: hierarchy::Hierarchy,
    hits: hit_test::HitIndex,
}
/// An immutable computed scene, in parent-before-child declaration order. Old
/// snapshots stay valid after sync/recompute; use the current one for input.
#[derive(Clone, Debug)]
pub struct LayoutSnapshot(Arc<SnapshotData>);
impl LayoutSnapshot {
    /// Return the logical size of the viewport used to compute this snapshot.
    pub fn viewport(&self) -> Size<Logical> {
        self.0.viewport
    }
    /// Borrow the projected boxes in parent-before-child declaration order.
    pub fn boxes(&self) -> &[LayoutBox] {
        &self.0.boxes
    }
    /// Whether this node clips its own descendants, including when its
    /// current contents fit and no scroll is needed.
    pub fn clips_children(&self, id: &WidgetId) -> bool {
        self.0
            .index
            .get(id)
            .is_some_and(|&i| self.0.hierarchy.clips_children(i))
    }
    /// Visit a box and its ancestors up to its root, innermost first.
    /// An unknown widget yields an empty iterator.
    pub fn path_to_root(&self, id: &WidgetId) -> impl Iterator<Item = &LayoutBox> {
        std::iter::successors(self.0.index.get(id).copied(), |&i| {
            self.0.hierarchy.parent(i)
        })
        .map(|i| &self.0.boxes[i])
    }
    /// Map a window point into a widget's layout space. Unknown IDs leave it unchanged.
    pub fn local_point(&self, id: &WidgetId, p: Point<Logical>) -> Point<Logical> {
        self.0
            .index
            .get(id)
            .map_or(p, |&i| self.0.boxes[i].local_point(p))
    }
    /// Look up scrolled logical bounds before applying the widget's transform or clip.
    pub fn bounds(&self, id: &WidgetId) -> Option<Rect<Logical>> {
        self.0
            .index
            .get(id)
            .map(|&index| self.0.boxes[index].bounds)
    }
    /// Conservative border bounds for viewport eligibility. Paint with both
    /// `clip` and `ancestor_clips()` to respect rounded corners.
    pub fn visible_bounds(&self, id: &WidgetId) -> Option<Rect<Logical>> {
        self.0
            .index
            .get(id)
            .and_then(|&index| self.0.boxes[index].visible_bounds())
    }
    /// Return the node's scroll metrics, or `None` if it has no box.
    pub fn scroll(&self, id: &WidgetId) -> Option<ScrollMetrics> {
        self.0
            .index
            .get(id)
            .map(|&index| self.0.boxes[index].scroll)
    }
    /// Check whether both handles share the very same snapshot storage.
    pub fn same_snapshot(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
/// Published geometry and work counters for one [LayoutTree::compute] call.
#[derive(Clone, Debug)]
pub struct ComputedLayout {
    /// Immutable geometry that remains readable across subsequent updates.
    pub snapshot: LayoutSnapshot,
    /// Work performed during this call, including any intrinsic measurements.
    pub stats: ComputeStats,
}
struct Entry {
    node: NodeId,
    style: Style,
    parent: Option<usize>,
    children: Vec<WidgetId>,
    content: NodeContent,
}
impl Entry {
    fn update(
        &mut self,
        tree: &mut TaffyTree<NodeContext>,
        id: &WidgetId,
        style: Style,
        content: NodeContent,
        stats: &mut SyncStats,
    ) -> Result<(), LayoutError> {
        let restyled = self.style != style;
        let geometry_changed = restyled && !self.style.same_layout(style);
        let remeasured = self.content != content;
        if geometry_changed {
            tree.set_style(self.node, style.taffy())
                .map_err(|error| LayoutError::Engine(error.to_string()))?;
        }
        if geometry_changed || remeasured {
            tree.set_node_context(self.node, Some(context(id, style, &content)))
                .map_err(|error| LayoutError::Engine(error.to_string()))?;
        }
        self.style = style;
        self.content = content;
        stats.restyled += usize::from(restyled);
        stats.content_changed += usize::from(remeasured);
        Ok(())
    }
}

fn validate_input(
    id: &WidgetId,
    style: Style,
    _content: &NodeContent,
    _children: &[WidgetId],
) -> Result<(), LayoutError> {
    if let Some(field) = style.invalid_field() {
        return Err(LayoutError::InvalidStyle {
            widget: id.clone(),
            field,
        });
    }
    #[cfg(feature = "text")]
    if !_children.is_empty() && matches!(_content, NodeContent::Text(_)) {
        return Err(LayoutError::TextOnContainer(id.clone()));
    }
    Ok(())
}

struct Declaration {
    id: WidgetId,
    style: Style,
    parent: Option<usize>,
    children: Vec<WidgetId>,
    content: NodeContent,
}
#[derive(Clone, Default, PartialEq)]
enum NodeContent {
    #[default]
    Intrinsic,
    #[cfg(feature = "text")]
    Text(TextContent),
}
struct NodeContext {
    intrinsic: Size<Logical>,
    #[cfg(feature = "text")]
    id: WidgetId,
    #[cfg(feature = "text")]
    content: NodeContent,
}
fn context(_id: &WidgetId, style: Style, _content: &NodeContent) -> NodeContext {
    NodeContext {
        intrinsic: style.intrinsic_size,
        #[cfg(feature = "text")]
        id: _id.clone(),
        #[cfg(feature = "text")]
        content: _content.clone(),
    }
}
/// One retained layout tree per scene/window. Node IDs and Taffy storage stay
/// private. The viewport stacks scene roots in a stretched vertical column.
pub struct LayoutTree {
    tree: TaffyTree<NodeContext>,
    root: NodeId,
    entries: HashMap<WidgetId, Entry>,
    roots: Vec<WidgetId>,
    order: Vec<WidgetId>,
    index: Arc<HashMap<WidgetId, usize>>,
    scroll_ranges: Vec<Point<Logical>>,
    structure: Option<StructureRevision>,
    changes: Vec<(usize, Style, NodeContent)>,
    viewport: Option<Size<Logical>>,
    snapshots: projection::Snapshots,
}
impl Default for LayoutTree {
    fn default() -> Self {
        let mut tree = TaffyTree::new();
        tree.disable_rounding();
        let root = tree
            .new_leaf(Style::default().taffy())
            .expect("new viewport node");
        Self {
            tree,
            root,
            entries: HashMap::new(),
            roots: Vec::new(),
            order: Vec::new(),
            index: Arc::default(),
            scroll_ranges: Vec::new(),
            structure: None,
            changes: Vec::new(),
            viewport: None,
            snapshots: projection::Snapshots::default(),
        }
    }
}
impl LayoutTree {
    /// Count synchronized scene nodes, excluding the internal viewport root.
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    /// Whether the tree has no synchronized scene nodes.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    /// Latest snapshot, or None after a successful sync changes layout inputs.
    pub fn snapshot(&self) -> Option<&LayoutSnapshot> {
        self.snapshots.current()
    }

    /// Drop spare snapshot storage and release excess capacity on memory
    /// pressure. The current snapshot, retained styles and measurement caches
    /// remain valid. Previously returned snapshots keep their own storage.
    pub fn trim_memory(&mut self) {
        self.snapshots.trim_memory();
        self.entries.shrink_to_fit();
        self.roots.shrink_to_fit();
        self.order.shrink_to_fit();
        self.changes.shrink_to_fit();
        self.scroll_ranges.shrink_to_fit();
    }
    /// Projects the whole scene. Styles (including intrinsic leaf sizes) are
    /// supplied by the caller; hover/focus/labels alone do not dirty layout.
    /// Invalid styles or a panicking style callback leave the tree unchanged.
    /// With a stable hierarchy this visits each widget once in declaration
    /// order, staging only changed inputs. An unchanged sync allocates nothing
    /// internally and preserves the last computed snapshot.
    pub fn sync(
        &mut self,
        scene: &Scene,
        mut style: impl FnMut(&WidgetId) -> Style,
    ) -> Result<SyncStats, LayoutError> {
        self.sync_inputs(scene, |id| (style(id), NodeContent::Intrinsic))
    }
    /// Synchronizes styles and optional shaped text. Only leaves may contain
    /// text. Reuse TextContent clones for unchanged text so Taffy retains caches.
    /// Plain sync clears text content and restores intrinsic-size measurement.
    #[cfg(feature = "text")]
    pub fn sync_with_text(
        &mut self,
        scene: &Scene,
        mut input: impl FnMut(&WidgetId) -> (Style, Option<TextContent>),
    ) -> Result<SyncStats, LayoutError> {
        self.sync_inputs(scene, |id| {
            let (style, text) = input(id);
            (
                style,
                text.map_or(NodeContent::Intrinsic, NodeContent::Text),
            )
        })
    }
    fn sync_inputs(
        &mut self,
        scene: &Scene,
        mut input: impl FnMut(&WidgetId) -> (Style, NodeContent),
    ) -> Result<SyncStats, LayoutError> {
        let revision = scene.structure_revision();
        if self.structure == Some(revision) {
            // Keep callbacks transactional. Taking the scratch vector also
            // drops any staged text on error or unwinding.
            let mut changes = std::mem::take(&mut self.changes);
            for (index, id) in self.order.iter().enumerate() {
                let (style, content) = input(id);
                let entry = &self.entries[id];
                if entry.style != style || entry.content != content {
                    validate_input(id, style, &content, &entry.children)?;
                    changes.push((index, style, content));
                }
            }
            let mut stats = SyncStats::default();
            if !changes.is_empty() {
                self.snapshots.invalidate();
                for (index, style, content) in changes.drain(..) {
                    let id = &self.order[index];
                    let entry = self
                        .entries
                        .get_mut(id)
                        .ok_or_else(|| LayoutError::InvalidGeometry(id.clone()))?;
                    if entry.style.clip_children != style.clip_children {
                        self.scroll_ranges.clear();
                    }
                    entry.update(&mut self.tree, id, style, content, &mut stats)?;
                }
            }
            self.changes = changes;
            return Ok(stats);
        }
        let mut declarations = Vec::with_capacity(scene.stats().nodes);
        let mut stack: Vec<_> = scene
            .roots()
            .iter()
            .rev()
            .map(|id| (id.clone(), None))
            .collect();
        while let Some((id, parent)) = stack.pop() {
            let (style, content) = input(&id);
            let children = scene.children(&id).unwrap_or_default();
            validate_input(&id, style, &content, children)?;
            let index = declarations.len();
            stack.extend(
                children
                    .iter()
                    .rev()
                    .map(|child| (child.clone(), Some(index))),
            );
            declarations.push(Declaration {
                id,
                style,
                parent,
                children: children.to_vec(),
                content,
            });
        }
        // The same map identifies removals and serves every immutable snapshot
        // while the hierarchy stays in this order.
        let index: HashMap<_, _> = declarations
            .iter()
            .enumerate()
            .map(|(i, d)| (d.id.clone(), i))
            .collect();
        let removed: Vec<_> = self
            .entries
            .keys()
            .filter(|id| !index.contains_key(*id))
            .cloned()
            .collect();
        let mut stats = SyncStats::default();
        // After validation, all Taffy operations address privately owned nodes.
        for declaration in &declarations {
            match self.entries.get_mut(&declaration.id) {
                Some(entry) => entry.update(
                    &mut self.tree,
                    &declaration.id,
                    declaration.style,
                    declaration.content.clone(),
                    &mut stats,
                )?,
                None => {
                    let node = self
                        .tree
                        .new_leaf_with_context(
                            declaration.style.taffy(),
                            context(&declaration.id, declaration.style, &declaration.content),
                        )
                        .expect("new layout node");
                    self.entries.insert(
                        declaration.id.clone(),
                        Entry {
                            node,
                            style: declaration.style,
                            parent: declaration.parent,
                            children: Vec::new(),
                            content: declaration.content.clone(),
                        },
                    );
                    stats.created += 1;
                }
            }
        }
        for declaration in &declarations {
            let entry = &self.entries[&declaration.id];
            let changed = entry.children != declaration.children;
            if changed {
                let children: Vec<_> = declaration
                    .children
                    .iter()
                    .map(|id| self.entries[id].node)
                    .collect();
                self.tree
                    .set_children(entry.node, &children)
                    .map_err(|error| LayoutError::Engine(error.to_string()))?;
            }
            let entry = self
                .entries
                .get_mut(&declaration.id)
                .ok_or_else(|| LayoutError::InvalidGeometry(declaration.id.clone()))?;
            entry.parent = declaration.parent;
            if changed {
                entry.children.clone_from(&declaration.children);
                stats.children_changed += 1;
            }
        }
        if self.roots != scene.roots() {
            let roots: Vec<_> = scene
                .roots()
                .iter()
                .map(|id| self.entries[id].node)
                .collect();
            self.tree
                .set_children(self.root, &roots)
                .expect("owned layout roots");
            self.roots = scene.roots().to_vec();
            stats.children_changed += 1;
        }
        for id in removed {
            let entry = self.entries.remove(&id).unwrap();
            self.tree
                .remove(entry.node)
                .expect("owned removed layout node");
            stats.removed += 1;
        }
        if stats != SyncStats::default() {
            self.order = declarations.into_iter().map(|d| d.id).collect();
            self.index = Arc::new(index);
            self.scroll_ranges.clear();
            self.snapshots.invalidate();
        }
        self.structure = Some(revision);
        Ok(stats)
    }
    /// Computes an unrounded snapshot, reusing retained Taffy caches. Identical
    /// inputs return the very same snapshot without calling the layout engine.
    /// Clip, transform and scroll changes project retained geometry without
    /// calling Taffy or measuring leaves (`stats.performed == false`). Changing
    /// which nodes clip descendants also recalculates scroll ranges.
    pub fn compute(&mut self, viewport: Size<Logical>) -> Result<ComputedLayout, LayoutError> {
        if !style::valid_size(viewport) {
            return Err(LayoutError::InvalidViewport);
        }
        if let Some(snapshot) = self.snapshot()
            && self.viewport == Some(viewport)
        {
            return Ok(ComputedLayout {
                snapshot: snapshot.clone(),
                stats: ComputeStats::default(),
            });
        }
        self.snapshots.invalidate();
        if self.viewport != Some(viewport) {
            let style = Style {
                width: Length::Px(viewport.width as f32),
                height: Length::Px(viewport.height as f32),
                ..Default::default()
            };
            self.tree
                .set_style(self.root, style.taffy())
                .expect("owned viewport node");
            self.viewport = Some(viewport);
        }
        let mut measured_leaves = 0;
        #[cfg(feature = "text")]
        let mut measurement_error = None;
        let performed = self.tree.dirty(self.root).expect("owned viewport node");
        if performed {
            self.tree
                .compute_layout_with_measure(
                    self.root,
                    taffy::Size {
                        width: AvailableSpace::Definite(viewport.width as f32),
                        height: AvailableSpace::Definite(viewport.height as f32),
                    },
                    |input, _, context, style| {
                        taffy::compute_leaf_layout(
                            input,
                            style,
                            |_, _| 0.0,
                            |known, available| {
                                measured_leaves += 1;
                                let intrinsic = context
                                    .as_ref()
                                    .map_or(Size::new(0.0, 0.0), |context| context.intrinsic);
                                #[cfg(not(feature = "text"))]
                                let _ = available;
                                #[cfg(feature = "text")]
                                if let Some(context) = context
                                    && let NodeContent::Text(text) = &context.content
                                {
                                    use zest_text::raster::MeasureWidth;
                                    if measurement_error.is_some() {
                                        return taffy::Size::ZERO;
                                    }
                                    let width = known.width.map_or_else(
                                        || match available.width {
                                            AvailableSpace::Definite(width) => {
                                                MeasureWidth::Definite(width.max(0.0))
                                            }
                                            AvailableSpace::MinContent => MeasureWidth::MinContent,
                                            AvailableSpace::MaxContent => MeasureWidth::MaxContent,
                                        },
                                        MeasureWidth::Definite,
                                    );
                                    match text.shaped().measure(width) {
                                        Ok(size) => {
                                            return taffy::Size {
                                                width: known.width.unwrap_or(size.width),
                                                height: known.height.unwrap_or(size.height),
                                            };
                                        }
                                        Err(error) => {
                                            measurement_error =
                                                Some(LayoutError::TextMeasurement {
                                                    widget: context.id.clone(),
                                                    reason: error.to_string(),
                                                });
                                            return taffy::Size::ZERO;
                                        }
                                    }
                                }
                                taffy::Size {
                                    width: known.width.unwrap_or(intrinsic.width as f32),
                                    height: known.height.unwrap_or(intrinsic.height as f32),
                                }
                            },
                        )
                    },
                )
                .map_err(|error| LayoutError::Engine(error.to_string()))?;
        }
        #[cfg(feature = "text")]
        if let Some(error) = measurement_error {
            // Fallible text measurement must not leave cached placeholder sizes.
            for entry in self.entries.values() {
                self.tree.mark_dirty(entry.node).expect("owned layout node");
            }
            self.tree
                .mark_dirty(self.root)
                .expect("owned viewport node");
            return Err(error);
        }
        if (performed || self.scroll_ranges.len() != self.order.len())
            && let Err(error) = self.compute_scroll_ranges()
        {
            self.tree
                .mark_dirty(self.root)
                .map_err(|error| LayoutError::Engine(error.to_string()))?;
            return Err(error);
        }
        let snapshot = self.project(viewport)?;
        Ok(ComputedLayout {
            snapshot,
            stats: ComputeStats {
                performed,
                measured_leaves,
            },
        })
    }
}

#[cfg(test)]
mod clip_tests;
#[cfg(test)]
mod tests;
