//! Finds Markdown elements and where they are in the source text.

use std::ops::Range;

use pulldown_cmark::{Event, Options, Parser, Tag};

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
}

/// A Markdown element and the byte range it covers in the source, syntax included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    pub range: Range<usize>,
    pub kind: ElementKind,
}

/// Parses CommonMark `text` and returns its elements in document order.
///
/// Elements can nest (a link inside a heading); ranges are byte offsets into `text`.
pub fn parse(text: &str) -> Vec<Element> {
    let mut elements = Vec::new();
    for (event, range) in Parser::new_ext(text, Options::empty()).into_offset_iter() {
        let kind = match event {
            Event::Start(tag) => match tag {
                Tag::Heading { level, .. } => ElementKind::Heading(level as u8),
                Tag::Emphasis => ElementKind::Emphasis,
                Tag::Strong => ElementKind::Strong,
                Tag::CodeBlock(_) => ElementKind::CodeBlock,
                Tag::BlockQuote(_) => ElementKind::BlockQuote,
                Tag::Link { .. } => ElementKind::Link,
                Tag::Image { .. } => ElementKind::Image,
                Tag::HtmlBlock => ElementKind::Html,
                _ => continue,
            },
            Event::Code(_) => ElementKind::InlineCode,
            Event::InlineHtml(_) => ElementKind::Html,
            Event::Rule => ElementKind::ThematicBreak,
            _ => continue,
        };
        elements.push(Element { range, kind });
    }
    elements
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Kinds and source slices of the elements found in `text`.
    fn found(text: &str) -> Vec<(ElementKind, &str)> {
        parse(text)
            .into_iter()
            .map(|e| (e.kind, &text[e.range]))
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
    fn multiplication_is_not_emphasis() {
        assert!(parse("2 * 3 * 4").is_empty());
    }
}
