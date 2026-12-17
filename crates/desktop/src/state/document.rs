//! The open document: where it lives on disk, how it is encoded, and its text.

use std::{
    borrow::Cow,
    path::{Path, PathBuf},
};

use rusty_marko_core::{
    Result,
    models::{Buffer, FileFormat},
};
use rusty_marko_storage::files;

use crate::APP_NAME;

/// Name shown for a document that has never been saved.
const UNTITLED: &str = "Untitled";

/// The document being edited.
#[derive(Debug, Default)]
pub struct DocumentState {
    /// Where the document is saved, `None` until it is saved for the first time.
    pub path: Option<PathBuf>,
    /// Line endings and BOM of the file, restored on save.
    pub format: FileFormat,
    /// Text, undo history and "modified" state.
    pub buffer: Buffer,
}

impl DocumentState {
    /// A new, empty, untitled document.
    pub fn untitled() -> Self {
        Self::default()
    }

    /// A new, empty document that will be saved at `path`.
    pub fn at(path: PathBuf) -> Self {
        Self {
            path: Some(path),
            ..Self::default()
        }
    }

    /// Reads the document at `path`.
    pub fn open(path: PathBuf) -> Result<Self> {
        let document = files::read(&path)?;
        Ok(Self {
            path: Some(path),
            format: document.format,
            buffer: Buffer::from_saved(document.text),
        })
    }

    /// Writes the document to `path`, which becomes its location.
    pub fn save_to(&mut self, path: PathBuf) -> Result<()> {
        files::write(&path, self.buffer.text(), self.format)?;
        self.buffer.mark_saved();
        self.path = Some(path);
        Ok(())
    }

    /// Name to display: the file name, or "Untitled".
    pub fn name(&self) -> Cow<'_, str> {
        document_name(self.path.as_deref())
    }

    /// Name of the folder holding the document, if it has been saved.
    pub fn folder_name(&self) -> Option<Cow<'_, str>> {
        let folder = self.path.as_deref()?.parent()?.file_name()?;
        Some(folder.to_string_lossy())
    }

    /// Title shown above the text: the file name without its extension.
    pub fn display_title(&self) -> Cow<'_, str> {
        match self.path.as_deref().and_then(Path::file_stem) {
            Some(stem) => stem.to_string_lossy(),
            None => UNTITLED.into(),
        }
    }

    /// File name to suggest in a "Save As" dialog.
    pub fn suggested_file_name(&self) -> String {
        match &self.path {
            Some(_) => self.name().into_owned(),
            None => format!("{UNTITLED}.md"),
        }
    }

    /// Window title for this document.
    pub fn title(&self) -> String {
        window_title(self.path.as_deref(), self.buffer.is_modified())
    }
}

/// Name to display for a document: its file name, or "Untitled" if it has none.
pub fn document_name(path: Option<&Path>) -> Cow<'_, str> {
    path.and_then(Path::file_name)
        .map_or_else(|| UNTITLED.into(), |name| name.to_string_lossy())
}

/// Builds the window title: the document's name followed by the app name,
/// with a leading dot when there are unsaved changes.
pub fn window_title(path: Option<&Path>, modified: bool) -> String {
    let marker = if modified { "● " } else { "" };
    format!("{marker}{} — {APP_NAME}", document_name(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_document_is_untitled() {
        assert_eq!(window_title(None, false), "Untitled — Rusty Marko");
        assert_eq!(DocumentState::untitled().title(), "Untitled — Rusty Marko");
    }

    #[test]
    fn title_shows_file_name_only() {
        let path = Path::new("/home/user/notes/todo.md");
        assert_eq!(window_title(Some(path), false), "todo.md — Rusty Marko");
    }

    #[test]
    fn path_without_file_name_is_untitled() {
        assert_eq!(
            window_title(Some(Path::new("/")), false),
            "Untitled — Rusty Marko"
        );
    }

    #[test]
    fn modified_document_shows_a_dot() {
        assert_eq!(window_title(None, true), "● Untitled — Rusty Marko");
    }

    #[test]
    fn folder_and_title_come_from_the_path() {
        let document = DocumentState::at(PathBuf::from("/home/me/notes/ideas.md"));
        assert_eq!(document.folder_name().as_deref(), Some("notes"));
        assert_eq!(document.display_title(), "ideas");
        let untitled = DocumentState::untitled();
        assert_eq!(untitled.folder_name(), None);
        assert_eq!(untitled.display_title(), "Untitled");
    }

    #[test]
    fn suggested_name_for_save_as() {
        assert_eq!(
            DocumentState::untitled().suggested_file_name(),
            "Untitled.md"
        );
        let at = DocumentState::at(PathBuf::from("/tmp/notes.md"));
        assert_eq!(at.suggested_file_name(), "notes.md");
    }

    #[test]
    fn saving_then_opening_round_trips() {
        let dir = std::env::temp_dir()
            .join("rusty_marko_tests")
            .join(format!("document-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create test dir");
        let path = dir.join("doc.md");

        let mut document = DocumentState::untitled();
        document.buffer.text_mut().push_str("# Saved");
        document.save_to(path.clone()).expect("save");
        assert!(!document.buffer.is_modified());
        assert_eq!(document.name(), "doc.md");

        let reopened = DocumentState::open(path).expect("open");
        assert_eq!(reopened.buffer.text(), "# Saved");
    }
}
