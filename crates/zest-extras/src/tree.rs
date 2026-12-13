//! Preorder tree data with cached visibility. Hidden subtrees are skipped in
//! one step and scrolling visits only mounted rows.
use crate::table::{navigate, navigation_key};
use std::{collections::HashMap, fmt, hash::Hash};
use zest_widgets::prelude::*;

#[derive(Clone, Debug)]
pub struct TreeItem<K> {
    pub key: K,
    pub label: String,
    /// Roots have depth zero. Children follow their parent in preorder.
    pub depth: usize,
}

impl<K> TreeItem<K> {
    pub fn new(key: K, depth: usize, label: impl Into<String>) -> Self {
        Self {
            key,
            label: label.into(),
            depth,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeError {
    DuplicateKey(usize),
    MissingParent(usize),
}
impl fmt::Display for TreeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateKey(i) => write!(f, "duplicate tree key at item {i}"),
            Self::MissingParent(i) => {
                write!(f, "tree item {i} has no parent at the preceding depth")
            }
        }
    }
}
impl std::error::Error for TreeError {}

struct Node<K> {
    item: TreeItem<K>,
    parent: Option<usize>,
    end: usize,
    open: bool,
}

impl<K> Node<K> {
    fn branch(&self, index: usize) -> bool {
        self.end > index + 1
    }
}

#[derive(Clone, Debug)]
pub struct TreeResponse<K> {
    pub range: ListRange,
    pub selection_changed: bool,
    pub activated: Option<K>,
    pub expansion_changed: Option<K>,
}

/// A tree owns the flattened index and UI state. Keys must also be unique
/// when formatted as text. Updating data preserves state by key.
pub struct Tree<K> {
    name: String,
    nodes: Vec<Node<K>>,
    by_key: HashMap<K, usize>,
    visible: Vec<usize>,
    layout: ListLayout,
    top: Option<ListAnchor<K>>,
    selected: Option<K>,
    focus: Option<K>,
}

impl<K: Eq + Hash + Clone + ToString> Tree<K> {
    const HEIGHT: f32 = 34.0;
    pub fn new(
        name: impl Into<String>,
        items: impl IntoIterator<Item = TreeItem<K>>,
    ) -> Result<Self, TreeError> {
        let mut nodes: Vec<Node<K>> = Vec::new();
        let mut by_key = HashMap::new();
        let mut path: Vec<usize> = Vec::new();
        for (i, item) in items.into_iter().enumerate() {
            if item.depth > path.len() {
                return Err(TreeError::MissingParent(i));
            }
            if by_key.insert(item.key.clone(), i).is_some() {
                return Err(TreeError::DuplicateKey(i));
            }
            while path.len() > item.depth {
                nodes[path.pop().unwrap()].end = i;
            }
            nodes.push(Node {
                item,
                parent: path.last().copied(),
                end: 0,
                open: false,
            });
            path.push(i);
        }
        for i in path {
            nodes[i].end = nodes.len();
        }
        let mut tree = Self {
            name: name.into(),
            nodes,
            by_key,
            visible: Vec::new(),
            layout: ListLayout::fixed(0, Self::HEIGHT).unwrap(),
            top: None,
            selected: None,
            focus: None,
        };
        tree.refresh();
        Ok(tree)
    }

    pub fn selected(&self) -> Option<&K> {
        self.selected.as_ref()
    }
    pub fn visible_count(&self) -> usize {
        self.visible.len()
    }
    pub fn expanded(&self, key: &K) -> Option<bool> {
        let i = *self.by_key.get(key)?;
        self.nodes[i].branch(i).then_some(self.nodes[i].open)
    }

    /// Validate a replacement before changing the live tree. Removed keys lose
    /// selection and expansion. A surviving top row keeps its scroll position.
    pub fn replace(
        &mut self,
        items: impl IntoIterator<Item = TreeItem<K>>,
    ) -> Result<(), TreeError> {
        let mut next = Self::new(self.name.clone(), items)?;
        for node in &mut next.nodes {
            node.open = self.expanded(&node.item.key).unwrap_or(false);
        }
        next.selected = self.selected.take().filter(|k| next.by_key.contains_key(k));
        next.top = self.top.take();
        next.refresh();
        *self = next;
        Ok(())
    }

    fn refresh(&mut self) {
        self.visible.clear();
        let mut i = 0;
        while i < self.nodes.len() {
            let node = &self.nodes[i];
            self.visible.push(i);
            i = if node.open { i + 1 } else { node.end };
        }
        self.layout = ListLayout::fixed(self.visible.len(), Self::HEIGHT).unwrap();
        if let Some(top) = self.top.as_ref() {
            self.layout.restore(top, |k| {
                self.visible.binary_search(self.by_key.get(k)?).ok()
            });
        }
    }

    pub fn set_expanded(&mut self, key: &K, expanded: bool) -> bool {
        let Some(&i) = self.by_key.get(key) else {
            return false;
        };
        if !self.nodes[i].branch(i) || self.nodes[i].open == expanded {
            return false;
        }
        self.nodes[i].open = expanded;
        if !expanded
            && self
                .selected
                .as_ref()
                .and_then(|key| self.by_key.get(key))
                .is_some_and(|selected| (i + 1..self.nodes[i].end).contains(selected))
        {
            self.selected = Some(key.clone());
            self.focus = None;
        }
        self.refresh();
        true
    }

    /// Expand ancestors, select the item and scroll it into view. Pass `focus`
    /// for keyboard navigation, or leave focus on another control such as search.
    pub fn reveal(&mut self, key: &K, focus: bool) -> bool {
        let Some(&index) = self.by_key.get(key) else {
            return false;
        };
        let mut i = index;
        let mut changed = false;
        while let Some(parent) = self.nodes[i].parent {
            changed |= !self.nodes[parent].open;
            self.nodes[parent].open = true;
            i = parent;
        }
        if changed {
            self.refresh();
        }
        let position = self.visible.binary_search(&index).unwrap();
        self.layout.reveal(position);
        self.selected = Some(key.clone());
        self.focus = focus.then(|| key.clone());
        true
    }

    pub fn show(&mut self, ui: &mut Ui<'_>, key: impl ToString, height: f32) -> TreeResponse<K> {
        let props = SemanticProperties::default().named(&self.name);
        let previous = self.selected.clone();
        let mut activate = None;
        let mut toggle = None;
        let mut direction = None;
        let mut go = None;
        let focus = self.focus.take();
        let (_, range) = ui.region(
            key,
            Panel::column().height(height),
            SemanticRole::Tree,
            props,
            |ui, _| {
                self.layout.show(
                    ui,
                    "branches",
                    height,
                    |row| self.nodes[self.visible[row]].item.key.to_string(),
                    |ui, row| {
                        let index = self.visible[row];
                        let node = &self.nodes[index];
                        let item = &node.item;
                        let selected = self.selected.as_ref() == Some(&item.key);
                        let branch = node.branch(index);
                        let theme = ui.theme();
                        let mut panel = Panel::row().fill().radius(theme.radius).edges(Edges {
                            left: 4.0 + item.depth.min(12) as f32 * 16.0,
                            right: 6.0,
                            ..Default::default()
                        });
                        if selected {
                            panel.background = theme.colors.selection;
                        }
                        let props = SemanticProperties::default().named(&item.label).value(
                            SemanticValue::TreeItem {
                                level: item.depth + 1,
                                selected,
                                expanded: branch.then_some(node.open),
                            },
                        );
                        let (entry, _) = ui.region(
                            "item",
                            panel,
                            SemanticRole::TreeItem,
                            props,
                            |ui, response| {
                                if branch {
                                    if disclosure(ui, &item.label, node.open) {
                                        toggle = Some(index);
                                        ui.request_focus(&response.id);
                                    }
                                } else {
                                    ui.panel(Panel::row().width(24.0), |_| {});
                                }
                                let weight = if selected || branch { 600 } else { 450 };
                                let ink = if selected {
                                    theme.colors.accent
                                } else {
                                    theme.colors.text
                                };
                                ui.add(
                                    Label::new(&item.label)
                                        .named("")
                                        .font(Font::new(theme.body.size, weight))
                                        .color(ink)
                                        .ellipsize()
                                        .grow(),
                                );
                            },
                        );
                        if focus.as_ref() == Some(&item.key) {
                            ui.request_focus(&entry.id);
                        }
                        if entry.clicked() {
                            activate = Some(item.key.clone());
                        }
                        if let Some(key) = navigation_key(&entry) {
                            direction = Some((row, key));
                        }
                        if entry.key_pressed(Key::Right) && branch {
                            if node.open {
                                go = Some(index + 1);
                            } else {
                                toggle = Some(index);
                            }
                        } else if entry.key_pressed(Key::Left) {
                            if node.open && branch {
                                toggle = Some(index);
                            } else {
                                go = node.parent;
                            }
                        }
                    },
                )
            },
        );
        self.top = self.layout.anchor(range.offset, |row| {
            self.nodes[self.visible[row]].item.key.clone()
        });
        if let Some((row, key)) = direction {
            go = Some(self.visible[navigate(&self.layout, row, key, height)]);
        }
        if let Some(key) = &activate {
            self.selected = Some(key.clone());
        }
        let expansion_changed = toggle.map(|i| {
            let key = self.nodes[i].item.key.clone();
            self.set_expanded(&key, !self.nodes[i].open);
            ui.request_repaint();
            key
        });
        if let Some(i) = go {
            self.reveal(&self.nodes[i].item.key.clone(), true);
            ui.request_repaint();
        }
        TreeResponse {
            range,
            selection_changed: self.selected != previous,
            activated: activate,
            expansion_changed,
        }
    }
}

fn disclosure(ui: &mut Ui<'_>, name: &str, open: bool) -> bool {
    let name = if open {
        format!("Collapse {name}")
    } else {
        format!("Expand {name}")
    };
    let style = Style {
        width: Length::Px(24.0),
        height: Length::Px(26.0),
        shrink: 0.0,
        ..Default::default()
    };
    ui.canvas(name, style, true, move |p, info| {
        let x = info.bounds.origin.x + 12.0;
        let y = info.bounds.origin.y + 13.0;
        let ink = if info.state.hovered() {
            info.theme.colors.accent
        } else {
            info.theme.colors.muted
        };
        for sign in [-1.0, 1.0] {
            let (a, b) = if open {
                (Point::new(x + sign * 4.0, y - 2.0), Point::new(x, y + 2.0))
            } else {
                (Point::new(x - 2.0, y + sign * 4.0), Point::new(x + 2.0, y))
            };
            p.line(Line::new(a, b, 1.7, ink.linear()))?;
        }
        Ok(())
    })
    .clicked()
}
