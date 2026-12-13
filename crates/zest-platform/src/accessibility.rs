//! Optional AccessKit bridge. The desktop host creates one adapter per
//! window. Custom event loops can use [Bridge] with their own platform adapter.
//! Only build updates when accessibility is active. Each update is relative to
//! the preceding one and must be delivered to the same tree in order.
pub use accesskit;
use accesskit::{Action, ActionData, ActionRequest, Node, NodeId, Role, Tree, TreeId, TreeUpdate};
use accesskit_winit::{Adapter, WindowEvent};
use std::collections::HashMap;
use winit::{
    event_loop::{ActiveEventLoop, EventLoopProxy},
    window::Window,
};
use zest_core::semantics::{SemanticNode, SemanticTarget};
use zest_widgets::prelude::*;

mod projection;
#[cfg(test)]
mod tests;
mod text;

const ROOT: NodeId = NodeId(1);

fn allocate(last: &mut u64) -> NodeId {
    *last = (*last)
        .max(ROOT.0)
        .checked_add(1)
        .expect("exhausted accessibility node ids");
    NodeId(*last)
}

pub(crate) struct WindowAdapter {
    pub adapter: Adapter,
    bridge: Bridge,
    active: bool,
}
impl WindowAdapter {
    pub fn new(
        events: &ActiveEventLoop,
        window: &Window,
        proxy: EventLoopProxy<crate::app::Wake>,
    ) -> Self {
        Self {
            adapter: Adapter::with_event_loop_proxy(events, window, proxy),
            bridge: Bridge::default(),
            active: false,
        }
    }
    pub fn publish(&mut self, ctx: &Context, scale: ScaleFactor, title: &str) {
        if self.active {
            self.adapter
                .update_if_active(|| self.bridge.update(ctx, scale, title));
        }
    }
    pub fn handle(
        &mut self,
        event: WindowEvent,
        ctx: &mut Context,
        scale: ScaleFactor,
        title: &str,
    ) -> bool {
        match event {
            WindowEvent::InitialTreeRequested => {
                self.active = true;
                self.bridge.reset();
                self.publish(ctx, scale, title);
            }
            WindowEvent::ActionRequested(request) => {
                return self.active && self.bridge.request(ctx, request);
            }
            WindowEvent::AccessibilityDeactivated => {
                self.active = false;
                self.bridge.reset();
            }
        }
        false
    }
}

/// A window's currently published tree. IDs are opaque and never recycled.
/// Reordering preserves a control's ID. Recreating a key gets a new one.
#[derive(Default)]
pub struct Bridge {
    last: u64,
    ids: HashMap<WidgetId, NodeId>,
    published: HashMap<NodeId, (SemanticTarget, Node)>,
    text: HashMap<NodeId, text::TextRuns>,
    window: Option<Node>,
    scale: ScaleFactor,
}

impl Bridge {
    /// Drop the published tree after deactivation, or before satisfying a new
    /// initial tree request. Outstanding action requests become stale.
    pub fn reset(&mut self) {
        self.ids.clear();
        self.published.clear();
        self.text.clear();
        self.window = None;
    }

    /// Project the last completed frame to physical client coordinates.
    /// Only changed nodes are emitted after the initial update. The current
    /// modal root replaces the window's normal children while a dialog is open.
    pub fn update(&mut self, context: &Context, scale: ScaleFactor, title: &str) -> TreeUpdate {
        self.scale = scale;
        let semantics = context.semantics();
        let modal = semantics.modal_root();
        let roots = modal.map_or_else(|| semantics.roots(), std::slice::from_ref);
        let exposed = || {
            semantics
                .nodes()
                .iter()
                .filter(|n| modal.is_none_or(|root| n.id.is_within(root)))
        };
        let mut ids = HashMap::new();
        for item in exposed() {
            let id = self
                .ids
                .get(&item.id)
                .copied()
                .filter(|i| self.published[i].0.is_live(context.scene()))
                .unwrap_or_else(|| allocate(&mut self.last));
            ids.insert(item.id.clone(), id);
        }
        let mut root = Node::new(Role::Window);
        root.set_label(title);
        root.set_clips_children();
        if let Some(layout) = context.layout() {
            let size = layout.viewport().to_physical(scale);
            root.set_bounds(accesskit::Rect::new(0., 0., size.width, size.height));
        }
        root.set_children(roots.iter().map(|id| ids[id]).collect::<Vec<_>>());
        let mut nodes = Vec::new();
        let tree = self.window.is_none().then(|| {
            let mut tree = Tree::new(ROOT);
            tree.toolkit_name = Some("Zest".into());
            tree.toolkit_version = Some(env!("CARGO_PKG_VERSION").into());
            tree
        });
        if self.window.as_ref() != Some(&root) {
            nodes.push((ROOT, root.clone()));
            self.window = Some(root);
        }
        let mut published = HashMap::with_capacity(ids.len());
        let mut text = HashMap::new();
        for item in exposed() {
            let id = ids[&item.id];
            let mut node = projection::project(context, scale, item, modal == Some(&item.id));
            if !item.children.is_empty() {
                node.set_children(
                    item.children
                        .iter()
                        .map(|child| ids[child])
                        .collect::<Vec<_>>(),
                );
            } else if item.role == SemanticRole::TextField
                && !node.is_hidden()
                && let Some(field) = context.editor_snapshot(&item.id)
                && node.value() == Some(field.text())
                && let Some(runs) = text::TextRuns::update(
                    self.text.remove(&id),
                    &field,
                    scale,
                    || allocate(&mut self.last),
                    &mut nodes,
                )
            {
                runs.attach(&mut node, &field);
                text.insert(id, runs);
            }
            if self.published.get(&id).is_none_or(|(_, old)| old != &node) {
                nodes.push((id, node.clone()));
            }
            published.insert(id, (semantics.target(&item.id).unwrap(), node));
        }
        let focus = context
            .scene()
            .focused()
            .and_then(|id| ids.get(id))
            .copied()
            .unwrap_or(ROOT);
        self.ids = ids;
        self.published = published;
        self.text = text;
        TreeUpdate {
            tree,
            tree_id: TreeId::ROOT,
            focus,
            nodes,
        }
    }

    /// Route an adapter request through the same live-instance checks and
    /// control logic as normalized input. Redraw the window on `true`.
    pub fn request(&self, ctx: &mut Context, request: ActionRequest) -> bool {
        let Some((target, node)) = self.published.get(&request.target_node) else {
            return false;
        };
        let action = request.action;
        if request.target_tree != TreeId::ROOT
            || !node.supports_action(action)
            || !target.input_allowed(ctx.scene())
        {
            return false;
        }
        let key =
            |ctx: &mut Context, key| ctx.focus(target) && ctx.handle_event(Event::key(key, true));
        match action {
            Action::Focus => ctx.focus(target),
            Action::Click => ctx.activate(target),
            Action::SetTextSelection => {
                let Some(ActionData::SetTextSelection(range)) = request.data else {
                    return false;
                };
                let Some(selection) = self
                    .text
                    .get(&request.target_node)
                    .and_then(|runs| runs.selection(range))
                else {
                    return false;
                };
                ctx.editor_snapshot(target.id())
                    .is_some_and(|field| node.value() == Some(field.text()))
                    && ctx.select_text(target, selection)
            }
            Action::ShowContextMenu => ctx.show_context_menu(target),
            Action::Increment => key(ctx, Key::Right),
            Action::Decrement => key(ctx, Key::Left),
            Action::Expand | Action::Collapse if target.id().role() == SemanticRole::TreeItem => {
                key(
                    ctx,
                    if action == Action::Expand {
                        Key::Right
                    } else {
                        Key::Left
                    },
                )
            }
            Action::Expand | Action::Collapse => ctx.activate(target),
            Action::SetValue => match request.data {
                Some(ActionData::NumericValue(n)) => ctx.set_value(target, n),
                Some(ActionData::Value(text)) if target.id().role() == SemanticRole::Slider => {
                    text.parse::<f64>().is_ok_and(|n| ctx.set_value(target, n))
                }
                Some(ActionData::Value(text)) => ctx.replace_text(target, text),
                _ => false,
            },
            Action::ScrollIntoView => ctx.scroll_into_view(target),
            Action::SetScrollOffset
            | Action::ScrollDown
            | Action::ScrollLeft
            | Action::ScrollUp
            | Action::ScrollRight => self.scroll(ctx, target, action, request.data),
            _ => false,
        }
    }

    fn scroll(
        &self,
        ctx: &mut Context,
        target: &SemanticTarget,
        action: Action,
        data: Option<ActionData>,
    ) -> bool {
        let Some(layout) = ctx.layout() else {
            return false;
        };
        let Some(bounds) = layout.bounds(target.id()) else {
            return false;
        };
        let page = matches!(
            data,
            Some(ActionData::ScrollUnit(accesskit::ScrollUnit::Page))
        );
        let amount = |len: f64| {
            if page {
                len
            } else {
                f64::from(ctx.theme.control_height).min(len)
            }
        };
        let delta = match action {
            Action::ScrollDown => Point::new(0., amount(bounds.size.height)),
            Action::ScrollUp => Point::new(0., -amount(bounds.size.height)),
            Action::ScrollLeft => Point::new(-amount(bounds.size.width), 0.),
            Action::ScrollRight => Point::new(amount(bounds.size.width), 0.),
            Action::SetScrollOffset => {
                let Some(ActionData::SetScrollOffset(p)) = data else {
                    return false;
                };
                let Some(metrics) = layout.scroll(target.id()) else {
                    return false;
                };
                if !p.x.is_finite() || !p.y.is_finite() {
                    return false;
                }
                let delta = |v: f64, max, offset| (v / self.scale.get()).clamp(0., max) - offset;
                Point::new(
                    delta(p.x, metrics.max_offset.x, metrics.offset.x),
                    delta(p.y, metrics.max_offset.y, metrics.offset.y),
                )
            }
            _ => return false,
        };
        ctx.scroll(target, delta)
    }
}
