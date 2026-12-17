//! Live Markdown rendering: turns styled spans into an egui [`LayoutJob`].
//!
//! The text itself is never changed (what you see is still the Markdown you typed);
//! only fonts, sizes and colors vary.

use eframe::egui::{CornerRadius, FontFamily, FontId, Stroke, TextFormat, text::LayoutJob};

use super::theme::{self, Palette};
use crate::markdown::{Style, StyledSpan};

/// Line height as a multiple of the font size, for comfortable reading.
const LINE_SPACING: f32 = 1.5;
/// Headings are large already: tighter lines look better.
const HEADING_LINE_SPACING: f32 = 1.3;
/// Code font size relative to the surrounding text: monospace looks larger at equal size.
const CODE_SCALE: f32 = 0.9;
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
    let (size, spacing) = match style.heading {
        Some(level) => (base * heading_scale(level), HEADING_LINE_SPACING),
        None => (base, LINE_SPACING),
    };
    let family = if style.heading.is_some() || style.strong || style.list_marker {
        semibold()
    } else {
        FontFamily::Proportional
    };
    let mut format = TextFormat {
        font_id: FontId::new(size, family),
        // Computed from the surrounding size so code or markers never change the row height.
        line_height: Some((size * spacing).round()),
        color: palette.text,
        italics: style.emphasis,
        ..TextFormat::default()
    };

    if style.inline_code {
        format.font_id = FontId::monospace(size * CODE_SCALE);
        format.background = palette.code_background;
        format.background_corner_radius = CornerRadius::same(3);
    }
    if style.code_block {
        // No rounding: the background of consecutive glyphs and lines must join up.
        format.font_id = FontId::monospace(size * CODE_SCALE);
        format.background = palette.code_background;
    }
    if style.html {
        format.font_id = FontId::monospace(size * CODE_SCALE);
        format.color = palette.text_muted;
    }
    if style.quote {
        format.color = palette.text_muted;
    }
    if style.list_marker {
        format.color = palette.accent;
    }
    if style.thematic_break {
        // The dashes become a line.
        format.color = palette.text_muted;
        format.strikethrough = Stroke::new(1.5, palette.border);
    }
    if style.link || style.image {
        format.color = palette.accent;
    }
    if style.link {
        format.underline = Stroke::new(1.0, palette.accent.gamma_multiply(0.5));
    }
    // Last, so syntax is dimmed whatever it is part of.
    if style.marker {
        // Syntax recedes so the content stands out; it keeps its size so it stays editable.
        format.color = palette.marker;
        format.underline = Stroke::NONE;
    }
    format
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

    fn styled(style: Style) -> TextFormat {
        text_format(style, &LIGHT)
    }

    #[test]
    fn emphasis_is_italic() {
        assert!(
            styled(Style {
                emphasis: true,
                ..Style::default()
            })
            .italics
        );
        assert!(!styled(Style::default()).italics);
    }

    #[test]
    fn strong_is_semibold() {
        let format = styled(Style {
            strong: true,
            ..Style::default()
        });
        assert_eq!(format.font_id.family, semibold());
    }

    #[test]
    fn strong_emphasis_is_semibold_italic() {
        let format = styled(Style {
            strong: true,
            emphasis: true,
            ..Style::default()
        });
        assert_eq!(format.font_id.family, semibold());
        assert!(format.italics);
    }

    #[test]
    fn inline_code_is_monospace_on_a_background() {
        let format = styled(Style {
            inline_code: true,
            ..Style::default()
        });
        assert_eq!(format.font_id.family, FontFamily::Monospace);
        assert_eq!(format.background, LIGHT.code_background);
    }

    #[test]
    fn inline_code_keeps_the_row_height() {
        let plain = styled(Style::default());
        let code = styled(Style {
            inline_code: true,
            ..Style::default()
        });
        assert_eq!(code.line_height, plain.line_height);
    }

    #[test]
    fn links_are_accented_and_underlined() {
        let format = styled(Style {
            link: true,
            ..Style::default()
        });
        assert_eq!(format.color, LIGHT.accent);
        assert!(format.underline.width > 0.0);
    }

    #[test]
    fn code_blocks_are_monospace_on_a_background() {
        let format = styled(Style {
            code_block: true,
            ..Style::default()
        });
        assert_eq!(format.font_id.family, FontFamily::Monospace);
        assert_eq!(format.background, LIGHT.code_background);
        assert_eq!(format.line_height, styled(Style::default()).line_height);
    }

    #[test]
    fn quotes_are_muted() {
        assert_eq!(
            styled(Style {
                quote: true,
                ..Style::default()
            })
            .color,
            LIGHT.text_muted
        );
    }

    #[test]
    fn list_markers_are_accented() {
        let format = styled(Style {
            list_marker: true,
            ..Style::default()
        });
        assert_eq!(format.color, LIGHT.accent);
        assert_eq!(format.font_id.family, semibold());
    }

    #[test]
    fn thematic_break_is_drawn_as_a_line() {
        let format = styled(Style {
            thematic_break: true,
            ..Style::default()
        });
        assert!(format.strikethrough.width > 0.0);
    }

    #[test]
    fn html_is_muted_monospace() {
        let format = styled(Style {
            html: true,
            ..Style::default()
        });
        assert_eq!(format.font_id.family, FontFamily::Monospace);
        assert_eq!(format.color, LIGHT.text_muted);
    }

    #[test]
    fn markers_are_dimmed_everywhere() {
        for style in [
            Style {
                marker: true,
                ..Style::default()
            },
            Style {
                marker: true,
                heading: Some(1),
                ..Style::default()
            },
            Style {
                marker: true,
                link: true,
                ..Style::default()
            },
            Style {
                marker: true,
                quote: true,
                ..Style::default()
            },
        ] {
            let format = styled(style);
            assert_eq!(format.color, LIGHT.marker, "{style:?}");
            assert_eq!(format.underline, Stroke::NONE, "{style:?}");
        }
    }

    #[test]
    fn heading_markers_keep_the_heading_size() {
        let title = styled(Style {
            heading: Some(1),
            ..Style::default()
        });
        let marker = styled(Style {
            heading: Some(1),
            marker: true,
            ..Style::default()
        });
        assert_eq!(marker.font_id, title.font_id);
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
