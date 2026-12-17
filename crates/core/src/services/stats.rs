//! Counts shown in the status bar: cursor line/column and words.

/// Number of words in `text`.
///
/// A word is a run of non-whitespace containing at least one letter or digit, so Markdown
/// markers standing alone (`#`, `-`, `>`, `**`) are not counted.
pub fn word_count(text: &str) -> usize {
    text.split_whitespace()
        .filter(|word| word.chars().any(char::is_alphanumeric))
        .count()
}

/// 1-based line and column of the cursor at character index `cursor`.
///
/// Columns count characters, not bytes. A cursor past the end is clamped to the end.
pub fn line_column(text: &str, cursor: usize) -> (usize, usize) {
    let (mut line, mut column) = (1, 1);
    for ch in text.chars().take(cursor) {
        if ch == '\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
    }
    (line, column)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_across_lines() {
        assert_eq!(word_count("hello world\nsecond   line\n"), 4);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert_eq!(word_count(""), 0);
        assert_eq!(word_count("  \n\t "), 0);
    }

    #[test]
    fn markdown_markers_are_not_words() {
        assert_eq!(word_count("## Title\n- item\n> quote **bold**"), 4);
    }

    #[test]
    fn start_of_text_is_line_one_column_one() {
        assert_eq!(line_column("abc", 0), (1, 1));
    }

    #[test]
    fn column_counts_characters_not_bytes() {
        assert_eq!(line_column("caffè ☕", 7), (1, 8));
    }

    #[test]
    fn newline_moves_to_next_line() {
        let text = "first\nsecond";
        assert_eq!(line_column(text, 5), (1, 6));
        assert_eq!(line_column(text, 6), (2, 1));
        assert_eq!(line_column(text, 9), (2, 4));
    }

    #[test]
    fn cursor_past_end_is_clamped() {
        assert_eq!(line_column("ab\nc", 100), (2, 2));
    }
}
