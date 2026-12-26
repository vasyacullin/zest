//! Typed, in-window docking. Panes keep stable handles when the layout changes.
//! A tab belongs to one pane, and removing a pane collapses its empty branch.
use crate::{Side, SplitPane, split::sized};
use std::{collections::BTreeMap, fmt};
use zest_widgets::prelude::*;
mod persistence;
mod view;
pub use view::{DockResponse, DockWindows};

/// A handle local to one [Dock]. IDs of removed panes are not reused.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct PaneId(u64);

/// Placement of a new pane relative to its split target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    /// Place the new pane to the left.
    Left,
    /// Place the new pane to the right.
    Right,
    /// Place the new pane above the target.
    Top,
    /// Place the new pane below the target.
    Bottom,
}

/// A requested docking operation would violate the layout constraints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockError {
    /// The list of initial tabs for a pane was empty.
    EmptyPane,
    /// The pane ID does not exist in this dock.
    UnknownPane,
    /// A tab ID would occur more than once in this dock.
    DuplicateTab,
    /// The requested tab is absent from this dock.
    UnknownTab,
    /// The new pane's fraction must be strictly between zero and one.
    InvalidFraction,
    /// Closing the last tab or splitting a lone tab off its own pane would leave no target.
    LastTab,
}
impl fmt::Display for DockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::EmptyPane => "a pane needs at least one tab",
            Self::UnknownPane => "the target pane was removed or never existed",
            Self::DuplicateTab => "each tab must have a unique ID",
            Self::UnknownTab => "the tab is not present in this dock",
            Self::InvalidFraction => "the new pane needs a fraction strictly between zero and one",
            Self::LastTab => "the last tab cannot leave a pane without a destination",
        })
    }
}
impl std::error::Error for DockError {}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Group<T> {
    tabs: Vec<T>,
    active: usize,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
enum Layout {
    Pane(PaneId),
    Split {
        divider: SplitPane,
        first: Box<Layout>,
        second: Box<Layout>,
    },
}

impl Layout {
    fn split(&mut self, target: PaneId, new: PaneId, edge: Edge, fraction: f64) -> bool {
        match self {
            Self::Pane(id) if *id == target => {
                let axis = match edge {
                    Edge::Left | Edge::Right => Axis::Row,
                    Edge::Top | Edge::Bottom => Axis::Column,
                };
                let (first, second, ratio) = if matches!(edge, Edge::Left | Edge::Top) {
                    (new, target, fraction)
                } else {
                    (target, new, 1.0 - fraction)
                };
                let min = if axis == Axis::Row { 140.0 } else { 96.0 };
                *self = Self::Split {
                    divider: SplitPane::new(axis, ratio).min_lengths(min, min),
                    first: Box::new(Self::Pane(first)),
                    second: Box::new(Self::Pane(second)),
                };
                true
            }
            Self::Pane(_) => false,
            Self::Split { first, second, .. } => {
                first.split(target, new, edge, fraction)
                    || second.split(target, new, edge, fraction)
            }
        }
    }
    fn collapse(&mut self, empty: PaneId) {
        if let Self::Split { first, second, .. } = self {
            if matches!(first.as_ref(),Self::Pane(id) if *id==empty) {
                *self = std::mem::replace(second.as_mut(), Self::Pane(empty));
            } else if matches!(second.as_ref(),Self::Pane(id) if *id==empty) {
                *self = std::mem::replace(first.as_mut(), Self::Pane(empty));
            } else {
                first.collapse(empty);
                second.collapse(empty);
            }
        }
    }
}

#[derive(Clone, Debug)]
struct Drag<T> {
    tab: T,
    start: Point<Logical>,
    current: Point<Logical>,
    active: bool,
}

/// The application owns tab contents. Tab values should have stable, unique
/// text representations which also serve as the default titles.
#[derive(Clone, Debug)]
pub struct Dock<T> {
    root: Layout,
    groups: BTreeMap<PaneId, Group<T>>,
    next: u64,
    drag: Option<Drag<T>>,
}

fn validate<T: Eq>(tabs: &[T]) -> Result<(), DockError> {
    if tabs.is_empty() {
        return Err(DockError::EmptyPane);
    }
    if tabs
        .iter()
        .enumerate()
        .any(|(i, tab)| tabs[..i].contains(tab))
    {
        return Err(DockError::DuplicateTab);
    }
    Ok(())
}

impl<T: Eq> Dock<T> {
    /// Create one pane with unique tab IDs, selecting the first tab.
    ///
    /// ```
    /// use zest_extras::{Dock, Edge};
    ///
    /// let mut dock = Dock::new(["Code", "Preview"])?;
    /// let main = dock.first_pane();
    /// let side = dock.split_tab(&"Preview", main, Edge::Right, 0.4)?;
    /// assert_eq!(dock.active(main), Some(&"Code"));
    /// assert_eq!(dock.active(side), Some(&"Preview"));
    /// # Ok::<(), zest_extras::DockError>(())
    /// ```
    pub fn new(tabs: impl IntoIterator<Item = T>) -> Result<Self, DockError> {
        let tabs: Vec<_> = tabs.into_iter().collect();
        validate(&tabs)?;
        let id = PaneId(0);
        Ok(Self {
            root: Layout::Pane(id),
            groups: BTreeMap::from([(id, Group { tabs, active: 0 })]),
            next: 1,
            drag: None,
        })
    }

    /// Oldest surviving pane. There is always at least one.
    pub fn first_pane(&self) -> PaneId {
        *self.groups.first_key_value().unwrap().0
    }
    /// Iterate over surviving panes in creation order.
    pub fn panes(&self) -> impl ExactSizeIterator<Item = PaneId> + '_ {
        self.groups.keys().copied()
    }
    /// Look up the pane that contains the tab.
    pub fn pane_of(&self, tab: &T) -> Option<PaneId> {
        self.groups
            .iter()
            .find(|(_, g)| g.tabs.contains(tab))
            .map(|(&id, _)| id)
    }
    /// Borrow the pane's tabs in display order, or `None` for a missing pane.
    pub fn tabs(&self, pane: PaneId) -> Option<&[T]> {
        self.groups.get(&pane).map(|g| g.tabs.as_slice())
    }
    /// Borrow the selected tab of an existing pane.
    pub fn active(&self, pane: PaneId) -> Option<&T> {
        self.groups.get(&pane).map(|g| &g.tabs[g.active])
    }

    /// Select the tab in its pane. Return `false` only if the tab is absent.
    pub fn select(&mut self, tab: &T) -> bool {
        for group in self.groups.values_mut() {
            if let Some(i) = group.tabs.iter().position(|t| t == tab) {
                group.active = i;
                return true;
            }
        }
        false
    }

    /// Append a new tab and make it active in the given pane.
    pub fn add(&mut self, pane: PaneId, tab: T) -> Result<(), DockError> {
        if self.pane_of(&tab).is_some() {
            return Err(DockError::DuplicateTab);
        }
        let group = self.groups.get_mut(&pane).ok_or(DockError::UnknownPane)?;
        group.active = group.tabs.len();
        group.tabs.push(tab);
        Ok(())
    }

    /// Split a pane along an edge. The fraction belongs to the new pane.
    pub fn split(
        &mut self,
        target: PaneId,
        edge: Edge,
        fraction: f64,
        tabs: impl IntoIterator<Item = T>,
    ) -> Result<PaneId, DockError> {
        self.validate_target(target, fraction)?;
        let tabs: Vec<_> = tabs.into_iter().collect();
        validate(&tabs)?;
        if tabs.iter().any(|tab| self.pane_of(tab).is_some()) {
            return Err(DockError::DuplicateTab);
        }
        Ok(self.insert_pane(target, edge, fraction, tabs))
    }
    fn validate_target(&self, pane: PaneId, fraction: f64) -> Result<(), DockError> {
        if !self.groups.contains_key(&pane) {
            return Err(DockError::UnknownPane);
        }
        if !(fraction > 0.0 && fraction < 1.0) {
            return Err(DockError::InvalidFraction);
        }
        Ok(())
    }

    fn insert_pane(&mut self, target: PaneId, edge: Edge, fraction: f64, tabs: Vec<T>) -> PaneId {
        let id = PaneId(self.next);
        self.next += 1;
        assert!(self.root.split(target, id, edge, fraction));
        self.groups.insert(id, Group { tabs, active: 0 });
        id
    }

    fn detach(&mut self, source: PaneId, tab: &T) -> T {
        let group = self.groups.get_mut(&source).unwrap();
        let i = group.tabs.iter().position(|t| t == tab).unwrap();
        let tab = group.tabs.remove(i);
        if group.tabs.is_empty() {
            self.groups.remove(&source);
            self.root.collapse(source);
        } else if i < group.active || group.active == group.tabs.len() {
            group.active -= 1;
        }
        tab
    }

    /// Close a tab after the application has handled any unsaved data.
    pub fn close(&mut self, tab: &T) -> Result<T, DockError> {
        let source = self.pane_of(tab).ok_or(DockError::UnknownTab)?;
        if self.groups.len() == 1 && self.groups[&source].tabs.len() == 1 {
            return Err(DockError::LastTab);
        }
        self.drag = None;
        Ok(self.detach(source, tab))
    }

    /// Move a tab to a zero-based final index, clamped to the end.
    pub fn move_tab(&mut self, tab: &T, target: PaneId, index: usize) -> Result<(), DockError> {
        let source = self.pane_of(tab).ok_or(DockError::UnknownTab)?;
        if !self.groups.contains_key(&target) {
            return Err(DockError::UnknownPane);
        }
        self.drag = None;
        let tab = if source == target {
            let group = self.groups.get_mut(&source).unwrap();
            let position = group.tabs.iter().position(|t| t == tab).unwrap();
            group.tabs.remove(position)
        } else {
            self.detach(source, tab)
        };
        let group = self.groups.get_mut(&target).unwrap();
        group.active = index.min(group.tabs.len());
        group.tabs.insert(group.active, tab);
        Ok(())
    }

    /// Detach an existing tab into its own new pane. A failed operation leaves
    /// the original pane arrangement and active tabs untouched.
    pub fn split_tab(
        &mut self,
        tab: &T,
        target: PaneId,
        edge: Edge,
        fraction: f64,
    ) -> Result<PaneId, DockError> {
        self.validate_target(target, fraction)?;
        let source = self.pane_of(tab).ok_or(DockError::UnknownTab)?;
        if source == target && self.groups[&source].tabs.len() == 1 {
            return Err(DockError::LastTab);
        }
        self.drag = None;
        let tab = self.detach(source, tab);
        Ok(self.insert_pane(target, edge, fraction, vec![tab]))
    }
}
