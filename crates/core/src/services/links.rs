//! Where the links of a document point, for opening them.

use std::ops::Range;

use pulldown_cmark::{Event, Parser, Tag};

use super::{autolink_target, markers, outline, parse, parser};
use crate::models::ElementKind;

/// What a link points to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkTarget {
    /// An address with a scheme (`https:`, `mailto:`…), for the system to open.
    Url(String),
    /// A heading of this document, by its anchor (`#my-heading` gives `my-heading`).
    Heading(String),
    /// Another file, relative to this document's folder, and optionally one of its headings.
    File {
        path: String,
        heading: Option<String>,
    },
    /// A footnote's text, from its reference (`[^1]`): where the definition starts.
    FootnoteDefinition(usize),
    /// Back from a footnote's text (its `[^1]:`) to the first place that cites it.
    FootnoteReference(usize),
}

/// The target of the link covering byte offset `byte` of `text`, if there is one.
pub fn link_at(text: &str, byte: usize) -> Option<LinkTarget> {
    let contains = |range: &Range<usize>| range.start <= byte && byte < range.end;
    if let Some(footnote) = footnote_at(text, byte) {
        return Some(footnote);
    }
    let source = parser::parsable(text);
    let written = Parser::new_ext(&source, parser::options())
        .into_offset_iter()
        .find_map(|(event, range)| match event {
            Event::Start(Tag::Link { dest_url, .. }) if contains(&range) => {
                Some(dest_url.into_string())
            }
            _ => None,
        });
    let destination = written.or_else(|| {
        // A bare address: the parser does not know it, our autolink scanner does.
        parse(text)
            .into_iter()
            .find(|element| element.kind == ElementKind::Link && contains(&element.range))
            .map(|element| autolink_target(&text[element.range]))
    })?;
    Some(classify(&destination))
}

/// The other end of the footnote whose reference or definition label covers `byte`.
fn footnote_at(text: &str, byte: usize) -> Option<LinkTarget> {
    let contains = |range: &Range<usize>| range.start <= byte && byte < range.end;
    let mut references: Vec<(String, usize)> = Vec::new();
    let mut definitions: Vec<(String, Range<usize>)> = Vec::new();
    let source = parser::parsable(text);
    for (event, range) in Parser::new_ext(&source, parser::options()).into_offset_iter() {
        match event {
            Event::FootnoteReference(label) => references.push((label.into_string(), range.start)),
            Event::Start(Tag::FootnoteDefinition(label)) => {
                if let Some(head) = markers::footnote_label(text, range.start) {
                    definitions.push((label.into_string(), head));
                }
            }
            _ => {}
        }
    }
    let same = |a: &str, b: &str| a.to_lowercase() == b.to_lowercase();
    for (label, start) in &references {
        // `[^label]`: three bytes more than the label.
        if contains(&(*start..start + label.len() + 3)) {
            return definitions
                .iter()
                .find(|(defined, _)| same(defined, label))
                .map(|(_, head)| LinkTarget::FootnoteDefinition(head.start));
        }
    }
    let (label, _) = definitions.iter().find(|(_, head)| contains(head))?;
    references
        .iter()
        .find(|(cited, _)| same(cited, label))
        .map(|(_, start)| LinkTarget::FootnoteReference(*start))
}

/// Sorts a link destination into a web address, a heading here, or another file.
pub fn classify(destination: &str) -> LinkTarget {
    if let Some(anchor) = destination.strip_prefix('#') {
        return LinkTarget::Heading(percent_decode(anchor));
    }
    if has_scheme(destination) {
        return LinkTarget::Url(destination.to_owned());
    }
    let (path, heading) = match destination.split_once('#') {
        Some((path, anchor)) => (path, Some(percent_decode(anchor))),
        None => (destination, None),
    };
    LinkTarget::File {
        path: percent_decode(path),
        heading,
    }
}

/// The anchor GitHub gives a heading: lowercase, punctuation dropped, spaces as `-`.
pub fn heading_anchor(title: &str) -> String {
    title
        .trim()
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
            _ => None,
        })
        .collect()
}

/// Byte offset of the heading of `text` whose anchor is `anchor`. Like GitHub, the second
/// heading with the same anchor answers to `anchor-1`, the third to `anchor-2`, and so on.
pub fn find_heading(text: &str, anchor: &str) -> Option<usize> {
    let wanted = anchor.to_lowercase();
    let mut seen: Vec<String> = Vec::new();
    for item in outline(text) {
        let base = heading_anchor(&item.title);
        let repeats = seen.iter().filter(|other| **other == base).count();
        let unique = if repeats == 0 {
            base.clone()
        } else {
            format!("{base}-{repeats}")
        };
        if unique == wanted {
            return Some(item.start);
        }
        seen.push(base);
    }
    None
}

/// Whether `destination` starts with a URL scheme like `https:` or `mailto:`. A single letter
/// is a Windows drive (`C:`), not a scheme.
fn has_scheme(destination: &str) -> bool {
    destination.split_once(':').is_some_and(|(scheme, _)| {
        scheme.len() > 1
            && scheme.starts_with(|c: char| c.is_ascii_alphabetic())
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
    })
}

/// Decodes `%20`-style escapes; anything malformed is kept as written.
fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let escaped = (bytes[i] == b'%')
            .then(|| text.get(i + 1..i + 3))
            .flatten()
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match escaped {
            Some(byte) => {
                decoded.push(byte);
                i += 3;
            }
            None => {
                decoded.push(bytes[i]);
                i += 1;
            }
        }
    }
    String::from_utf8(decoded).unwrap_or_else(|_| text.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str, needle: &str) -> Option<LinkTarget> {
        link_at(text, text.find(needle).expect("needle"))
    }

    #[test]
    fn written_links() {
        let text =
            "A [site](https://a.com), [here](#my-title) and [doc](notes/Other%20file.md#part).";
        assert_eq!(
            at(text, "site"),
            Some(LinkTarget::Url("https://a.com".into()))
        );
        assert_eq!(
            at(text, "here"),
            Some(LinkTarget::Heading("my-title".into()))
        );
        assert_eq!(
            at(text, "doc"),
            Some(LinkTarget::File {
                path: "notes/Other file.md".into(),
                heading: Some("part".into())
            })
        );
        assert_eq!(at(text, "A "), None);
    }

    #[test]
    fn reference_angle_and_bare_links() {
        let text = "[ref][r] <https://b.com> www.c.com\n\n[r]: ./x.md\n";
        assert_eq!(
            at(text, "ref"),
            Some(LinkTarget::File {
                path: "./x.md".into(),
                heading: None
            })
        );
        assert_eq!(
            at(text, "b.com"),
            Some(LinkTarget::Url("https://b.com".into()))
        );
        assert_eq!(
            at(text, "www"),
            Some(LinkTarget::Url("https://www.c.com".into()))
        );
    }

    #[test]
    fn footnotes_lead_to_their_text_and_back() {
        let text = "Said[^n] here.\n\n[^n]: The note.\n";
        let definition = text.find("[^n]:").expect("definition");
        assert_eq!(
            at(text, "^n]"),
            Some(LinkTarget::FootnoteDefinition(definition))
        );
        assert_eq!(
            link_at(text, definition + 1),
            Some(LinkTarget::FootnoteReference(4))
        );
        assert_eq!(at(text, "The note"), None, "the note's text is not a link");
    }

    #[test]
    fn schemes_and_drives() {
        assert_eq!(
            classify("mailto:a@b.c"),
            LinkTarget::Url("mailto:a@b.c".into())
        );
        assert!(matches!(classify("C:/notes/a.md"), LinkTarget::File { .. }));
    }

    #[test]
    fn anchors_like_github() {
        assert_eq!(heading_anchor("Section Two"), "section-two");
        assert_eq!(heading_anchor("What's new? (v0.2)"), "whats-new-v02");
        assert_eq!(heading_anchor("Città e caffè"), "città-e-caffè");
    }

    #[test]
    fn headings_found_by_anchor() {
        let text = "# Intro\n\n## Setup\n\n## Setup\n";
        assert_eq!(find_heading(text, "intro"), Some(0));
        assert_eq!(find_heading(text, "setup"), Some(9));
        assert_eq!(find_heading(text, "setup-1"), Some(19));
        assert_eq!(find_heading(text, "Setup"), Some(9));
        assert_eq!(find_heading(text, "missing"), None);
    }
}
