//! The file explorer: which folder it shows and its contents, re-read now and then so files
//! created elsewhere appear without a restart.

use std::path::{Path, PathBuf};

use rusty_marko_storage::folders::{self, Entry};

/// Seconds between two automatic re-reads of the folder.
const REFRESH_INTERVAL: f64 = 2.0;

#[derive(Debug, Default)]
pub struct Explorer {
    root: Option<PathBuf>,
    entries: Vec<Entry>,
    /// When the folder was last read (app time in seconds), `None` to read it soon.
    read_at: Option<f64>,
}

impl Explorer {
    /// The folder shown, if any.
    pub fn root(&self) -> Option<&Path> {
        self.root.as_deref()
    }

    /// Its contents, as of the last read.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// Shows `folder`.
    pub fn open(&mut self, folder: PathBuf) {
        self.root = Some(folder);
        self.entries.clear();
        self.read_at = None;
    }

    /// Makes sure the folder of `document` is visible: keeps the current folder if it
    /// contains the document, otherwise shows the document's own folder.
    pub fn reveal(&mut self, document: &Path) {
        let inside = self
            .root
            .as_deref()
            .is_some_and(|root| document.starts_with(root));
        if inside {
            self.read_at = None;
        } else if let Some(parent) = document.parent() {
            self.open(parent.to_owned());
        }
    }

    /// Re-reads the folder if it has not been read for a while. A folder that cannot be read
    /// shows as empty.
    pub fn refresh(&mut self, now: f64) {
        let Some(root) = &self.root else {
            return;
        };
        if self
            .read_at
            .is_some_and(|read_at| now - read_at < REFRESH_INTERVAL)
        {
            return;
        }
        self.entries = folders::list(root).unwrap_or_default();
        self.read_at = Some(now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reveal_keeps_a_folder_that_contains_the_document() {
        let mut explorer = Explorer::default();
        explorer.open(PathBuf::from("/notes"));
        explorer.reveal(Path::new("/notes/work/plan.md"));
        assert_eq!(explorer.root(), Some(Path::new("/notes")));
    }

    #[test]
    fn reveal_switches_to_the_document_folder_otherwise() {
        let mut explorer = Explorer::default();
        explorer.reveal(Path::new("/elsewhere/todo.md"));
        assert_eq!(explorer.root(), Some(Path::new("/elsewhere")));
        explorer.reveal(Path::new("/notes/a.md"));
        assert_eq!(explorer.root(), Some(Path::new("/notes")));
    }

    #[test]
    fn refresh_reads_at_most_every_interval() {
        let dir = std::env::temp_dir()
            .join("rusty_marko_tests")
            .join(format!("explorer-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create dir");
        let mut explorer = Explorer::default();
        explorer.open(dir.clone());
        explorer.refresh(10.0);
        assert!(explorer.entries().is_empty());

        std::fs::write(dir.join("new.md"), "x").expect("write");
        explorer.refresh(10.5);
        assert!(explorer.entries().is_empty(), "read again too soon");
        explorer.refresh(10.0 + REFRESH_INTERVAL);
        assert_eq!(explorer.entries().len(), 1);
    }
}
