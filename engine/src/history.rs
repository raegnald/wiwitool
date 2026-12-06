//! Bounded undo/redo snapshot history with real-time gesture grouping.

use std::collections::VecDeque;

const DEFAULT_MAX_UNDO_STEPS: usize = 100;

#[derive(Debug, Clone)]
pub struct History<T> {
    undo_stack: VecDeque<T>,
    redo_stack: Vec<T>,
    max_steps: usize,
    active_gesture: Option<T>,
}

impl<T> History<T> {
    pub fn new(max_steps: usize) -> Self {
        Self {
            undo_stack: VecDeque::with_capacity(max_steps),
            redo_stack: Vec::new(),
            max_steps,
            active_gesture: None,
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn undo_len(&self) -> usize {
        self.undo_stack.len()
    }

    pub fn redo_len(&self) -> usize {
        self.redo_stack.len()
    }

    pub fn is_gesture_active(&self) -> bool {
        self.active_gesture.is_some()
    }

    pub fn record(&mut self, before: T) {
        if self.active_gesture.is_some() {
            return;
        }

        self.push_undo(before);
        self.redo_stack.clear();
    }

    pub fn begin_gesture(&mut self, current: T)
    where
        T: PartialEq,
    {
        if self.active_gesture.is_some() {
            self.commit_gesture(&current);
        }

        self.active_gesture = Some(current);
    }

    pub fn commit_gesture(&mut self, current: &T)
    where
        T: PartialEq,
    {
        let Some(before) = self.active_gesture.take() else {
            return;
        };

        if &before != current {
            self.push_undo(before);
            self.redo_stack.clear();
        }
    }

    pub fn cancel_gesture(&mut self) -> Option<T> {
        self.active_gesture.take()
    }

    pub fn undo(&mut self, current: T) -> Option<T> {
        let previous = self.undo_stack.pop_back()?;

        self.redo_stack.push(current);
        Some(previous)
    }

    pub fn redo(&mut self, current: T) -> Option<T> {
        let next = self.redo_stack.pop()?;

        self.push_undo(current);
        Some(next)
    }

    pub fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.active_gesture = None;
    }

    fn push_undo(&mut self, state: T) {
        if self.max_steps == 0 {
            return;
        }

        if self.undo_stack.len() >= self.max_steps {
            self.undo_stack.pop_front();
        }

        self.undo_stack.push_back(state);
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_UNDO_STEPS)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn undo_and_redo_restore_exact_states() {
        let mut h = History::new(10);
        let mut state = 0;

        h.record(state);
        state = 1;
        h.record(state);
        state = 2;

        state = h.undo(state).unwrap();
        assert_eq!(state, 1);

        state = h.redo(state).unwrap();
        assert_eq!(state, 2);
    }

    #[test]
    fn new_mutation_after_undo_clears_redo_stack() {
        let mut h = History::new(10);

        h.record(0);
        h.record(1);

        let state = h.undo(2).unwrap();
        assert!(h.can_redo());

        h.record(state);
        assert!(!h.can_redo());
    }

    #[test]
    fn max_steps_evicts_oldest_snapshots() {
        let mut h = History::new(2);

        h.record(0);
        h.record(1);
        h.record(2);

        assert_eq!(h.undo_len(), 2);
        assert_eq!(h.undo(3), Some(2));
        assert_eq!(h.undo(2), Some(1));
        assert_eq!(h.undo(1), None);
    }

    #[test]
    fn gesture_collapses_edits_and_ignores_noop() {
        let mut h = History::new(10);

        h.begin_gesture(0);
        h.record(1);
        h.record(2);
        h.commit_gesture(&5);

        assert_eq!(h.undo_len(), 1);
        assert_eq!(h.undo(5), Some(0));

        h.begin_gesture(0);
        h.commit_gesture(&0);
        assert_eq!(h.undo_len(), 0);
    }

    #[test]
    fn cancel_gesture_returns_initial_state_without_recording() {
        let mut h = History::new(10);

        h.begin_gesture(10);
        assert_eq!(h.cancel_gesture(), Some(10));
        assert_eq!(h.undo_len(), 0);
        assert!(!h.is_gesture_active());
    }
}
