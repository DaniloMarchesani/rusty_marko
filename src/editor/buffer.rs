//! The text of the open document and whether it has unsaved changes.

/// Text of a document plus the last saved version of it.
///
/// "Modified" means the text differs from what was last saved, so typing a
/// character and deleting it again leaves the document unmodified.
#[derive(Debug, Clone, Default)]
pub struct Buffer {
    text: String,
    /// Content as of the last load or save.
    saved: String,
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
}
