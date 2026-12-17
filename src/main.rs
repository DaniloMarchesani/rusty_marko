//! Rusty Marko entry point: opens the main window and hands control to [`App`].

use rusty_marko::{APP_NAME, app::App};

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default().with_title(APP_NAME),
        ..Default::default()
    };

    eframe::run_native(APP_NAME, options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}
