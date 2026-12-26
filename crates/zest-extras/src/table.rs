//! A frozen header and a virtual body. The application keeps its own sorted or
//! filtered order. Only the key and cell callbacks for mounted rows are needed.
use zest_widgets::prelude::*;
mod grid;
pub use grid::DataGrid;

/// A table column with a fixed width or a weighted share of available space.
#[derive(Clone, Debug)]
#[must_use]
pub struct Column {
    label: String,
    width: Option<f32>,
    weight: f32,
    sortable: bool,
}

impl Column {
    /// A flexible column with unit weight. Fixed widths are allocated first.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            label: title.into(),
            width: None,
            weight: 1.0,
            sortable: false,
        }
    }
    /// Assign a fixed width in logical pixels.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
    /// Distribute remaining space in proportion to this nonnegative weight.
    pub fn weight(mut self, weight: f32) -> Self {
        self.width = None;
        self.weight = weight;
        self
    }
    /// Allow the header to request sorting by this column.
    pub fn sortable(mut self) -> Self {
        self.sortable = true;
        self
    }

    fn panel(&self) -> Panel {
        let mut panel = Panel::row()
            .width(self.width.unwrap_or_default())
            .padding_xy(9.0, 0.0)
            .gap(4.0);
        panel.style.height = Length::Percent(1.0);
        panel.style.shrink = 1.0;
        if self.width.is_none() {
            panel.style.grow = self.weight;
        }
        panel
    }
}

/// Requested ordering of rows in a sortable column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection {
    /// Smallest values first.
    Ascending,
    /// Largest values first.
    Descending,
}

/// Application-owned row ordering requested by the table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sort {
    /// Zero-based column index.
    pub column: usize,
    /// Direction indicated in the header.
    pub direction: SortDirection,
}

/// Mounted range and interaction changes from one [Table::show] call.
#[derive(Clone, Debug)]
pub struct TableResponse<K> {
    /// Scrolled body range, excluding the header.
    pub range: ListRange,
    /// A column heading requested a new order. Sort the application index
    /// before the following frame. The selected key survives reordering.
    pub sort_changed: Option<Sort>,
    /// A pointer or keyboard action changed the selection.
    pub selection_changed: bool,
    /// Activation is reported even for a click on an already selected row.
    pub activated: Option<K>,
}

/// A table with application-provided stable keys. [ListLayout] supplies row
/// heights and scroll requests, so the same table can show fixed or mixed rows.
pub struct Table<K> {
    name: String,
    columns: Vec<Column>,
    sort: Option<Sort>,
    selected: Option<K>,
    focus: Option<(usize, K)>,
}

impl<K: Eq + ToString + Clone> Table<K> {
    /// Create a table with a semantic name and columns in display order.
    pub fn new(name: impl Into<String>, columns: impl IntoIterator<Item = Column>) -> Self {
        Self {
            name: name.into(),
            columns: columns.into_iter().collect(),
            sort: None,
            selected: None,
            focus: None,
        }
    }

    /// Current header sort indicator.
    pub fn sort(&self) -> Option<Sort> {
        self.sort
    }

    /// Change or clear the indicator. Returns false for an invalid or
    /// non-sortable column. The caller supplies rows in the requested order.
    pub fn set_sort(&mut self, sort: Option<Sort>) -> bool {
        if let Some(sort) = sort
            && !self.columns.get(sort.column).is_some_and(|c| c.sortable)
        {
            return false;
        }
        self.sort = sort;
        true
    }

    /// Selected application key, independent of the mounted viewport.
    pub fn selected(&self) -> Option<&K> {
        self.selected.as_ref()
    }
    /// Set or clear the selection without moving focus or scrolling.
    /// Call [ListLayout::reveal] with the corresponding row to scroll to it.
    pub fn select(&mut self, key: Option<K>) {
        self.selected = key;
        self.focus = None;
    }

    fn header(&mut self, ui: &mut Ui<'_>) -> Option<Sort> {
        let mut changed = None;
        let theme = ui.theme();
        let row = Panel::row()
            .height(theme.control_height)
            .background(theme.colors.raised)
            .edges(Edges {
                right: 14.0,
                ..Default::default()
            });
        ui.panel(row, |ui| {
            for (i, column) in self.columns.iter().enumerate() {
                let direction = self
                    .sort
                    .filter(|sort| sort.column == i)
                    .map(|s| s.direction);
                let heading = |ui: &mut Ui<'_>| {
                    let ink = if direction.is_some() {
                        theme.colors.accent
                    } else {
                        theme.colors.muted
                    };
                    ui.add(
                        Label::new(&column.label)
                            .font(Font::new(theme.caption.size, 660))
                            .color(ink)
                            .ellipsize()
                            .grow(),
                    );
                    if let Some(direction) = direction {
                        sort_icon(ui, direction, ink);
                    }
                };
                if !column.sortable {
                    ui.panel_with(i, column.panel(), |ui, _| heading(ui));
                    continue;
                }
                let mut props =
                    SemanticProperties::default().named(format!("Sort by {}", column.label));
                if let Some(direction) = direction {
                    props = props.value(SemanticValue::Text(format!("{direction:?}")));
                }
                let (response, _) =
                    ui.region(i, column.panel(), SemanticRole::Button, props, |ui, _| {
                        heading(ui)
                    });
                if response.clicked() {
                    let direction = match direction {
                        Some(SortDirection::Ascending) => SortDirection::Descending,
                        _ => SortDirection::Ascending,
                    };
                    let sort = Sort {
                        column: i,
                        direction,
                    };
                    self.sort = Some(sort);
                    changed = Some(sort);
                }
            }
        });
        changed
    }

    /// `height` includes the header. `row_key` must be stable, cheap and unique
    /// when converted to text. `cell` receives the key and zero-based column.
    /// Rendering looks up each mounted key once. Keyboard navigation and a
    /// pending focus transfer can additionally look up their destination.
    pub fn show(
        &mut self,
        ui: &mut Ui<'_>,
        key: impl ToString,
        height: f32,
        layout: &mut ListLayout,
        row_key: impl Fn(usize) -> K,
        mut cell: impl FnMut(&mut Ui<'_>, &K, usize),
    ) -> TableResponse<K> {
        let theme = ui.theme();
        let body = (height - theme.control_height).max(0.0);
        let props = SemanticProperties::default()
            .named(&self.name)
            .described(format!("{} rows", layout.len()));
        ui.region(
            key,
            Panel::column().height(height),
            SemanticRole::Table,
            props,
            |ui, _| {
                let sort_changed = self.header(ui);
                let focus = self
                    .focus
                    .take()
                    .filter(|(i, k)| *i < layout.len() && row_key(*i) == *k);
                if let Some((i, _)) = &focus {
                    layout.reveal(*i);
                }
                let mut activated = None;
                let mut navigation = None;
                let mut selection_changed = false;
                let range = layout.show_keyed(ui, "rows", body, &row_key, |ui, i, key| {
                    let selected = self.selected.as_ref() == Some(&key);
                    let mut panel = Panel::row().fill();
                    if selected {
                        panel.background = theme.colors.selection;
                    } else if i % 2 == 1 {
                        panel.background = theme.colors.raised.alpha(90);
                    }
                    let props = SemanticProperties::default()
                        .named(format!("{} {}", self.name, key.to_string()))
                        .value(SemanticValue::Selected(selected));
                    let (row, _) = ui.region("select", panel, SemanticRole::Row, props, |ui, _| {
                        for (index, column) in self.columns.iter().enumerate() {
                            ui.panel_with(index, column.panel(), |ui, _| cell(ui, &key, index));
                        }
                    });
                    if focus.as_ref().is_some_and(|(index, _)| *index == i) {
                        ui.request_focus(&row.id);
                    }
                    if row.clicked() {
                        selection_changed = !selected;
                        self.selected = Some(key.clone());
                        activated = Some(key);
                        if selection_changed {
                            ui.request_repaint();
                        }
                    }
                    if let Some(key) = navigation_key(&row) {
                        navigation = Some((i, key));
                    }
                });
                if let Some((i, key)) = navigation {
                    let next = navigate(layout, i, key, body);
                    let k = row_key(next);
                    selection_changed = self.selected.as_ref() != Some(&k);
                    self.selected = Some(k.clone());
                    self.focus = Some((next, k));
                    ui.request_repaint();
                }
                TableResponse {
                    range,
                    sort_changed,
                    selection_changed,
                    activated,
                }
            },
        )
        .1
    }
}

pub(crate) fn navigation_key(response: &Response) -> Option<Key> {
    [
        Key::Up,
        Key::Down,
        Key::Home,
        Key::End,
        Key::PageUp,
        Key::PageDown,
    ]
    .into_iter()
    .find(|key| response.key_pressed(*key))
}

pub(crate) fn navigate(layout: &ListLayout, index: usize, key: Key, height: f32) -> usize {
    let y = layout.position(index);
    let last = layout.len().saturating_sub(1);
    match key {
        Key::Up => index.saturating_sub(1),
        Key::Down => (index + 1).min(last),
        Key::Home => 0,
        Key::End => last,
        Key::PageUp => layout
            .index_at(y - f64::from(height))
            .unwrap_or(0)
            .min(index.saturating_sub(1)),
        Key::PageDown => layout
            .index_at(y + f64::from(height))
            .unwrap_or(last)
            .max((index + 1).min(last)),
        _ => index,
    }
}

fn sort_icon(ui: &mut Ui<'_>, direction: SortDirection, ink: Color) {
    ui.canvas(
        "",
        Style {
            width: Length::Px(10.0),
            height: Length::Px(10.0),
            shrink: 0.0,
            ..Default::default()
        },
        false,
        move |p, info| {
            let x = info.bounds.origin.x + 5.0;
            let y = info.bounds.origin.y + 5.0;
            let dy = if direction == SortDirection::Ascending {
                -1.8
            } else {
                1.8
            };
            for side in [-4.0, 4.0] {
                p.line(Line::new(
                    Point::new(x + side, y - dy),
                    Point::new(x, y + dy),
                    1.7,
                    ink.linear(),
                ))?;
            }
            Ok(())
        },
    );
}
