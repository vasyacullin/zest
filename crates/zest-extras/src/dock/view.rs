use super::*;

/// Changes produced while rendering and interacting with a dock.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct DockResponse {
    /// A tab selection changed through the tab bar.
    pub active_changed: bool,
    /// A divider moved or a tab drop changed the arrangement.
    pub layout_changed: bool,
    /// A tab drag is active and awaiting release.
    pub dragging: bool,
}

struct Area {
    pane: PaneId,
    node: zest_widgets::LayoutBox,
    tabs: Vec<(usize, Rect<Logical>)>,
    bar: f64,
}

#[derive(Clone, Copy)]
enum Drop {
    Insert(PaneId, usize),
    Split(PaneId, Edge),
}

const BAR: f64 = 40.0;
const COMPACT_BAR: f64 = 27.0;
type Details<T> = fn(&T) -> (&'static str, String);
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
        if p.y < y + self.bar {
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
                Rect::from_xywh(marker, y + 3.0, 4.0, self.bar - 6.0),
            ));
        }
        let v = (p.y - y - self.bar) / (h - self.bar);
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
    details: Option<Details<T>>,
    close: Option<T>,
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
        let details = self.details;
        let compact = details.is_some();
        let bar = (if compact { COMPACT_BAR } else { BAR }).min(size.height);
        let group = self.groups.get_mut(&pane).unwrap();
        let outer = sized(Panel::column().background(theme.colors.surface), size);
        let outer = if compact {
            outer
        } else {
            outer.radius(theme.radius).border(1.0, theme.colors.border)
        };
        ui.panel_with(pane.0, outer, |ui, id| {
            let mut tabs = Vec::new();
            let mut ids = Vec::new();
            let mut focus = None;
            let mut activate = None;
            let strip = Panel::row()
                .height(bar as f32)
                .gap(2.0)
                .padding_xy(4.0, 0.0)
                .scroll()
                .background(theme.colors.raised)
                .radius(theme.radius);
            let strip = if compact {
                strip
                    .padding_xy(0., 0.)
                    .background(theme.colors.background)
                    .grow()
            } else {
                strip
            };
            let mut render_tabs = |ui: &mut Ui<'_>| {
                ui.panel(strip, |ui| {
                    for (i, tab) in group.tabs.iter().enumerate() {
                        let selected = group.active == i;
                        let title = tab.to_string();
                        let props = SemanticProperties::default()
                            .named(&title)
                            .value(SemanticValue::Selected(selected));
                        let mut panel = Panel::row()
                            .padding_xy(12.0, 0.0)
                            .height(if compact { bar as f32 } else { 32.0 })
                            .radius(if compact {
                                0.
                            } else {
                                (theme.radius - 1.0).max(0.0)
                            });
                        if selected {
                            panel.background = if compact {
                                theme.colors.raised
                            } else {
                                theme.colors.surface
                            };
                        }
                        let (item, _) =
                            ui.region(&title, panel, SemanticRole::Tab, props, |ui, _| {
                                let color = if selected {
                                    if compact {
                                        theme.colors.text
                                    } else {
                                        theme.colors.accent
                                    }
                                } else {
                                    theme.colors.muted
                                };
                                if selected && compact {
                                    ui.panel(
                                        Panel::row()
                                            .fill()
                                            .height(2.)
                                            .absolute(0., 0.)
                                            .background(theme.colors.accent),
                                        |_| {},
                                    );
                                }
                                let label = details.map_or_else(
                                    || title.clone(),
                                    |f| {
                                        let (icon, _) = f(tab);
                                        format!("{icon}  {title}")
                                    },
                                );
                                ui.add(
                                    Label::new(&label)
                                        .named("")
                                        .ellipsize()
                                        .font(Font::new(
                                            if compact {
                                                theme.body.size
                                            } else {
                                                theme.caption.size
                                            },
                                            650,
                                        ))
                                        .color(color),
                                );
                            });
                        let node = ui
                            .previous_layout()
                            .and_then(|l| l.path_to_root(&item.id).next());
                        if let Some(r) =
                            node.and_then(zest_widgets::LayoutBox::local_visible_bounds)
                        {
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
                group.tabs[group.active].clone()
            };
            if let Some(details) = details {
                ui.panel(
                    Panel::row()
                        .height(bar as f32)
                        .background(theme.colors.background),
                    |ui| {
                        let tab = render_tabs(ui);
                        let (_, name) = details(&tab);
                        if close_button(ui, &name, bar as f32) {
                            self.close = Some(tab);
                        }
                    },
                );
            } else {
                let _ = render_tabs(ui);
            }
            if let Some(node) = ui.previous_layout().and_then(|l| l.path_to_root(id).next())
                && node.visible_bounds().is_some()
            {
                self.areas.push(Area {
                    pane,
                    node: node.clone(),
                    tabs,
                    bar,
                });
            }
            let tab = &group.tabs[group.active];
            let room = Size::new(size.width, (size.height - bar).max(0.0));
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

fn close_button(ui: &mut Ui<'_>, name: &str, height: f32) -> bool {
    let response = ui.add(
        Button::new("×")
            .named(name)
            .style(ButtonStyle::Quiet)
            .height(height)
            .width(28.)
            .padding(0.)
            .rounded(0.),
    );
    ui.tooltip(&response, name);
    response.clicked()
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
    /// Compact editor tabs with a 27 px strip and an active-tab close button.
    /// Returns a close request; caller decides how to handle closing the final tab.
    /// The details function returns a visual icon and an accessible close label.
    pub fn show_compact(
        &mut self,
        ui: &mut Ui<'_>,
        key: impl ToString,
        size: Size<Logical>,
        details: Details<T>,
        render: impl FnMut(&mut Ui<'_>, &T, Size<Logical>),
    ) -> (DockResponse, Option<T>) {
        self.show_inner(
            ui,
            key,
            size,
            render,
            &mut WindowFrame::default(),
            Some(details),
        )
    }

    fn show_window(
        &mut self,
        ui: &mut Ui<'_>,
        key: impl ToString,
        size: Size<Logical>,
        render: impl FnMut(&mut Ui<'_>, &T, Size<Logical>),
        window: &mut WindowFrame<T>,
    ) -> DockResponse {
        self.show_inner(ui, key, size, render, window, None).0
    }

    fn show_inner(
        &mut self,
        ui: &mut Ui<'_>,
        key: impl ToString,
        size: Size<Logical>,
        render: impl FnMut(&mut Ui<'_>, &T, Size<Logical>),
        window: &mut WindowFrame<T>,
        details: Option<Details<T>>,
    ) -> (DockResponse, Option<T>) {
        ui.panel_with(key, sized(Panel::column(), size), |ui, id| {
            let mut view = View {
                groups: &mut self.groups,
                render,
                drag: &mut self.drag,
                captured: false,
                released: false,
                areas: Vec::new(),
                response: DockResponse::default(),
                details,
                close: None,
            };
            view.node(ui, &mut self.root, size);
            let View {
                captured,
                released,
                areas,
                mut response,
                close,
                ..
            } = view;
            window.areas = areas;
            if ui.escape_pressed() || (!captured && !released) {
                self.drag = None;
                return (response, close);
            }
            let Some(drag) = self.drag.take() else {
                return (response, close);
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
            (response, close)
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
