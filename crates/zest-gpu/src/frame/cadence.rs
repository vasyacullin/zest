use std::{collections::VecDeque, time::Duration};

const MAX_GAP: Duration = Duration::from_millis(750);
const SAMPLE_SPAN: Duration = Duration::from_secs(1);
const CAPACITY: usize = 16;

/// A measured interval between two successful native presentations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PresentationInterval {
    /// Host timestamp of the earlier presentation.
    pub start: Duration,
    /// Host timestamp of the following presentation.
    pub end: Duration,
}

impl PresentationInterval {
    /// Elapsed time between presentations, saturating at zero if the clock went back.
    ///
    /// ```
    /// use std::time::Duration;
    /// use zest_gpu::PresentationInterval;
    ///
    /// let frame = PresentationInterval {
    ///     start: Duration::from_millis(980),
    ///     end: Duration::from_secs(1),
    /// };
    /// assert_eq!(frame.duration(), Duration::from_millis(20));
    /// ```
    pub fn duration(self) -> Duration {
        self.end.saturating_sub(self.start)
    }
}

#[derive(Default)]
pub(super) struct Cadence(VecDeque<Duration>);

impl Cadence {
    pub(super) fn present(&mut self, now: Duration) {
        if self.0.back().is_some_and(|last| {
            now.checked_sub(*last)
                .is_none_or(|gap| gap.is_zero() || gap >= MAX_GAP)
        }) {
            self.clear();
        }
        while self.0.len() >= CAPACITY
            || self
                .0
                .front()
                .is_some_and(|first| now - *first > SAMPLE_SPAN)
        {
            self.0.pop_front();
        }
        self.0.push_back(now);
    }

    pub(super) fn clear(&mut self) {
        self.0.clear();
    }

    pub(super) fn intervals(
        &self,
        now: Duration,
    ) -> impl Iterator<Item = PresentationInterval> + '_ {
        let fresh = self.fresh(now);
        self.0
            .iter()
            .zip(self.0.iter().skip(1))
            .filter_map(move |(&start, &end)| fresh.then_some(PresentationInterval { start, end }))
    }

    fn fresh(&self, now: Duration) -> bool {
        self.0
            .back()
            .and_then(|&last| now.checked_sub(last))
            .is_some_and(|age| age < MAX_GAP)
    }

    pub(super) fn fps(&self, now: Duration) -> Option<f64> {
        let last = *self.0.back()?;
        if self.0.len() < 3 || !self.fresh(now) {
            return None;
        }
        let seconds = (last - *self.0.front()?).as_secs_f64();
        Some((self.0.len() - 1) as f64 / seconds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_real_recent_intervals_and_rewarms_after_idle() {
        let mut c = Cadence::default();
        let ms = Duration::from_millis;
        assert_eq!(c.fps(ms(0)), None);
        c.present(ms(0));
        c.present(ms(16));
        assert_eq!(c.fps(ms(16)), None);
        c.present(ms(50));
        assert_eq!(c.fps(ms(65)), Some(40.));
        assert_eq!(c.fps(ms(800)), None);
        c.present(ms(800));
        c.present(ms(820));
        assert_eq!(c.fps(ms(825)), None);
        c.present(ms(840));
        assert_eq!(c.fps(ms(850)), Some(50.));
        c.clear();
        assert_eq!(c.fps(ms(850)), None);
    }

    #[test]
    fn interval_history_uses_real_pairs_and_ignores_idle_gaps() {
        let mut c = Cadence::default();
        let ms = Duration::from_millis;
        c.present(ms(10));
        c.present(ms(23));
        c.present(ms(65));
        assert_eq!(
            c.intervals(ms(65))
                .map(PresentationInterval::duration)
                .collect::<Vec<_>>(),
            vec![ms(13), ms(42)]
        );
        assert_eq!(c.intervals(ms(815)).count(), 0);
        c.present(ms(900));
        assert_eq!(c.intervals(ms(900)).count(), 0);
        c.present(ms(1000));
        assert_eq!(c.intervals(ms(1000)).next().unwrap().start, ms(900));
    }

    #[test]
    fn history_is_bounded_by_time_and_count() {
        let mut c = Cadence::default();
        for i in 0..480 {
            c.present(Duration::from_millis(i * 8));
        }
        assert_eq!(c.0.len(), CAPACITY);
        assert_eq!(c.fps(Duration::from_secs(4)), Some(125.));
        c.clear();
        for i in 0..10 {
            c.present(Duration::from_millis(i * 200));
        }
        assert_eq!(c.0.len(), 6);
        assert_eq!(c.fps(Duration::from_secs(2)), Some(5.));
    }
}
