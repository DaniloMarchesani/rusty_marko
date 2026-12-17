//! The text of the open document, its undo history and whether it has unsaved changes.

use super::history::History;

/// Text of a document plus the last saved version of it.
///
/// "Modified" means the text differs from what was last saved, so typing a
/// character and deleting it again leaves the document unmodified.
///
/// Every edit made through [`Self::text_mut`] must be followed by a call to
/// [`Self::commit_edit`], so it can be undone.
#[derive(Debug, Clone, Default)]
pub struct Buffer {
    text: String,
    /// Content as of the last load or save.
    saved: String,
    history: History,
}

impl Buffer {
    /// Creates an empty, unmodified buffer for a new document.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates an unmodified buffer for text just loaded from disk.
    pub fn from_saved(text: impl Into<String>) -> Self {
        let text = text.into();
        Self {
            history: History::new(&text),
            saved: text.clone(),
            text,
        }
    }

    /// The current text.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Mutable access to the text, for the editor widget to edit in place.
    pub fn text_mut(&mut self) -> &mut String {
        &mut self.text
    }

    /// Whether the text differs from the last saved version.
    pub fn is_modified(&self) -> bool {
        self.text != self.saved
    }

    /// Records the current text as saved.
    pub fn mark_saved(&mut self) {
        self.saved.clone_from(&self.text);
    }

    /// Records an edit made through [`Self::text_mut`] in the undo history.
    ///
    /// `cursor` is the character index of the cursor after the edit, `now` the current
    /// time in seconds (used to group quick edits into one undo step).
    pub fn commit_edit(&mut self, cursor: usize, now: f64) {
        self.history.record(&self.text, cursor, now);
    }

    /// Reverts the last undo step and returns the cursor position to restore.
    pub fn undo(&mut self) -> Option<usize> {
        let snapshot = self.history.undo()?;
        self.text.clone_from(&snapshot.text);
        Some(snapshot.cursor)
    }

    /// Re-applies the last undone step and returns the cursor position to restore.
    pub fn redo(&mut self) -> Option<usize> {
        let snapshot = self.history.redo()?;
        self.text.clone_from(&snapshot.text);
        Some(snapshot.cursor)
    }

    /// Whether there is something to undo.
    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    /// Whether there is something to redo.
    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_buffer_is_empty_and_unmodified() {
        let buffer = Buffer::new();
        assert_eq!(buffer.text(), "");
        assert!(!buffer.is_modified());
    }

    #[test]
    fn loaded_buffer_is_unmodified() {
        let buffer = Buffer::from_saved("# Notes\n");
        assert_eq!(buffer.text(), "# Notes\n");
        assert!(!buffer.is_modified());
    }

    #[test]
    fn editing_marks_modified() {
        let mut buffer = Buffer::from_saved("# Notes");
        buffer.text_mut().push('!');
        assert!(buffer.is_modified());
    }

    #[test]
    fn reverting_an_edit_clears_modified() {
        let mut buffer = Buffer::from_saved("# Notes");
        buffer.text_mut().push('!');
        buffer.text_mut().pop();
        assert!(!buffer.is_modified());
    }

    #[test]
    fn saving_clears_modified() {
        let mut buffer = Buffer::new();
        buffer.text_mut().push_str("hello");
        buffer.mark_saved();
        assert!(!buffer.is_modified());
        assert_eq!(buffer.text(), "hello");
    }

    #[test]
    fn undo_and_redo_restore_text_and_cursor() {
        let mut buffer = Buffer::from_saved("# Notes");
        buffer.text_mut().push_str("!!");
        buffer.commit_edit(9, 0.0);

        assert_eq!(buffer.undo(), Some(0));
        assert_eq!(buffer.text(), "# Notes");
        assert!(!buffer.is_modified());

        assert_eq!(buffer.redo(), Some(9));
        assert_eq!(buffer.text(), "# Notes!!");
        assert!(buffer.is_modified());
    }

    #[test]
    fn nothing_to_undo_leaves_text_alone() {
        let mut buffer = Buffer::from_saved("text");
        assert!(!buffer.can_undo());
        assert_eq!(buffer.undo(), None);
        assert_eq!(buffer.text(), "text");
    }
}
