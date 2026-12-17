//! Small fixes applied while typing, so the Markdown means what the writer intends.

/// Where to insert a space so that `#`s typed at the start of a line become a heading.
///
/// Markdown needs a space after the `#`s (`##Title` is plain text). When the text before
/// `cursor` (a byte offset) on its line is up to three spaces, one to six `#`s and then exactly
/// one other non-blank character, as right after typing `##T`, this returns the byte offset
/// just after the `#`s. Otherwise `None`.
pub fn heading_space(text: &str, cursor: usize) -> Option<usize> {
    let before = text.get(..cursor)?;
    let line_start = before.rfind('\n').map_or(0, |newline| newline + 1);
    let line = &before[line_start..];

    let indent = line.len() - line.trim_start_matches(' ').len();
    let rest = &line[indent..];
    let hashes = rest.len() - rest.trim_start_matches('#').len();
    let mut typed = rest[hashes..].chars();
    let first = typed.next()?;
    let only_one = typed.next().is_none();

    let is_heading_start = indent <= 3 && (1..=6).contains(&hashes);
    (is_heading_start && only_one && !first.is_whitespace() && first != '#')
        .then_some(line_start + indent + hashes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixed(text: &str) -> Option<String> {
        heading_space(text, text.len()).map(|at| format!("{} {}", &text[..at], &text[at..]))
    }

    #[test]
    fn typing_after_hashes_inserts_the_space() {
        assert_eq!(fixed("#T").as_deref(), Some("# T"));
        assert_eq!(fixed("##T").as_deref(), Some("## T"));
        assert_eq!(fixed("######T").as_deref(), Some("###### T"));
        assert_eq!(fixed("intro\n\n##T").as_deref(), Some("intro\n\n## T"));
        assert_eq!(fixed("   ##è").as_deref(), Some("   ## è"));
    }

    #[test]
    fn nothing_to_fix() {
        assert_eq!(fixed("## T"), None, "space already there");
        assert_eq!(fixed("##"), None, "still typing hashes");
        assert_eq!(fixed("#######T"), None, "seven is not a heading");
        assert_eq!(fixed("    #T"), None, "indented code");
        assert_eq!(fixed("a #T"), None, "not at the start");
        assert_eq!(fixed("##Ti"), None, "only right after the first character");
    }

    #[test]
    fn cursor_in_the_middle_of_the_text() {
        let text = "##T\nmore";
        assert_eq!(heading_space(text, 3), Some(2));
        assert_eq!(heading_space(text, 99), None);
    }
}
