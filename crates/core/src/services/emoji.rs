//! `:smile:` shortcodes (GitHub's names), shown as the emoji they stand for.

use std::ops::Range;

/// The emoji a shortcode like `:smile:` stands for, if the name is known.
pub fn emoji(shortcode: &str) -> Option<&'static str> {
    let name = shortcode.strip_prefix(':')?.strip_suffix(':')?;
    emojis::get_by_shortcode(name).map(emojis::Emoji::as_str)
}

/// The known shortcodes in `text` (plain inline text), colons included.
pub fn shortcodes(text: &str) -> Vec<Range<usize>> {
    let is_name = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '+' | '-');
    let mut found = Vec::new();
    let mut i = 0;
    while let Some(open) = text[i..].find(':').map(|at| i + at) {
        let name_len = text[open + 1..]
            .find(|c: char| !is_name(c))
            .unwrap_or(text.len() - open - 1);
        let close = open + 1 + name_len;
        let candidate = text.get(open..=close).filter(|s| s.ends_with(':'));
        match candidate.filter(|code| name_len > 0 && emoji(code).is_some()) {
            Some(_) => {
                found.push(open..close + 1);
                i = close + 1;
            }
            // The closing colon may open the next shortcode: `:a::smile:`.
            None => i = open + 1,
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_shortcodes() {
        assert_eq!(emoji(":smile:"), Some("😄"));
        assert_eq!(emoji(":+1:"), Some("👍"));
        assert_eq!(emoji(":no_such_emoji:"), None);
        assert_eq!(emoji("smile"), None);
    }

    #[test]
    fn found_in_text() {
        let text = "Hi :smile: and :rocket::tada: at 10:30 :nope:";
        let found: Vec<_> = shortcodes(text).into_iter().map(|r| &text[r]).collect();
        assert_eq!(found, [":smile:", ":rocket:", ":tada:"]);
    }
}
