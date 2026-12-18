//! Locates the syntax characters inside an element's source, e.g. the `## ` of a heading.
//!
//! Every function takes the whole text and the element's byte range, and returns byte
//! ranges into the whole text.

use std::ops::Range;

/// Opening `#`s (with the following spaces) and optional closing `#`s of an ATX heading,
/// or the `===`/`---` underline of a setext heading.
pub fn heading(text: &str, range: Range<usize>) -> Vec<Range<usize>> {
    let source = &text[range.clone()];
    let indent = source.len() - source.trim_start_matches(' ').len();
    let rest = &source[indent..];
    let at = |offset: usize| range.start + offset;

    if !rest.starts_with('#') {
        // Setext: the underline is the last line.
        let body = source.trim_end_matches(['\n', '\r']);
        return body
            .rfind('\n')
            .map(|newline| {
                let underline = at(newline + 1)..at(body.len());
                vec![underline]
            })
            .unwrap_or_default();
    }

    let hashes = rest.len() - rest.trim_start_matches('#').len();
    let after = &rest[hashes..];
    let spaces = after.len() - after.trim_start_matches([' ', '\t']).len();
    let open_end = indent + hashes + spaces;
    let opening = at(indent)..at(open_end);
    let mut markers = vec![opening];

    // Closing sequence: `#`s at the end of the line, preceded by a space.
    let line = source.trim_end();
    let without_closing = line.trim_end_matches('#');
    if without_closing.len() < line.len()
        && without_closing.len() >= open_end
        && without_closing.ends_with([' ', '\t'])
    {
        let content_end = without_closing.trim_end_matches([' ', '\t']).len();
        markers.push(at(content_end.max(open_end))..at(line.len()));
    }
    markers
}

/// The `n` delimiter characters at each end of an emphasis (`n = 1`) or strong (`n = 2`).
pub fn delimiters(range: Range<usize>, n: usize) -> Vec<Range<usize>> {
    if range.len() < 2 * n {
        return Vec::new();
    }
    vec![range.start..range.start + n, range.end - n..range.end]
}

/// The backticks around an inline code span.
pub fn code_span(text: &str, range: Range<usize>) -> Vec<Range<usize>> {
    let source = &text[range.clone()];
    let ticks = source.len() - source.trim_start_matches('`').len();
    delimiters(range, ticks.max(1))
}

/// The opening fence line (with its info string) and the closing fence line of a fenced
/// code block. Indented code blocks have none.
pub fn code_fences(text: &str, range: Range<usize>) -> Vec<Range<usize>> {
    let source = &text[range.clone()];
    let trimmed = source.trim_start();
    if !(trimmed.starts_with("```") || trimmed.starts_with("~~~")) {
        return Vec::new();
    }
    let at = |offset: usize| range.start + offset;
    let first_line_end = source.find('\n').unwrap_or(source.len());
    let opening = at(0)..at(first_line_end);
    let mut markers = vec![opening];

    let body = source.trim_end_matches(['\n', '\r']);
    if let Some(newline) = body.rfind('\n') {
        let last_line = body[newline + 1..].trim();
        let is_fence = last_line.len() >= 3
            && (last_line.chars().all(|c| c == '`') || last_line.chars().all(|c| c == '~'));
        if is_fence {
            markers.push(at(newline + 1)..at(body.len()));
        }
    }
    markers
}

/// The `>` markers (and the space after each) at the start of every line of a block quote.
pub fn quote(text: &str, range: Range<usize>) -> Vec<Range<usize>> {
    let mut markers = Vec::new();
    let mut line_start = range.start;
    for line in text[range.clone()].split_inclusive('\n') {
        let bytes = line.as_bytes();
        let mut i = bytes.iter().take(3).take_while(|&&b| b == b' ').count();
        let marker_start = i;
        // Nested quotes repeat the marker: `> > text`.
        while bytes.get(i) == Some(&b'>') {
            i += 1;
            if bytes.get(i) == Some(&b' ') {
                i += 1;
            }
        }
        if i > marker_start {
            markers.push(line_start + marker_start..line_start + i);
        }
        line_start += line.len();
    }
    markers
}

/// The bullet (`-`, `+`, `*`) or number (`1.`, `2)`) at the start of a list item.
pub fn list_marker(text: &str, range: Range<usize>) -> Option<Range<usize>> {
    let source = &text[range.clone()];
    let indent = source.len() - source.trim_start_matches([' ', '\t']).len();
    let rest = &source[indent..];
    let followed_by_space = |len: usize| {
        rest[len..]
            .chars()
            .next()
            .is_none_or(|c| c == ' ' || c == '\t' || c == '\n' || c == '\r')
    };

    let len = if rest.starts_with(['-', '+', '*']) {
        1
    } else {
        let digits = rest.chars().take_while(char::is_ascii_digit).count();
        if digits == 0 || digits > 9 || !rest[digits..].starts_with(['.', ')']) {
            return None;
        }
        digits + 1
    };
    followed_by_space(len).then(|| range.start + indent..range.start + indent + len)
}

/// The `:` (and the spaces after it) that starts a definition at `start`.
pub fn definition_marker(text: &str, start: usize) -> Option<Range<usize>> {
    let source = &text[start..];
    let indent = source.len() - source.trim_start_matches(' ').len();
    let rest = source[indent..].strip_prefix(':')?;
    let spaces = rest.len() - rest.trim_start_matches([' ', '\t']).len();
    Some(start + indent..start + indent + 1 + spaces)
}

/// The `[!KIND]` on the first line of a GitHub alert.
pub fn alert_title(text: &str, range: Range<usize>) -> Option<Range<usize>> {
    let source = &text[range.clone()];
    let first_line = &source[..source.find('\n').unwrap_or(source.len())];
    let open = first_line.find("[!")?;
    let close = open + first_line[open..].find(']')?;
    Some(range.start + open..range.start + close + 1)
}

/// The `[^label]:` that starts a footnote definition at `start`.
pub fn footnote_label(text: &str, start: usize) -> Option<Range<usize>> {
    let source = &text[start..];
    let indent = source.len() - source.trim_start_matches(' ').len();
    let rest = source[indent..].strip_prefix("[^")?;
    let close = rest.find("]:")?;
    let begin = start + indent;
    Some(begin..begin + 2 + close + 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slices<'a>(text: &'a str, ranges: &[Range<usize>]) -> Vec<&'a str> {
        ranges.iter().map(|r| &text[r.clone()]).collect()
    }

    fn whole(text: &str) -> Range<usize> {
        0..text.len()
    }

    #[test]
    fn atx_heading_opening_marker_includes_the_space() {
        let text = "## Title";
        assert_eq!(slices(text, &heading(text, whole(text))), ["## "]);
    }

    #[test]
    fn atx_heading_closing_sequence() {
        let text = "# Title ##\n";
        assert_eq!(slices(text, &heading(text, whole(text))), ["# ", " ##"]);
    }

    #[test]
    fn hash_inside_heading_text_is_not_a_closing_marker() {
        let text = "# C#";
        assert_eq!(slices(text, &heading(text, whole(text))), ["# "]);
    }

    #[test]
    fn setext_underline() {
        let text = "Title\n-----\n";
        assert_eq!(slices(text, &heading(text, whole(text))), ["-----"]);
    }

    #[test]
    fn emphasis_and_strong_delimiters() {
        let text = "**bold**";
        assert_eq!(slices(text, &delimiters(whole(text), 2)), ["**", "**"]);
        assert!(delimiters(0..1, 1).is_empty());
    }

    #[test]
    fn code_span_with_double_backticks() {
        let text = "``a ` b``";
        assert_eq!(slices(text, &code_span(text, whole(text))), ["``", "``"]);
    }

    #[test]
    fn fenced_code_block_fences() {
        let text = "```rust\nlet x = 1;\n```\n";
        assert_eq!(
            slices(text, &code_fences(text, whole(text))),
            ["```rust", "```"]
        );
    }

    #[test]
    fn unclosed_fence_marks_only_the_opening() {
        let text = "~~~\ncode";
        assert_eq!(slices(text, &code_fences(text, whole(text))), ["~~~"]);
    }

    #[test]
    fn indented_code_block_has_no_fences() {
        let text = "    code\n";
        assert!(code_fences(text, whole(text)).is_empty());
    }

    #[test]
    fn quote_markers_on_every_line() {
        let text = "> one\n> > two\nlazy\n";
        assert_eq!(slices(text, &quote(text, whole(text))), ["> ", "> > "]);
    }

    #[test]
    fn footnote_labels() {
        let text = "x\n[^note]: text";
        assert_eq!(footnote_label(text, 2).map(|r| &text[r]), Some("[^note]:"));
        assert_eq!(footnote_label("plain", 0), None);
    }

    #[test]
    fn list_markers() {
        for (text, expected) in [("- a", "-"), ("* a", "*"), ("12. a", "12."), ("3) a", "3)")] {
            let marker = list_marker(text, whole(text)).map(|r| &text[r]);
            assert_eq!(marker, Some(expected), "{text}");
        }
        assert_eq!(list_marker("-a", 0..2), None);
    }
}
