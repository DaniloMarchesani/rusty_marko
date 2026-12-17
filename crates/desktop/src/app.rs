//! The main state and the per-frame UI loop: wires state, views and platform together.

use std::{borrow::Cow, path::PathBuf};

use eframe::egui;
use rusty_marko_core::services::{self as core_services, HighlightCache, OutlineItem};

use crate::{
    platform::{
        dialogs::{self, SaveChoice},
        shortcuts,
    },
    state::{
        action::Action, document::DocumentState, explorer::Explorer, status::StatusTracker,
        view::ViewOptions,
    },
    views::{
        self, chrome, editor::EditorRequest, header::HeaderState, menu::MenuState,
        outline::OutlineState, sidebar::SidebarState,
    },
};

/// Window size on first launch, in logical points.
pub const DEFAULT_WINDOW_SIZE: [f32; 2] = [1200.0, 780.0];

/// Smallest size the window can be resized to, in logical points.
pub const MIN_WINDOW_SIZE: [f32; 2] = [400.0, 300.0];

/// Top-level application state.
#[derive(Debug)]
pub struct App {
    document: DocumentState,
    /// The folder listed in the sidebar.
    explorer: Explorer,
    /// Parsed Markdown of the document, reused across frames.
    highlight_cache: HighlightCache,
    status: StatusTracker,
    /// Headings of the document, and where each starts as a character index; recomputed
    /// when the text changes.
    outline: Vec<OutlineItem>,
    outline_starts: Vec<usize>,
    /// Whether the editor should take keyboard focus on the next frame.
    focus_editor: bool,
    view: ViewOptions,
    /// Title currently shown by the window, so it is only sent again when it changes.
    shown_title: String,
}

impl App {
    /// Creates the app, opening `file` if given. Called once by eframe before the first frame.
    ///
    /// A `file` that does not exist yet starts an empty document that will be saved there.
    pub fn new(cc: &eframe::CreationContext<'_>, file: Option<PathBuf>) -> Self {
        views::theme::install(&cc.egui_ctx);
        let document = match file {
            Some(path) if path.exists() => open_or_report(path).unwrap_or_default(),
            Some(path) => DocumentState::at(path),
            None => DocumentState::untitled(),
        };
        let mut status = StatusTracker::default();
        status.update(document.buffer.text(), true, 0);
        let mut explorer = Explorer::default();
        if let Some(path) = &document.path {
            explorer.reveal(path);
        }
        let mut app = Self {
            explorer,
            outline: Vec::new(),
            outline_starts: Vec::new(),
            shown_title: document.title(),
            document,
            highlight_cache: HighlightCache::new(),
            status,
            focus_editor: true,
            view: ViewOptions::default(),
        };
        app.update_outline();
        app
    }

    fn update_outline(&mut self) {
        let text = self.document.buffer.text();
        self.outline = core_services::outline(text);
        self.outline_starts = self
            .outline
            .iter()
            .map(|item| text[..item.start].chars().count())
            .collect();
    }

    /// Carries out a command and returns where the editor cursor should move, if anywhere.
    fn apply(&mut self, action: Action) -> Option<usize> {
        match action {
            Action::New => self.confirm_discard().then(|| {
                self.document = DocumentState::untitled();
                0
            }),
            Action::Open => {
                if self.confirm_discard() {
                    self.open()
                } else {
                    None
                }
            }
            Action::OpenPath(path) => {
                if self.confirm_discard() {
                    self.open_path(path)
                } else {
                    None
                }
            }
            Action::OpenFolder => {
                if let Some(folder) = dialogs::pick_folder(self.explorer.root()) {
                    self.explorer.open(folder);
                    self.view.show_sidebar = true;
                }
                None
            }
            Action::Save => {
                self.save();
                None
            }
            Action::SaveAs => {
                self.save_as();
                None
            }
            // Handled in `ui`, which can talk to the window.
            Action::Quit => None,
            Action::Undo => self.document.buffer.undo(),
            Action::Redo => self.document.buffer.redo(),
            Action::ToggleOutline => {
                self.view.show_outline = !self.view.show_outline;
                None
            }
            Action::GoTo(cursor) => Some(cursor),
            Action::ToggleSidebar => {
                self.view.show_sidebar = !self.view.show_sidebar;
                None
            }
            Action::ToggleSyntax => {
                self.view.show_syntax = !self.view.show_syntax;
                None
            }
            Action::SetTextWidth(width) => {
                self.view.text_width = width;
                None
            }
        }
    }

    /// Makes sure unsaved changes are not lost: asks the user to save them, discard them or
    /// cancel. Returns whether it is OK to replace or close the document.
    fn confirm_discard(&mut self) -> bool {
        if !self.document.buffer.is_modified() {
            return true;
        }
        match dialogs::ask_save_changes(&self.document.name()) {
            SaveChoice::Save => self.save(),
            SaveChoice::Discard => true,
            SaveChoice::Cancel => false,
        }
    }

    /// Asks for a file and opens it. Returns the new cursor position if a file was opened.
    fn open(&mut self) -> Option<usize> {
        let near = self.document.path.as_deref().or(self.explorer.root());
        let path = dialogs::pick_file_to_open(near)?;
        self.open_path(path)
    }

    /// Opens `path` and shows it in the explorer. Returns the new cursor position.
    fn open_path(&mut self, path: PathBuf) -> Option<usize> {
        self.document = open_or_report(path)?;
        if let Some(path) = &self.document.path {
            self.explorer.reveal(path);
        }
        Some(0)
    }

    /// Saves to the current path, or asks for one. Returns whether the document was saved.
    fn save(&mut self) -> bool {
        match self.document.path.clone() {
            Some(path) => self.save_to(path),
            None => self.save_as(),
        }
    }

    /// Asks for a location and saves there. Returns whether the document was saved.
    fn save_as(&mut self) -> bool {
        let suggested = self.document.suggested_file_name();
        match dialogs::pick_save_location(self.document.path.as_deref(), &suggested) {
            Some(path) => self.save_to(path),
            None => false,
        }
    }

    fn save_to(&mut self, path: PathBuf) -> bool {
        match self.document.save_to(path.clone()) {
            Ok(()) => {
                self.explorer.reveal(&path);
                true
            }
            Err(error) => {
                dialogs::show_error("Could not save the file", &error);
                false
            }
        }
    }

    /// Updates the OS window title if the open document changed.
    fn sync_window_title(&mut self, ctx: &egui::Context) {
        let title = self.document.title();
        if title != self.shown_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.shown_title = title;
        }
    }
}

/// Opens `path`, showing an error dialog if that fails.
fn open_or_report(path: PathBuf) -> Option<DocumentState> {
    DocumentState::open(path)
        .inspect_err(|error| dialogs::show_error("Could not open the file", error))
        .ok()
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        // Closing the window (button, Quit, Cmd+Q) must not lose unsaved changes.
        let close_requested = ui.input(|input| input.viewport().close_requested());
        if close_requested && !self.confirm_discard() {
            ui.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }

        let shortcut_action = shortcuts::consume(ui.ctx());

        // Side panels must be added before the central one, which takes the remaining space.
        let menu_state = MenuState {
            can_undo: self.document.buffer.can_undo(),
            can_redo: self.document.buffer.can_redo(),
            view: self.view,
        };
        chrome::place_window_buttons(ui, frame);
        let document_name = self.document.name();
        let folder_name = self.document.folder_name();
        let mut menu_action = views::ribbon::show(ui);
        if self.view.show_sidebar {
            self.explorer.refresh(ui.input(|input| input.time));
            let root_name = self.explorer.root().map(|root| match root.file_name() {
                Some(name) => name.to_string_lossy(),
                None => Cow::Owned(root.display().to_string()),
            });
            let sidebar = SidebarState {
                folder_name: root_name.as_deref(),
                entries: self.explorer.entries(),
                current: self.document.path.as_deref(),
            };
            menu_action = views::sidebar::show(ui, sidebar).or(menu_action);
        }
        if self.view.show_outline {
            let cursor = self.status.cursor();
            let current = self
                .outline_starts
                .iter()
                .rposition(|&start| start <= cursor);
            let outline = OutlineState {
                items: &self.outline,
                starts: &self.outline_starts,
                current,
            };
            menu_action = views::outline::show(ui, outline).or(menu_action);
        }
        views::status_bar::show(ui, self.status.info());
        let header = HeaderState {
            menu: menu_state,
            folder_name: folder_name.as_deref(),
            document_name: &document_name,
            modified: self.document.buffer.is_modified(),
            at_window_corner: !self.view.show_sidebar,
        };
        menu_action = views::header::show(ui, header).or(menu_action);
        let title = self.document.display_title().into_owned();
        drop((document_name, folder_name));

        let clicked_in_panels = menu_action.is_some();
        let action = shortcut_action.or(menu_action);
        if action == Some(Action::Quit) {
            ui.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        let cursor = action.and_then(|action| self.apply(action));
        let request = EditorRequest {
            // After a menu click the focus is on the menu: give it back to the text.
            focus: self.focus_editor || clicked_in_panels,
            cursor,
            view: self.view,
            last_cursor: cursor.unwrap_or(self.status.cursor()),
            title: &title,
        };
        let buffer = &mut self.document.buffer;
        let output = views::editor::show(ui, buffer, &mut self.highlight_cache, request);
        self.focus_editor = false;

        if output.changed {
            let cursor = output
                .cursor
                .unwrap_or_else(|| buffer.text().chars().count());
            let now = ui.input(|input| input.time);
            buffer.commit_edit(cursor, now);
        }

        // Undo/redo and opening a file replace the text too.
        let text_changed = output.changed || cursor.is_some();
        let new_cursor = output.cursor.or(cursor).unwrap_or(self.status.cursor());
        if self.status.update(buffer.text(), text_changed, new_cursor) {
            // The status bar was drawn before the editor: show the new values right away.
            ui.ctx().request_repaint();
        }
        if text_changed {
            self.update_outline();
        }

        // After the editor, so the title reflects this frame's edits.
        self.sync_window_title(ui.ctx());
    }
}
