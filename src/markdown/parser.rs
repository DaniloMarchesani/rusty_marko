//! Finds Markdown elements and where they are in the source text.

use std::ops::Range;

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

use super::markers;

/// The kind of a Markdown element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ElementKind {
    /// ATX (`# Title`) or setext (underlined) heading, with its level 1-6.
    Heading(u8),
    /// `*text*` or `_text_`.
    Emphasis,
    /// `**text**` or `__text__`.
    Strong,
    /// `` `code` ``.
    InlineCode,
    /// Fenced or indented code block.
    CodeBlock,
    /// `> quote`.
    BlockQuote,
    /// `[text](url)`, `<url>` and reference links.
    Link,
    /// `![alt](src)`.
    Image,
    /// `---`, `***` or `___` on its own line.
    ThematicBreak,
    /// Raw HTML, inline or as a block.
    Html,
    /// A list bullet (`-`) or number (`1.`).
    ListMarker,
    /// Syntax characters rather than content: `#`, `**`, backticks, `](url)`, `>`...
    Marker,
}

/// A Markdown element and the byte range it covers in the source, syntax included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    pub range: Range<usize>,
    pub kind: ElementKind,
}

/// A link or image whose closing event has not been seen yet.
struct OpenLink {
    range: Range<usize>,
    /// Byte range spanned by the link text (or image alt text), once any is seen.
    content: Option<Range<usize>>,
}

impl OpenLink {
    fn include(&mut self, range: &Range<usize>) {
        let content = self.content.get_or_insert(range.clone());
        content.start = content.start.min(range.start);
        content.end = content.end.max(range.end);
    }

    /// Everything outside the link text is syntax: `[`, `![`, `](url "title")`, `<`, `>`.
    fn markers(&self) -> Vec<Range<usize>> {
        match &self.content {
            Some(content) => [self.range.start..content.start, content.end..self.range.end]
                .into_iter()
                .filter(|r| !r.is_empty())
                .collect(),
            None => vec![self.range.clone()],
        }
    }
}

/// The backslash of an escape like `\*` right before `start`, if there is one.
///
/// The parser leaves the backslash out of the text it reports, so the text starts just
/// after it.
fn escape_before(text: &str, start: usize) -> Option<Range<usize>> {
    let bytes = text.as_bytes();
    let escapes_punctuation = start >= 1
        && bytes[start - 1] == b'\\'
        && bytes.get(start).is_some_and(u8::is_ascii_punctuation);
    // `\\` is an escaped backslash, not an escape of what follows.
    let backslash_is_escaped = start >= 2 && bytes[start - 2] == b'\\';
    (escapes_punctuation && !backslash_is_escaped).then(|| start - 1..start)
}

/// Parses CommonMark `text` and returns its elements, ordered by where they start.
///
/// Elements can nest (a link inside a heading, markers inside both); ranges are byte
/// offsets into `text`.
pub fn parse(text: &str) -> Vec<Element> {
    let mut elements = Vec::new();
    let mut open_links: Vec<OpenLink> = Vec::new();
    let mut push = |range: Range<usize>, kind: ElementKind| elements.push(Element { range, kind });

    for (event, range) in Parser::new_ext(text, Options::empty()).into_offset_iter() {
        let is_link_boundary = matches!(
            event,
            Event::Start(Tag::Link { .. } | Tag::Image { .. })
                | Event::End(TagEnd::Link | TagEnd::Image)
        );
        if !is_link_boundary && let Some(link) = open_links.last_mut() {
            link.include(&range);
        }

        match event {
            Event::Start(tag) => match tag {
                Tag::Heading { level, .. } => {
                    push(range.clone(), ElementKind::Heading(level as u8));
                    markers::heading(text, range)
                        .into_iter()
                        .for_each(|m| push(m, ElementKind::Marker));
                }
                Tag::Emphasis | Tag::Strong => {
                    let (kind, width) = if matches!(tag, Tag::Strong) {
                        (ElementKind::Strong, 2)
                    } else {
                        (ElementKind::Emphasis, 1)
                    };
                    push(range.clone(), kind);
                    markers::delimiters(range, width)
                        .into_iter()
                        .for_each(|m| push(m, ElementKind::Marker));
                }
                Tag::CodeBlock(_) => {
                    push(range.clone(), ElementKind::CodeBlock);
                    markers::code_fences(text, range)
                        .into_iter()
                        .for_each(|m| push(m, ElementKind::Marker));
                }
                Tag::BlockQuote(_) => {
                    push(range.clone(), ElementKind::BlockQuote);
                    markers::quote(text, range)
                        .into_iter()
                        .for_each(|m| push(m, ElementKind::Marker));
                }
                Tag::Item => {
                    if let Some(marker) = markers::list_marker(text, range) {
                        push(marker, ElementKind::ListMarker);
                    }
                }
                Tag::Link { .. } | Tag::Image { .. } => {
                    let kind = if matches!(tag, Tag::Image { .. }) {
                        ElementKind::Image
                    } else {
                        ElementKind::Link
                    };
                    push(range.clone(), kind);
                    // A link nested in another's text (an image inside a link) is part of it.
                    if let Some(parent) = open_links.last_mut() {
                        parent.include(&range);
                    }
                    open_links.push(OpenLink {
                        range,
                        content: None,
                    });
                }
                Tag::HtmlBlock => push(range, ElementKind::Html),
                _ => {}
            },
            Event::End(TagEnd::Link | TagEnd::Image) => {
                if let Some(link) = open_links.pop() {
                    link.markers()
                        .into_iter()
                        .for_each(|m| push(m, ElementKind::Marker));
                }
            }
            Event::Code(_) => {
                push(range.clone(), ElementKind::InlineCode);
                markers::code_span(text, range)
                    .into_iter()
                    .for_each(|m| push(m, ElementKind::Marker));
            }
            Event::Text(_) => {
                if let Some(backslash) = escape_before(text, range.start) {
                    push(backslash, ElementKind::Marker);
                }
            }
            Event::InlineHtml(_) => push(range, ElementKind::Html),
            Event::Rule => push(range, ElementKind::ThematicBreak),
            _ => {}
        }
    }

    // Stable: an element keeps coming before the markers that start where it starts.
    elements.sort_by_key(|e| e.range.start);
    elements
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Kinds and source slices of the elements found in `text`, markers excluded.
    fn found(text: &str) -> Vec<(ElementKind, &str)> {
        parse(text)
            .into_iter()
            .filter(|e| e.kind != ElementKind::Marker && e.kind != ElementKind::ListMarker)
            .map(|e| (e.kind, &text[e.range]))
            .collect()
    }

    /// Source slices of the syntax markers found in `text`.
    fn markers(text: &str) -> Vec<&str> {
        parse(text)
            .into_iter()
            .filter(|e| e.kind == ElementKind::Marker)
            .map(|e| &text[e.range])
            .collect()
    }

    #[test]
    fn plain_text_has_no_elements() {
        assert!(parse("just some words").is_empty());
    }

    #[test]
    fn atx_headings_carry_their_level() {
        assert_eq!(found("# One"), [(ElementKind::Heading(1), "# One")]);
        assert_eq!(
            found("###### Six"),
            [(ElementKind::Heading(6), "###### Six")]
        );
    }

    #[test]
    fn setext_heading_includes_the_underline() {
        assert_eq!(
            found("Title\n====="),
            [(ElementKind::Heading(1), "Title\n=====")]
        );
    }

    #[test]
    fn inline_elements_include_their_delimiters() {
        assert_eq!(
            found("a *em* **strong** `code`"),
            [
                (ElementKind::Emphasis, "*em*"),
                (ElementKind::Strong, "**strong**"),
                (ElementKind::InlineCode, "`code`"),
            ]
        );
    }

    #[test]
    fn nested_elements_are_all_reported() {
        assert_eq!(
            found("# A [link](u)"),
            [
                (ElementKind::Heading(1), "# A [link](u)"),
                (ElementKind::Link, "[link](u)"),
            ]
        );
    }

    #[test]
    fn block_elements() {
        assert_eq!(found("> quote"), [(ElementKind::BlockQuote, "> quote")]);
        assert_eq!(found("---"), [(ElementKind::ThematicBreak, "---")]);
        assert_eq!(
            found("```rust\nfn x() {}\n```"),
            [(ElementKind::CodeBlock, "```rust\nfn x() {}\n```")]
        );
    }

    #[test]
    fn links_images_and_html() {
        assert_eq!(
            found("<https://a.b>"),
            [(ElementKind::Link, "<https://a.b>")]
        );
        assert_eq!(
            found("![alt](p.png)"),
            [(ElementKind::Image, "![alt](p.png)")]
        );
        assert_eq!(
            found("a <kbd>b</kbd>"),
            [(ElementKind::Html, "<kbd>"), (ElementKind::Html, "</kbd>"),]
        );
    }

    #[test]
    fn heading_and_inline_markers() {
        assert_eq!(markers("## Title"), ["## "]);
        assert_eq!(markers("*a* **b** `c`"), ["*", "*", "**", "**", "`", "`"]);
    }

    #[test]
    fn link_markers_surround_the_text() {
        assert_eq!(
            markers("[text](https://x.y \"t\")"),
            ["[", "](https://x.y \"t\")"]
        );
        assert_eq!(markers("<https://x.y>"), ["<", ">"]);
        assert_eq!(markers("![alt](a.png)"), ["![", "](a.png)"]);
    }

    #[test]
    fn link_with_empty_text_is_all_syntax() {
        assert_eq!(markers("[](u)"), ["[](u)"]);
    }

    #[test]
    fn image_inside_link_keeps_link_text_intact() {
        let text = "[![a](i.png)](u)";
        assert_eq!(markers(text), ["[", "![", "](i.png)", "](u)"]);
    }

    #[test]
    fn escape_backslash_is_a_marker() {
        assert_eq!(markers("a \\* b"), ["\\"]);
        assert_eq!(markers("\\# not a heading"), ["\\"]);
    }

    #[test]
    fn escaped_backslash_marks_only_the_escaping_one() {
        // `\\\\b`: the first backslash escapes the second, which stays as text.
        assert_eq!(markers("a \\\\b"), ["\\"]);
    }

    #[test]
    fn list_markers_are_reported() {
        let text = "- one
- two

1. first
";
        let list: Vec<&str> = parse(text)
            .into_iter()
            .filter(|e| e.kind == ElementKind::ListMarker)
            .map(|e| &text[e.range])
            .collect();
        assert_eq!(list, ["-", "-", "1."]);
    }

    #[test]
    fn quote_and_fence_markers() {
        assert_eq!(markers("> a\n> b"), ["> ", "> "]);
        assert_eq!(markers("```\ncode\n```"), ["```", "```"]);
    }

    #[test]
    fn elements_are_sorted_by_start() {
        let elements = parse("# A *b* [c](d)\n\n> e");
        assert!(
            elements
                .windows(2)
                .all(|w| w[0].range.start <= w[1].range.start)
        );
    }

    #[test]
    fn multiplication_is_not_emphasis() {
        assert!(parse("2 * 3 * 4").is_empty());
    }
}
