//! Bottom status bar.

use eframe::egui::{self, Align, Layout, Ui};

/// Shows the status bar in a panel at the bottom of the window.
///
/// `document_name` is shown on the left; cursor position and word count
/// will join it in task 02.4.
pub fn show(ui: &mut Ui, document_name: &str) {
    egui::Panel::bottom("status_bar").show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(document_name);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label("Markdown");
            });
        });
    });
}
