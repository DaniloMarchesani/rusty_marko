//! Application state and the per-frame UI loop.

use std::{
    borrow::Cow,
    ffi::OsString,
    path::{Path, PathBuf},
};

use eframe::egui::{self, KeyboardShortcut};
use rusty_marko_core::{
    models::{Buffer, FileFormat},
    services::{HighlightCache, stats},
};
use rusty_marko_storage::files;

use crate::{
    APP_NAME,
    ui::{
        self as views,
        dialogs::{self, SaveChoice},
        editor_view::EditorRequest,
        menu::{MenuAction, MenuState},
        shortcuts,
        status_bar::StatusInfo,
    },
};

/// Window size on first launch, in logical points.
pub const DEFAULT_WINDOW_SIZE: [f32; 2] = [900.0, 650.0];

/// Smallest size the window can be resized to, in logical points.
pub const MIN_WINDOW_SIZE: [f32; 2] = [400.0, 300.0];

/// Keyboard shortcuts and their commands. Most specific first: `consume_shortcut` ignores
/// extra Shift, so Cmd+Shift+S must be checked before Cmd+S.
const SHORTCUTS: [(KeyboardShortcut, MenuAction); 8] = [
    (shortcuts::REDO, MenuAction::Redo),
    (shortcuts::REDO_ALT, MenuAction::Redo),
    (shortcuts::UNDO, MenuAction::Undo),
    (shortcuts::SAVE_AS, MenuAction::SaveAs),
    (shortcuts::SAVE, MenuAction::Save),
    (shortcuts::NEW, MenuAction::New),
    (shortcuts::OPEN, MenuAction::Open),
    (shortcuts::QUIT, MenuAction::Quit),
];

/// Name shown for a document that has never been saved.
const UNTITLED: &str = "Untitled";

/// Top-level application state.
#[derive(Debug)]
pub struct App {
    /// Path of the open document, `None` for a new unsaved one.
    file_path: Option<PathBuf>,
    /// Line endings and BOM of the open file, restored on save.
    file_format: FileFormat,
    /// Text of the open document.
    buffer: Buffer,
    /// Parsed Markdown of the document, reused across frames.
    highlight_cache: HighlightCache,
    /// Whether the editor should take keyboard focus on the next frame.
    focus_editor: bool,
    /// Hide Markdown syntax except on the cursor line (experimental, off by default).
    hide_markers: bool,
    /// Last known cursor position (character index), kept while the editor is unfocused.
    cursor: usize,
    /// Cached status bar content, recomputed only when the text or cursor change.
    status: StatusInfo,
    /// Title currently shown by the window, so it is only sent again when it changes.
    shown_title: String,
}

impl App {
    /// Creates the app, opening `file` if given. Called once by eframe before the first frame.
    ///
    /// A `file` that does not exist yet starts an empty document that will be saved there.
    pub fn new(cc: &eframe::CreationContext<'_>, file: Option<PathBuf>) -> Self {
        views::theme::install(&cc.egui_ctx);
        let mut app = Self::empty();
        if let Some(path) = file {
            if path.exists() {
                app.load(path);
            } else {
                app.file_path = Some(path);
            }
            app.update_status(true, 0);
        }
        app
    }

    fn empty() -> Self {
        Self {
            file_path: None,
            file_format: FileFormat::default(),
            buffer: Buffer::new(),
            highlight_cache: HighlightCache::new(),
            focus_editor: true,
            hide_markers: false,
            cursor: 0,
            status: StatusInfo::default(),
            shown_title: window_title(None, false),
        }
    }

    /// Handles keyboard shortcuts before the editor sees them, so that e.g. undo goes
    /// through our history instead of the text widget's own.
    fn consume_shortcuts(ctx: &egui::Context) -> Option<MenuAction> {
        ctx.input_mut(|input| {
            SHORTCUTS
                .iter()
                .find(|(shortcut, _)| input.consume_shortcut(shortcut))
                .map(|&(_, action)| action)
        })
    }

    /// Carries out a command and returns where the editor cursor should move, if anywhere.
    fn apply(&mut self, action: MenuAction) -> Option<usize> {
        match action {
            MenuAction::New => self.confirm_discard().then(|| self.new_document()),
            MenuAction::Open => {
                if self.confirm_discard() {
                    self.open_document()
                } else {
                    None
                }
            }
            MenuAction::Save => {
                self.save();
                None
            }
            MenuAction::SaveAs => {
                self.save_as();
                None
            }
            // Handled in `ui`, which can talk to the window.
            MenuAction::Quit => None,
            MenuAction::Undo => self.buffer.undo(),
            MenuAction::Redo => self.buffer.redo(),
            MenuAction::ToggleHideMarkers => {
                self.hide_markers = !self.hide_markers;
                None
            }
        }
    }

    /// Makes sure unsaved changes are not lost: asks the user to save them, discard them or
    /// cancel. Returns whether it is OK to replace or close the document.
    fn confirm_discard(&mut self) -> bool {
        if !self.buffer.is_modified() {
            return true;
        }
        match dialogs::ask_save_changes(&document_name(self.file_path.as_deref())) {
            SaveChoice::Save => self.save(),
            SaveChoice::Discard => true,
            SaveChoice::Cancel => false,
        }
    }

    /// Replaces the document with an empty, untitled one. Returns the new cursor position.
    fn new_document(&mut self) -> usize {
        self.file_path = None;
        self.file_format = FileFormat::default();
        self.buffer = Buffer::new();
        0
    }

    /// Asks for a file and opens it. Returns the new cursor position if a file was opened.
    fn open_document(&mut self) -> Option<usize> {
        let path = dialogs::pick_file_to_open(self.file_path.as_deref())?;
        self.load(path)
    }

    /// Loads `path` as the current document, reporting errors to the user.
    fn load(&mut self, path: PathBuf) -> Option<usize> {
        match files::read(&path) {
            Ok(document) => {
                self.buffer = Buffer::from_saved(document.text);
                self.file_format = document.format;
                self.file_path = Some(path);
                Some(0)
            }
            Err(error) => {
                dialogs::show_error("Could not open the file", &error);
                None
            }
        }
    }

    /// Saves to the current path, or asks for one. Returns whether the document was saved.
    fn save(&mut self) -> bool {
        match self.file_path.clone() {
            Some(path) => self.write_to(path),
            None => self.save_as(),
        }
    }

    /// Asks for a location and saves there. Returns whether the document was saved.
    fn save_as(&mut self) -> bool {
        let suggested = match &self.file_path {
            Some(_) => document_name(self.file_path.as_deref()).into_owned(),
            None => format!("{UNTITLED}.md"),
        };
        match dialogs::pick_save_location(self.file_path.as_deref(), &suggested) {
            Some(path) => self.write_to(path),
            None => false,
        }
    }

    fn write_to(&mut self, path: PathBuf) -> bool {
        match files::write(&path, self.buffer.text(), self.file_format) {
            Ok(()) => {
                self.buffer.mark_saved();
                self.file_path = Some(path);
                true
            }
            Err(error) => {
                dialogs::show_error("Could not save the file", &error);
                false
            }
        }
    }

    /// Recomputes the status bar content if needed and returns whether it changed.
    fn update_status(&mut self, text_changed: bool, cursor: usize) -> bool {
        if !text_changed && cursor == self.cursor {
            return false;
        }
        self.cursor = cursor;
        let text = self.buffer.text();
        let (line, column) = stats::line_column(text, cursor);
        let words = if text_changed {
            stats::word_count(text)
        } else {
            self.status.words
        };
        let status = StatusInfo {
            line,
            column,
            words,
        };
        let changed = status != self.status;
        self.status = status;
        changed
    }

    /// Updates the OS window title if the open document changed.
    fn sync_window_title(&mut self, ctx: &egui::Context) {
        let title = window_title(self.file_path.as_deref(), self.buffer.is_modified());
        if title != self.shown_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.shown_title = title;
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Closing the window (button, Quit, Cmd+Q) must not lose unsaved changes.
        let close_requested = ui.input(|input| input.viewport().close_requested());
        if close_requested && !self.confirm_discard() {
            ui.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }

        let shortcut_action = Self::consume_shortcuts(ui.ctx());

        // Side panels must be added before the central one, which takes the remaining space.
        let menu_state = MenuState {
            can_undo: self.buffer.can_undo(),
            can_redo: self.buffer.can_redo(),
            hide_markers: self.hide_markers,
        };
        let menu_action = views::menu::show(ui, menu_state);
        views::status_bar::show(ui, &document_name(self.file_path.as_deref()), self.status);

        let action = shortcut_action.or(menu_action);
        if action == Some(MenuAction::Quit) {
            ui.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        let cursor = action.and_then(|action| self.apply(action));
        let request = EditorRequest {
            // After a menu click the focus is on the menu: give it back to the text.
            focus: self.focus_editor || menu_action.is_some(),
            cursor,
            hide_markers: self.hide_markers,
            last_cursor: cursor.unwrap_or(self.cursor),
        };
        let output =
            views::editor_view::show(ui, &mut self.buffer, &mut self.highlight_cache, request);
        self.focus_editor = false;

        if output.changed {
            let cursor = output
                .cursor
                .unwrap_or_else(|| self.buffer.text().chars().count());
            let now = ui.input(|input| input.time);
            self.buffer.commit_edit(cursor, now);
        }

        // Undo/redo replace the text too.
        let text_changed = output.changed || cursor.is_some();
        let new_cursor = output.cursor.or(cursor).unwrap_or(self.cursor);
        if self.update_status(text_changed, new_cursor) {
            // The status bar was drawn before the editor: show the new values right away.
            ui.ctx().request_repaint();
        }

        // After the editor, so the title reflects this frame's edits.
        self.sync_window_title(ui.ctx());
    }
}

/// The file to open, from the command line arguments (without the program name).
///
/// The first argument not starting with `-` is the file; flags are ignored, including the
/// `-psn_…` argument macOS may add when launching from the Finder.
pub fn file_argument(args: impl IntoIterator<Item = OsString>) -> Option<PathBuf> {
    args.into_iter()
        .find(|arg| !arg.to_string_lossy().starts_with('-'))
        .map(PathBuf::from)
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
    fn specific_shortcuts_come_before_the_ones_they_contain() {
        for (i, (later, _)) in SHORTCUTS.iter().enumerate() {
            for (earlier, _) in &SHORTCUTS[..i] {
                let shadows = earlier.logical_key == later.logical_key
                    && later.modifiers.contains(earlier.modifiers)
                    && later.modifiers != earlier.modifiers;
                assert!(!shadows, "{earlier:?} would swallow {later:?}");
            }
        }
    }

    #[test]
    fn every_shortcut_is_unique() {
        for (i, (a, _)) in SHORTCUTS.iter().enumerate() {
            assert!(SHORTCUTS[i + 1..].iter().all(|(b, _)| a != b), "{a:?}");
        }
    }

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

    #[test]
    fn new_document_is_untitled() {
        assert_eq!(window_title(None, false), "Untitled — Rusty Marko");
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
}
