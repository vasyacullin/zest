//! One transient focus scope for the whole cascade. Only indices and display
//! data survive a frame. Application commands may own or borrow arbitrary data.
use super::*;
use crate::input::Action;
use std::time::Duration;

mod layout;
mod rows;

type Item = MenuItem<usize>;
type Headers = [Option<Response>];

impl<A> MenuItem<A> {
    fn indexed(self, actions: &mut Vec<A>) -> Item {
        let command = match self.command {
            Command::Action(action) => {
                let index = actions.len();
                actions.push(action);
                Command::Action(index)
            }
            Command::Submenu(children) => Command::Submenu(
                children
                    .into_iter()
                    .map(|item| item.indexed(actions))
                    .collect(),
            ),
            Command::Separator => Command::Separator,
        };
        let mut item = MenuItem {
            entry: self.entry,
            command,
        };
        // Children were already validated while indexing this tree.
        item.entry.enabled &= match &item.command {
            Command::Action(_) => true,
            Command::Submenu(children) => children.iter().any(|child| child.entry.enabled),
            Command::Separator => false,
        };
        item
    }
}

impl Item {
    fn children(&self) -> Option<&[Item]> {
        match &self.command {
            Command::Submenu(children) => Some(children),
            _ => None,
        }
    }
}

fn indexed<A>(items: impl IntoIterator<Item = MenuItem<A>>) -> (Vec<Item>, Vec<A>) {
    let mut actions = Vec::new();
    let items = items
        .into_iter()
        .map(|item| item.indexed(&mut actions))
        .collect();
    (items, actions)
}

fn step(items: &[Item], from: usize, key: Key) -> Option<usize> {
    let n = items.len();
    let enabled = |item: &Item| item.entry.enabled;
    match key {
        Key::Home => items.iter().position(enabled),
        Key::End => items.iter().rposition(enabled),
        Key::Up | Key::Left => (1..=n)
            .map(|i| (from + n - i) % n)
            .find(|&i| enabled(&items[i])),
        Key::Down | Key::Right => (1..=n)
            .map(|i| (from + i) % n)
            .find(|&i| enabled(&items[i])),
        _ => None,
    }
}

#[derive(Clone, Default)]
struct Trail {
    // Only a permanent menu has a root header. Path indices then refer to
    // expanded rows in the popup itself, one per level.
    root: Option<usize>,
    path: Vec<usize>,
    pointer: Option<Point<Logical>>,
    hover: Option<(usize, usize, Duration)>,
    pressed: Option<usize>,
}

pub(super) struct Open {
    items: Vec<Item>,
    trail: Trail,
    focus: Option<(usize, usize)>,
}

struct Column {
    id: WidgetId,
    viewport: WidgetId,
    depth: usize,
    rows: Vec<Option<WidgetId>>,
    back: Option<WidgetId>,
}

pub(super) struct State {
    open: Open,
    columns: Vec<Column>,
    widths: Vec<f64>,
}

enum Outcome {
    Keep,
    Close,
    Invoke(usize),
}

impl Open {
    fn level(&self, depth: usize) -> &[Item] {
        let mut items = self.items.as_slice();
        if let Some(root) = self.trail.root {
            items = items[root].children().unwrap();
        }
        for &row in &self.trail.path[..depth] {
            items = items[row].children().unwrap();
        }
        items
    }

    fn enter(&mut self, last: bool) {
        let depth = self.trail.path.len();
        let key = if last { Key::End } else { Key::Home };
        self.focus = step(self.level(depth), 0, key).map(|row| (depth, row));
    }

    fn root(&mut self, index: usize, last: bool) -> Outcome {
        self.trail.root = Some(index);
        self.trail.path.clear();
        self.trail.hover = None;
        match self.items[index].command {
            Command::Action(action) => Outcome::Invoke(action),
            Command::Submenu(_) => {
                self.enter(last);
                Outcome::Keep
            }
            Command::Separator => Outcome::Close,
        }
    }

    fn back(&mut self) -> Outcome {
        if let Some(parent) = self.trail.path.pop() {
            self.focus = Some((self.trail.path.len(), parent));
            Outcome::Keep
        } else {
            Outcome::Close
        }
    }

    fn activate(&mut self, depth: usize, row: usize) -> Outcome {
        self.trail.path.truncate(depth);
        match self.level(depth)[row].command {
            Command::Action(action) => Outcome::Invoke(action),
            Command::Submenu(_) => {
                self.trail.path.push(row);
                self.enter(false);
                Outcome::Keep
            }
            Command::Separator => Outcome::Keep,
        }
    }

    fn key(&mut self, kind: Kind, depth: usize, row: usize, key: Key) -> Outcome {
        let (depth, row) = self.focus.unwrap_or((depth, row));
        match key {
            Key::Up | Key::Down | Key::Home | Key::End => {
                self.trail.path.truncate(depth);
                self.focus = step(self.level(depth), row, key).map(|i| (depth, i));
            }
            Key::Right if self.level(depth)[row].children().is_some() => {
                return self.activate(depth, row);
            }
            Key::Left if !self.trail.path.is_empty() => return self.back(),
            Key::Left | Key::Right if kind == Kind::Horizontal => {
                if let Some(root) = step(&self.items, self.trail.root.unwrap(), key) {
                    // Arrow navigation may focus a direct command, never invoke it.
                    if self.items[root].children().is_none() {
                        self.trail.root = Some(root);
                        return Outcome::Close;
                    }
                    return self.root(root, false);
                }
            }
            Key::Left => return Outcome::Close,
            _ => {}
        }
        Outcome::Keep
    }

    fn update(&mut self, ui: &mut Ui<'_>, kind: Kind, headers: &Headers, last: &State) -> Outcome {
        if self.items != last.open.items || ui.build.blurred {
            return Outcome::Close;
        }
        self.trail = last.open.trail.clone();
        let pointer = ui.previous.pointer;
        let moved = self.trail.pointer != pointer;
        self.trail.pointer = pointer;
        if ui.build.escape {
            self.trail.hover = None;
            return self.back();
        }
        let Some(layout) = ui.previous.layout else {
            return Outcome::Close;
        };
        let over = |id: &WidgetId, p| {
            layout
                .path_to_root(id)
                .next()
                .is_some_and(|b| b.contains(p))
        };
        let inside = |p| last.columns.iter().any(|c| over(&c.id, p));
        let header = |p| {
            headers.iter().enumerate().position(|(i, h)| {
                self.items[i].entry.enabled && h.as_ref().is_some_and(|r| over(&r.id, p))
            })
        };
        if let Some(p) = ui.build.press.filter(|&p| !inside(p)) {
            let Some(index) = header(p) else {
                return Outcome::Close;
            };
            if self.trail.root == Some(index) {
                return Outcome::Close;
            }
            if self.items[index].children().is_some() {
                return self.root(index, false);
            }
            self.trail.pressed = Some(index);
        }
        if let Some(index) = self.trail.pressed {
            return match ui.build.menu_release {
                Some(p) if !inside(p) && header(p) == Some(index) => self.root(index, false),
                Some(_) => Outcome::Close,
                None if pointer.is_none() => Outcome::Close,
                None => Outcome::Keep,
            };
        }
        if moved
            && let Some(p) = pointer.filter(|&p| !inside(p))
            && let Some(index) = header(p)
            && self.trail.root != Some(index)
            && self.items[index].children().is_some()
        {
            return self.root(index, false);
        }

        for col in &last.columns {
            if let Some(input) = col.back.as_ref().and_then(|id| ui.build.input.get(id)) {
                if !input.activations.is_empty()
                    || input
                        .actions
                        .iter()
                        .any(|a| matches!(a, Action::Key(Key::Left, _)))
                {
                    self.trail.hover = None;
                    return self.back();
                }
                if let Some(key) = input.actions.iter().find_map(|a| match a {
                    Action::Key(Key::Up | Key::End, _) => Some(Key::End),
                    Action::Key(Key::Down | Key::Home, _) => Some(Key::Home),
                    _ => None,
                }) {
                    self.enter(key == Key::End);
                    return Outcome::Keep;
                }
            }
            for (row, id) in col.rows.iter().enumerate() {
                let Some(input) = id.as_ref().and_then(|id| ui.build.input.get(id)) else {
                    continue;
                };
                if !self.level(col.depth)[row].entry.enabled {
                    continue;
                }
                if !input.activations.is_empty() {
                    self.trail.hover = None;
                    if self.trail.path.get(col.depth) == Some(&row) {
                        self.trail.path.truncate(col.depth);
                        self.focus = Some((col.depth, row));
                        return Outcome::Keep;
                    }
                    return self.activate(col.depth, row);
                }
                for action in &input.actions {
                    if let Action::Key(
                        key @ (Key::Up | Key::Down | Key::Left | Key::Right | Key::Home | Key::End),
                        _,
                    ) = action
                    {
                        self.trail.hover = None;
                        let outcome = self.key(kind, col.depth, row, *key);
                        if !matches!(outcome, Outcome::Keep) {
                            return outcome;
                        }
                    }
                }
                if self.focus.is_some() {
                    return Outcome::Keep;
                }
            }
        }
        // A short dwell lets the pointer travel diagonally into a child
        // across adjacent rows. A stationary mouse cannot undo a key press.
        let target = pointer
            .filter(|_| moved || self.trail.hover.is_some())
            .and_then(|p| {
                last.columns.iter().find_map(|col| {
                    let row = col
                        .rows
                        .iter()
                        .position(|id| id.as_ref().is_some_and(|id| over(id, p)))?;
                    Some((col.depth, row))
                })
            });
        let previous = self.trail.hover.take();
        if let Some((depth, row)) = target
            && ui.previous.captured.is_none()
            && self.level(depth)[row].entry.enabled
            && self.trail.path.get(depth) != Some(&row)
        {
            let branch = self.level(depth)[row].children().is_some();
            if !branch && depth == self.trail.path.len() {
                self.focus = Some((depth, row));
                return Outcome::Keep;
            }
            let now = ui.time();
            let since = previous
                .filter(|&(d, r, _)| (d, r) == (depth, row))
                .map_or(now, |(_, _, time)| time);
            let delay = Duration::from_millis(160).saturating_sub(now.saturating_sub(since));
            if delay.is_zero() {
                self.trail.path.truncate(depth);
                if branch {
                    return self.activate(depth, row);
                }
                self.focus = Some((depth, row));
            } else {
                self.trail.hover = Some((depth, row, since));
                ui.request_repaint_after(delay);
            }
        }
        Outcome::Keep
    }
}

impl Ui<'_> {
    pub(super) fn open_actions<A>(
        &mut self,
        owner: &Response,
        anchor: Anchor,
        items: impl IntoIterator<Item = MenuItem<A>>,
    ) -> (bool, Option<A>) {
        let (items, actions) = indexed(items);
        let last = self
            .previous
            .popup
            .filter(|p| p.owner == owner.id && p.anchor.kind == anchor.kind);
        let Some(rect) = owner
            .rect
            .filter(|_| self.enabled && self.build.nodes.get(&owner.id).is_none_or(|n| n.enabled))
        else {
            return (false, None);
        };
        if !items.iter().any(|item| item.entry.enabled) || self.build.blurred {
            return (false, None);
        }
        let mut open = Open {
            items,
            trail: Trail {
                pointer: self.previous.pointer,
                ..Default::default()
            },
            focus: None,
        };
        let outcome = if let Some(Popup {
            body: PopupBody::Actions(state),
            ..
        }) = last
        {
            open.update(self, anchor.kind, &[], state)
        } else if self.build.escape {
            Outcome::Close
        } else {
            open.enter(owner.key_pressed(Key::Up));
            Outcome::Keep
        };
        if matches!(outcome, Outcome::Keep) {
            self.build.menu = Some(Menu {
                owner: owner.id.clone(),
                anchor,
                rect,
                theme: self.theme(),
                body: MenuBody::Actions(open),
            });
            (true, None)
        } else {
            self.request_repaint();
            (false, take(outcome, actions))
        }
    }

    /// A horizontal menu bar. F10 focuses the first available heading.
    /// Left and Right move between headings. Down or Up opens a submenu
    /// at its first or last available command.
    #[track_caller]
    pub fn menu_bar<A>(&mut self, items: impl IntoIterator<Item = MenuItem<A>>) -> Option<A> {
        self.menu_strip(Kind::Horizontal, items)
    }

    /// A persistent vertical menu. Up and Down move between rows. Right opens
    /// the focused branch, Left returns to the previous level.
    #[track_caller]
    pub fn vertical_menu<A>(&mut self, items: impl IntoIterator<Item = MenuItem<A>>) -> Option<A> {
        self.menu_strip(Kind::Vertical, items)
    }

    #[track_caller]
    fn menu_strip<A>(
        &mut self,
        kind: Kind,
        items: impl IntoIterator<Item = MenuItem<A>>,
    ) -> Option<A> {
        let (items, actions) = indexed(items);
        let horizontal = kind == Kind::Horizontal;
        let (panel, role) = if horizontal {
            (Panel::row().wrap().gap(2.), SemanticRole::MenuBar)
        } else {
            (Panel::column().gap(2.), SemanticRole::Menu)
        };
        let (_, headers) = self.panel_node(&crate::ui::call_site(), panel, None, role, |ui, _| {
            ui.menu_rows(&items, horizontal, None)
        });
        if !self.enabled || self.build.blurred {
            return None;
        }
        if horizontal
            && let Some(header) = headers.iter().flatten().find(|h| h.enabled())
            && self.take_shortcut(Shortcut::function(10))
        {
            self.request_focus(&header.id);
            return None;
        }
        let last = self
            .previous
            .popup
            .filter(|p| p.anchor.kind == kind && headers.iter().flatten().any(|h| h.id == p.owner));
        let mut open = Open {
            items,
            trail: Trail {
                pointer: self.previous.pointer,
                ..Default::default()
            },
            focus: None,
        };
        let outcome = if let Some(Popup {
            body: PopupBody::Actions(state),
            ..
        }) = last
        {
            open.update(self, kind, &headers, state)
        } else {
            let (index, header) = headers.iter().enumerate().find_map(|(i, h)| {
                let h = h.as_ref()?;
                (h.clicked() || h.input.actions.iter().any(|a| matches!(a, Action::Key(..))))
                    .then_some((i, h))
            })?;
            let is_branch = open.items[index].children().is_some();
            let expand = if horizontal {
                header.key_pressed(Key::Up) || header.key_pressed(Key::Down)
            } else {
                header.key_pressed(Key::Right)
            };
            if header.clicked() || (expand && is_branch) {
                open.root(index, horizontal && header.key_pressed(Key::Up))
            } else {
                let mut target = index;
                for action in &header.input.actions {
                    if let Action::Key(key, _) = action
                        && (matches!(key, Key::Home | Key::End)
                            || if horizontal {
                                matches!(key, Key::Left | Key::Right)
                            } else {
                                matches!(key, Key::Down | Key::Up)
                            })
                        && let Some(i) = step(&open.items, target, *key)
                    {
                        target = i;
                    }
                }
                if target != index {
                    self.request_focus(&headers[target].as_ref().unwrap().id);
                }
                return None;
            }
        };
        let active = open.trail.root?;
        let owner = headers[active].as_ref()?;
        if matches!(outcome, Outcome::Keep) {
            self.highlight(owner, &open.items[active]);
            self.build.menu = Some(Menu {
                owner: owner.id.clone(),
                anchor: Anchor {
                    kind,
                    pointer: None,
                },
                rect: owner.rect?,
                theme: self.theme(),
                body: MenuBody::Actions(open),
            });
            None
        } else {
            if last.is_some() {
                self.request_focus(&owner.id);
                self.request_repaint();
            }
            take(outcome, actions)
        }
    }
}

fn take<A>(outcome: Outcome, actions: Vec<A>) -> Option<A> {
    match outcome {
        Outcome::Invoke(i) => actions.into_iter().nth(i),
        _ => None,
    }
}
