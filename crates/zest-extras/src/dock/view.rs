use super::*;

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct DockResponse {
    pub active_changed: bool,
    pub layout_changed: bool,
    pub dragging: bool,
}

struct Area {
    pane: PaneId,
    node: zest_widgets::LayoutBox,
    tabs: Vec<(usize, Rect<Logical>)>,
}

#[derive(Clone, Copy)]
enum Drop {
    Insert(PaneId, usize),
    Split(PaneId, Edge),
}

const BAR: f64 = 40.0;
mod windows;
pub use windows::DockWindows;
use windows::WindowFrame;

impl Area {
    fn target(&self, p: Point<Logical>) -> Option<(Drop, Rect<Logical>)> {
        // Hit-test the transformed pane and its clip stack in window space.
        // Drop slots and highlight geometry use the original layout coordinates.
        if !self.node.contains(p) {
            return None;
        }
        let p = self.node.local_point(p);
        let b = self.node.bounds;
        let (x, y) = (b.origin.x, b.origin.y);
        let (w, h) = (b.size.width, b.size.height);
        if p.y < y + BAR {
            let before = self
                .tabs
                .iter()
                .find(|(_, r)| p.x < r.origin.x + r.size.width / 2.0);
            let (slot, marker) = match before {
                Some((i, r)) => (*i, r.origin.x),
                None => self
                    .tabs
                    .last()
                    .map_or((0, x), |(i, r)| (i + 1, r.origin.x + r.size.width)),
            };
            let marker = marker.clamp(x, (x + w - 4.0).max(x));
            return Some((
                Drop::Insert(self.pane, slot),
                Rect::from_xywh(marker, y + 3.0, 4.0, BAR - 6.0),
            ));
        }
        let v = (p.y - y - BAR) / (h - BAR);
        let u = (p.x - x) / w;
        let edges = [
            (u, Edge::Left, Rect::from_xywh(x, y, w / 2.0, h)),
            (
                1.0 - u,
                Edge::Right,
                Rect::from_xywh(x + w / 2.0, y, w / 2.0, h),
            ),
            (v, Edge::Top, Rect::from_xywh(x, y, w, h / 2.0)),
            (
                1.0 - v,
                Edge::Bottom,
                Rect::from_xywh(x, y + h / 2.0, w, h / 2.0),
            ),
        ];
        if let Some((distance, edge, preview)) =
            edges.into_iter().min_by(|a, b| a.0.total_cmp(&b.0))
            && distance < 0.23
        {
            return Some((Drop::Split(self.pane, edge), preview));
        }
        Some((Drop::Insert(self.pane, usize::MAX), b))
    }
}

struct View<'a, T, F> {
    groups: &'a mut BTreeMap<PaneId, Group<T>>,
    render: F,
    drag: &'a mut Option<Drag<T>>,
    captured: bool,
    released: bool,
    areas: Vec<Area>,
    response: DockResponse,
}

impl<T: Clone + Eq + ToString, F: FnMut(&mut Ui<'_>, &T, Size<Logical>)> View<'_, T, F> {
    fn node(&mut self, ui: &mut Ui<'_>, node: &mut Layout, size: Size<Logical>) {
        match node {
            Layout::Pane(pane) => self.pane(ui, *pane, size),
            Layout::Split {
                divider,
                first,
                second,
            } => {
                let changed = divider.show(ui, "split", size, |ui, side, available| match side {
                    Side::First => self.node(ui, first, available),
                    Side::Second => self.node(ui, second, available),
                });
                self.response.layout_changed |= changed;
            }
        }
    }

    fn pane(&mut self, ui: &mut Ui<'_>, pane: PaneId, size: Size<Logical>) {
        let theme = ui.theme();
        let group = self.groups.get_mut(&pane).unwrap();
        let outer = sized(Panel::column().background(theme.colors.surface), size)
            .radius(theme.radius)
            .border(1.0, theme.colors.border);
        ui.panel_with(pane.0, outer, |ui, id| {
            let mut tabs = Vec::new();
            let mut ids = Vec::new();
            let mut focus = None;
            let mut activate = None;
            let strip = Panel::row()
                .height(BAR.min(size.height) as f32)
                .gap(2.0)
                .padding_xy(4.0, 0.0)
                .scroll()
                .background(theme.colors.raised)
                .radius(theme.radius);
            ui.panel(strip, |ui| {
                for (i, tab) in group.tabs.iter().enumerate() {
                    let selected = group.active == i;
                    let title = tab.to_string();
                    let props = SemanticProperties::default()
                        .named(&title)
                        .value(SemanticValue::Selected(selected));
                    let mut panel = Panel::row()
                        .padding_xy(12.0, 0.0)
                        .height(32.0)
                        .radius((theme.radius - 1.0).max(0.0));
                    if selected {
                        panel.background = theme.colors.surface;
                    }
                    let (item, _) = ui.region(&title, panel, SemanticRole::Tab, props, |ui, _| {
                        let color = if selected {
                            theme.colors.accent
                        } else {
                            theme.colors.muted
                        };
                        ui.add(
                            Label::new(&title)
                                .named("")
                                .ellipsize()
                                .font(Font::new(theme.caption.size, 650))
                                .color(color),
                        );
                    });
                    let node = ui
                        .previous_layout()
                        .and_then(|l| l.path_to_root(&item.id).next());
                    if let Some(r) = node.and_then(zest_widgets::LayoutBox::local_visible_bounds) {
                        tabs.push((i, r));
                    }
                    let transform = node.map_or(Affine::IDENTITY, |b| b.transform);
                    let window_point = |p| transform.map(p);
                    if item.hovered() {
                        ui.set_cursor(Cursor::Grab);
                    }
                    if let Some(p) = item.press_position().map(window_point) {
                        *self.drag = Some(Drag {
                            tab: tab.clone(),
                            start: p,
                            current: p,
                            active: false,
                        });
                    }
                    let mut dragging = false;
                    if let Some(d) = self.drag.as_mut().filter(|d| d.tab == *tab) {
                        self.captured = item.captured();
                        self.released = item.drag_stopped();
                        if let Some(p) = item.pointer_position().map(window_point) {
                            d.current = p;
                            d.active |= (p.x - d.start.x).hypot(p.y - d.start.y) > 4.0;
                        }
                        dragging = d.active;
                    }
                    if item.clicked() && !dragging {
                        activate = Some(i);
                    }
                    if item.key_pressed(Key::Left) {
                        focus = Some((i + group.tabs.len() - 1) % group.tabs.len());
                    }
                    if item.key_pressed(Key::Right) {
                        focus = Some((i + 1) % group.tabs.len());
                    }
                    if item.key_pressed(Key::Home) {
                        focus = Some(0);
                    }
                    if item.key_pressed(Key::End) {
                        focus = Some(group.tabs.len() - 1);
                    }
                    ids.push(item.id);
                }
            });
            if let Some(node) = ui.previous_layout().and_then(|l| l.path_to_root(id).next())
                && node.visible_bounds().is_some()
            {
                self.areas.push(Area {
                    pane,
                    node: node.clone(),
                    tabs,
                });
            }
            if let Some(i) = focus {
                activate = Some(i);
                ui.request_focus(&ids[i]);
            }
            if let Some(i) = activate
                && i != group.active
            {
                group.active = i;
                self.response.active_changed = true;
                ui.request_repaint();
            }
            let tab = &group.tabs[group.active];
            let room = Size::new(size.width, (size.height - BAR).max(0.0));
            ui.panel_with(
                format!("body:{}", tab.to_string()),
                sized(Panel::column().scroll(), room),
                |ui, _| {
                    (self.render)(ui, tab, room);
                },
            );
        });
    }
}

impl<T: Clone + Eq + ToString> Dock<T> {
    /// Draw each active tab in its assigned area. Drag to a tab strip to insert,
    /// the middle to join, or an edge to split. Escape and lost capture cancel
    /// the gesture. Left/Right and Home/End switch tabs from the keyboard.
    pub fn show(
        &mut self,
        ui: &mut Ui<'_>,
        key: impl ToString,
        size: Size<Logical>,
        render: impl FnMut(&mut Ui<'_>, &T, Size<Logical>),
    ) -> DockResponse {
        self.show_window(ui, key, size, render, &mut WindowFrame::default())
    }
    fn show_window(
        &mut self,
        ui: &mut Ui<'_>,
        key: impl ToString,
        size: Size<Logical>,
        render: impl FnMut(&mut Ui<'_>, &T, Size<Logical>),
        window: &mut WindowFrame<T>,
    ) -> DockResponse {
        ui.panel_with(key, sized(Panel::column(), size), |ui, id| {
            let mut view = View {
                groups: &mut self.groups,
                render,
                drag: &mut self.drag,
                captured: false,
                released: false,
                areas: Vec::new(),
                response: DockResponse::default(),
            };
            view.node(ui, &mut self.root, size);
            let View {
                captured,
                released,
                areas,
                mut response,
                ..
            } = view;
            window.areas = areas;
            if ui.escape_pressed() || (!captured && !released) {
                self.drag = None;
                return response;
            }
            let Some(drag) = self.drag.take() else {
                return response;
            };
            if drag.active {
                let target = window.areas.iter().find_map(|a| a.target(drag.current));
                if released {
                    if target.is_none() {
                        window.outgoing = Some((drag.tab.clone(), drag.current));
                    }
                    if let Some((drop, _)) = target
                        && self.apply_drop(&drag.tab, drop)
                    {
                        response.layout_changed = true;
                        ui.request_repaint();
                    }
                } else {
                    ui.set_cursor(Cursor::Grabbing);
                    response.dragging = true;
                    if let Some((drop, rect)) = target
                        && let Some(bounds) = ui.previous_layout().and_then(|l| l.bounds(id))
                        && self.can_drop(&drag.tab, drop)
                    {
                        let accent = ui.theme().colors.accent;
                        let highlight = sized(Panel::column(), rect.size)
                            .absolute(
                                rect.origin.x - bounds.origin.x,
                                rect.origin.y - bounds.origin.y,
                            )
                            .radius(4.0)
                            .border(2.0, accent)
                            .background(accent.alpha(42));
                        ui.panel(highlight, |_| {});
                    }
                }
            }
            if !released {
                self.drag = Some(drag);
            }
            response
        })
        .1
    }

    fn can_drop(&self, tab: &T, drop: Drop) -> bool {
        match drop {
            Drop::Split(pane, _) => self
                .tabs(pane)
                .is_some_and(|tabs| tabs.len() > 1 || &tabs[0] != tab),
            Drop::Insert(_, _) => true,
        }
    }

    fn apply_drop(&mut self, tab: &T, drop: Drop) -> bool {
        match drop {
            Drop::Insert(pane, slot) => {
                // A gap in the original strip is one position earlier when
                // removing a tab from its left.
                let index = self
                    .tabs(pane)
                    .and_then(|tabs| tabs.iter().position(|t| t == tab));
                let slot = if index.is_some_and(|i| i < slot) {
                    slot - 1
                } else {
                    slot
                };
                self.move_tab(tab, pane, slot).is_ok()
            }
            Drop::Split(pane, edge) => self.split_tab(tab, pane, edge, 0.5).is_ok(),
        }
    }
}
