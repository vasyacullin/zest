use crate::{Node, Scene, WidgetId, WidgetState};

impl Scene {
    // Invoke the visitor in declaration order. Returning false prunes the
    // subtree. Only input traversal limits the walk to the active modal.
    pub(super) fn visit_preorder<'a>(
        &'a self,
        scope: Option<&'a WidgetId>,
        mut visit: impl FnMut(&'a WidgetId, WidgetState) -> bool,
    ) {
        let mut siblings = scope.map_or_else(|| self.roots(), std::slice::from_ref);
        while let Some((id, rest)) = siblings.split_first() {
            if self.state(id).is_some_and(|state| visit(id, state))
                && id.kind().is_container()
                && let Some(children) = self.children.get(&Some(id.clone()))
                && !children.is_empty()
            {
                siblings = children;
            } else if rest.is_empty() {
                siblings = self.after_sibling_group(id, scope).unwrap_or_default();
            } else {
                siblings = rest;
            }
        }
    }

    // A sibling slice handles the common flat case. On the last sibling use
    // retained parent links and ordinals to resume after the enclosing group.
    // Each edge is followed at most once in each direction, without recursion.
    fn after_sibling_group<'a>(
        &'a self,
        mut id: &'a WidgetId,
        scope: Option<&WidgetId>,
    ) -> Option<&'a [WidgetId]> {
        while Some(id) != scope {
            let node = self.world.get::<Node>(*self.entities.get(id)?)?;
            let parent = node.parent.as_ref()?;
            if Some(parent) == scope {
                break;
            }
            let group = self.world.get::<Node>(*self.entities.get(parent)?)?;
            let siblings = self.children.get(&group.parent)?;
            // Replacing a builder inside a container can restart its ordinal
            // counter. Never resume at the same group in that case.
            let order = group.metadata.order();
            let position = if siblings.get(order) == Some(parent) {
                order
            } else {
                siblings.iter().position(|sibling| sibling == parent)?
            };
            let rest = siblings.get(position + 1..)?;
            if !rest.is_empty() {
                return Some(rest);
            }
            id = parent;
        }
        None
    }
}
