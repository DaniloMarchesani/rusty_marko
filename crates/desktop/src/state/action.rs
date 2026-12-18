//! Commands the user can give, from the menu or the keyboard.

use std::path::PathBuf;

use super::view::TextWidth;

/// A command for the app to carry out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    New,
    Open,
    /// Open this document (from the file explorer).
    OpenPath(PathBuf),
    /// Choose the folder shown in the file explorer.
    OpenFolder,
    Save,
    SaveAs,
    Quit,
    Undo,
    Redo,
    /// Show or hide Markdown syntax away from the cursor line.
    ToggleSyntax,
    /// Show or hide the outline panel.
    ToggleOutline,
    /// Move the cursor to this character index (from the outline).
    GoTo(usize),
    /// Show or hide the file sidebar.
    ToggleSidebar,
    /// Change how wide the text column may get.
    SetTextWidth(TextWidth),
    /// Open the Settings window.
    OpenSettings,
}
