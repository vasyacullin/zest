use super::*;

/// Logical content offsets for one clipping node. Ranges include positive
/// descendant overflow, trailing margins and padding. Clipping descendants bound their
/// own overflow; their internal scrolling never expands an ancestor's range.
///
/// ```
/// use zest_core::{Scene, geometry::{Point, Size}};
/// use zest_layout::{LayoutTree, Length, Style};
/// let mut scene = Scene::default();
/// scene.update(|ui| { ui.container("scroll", |ui| { ui.button("content", "Content"); }); })?;
/// let root = scene.roots()[0].clone();
/// let child = scene.children(&root).unwrap()[0].clone();
/// let mut tree = LayoutTree::default();
/// tree.sync(&scene, |id| if id == &root {
///     Style { width: Length::Px(100.0), height: Length::Px(40.0), clip_children: true,
///         scroll_offset: Point::new(0.0, 30.0), ..Default::default() }
/// } else {
///     Style { height: Length::Px(120.0), shrink: 0.0, ..Default::default() }
/// })?;
/// let frame = tree.compute(Size::new(200.0, 200.0))?.snapshot;
/// assert_eq!(frame.scroll(&root).unwrap().max_offset.y, 80.0);
/// assert!(frame.scrollable_boxes().map(|node| &node.id).eq([&root]));
/// assert_eq!(frame.bounds(&child).unwrap().origin.y, -30.0);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollMetrics {
    /// Effective displacement after clamping the requested offset per axis.
    pub offset: Point<Logical>,
    /// Furthest reachable offset, zero for non-clipping nodes.
    pub max_offset: Point<Logical>,
}
impl Default for ScrollMetrics {
    fn default() -> Self {
        Self {
            offset: Point::new(0.0, 0.0),
            max_offset: Point::new(0.0, 0.0),
        }
    }
}

impl ScrollMetrics {
    pub(super) fn clamped(request: Point<Logical>, max_offset: Point<Logical>) -> Self {
        Self {
            offset: Point::new(request.x.min(max_offset.x), request.y.min(max_offset.y)),
            max_offset,
        }
    }
}

// Independently rounded f32 origins, widths and padding can sum to one ULP
// beyond a perfectly fitting parent. Cap the tolerance so a large virtual
// extent cannot hide a real fraction of a pixel.
fn overflow(extent: f64, size: f32) -> f64 {
    let distance = extent - f64::from(size);
    let ulp = f64::from(size.next_up() - size);
    if distance <= ulp.min(0.001) {
        0.0
    } else {
        distance
    }
}

impl LayoutSnapshot {
    /// Iterate in declaration order over boxes with a positive scroll range
    /// on either axis, including offscreen containers. Each appears once.
    /// Check [LayoutBox::contains] before routing pointer input to a box.
    ///
    /// Uses the snapshot's clipping hierarchy, visiting only clipping boxes
    /// and allocating no storage. Boxes remain valid for this snapshot.
    pub fn scrollable_boxes(&self) -> impl DoubleEndedIterator<Item = &LayoutBox> {
        self.0.hierarchy.ports().iter().filter_map(|port| {
            let node = &self.0.boxes[port.node];
            let max = node.scroll.max_offset;
            (max.x > 0. || max.y > 0.).then_some(node)
        })
    }
}

impl LayoutTree {
    pub(super) fn compute_scroll_ranges(&mut self) -> Result<(), LayoutError> {
        // In reverse preorder each slot first accumulates its children's
        // far edges, then becomes the node's final scroll range. The empty
        // maximum also handles children entirely above or left of the parent.
        // Keep only complete ranges if reading geometry fails partway through.
        let mut ranges = std::mem::take(&mut self.scroll_ranges);
        ranges.clear();
        ranges.resize(
            self.order.len(),
            Point::new(f64::NEG_INFINITY, f64::NEG_INFINITY),
        );
        for (i, id) in self.order.iter().enumerate().rev() {
            let entry = &self.entries[id];
            let layout = self
                .tree
                .layout(entry.node)
                .map_err(|error| LayoutError::Engine(error.to_string()))?;
            let width = f64::from(layout.size.width);
            let height = f64::from(layout.size.height);
            let padding = entry.style.padding;
            let right = width.max(ranges[i].x + f64::from(padding.right));
            let bottom = height.max(ranges[i].y + f64::from(padding.bottom));
            if !right.is_finite() || !bottom.is_finite() {
                return Err(LayoutError::InvalidGeometry(id.clone()));
            }
            ranges[i] = if entry.style.clip_children {
                Point::new(
                    overflow(right, layout.size.width),
                    overflow(bottom, layout.size.height),
                )
            } else {
                Point::new(0., 0.)
            };
            if let Some(parent) = entry.parent {
                // Only unclipped overflow propagates. A descendant might
                // already occupy the space reserved for the trailing margin.
                let margin = entry.style.margin;
                let mut x = width + f64::from(margin.right);
                let mut y = height + f64::from(margin.bottom);
                if !entry.style.clip_children {
                    x = x.max(right);
                    y = y.max(bottom);
                }
                let edge = &mut ranges[parent];
                edge.x = edge.x.max(f64::from(layout.location.x) + x);
                edge.y = edge.y.max(f64::from(layout.location.y) + y);
            }
        }
        self.scroll_ranges = ranges;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
