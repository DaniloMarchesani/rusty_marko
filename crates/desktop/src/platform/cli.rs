//! Command line arguments.

use std::{ffi::OsString, path::PathBuf};

/// The file to open, from the command line arguments (without the program name).
///
/// The first argument not starting with `-` is the file; flags are ignored, including the
/// `-psn_…` argument macOS may add when launching from the Finder.
pub fn file_argument(args: impl IntoIterator<Item = OsString>) -> Option<PathBuf> {
    args.into_iter()
        .find(|arg| !arg.to_string_lossy().starts_with('-'))
        .map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<OsString> {
        list.iter().map(OsString::from).collect()
    }

    #[test]
    fn no_arguments_means_no_file() {
        assert_eq!(file_argument(args(&[])), None);
    }

    #[test]
    fn first_argument_is_the_file() {
        assert_eq!(
            file_argument(args(&["notes.md", "other.md"])),
            Some(PathBuf::from("notes.md"))
        );
    }

    #[test]
    fn flags_are_skipped() {
        assert_eq!(
            file_argument(args(&["-psn_0_12345", "--verbose", "a.md"])),
            Some(PathBuf::from("a.md"))
        );
        assert_eq!(file_argument(args(&["-psn_0_12345"])), None);
    }
}
