//! Every Markdown element and edge case listed in `docs/markdown-support.md` (milestone M1),
//! checked through the public API.

use rusty_marko_core::{models::Style, services::highlight};

/// Style of `needle`, which must appear in `text` and be styled uniformly.
fn style_of(text: &str, needle: &str) -> Style {
    let start = text
        .find(needle)
        .unwrap_or_else(|| panic!("{needle:?} not in {text:?}"));
    let end = start + needle.len();
    let spans: Vec<_> = highlight(text)
        .into_iter()
        .filter(|s| s.range.start < end && s.range.end > start)
        .collect();
    assert_eq!(
        spans.len(),
        1,
        "{needle:?} has mixed styles in {text:?}: {spans:?}"
    );
    spans[0].style
}

fn plain() -> Style {
    Style::default()
}

// --- Headings ---------------------------------------------------------------------------

#[test]
fn atx_headings_1_to_6() {
    for level in 1..=6u8 {
        let text = format!("{} Title", "#".repeat(level.into()));
        let title = style_of(&text, "Title");
        assert_eq!(title.heading, Some(level));
        assert!(!title.marker);
        assert!(style_of(&text, &"#".repeat(level.into())).marker);
    }
}

#[test]
fn seven_hashes_is_not_a_heading() {
    assert_eq!(style_of("####### Title", "Title"), plain());
}

#[test]
fn hash_without_space_is_not_a_heading() {
    assert_eq!(style_of("#title", "#title"), plain());
}

#[test]
fn setext_headings() {
    let h1 = "Title\n=====";
    assert_eq!(style_of(h1, "Title").heading, Some(1));
    assert!(style_of(h1, "=====").marker);

    let h2 = "Title\n-----";
    assert_eq!(style_of(h2, "Title").heading, Some(2));
    assert!(style_of(h2, "-----").marker);
}

#[test]
fn dashes_under_a_paragraph_are_a_setext_heading_not_a_break() {
    let style = style_of("Some text\n---", "---");
    assert_eq!(style.heading, Some(2));
    assert!(!style.thematic_break);
}

// --- Emphasis ---------------------------------------------------------------------------

#[test]
fn italic_with_asterisks_and_underscores() {
    for text in ["*word*", "_word_"] {
        assert!(style_of(text, "word").emphasis, "{text}");
        assert!(style_of(text, &text[..1]).marker, "{text}");
    }
}

#[test]
fn bold_with_asterisks_and_underscores() {
    for text in ["**word**", "__word__"] {
        assert!(style_of(text, "word").strong, "{text}");
        assert!(style_of(text, &text[..2]).marker, "{text}");
    }
}

#[test]
fn bold_and_italic() {
    let style = style_of("***word***", "word");
    assert!(style.strong && style.emphasis);
}

#[test]
fn nested_emphasis() {
    let text = "**bold *italic* inside**";
    assert!(style_of(text, "bold").strong);
    let italic = style_of(text, "italic");
    assert!(italic.strong && italic.emphasis);
    assert!(!style_of(text, " inside").emphasis);
}

#[test]
fn spaced_asterisks_are_not_emphasis() {
    assert_eq!(style_of("2 * 3 * 4", "2 * 3 * 4"), plain());
}

// --- Code -------------------------------------------------------------------------------

#[test]
fn inline_code() {
    let text = "use `cargo run` now";
    let code = style_of(text, "cargo run");
    assert!(code.inline_code && !code.marker);
    assert!(style_of(text, "`").marker);
}

#[test]
fn fenced_code_blocks_with_backticks_and_tildes() {
    for fence in ["```", "~~~"] {
        let text = format!("{fence}rust\nlet x = 1;\n{fence}\n");
        assert!(style_of(&text, "let x = 1;").code_block, "{fence}");
        assert!(style_of(&text, &format!("{fence}rust")).marker, "{fence}");
    }
}

#[test]
fn indented_code_block() {
    let text = "Paragraph\n\n    code here\n";
    let style = style_of(text, "code here");
    assert!(style.code_block && !style.marker);
}

#[test]
fn code_block_content_gets_no_other_styles() {
    let text = "```\n# not a heading **not bold**\n```";
    let style = style_of(text, "# not a heading **not bold**");
    assert_eq!(
        style,
        Style {
            code_block: true,
            ..plain()
        }
    );
}

// --- Blocks -----------------------------------------------------------------------------

#[test]
fn blockquote() {
    let text = "> quoted text";
    assert!(style_of(text, "quoted text").quote);
    assert!(style_of(text, "> ").marker);
}

#[test]
fn bullet_lists_with_every_marker() {
    for marker in ["-", "*", "+"] {
        let text = format!("{marker} item");
        assert!(style_of(&text, marker).list_marker, "{marker}");
        assert_eq!(style_of(&text, "item"), plain(), "{marker}");
    }
}

#[test]
fn ordered_lists_with_dot_and_parenthesis() {
    for marker in ["1.", "1)"] {
        let text = format!("{marker} item");
        assert!(style_of(&text, marker).list_marker, "{marker}");
    }
}

#[test]
fn thematic_breaks() {
    for text in ["---", "***", "___"] {
        assert!(
            style_of(&format!("a\n\n{text}\n"), text).thematic_break,
            "{text}"
        );
    }
}

// --- Links and images -------------------------------------------------------------------

#[test]
fn inline_link() {
    let text = r#"see [the docs](https://x.y "Title")"#;
    let link_text = style_of(text, "the docs");
    assert!(link_text.link && !link_text.marker);
    assert!(style_of(text, r#"](https://x.y "Title")"#).marker);
}

#[test]
fn autolink() {
    let text = "<https://x.y>";
    let url = style_of(text, "https://x.y");
    assert!(url.link && !url.marker);
    assert!(style_of(text, "<").marker);
}

#[test]
fn image() {
    let text = "![a cat](cat.png)";
    assert!(style_of(text, "a cat").image);
    assert!(style_of(text, "![").marker);
    assert!(style_of(text, "](cat.png)").marker);
}

// --- Other ------------------------------------------------------------------------------

#[test]
fn escaped_characters_stay_literal() {
    let text = r"\*not italic\*";
    assert!(style_of(text, r"\").marker);
    assert!(!style_of(text, "not italic").emphasis);
}

#[test]
fn inline_html() {
    let text = "press <kbd>Ctrl</kbd>";
    assert!(style_of(text, "<kbd>").html);
    assert_eq!(style_of(text, "Ctrl"), plain());
}

#[test]
fn multibyte_text_keeps_valid_ranges() {
    let text = "# Caffè ☕\n\n*così* è `ñ`";
    for span in highlight(text) {
        assert!(text.is_char_boundary(span.range.start));
        assert!(text.is_char_boundary(span.range.end));
    }
    assert!(style_of(text, "così").emphasis);
}

#[test]
fn spans_cover_every_byte_exactly_once() {
    let text = "# T\n\n- a **b**\n- [c](d)\n\n> e `f`\n\n```\ng\n```\n";
    let spans = highlight(text);
    assert_eq!(spans.first().map(|s| s.range.start), Some(0));
    assert_eq!(spans.last().map(|s| s.range.end), Some(text.len()));
    assert!(spans.windows(2).all(|w| w[0].range.end == w[1].range.start));
}
