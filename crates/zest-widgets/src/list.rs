mod dynamic;

use crate::{ui::KeyText, *};
use dynamic::DynamicRows;
use std::{fmt, ops::Range};
use zest_core::semantics::SemanticRole;

#[derive(Clone, Debug)]
enum Heights {
    Fixed { count: usize, height: f64 },
    Variable(Vec<f64>),
    Dynamic(DynamicRows),
}

/// Fixed-height rows have constant storage and lookup. A variable-height
/// index uses either static prefix sums or a tree for incremental resizing.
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
    /// Stable application key of the first visible row.
    pub key: K,
    /// Distance in logical pixels from the start of that row.
    pub offset: f64,
}

/// A half-open range of rows and the spacers representing unmounted content.
#[derive(Clone, Debug, PartialEq)]
pub struct ListRange {
    /// Rows in the viewport, including overscan. Explicit pins can add offscreen rows.
    pub rows: Range<usize>,
    /// Height before the viewport and overscan range.
    pub before: f64,
    /// Height after the viewport and overscan range.
    pub after: f64,
    /// Clamped absolute scroll offset.
    pub offset: f64,
}

impl ListLayout {
    /// Create equally sized rows without allocating a per-row index.
    /// Row height must be finite and positive and total height must fit in `f32`.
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

    /// Change the length of a fixed-height list without rebuilding it. Returns
    /// false for a variable-height list or an unrepresentable total height.
    /// Overscan is preserved. Removed rows lose their pins and reveal requests.
    /// The scroll offset is clamped on the next [Self::show].
    pub fn resize_fixed(&mut self, count: usize) -> bool {
        let Heights::Fixed { count: old, height } = &mut self.heights else {
            return false;
        };
        if !(*height as f32 * count as f32).is_finite() {
            return false;
        }
        if count < *old {
            self.pins.retain(|&row| row < count);
            if matches!(self.scroll_to, Some(Scroll::Reveal(row)) if row >= count) {
                self.scroll_to = None;
            }
        }
        *old = count;
        true
    }

    /// Build a prefix index for finite positive heights in logical pixels.
    /// Returns `None` if the total overflows or an increment loses precision.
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

    /// Build a variable-height list with allocation-free point updates.
    /// Use this for expandable rows or for heights measured as rows mount.
    /// Construction takes O(n) time and storage. Position, lookup and
    /// [Self::set_row_height] take O(log n), and [Self::row_height] takes O(1).
    ///
    /// Heights must be finite and positive. Returns `None` if the total cannot
    /// fit in `f32`, if storage cannot be reserved, or if the ratio of total
    /// height to the smallest row is too large to guarantee exact `f64`
    /// boundaries. [Self::variable] retains its simpler static prefix index.
    ///
    /// ```
    /// use zest_widgets::ListLayout;
    /// let mut rows = ListLayout::dynamic([24., 36., 24.]).unwrap();
    /// let anchor = rows.anchor(28., |row| row).unwrap();
    /// assert!(rows.set_row_height(0, 80.));
    /// assert_eq!(rows.position(1), 80.);
    /// assert_eq!(rows.index_at(80.), Some(1));
    /// assert!(rows.restore(&anchor, |&row| Some(row)));
    /// ```
    pub fn dynamic(heights: impl IntoIterator<Item = f32>) -> Option<Self> {
        Some(Self {
            heights: Heights::Dynamic(DynamicRows::new(heights)?),
            overscan: 2,
            scroll_to: None,
            pins: Vec::new(),
        })
    }

    /// Height of a single row in logical pixels, or `None` outside the list.
    pub fn row_height(&self, row: usize) -> Option<f32> {
        match &self.heights {
            Heights::Fixed { count, height } => (row < *count).then_some(*height as f32),
            Heights::Variable(prefix) => {
                (row < self.len()).then(|| (prefix[row + 1] - prefix[row]) as f32)
            }
            Heights::Dynamic(index) => index.height(row),
        }
    }

    /// Set one [dynamic](Self::dynamic) row's height. Returns `true` for an
    /// accepted value, including a no-op. Static layouts, unknown rows and
    /// invalid heights or totals return `false` without changing the list.
    ///
    /// Pins and queued reveal targets keep their row indices. A pending
    /// anchor offset outside the resized row resets to the row's top.
    /// To keep the visible record steady as earlier rows resize, capture
    /// [Self::anchor] before editing and call [Self::restore] afterwards.
    pub fn set_row_height(&mut self, row: usize, height: f32) -> bool {
        let Heights::Dynamic(index) = &mut self.heights else {
            return false;
        };
        if !index.set(row, height) {
            return false;
        }
        if let Some(Scroll::Top(target, within)) = &mut self.scroll_to
            && *target == row
            && *within >= f64::from(height)
        {
            *within = 0.;
        }
        true
    }

    /// Include this many rows above and below the viewport. Defaults to two.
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
            Heights::Dynamic(index) => index.locate(offset).0,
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
    /// Number of rows, including those outside the viewport.
    pub fn len(&self) -> usize {
        match &self.heights {
            Heights::Fixed { count, .. } => *count,
            Heights::Variable(prefix) => prefix.len() - 1,
            Heights::Dynamic(index) => index.len(),
        }
    }
    /// Whether the list contains no rows.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Start of a row. The position at `len()` is the total height.
    pub fn position(&self, row: usize) -> f64 {
        let row = row.min(self.len());
        match &self.heights {
            Heights::Fixed { height, .. } => *height * row as f64,
            Heights::Variable(prefix) => prefix[row],
            Heights::Dynamic(index) => index.position(row),
        }
    }
    /// Compute the visible rows plus overscan without consuming a scroll request.
    /// A nonpositive or non-finite viewport height gives an empty range.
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
        let first = self.row_at(offset).min(self.len());
        let last = match &self.heights {
            Heights::Fixed { height, .. } => (end / height).ceil() as usize,
            Heights::Variable(prefix) => prefix.partition_point(|y| *y < end),
            Heights::Dynamic(index) => {
                let (row, top) = index.locate(end);
                row + usize::from(top < end)
            }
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

    /// Only visible, overscanned and explicitly pinned rows call `build`.
    /// Supply stable item keys to preserve state when rows are reordered.
    pub fn show<K: ToString>(
        &mut self,
        ui: &mut Ui<'_>,
        key: impl ToString,
        height: f32,
        row_key: impl FnMut(usize) -> K,
        mut build: impl FnMut(&mut Ui<'_>, usize),
    ) -> ListRange {
        self.show_keyed(ui, key, height, row_key, |ui, index, _| build(ui, index))
    }

    /// Like [Self::show], passing each row's original key into its builder.
    /// Both callbacks run once per mounted row in increasing index order,
    /// even for duplicate pins or pins inside the visible range. Keys must
    /// be unique when converted to text. They do not have to be cloneable.
    pub fn show_keyed<K: ToString>(
        &mut self,
        ui: &mut Ui<'_>,
        key: impl ToString,
        height: f32,
        mut row_key: impl FnMut(usize) -> K,
        build: impl FnMut(&mut Ui<'_>, usize, K),
    ) -> ListRange {
        self.show_impl(
            ui,
            &key.to_string(),
            height,
            |i| {
                let key = row_key(i);
                let name = KeyText::format(format_args!("row:{}", key.to_string()))?;
                Ok((key, name))
            },
            build,
        )
    }

    /// Like [Self::show_keyed], borrowing the list key and formatting each
    /// row key directly into a small buffer. The `row:` prefix and up to 124
    /// bytes of key text fit inline. Longer keys retain their full text.
    ///
    /// Use a stable application ID for each record. Equal key text preserves
    /// the same widget IDs as [Self::show_keyed], including after reordering.
    /// A formatting error is reported by [Context::frame] as
    /// [UiError::InvalidWidget]. The key moves into `build` after formatting.
    ///
    /// ```
    /// use zest_widgets::prelude::*;
    /// fn records(ui: &mut Ui<'_>, rows: &mut ListLayout, data: &[(u64, String)]) {
    ///     rows.show_keyed_ref(ui, "records", 240., |i| data[i].0, |ui, i, _| {
    ///         ui.label_ref(&data[i].1);
    ///     });
    /// }
    /// ```
    pub fn show_keyed_ref<K: fmt::Display>(
        &mut self,
        ui: &mut Ui<'_>,
        key: &str,
        height: f32,
        mut row_key: impl FnMut(usize) -> K,
        build: impl FnMut(&mut Ui<'_>, usize, K),
    ) -> ListRange {
        self.show_impl(
            ui,
            key,
            height,
            |i| {
                let key = row_key(i);
                let name = KeyText::format(format_args!("row:{key}"))?;
                Ok((key, name))
            },
            build,
        )
    }

    fn show_impl<K>(
        &mut self,
        ui: &mut Ui<'_>,
        key: &str,
        height: f32,
        mut row_key: impl FnMut(usize) -> Result<(K, KeyText), fmt::Error>,
        mut build: impl FnMut(&mut Ui<'_>, usize, K),
    ) -> ListRange {
        ui.panel_with_ref(key, Panel::column().height(height).scroll(), |ui, id| {
            let Some(node) = ui.build.nodes.get_mut(id) else {
                return self.range(0., 0.);
            };
            let style = &mut node.style;
            let offset = self.requested_offset(style.scroll_offset.y, f64::from(height));
            let range = self.range(offset, f64::from(height));
            style.scroll_offset.y = range.offset;
            // The viewport is already sorted. Only sort the usually tiny pin
            // set and splice its two disjoint ends around that interval.
            self.pins.sort_unstable();
            self.pins.dedup();
            let before = self.pins.partition_point(|&i| i < range.rows.start);
            let after = self.pins.partition_point(|&i| i < range.rows.end);
            let indices = self.pins[..before]
                .iter()
                .copied()
                .chain(range.rows.clone())
                .chain(self.pins[after..].iter().copied());
            if self
                .show_rows(ui, indices, &mut row_key, &mut build)
                .is_err()
            {
                ui.build.error = Some(UiError::InvalidWidget(id.clone(), "row key formatting"));
            }
            self.pins.clear();
            range
        })
        .1
    }
    fn show_rows<K>(
        &self,
        ui: &mut Ui<'_>,
        indices: impl IntoIterator<Item = usize>,
        row_key: &mut impl FnMut(usize) -> Result<(K, KeyText), fmt::Error>,
        build: &mut impl FnMut(&mut Ui<'_>, usize, K),
    ) -> fmt::Result {
        let mut indices = indices.into_iter().peekable();
        let first = indices.peek().copied().unwrap_or(0);
        spacer(ui, "before", self.position(first));
        let mut next = first;
        for index in indices {
            if next < index {
                spacer(
                    ui,
                    &KeyText::format(format_args!("gap:{index}"))?,
                    self.position(index) - self.position(next),
                );
            }
            let Some(row_height) = self.row_height(index) else {
                continue;
            };
            let row = Panel::column()
                .height(row_height)
                .justify(Justify::Center)
                .edges(Edges {
                    right: 14.0,
                    ..Default::default()
                });
            let (key, name) = row_key(index)?;
            ui.panel_node(&name, row, None, SemanticRole::Group, |ui, _| {
                build(ui, index, key)
            });
            next = index + 1;
        }
        spacer(ui, "after", self.position(self.len()) - self.position(next));
        Ok(())
    }
}

fn spacer(ui: &mut Ui<'_>, name: &str, height: f64) {
    ui.panel_node(
        name,
        Panel::column().height(height as f32),
        None,
        SemanticRole::Group,
        |_, _| {},
    );
}
