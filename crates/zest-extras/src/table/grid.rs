use super::*;

struct EditCell {
    row: usize,
    column: usize,
    text: TextBuffer,
    just_opened: bool,
}

/// Editable string table. Source row and column indices remain stable while
/// filtering, sorting and changing display order. Only visible cells are built.
pub struct DataGrid {
    table: Table<usize>,
    rows: Vec<Vec<String>>,
    filters: Vec<TextBuffer>,
    order: Vec<usize>,
    visible: Vec<usize>,
    dirty: bool,
    editor: Option<EditCell>,
}
impl DataGrid {
    /// Create an empty grid with the given accessible name and column order.
    pub fn new(name: impl Into<String>, columns: impl IntoIterator<Item = Column>) -> Self {
        let table = Table::new(name, columns);
        let n = table.columns.len();
        Self {
            table,
            rows: Vec::new(),
            filters: (0..n).map(|_| TextBuffer::new("")).collect(),
            order: (0..n).collect(),
            visible: Vec::new(),
            dirty: true,
            editor: None,
        }
    }
    /// Append a row and return its stable source index. Missing cells are filled
    /// with empty strings and surplus cells are discarded.
    pub fn push(&mut self, row: impl IntoIterator<Item = impl Into<String>>) -> usize {
        let mut cells: Vec<_> = row.into_iter().map(Into::into).collect();
        cells.resize(self.order.len(), String::new());
        self.rows.push(cells);
        self.dirty = true;
        self.rows.len() - 1
    }
    /// Read a cell by its source row and column, regardless of display order.
    pub fn cell(&self, row: usize, column: usize) -> Option<&str> {
        Some(self.rows.get(row)?.get(column)?)
    }
    /// Replace a cell by source index and invalidate the filtered order.
    /// Return `false` if either index is out of bounds.
    pub fn set_cell(&mut self, row: usize, column: usize, text: impl Into<String>) -> bool {
        let Some(cell) = self.rows.get_mut(row).and_then(|r| r.get_mut(column)) else {
            return false;
        };
        *cell = text.into();
        self.dirty = true;
        true
    }
    /// Set a case-insensitive substring filter on a source column. An empty
    /// query clears the filter. Return `false` for an unknown column.
    pub fn filter(&mut self, column: usize, query: impl Into<String>) -> bool {
        let Some(f) = self.filters.get_mut(column) else {
            return false;
        };
        *f = TextBuffer::new(query);
        self.dirty = true;
        true
    }
    /// Borrow the source column indices in display order.
    pub fn columns(&self) -> &[usize] {
        &self.order
    }
    /// Move a column between display positions, keeping its filter and sort
    /// binding. Return `false` for equal or out-of-range positions.
    pub fn move_column(&mut self, from: usize, to: usize) -> bool {
        if from.max(to) >= self.order.len() || from == to {
            return false;
        }
        let id = self.order.remove(from);
        self.order.insert(to, id);
        let column = self.table.columns.remove(from);
        self.table.columns.insert(to, column);
        if let Some(s) = &mut self.table.sort {
            s.column = if s.column == from {
                to
            } else if from < s.column && s.column <= to {
                s.column - 1
            } else if to <= s.column && s.column < from {
                s.column + 1
            } else {
                s.column
            };
        }
        true
    }
    fn refresh(&mut self) {
        if !self.dirty {
            return;
        }
        self.dirty = false;
        let filters: Vec<_> = self
            .filters
            .iter()
            .enumerate()
            .filter(|(_, f)| !f.text().is_empty())
            .map(|(i, f)| (i, f.text().to_lowercase()))
            .collect();
        self.visible.clear();
        self.visible.extend((0..self.rows.len()).filter(|&r| {
            filters
                .iter()
                .all(|(c, q)| self.rows[r][*c].to_lowercase().contains(q))
        }));
        if let Some(sort) = self.table.sort {
            let c = self.order[sort.column];
            self.visible.sort_by(|&a, &b| {
                let cmp = self.rows[a][c].cmp(&self.rows[b][c]);
                if sort.direction == SortDirection::Descending {
                    cmp.reverse()
                } else {
                    cmp
                }
            });
        }
    }
    /// Return all rows matching every active filter in the current sort order.
    /// The indices refer to source rows, including matches outside the viewport.
    ///
    /// ```
    /// use zest_extras::{Column, DataGrid};
    ///
    /// let mut grid = DataGrid::new("Builds", [Column::new("Project"), Column::new("Status")]);
    /// grid.push(["core", "Ready"]);
    /// let row = grid.push(["editor", "Failed"]);
    /// assert!(grid.move_column(1, 0));
    /// assert_eq!(grid.columns(), &[1, 0]);
    /// assert!(grid.filter(1, "fail"));
    /// assert_eq!(grid.visible_rows(), &[row]);
    /// assert_eq!(grid.cell(row, 0), Some("editor"));
    /// ```
    pub fn visible_rows(&mut self) -> &[usize] {
        self.refresh();
        &self.visible
    }
    /// Show the filter row, sortable headers and virtualized body. Enter, focus
    /// loss or scrolling the edited cell out of view commits it. Escape cancels.
    pub fn show(
        &mut self,
        ui: &mut Ui<'_>,
        key: impl ToString,
        height: f32,
    ) -> TableResponse<usize> {
        ui.push_id(key, |ui| {
            let h = ui.theme().control_height;
            let mut swap = None;
            let (filters, ()) = ui.panel_with_ref(
                "filters",
                Panel::row().height(h).edges(Edges {
                    right: 14.,
                    ..Default::default()
                }),
                |ui, _| {
                    for (i, col) in self.table.columns.iter().enumerate() {
                        let c = self.order[i];
                        ui.panel_with(c, col.panel(), |ui, _| {
                            if ui
                                .add(
                                    TextEdit::new(&mut self.filters[c])
                                        .placeholder("Filter")
                                        .named(format!("Filter {}", col.label))
                                        .grow(),
                                )
                                .changed()
                            {
                                self.dirty = true;
                            }
                            if i > 0
                                && ui
                                    .add(
                                        Button::new("")
                                            .icon(|p, b, ink| {
                                                let at = |x, y| {
                                                    Point::new(b.origin.x + x, b.origin.y + y)
                                                };
                                                for end in [at(15., 9.), at(8., 4.), at(8., 14.)] {
                                                    p.line(Line::new(
                                                        at(3., 9.),
                                                        end,
                                                        1.6,
                                                        ink.linear(),
                                                    ))?;
                                                }
                                                Ok(())
                                            })
                                            .width(34.)
                                            .named(format!("Move {} left", col.label)),
                                    )
                                    .clicked()
                            {
                                swap = Some(i);
                            }
                        });
                    }
                },
            );
            if let Some(i) = swap {
                self.move_column(i, i - 1);
                ui.request_repaint();
            }
            self.refresh();
            let Some(mut layout) =
                ListLayout::fixed(self.visible.len(), h + 4.).filter(|_| h >= 0.)
            else {
                // A finite height can still overflow the total. Leave the
                // active editor untouched until a valid frame can be built.
                ui.report_invalid_widget(&filters, "grid row height");
                return TableResponse {
                    range: ListRange {
                        rows: 0..0,
                        before: 0.,
                        after: 0.,
                        offset: 0.,
                    },
                    sort_changed: None,
                    selection_changed: false,
                    activated: None,
                };
            };
            let mut begin = None;
            // Losing focus to another control, filtering the row out or
            // scrolling it offscreen commits the edit. Never steal focus back.
            let mut commit = self.editor.is_some();
            let mut cancel = ui.escape_pressed();
            let result = self.table.show(
                ui,
                "table",
                (height - h).max(0.),
                &mut layout,
                |r| self.visible[r],
                |ui, &r, i| {
                    let c = self.order[i];
                    let title = format!("Cell {} {}", r + 1, c + 1);
                    ui.push_id(c, |ui| {
                        if let Some(cell) = &mut self.editor
                            && (cell.row, cell.column) == (r, c)
                        {
                            let response =
                                ui.add(TextEdit::new(&mut cell.text).grow().named(title));
                            let opening = std::mem::take(&mut cell.just_opened);
                            commit = response.submitted() || (!opening && !response.has_focus());
                            if response.key_pressed(Key::Escape) {
                                cancel = true;
                            }
                            if opening {
                                ui.request_focus(&response.id);
                            }
                        } else if ui
                            .add(
                                Button::new(&self.rows[r][c])
                                    .style(ButtonStyle::Quiet)
                                    .align(Align::Start)
                                    .grow()
                                    .named(title),
                            )
                            .clicked()
                        {
                            begin = Some((r, c));
                        }
                    });
                },
            );
            if result.sort_changed.is_some() {
                self.dirty = true;
                ui.request_repaint();
            }
            if (cancel || commit || begin.is_some())
                && let Some(cell) = self.editor.take()
            {
                if !cancel {
                    self.set_cell(cell.row, cell.column, cell.text.text());
                }
                ui.request_repaint();
            }
            if let Some((r, c)) = begin {
                self.editor = Some(EditCell {
                    row: r,
                    column: c,
                    text: TextBuffer::new(&self.rows[r][c]),
                    just_opened: true,
                });
                ui.request_repaint();
            }
            result
        })
    }
}
