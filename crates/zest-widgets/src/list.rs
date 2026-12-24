use crate::*;
use std::ops::Range;

#[derive(Clone, Debug)]
enum Heights {
    Fixed { count: usize, height: f64 },
    Variable(Vec<f64>),
}

/// Fixed-height rows have constant storage and lookup. A variable-height
/// index stores prefix sums and locates a row with a binary search.
#[derive(Clone, Debug)]
pub struct ListLayout {
    heights: Heights,
    overscan: usize,
    scroll_to: Option<Scroll>,
    pins: Vec<usize>,
}

#[derive(Clone, Debug)]
enum Scroll {
    Top(usize, f64),
    Reveal(usize),
}

/// The first visible item and the distance scrolled into it. Keep this across
/// list changes to preserve the viewport even when rows above it change size.
#[derive(Clone, Debug, PartialEq)]
pub struct ListAnchor<K> {
    pub key: K,
    pub offset: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ListRange {
    /// Rows in the viewport, including overscan. Explicit pins can add offscreen rows.
    pub rows: Range<usize>,
    /// Height on either side of the viewport and overscan range.
    pub before: f64,
    pub after: f64,
    /// Clamped absolute scroll offset.
    pub offset: f64,
}

impl ListLayout {
    pub fn fixed(count: usize, height: f32) -> Option<Self> {
        if height <= 0.0 || !height.is_finite() || !(height * count as f32).is_finite() {
            return None;
        }
        Some(Self {
            heights: Heights::Fixed {
                count,
                height: f64::from(height),
            },
            overscan: 2,
            scroll_to: None,
            pins: Vec::new(),
        })
    }

    pub fn variable(heights: impl IntoIterator<Item = f32>) -> Option<Self> {
        let mut prefix = vec![0.0];
        let mut total = 0.0;
        for height in heights {
            let next = total + f64::from(height);
            if next <= total || !(next as f32).is_finite() {
                return None;
            }
            total = next;
            prefix.push(total);
        }
        Some(Self {
            heights: Heights::Variable(prefix),
            overscan: 2,
            scroll_to: None,
            pins: Vec::new(),
        })
    }

    #[must_use]
    pub fn overscan(mut self, rows: usize) -> Self {
        self.overscan = rows;
        self
    }
    /// Set a one-shot request to align a row with the viewport start.
    pub fn scroll_to(&mut self, row: usize) {
        self.scroll_to = Some(Scroll::Top(row, 0.0));
    }

    /// Scroll the minimum distance needed to reveal a row on the next show.
    pub fn reveal(&mut self, row: usize) {
        if row < self.len() {
            self.scroll_to = Some(Scroll::Reveal(row));
        }
    }

    /// Keep a row declared on the next [Self::show], even if it is scrolled
    /// outside the viewport. Use sparingly for focused or captured controls.
    pub fn pin(&mut self, row: usize) {
        if row < self.len() {
            self.pins.push(row);
        }
    }

    /// Capture the top row by application key using the last [ListRange::offset].
    /// No lookup or allocation for any other application row is needed.
    pub fn anchor<K>(&self, offset: f64, key: impl FnOnce(usize) -> K) -> Option<ListAnchor<K>> {
        if self.is_empty() || !offset.is_finite() {
            return None;
        }
        let offset = offset.clamp(0.0, self.position(self.len()));
        let row = self.row_at(offset).min(self.len() - 1);
        Some(ListAnchor {
            key: key(row),
            offset: offset - self.position(row),
        })
    }

    /// Look up the retained key in the updated data. A deleted key leaves any
    /// previous request alone. If the row has shrunk, keep its start in view.
    pub fn restore<K>(
        &mut self,
        anchor: &ListAnchor<K>,
        index: impl FnOnce(&K) -> Option<usize>,
    ) -> bool {
        let Some(row) = index(&anchor.key).filter(|row| *row < self.len()) else {
            return false;
        };
        let within = if (0.0..self.position(row + 1) - self.position(row)).contains(&anchor.offset)
        {
            anchor.offset
        } else {
            0.0
        };
        self.scroll_to = Some(Scroll::Top(row, within));
        true
    }

    fn row_at(&self, offset: f64) -> usize {
        match &self.heights {
            Heights::Fixed { height, .. } => (offset / height).floor() as usize,
            Heights::Variable(prefix) => prefix.partition_point(|y| *y <= offset).saturating_sub(1),
        }
    }

    /// Row containing a logical position measured from the top of the content.
    /// A position outside the list, including the exclusive end, returns None.
    pub fn index_at(&self, offset: f64) -> Option<usize> {
        (0.0..self.position(self.len()))
            .contains(&offset)
            .then(|| self.row_at(offset).min(self.len().saturating_sub(1)))
    }

    fn requested_offset(&mut self, current: f64, height: f64) -> f64 {
        match self.scroll_to.take() {
            None => current,
            Some(Scroll::Top(i, within)) => self.position(i) + within,
            Some(Scroll::Reveal(i)) => {
                let top = self.position(i);
                let bottom = self.position(i + 1);
                current.max(bottom - height).min(top)
            }
        }
    }
    pub fn len(&self) -> usize {
        match &self.heights {
            Heights::Fixed { count, .. } => *count,
            Heights::Variable(prefix) => prefix.len() - 1,
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Start of a row. The position at `len()` is the total height.
    pub fn position(&self, row: usize) -> f64 {
        let row = row.min(self.len());
        match &self.heights {
            Heights::Fixed { height, .. } => *height * row as f64,
            Heights::Variable(prefix) => prefix[row],
        }
    }
    pub fn range(&self, offset: f64, height: f64) -> ListRange {
        let total = self.position(self.len());
        if height <= 0.0 || !height.is_finite() {
            return ListRange {
                rows: 0..0,
                before: 0.0,
                after: total,
                offset: 0.0,
            };
        }
        let offset = offset.max(0.0).min((total - height).max(0.0));
        let end = (offset + height).min(total);
        let first = self.row_at(offset);
        let last = match &self.heights {
            Heights::Fixed { height, .. } => (end / height).ceil() as usize,
            Heights::Variable(prefix) => prefix.partition_point(|y| *y < end),
        };
        let rows =
            first.saturating_sub(self.overscan)..last.saturating_add(self.overscan).min(self.len());
        ListRange {
            before: self.position(rows.start),
            after: total - self.position(rows.end),
            rows,
            offset,
        }
    }

    /// Only the visible rows and overscan call `build`. Supply stable item keys
    /// to preserve retained state when rows are filtered or reordered.
    pub fn show<K: ToString>(
        &mut self,
        ui: &mut Ui<'_>,
        key: impl ToString,
        height: f32,
        mut row_key: impl FnMut(usize) -> K,
        mut build: impl FnMut(&mut Ui<'_>, usize),
    ) -> ListRange {
        ui.panel_with(key, Panel::column().height(height).scroll(), |ui, id| {
            let style = &mut ui.build.nodes.get_mut(id).unwrap().style;
            let offset = self.requested_offset(style.scroll_offset.y, f64::from(height));
            let range = self.range(offset, f64::from(height));
            style.scroll_offset.y = range.offset;
            let mut indices = std::mem::take(&mut self.pins);
            if indices.is_empty() {
                self.show_rows(ui, range.rows.clone(), &mut row_key, &mut build);
            } else {
                indices.extend(range.rows.clone());
                indices.sort_unstable();
                indices.dedup();
                self.show_rows(ui, indices, &mut row_key, &mut build);
            }
            range
        })
        .1
    }
    fn show_rows<K: ToString>(
        &self,
        ui: &mut Ui<'_>,
        indices: impl IntoIterator<Item = usize>,
        row_key: &mut impl FnMut(usize) -> K,
        build: &mut impl FnMut(&mut Ui<'_>, usize),
    ) {
        let mut indices = indices.into_iter().peekable();
        let first = indices.peek().copied().unwrap_or(0);
        spacer(ui, "before", self.position(first));
        let mut next = first;
        for index in indices {
            if next < index {
                spacer(
                    ui,
                    format!("gap:{index}"),
                    self.position(index) - self.position(next),
                );
            }
            let row_height = (self.position(index + 1) - self.position(index)) as f32;
            let row = Panel::column()
                .height(row_height)
                .justify(Justify::Center)
                .edges(Edges {
                    right: 14.0,
                    ..Default::default()
                });
            ui.panel_with(
                format!("row:{}", row_key(index).to_string()),
                row,
                |ui, _| build(ui, index),
            );
            next = index + 1;
        }
        spacer(ui, "after", self.position(self.len()) - self.position(next));
    }
}

fn spacer(ui: &mut Ui<'_>, name: impl ToString, height: f64) {
    ui.panel_with(name, Panel::column().height(height as f32), |_, _| {});
}
