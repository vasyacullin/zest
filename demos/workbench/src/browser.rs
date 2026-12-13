//! The tree and table share a filtered, sortable index of material identifiers.
use crate::model::*;
use zest::{
    extras::{Column, Sort, SortDirection, Table, Tree, TreeItem},
    prelude::*,
};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Filter {
    All,
    Pinned,
    Edited,
    Finishes,
    Finish(usize),
    Swatches,
    Color(usize),
}
impl std::fmt::Display for Filter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

pub struct Browser {
    tree: Tree<Filter>,
    table: Table<u32>,
    layout: ListLayout,
    order: Vec<u32>,
    offset: f64,
    query: TextBuffer,
    dirty: bool,
    jump: bool,
    pub focus_search: bool,
}

impl Default for Browser {
    fn default() -> Self {
        let mut items = vec![
            TreeItem::new(Filter::All, 0, "All materials"),
            TreeItem::new(Filter::Pinned, 0, "Pinned"),
            TreeItem::new(Filter::Edited, 0, "Edited"),
            TreeItem::new(Filter::Finishes, 0, "Finish"),
        ];
        for (i, label) in FINISHES.iter().enumerate() {
            items.push(TreeItem::new(Filter::Finish(i), 1, *label));
        }
        items.push(TreeItem::new(Filter::Swatches, 0, "Color"));
        for (i, (label, _)) in COLORS.iter().enumerate() {
            items.push(TreeItem::new(Filter::Color(i), 1, *label));
        }
        let mut tree = Tree::new("Library filters", items).unwrap();
        tree.set_expanded(&Filter::Finishes, true);
        tree.set_expanded(&Filter::Swatches, true);
        tree.reveal(&Filter::All, false);
        let mut table = Table::new(
            "Material",
            [
                Column::new("ID").sortable().width(84.0),
                Column::new("Color").sortable(),
                Column::new("Finish").sortable(),
                Column::new("Roughness").sortable().width(119.0),
            ],
        );
        table.set_sort(Some(Sort {
            column: 0,
            direction: SortDirection::Ascending,
        }));
        Self {
            tree,
            table,
            layout: Self::rows(COUNT as usize),
            order: (1..=COUNT).collect(),
            offset: 0.0,
            query: TextBuffer::default(),
            dirty: false,
            jump: false,
            focus_search: false,
        }
    }
}

impl Browser {
    fn rows(count: usize) -> ListLayout {
        ListLayout::fixed(count, 34.0).unwrap()
    }
    fn len(&self) -> usize {
        self.order.len()
    }
    pub fn count(&self, noun: &str) -> String {
        let n = self.len();
        let value = if n < 1_000 {
            n.to_string()
        } else {
            format!("{},{:03}", n / 1_000, n % 1_000)
        };
        let plural = if n == 1 { "" } else { "s" };
        format!("{value} {noun}{plural}")
    }

    // Only one material changed. The other IDs remain in sorted order, so a
    // slider update needs at most one removal and one binary insertion.
    pub fn modified(&mut self, book: &Book) {
        let sort = self.table.sort().unwrap();
        let filter = self.tree.selected().copied().unwrap_or(Filter::All);
        if self.dirty
            || (sort.column == 0
                && self.query.text().is_empty()
                && matches!(filter, Filter::All | Filter::Finishes | Filter::Swatches))
        {
            return;
        }
        let id = book.current;
        let include = matches_filter(filter, self.query.text(), book)(&id);
        let old = self.order.iter().position(|&other| other == id);
        if old.is_some() == include && (sort.column == 0 || !include) {
            return;
        }
        let anchor = self.layout.anchor(self.offset, |i| self.order[i]);
        if let Some(i) = old {
            self.order.remove(i);
        }
        if include {
            let key = sort_key(book, sort, id);
            let at = self.order.partition_point(|&other| {
                let other = sort_key(book, sort, other);
                match sort.direction {
                    SortDirection::Ascending => other < key,
                    SortDirection::Descending => other > key,
                }
            });
            self.order.insert(at, id);
            if old == Some(at) {
                return;
            }
        }
        self.layout = Self::rows(self.len());
        if let Some(anchor) = anchor {
            self.layout
                .restore(&anchor, |key| self.order.iter().position(|id| id == key));
        }
    }

    pub fn reveal_current(&mut self) {
        self.tree.reveal(&Filter::All, false);
        self.query = TextBuffer::default();
        self.dirty = true;
        self.jump = true;
    }

    pub fn filters(&mut self, ui: &mut Ui<'_>, size: Size<Logical>) {
        ui.panel(Panel::column().padding_xy(6.0, 8.0), |ui| {
            let result = self
                .tree
                .show(ui, "library", (size.height as f32 - 16.0).max(0.0));
            if result.selection_changed {
                self.dirty = true;
                ui.request_repaint();
            }
        });
    }

    fn rebuild(&mut self, book: &Book) {
        let filter = self.tree.selected().copied().unwrap_or(Filter::All);
        self.order.clear();
        self.order
            .extend((1..=COUNT).filter(matches_filter(filter, self.query.text(), book)));
        if let Some(sort) = self.table.sort() {
            if sort.column != 0 {
                self.order
                    .sort_by_cached_key(|&id| sort_key(book, sort, id));
            }
            if sort.direction == SortDirection::Descending {
                self.order.reverse();
            }
        }
        self.layout = Self::rows(self.len());
        self.layout.scroll_to(0);
        if self.jump
            && let Some(i) = self.order.iter().position(|&id| id == book.current)
        {
            self.layout.reveal(i);
        }
        self.jump = false;
        self.dirty = false;
    }

    pub fn catalog(&mut self, ui: &mut Ui<'_>, size: Size<Logical>, book: &mut Book) {
        let width = (size.width as f32).max(428.0);
        let height = (size.height as f32).max(132.0);
        ui.panel(Panel::column().width(width), |ui| {
            ui.panel(
                Panel::row().height(48.0).padding_xy(9.0, 0.0).gap(12.0),
                |ui| {
                    let search = ui.add(
                        TextEdit::new(&mut self.query)
                            .named("Filter materials")
                            .placeholder("Filter by ID, color or finish…")
                            .grow()
                            .byte_limit(80),
                    );
                    if std::mem::take(&mut self.focus_search) {
                        ui.request_focus(&search.id);
                    }
                    if !self.query.text().is_empty()
                        && ui
                            .add(Button::new("Clear").style(ButtonStyle::Quiet))
                            .clicked()
                    {
                        self.query = TextBuffer::default();
                        self.dirty = true;
                    }
                    if search.changed() {
                        self.dirty = true;
                    }
                    if self.dirty {
                        self.rebuild(book);
                    }
                    ui.caption(self.count("result"));
                },
            );
            if self.order.is_empty() {
                ui.panel(Panel::column().padding(14.0).gap(8.0), |ui| {
                    ui.caption("No materials match these filters.");
                    if ui.button("Show all materials").clicked() {
                        self.reveal_current();
                    }
                });
                return;
            }
            if self.table.selected() != Some(&book.current) {
                self.table.select(Some(book.current));
            }
            let result = self.table.show(
                ui,
                "catalog",
                height - 48.0,
                &mut self.layout,
                |i| self.order[i],
                |ui, &id, col| {
                    let material = book.recipe(id);
                    let mut ink = if id == book.current {
                        ui.theme().colors.accent
                    } else {
                        ui.theme().colors.text
                    };
                    let label = match col {
                        0 => {
                            if id != book.current {
                                ink = ui.theme().colors.muted;
                            }
                            format!("{id:06}")
                        }
                        1 => {
                            let color = material.color();
                            ui.canvas(
                                "",
                                Style {
                                    width: Length::Px(16.0),
                                    height: Length::Px(14.0),
                                    shrink: 0.0,
                                    ..Default::default()
                                },
                                false,
                                move |p, info| {
                                    let b = info.bounds;
                                    p.circle(
                                        Point::new(b.origin.x + 7.0, b.origin.y + 7.0),
                                        5.7,
                                        color.linear(),
                                    )
                                },
                            );
                            COLORS[material.swatch].0.into()
                        }
                        2 => FINISHES[material.finish].into(),
                        _ => format!("{:.0}%", 100.0 * material.roughness),
                    };
                    ui.add(
                        Label::new(label)
                            .ellipsize()
                            .grow()
                            .font(ui.theme().caption)
                            .color(ink),
                    );
                },
            );
            self.offset = result.range.offset;
            if result.sort_changed.is_some() {
                self.dirty = true;
            }
            if result.selection_changed
                && let Some(&id) = self.table.selected()
            {
                book.current = id;
                ui.request_repaint();
            }
        });
    }
}

fn sort_key(book: &Book, sort: Sort, id: u32) -> (&'static str, u32, u32) {
    let recipe = book.recipe(id);
    match sort.column {
        1 => (COLORS[recipe.swatch].0, 0, id),
        2 => (FINISHES[recipe.finish], 0, id),
        3 => ("", recipe.roughness.to_bits(), id),
        _ => ("", 0, id),
    }
}

fn matches_filter<'a>(
    filter: Filter,
    query: &str,
    book: &'a Book,
) -> impl FnMut(&u32) -> bool + 'a {
    use std::fmt::Write;
    // Match the 32 possible names once, even when a query returns every row.
    let query = query.to_lowercase();
    let (numbers, words): (Vec<_>, Vec<_>) = query
        .split_whitespace()
        .partition(|w| w.starts_with(|c: char| c.is_ascii_digit() || c == '#'));
    let numbers: Vec<_> = numbers
        .iter()
        .map(|n| n.trim_start_matches('#').to_owned())
        .collect();
    let names = COLORS.map(|(swatch, _)| {
        FINISHES.map(|finish| {
            let name = format!("{swatch} {finish}").to_lowercase();
            words.iter().all(|w| name.contains(w))
        })
    });
    let mut number = String::with_capacity(6);
    move |&id| {
        let recipe = book.recipe(id);
        let include = match filter {
            Filter::Pinned => book.pins.contains(&id),
            Filter::Edited => book.overrides.contains_key(&id),
            Filter::Color(sw) => recipe.swatch == sw,
            Filter::Finish(i) => recipe.finish == i,
            _ => true,
        };
        if !include || !names[recipe.swatch][recipe.finish] {
            return false;
        }
        if numbers.is_empty() {
            return true;
        }
        number.clear();
        write!(&mut number, "{id:06}").unwrap();
        numbers.iter().all(|n| number.contains(n))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updating_one_record_matches_a_full_rebuild_even_with_equal_sort_keys() {
        let mut book = Book::default();
        let mut browser = Browser::default();
        for (column, direction, filter, query) in [
            (0, SortDirection::Descending, Filter::Pinned, ""),
            (1, SortDirection::Ascending, Filter::All, "flut"),
            (2, SortDirection::Descending, Filter::All, "lagoon #0"),
            (3, SortDirection::Ascending, Filter::All, ""),
        ] {
            browser.table.set_sort(Some(Sort { column, direction }));
            browser.tree.reveal(&filter, false);
            browser.query = TextBuffer::new(query);
            browser.rebuild(&book);
            for id in [1, 100_000, 7, 47, 1] {
                let mut entry = book.entry(id);
                entry.pinned = !entry.pinned;
                entry.recipe.swatch = (entry.recipe.swatch + 1) % COLORS.len();
                entry.recipe.finish = (entry.recipe.finish + 1) % FINISHES.len();
                entry.recipe.roughness = 0.12;
                book.put(id, entry);
                browser.modified(&book);
            }
            let incremental = browser.order.clone();
            browser.rebuild(&book);
            assert!(incremental == browser.order, "column {column}");
        }
    }
}
