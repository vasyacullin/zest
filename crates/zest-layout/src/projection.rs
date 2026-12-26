//! Project retained layout into immutable, shareable snapshots.
use super::*;

/// Keep the most recent frame and one spare. An invalidated frame is
/// unavailable to input but its storage can still serve the next projection.
#[derive(Default)]
pub(super) struct Snapshots {
    current: Option<LayoutSnapshot>,
    spare: Option<LayoutSnapshot>,
    stale: bool,
    empty: Arc<[RoundedClip]>,
}

impl Snapshots {
    pub(super) fn current(&self) -> Option<&LayoutSnapshot> {
        self.current.as_ref().filter(|_| !self.stale)
    }

    pub(super) fn invalidate(&mut self) {
        self.stale = true;
    }

    pub(super) fn trim_memory(&mut self) {
        self.spare = None;
        if self.stale {
            self.current = None;
        } else if let Some(snapshot) = &mut self.current
            && let Some(data) = Arc::get_mut(&mut snapshot.0)
        {
            data.boxes.shrink_to_fit();
            data.hierarchy.trim_memory();
            data.hits.trim_memory();
        }
    }

    fn candidate(&mut self) -> Option<LayoutSnapshot> {
        // Prefer a single allocation when the caller drops each frame
        // immediately. A reference count is only a hint for choosing a slot.
        let mut candidate = self.current.take();
        if candidate
            .as_ref()
            .is_some_and(|s| Arc::strong_count(&s.0) > 1)
        {
            std::mem::swap(&mut candidate, &mut self.spare);
        }
        candidate
    }
}

impl LayoutTree {
    pub(super) fn project(
        &mut self,
        viewport: Size<Logical>,
    ) -> Result<LayoutSnapshot, LayoutError> {
        let snapshot = if let Some(mut cached) = self.snapshots.candidate()
            && let Some(data) = Arc::get_mut(&mut cached.0)
        {
            data.viewport = viewport;
            self.project_boxes(data)?;
            cached
        } else {
            let mut data = SnapshotData {
                viewport,
                boxes: Vec::new(),
                index: Arc::clone(&self.index),
                hierarchy: hierarchy::Hierarchy::default(),
                hits: hit_test::HitIndex::default(),
            };
            self.project_boxes(&mut data)?;
            LayoutSnapshot(Arc::new(data))
        };
        self.snapshots.current = Some(snapshot.clone());
        self.snapshots.stale = false;
        Ok(snapshot)
    }

    fn project_boxes(&mut self, data: &mut SnapshotData) -> Result<(), LayoutError> {
        let viewport = data.viewport;
        let boxes = &mut data.boxes;
        let hierarchy = &mut data.hierarchy;
        let same_order = Arc::ptr_eq(&data.index, &self.index);
        if !same_order {
            data.index.clone_from(&self.index);
        }
        boxes.truncate(self.order.len());
        boxes.reserve(self.order.len() - boxes.len());
        // A descendant holds the same chain as its nearest rounding ancestor.
        // Release those extra handles first so the owner can update in place.
        // Rows with rectangular clips keep both their IDs and empty handles.
        for node in boxes.iter_mut() {
            if !node.rounds_children && !node.rounded_clips.is_empty() {
                node.rounded_clips.clone_from(&self.snapshots.empty);
            }
        }
        hierarchy.reset(self.order.len());
        let mut hits = data.hits.reset(self.order.len());
        let viewport_clip = Rect::from_xywh(0.0, 0.0, viewport.width, viewport.height);
        for (i, (id, &max_offset)) in self.order.iter().zip(&self.scroll_ranges).enumerate() {
            let entry = &self.entries[id];
            let layout = self
                .tree
                .layout(entry.node)
                .map_err(|error| LayoutError::Engine(error.to_string()))?;
            let parent = entry.parent;
            let (x, y, layout_x, layout_y) = parent
                .map(|i| {
                    let parent = &boxes[i];
                    (
                        parent.bounds.origin.x - parent.scroll.offset.x,
                        parent.bounds.origin.y - parent.scroll.offset.y,
                        parent.layout_bounds.origin.x,
                        parent.layout_bounds.origin.y,
                    )
                })
                .unwrap_or((0.0, 0.0, 0.0, 0.0));
            let bounds = Rect::from_xywh(
                x + f64::from(layout.location.x),
                y + f64::from(layout.location.y),
                f64::from(layout.size.width),
                f64::from(layout.size.height),
            );
            if ![
                bounds.origin.x,
                bounds.origin.y,
                bounds.size.width,
                bounds.size.height,
            ]
            .into_iter()
            .all(f64::is_finite)
                || bounds.size.width < 0.0
                || bounds.size.height < 0.0
            {
                self.tree
                    .mark_dirty(self.root)
                    .map_err(|error| LayoutError::Engine(error.to_string()))?;
                return Err(LayoutError::InvalidGeometry(id.clone()));
            }
            let clip = parent.map_or(viewport_clip, |i| {
                let node = &boxes[i];
                if hierarchy.clips_children(i) {
                    node.clip
                        .intersection(&node.transformed_bounds())
                        .unwrap_or(Rect::from_xywh(0.0, 0.0, 0.0, 0.0))
                } else {
                    node.clip
                }
            });
            let inherited = parent.map_or(Affine::IDENTITY, |i| boxes[i].transform);
            let transform = if entry.style.transform == Affine::IDENTITY {
                inherited
            } else {
                let x = bounds.origin.x + bounds.size.width * 0.5;
                let y = bounds.origin.y + bounds.size.height * 0.5;
                Affine::translation(-x, -y)
                    .then(entry.style.transform)
                    .then(Affine::translation(x, y))
                    .then(inherited)
            };
            let transformed = transform != Affine::IDENTITY;
            if transformed && transform.inverse().is_none() {
                return Err(LayoutError::InvalidGeometry(id.clone()));
            }
            if let Some(index) = &mut hits {
                // A reflected box can include its transformed maximum edge.
                // Use the window clip as a conservative envelope for any transform.
                index.push(i, if transformed { clip } else { bounds }, clip);
            }
            let (ancestors, remaining) = boxes.split_at_mut(i);
            let inherited = parent.map_or(&self.snapshots.empty, |p| &ancestors[p].rounded_clips);
            let rounds_children = entry.style.clip_children
                && (entry.style.clip_radius > 0.0 || transformed)
                && !bounds.is_empty();
            let mask = rounds_children
                .then(|| RoundedClip::new(bounds, entry.style.clip_radius).transformed(transform));
            hierarchy.push(
                parent,
                entry.style.clip_children,
                bounds,
                viewport_clip,
                ancestors,
            );
            let layout_bounds = Rect::from_xywh(
                layout_x + f64::from(layout.location.x),
                layout_y + f64::from(layout.location.y),
                bounds.size.width,
                bounds.size.height,
            );
            let scroll = ScrollMetrics::clamped(entry.style.scroll_offset, max_offset);
            if let Some(slot) = remaining.first_mut() {
                if !same_order {
                    slot.id.clone_from(id);
                }
                slot.transform = transform;
                slot.bounds = bounds;
                slot.layout_bounds = layout_bounds;
                slot.scroll = scroll;
                slot.clip = clip;
                slot.rounds_children = rounds_children;
                if let Some(mask) = mask {
                    update_chain(&mut slot.rounded_clips, inherited, mask);
                } else if !Arc::ptr_eq(&slot.rounded_clips, inherited) {
                    slot.rounded_clips.clone_from(inherited);
                }
            } else {
                let rounded_clips =
                    mask.map_or_else(|| Arc::clone(inherited), |clip| clip_chain(inherited, clip));
                boxes.push(LayoutBox {
                    transform,
                    id: id.clone(),
                    bounds,
                    layout_bounds,
                    scroll,
                    clip,
                    rounded_clips,
                    rounds_children,
                });
            }
        }
        Ok(())
    }
}

fn update_chain(chain: &mut Arc<[RoundedClip]>, ancestors: &[RoundedClip], clip: RoundedClip) {
    if chain.len() == ancestors.len() + 1 {
        if let Some(masks) = Arc::get_mut(chain) {
            masks[..ancestors.len()].copy_from_slice(ancestors);
            masks[ancestors.len()] = clip;
            return;
        }
        if chain[ancestors.len()] == clip && &chain[..ancestors.len()] == ancestors {
            return;
        }
    }
    *chain = clip_chain(ancestors, clip);
}

fn clip_chain(ancestors: &[RoundedClip], clip: RoundedClip) -> Arc<[RoundedClip]> {
    ancestors
        .iter()
        .copied()
        .chain(std::iter::once(clip))
        .collect()
}

#[cfg(test)]
mod tests;
