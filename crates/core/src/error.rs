//! Typed errors of the domain, with messages meant for the user.

use std::{
    io::{self, ErrorKind},
    path::PathBuf,
    string::FromUtf8Error,
};

/// Everything that can go wrong with a document.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The file could not be read.
    #[error("Could not open “{}”", .path.display())]
    Open {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    /// The file was read but is not UTF-8 text.
    #[error("“{}” is not a UTF-8 text file", .path.display())]
    NotUtf8 {
        path: PathBuf,
        #[source]
        source: FromUtf8Error,
    },
    /// The folder's contents could not be listed.
    #[error("Could not open the folder “{}”", .path.display())]
    ListFolder {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    /// The settings file is not valid TOML, or a value has the wrong type.
    #[error("The settings file “{}” has a mistake", .path.display())]
    InvalidSettings { path: PathBuf, reason: String },
    /// The file could not be written.
    #[error("Could not save “{}”", .path.display())]
    Save {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

/// Result with the domain [`Error`].
pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    /// A message for the user: what failed and why, in plain words rather than the operating
    /// system's error text when the cause is a common one.
    pub fn user_message(&self) -> String {
        let detail = match self {
            Self::Open { source, .. }
            | Self::Save { source, .. }
            | Self::ListFolder { source, .. } => {
                plain_reason(source.kind()).map_or_else(|| source.to_string(), str::to_owned)
            }
            Self::NotUtf8 { source, .. } => source.to_string(),
            Self::InvalidSettings { reason, .. } => {
                format!("{reason}\n\nThe default settings are used until it is fixed.")
            }
        };
        format!("{self}.\n\n{detail}")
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

#[cfg(test)]
mod tests {
    use super::*;

    fn save_error(kind: ErrorKind) -> Error {
        Error::Save {
            path: PathBuf::from("/notes/a.md"),
            source: io::Error::from(kind),
        }
    }

    #[test]
    fn messages_name_the_file() {
        assert_eq!(
            save_error(ErrorKind::Other).to_string(),
            "Could not save “/notes/a.md”"
        );
    }

    #[test]
    fn common_causes_are_explained_in_plain_words() {
        assert_eq!(
            save_error(ErrorKind::PermissionDenied).user_message(),
            "Could not save “/notes/a.md”.\n\nYou don't have permission to access it."
        );
        let missing = Error::Open {
            path: PathBuf::from("x.md"),
            source: io::Error::from(ErrorKind::NotFound),
        };
        assert!(missing.user_message().contains("does not exist"));
        assert!(!missing.user_message().contains("os error"));
    }

    #[test]
    fn other_causes_keep_the_system_text() {
        let error = Error::Save {
            path: PathBuf::from("a.md"),
            source: io::Error::other("disk on fire"),
        };
        assert!(error.user_message().ends_with("disk on fire"));
    }

    #[test]
    fn invalid_utf8_is_explained() {
        let source = String::from_utf8(vec![0xFF]).expect_err("invalid");
        let error = Error::NotUtf8 {
            path: PathBuf::from("img.md"),
            source,
        };
        let message = error.user_message();
        assert!(
            message.starts_with("“img.md” is not a UTF-8 text file."),
            "{message}"
        );
        assert!(message.contains("invalid utf-8"), "{message}");
    }
}
