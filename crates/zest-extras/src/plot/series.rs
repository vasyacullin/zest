//! A flat hierarchy of equally spaced buckets. Build once per series, then
//! choose one level for the current pixel density without allocating in paint.
use std::{ops::Range, sync::Arc};
use zest_widgets::prelude::{Logical, Rect};

// Smaller buckets are scanned directly, only inside the visible interval.
const BLOCK: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Sample {
    pub index: usize,
    // Index just after the preceding gap. Equal runs can be joined safely
    // even if an arbitrarily long interval between two samples was skipped.
    pub run: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Bucket {
    first: Sample,
    pub low: Sample,
    pub high: Sample,
    last: Sample,
}

impl Bucket {
    fn single(sample: Sample) -> Self {
        Self {
            first: sample,
            low: sample,
            high: sample,
            last: sample,
        }
    }

    fn merge(mut self, right: Self, values: &[f64]) -> Self {
        self.last = right.last;
        if values[right.low.index] < values[self.low.index] {
            self.low = right.low;
        }
        if values[right.high.index] > values[self.high.index] {
            self.high = right.high;
        }
        self
    }

    fn scan(values: &[f64], range: Range<usize>, run: &mut usize) -> Option<Self> {
        let mut bucket: Option<Self> = None;
        for index in range {
            if !values[index].is_finite() {
                *run = index + 1;
                continue;
            }
            let sample = Self::single(Sample { index, run: *run });
            bucket = Some(match bucket {
                Some(left) => left.merge(sample, values),
                None => sample,
            });
        }
        bucket
    }

    pub(super) fn points(self) -> impl Iterator<Item = Sample> {
        let (a, b) = if self.low.index <= self.high.index {
            (self.low, self.high)
        } else {
            (self.high, self.low)
        };
        let mut last = None;
        [self.first, a, b, self.last]
            .into_iter()
            .filter(move |sample| last.replace(sample.index) != Some(sample.index))
    }
}

#[derive(Clone, Default)]
pub(super) struct Series {
    pub values: Arc<[f64]>,
    // Each level follows the previous one, with the final, possibly partial
    // bucket carried up. Empty buckets contain only non-finite readings.
    levels: Arc<[Option<Bucket>]>,
    pub limits: Option<(f64, f64)>,
    pub endpoints: Option<(usize, usize)>,
}

pub(super) struct Window<'a> {
    series: &'a Series,
    pub stride: usize,
    pub range: Range<usize>,
}

impl Series {
    pub(super) fn new(values: Arc<[f64]>) -> Self {
        let n = values.len();
        let mut run = 0;
        let mut levels = Vec::new();
        let root = if n < BLOCK {
            Bucket::scan(&values, 0..n, &mut run)
        } else {
            let leaves = n.div_ceil(BLOCK);
            levels.reserve(2 * leaves + leaves.ilog2() as usize);
            for start in (0..n).step_by(BLOCK) {
                levels.push(Bucket::scan(
                    &values,
                    start..(start + BLOCK).min(n),
                    &mut run,
                ));
            }
            let mut start = 0;
            while levels.len() - start > 1 {
                let end = levels.len();
                for i in (start..end).step_by(2) {
                    let left = levels[i];
                    let right = if i + 1 < end { levels[i + 1] } else { None };
                    levels.push(match (left, right) {
                        (Some(a), Some(b)) => Some(a.merge(b, &values)),
                        _ => left.or(right),
                    });
                }
                start = end;
            }
            levels.last().copied().flatten()
        };
        Self {
            limits: root.map(|b| (values[b.low.index], values[b.high.index])),
            endpoints: root.map(|b| (b.first.index, b.last.index)),
            values,
            levels: if levels.is_empty() {
                Arc::default()
            } else {
                levels.into()
            },
        }
    }

    /// Inspect at most one leaf, then skip missing runs by ascending to
    /// the first sibling with a finite reading in the requested direction.
    pub(super) fn adjacent(&self, index: usize, forward: bool) -> Option<usize> {
        let n = self.values.len();
        if index >= n {
            return None;
        }
        let mut block = index / BLOCK;
        let mut count = n.div_ceil(BLOCK);
        let mut offset = 0;
        let finite = |&i: &usize| self.values[i].is_finite();
        let local = if forward {
            (index + 1..((block + 1) * BLOCK).min(n)).find(finite)
        } else {
            (block * BLOCK..index).rev().find(finite)
        };
        if local.is_some() {
            return local;
        }
        while count > 1 {
            let sibling = block ^ 1;
            if (sibling > block) == forward
                && sibling < count
                && let Some(group) = self.levels[offset + sibling]
            {
                return Some(if forward {
                    group.first.index
                } else {
                    group.last.index
                });
            }
            offset += count;
            count = count.div_ceil(2);
            block /= 2;
        }
        None
    }

    /// Anchor buckets at the start of the series so scrolling cannot change
    /// their membership. Include adjacent segments and overhanging markers.
    pub(super) fn visible(
        &self,
        bounds: Rect<Logical>,
        clip: Rect<Logical>,
        dpi: f64,
        bars: bool,
    ) -> Window<'_> {
        let n = self.values.len();
        let pixels = ((bounds.size.width * dpi).ceil() as usize).max(1);
        let stride = if n <= 48 || (!bars && n <= pixels.saturating_mul(4)) {
            1
        } else {
            n.div_ceil(pixels).next_power_of_two()
        };
        let count = if bounds.intersection(&clip).is_some() {
            n.div_ceil(stride)
        } else {
            0
        };
        let dx = (bounds.size.width / n.max(1) as f64 * stride as f64).max(f64::MIN_POSITIVE);
        let x = clip.origin.x - bounds.origin.x;
        let start = (((x - 5.) / dx).floor() as usize).saturating_sub(1);
        let end = (((x + clip.size.width + 5.) / dx).ceil() as usize).saturating_add(1);
        Window {
            series: self,
            stride,
            range: start.min(count)..end.min(count),
        }
    }
}

impl<'a> Window<'a> {
    pub(super) fn groups(self) -> impl Iterator<Item = (Range<usize>, Bucket)> + 'a {
        let Self {
            series,
            stride,
            range,
        } = self;
        let n = series.values.len();
        let mut offset = 0;
        let mut step = BLOCK;
        while step < stride {
            offset += n.div_ceil(step);
            step *= 2;
        }
        let mut run = 0;
        range.filter_map(move |i| {
            let range = i * stride..((i + 1) * stride).min(n);
            let bucket = if stride < BLOCK || n < BLOCK {
                Bucket::scan(&series.values, range.clone(), &mut run)
            } else {
                series.levels[offset + i]
            };
            bucket.map(|bucket| (range, bucket))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(n: usize) -> Series {
        Series::new(
            (0..n)
                .map(|i| {
                    if i % 137 < 73 {
                        f64::NAN
                    } else {
                        ((i * 13) % 101) as f64 - 53.
                    }
                })
                .collect(),
        )
    }

    #[test]
    fn summaries_match_full_scans_across_partial_levels_and_gaps() {
        for n in [0, 1, 48, 49, 63, 64, 65, 127, 128, 129, 541, 8197, 65_539] {
            let s = data(n);
            for width in [0.5, 1., 3., 18., 63., 400., 8000.] {
                let bounds = Rect::from_xywh(0., 0., width, 200.);
                let mut previous: Option<Sample> = None;
                for (range, group) in s.visible(bounds, bounds, 1., false).groups() {
                    let mut run = s.values[..range.start]
                        .iter()
                        .rposition(|v| !v.is_finite())
                        .map_or(0, |i| i + 1);
                    assert_eq!(Some(group), Bucket::scan(&s.values, range, &mut run));
                    for sample in group.points() {
                        if let Some(prev) = previous {
                            assert!(prev.index < sample.index);
                            assert_eq!(
                                prev.run == sample.run,
                                s.values[prev.index..=sample.index]
                                    .iter()
                                    .all(|v| v.is_finite())
                            );
                        }
                        previous = Some(sample);
                    }
                }
                assert_eq!(previous.map(|p| p.index), s.endpoints.map(|p| p.1));
            }
        }
    }

    #[test]
    fn clipped_windows_keep_edge_neighbors_and_use_physical_resolution() {
        let mut readings = vec![5.; 1_000_000];
        readings[500_001] = f64::MAX;
        readings[500_003] = f64::NAN;
        readings[500_004] = -f64::MAX;
        let s = Series::new(readings.into());
        assert_eq!(s.limits, Some((-f64::MAX, f64::MAX)));
        let bounds = Rect::from_xywh(-4950., 0., 10_000., 320.);
        let clip = Rect::from_xywh(0., 0., 100., 320.);
        let visible: Vec<_> = s.visible(bounds, clip, 1., false).groups().collect();
        assert!(visible.len() < 100);
        assert!(
            visible
                .first()
                .is_some_and(|(range, _)| range.end <= 495_000)
        );
        assert!(
            visible
                .last()
                .is_some_and(|(range, _)| range.start >= 505_000)
        );
        let points: Vec<_> = visible
            .iter()
            .flat_map(|(_, bucket)| bucket.points())
            .collect();
        assert!(points.contains(&Sample {
            index: 500_001,
            run: 0
        }));
        assert!(points.contains(&Sample {
            index: 500_004,
            run: 500_004
        }));
        assert!(s.visible(bounds, clip, 2., false).groups().count() > visible.len());
        let outside = Rect::from_xywh(10_000., 0., 1., 1.);
        assert_eq!(s.visible(bounds, outside, 1., false).groups().count(), 0);
        assert_eq!(
            s.visible(Rect::from_xywh(0., 0., 0., 0.), clip, 1., true)
                .groups()
                .count(),
            0
        );
    }

    #[test]
    fn navigation_matches_linear_search_in_both_directions() {
        for n in [1, 49, 63, 64, 65, 128, 129, 257, 541, 4099] {
            let s = data(n);
            let finite = |&i: &usize| s.values[i].is_finite();
            for i in 0..n {
                assert_eq!(s.adjacent(i, false), (0..i).rev().find(finite));
                assert_eq!(s.adjacent(i, true), (i + 1..n).find(finite));
            }
        }
        let mut values = vec![f64::NAN; 100_001];
        values[0] = 2.;
        values[100_000] = 3.;
        let sparse = Series::new(values.into());
        assert_eq!(sparse.adjacent(0, true), Some(100_000));
        assert_eq!(sparse.adjacent(100_000, false), Some(0));
    }
}
