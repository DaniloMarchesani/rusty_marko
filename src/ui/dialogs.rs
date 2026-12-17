//! Native dialogs: open, save and error messages.
//!
//! They block until the user answers, which is the expected behavior for these dialogs.

use std::path::{Path, PathBuf};

use rfd::{FileDialog, MessageButtons, MessageDialog, MessageLevel};

const MARKDOWN_EXTENSIONS: [&str; 4] = ["md", "markdown", "mdown", "mkd"];

/// Asks for a Markdown file to open.
pub fn pick_file_to_open(current: Option<&Path>) -> Option<PathBuf> {
    with_filters(FileDialog::new(), current).pick_file()
}

/// Asks where to save the document, suggesting `suggested_name`.
pub fn pick_save_location(current: Option<&Path>, suggested_name: &str) -> Option<PathBuf> {
    with_filters(FileDialog::new(), current)
        .set_file_name(suggested_name)
        .save_file()
}

/// Shows an error message.
pub fn show_error(title: &str, error: &anyhow::Error) {
    MessageDialog::new()
        .set_level(MessageLevel::Error)
        .set_title(title)
        .set_description(format!("{error:#}"))
        .set_buttons(MessageButtons::Ok)
        .show();
}

fn with_filters(dialog: FileDialog, current: Option<&Path>) -> FileDialog {
    let dialog = dialog
        .add_filter("Markdown", &MARKDOWN_EXTENSIONS)
        .add_filter("Text", &["txt"])
        .add_filter("All files", &["*"]);
    match current.and_then(Path::parent) {
        Some(folder) => dialog.set_directory(folder),
        None => dialog,
    }
}
