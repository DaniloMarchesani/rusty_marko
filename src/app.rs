//! Application state and the per-frame UI loop.

use eframe::egui;

/// Top-level application state.
#[derive(Debug, Default)]
pub struct App {}

impl App {
    /// Creates the app. Called once by eframe before the first frame.
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |_ui| {});
    }
}
