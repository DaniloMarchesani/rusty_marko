//! Bottom status bar.

use eframe::egui::{self, Align, Frame, Layout, Margin, RichText, Ui};

/// Shows the status bar in a panel at the bottom of the window.
///
/// `document_name` is shown on the left; cursor position and word count
/// will join it in task 02.4.
pub fn show(ui: &mut Ui, document_name: &str) {
    let frame = Frame::side_top_panel(ui.style()).inner_margin(Margin::symmetric(12, 4));
    egui::Panel::bottom("status_bar")
        .frame(frame)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(muted(document_name));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(muted("Markdown"));
                });
            });
        });
}

/// Small, secondary text: the status bar should inform without drawing attention.
fn muted(text: &str) -> RichText {
    RichText::new(text).small().weak()
}
