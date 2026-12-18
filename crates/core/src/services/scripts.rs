//! Subscript `H~2~O` and superscript `x^2^` inside words, which the parser leaves as text
//! (it treats `~` and `^` like `_`, never inside a word). Pandoc's rule: no spaces between the
//! two marks.

use std::ops::Range;

/// Whether a match is a subscript (`~`) or a superscript (`^`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Script {
    Sub,
    Super,
}

/// The `~x~` and `^x^` in `text` (plain inline text), marks included.
pub fn scripts(text: &str) -> Vec<(Range<usize>, Script)> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let script = match bytes[i] {
            b'~' => Script::Sub,
            b'^' => Script::Super,
            _ => {
                i += 1;
                continue;
            }
        };
        let mark = bytes[i];
        let doubled = |at: usize| at < bytes.len() && bytes[at] == mark;
        // `~~` is strikethrough, not two subscript marks.
        if doubled(i + 1) || (i > 0 && bytes[i - 1] == mark) {
            i += 1;
            continue;
        }
        let close = text[i + 1..]
            .char_indices()
            .take_while(|(_, c)| !c.is_whitespace())
            .find(|(_, c)| *c as u32 == u32::from(mark))
            .map(|(offset, _)| i + 1 + offset);
        match close {
            Some(close) if close > i + 1 && !doubled(close + 1) => {
                found.push((i..close + 1, script));
                i = close + 1;
            }
            _ => i += 1,
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(text: &str) -> Vec<(&str, Script)> {
        scripts(text)
            .into_iter()
            .map(|(range, script)| (&text[range], script))
            .collect()
    }

    #[test]
    fn inside_words() {
        assert_eq!(
            found("H~2~O and x^2^ + y^10^"),
            [
                ("~2~", Script::Sub),
                ("^2^", Script::Super),
                ("^10^", Script::Super)
            ]
        );
    }

    #[test]
    fn spaces_or_doubled_marks_are_not_scripts() {
        assert!(found("a ~b c~ d").is_empty());
        assert!(found("~~strike~~").is_empty());
        assert!(found("~~").is_empty());
        assert!(found("x^^").is_empty());
        assert!(found("cost ~5 and ~10").is_empty());
    }
}
