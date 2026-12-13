//! Explicit, application-owned transactions. The UI never clones the model.
use std::collections::VecDeque;

/// One reversible model change. Both methods must leave the model and the
/// transaction unmodified on failure. The history keeps a failed step in place.
pub trait Transaction<Model> {
    type Error;
    fn apply(&mut self, model: &mut Model) -> Result<(), Self::Error>;
    fn revert(&mut self, model: &mut Model) -> Result<(), Self::Error>;
}

/// Bounded undo/redo. Record an entire drag as a single entry on release, or
/// use [Self::execute] to both apply and record a newly prepared change.
pub struct History<T> {
    limit: usize,
    past: VecDeque<T>,
    future: Vec<T>,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            limit,
            past: VecDeque::new(),
            future: Vec::new(),
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    pub fn clear(&mut self) {
        self.past.clear();
        self.future.clear();
    }

    /// Commit a change the application has already made. A new branch drops
    /// the redo stack. A zero limit disables storage without disabling edits.
    pub fn record(&mut self, change: T) {
        self.future.clear();
        if self.limit == 0 {
            return;
        }
        if self.past.len() == self.limit {
            self.past.pop_front();
        }
        self.past.push_back(change);
    }

    pub fn execute<M>(&mut self, model: &mut M, mut change: T) -> Result<(), T::Error>
    where
        T: Transaction<M>,
    {
        change.apply(model)?;
        self.record(change);
        Ok(())
    }

    pub fn undo<M>(&mut self, model: &mut M) -> Result<bool, T::Error>
    where
        T: Transaction<M>,
    {
        let Some(change) = self.past.back_mut() else {
            return Ok(false);
        };
        change.revert(model)?;
        self.future.push(self.past.pop_back().unwrap());
        Ok(true)
    }

    pub fn redo<M>(&mut self, model: &mut M) -> Result<bool, T::Error>
    where
        T: Transaction<M>,
    {
        let Some(change) = self.future.last_mut() else {
            return Ok(false);
        };
        change.apply(model)?;
        self.past.push_back(self.future.pop().unwrap());
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Edit(u8, u8);
    impl Transaction<u8> for Edit {
        type Error = ();
        fn apply(&mut self, value: &mut u8) -> Result<(), ()> {
            if *value != self.0 {
                return Err(());
            }
            *value = self.1;
            Ok(())
        }
        fn revert(&mut self, value: &mut u8) -> Result<(), ()> {
            Edit(self.1, self.0).apply(value)
        }
    }

    #[test]
    fn bounded_history_keeps_failed_steps_and_truncates_redo_on_commit() {
        let mut h = History::new(2);
        let mut value = 0;
        for i in 0..3 {
            h.execute(&mut value, Edit(i, i + 1)).unwrap();
        }
        assert!(h.undo(&mut 8).is_err());
        assert!(h.undo(&mut value).unwrap() && h.undo(&mut value).unwrap());
        assert_eq!(value, 1);
        assert!(!h.undo(&mut value).unwrap());
        assert!(h.execute(&mut value, Edit(9, 10)).is_err());
        assert!(h.redo(&mut 0).is_err());
        assert!(h.redo(&mut value).unwrap());
        assert_eq!(value, 2);
        h.execute(&mut value, Edit(2, 42)).unwrap();
        assert!(!h.can_redo());
        h.clear();
        assert!(!h.can_undo());
        let mut disabled = History::new(0);
        disabled.execute(&mut value, Edit(42, 0)).unwrap();
        assert_eq!(value, 0);
        assert!(!disabled.can_undo());
    }
}
