//! Explicit, application-owned transactions. The UI never clones the model.
use std::collections::VecDeque;

/// One reversible model change. Both methods must leave the model and the
/// transaction unmodified on failure. The history keeps a failed step in place.
pub trait Transaction<Model> {
    /// Failure reported by either direction of the change.
    type Error;
    /// Perform the edit, including when replaying a previously reverted change.
    fn apply(&mut self, model: &mut Model) -> Result<(), Self::Error>;
    /// Restore the model to its state before [Self::apply].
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
    /// Keep at most `limit` transactions, evicting the oldest first.
    /// A zero limit still allows [Self::execute] to apply changes.
    pub fn new(limit: usize) -> Self {
        Self {
            limit,
            past: VecDeque::new(),
            future: Vec::new(),
        }
    }

    /// Whether an applied transaction can be reverted.
    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }
    /// Whether an undone transaction can be replayed.
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    /// Forget both stacks without modifying the application model.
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

    /// Apply and record a new transaction. Failure preserves both stacks.
    ///
    /// ```
    /// use zest_extras::{History, Transaction};
    ///
    /// struct Toggle;
    ///
    /// impl Transaction<bool> for Toggle {
    ///     type Error = std::convert::Infallible;
    ///
    ///     fn apply(&mut self, value: &mut bool) -> Result<(), Self::Error> {
    ///         *value = !*value;
    ///         Ok(())
    ///     }
    ///
    ///     fn revert(&mut self, value: &mut bool) -> Result<(), Self::Error> {
    ///         self.apply(value)
    ///     }
    /// }
    ///
    /// let mut history = History::new(8);
    /// let mut enabled = false;
    /// history.execute(&mut enabled, Toggle)?;
    /// assert!(enabled);
    /// assert!(history.undo(&mut enabled)?);
    /// assert!(!enabled);
    /// assert!(history.can_redo());
    /// # Ok::<(), std::convert::Infallible>(())
    /// ```
    pub fn execute<M>(&mut self, model: &mut M, mut change: T) -> Result<(), T::Error>
    where
        T: Transaction<M>,
    {
        change.apply(model)?;
        self.record(change);
        Ok(())
    }

    /// Revert the latest applied change, returning `Ok(false)` for an empty stack.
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

    /// Replay the most recently undone change, returning `Ok(false)` if none remain.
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
