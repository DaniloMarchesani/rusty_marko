//! What the status bar shows, kept up to date cheaply.

use rusty_marko_core::services::stats;

/// Everything the status bar displays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatusInfo {
    /// 1-based cursor line.
    pub line: usize,
    /// 1-based cursor column, in characters.
    pub column: usize,
    /// Words in the document.
    pub words: usize,
}

impl Default for StatusInfo {
    fn default() -> Self {
        Self {
            line: 1,
            column: 1,
            words: 0,
        }
    }
}

/// Recomputes the status only when the text or the cursor change.
#[derive(Debug, Default)]
pub struct StatusTracker {
    /// Last known cursor position (character index), kept while the editor is unfocused.
    cursor: usize,
    info: StatusInfo,
}

impl StatusTracker {
    /// The current status bar content.
    pub fn info(&self) -> StatusInfo {
        self.info
    }

    /// The last known cursor position, as a character index.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Updates the status for `text` with the cursor at `cursor`, and returns whether what
    /// the status bar shows changed. Words are recounted only if `text_changed`.
    pub fn update(&mut self, text: &str, text_changed: bool, cursor: usize) -> bool {
        if !text_changed && cursor == self.cursor {
            return false;
        }
        self.cursor = cursor;
        let (line, column) = stats::line_column(text, cursor);
        let words = if text_changed {
            stats::word_count(text)
        } else {
            self.info.words
        };
        let info = StatusInfo {
            line,
            column,
            words,
        };
        let changed = info != self.info;
        self.info = info;
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_at_line_one_column_one() {
        assert_eq!(StatusTracker::default().info(), StatusInfo::default());
    }

    #[test]
    fn text_change_recounts_words_and_position() {
        let mut tracker = StatusTracker::default();
        assert!(tracker.update("one two\nthree", true, 9));
        assert_eq!(
            tracker.info(),
            StatusInfo {
                line: 2,
                column: 2,
                words: 3
            }
        );
    }

    #[test]
    fn cursor_move_does_not_recount_words() {
        let mut tracker = StatusTracker::default();
        tracker.update("one two", true, 0);
        // A different text without `text_changed` proves words were not recounted.
        assert!(tracker.update("a b c d", false, 3));
        assert_eq!(tracker.info().words, 2);
        assert_eq!(tracker.info().column, 4);
    }

    #[test]
    fn nothing_new_reports_no_change() {
        let mut tracker = StatusTracker::default();
        tracker.update("text", true, 2);
        assert!(!tracker.update("text", false, 2));
        assert_eq!(tracker.cursor(), 2);
    }
}
