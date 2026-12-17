//! The outline of a document: its headings, in order.

use super::parse;
use crate::models::ElementKind;

/// A heading of the document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutlineItem {
    /// Level 1-6.
    pub level: u8,
    /// The heading's text, without Markdown syntax.
    pub title: String,
    /// Byte offset where the heading starts.
    pub start: usize,
}

/// The headings of `text`, in document order.
pub fn outline(text: &str) -> Vec<OutlineItem> {
    parse(text)
        .into_iter()
        .filter_map(|element| match element.kind {
            ElementKind::Heading(level) => Some(OutlineItem {
                level,
                title: plain_title(&text[element.range.clone()]),
                start: element.range.start,
            }),
            _ => None,
        })
        .collect()
}

/// The index of the item whose section contains byte offset `position`, if any: the last
/// heading starting at or before it.
pub fn current_section(items: &[OutlineItem], position: usize) -> Option<usize> {
    items.iter().rposition(|item| item.start <= position)
}

/// The visible text of a heading's source: ATX `#` marks and setext underlines dropped,
/// emphasis and code markers removed.
fn plain_title(source: &str) -> String {
    let first_line = source.lines().next().unwrap_or_default().trim();
    let without_opening = first_line.trim_start_matches('#').trim_start();
    // A closing sequence counts only if separated by a space: `# C#` keeps its `#`.
    let without_closing = match without_opening.trim_end_matches('#') {
        rest if rest.len() < without_opening.len() && (rest.is_empty() || rest.ends_with(' ')) => {
            rest
        }
        _ => without_opening,
    };
    without_closing
        .chars()
        .filter(|c| !matches!(c, '*' | '_' | '`'))
        .collect::<String>()
        .trim()
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn titles(text: &str) -> Vec<(u8, String)> {
        outline(text)
            .into_iter()
            .map(|item| (item.level, item.title))
            .collect()
    }

    #[test]
    fn lists_atx_and_setext_headings_in_order() {
        let text = "# One\n\ntext\n\nTwo\n---\n\n### Three ###\n";
        assert_eq!(
            titles(text),
            [(1, "One".into()), (2, "Two".into()), (3, "Three".into())]
        );
    }

    #[test]
    fn titles_lose_inline_syntax() {
        assert_eq!(
            titles("## **Bold** and `code`"),
            [(2, "Bold and code".into())]
        );
    }

    #[test]
    fn closing_hashes_need_a_space() {
        assert_eq!(titles("# C#"), [(1, "C#".into())]);
    }

    #[test]
    fn headings_inside_code_are_ignored() {
        assert!(outline("```\n# not a heading\n```").is_empty());
    }

    #[test]
    fn start_points_at_the_heading() {
        let text = "intro\n\n## Section";
        assert_eq!(outline(text)[0].start, text.find("##").unwrap_or_default());
    }

    #[test]
    fn current_section_is_the_last_heading_before_the_position() {
        let text = "# A\nalpha\n# B\nbeta";
        let items = outline(text);
        assert_eq!(current_section(&items, 0), Some(0));
        assert_eq!(
            current_section(&items, text.find("alpha").unwrap_or_default()),
            Some(0)
        );
        assert_eq!(current_section(&items, text.len()), Some(1));
        assert_eq!(current_section(&outline("x\n# A"), 0), None);
    }
}
