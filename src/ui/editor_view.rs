//! The main writing area: a centered text column that fills the window.

use eframe::egui::{self, FontId, Frame, Margin, RichText, ScrollArea, TextEdit, Ui};

use crate::{editor::Buffer, ui::theme};

/// Widest the text column gets, so lines stay comfortable to read on wide windows.
const MAX_COLUMN_WIDTH: f32 = 760.0;
/// Smallest gap between the text and the window edges.
const MIN_SIDE_GAP: f32 = 24.0;
/// Space above the first line and below the last one.
const VERTICAL_PADDING: i8 = 32;

/// Shows the editor in the central panel and returns whether the text changed.
///
/// When `request_focus` is true the editor takes keyboard focus, so the user can
/// type right away.
pub fn show(ui: &mut Ui, buffer: &mut Buffer, request_focus: bool) -> bool {
    let frame = Frame::central_panel(ui.style()).inner_margin(0);
    egui::CentralPanel::default()
        .frame(frame)
        .show(ui, |ui| text_column(ui, buffer, request_focus))
        .inner
}

fn text_column(ui: &mut Ui, buffer: &mut Buffer, request_focus: bool) -> bool {
    // Read before the scroll area: inside it the available height is unbounded.
    let viewport_height = ui.available_height();

    ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            let (side_gap, width) = column_layout(ui.available_width());
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.add_space(side_gap);

                let output = TextEdit::multiline(buffer.text_mut())
                    .id_salt("editor")
                    .frame(Frame::NONE)
                    .margin(Margin::symmetric(0, VERTICAL_PADDING))
                    .font(FontId::proportional(theme::EDITOR_FONT_SIZE))
                    .hint_text(RichText::new("Start writing…").weak())
                    .desired_width(width)
                    // Fill the viewport so a click anywhere below the text still focuses it.
                    .min_size(egui::vec2(width, viewport_height))
                    .lock_focus(true)
                    .show(ui);

                if request_focus {
                    output.response.request_focus();
                }
                output.response.changed()
            })
            .inner
        })
        .inner
}

/// Splits the available width into the left gap and the text column width.
fn column_layout(available_width: f32) -> (f32, f32) {
    let width = (available_width - 2.0 * MIN_SIDE_GAP).clamp(0.0, MAX_COLUMN_WIDTH);
    let side_gap = ((available_width - width) / 2.0).max(0.0);
    (side_gap, width)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrow_window_keeps_minimum_gaps() {
        assert_eq!(
            column_layout(600.0),
            (MIN_SIDE_GAP, 600.0 - 2.0 * MIN_SIDE_GAP)
        );
    }

    #[test]
    fn wide_window_centers_a_capped_column() {
        assert_eq!(column_layout(1760.0), (500.0, MAX_COLUMN_WIDTH));
    }

    #[test]
    fn tiny_window_never_goes_negative() {
        let (side_gap, width) = column_layout(10.0);
        assert!(side_gap >= 0.0 && width >= 0.0);
    }
}
