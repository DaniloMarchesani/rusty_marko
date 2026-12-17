//! Bottom status bar: quiet facts about the document, each with a small icon.

use eframe::egui::{self, Align, Frame, Layout, Margin, RichText, Ui, WidgetAtom};

use super::icons;
use crate::state::status::StatusInfo;

/// Gap between items.
const ITEM_GAP: f32 = 18.0;
/// Size of the item icons.
const ICON_SIZE: f32 = 13.0;
/// Average silent reading speed, in words per minute.
const READING_WORDS_PER_MINUTE: usize = 230;

/// Shows the status bar in a panel at the bottom of the window.
pub fn show(ui: &mut Ui, info: StatusInfo) {
    let frame = Frame::side_top_panel(ui.style()).inner_margin(Margin::symmetric(14, 5));
    egui::Panel::bottom("status_bar")
        .frame(frame)
        .show_separator_line(false)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = ITEM_GAP;
                ui.add(item(icons::MARKDOWN, "Markdown"));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = ITEM_GAP;
                    ui.add(item(icons::READING_TIME, &format_reading_time(info.words)));
                    ui.add(item(icons::WORDS, &format_words(info.words)));
                    let position = format!("Ln {}, Col {}", info.line, info.column);
                    ui.add(item(icons::POSITION, &position));
                });
            });
        });
}

/// An icon and a short text, both small and muted: the status bar should inform without
/// drawing attention.
fn item(glyph: &str, text: &str) -> WidgetAtom<'static> {
    let icon = icons::icon(glyph, ICON_SIZE).weak();
    WidgetAtom::new((icon, RichText::new(text.to_owned()).small().weak()))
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
