//! A segment tree over short runs of rows. Heights stay contiguous so
//! looking up a mounted row does not need a tree walk.
const BLOCK: usize = 32;

#[derive(Clone, Copy, Debug)]
struct Span {
    sum: f64,
    minimum: f32,
}

impl Span {
    const EMPTY: Self = Self {
        sum: 0.,
        minimum: f32::INFINITY,
    };

    fn rows(rows: &[f32]) -> Self {
        let mut span = Self::EMPTY;
        for &height in rows {
            span.sum += f64::from(height);
            span.minimum = span.minimum.min(height);
        }
        span
    }

    fn join(self, other: Self) -> Self {
        Self {
            sum: self.sum + other.sum,
            minimum: self.minimum.min(other.minimum),
        }
    }

    fn valid(self) -> bool {
        if self.sum == 0. {
            return true;
        }
        // Every positive f32 in this tree is an integer multiple of at
        // least this unit. Require the full sum to fit the f64 significand
        // in those units, so prefix and search agree at every row boundary
        // even when their additions are grouped differently.
        let unit = f64::from(self.minimum - self.minimum.next_down());
        (self.sum as f32).is_finite() && self.sum < unit * (1_u64 << f64::MANTISSA_DIGITS) as f64
    }
}

#[derive(Clone, Debug)]
pub(super) struct DynamicRows {
    rows: Vec<f32>,
    // One-based heap order. Leaves start at spans.len() / 2.
    spans: Vec<Span>,
}

impl DynamicRows {
    pub(super) fn new(heights: impl IntoIterator<Item = f32>) -> Option<Self> {
        let heights = heights.into_iter();
        let mut rows = Vec::new();
        rows.try_reserve_exact(heights.size_hint().0).ok()?;
        for height in heights {
            if !height.is_finite() || height <= 0. {
                return None;
            }
            if rows.len() == rows.capacity() {
                rows.try_reserve(1).ok()?;
            }
            rows.push(height);
        }
        let base = rows.len().div_ceil(BLOCK).checked_next_power_of_two()?;
        let len = base.checked_mul(2)?;
        let mut spans = Vec::new();
        spans.try_reserve_exact(len).ok()?;
        spans.resize(len, Span::EMPTY);
        for (slot, chunk) in spans[base..].iter_mut().zip(rows.chunks(BLOCK)) {
            *slot = Span::rows(chunk);
        }
        for i in (1..base).rev() {
            spans[i] = spans[2 * i].join(spans[2 * i + 1]);
        }
        spans[1].valid().then_some(Self { rows, spans })
    }

    pub(super) fn len(&self) -> usize {
        self.rows.len()
    }

    pub(super) fn height(&self, row: usize) -> Option<f32> {
        self.rows.get(row).copied()
    }

    pub(super) fn set(&mut self, row: usize, height: f32) -> bool {
        let Some(old) = self.height(row) else {
            return false;
        };
        if !height.is_finite() || height <= 0. {
            return false;
        }
        if old == height {
            return true;
        }
        self.replace(row, height);
        if !self.spans[1].valid() {
            self.replace(row, old);
            return false;
        }
        true
    }

    fn replace(&mut self, row: usize, height: f32) {
        // Recompute the path from its children instead of accumulating deltas.
        // Repeated expand/collapse cycles cannot drift, including after rollback.
        self.rows[row] = height;
        let block = row / BLOCK;
        let mut i = self.spans.len() / 2 + block;
        let start = block * BLOCK;
        self.spans[i] = Span::rows(&self.rows[start..(start + BLOCK).min(self.len())]);
        while i > 1 {
            i /= 2;
            self.spans[i] = self.spans[2 * i].join(self.spans[2 * i + 1]);
        }
    }

    pub(super) fn position(&self, row: usize) -> f64 {
        if row >= self.len() {
            return self.spans[1].sum;
        }
        let block = row / BLOCK;
        let mut i = self.spans.len() / 2 + block;
        let mut top = 0.;
        while i > 1 {
            if i % 2 == 1 {
                top += self.spans[i - 1].sum;
            }
            i /= 2;
        }
        for &height in &self.rows[block * BLOCK..row] {
            top += f64::from(height);
        }
        top
    }

    // The row containing y and its inclusive top, or the one-past-end
    // boundary. Descend using unscrolled coordinates to keep edges exact.
    pub(super) fn locate(&self, y: f64) -> (usize, f64) {
        let total = self.spans[1].sum;
        if y >= total {
            return (self.len(), total);
        }
        let base = self.spans.len() / 2;
        let mut i = 1;
        let mut top = 0.;
        while i < base {
            i *= 2;
            let mid = top + self.spans[i].sum;
            if y >= mid {
                top = mid;
                i += 1;
            }
        }
        let start = (i - base) * BLOCK;
        for (row, &height) in self.rows.iter().enumerate().skip(start).take(BLOCK) {
            let end = top + f64::from(height);
            if y < end {
                return (row, top);
            }
            top = end;
        }
        (self.len(), total)
    }
}
