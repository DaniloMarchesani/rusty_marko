//! Live Markdown rendering: turns styled spans into an egui [`LayoutJob`].
//!
//! The text itself is never changed (what you see is still the Markdown you typed);
//! only fonts, sizes and colors vary.

use eframe::egui::{FontId, TextFormat, text::LayoutJob};

use super::theme::{self, Palette};
use crate::markdown::{Style, StyledSpan};

/// Line height as a multiple of the font size, for comfortable reading.
const LINE_SPACING: f32 = 1.5;

/// Builds the layout of `text`, styling each span. `spans` must cover the text in order.
pub fn layout_job(text: &str, spans: &[StyledSpan], palette: &Palette) -> LayoutJob {
    let mut job = LayoutJob::default();
    for span in spans {
        job.append(
            &text[span.range.clone()],
            0.0,
            text_format(span.style, palette),
        );
    }
    job
}

/// How a span with the given logical style looks.
fn text_format(_style: Style, palette: &Palette) -> TextFormat {
    let size = theme::EDITOR_FONT_SIZE;
    TextFormat {
        font_id: FontId::proportional(size),
        line_height: Some(size * LINE_SPACING),
        color: palette.text,
        ..TextFormat::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{markdown::highlight, ui::theme::LIGHT};

    #[test]
    fn job_contains_the_whole_text_unchanged() {
        let text = "# Title\n\nSome **bold** text with `code`.\n";
        let job = layout_job(text, &highlight(text), &LIGHT);
        assert_eq!(job.text, text);
    }

    #[test]
    fn sections_cover_the_text_in_order() {
        let text = "a **b** c\n> d";
        let job = layout_job(text, &highlight(text), &LIGHT);
        let mut end = 0;
        for section in &job.sections {
            assert_eq!(section.byte_range.start.0, end);
            end = section.byte_range.end.0;
        }
        assert_eq!(end, text.len());
    }

    #[test]
    fn plain_text_uses_the_editor_font() {
        let format = text_format(Style::default(), &LIGHT);
        assert_eq!(
            format.font_id,
            FontId::proportional(theme::EDITOR_FONT_SIZE)
        );
        assert_eq!(format.color, LIGHT.text);
    }
}
