//! Rusty Marko desktop app: reads the command line and opens the main window.
//!
//! Usage: `rusty_marko [file.md]`
//!
//! - [`app`]: the main state and the per-frame UI loop.
//! - [`state`]: actions, the open document, status bar data.
//! - [`views`]: everything drawn on screen.
//! - [`platform`]: shortcuts, native dialogs, command line.

// Release builds on Windows are GUI apps: no console window opens next to the editor.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod platform;
mod state;
mod views;

#[cfg(test)]
mod perf;
#[cfg(test)]
mod screenshots;

use app::App;

/// Application name, used for the window title and the eframe app id.
const APP_NAME: &str = "Rusty Marko";

fn main() -> eframe::Result {
    let file = platform::cli::file_argument(std::env::args_os().skip(1));

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title(state::document::window_title(file.as_deref(), false))
            .with_inner_size(app::DEFAULT_WINDOW_SIZE)
            .with_min_inner_size(app::MIN_WINDOW_SIZE)
            // macOS: the panels' header rows replace the title bar (see `views::chrome`).
            .with_fullsize_content_view(views::chrome::replaces_title_bar())
            .with_titlebar_shown(!views::chrome::replaces_title_bar())
            .with_title_shown(!views::chrome::replaces_title_bar()),
        ..Default::default()
    };

    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc, file)))),
    )
}
