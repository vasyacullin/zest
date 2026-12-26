use super::*;
use zest_core::geometry::Point;

impl LayoutSnapshot {
    /// Returns the last accepted box in snapshot declaration order containing a
    /// logical point, clipped to the viewport. Paint in snapshot order to share
    /// the same layering. Minimum edges belong to a box, maximum edges do not.
    /// The predicate selects interactive/enabled IDs; containers can be excluded.
    /// Uses this immutable snapshot only: compute current geometry before input.
    /// Includes all rectangular and rounded clips. Transforms are inverted before local hit testing.
    pub fn hit_test(
        &self,
        point: Point<Logical>,
        mut accepts: impl FnMut(&WidgetId) -> bool,
    ) -> Option<&WidgetId> {
        let viewport = self.viewport();
        if !Rect::from_xywh(0.0, 0.0, viewport.width, viewport.height).contains(point) {
            return None;
        }
        self.boxes()
            .iter()
            .rev()
            .find(|node| node.contains(point) && accepts(&node.id))
            .map(|node| &node.id)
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
