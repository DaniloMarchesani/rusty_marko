//! Flattens nested elements into consecutive, non-overlapping styled spans.

use std::ops::Range;

use super::parser::{Element, ElementKind};

/// Logical style of a piece of text: everything that applies to it at once.
///
/// This says *what* the text is, not how it looks; the UI decides colors and fonts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Style {
    /// Heading level 1-6, if inside a heading.
    pub heading: Option<u8>,
    pub emphasis: bool,
    pub strong: bool,
    pub inline_code: bool,
    pub code_block: bool,
    pub quote: bool,
    pub link: bool,
    pub image: bool,
    pub thematic_break: bool,
    pub html: bool,
    /// A list bullet or number.
    pub list_marker: bool,
    /// Markdown syntax (`#`, `**`, `` ` ``, `](url)`...) rather than content.
    pub marker: bool,
}

impl Style {
    /// Adds the effect of being inside an element of `kind`.
    fn apply(&mut self, kind: ElementKind) {
        match kind {
            ElementKind::Heading(level) => self.heading = Some(level),
            ElementKind::Emphasis => self.emphasis = true,
            ElementKind::Strong => self.strong = true,
            ElementKind::InlineCode => self.inline_code = true,
            ElementKind::CodeBlock => self.code_block = true,
            ElementKind::BlockQuote => self.quote = true,
            ElementKind::Link => self.link = true,
            ElementKind::Image => self.image = true,
            ElementKind::ThematicBreak => self.thematic_break = true,
            ElementKind::Html => self.html = true,
            ElementKind::ListMarker => self.list_marker = true,
            ElementKind::Marker => self.marker = true,
        }
    }
}

/// A byte range of the source with the style that applies to all of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StyledSpan {
    pub range: Range<usize>,
    pub style: Style,
}

/// Splits `0..text_len` into consecutive spans, each with the combined style of every
/// element covering it. Neighbours always differ in style; plain text gets [`Style::default`].
pub fn styled_spans(text_len: usize, elements: &[Element]) -> Vec<StyledSpan> {
    // Each element contributes a start and an end boundary.
    let mut boundaries: Vec<(usize, bool, usize)> = elements
        .iter()
        .enumerate()
        .filter(|(_, e)| e.range.start < e.range.end && e.range.end <= text_len)
        .flat_map(|(i, e)| [(e.range.start, true, i), (e.range.end, false, i)])
        .collect();
    boundaries.sort_unstable_by_key(|&(pos, _, _)| pos);

    let mut spans: Vec<StyledSpan> = Vec::new();
    let mut active: Vec<usize> = Vec::new();
    let mut position = 0;
    let mut next = 0;

    while position < text_len {
        let until = boundaries
            .get(next)
            .map_or(text_len, |&(pos, _, _)| pos.min(text_len));
        if until > position {
            let style = combined_style(elements, &active);
            push_merged(&mut spans, position..until, style);
            position = until;
        }
        // Apply every boundary at this position before emitting the next span.
        while let Some(&(pos, is_start, index)) = boundaries.get(next) {
            if pos != position {
                break;
            }
            if is_start {
                active.push(index);
            } else if let Some(slot) = active.iter().position(|&a| a == index) {
                active.swap_remove(slot);
            }
            next += 1;
        }
    }
    spans
}

fn combined_style(elements: &[Element], active: &[usize]) -> Style {
    let mut style = Style::default();
    for &index in active {
        style.apply(elements[index].kind);
    }
    style
}

/// Appends a span, extending the previous one instead if the style is the same.
fn push_merged(spans: &mut Vec<StyledSpan>, range: Range<usize>, style: Style) {
    match spans.last_mut() {
        Some(last) if last.style == style && last.range.end == range.start => {
            last.range.end = range.end;
        }
        _ => spans.push(StyledSpan { range, style }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::markdown::parse;

    fn spans(text: &str) -> Vec<(&str, Style)> {
        styled_spans(text.len(), &parse(text))
            .into_iter()
            .map(|s| (&text[s.range], s.style))
            .collect()
    }

    fn strong() -> Style {
        Style {
            strong: true,
            ..Style::default()
        }
    }

    fn marker(style: Style) -> Style {
        Style {
            marker: true,
            ..style
        }
    }

    #[test]
    fn empty_text_has_no_spans() {
        assert!(styled_spans(0, &[]).is_empty());
    }

    #[test]
    fn plain_text_is_one_default_span() {
        assert_eq!(spans("hello"), [("hello", Style::default())]);
    }

    #[test]
    fn spans_cover_the_whole_text_in_order() {
        let text = "a **b** c";
        assert_eq!(
            spans(text),
            [
                ("a ", Style::default()),
                ("**", marker(strong())),
                ("b", strong()),
                ("**", marker(strong())),
                (" c", Style::default()),
            ]
        );
    }

    #[test]
    fn nested_styles_combine() {
        let heading_link = Style {
            heading: Some(2),
            link: true,
            ..Style::default()
        };
        let heading = Style {
            heading: Some(2),
            ..Style::default()
        };
        assert_eq!(
            spans("## A [b](c)"),
            [
                ("## ", marker(heading)),
                ("A ", heading),
                ("[", marker(heading_link)),
                ("b", heading_link),
                ("](c)", marker(heading_link)),
            ]
        );
    }

    #[test]
    fn bold_italic_combines_both() {
        let result = spans("***x***");
        assert!(result.iter().any(|(_, s)| s.strong && s.emphasis));
        assert_eq!(
            result.iter().map(|(t, _)| *t).collect::<String>(),
            "***x***"
        );
    }

    #[test]
    fn neighbours_never_share_a_style() {
        let text = "# T\n\n*a* *b* plain `c`\n\n> q\n";
        let result = styled_spans(text.len(), &parse(text));
        for pair in result.windows(2) {
            assert_ne!(pair[0].style, pair[1].style);
            assert_eq!(pair[0].range.end, pair[1].range.start);
        }
        assert_eq!(result.first().map(|s| s.range.start), Some(0));
        assert_eq!(result.last().map(|s| s.range.end), Some(text.len()));
    }

    #[test]
    fn out_of_range_elements_are_ignored() {
        let elements = [Element {
            range: 5..50,
            kind: ElementKind::Strong,
        }];
        assert_eq!(styled_spans(10, &elements).len(), 1);
    }
}
