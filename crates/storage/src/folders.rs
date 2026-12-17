//! Listing the Markdown files of a folder, for the file explorer.

use std::{
    cmp::Ordering,
    fs,
    path::{Path, PathBuf},
};

use rusty_marko_core::{Error, Result};

/// File extensions listed as documents.
const DOCUMENT_EXTENSIONS: [&str; 4] = ["md", "markdown", "mdown", "txt"];
/// How deep folders are explored.
const MAX_DEPTH: usize = 8;
/// Most entries listed in total, so a huge folder cannot freeze the app.
const MAX_ENTRIES: usize = 5_000;

/// A document or a folder in the explorer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// File or folder name.
    pub name: String,
    pub path: PathBuf,
    pub kind: EntryKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryKind {
    Document,
    /// A folder and its contents, in display order.
    Folder(Vec<Entry>),
}

/// The documents of `root` and of its subfolders, in display order: folders first, then by
/// name ignoring case. Hidden entries and folders without documents are left out.
/// Unreadable subfolders are skipped; only an unreadable `root` is an error.
pub fn list(root: &Path) -> Result<Vec<Entry>> {
    let mut budget = MAX_ENTRIES;
    let entries = fs::read_dir(root).map_err(|source| Error::ListFolder {
        path: root.to_owned(),
        source,
    })?;
    Ok(collect(entries, 0, &mut budget))
}

fn collect(entries: fs::ReadDir, depth: usize, budget: &mut usize) -> Vec<Entry> {
    let mut listed = Vec::new();
    for entry in entries.flatten() {
        if *budget == 0 {
            break;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        let kind = if file_type.is_dir() {
            if depth + 1 >= MAX_DEPTH {
                continue;
            }
            let Ok(children) = fs::read_dir(&path) else {
                continue;
            };
            let children = collect(children, depth + 1, budget);
            if children.is_empty() {
                continue;
            }
            EntryKind::Folder(children)
        } else if is_document(&path) {
            EntryKind::Document
        } else {
            continue;
        };
        *budget = budget.saturating_sub(1);
        listed.push(Entry { name, path, kind });
    }
    listed.sort_by(display_order);
    listed
}

fn is_document(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            DOCUMENT_EXTENSIONS
                .iter()
                .any(|known| known.eq_ignore_ascii_case(extension))
        })
}

fn display_order(a: &Entry, b: &Entry) -> Ordering {
    let is_file = |entry: &Entry| matches!(entry.kind, EntryKind::Document);
    is_file(a)
        .cmp(&is_file(b))
        .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir()
            .join("rusty_marko_tests")
            .join(format!("{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create test dir");
        dir
    }

    fn touch(path: &Path) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create parent");
        }
        fs::write(path, "x").expect("write file");
    }

    fn names(entries: &[Entry]) -> Vec<&str> {
        entries.iter().map(|e| e.name.as_str()).collect()
    }

    #[test]
    fn folders_first_then_names_ignoring_case() {
        let root = test_dir("list-order");
        touch(&root.join("b.md"));
        touch(&root.join("A.md"));
        touch(&root.join("zeta/inner.md"));
        let listed = list(&root).expect("list");
        assert_eq!(names(&listed), ["zeta", "A.md", "b.md"]);
        let EntryKind::Folder(children) = &listed[0].kind else {
            panic!("zeta is a folder");
        };
        assert_eq!(names(children), ["inner.md"]);
    }

    #[test]
    fn hidden_other_files_and_empty_folders_are_left_out() {
        let root = test_dir("list-filter");
        touch(&root.join(".hidden.md"));
        touch(&root.join(".git/config.md"));
        touch(&root.join("photo.png"));
        touch(&root.join("images/cat.jpg"));
        touch(&root.join("notes.MD"));
        touch(&root.join("todo.txt"));
        assert_eq!(names(&list(&root).expect("list")), ["notes.MD", "todo.txt"]);
    }

    #[test]
    fn missing_folder_is_an_error() {
        let error = list(&test_dir("list-missing").join("nope")).expect_err("must fail");
        assert!(matches!(error, Error::ListFolder { .. }));
    }
}
