use super::*;
use std::ops::Range;
use zest_core::geometry::Point;

// Short scenes are cheaper to walk directly. Larger ones retain at most
// one envelope per GROUP boxes and skip runs outside their clips.
const MIN_BOXES: usize = 64;
const GROUP: usize = 16;

#[derive(Debug)]
struct HitGroup {
    range: Range<usize>,
    // Keep the exact far edges. Converting the union to origin + size can
    // round a fractional maximum inward when the minimum is far away.
    min: Point<Logical>,
    max: Point<Logical>,
}

impl HitGroup {
    fn contains(&self, p: Point<Logical>) -> bool {
        p.y >= self.min.y && p.y < self.max.y && p.x >= self.min.x && p.x < self.max.x
    }
}

#[derive(Debug, Default)]
pub(super) struct HitIndex {
    groups: Vec<HitGroup>,
}

impl HitIndex {
    pub(super) fn reset(&mut self, len: usize) -> Option<&mut Self> {
        self.groups.clear();
        (len >= MIN_BOXES).then_some(self)
    }

    pub(super) fn trim_memory(&mut self) {
        self.groups.shrink_to_fit();
    }

    pub(super) fn push(&mut self, i: usize, rect: Rect<Logical>, clip: Rect<Logical>) {
        let min = rect.origin;
        let max = Point::new(min.x + rect.size.width, min.y + rect.size.height);
        if min.y >= clip.origin.y + clip.size.height
            || max.y <= clip.origin.y
            || min.x >= clip.origin.x + clip.size.width
            || max.x <= clip.origin.x
        {
            return;
        }
        if let Some(group) = self.groups.last_mut()
            && i - group.range.start < GROUP
        {
            group.range.end = i + 1;
            group.min.x = group.min.x.min(min.x);
            group.min.y = group.min.y.min(min.y);
            group.max.x = group.max.x.max(max.x);
            group.max.y = group.max.y.max(max.y);
        } else {
            self.groups.push(HitGroup {
                range: i..i + 1,
                min,
                max,
            });
        }
    }
}

impl LayoutSnapshot {
    /// Returns the last accepted box in snapshot declaration order containing a
    /// logical point, clipped to the viewport. Paint in snapshot order to share
    /// the same layering. Minimum edges belong to a box, maximum edges do not.
    /// Calls `accepts` on containing boxes in reverse declaration order until
    /// one is accepted. Rectangular and rounded clips and inverse transforms
    /// are applied before calling the predicate.
    ///
    /// This uses the geometry of this snapshot. Recompute after layout changes.
    pub fn hit_test(
        &self,
        point: Point<Logical>,
        mut accepts: impl FnMut(&WidgetId) -> bool,
    ) -> Option<&WidgetId> {
        let viewport = self.viewport();
        if !Rect::from_xywh(0.0, 0.0, viewport.width, viewport.height).contains(point) {
            return None;
        }
        let boxes = self.boxes();
        let mut scan = |range: Range<usize>| {
            boxes[range]
                .iter()
                .rev()
                .find(|node| node.contains(point) && accepts(&node.id))
                .map(|node| &node.id)
        };
        if boxes.len() < MIN_BOXES {
            return scan(0..boxes.len());
        }
        self.0
            .hits
            .groups
            .iter()
            .rev()
            .filter(|group| group.contains(point))
            .find_map(|group| scan(group.range.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn snapshot(
        bounds: [Rect<Logical>; 2],
        viewport: Size<Logical>,
    ) -> (LayoutSnapshot, WidgetId, WidgetId) {
        let mut scene = Scene::default();
        let (mut a, mut b) = (None, None);
        scene
            .update(|ui| {
                a = Some(ui.button("a", "A"));
                b = Some(ui.button("b", "B"));
            })
            .unwrap();
        let (a, b) = (a.unwrap(), b.unwrap());
        let snapshot = LayoutSnapshot(Arc::new(SnapshotData {
            viewport,
            boxes: vec![
                LayoutBox {
                    transform: Affine::IDENTITY,
                    id: a.clone(),
                    bounds: bounds[0],
                    rounded_clips: Arc::from([]),
                    rounds_children: false,
                    layout_bounds: bounds[0],
                    scroll: ScrollMetrics::default(),
                    clip: Rect::from_xywh(0.0, 0.0, viewport.width, viewport.height),
                },
                LayoutBox {
                    transform: Affine::IDENTITY,
                    id: b.clone(),
                    bounds: bounds[1],
                    rounded_clips: Arc::from([]),
                    rounds_children: false,
                    layout_bounds: bounds[1],
                    scroll: ScrollMetrics::default(),
                    clip: Rect::from_xywh(0.0, 0.0, viewport.width, viewport.height),
                },
            ],
            index: Arc::new(HashMap::from([(a.clone(), 0), (b.clone(), 1)])),
            hierarchy: hierarchy::Hierarchy::roots(2),
            hits: HitIndex::default(),
        }));
        (snapshot, a, b)
    }

    fn detached_box() -> LayoutBox {
        let bounds = Rect::from_xywh(0.0, 0.0, 20.0, 20.0);
        let (frame, _, _) = snapshot([bounds; 2], bounds.size);
        frame.boxes()[0].clone()
    }

    #[test]
    fn detached_box_rejects_singular_or_nonfinite_transforms() {
        let mut node = detached_box();
        for transform in [
            Affine::scale(0.0, 1.0),
            Affine::new([1.0, 1.0, 2.0, 2.0, 0.0, 0.0]),
            Affine::translation(f64::NAN, 0.0),
            Affine::scale(f64::INFINITY, 1.0),
            Affine::scale(f64::MAX, f64::MAX),
        ] {
            node.transform = transform;
            assert!(node.local_clip().is_empty());
            assert_eq!(node.local_visible_bounds(), None);
            assert_eq!(node.visible_bounds(), None);
            assert!(!node.contains(Point::new(5.0, 5.0)));
        }
    }

    #[test]
    fn detached_box_cannot_hit_when_a_diagonal_collapses_to_a_line() {
        let mut node = detached_box();
        node.transform = Affine::new([1.0, 1.0, 2.0, 2.0, 0.0, 0.0]);
        let point = Point::new(5.0, 5.0);
        assert!(node.transformed_bounds().contains(point));
        assert!(!node.contains(point));
    }

    #[test]
    fn detached_box_tolerates_an_absent_child_mask() {
        let mut node = detached_box();
        node.rounds_children = true;
        assert!(node.ancestor_clips().is_empty());
        let parent = RoundedClip::new(node.bounds, 5.0);
        node.rounded_clips = Arc::from([parent, RoundedClip::new(node.bounds, 2.0)]);
        assert_eq!(node.ancestor_clips(), &[parent]);
        node.rounds_children = false;
        assert_eq!(node.ancestor_clips(), &*node.rounded_clips);
    }

    #[test]
    fn detached_box_maps_hits_and_clips_through_a_reflection() {
        let mut node = detached_box();
        node.transform = Affine::scale(-1.0, 1.0).then(Affine::translation(25.0, 0.0));
        assert_eq!(node.local_clip(), Rect::from_xywh(5.0, 0.0, 20.0, 20.0));
        let visible = Rect::from_xywh(5.0, 0.0, 15.0, 20.0);
        assert_eq!(node.visible_bounds(), Some(visible));
        assert_eq!(node.local_visible_bounds(), Some(visible));
        assert_eq!(
            node.local_point(Point::new(8.0, 4.0)),
            Point::new(17.0, 4.0)
        );
        assert!(!node.contains(Point::new(5.0, 4.0)));
        assert!(node.contains(Point::new(5.5, 4.0)));
        assert!(!node.contains(Point::new(20.0, 4.0)));
    }

    #[test]
    fn reverse_paint_order_and_interactivity_filter_choose_one_topmost_box() {
        let (frame, a, b) = snapshot(
            [
                Rect::from_xywh(0.0, 0.0, 80.0, 80.0),
                Rect::from_xywh(20.0, 20.0, 50.0, 50.0),
            ],
            Size::new(100.0, 100.0),
        );
        assert_eq!(frame.hit_test(Point::new(30.0, 30.0), |_| true), Some(&b));
        assert_eq!(
            frame.hit_test(Point::new(30.0, 30.0), |id| id != &b),
            Some(&a)
        );
        assert_eq!(frame.hit_test(Point::new(30.0, 30.0), |_| false), None);
        assert_eq!(frame.hit_test(Point::new(10.0, 10.0), |_| true), Some(&a));
    }
    fn check_hits(frame: &LayoutSnapshot, point: Point<Logical>) {
        let scan = frame
            .boxes()
            .iter()
            .rev()
            .filter(|node| node.contains(point));
        let mut expected = scan.clone().map(|node| &node.id);
        assert!(
            frame
                .hit_test(point, |id| {
                    assert_eq!(expected.next(), Some(id));
                    false
                })
                .is_none()
        );
        assert_eq!(expected.next(), None);
        let top = scan.map(|node| &node.id).find(|id| id.role().focusable());
        assert_eq!(frame.hit_test(point, |id| id.role().focusable()), top);
    }

    #[test]
    fn indexed_hits_preserve_predicate_order_when_recycling_large_and_small_snapshots() {
        let mut scene = Scene::default();
        let mut tree = LayoutTree::default();
        let mut previous = None;
        for (pass, count) in [63, 64, 65, 257, 1, 17, 99, 66].into_iter().enumerate() {
            scene
                .update(|ui| {
                    ui.container("window", |ui| {
                        for i in 1..count {
                            ui.button(((i + pass) % count).to_string(), "Hit");
                        }
                    });
                })
                .unwrap();
            let mut i = 0;
            tree.sync(&scene, |id| {
                if id == &scene.roots()[0] {
                    return Style {
                        width: Length::Px(210.25),
                        height: Length::Px(125.5),
                        clip_children: true,
                        clip_radius: 18.,
                        scroll_offset: Point::new(0., pass as f64 * 7.25),
                        ..Style::default()
                    };
                }
                i += 1;
                let x = (i % 9) as f64 * 22.25;
                let y = (i / 9) as f64 * 13.75;
                Style {
                    absolute: Some(Point::new(x, y)),
                    width: Length::Px(38.25),
                    height: Length::Px(24.5),
                    transform: match i % 31 {
                        0 => Affine::scale(-1., 1.),
                        3 => Affine::new([1., 0.25, -0.5, 1., 2.5, -5.]),
                        _ => Affine::IDENTITY,
                    },
                    ..Style::default()
                }
            })
            .unwrap();
            let size = if pass == 6 {
                Size::new(0., 0.)
            } else {
                Size::new(252., 160.)
            };
            let current = tree.compute(size).unwrap().snapshot;
            tree.trim_memory();
            for frame in std::iter::once(&current).chain(previous.iter()) {
                for node in frame.boxes() {
                    let (x, y) = (node.bounds.origin.x, node.bounds.origin.y);
                    for p in [
                        Point::new(x, y),
                        Point::new(x + node.bounds.size.width, y + 1.),
                        Point::new(x + 3.5, y + node.bounds.size.height),
                        Point::new(x + 15., y + 8.),
                    ] {
                        check_hits(frame, node.transform.map(p));
                    }
                }
            }
            previous = Some(current);
        }
    }

    #[test]
    fn group_maximum_does_not_round_inward_across_a_large_span() {
        let clip = Rect::from_xywh(0., 0., 8., 8.);
        let mut index = HitIndex::default();
        index.push(0, Rect::from_xywh(-1e16, 0., 1e16 + 2., 1.), clip);
        index.push(1, Rect::from_xywh(2.5, 0., 0.25, 1.), clip);
        assert!(index.groups[0].contains(Point::new(2.625, 0.5)));
        assert!(!index.groups[0].contains(Point::new(2.75, 0.5)));
    }

    #[test]
    fn viewport_clips_overflow_and_rejects_nonfinite_points() {
        let (frame, a, _) = snapshot(
            [
                Rect::from_xywh(-20.0, -20.0, 200.0, 200.0),
                Rect::from_xywh(0.0, 0.0, 0.0, 20.0),
            ],
            Size::new(100.0, 100.0),
        );
        assert_eq!(frame.hit_test(Point::new(0.0, 0.0), |_| true), Some(&a));
        for point in [
            Point::new(-0.1, 0.0),
            Point::new(100.0, 50.0),
            Point::new(50.0, 100.0),
            Point::new(f64::NAN, 0.0),
            Point::new(0.0, f64::INFINITY),
        ] {
            assert!(frame.hit_test(point, |_| true).is_none());
        }
        let (empty, _, _) = snapshot(
            [Rect::from_xywh(0.0, 0.0, 20.0, 20.0); 2],
            Size::new(0.0, 0.0),
        );
        assert!(empty.hit_test(Point::new(0.0, 0.0), |_| true).is_none());
    }
    #[test]
    fn adjacent_fractional_edges_have_one_owner_and_snapshot_clones_are_immutable() {
        let (frame, a, b) = snapshot(
            [
                Rect::from_xywh(0.0, 0.0, 10.25, 20.0),
                Rect::from_xywh(10.25, 0.0, 10.25, 20.0),
            ],
            Size::new(20.5, 20.0),
        );
        let clone = frame.clone();
        assert_eq!(frame.hit_test(Point::new(10.249, 0.0), |_| true), Some(&a));
        assert_eq!(frame.hit_test(Point::new(10.25, 0.0), |_| true), Some(&b));
        assert!(frame.hit_test(Point::new(20.5, 0.0), |_| true).is_none());
        assert!(frame.same_snapshot(&clone));
        assert_eq!(clone.hit_test(Point::new(10.25, 0.0), |_| true), Some(&b));
    }
}
