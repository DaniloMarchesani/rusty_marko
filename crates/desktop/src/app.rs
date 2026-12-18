//! The main state and the per-frame UI loop: wires state, views and platform together.

use std::{borrow::Cow, path::PathBuf};

use eframe::egui;
use rusty_marko_core::{
    models::Settings,
    services::{self as core_services, LinkTarget, OutlineItem},
};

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
        self, chrome, editor::EditorRequest, menu::MenuState, outline::OutlineState,
        sidebar::SidebarState,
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
    editor_cache: views::editor::EditorCache,
    status: StatusTracker,
    /// Headings of the document, and where each starts as a character index; recomputed
    /// when the text changes.
    outline: Vec<OutlineItem>,
    outline_starts: Vec<usize>,
    /// Whether the editor should take keyboard focus on the next frame.
    focus_editor: bool,
    /// Where to put the editor's cursor on the next frame, after the app changed the text
    /// itself (e.g. the space inserted after `##`).
    pending_cursor: Option<usize>,
    view: ViewOptions,
    /// The user's preferences.
    settings: Settings,
    /// The settings as last written to disk, to save only when they change.
    saved_settings: Settings,
    /// Where the settings are stored; `None` if the system has no place for them.
    settings_path: Option<PathBuf>,
    /// Whether the Settings window is open.
    show_settings: bool,
    /// Title currently shown by the window, so it is only sent again when it changes.
    shown_title: String,
    /// Fade played when the theme changes.
    theme_fade: views::transition::ThemeFade,
}

impl App {
    /// Creates the app, opening `file` if given. Called once by eframe before the first frame.
    ///
    /// A `file` that does not exist yet starts an empty document that will be saved there.
    pub fn new(cc: &eframe::CreationContext<'_>, file: Option<PathBuf>) -> Self {
        views::theme::install(&cc.egui_ctx);
        // Tests never read or overwrite the real settings of whoever runs them.
        let settings_path = if cfg!(test) {
            None
        } else {
            rusty_marko_storage::settings::default_path()
        };
        let settings = settings_path
            .as_deref()
            .map_or_else(Settings::default, |path| {
                rusty_marko_storage::settings::load(path)
                    .inspect_err(|error| dialogs::show_error("Could not read the settings", error))
                    .unwrap_or_default()
            });
        views::theme::set_cursor_width(&cc.egui_ctx, settings.cursor_width);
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
            theme_fade: views::transition::ThemeFade::default(),
            document,
            editor_cache: views::editor::EditorCache::new(),
            status,
            focus_editor: true,
            pending_cursor: None,
            view: ViewOptions::default(),
            settings,
            saved_settings: settings,
            settings_path,
            show_settings: false,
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
            Action::OpenSettings => {
                self.show_settings = true;
                None
            }
        }
    }

    /// Opens what a link points to: a web page in the browser, a heading of this document, or
    /// another document. Returns where the cursor should go, if it moves.
    fn follow_link(&mut self, ctx: &egui::Context, target: LinkTarget) -> Option<usize> {
        match target {
            LinkTarget::Url(url) => {
                ctx.open_url(egui::OpenUrl::new_tab(url));
                None
            }
            LinkTarget::Heading(anchor) => self.heading_cursor(&anchor),
            LinkTarget::FootnoteDefinition(byte) | LinkTarget::FootnoteReference(byte) => {
                let text = self.document.buffer.text();
                text.get(..byte).map(|before| before.chars().count())
            }
            LinkTarget::File { path, heading } => {
                let base = self
                    .document
                    .path
                    .as_deref()
                    .and_then(std::path::Path::parent)
                    .or(self.explorer.root());
                let cursor = self.apply(Action::OpenPath(linked_file(base, &path)))?;
                heading
                    .and_then(|anchor| self.heading_cursor(&anchor))
                    .or(Some(cursor))
            }
        }
    }

    /// Character index of the heading with this anchor in the open document.
    fn heading_cursor(&self, anchor: &str) -> Option<usize> {
        let text = self.document.buffer.text();
        let byte = core_services::find_heading(text, anchor)?;
        Some(text[..byte].chars().count())
    }

    /// Applies changed settings at once, and writes them to disk once the user has let go
    /// of the control being dragged (a slider changes them on every frame).
    fn sync_settings(&mut self, ctx: &egui::Context) {
        if ctx.global_style().visuals.text_cursor.stroke.width != self.settings.cursor_width {
            views::theme::set_cursor_width(ctx, self.settings.cursor_width);
        }
        if self.settings == self.saved_settings || ctx.input(|input| input.pointer.any_down()) {
            return;
        }
        if let Some(path) = &self.settings_path
            && let Err(error) = rusty_marko_storage::settings::save(path, &self.settings)
        {
            dialogs::show_error("Could not save the settings", &error);
        }
        // Also after a failure: one error message, not one per frame.
        self.saved_settings = self.settings;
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

/// Turns `##T`, right after the `T` is typed, into `## T` so it becomes a heading at once.
/// Returns the cursor's new position (a character index) if the text was changed.
fn complete_heading(
    buffer: &mut rusty_marko_core::models::Buffer,
    length_before: usize,
    cursor: usize,
) -> Option<usize> {
    let text = buffer.text();
    let cursor_byte = text
        .char_indices()
        .nth(cursor)
        .map_or(text.len(), |(i, _)| i);
    // Only for a single character just typed at the cursor, not for pastes or deletions.
    let typed = text[..cursor_byte].chars().next_back()?;
    if text.len() != length_before + typed.len_utf8() {
        return None;
    }
    let at = core_services::heading_space(text, cursor_byte)?;
    buffer.text_mut().insert(at, ' ');
    Some(cursor + 1)
}

/// Opens `path`, showing an error dialog if that fails.
/// The file a link's `path` names, relative to `base` (the document's folder). A path without
/// an extension may mean a Markdown file (`[notes](notes)` for `notes.md`).
fn linked_file(base: Option<&std::path::Path>, path: &str) -> PathBuf {
    let path = PathBuf::from(path);
    let full = match base {
        Some(base) if path.is_relative() => base.join(&path),
        _ => path,
    };
    let markdown = full.with_extension("md");
    if full.extension().is_none() && !full.exists() && markdown.exists() {
        markdown
    } else {
        full
    }
}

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
        // The top strip of the whole window is its title bar on macOS. Registered first, so
        // any widget added later on top of it keeps its own clicks.
        let window = ui.max_rect();
        // Panels float with gaps around them: the page color must show through the gaps.
        let page = views::theme::palette(ui.ctx().theme()).background;
        ui.painter().rect_filled(window, 0.0, page);
        chrome::title_bar_area(
            ui,
            window.with_max_y(window.top() + chrome::HEADER_HEIGHT),
            "title_bar",
        );
        let mut menu_action = views::ribbon::show(ui, menu_state);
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
        let right_inset = if self.view.show_outline {
            views::outline::WIDTH
        } else {
            0.0
        };
        let modified = self.document.buffer.is_modified();
        views::status_bar::show(ui, self.status.info(), modified, right_inset);
        let title = self.document.display_title().into_owned();

        let clicked_in_panels = menu_action.is_some();
        let action = shortcut_action.or(menu_action);
        if action == Some(Action::Quit) {
            ui.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        let cursor = action
            .and_then(|action| self.apply(action))
            .or(self.pending_cursor.take());
        let request = EditorRequest {
            // After a menu click the focus is on the menu: give it back to the text.
            focus: self.focus_editor || clicked_in_panels,
            cursor,
            view: self.view,
            last_cursor: cursor.unwrap_or(self.status.cursor()),
            title: &title,
            settings: self.settings,
        };
        let buffer = &mut self.document.buffer;
        let length_before = buffer.text().len();
        let output = views::editor::show(ui, buffer, &mut self.editor_cache, request);
        self.focus_editor = false;
        if let Some(byte) = output.open_link {
            let target = core_services::link_at(self.document.buffer.text(), byte);
            if let Some(cursor) = target.and_then(|target| self.follow_link(ui.ctx(), target)) {
                self.pending_cursor = Some(cursor);
                self.focus_editor = true;
            }
            ui.ctx().request_repaint();
        }
        let buffer = &mut self.document.buffer;

        if output.changed {
            let mut cursor = output
                .cursor
                .unwrap_or_else(|| buffer.text().chars().count());
            if let Some(moved) = complete_heading(buffer, length_before, cursor) {
                cursor = moved;
                self.pending_cursor = Some(moved);
            }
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
        let settings_were_open = self.show_settings;
        views::settings::show(ui.ctx(), &mut self.settings, &mut self.show_settings);
        if settings_were_open && !self.show_settings {
            // Back to writing: the text takes the keyboard again.
            self.focus_editor = true;
            ui.ctx().request_repaint();
        }
        self.sync_settings(ui.ctx());
        self.theme_fade.show(ui.ctx());
    }
}

#[cfg(test)]
mod tests {
    use rusty_marko_core::models::Buffer;

    use super::*;

    #[test]
    fn linked_files_resolve_from_the_document_folder() {
        let dir = std::env::temp_dir().join("rusty_marko_links");
        std::fs::create_dir_all(dir.join("sub")).expect("create dir");
        std::fs::write(dir.join("sub/notes.md"), "# Notes\n").expect("write");
        assert_eq!(
            linked_file(Some(&dir), "sub/notes.md"),
            dir.join("sub/notes.md")
        );
        assert_eq!(
            linked_file(Some(&dir), "sub/notes"),
            dir.join("sub/notes.md"),
            "the extension may be left out"
        );
        assert_eq!(
            linked_file(Some(&dir), "/abs/a.md"),
            PathBuf::from("/abs/a.md")
        );
        assert_eq!(linked_file(None, "a.md"), PathBuf::from("a.md"));
    }

    fn typed(before: &str, character: char) -> (Option<usize>, String) {
        let mut buffer = Buffer::new();
        buffer.text_mut().push_str(before);
        let length_before = buffer.text().len();
        buffer.text_mut().push(character);
        let cursor = buffer.text().chars().count();
        let moved = complete_heading(&mut buffer, length_before, cursor);
        (moved, buffer.text().to_owned())
    }

    #[test]
    fn first_letter_after_hashes_gets_a_space() {
        assert_eq!(typed("##", 'T'), (Some(4), "## T".to_owned()));
        assert_eq!(typed("note\n#", 'é'), (Some(8), "note\n# é".to_owned()));
    }

    #[test]
    fn other_edits_are_left_alone() {
        assert_eq!(typed("## ", 'T'), (None, "## T".to_owned()));
        assert_eq!(typed("##T", 'i'), (None, "##Ti".to_owned()));

        // A paste of several characters is not typing.
        let mut buffer = Buffer::new();
        buffer.text_mut().push_str("##Title");
        assert_eq!(complete_heading(&mut buffer, 0, 3), None);
        assert_eq!(buffer.text(), "##Title");
    }
}
