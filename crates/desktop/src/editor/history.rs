//! Undo/redo history made of whole-text snapshots, grouped by typing pauses.

/// Edits closer together than this, in seconds, are undone as a single step.
const GROUP_TIMEOUT: f64 = 1.0;
/// Undo steps kept; the oldest are dropped beyond this.
const MAX_STEPS: usize = 200;

/// The text and cursor position at one point in time.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Snapshot {
    /// Full document text.
    pub text: String,
    /// Cursor position as a character index.
    pub cursor: usize,
}

/// Undo and redo stacks around the current state.
#[derive(Debug, Clone, Default)]
pub struct History {
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    /// State after the last recorded edit (or undo/redo).
    current: Snapshot,
    /// Time of the last recorded edit, while a group of edits is still open.
    last_edit: Option<f64>,
}

impl History {
    /// Starts an empty history whose current state is `text`.
    pub fn new(text: &str) -> Self {
        Self {
            current: Snapshot {
                text: text.to_owned(),
                cursor: 0,
            },
            ..Self::default()
        }
    }

    /// Records that the text changed to `text`, with the cursor at `cursor`, at time `now`
    /// (in seconds). Starts a new undo step unless the previous edit was less than
    /// [`GROUP_TIMEOUT`] ago.
    pub fn record(&mut self, text: &str, cursor: usize, now: f64) {
        if text == self.current.text {
            self.current.cursor = cursor;
            return;
        }

        let continues_group = self
            .last_edit
            .is_some_and(|last| now - last < GROUP_TIMEOUT);
        if !continues_group {
            self.undo.push(self.current.clone());
            if self.undo.len() > MAX_STEPS {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
        self.current.text.clear();
        self.current.text.push_str(text);
        self.current.cursor = cursor;
        self.last_edit = Some(now);
    }

    /// Steps back and returns the state to restore, or `None` if there is nothing to undo.
    pub fn undo(&mut self) -> Option<&Snapshot> {
        let previous = self.undo.pop()?;
        self.redo
            .push(std::mem::replace(&mut self.current, previous));
        self.last_edit = None;
        Some(&self.current)
    }

    /// Steps forward and returns the state to restore, or `None` if there is nothing to redo.
    pub fn redo(&mut self) -> Option<&Snapshot> {
        let next = self.redo.pop()?;
        self.undo.push(std::mem::replace(&mut self.current, next));
        self.last_edit = None;
        Some(&self.current)
    }

    /// Whether [`Self::undo`] would do something.
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Whether [`Self::redo`] would do something.
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(text: &str, cursor: usize) -> Snapshot {
        Snapshot {
            text: text.to_owned(),
            cursor,
        }
    }

    #[test]
    fn new_history_has_nothing_to_undo_or_redo() {
        let mut history = History::new("hello");
        assert!(!history.can_undo() && !history.can_redo());
        assert!(history.undo().is_none());
        assert!(history.redo().is_none());
    }

    #[test]
    fn fast_typing_is_undone_as_one_step() {
        let mut history = History::new("");
        history.record("h", 1, 0.0);
        history.record("he", 2, 0.2);
        history.record("hey", 3, 0.4);
        assert_eq!(history.undo(), Some(&snapshot("", 0)));
        assert!(!history.can_undo());
    }

    #[test]
    fn a_pause_starts_a_new_step() {
        let mut history = History::new("");
        history.record("one", 3, 0.0);
        history.record("one two", 7, 5.0);
        assert_eq!(history.undo(), Some(&snapshot("one", 3)));
        assert_eq!(history.undo(), Some(&snapshot("", 0)));
    }

    #[test]
    fn redo_reapplies_what_was_undone() {
        let mut history = History::new("");
        history.record("abc", 3, 0.0);
        history.undo();
        assert_eq!(history.redo(), Some(&snapshot("abc", 3)));
        assert!(!history.can_redo());
    }

    #[test]
    fn editing_after_undo_clears_redo() {
        let mut history = History::new("");
        history.record("abc", 3, 0.0);
        history.undo();
        history.record("x", 1, 10.0);
        assert!(!history.can_redo());
    }

    #[test]
    fn first_edit_after_undo_starts_a_new_step() {
        let mut history = History::new("");
        history.record("a", 1, 0.0);
        history.record("a b", 3, 5.0);
        history.undo();
        // Within the group timeout of the last edit, but undo closed the group.
        history.record("a c", 3, 5.1);
        assert_eq!(history.undo(), Some(&snapshot("a", 1)));
    }

    #[test]
    fn unchanged_text_only_moves_the_cursor() {
        let mut history = History::new("abc");
        history.record("abc", 2, 0.0);
        assert!(!history.can_undo());
    }

    #[test]
    fn oldest_steps_are_dropped() {
        let mut history = History::new("");
        for step in 0..=MAX_STEPS {
            history.record(&step.to_string(), 1, step as f64 * 10.0);
        }
        let mut undone = 0;
        while history.undo().is_some() {
            undone += 1;
        }
        assert_eq!(undone, MAX_STEPS);
    }
}
