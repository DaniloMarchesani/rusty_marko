//! Reading and writing documents on disk.
//!
//! Documents are edited with `\n` line endings and without a byte order mark; both are
//! remembered on load and restored on save, so a file round-trips unchanged.

use std::{
    fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};

const BOM: &str = "\u{feff}";

/// Line ending style of a file on disk.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LineEnding {
    #[default]
    Lf,
    CrLf,
}

/// How a file was encoded on disk, besides its text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FileFormat {
    pub line_ending: LineEnding,
    /// The file started with a UTF-8 byte order mark.
    pub bom: bool,
}

/// A document as loaded from disk: normalized text plus how to write it back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    pub text: String,
    pub format: FileFormat,
}

/// Reads a UTF-8 text file, normalizing line endings to `\n`.
pub fn read(path: &Path) -> Result<Document> {
    let bytes = fs::read(path).with_context(|| format!("Could not open “{}”", path.display()))?;
    let raw = String::from_utf8(bytes)
        .with_context(|| format!("“{}” is not a UTF-8 text file", path.display()))?;

    let bom = raw.starts_with(BOM);
    let raw = raw.strip_prefix(BOM).unwrap_or(&raw);
    let line_ending = if raw.contains("\r\n") {
        LineEnding::CrLf
    } else {
        LineEnding::Lf
    };
    Ok(Document {
        text: raw.replace("\r\n", "\n"),
        format: FileFormat { line_ending, bom },
    })
}

/// Writes `text` to `path` in the given format.
///
/// The text goes to a temporary file next to the target, which then replaces it: if
/// anything fails midway, the original file is left untouched.
pub fn write(path: &Path, text: &str, format: FileFormat) -> Result<()> {
    let mut contents = String::with_capacity(text.len() + BOM.len());
    if format.bom {
        contents.push_str(BOM);
    }
    match format.line_ending {
        LineEnding::Lf => contents.push_str(text),
        LineEnding::CrLf => contents.push_str(&text.replace('\n', "\r\n")),
    }

    let temp = temp_path(path);
    let result = write_and_replace(&temp, path, contents.as_bytes());
    if result.is_err() {
        // Best effort: the temporary file may not even exist.
        let _ = fs::remove_file(&temp);
    }
    result.with_context(|| format!("Could not save “{}”", path.display()))
}

fn write_and_replace(temp: &Path, path: &Path, contents: &[u8]) -> std::io::Result<()> {
    let mut file = fs::File::create(temp)?;
    file.write_all(contents)?;
    file.sync_all()?;
    drop(file);
    // Keep the permissions of the file being replaced.
    if let Ok(metadata) = fs::metadata(path) {
        fs::set_permissions(temp, metadata.permissions())?;
    }
    fs::rename(temp, path)
}

/// A message for the user: what failed (e.g. `Could not open “a.md”`) and why, in plain
/// words rather than the operating system's error text when the cause is a common one.
pub fn user_message(error: &anyhow::Error) -> String {
    let reason = error
        .chain()
        .find_map(|cause| cause.downcast_ref::<std::io::Error>())
        .and_then(|io_error| plain_reason(io_error.kind()));
    match reason {
        Some(reason) => format!("{error}.\n\n{reason}"),
        None => format!("{error:#}."),
    }
}

fn plain_reason(kind: ErrorKind) -> Option<&'static str> {
    Some(match kind {
        ErrorKind::NotFound => "The file or its folder does not exist.",
        ErrorKind::PermissionDenied => "You don't have permission to access it.",
        ErrorKind::IsADirectory => "It is a folder, not a file.",
        ErrorKind::StorageFull => "The disk is full.",
        ErrorKind::ReadOnlyFilesystem => "The disk or folder is read-only.",
        _ => return None,
    })
}

/// A hidden sibling of `path`, unique to this process.
fn temp_path(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .map_or_else(|| "document".into(), |name| name.to_string_lossy());
    path.with_file_name(format!(".{name}.{}.tmp", std::process::id()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh, empty directory for one test.
    fn test_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir()
            .join("rusty_marko_tests")
            .join(format!("{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create test dir");
        dir
    }

    #[test]
    fn round_trip_keeps_the_text() {
        let path = test_dir("round_trip").join("notes.md");
        write(&path, "# Title\n\nBody ☕\n", FileFormat::default()).expect("write");
        let document = read(&path).expect("read");
        assert_eq!(document.text, "# Title\n\nBody ☕\n");
        assert_eq!(document.format, FileFormat::default());
    }

    #[test]
    fn crlf_files_are_normalized_and_written_back_as_crlf() {
        let path = test_dir("crlf").join("windows.md");
        fs::write(&path, "a\r\nb\r\n").expect("write raw");

        let document = read(&path).expect("read");
        assert_eq!(document.text, "a\nb\n");
        assert_eq!(document.format.line_ending, LineEnding::CrLf);

        write(&path, "a\nb\nc\n", document.format).expect("write");
        assert_eq!(
            fs::read_to_string(&path).expect("read raw"),
            "a\r\nb\r\nc\r\n"
        );
    }

    #[test]
    fn bom_is_hidden_from_the_text_and_preserved() {
        let path = test_dir("bom").join("bom.md");
        fs::write(&path, "\u{feff}# Hi\n").expect("write raw");

        let document = read(&path).expect("read");
        assert_eq!(document.text, "# Hi\n");
        assert!(document.format.bom);

        write(&path, &document.text, document.format).expect("write");
        assert_eq!(
            fs::read_to_string(&path).expect("read raw"),
            "\u{feff}# Hi\n"
        );
    }

    #[test]
    fn saving_replaces_the_file_and_leaves_no_temporary_file() {
        let dir = test_dir("replace");
        let path = dir.join("doc.md");
        fs::write(&path, "old").expect("write raw");
        write(&path, "new", FileFormat::default()).expect("write");

        assert_eq!(fs::read_to_string(&path).expect("read raw"), "new");
        let entries = fs::read_dir(&dir).expect("list").count();
        assert_eq!(entries, 1);
    }

    #[test]
    fn missing_file_error_names_the_file() {
        let path = test_dir("missing").join("nope.md");
        let error = read(&path).expect_err("must fail");
        assert!(format!("{error}").contains("nope.md"));
    }

    #[test]
    fn non_utf8_file_is_rejected() {
        let path = test_dir("binary").join("image.md");
        fs::write(&path, [0xFF, 0xFE, 0x00, 0x80]).expect("write raw");
        let error = read(&path).expect_err("must fail");
        assert!(format!("{error}").contains("not a UTF-8 text file"));
    }

    #[test]
    fn common_errors_get_a_plain_explanation() {
        let path = test_dir("plain").join("nope.md");
        let message = user_message(&read(&path).expect_err("must fail"));
        assert!(message.starts_with("Could not open"), "{message}");
        assert!(message.contains("does not exist"), "{message}");
        assert!(!message.contains("os error"), "{message}");
    }

    #[test]
    fn permission_errors_are_explained() {
        let error = anyhow::Error::from(std::io::Error::from(ErrorKind::PermissionDenied))
            .context("Could not save “a.md”");
        assert_eq!(
            user_message(&error),
            "Could not save “a.md”.\n\nYou don't have permission to access it."
        );
    }

    #[test]
    fn other_errors_keep_their_details() {
        let path = test_dir("details").join("image.md");
        fs::write(&path, [0xFF, 0xFE]).expect("write raw");
        let message = user_message(&read(&path).expect_err("must fail"));
        assert!(message.contains("not a UTF-8 text file"), "{message}");
        assert!(message.contains("invalid utf-8"), "{message}");
    }

    #[test]
    fn saving_over_a_folder_is_explained() {
        let dir = test_dir("folder");
        let message =
            user_message(&write(&dir, "x", FileFormat::default()).expect_err("must fail"));
        assert!(message.starts_with("Could not save"), "{message}");
    }

    #[test]
    fn failed_save_keeps_the_original() {
        let dir = test_dir("failed");
        let path = dir.join("missing-folder").join("doc.md");
        assert!(write(&path, "text", FileFormat::default()).is_err());
        assert!(!path.exists());
    }
}
