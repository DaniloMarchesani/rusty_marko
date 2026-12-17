//! The status box: a small card floating in the window's bottom-right corner with quiet
//! facts about the document.

use eframe::egui::{
    self, Align2, CornerRadius, Frame, Margin, Order, RichText, Shadow, Stroke, Ui,
};

use super::{chrome, theme};
use crate::state::status::StatusInfo;

/// Gap between items.
const ITEM_GAP: f32 = 16.0;
/// Rounding of the card's corners.
const CORNER_RADIUS: u8 = 8;
/// Average silent reading speed, in words per minute.
const READING_WORDS_PER_MINUTE: usize = 230;

/// Shows the status box over the content, in the window's bottom-right corner, or left of
/// a right panel `right_inset` wide.
pub fn show(ui: &Ui, info: StatusInfo, modified: bool, right_inset: f32) {
    let palette = theme::palette(ui.ctx().theme());
    let frame = Frame::NONE
        .fill(palette.sidebar)
        .stroke(Stroke::new(1.0, palette.border))
        .inner_margin(Margin::symmetric(12, 5))
        .corner_radius(CornerRadius::same(CORNER_RADIUS))
        .shadow(Shadow {
            offset: [0, 2],
            blur: 10,
            spread: 0,
            color: palette.shadow,
        });
    let gap = -f32::from(chrome::FLOAT_GAP) * 1.5;
    egui::Area::new(egui::Id::unique("status_box"))
        .order(Order::Foreground)
        .anchor(Align2::RIGHT_BOTTOM, egui::vec2(gap - right_inset, gap))
        .interactable(false)
        .show(ui.ctx(), |ui| {
            frame.show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = ITEM_GAP;
                    if modified {
                        ui.label(RichText::new("Edited").small().color(palette.accent));
                    }
                    let position = format!("Ln {}, Col {}", info.line, info.column);
                    for text in [
                        position,
                        format_words(info.words),
                        format_reading_time(info.words),
                    ] {
                        ui.label(RichText::new(text).small().weak());
                    }
                });
            });
        });
}

/// "< 1 min read", "3 min read".
fn format_reading_time(words: usize) -> String {
    let minutes = words.div_ceil(READING_WORDS_PER_MINUTE);
    if minutes <= 1 {
        "< 1 min read".to_owned()
    } else {
        format!("{minutes} min read")
    }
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
    fn reading_time_rounds_up_to_whole_minutes() {
        assert_eq!(format_reading_time(0), "< 1 min read");
        assert_eq!(
            format_reading_time(READING_WORDS_PER_MINUTE),
            "< 1 min read"
        );
        assert_eq!(
            format_reading_time(READING_WORDS_PER_MINUTE + 1),
            "2 min read"
        );
        assert_eq!(
            format_reading_time(10 * READING_WORDS_PER_MINUTE),
            "10 min read"
        );
    }

    #[test]
    fn large_counts_are_grouped() {
        assert_eq!(format_words(999), "999 words");
        assert_eq!(format_words(1_234), "1,234 words");
        assert_eq!(format_words(1_234_567), "1,234,567 words");
    }
}
