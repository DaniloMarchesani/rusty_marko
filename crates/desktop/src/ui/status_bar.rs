//! Bottom status bar.

use eframe::egui::{self, Align, Frame, Layout, Margin, RichText, Ui};

/// Everything the status bar displays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatusInfo {
    /// 1-based cursor line.
    pub line: usize,
    /// 1-based cursor column, in characters.
    pub column: usize,
    /// Words in the document.
    pub words: usize,
}

impl Default for StatusInfo {
    fn default() -> Self {
        Self {
            line: 1,
            column: 1,
            words: 0,
        }
    }
}

/// Gap between items on the right side.
const ITEM_GAP: f32 = 16.0;

/// Shows the status bar in a panel at the bottom of the window.
pub fn show(ui: &mut Ui, document_name: &str, info: StatusInfo) {
    let frame = Frame::side_top_panel(ui.style()).inner_margin(Margin::symmetric(12, 4));
    egui::Panel::bottom("status_bar")
        .frame(frame)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(muted(document_name));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = ITEM_GAP;
                    ui.label(muted("Markdown"));
                    ui.label(muted(&format_words(info.words)));
                    ui.label(muted(&format!("Ln {}, Col {}", info.line, info.column)));
                });
            });
        });
}

/// "1 word", "42 words", "1,234 words".
fn format_words(words: usize) -> String {
    let unit = if words == 1 { "word" } else { "words" };
    format!("{} {unit}", group_thousands(words))
}

/// Formats a number with comma thousands separators.
fn group_thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Small, secondary text: the status bar should inform without drawing attention.
fn muted(text: &str) -> RichText {
    RichText::new(text).small().weak()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_label_is_singular_for_one() {
        assert_eq!(format_words(0), "0 words");
        assert_eq!(format_words(1), "1 word");
        assert_eq!(format_words(2), "2 words");
    }

    #[test]
    fn large_counts_are_grouped() {
        assert_eq!(format_words(999), "999 words");
        assert_eq!(format_words(1_234), "1,234 words");
        assert_eq!(format_words(1_234_567), "1,234,567 words");
    }
}
