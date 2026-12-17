//! Application state and the per-frame UI loop.

use std::path::{Path, PathBuf};

use eframe::egui;

use crate::APP_NAME;

/// Window size on first launch, in logical points.
pub const DEFAULT_WINDOW_SIZE: [f32; 2] = [900.0, 650.0];

/// Smallest size the window can be resized to, in logical points.
pub const MIN_WINDOW_SIZE: [f32; 2] = [400.0, 300.0];

/// Name shown for a document that has never been saved.
const UNTITLED: &str = "Untitled";

/// Top-level application state.
#[derive(Debug)]
pub struct App {
    /// Path of the open document, `None` for a new unsaved one.
    file_path: Option<PathBuf>,
    /// Title currently shown by the window, so it is only sent again when it changes.
    shown_title: String,
}

impl App {
    /// Creates the app. Called once by eframe before the first frame.
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            file_path: None,
            shown_title: window_title(None),
        }
    }

    /// Updates the OS window title if the open document changed.
    fn sync_window_title(&mut self, ctx: &egui::Context) {
        let title = window_title(self.file_path.as_deref());
        if title != self.shown_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.shown_title = title;
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.sync_window_title(ui.ctx());
        egui::CentralPanel::default().show(ui, |_ui| {});
    }
}

/// Builds the window title: the document's file name followed by the app name.
pub fn window_title(path: Option<&Path>) -> String {
    let name = path
        .and_then(Path::file_name)
        .map_or_else(|| UNTITLED.into(), |name| name.to_string_lossy());
    format!("{name} — {APP_NAME}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_document_is_untitled() {
        assert_eq!(window_title(None), "Untitled — Rusty Marko");
    }

    #[test]
    fn title_shows_file_name_only() {
        let path = Path::new("/home/user/notes/todo.md");
        assert_eq!(window_title(Some(path)), "todo.md — Rusty Marko");
    }

    #[test]
    fn path_without_file_name_is_untitled() {
        assert_eq!(window_title(Some(Path::new("/"))), "Untitled — Rusty Marko");
    }
}
