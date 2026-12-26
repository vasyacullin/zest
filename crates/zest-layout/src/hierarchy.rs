use super::{LayoutBox, Logical, Rect};
use std::num::NonZeroUsize;

// Store one-based links so both optional indices together cost the same
// as an Option<usize>. Only actual clipping boxes need a port rectangle.
#[derive(Clone, Copy, Debug, Default)]
struct Links {
    parent: Option<NonZeroUsize>,
    // Closest port for this node's children, including the node itself.
    port: Option<NonZeroUsize>,
}

/// One clipping box intersected with the area its ancestors can expose.
#[derive(Debug)]
pub(super) struct ScrollPort {
    pub(super) node: usize,
    pub(super) bounds: Rect<Logical>,
}

impl ScrollPort {
    // Pull the part of this port reachable through its outer ancestors
    // back through its own scroll range, in current snapshot coordinates.
    fn reachable(&self, boxes: &[LayoutBox]) -> Rect<Logical> {
        let port = self.bounds;
        if port.is_empty() {
            return port;
        }
        let scroll = boxes[self.node].scroll;
        Rect::from_xywh(
            port.origin.x - scroll.offset.x,
            port.origin.y - scroll.offset.y,
            port.size.width + scroll.max_offset.x,
            port.size.height + scroll.max_offset.y,
        )
    }
}

/// Preorder parent links and the reachable scrollports of one snapshot.
#[derive(Debug, Default)]
pub(super) struct Hierarchy {
    links: Vec<Links>,
    ports: Vec<ScrollPort>,
}

impl Hierarchy {
    pub(super) fn reset(&mut self, nodes: usize) {
        self.links.clear();
        self.links.reserve(nodes);
        self.ports.clear();
    }

    pub(super) fn trim_memory(&mut self) {
        self.links.shrink_to_fit();
        self.ports.shrink_to_fit();
    }

    #[cfg(test)]
    pub(super) fn roots(count: usize) -> Self {
        Self {
            links: vec![Links::default(); count],
            ports: Vec::new(),
        }
    }

    pub(super) fn push(
        &mut self,
        parent: Option<usize>,
        clips: bool,
        bounds: Rect<Logical>,
        viewport: Rect<Logical>,
        boxes: &[LayoutBox],
    ) {
        let inherited = parent.and_then(|p| self.links[p].port);
        let port = if clips {
            let reachable =
                inherited.map_or(viewport, |p| self.ports[p.get() - 1].reachable(boxes));
            self.ports.push(ScrollPort {
                node: self.links.len(),
                bounds: bounds
                    .intersection(&reachable)
                    .unwrap_or(Rect::from_xywh(0.0, 0.0, 0.0, 0.0)),
            });
            NonZeroUsize::new(self.ports.len())
        } else {
            inherited
        };
        self.links.push(Links {
            parent: parent.and_then(|p| NonZeroUsize::new(p + 1)),
            port,
        });
    }

    pub(super) fn parent(&self, index: usize) -> Option<usize> {
        self.links[index].parent.map(|p| p.get() - 1)
    }

    pub(super) fn clips_children(&self, index: usize) -> bool {
        self.links[index]
            .port
            .is_some_and(|p| self.ports[p.get() - 1].node == index)
    }

    pub(super) fn ports(&self) -> &[ScrollPort] {
        &self.ports
    }

    pub(super) fn enclosing_port(&self, index: usize) -> Option<&ScrollPort> {
        let port = self.links[self.parent(index)?].port?;
        Some(&self.ports[port.get() - 1])
    }
}
