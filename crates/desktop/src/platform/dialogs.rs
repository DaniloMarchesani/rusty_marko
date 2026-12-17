//! Native dialogs: open, save and error messages.
//!
//! They block until the user answers, which is the expected behavior for these dialogs.

use std::path::{Path, PathBuf};

use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};

const MARKDOWN_EXTENSIONS: [&str; 4] = ["md", "markdown", "mdown", "mkd"];

const SAVE: &str = "Save";
const DONT_SAVE: &str = "Don't Save";
const CANCEL: &str = "Cancel";

/// The answer to "save your changes?".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveChoice {
    Save,
    Discard,
    Cancel,
}

/// Asks whether to save the unsaved changes of `document_name` before they are lost.
pub fn ask_save_changes(document_name: &str) -> SaveChoice {
    let result = MessageDialog::new()
        .set_level(MessageLevel::Warning)
        .set_title("Unsaved changes")
        .set_description(format!(
            "Do you want to save the changes you made to “{document_name}”?\n\n\
             Your changes will be lost if you don't save them."
        ))
        .set_buttons(MessageButtons::YesNoCancelCustom(
            SAVE.into(),
            DONT_SAVE.into(),
            CANCEL.into(),
        ))
        .show();
    save_choice(&result)
}

/// Interprets the dialog result. Some platforms report the standard buttons instead of our
/// labels; anything unexpected counts as Cancel, which never loses data.
fn save_choice(result: &MessageDialogResult) -> SaveChoice {
    match result {
        MessageDialogResult::Yes => SaveChoice::Save,
        MessageDialogResult::No => SaveChoice::Discard,
        MessageDialogResult::Custom(label) if label == SAVE => SaveChoice::Save,
        MessageDialogResult::Custom(label) if label == DONT_SAVE => SaveChoice::Discard,
        _ => SaveChoice::Cancel,
    }
}

/// Asks for a Markdown file to open.
pub fn pick_file_to_open(current: Option<&Path>) -> Option<PathBuf> {
    with_filters(FileDialog::new(), current).pick_file()
}

/// Asks for a folder to show in the file explorer.
pub fn pick_folder(current: Option<&Path>) -> Option<PathBuf> {
    let dialog = FileDialog::new();
    match current {
        Some(folder) => dialog.set_directory(folder),
        None => dialog,
    }
    .pick_folder()
}

/// Asks where to save the document, suggesting `suggested_name`.
pub fn pick_save_location(current: Option<&Path>, suggested_name: &str) -> Option<PathBuf> {
    with_filters(FileDialog::new(), current)
        .set_file_name(suggested_name)
        .save_file()
}

/// Shows an error message.
pub fn show_error(title: &str, error: &rusty_marko_core::Error) {
    MessageDialog::new()
        .set_level(MessageLevel::Error)
        .set_title(title)
        .set_description(error.user_message())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_labels_map_to_choices() {
        let custom = |label: &str| MessageDialogResult::Custom(label.into());
        assert_eq!(save_choice(&custom(SAVE)), SaveChoice::Save);
        assert_eq!(save_choice(&custom(DONT_SAVE)), SaveChoice::Discard);
        assert_eq!(save_choice(&custom(CANCEL)), SaveChoice::Cancel);
    }

    #[test]
    fn standard_buttons_map_to_choices() {
        assert_eq!(save_choice(&MessageDialogResult::Yes), SaveChoice::Save);
        assert_eq!(save_choice(&MessageDialogResult::No), SaveChoice::Discard);
        assert_eq!(
            save_choice(&MessageDialogResult::Cancel),
            SaveChoice::Cancel
        );
    }

    #[test]
    fn anything_unexpected_never_discards() {
        let odd = MessageDialogResult::Custom("Something else".into());
        assert_eq!(save_choice(&odd), SaveChoice::Cancel);
        assert_eq!(save_choice(&MessageDialogResult::Ok), SaveChoice::Cancel);
    }
}
