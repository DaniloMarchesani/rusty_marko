//! Live Markdown rendering: turns styled spans into an egui [`LayoutJob`].
//!
//! The text itself is never changed (what you see is still the Markdown you typed);
//! only fonts, sizes and colors vary.

use eframe::egui::{FontFamily, FontId, TextFormat, text::LayoutJob};

use super::theme::{self, Palette};
use crate::markdown::{Style, StyledSpan};

/// Line height as a multiple of the font size, for comfortable reading.
const LINE_SPACING: f32 = 1.5;
/// Headings are large already: tighter lines look better.
const HEADING_LINE_SPACING: f32 = 1.3;
/// Font size of each heading level (H1 to H6), relative to body text.
const HEADING_SCALE: [f32; 6] = [2.0, 1.6, 1.35, 1.2, 1.05, 1.0];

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
fn text_format(style: Style, palette: &Palette) -> TextFormat {
    let base = theme::EDITOR_FONT_SIZE;
    let (size, spacing, family) = match style.heading {
        Some(level) => (
            base * heading_scale(level),
            HEADING_LINE_SPACING,
            semibold(),
        ),
        None => (base, LINE_SPACING, FontFamily::Proportional),
    };
    TextFormat {
        font_id: FontId::new(size, family),
        line_height: Some((size * spacing).round()),
        color: palette.text,
        ..TextFormat::default()
    }
}

/// Size multiplier of a heading level; out-of-range levels are clamped to 1-6.
fn heading_scale(level: u8) -> f32 {
    HEADING_SCALE[usize::from(level.clamp(1, 6)) - 1]
}

fn semibold() -> FontFamily {
    FontFamily::Name(theme::SEMIBOLD.into())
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

    fn heading(level: u8) -> TextFormat {
        let style = Style {
            heading: Some(level),
            ..Style::default()
        };
        text_format(style, &LIGHT)
    }

    #[test]
    fn headings_shrink_with_level() {
        for level in 1..6 {
            assert!(heading(level).font_id.size > heading(level + 1).font_id.size);
        }
        assert!(heading(6).font_id.size >= theme::EDITOR_FONT_SIZE);
    }

    #[test]
    fn headings_are_semibold() {
        assert_eq!(heading(1).font_id.family, semibold());
        assert_eq!(heading(6).font_id.family, semibold());
    }

    #[test]
    fn heading_lines_are_tall_enough() {
        let h1 = heading(1);
        assert!(
            h1.line_height
                .is_some_and(|height| height >= h1.font_id.size)
        );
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
