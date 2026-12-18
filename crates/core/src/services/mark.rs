//! `==highlighted text==` (Obsidian, Typora), which the parser does not know.

use std::ops::Range;

/// The `==text==` spans of `text`, marks included, each within one line and outside the
/// `excluded` ranges (code, HTML, front matter), which must be sorted by start.
pub fn highlights(text: &str, excluded: &[Range<usize>]) -> Vec<Range<usize>> {
    let inside = |at: usize| excluded.iter().any(|range| range.contains(&at));
    let mut found = Vec::new();
    let mut line_start = 0;
    for line in text.split_inclusive('\n') {
        let bytes = line.as_bytes();
        let mark_at = |i: usize| i + 1 < bytes.len() && bytes[i] == b'=' && bytes[i + 1] == b'=';
        let is_equals = |i: Option<usize>| i.and_then(|i| bytes.get(i)) == Some(&b'=');
        let mut open: Option<usize> = None;
        let mut i = 0;
        while i < bytes.len() {
            // A run of exactly two `=`: never part of `===`.
            let exact = mark_at(i) && !is_equals(i.checked_sub(1)) && !is_equals(Some(i + 2));
            if !exact || inside(line_start + i) {
                i += 1;
                continue;
            }
            let next = line[i + 2..].chars().next();
            let previous = line[..i].chars().next_back();
            match open {
                Some(start) if previous.is_some_and(|c| !c.is_whitespace()) => {
                    found.push(line_start + start..line_start + i + 2);
                    open = None;
                }
                None if next.is_some_and(|c| !c.is_whitespace()) => open = Some(i),
                _ => {}
            }
            i += 2;
        }
        line_start += line.len();
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(text: &str) -> Vec<&str> {
        highlights(text, &[])
            .into_iter()
            .map(|r| &text[r])
            .collect()
    }

    #[test]
    fn marked_text() {
        assert_eq!(found("a ==b== and ==**c d**== e"), ["==b==", "==**c d**=="]);
    }

    #[test]
    fn not_highlights() {
        assert!(found("a == b == c").is_empty(), "spaces inside the marks");
        assert!(found("Title\n=====").is_empty(), "a setext underline");
        assert!(found("x === y === z").is_empty());
        assert!(found("==open\nclose==").is_empty(), "one line only");
        assert!(found("====").is_empty());
    }

    #[test]
    fn excluded_ranges_are_skipped() {
        let text = "`==code==` ==yes==";
        let excluded = [Range { start: 0, end: 10 }];
        let found: Vec<_> = highlights(text, &excluded)
            .into_iter()
            .map(|r| &text[r])
            .collect();
        assert_eq!(found, ["==yes=="]);
    }
}
