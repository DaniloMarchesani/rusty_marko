//! Rusty Marko entry point: opens the main window and hands control to [`App`].
//!
//! Usage: `rusty_marko [file.md]`

use rusty_marko::{
    APP_NAME,
    app::{self, App},
};

fn main() -> eframe::Result {
    let file = app::file_argument(std::env::args_os().skip(1));

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title(app::window_title(file.as_deref(), false))
            .with_inner_size(app::DEFAULT_WINDOW_SIZE)
            .with_min_inner_size(app::MIN_WINDOW_SIZE),
        ..Default::default()
    };

    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc, file)))),
    )
}
