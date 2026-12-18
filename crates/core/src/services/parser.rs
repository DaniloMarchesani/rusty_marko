//! Finds Markdown elements and where they are in the source text.

use std::{borrow::Cow, ops::Range};

use pulldown_cmark::{BlockQuoteKind, Event, Options, Parser, Tag, TagEnd};

use super::{
    autolink, emoji, mark, markers,
    scripts::{self, Script},
    tables,
};
use crate::models::{AlertKind, Element, ElementKind};

/// A link or image whose closing event has not been seen yet.
struct OpenLink {
    range: Range<usize>,
    /// Byte range spanned by the link text (or image alt text), once any is seen.
    content: Option<Range<usize>>,
}

impl OpenLink {
    fn include(&mut self, range: &Range<usize>) {
        let content = self.content.get_or_insert(range.clone());
        content.start = content.start.min(range.start);
        content.end = content.end.max(range.end);
    }

    /// Everything outside the link text is syntax: `[`, `![`, `](url "title")`, `<`, `>`.
    fn markers(&self) -> Vec<Range<usize>> {
        match &self.content {
            Some(content) => [self.range.start..content.start, content.end..self.range.end]
                .into_iter()
                .filter(|r| !r.is_empty())
                .collect(),
            None => vec![self.range.clone()],
        }
    }
}

/// The YAML front matter at the start of `text`: from the opening `---` line to the closing
/// `---` (or `...`) line, line break excluded.
pub(crate) fn front_matter(text: &str) -> Option<Range<usize>> {
    let first_line_end = text.find('\n')?;
    if text[..first_line_end].trim_end() != "---" {
        return None;
    }
    let mut line_start = first_line_end + 1;
    for line in text[line_start..].split_inclusive('\n') {
        let content = line.trim_end();
        if content == "---" || content == "..." {
            return Some(0..line_start + content.len());
        }
        line_start += line.len();
    }
    None
}

/// `text` as the Markdown parser should see it: front matter blanked out (line breaks kept,
/// so byte offsets do not move), or it would read as a rule and a heading.
pub(crate) fn parsable(text: &str) -> Cow<'_, str> {
    match front_matter(text) {
        Some(range) => {
            let blank: String = text[range.clone()]
                .chars()
                .map(|c| if c == '\n' { '\n' } else { ' ' })
                .collect();
            Cow::Owned(format!("{}{}", blank, &text[range.end..]))
        }
        None => Cow::Borrowed(text),
    }
}

/// `range` without the line breaks and blank lines at its end.
fn trim_end_lines(text: &str, range: Range<usize>) -> Range<usize> {
    let kept = text[range.clone()].trim_end_matches(['\n', '\r']).len();
    range.start..range.start + kept
}

/// The backslash of an escape like `\*` right before `start`, if there is one.
///
/// The parser leaves the backslash out of the text it reports, so the text starts just
/// after it.
fn escape_before(text: &str, start: usize) -> Option<Range<usize>> {
    let bytes = text.as_bytes();
    let escapes_punctuation = start >= 1
        && bytes[start - 1] == b'\\'
        && bytes.get(start).is_some_and(u8::is_ascii_punctuation);
    // `\\` is an escaped backslash, not an escape of what follows.
    let backslash_is_escaped = start >= 2 && bytes[start - 2] == b'\\';
    (escapes_punctuation && !backslash_is_escaped).then(|| start - 1..start)
}

/// The Markdown extensions understood on top of CommonMark (GitHub Flavored Markdown).
pub(crate) fn options() -> Options {
    Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_TABLES
        | Options::ENABLE_GFM
        // A single `~` is a subscript, not strikethrough (which stays `~~`).
        | Options::ENABLE_SUBSCRIPT
        | Options::ENABLE_SUPERSCRIPT
        | Options::ENABLE_DEFINITION_LIST
}

/// Parses CommonMark `text` and returns its elements, ordered by where they start.
///
/// Elements can nest (a link inside a heading, markers inside both); ranges are byte
/// offsets into `text`.
pub fn parse(text: &str) -> Vec<Element> {
    let mut elements = Vec::new();
    let mut open_links: Vec<OpenLink> = Vec::new();
    // Bullets of the list items being parsed (innermost last), and of the task items found.
    let mut item_bullets: Vec<Option<Range<usize>>> = Vec::new();
    let mut task_bullets: Vec<usize> = Vec::new();
    // Plain text where bare addresses may be: runs of adjacent text outside code and links.
    let mut text_runs: Vec<Range<usize>> = Vec::new();
    let mut in_code_block = false;
    let mut push = |range: Range<usize>, kind: ElementKind| elements.push(Element { range, kind });

    let source = parsable(text);
    let parser = Parser::new_ext(&source, options());
    // Reference definitions produce no events: the parser lists them apart.
    let definitions: Vec<Range<usize>> = parser
        .reference_definitions()
        .iter()
        .map(|(_, definition)| definition.span.clone())
        .collect();
    for range in definitions {
        push(range, ElementKind::Definition);
    }
    for (event, range) in parser.into_offset_iter() {
        let is_link_boundary = matches!(
            event,
            Event::Start(Tag::Link { .. } | Tag::Image { .. })
                | Event::End(TagEnd::Link | TagEnd::Image)
        );
        if !is_link_boundary && let Some(link) = open_links.last_mut() {
            link.include(&range);
        }

        let plain_text = matches!(event, Event::Text(_)) && open_links.is_empty() && !in_code_block;
        if plain_text {
            match text_runs.last_mut() {
                Some(run) if run.end == range.start => run.end = range.end,
                _ => text_runs.push(range.clone()),
            }
        } else if !matches!(event, Event::Text(_)) {
            // Anything else ends the run: the next text starts a new one.
            text_runs.push(range.end..range.end);
        }

        match event {
            Event::Start(tag) => match tag {
                Tag::Heading { level, .. } => {
                    push(range.clone(), ElementKind::Heading(level as u8));
                    markers::heading(text, range)
                        .into_iter()
                        .for_each(|m| push(m, ElementKind::Marker));
                }
                Tag::Emphasis | Tag::Strong => {
                    let (kind, width) = if matches!(tag, Tag::Strong) {
                        (ElementKind::Strong, 2)
                    } else {
                        (ElementKind::Emphasis, 1)
                    };
                    push(range.clone(), kind);
                    markers::delimiters(range, width)
                        .into_iter()
                        .for_each(|m| push(m, ElementKind::Marker));
                }
                Tag::Strikethrough => {
                    push(range.clone(), ElementKind::Strikethrough);
                    let source = &text[range.clone()];
                    let tildes = source.len() - source.trim_start_matches('~').len();
                    markers::delimiters(range, tildes.max(1))
                        .into_iter()
                        .for_each(|m| push(m, ElementKind::Marker));
                }
                Tag::Subscript | Tag::Superscript => {
                    let kind = if matches!(tag, Tag::Subscript) {
                        ElementKind::Subscript
                    } else {
                        ElementKind::Superscript
                    };
                    push(range.clone(), kind);
                    markers::delimiters(range, 1)
                        .into_iter()
                        .for_each(|m| push(m, ElementKind::Marker));
                }
                Tag::CodeBlock(_) => {
                    in_code_block = true;
                    push(range.clone(), ElementKind::CodeBlock);
                    markers::code_fences(text, range)
                        .into_iter()
                        .for_each(|m| push(m, ElementKind::Marker));
                }
                Tag::BlockQuote(kind) => {
                    push(range.clone(), ElementKind::BlockQuote);
                    if let Some(kind) = kind {
                        push(range.clone(), ElementKind::Alert(alert_kind(kind)));
                        if let Some(title) = markers::alert_title(text, range.clone()) {
                            push(title.clone(), ElementKind::AlertTitle);
                            push(title.start..title.start + 2, ElementKind::Marker);
                            push(title.end - 1..title.end, ElementKind::Marker);
                        }
                    }
                    markers::quote(text, range)
                        .into_iter()
                        .for_each(|m| push(m, ElementKind::Marker));
                }
                Tag::Item => {
                    let marker = markers::list_marker(text, range);
                    if let Some(marker) = &marker {
                        push(marker.clone(), ElementKind::ListMarker);
                    }
                    item_bullets.push(marker);
                }
                Tag::Link { .. } | Tag::Image { .. } => {
                    let kind = if matches!(tag, Tag::Image { .. }) {
                        ElementKind::Image
                    } else {
                        ElementKind::Link
                    };
                    push(range.clone(), kind);
                    // A link nested in another's text (an image inside a link) is part of it.
                    if let Some(parent) = open_links.last_mut() {
                        parent.include(&range);
                    }
                    open_links.push(OpenLink {
                        range,
                        content: None,
                    });
                }
                Tag::HtmlBlock => push(range, ElementKind::Html),
                Tag::DefinitionListTitle => {
                    push(trim_end_lines(text, range), ElementKind::DefinitionTerm);
                }
                Tag::DefinitionListDefinition => {
                    let detail = trim_end_lines(text, range);
                    if let Some(marker) = markers::definition_marker(text, detail.start) {
                        push(marker, ElementKind::Marker);
                    }
                    push(detail, ElementKind::DefinitionDetail);
                }
                Tag::FootnoteDefinition(_) => {
                    if let Some(label) = markers::footnote_label(text, range.start) {
                        push(label.start..label.end, ElementKind::Footnote);
                        push(label.start..label.start + 2, ElementKind::Marker);
                        push(label.end - 2..label.end, ElementKind::Marker);
                    }
                }
                _ => {}
            },
            Event::End(TagEnd::Link | TagEnd::Image) => {
                if let Some(link) = open_links.pop() {
                    link.markers()
                        .into_iter()
                        .for_each(|m| push(m, ElementKind::Marker));
                }
            }
            Event::End(TagEnd::CodeBlock) => in_code_block = false,
            Event::End(TagEnd::Item) => {
                item_bullets.pop();
            }
            Event::TaskListMarker(checked) => {
                let line_end = text[range.end..]
                    .find(['\n', '\r'])
                    .map_or(text.len(), |i| range.end + i);
                let after = &text[range.end..line_end];
                let done_start = range.end + after.len() - after.trim_start().len();
                push(range.clone(), ElementKind::TaskMarker(checked));
                if checked && line_end > done_start {
                    push(done_start..line_end, ElementKind::TaskDone);
                }
                if let Some(Some(bullet)) = item_bullets.last() {
                    task_bullets.push(bullet.start);
                }
            }
            Event::Code(_) => {
                push(range.clone(), ElementKind::InlineCode);
                markers::code_span(text, range)
                    .into_iter()
                    .for_each(|m| push(m, ElementKind::Marker));
            }
            Event::Text(_) => {
                if let Some(backslash) = escape_before(text, range.start) {
                    push(backslash, ElementKind::Marker);
                }
            }
            Event::InlineHtml(_) => push(range, ElementKind::Html),
            Event::FootnoteReference(_) if range.len() >= 4 => {
                push(range.clone(), ElementKind::Footnote);
                push(range.start..range.start + 2, ElementKind::Marker);
                push(range.end - 1..range.end, ElementKind::Marker);
            }
            Event::Rule => push(range, ElementKind::ThematicBreak),
            _ => {}
        }
    }

    for run in text_runs.into_iter().filter(|run| !run.is_empty()) {
        let links = autolink::autolinks(&text[run.clone()]);
        for (script, kind) in scripts::scripts(&text[run.clone()]) {
            let inside_link = links
                .iter()
                .any(|link| link.start < script.end && script.start < link.end);
            if inside_link {
                continue;
            }
            let range = run.start + script.start..run.start + script.end;
            let kind = match kind {
                Script::Sub => ElementKind::Subscript,
                Script::Super => ElementKind::Superscript,
            };
            for marker in markers::delimiters(range.clone(), 1) {
                elements.push(Element {
                    range: marker,
                    kind: ElementKind::Marker,
                });
            }
            elements.push(Element { range, kind });
        }
        for code in emoji::shortcodes(&text[run.clone()]) {
            let inside_link = links
                .iter()
                .any(|link| link.start < code.end && code.start < link.end);
            if !inside_link {
                elements.push(Element {
                    range: run.start + code.start..run.start + code.end,
                    kind: ElementKind::Emoji,
                });
            }
        }
        for link in links {
            elements.push(Element {
                range: run.start + link.start..run.start + link.end,
                kind: ElementKind::Link,
            });
        }
    }

    if let Some(range) = front_matter(text) {
        elements.push(Element {
            range,
            kind: ElementKind::FrontMatter,
        });
    }
    for table in tables::tables(text) {
        table_elements(&table, &mut elements);
    }

    // Highlights may hold other styles (`==**b**==`), so they are found in the source, away
    // from code, HTML and front matter.
    let mut excluded: Vec<Range<usize>> = elements
        .iter()
        .filter(|e| {
            matches!(
                e.kind,
                ElementKind::InlineCode
                    | ElementKind::CodeBlock
                    | ElementKind::Html
                    | ElementKind::FrontMatter
            )
        })
        .map(|e| e.range.clone())
        .collect();
    excluded.sort_by_key(|range| range.start);
    for highlight in mark::highlights(text, &excluded) {
        let marks = markers::delimiters(highlight.clone(), 2);
        elements.push(Element {
            range: highlight,
            kind: ElementKind::Highlight,
        });
        for marker in marks {
            elements.push(Element {
                range: marker,
                kind: ElementKind::Marker,
            });
        }
    }

    // A task's bullet (`- [ ]`) is syntax: the checkbox stands for it. Its space goes with it.
    // Numbers (`1. [ ]`) stay.
    for element in &mut elements {
        let is_task_bullet = element.kind == ElementKind::ListMarker
            && task_bullets.contains(&element.range.start)
            && matches!(&text[element.range.clone()], "-" | "+" | "*");
        if is_task_bullet {
            element.kind = ElementKind::Marker;
            if text[element.range.end..].starts_with(' ') {
                element.range.end += 1;
            }
        }
    }

    // Stable: an element keeps coming before the markers that start where it starts.
    elements.sort_by_key(|e| e.range.start);
    elements
}

fn alert_kind(kind: BlockQuoteKind) -> AlertKind {
    match kind {
        BlockQuoteKind::Note => AlertKind::Note,
        BlockQuoteKind::Tip => AlertKind::Tip,
        BlockQuoteKind::Important => AlertKind::Important,
        BlockQuoteKind::Warning => AlertKind::Warning,
        BlockQuoteKind::Caution => AlertKind::Caution,
    }
}

/// A table's elements: the table, its header, its delimiter line, and as syntax everything in
/// a row that is not a cell's content (pipes and the spaces around the cells).
fn table_elements(table: &tables::Table, elements: &mut Vec<Element>) {
    let mut push = |range: Range<usize>, kind: ElementKind| {
        if !range.is_empty() {
            elements.push(Element { range, kind });
        }
    };
    push(table.range.clone(), ElementKind::Table);
    push(table.header.range.clone(), ElementKind::TableHeader);
    push(table.delimiter.clone(), ElementKind::TableDelimiter);
    push(table.delimiter.clone(), ElementKind::Marker);
    for row in std::iter::once(&table.header).chain(&table.rows) {
        let mut from = row.range.start;
        for cell in row.cells.iter().filter(|cell| !cell.is_empty()) {
            push(from..cell.start, ElementKind::Marker);
            from = cell.end;
        }
        push(from..row.range.end, ElementKind::Marker);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Kinds and source slices of the elements found in `text`, markers excluded.
    fn found(text: &str) -> Vec<(ElementKind, &str)> {
        parse(text)
            .into_iter()
            .filter(|e| e.kind != ElementKind::Marker && e.kind != ElementKind::ListMarker)
            .map(|e| (e.kind, &text[e.range]))
            .collect()
    }

    /// Source slices of the syntax markers found in `text`.
    fn markers(text: &str) -> Vec<&str> {
        parse(text)
            .into_iter()
            .filter(|e| e.kind == ElementKind::Marker)
            .map(|e| &text[e.range])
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
    fn heading_and_inline_markers() {
        assert_eq!(markers("## Title"), ["## "]);
        assert_eq!(markers("*a* **b** `c`"), ["*", "*", "**", "**", "`", "`"]);
    }

    #[test]
    fn link_markers_surround_the_text() {
        assert_eq!(
            markers("[text](https://x.y \"t\")"),
            ["[", "](https://x.y \"t\")"]
        );
        assert_eq!(markers("<https://x.y>"), ["<", ">"]);
        assert_eq!(markers("![alt](a.png)"), ["![", "](a.png)"]);
    }

    #[test]
    fn link_with_empty_text_is_all_syntax() {
        assert_eq!(markers("[](u)"), ["[](u)"]);
    }

    #[test]
    fn image_inside_link_keeps_link_text_intact() {
        let text = "[![a](i.png)](u)";
        assert_eq!(markers(text), ["[", "![", "](i.png)", "](u)"]);
    }

    #[test]
    fn escape_backslash_is_a_marker() {
        assert_eq!(markers("a \\* b"), ["\\"]);
        assert_eq!(markers("\\# not a heading"), ["\\"]);
    }

    #[test]
    fn escaped_backslash_marks_only_the_escaping_one() {
        // `\\\\b`: the first backslash escapes the second, which stays as text.
        assert_eq!(markers("a \\\\b"), ["\\"]);
    }

    #[test]
    fn list_markers_are_reported() {
        let text = "- one
- two

1. first
";
        let list: Vec<&str> = parse(text)
            .into_iter()
            .filter(|e| e.kind == ElementKind::ListMarker)
            .map(|e| &text[e.range])
            .collect();
        assert_eq!(list, ["-", "-", "1."]);
    }

    #[test]
    fn quote_and_fence_markers() {
        assert_eq!(markers("> a\n> b"), ["> ", "> "]);
        assert_eq!(markers("```\ncode\n```"), ["```", "```"]);
    }

    #[test]
    fn elements_are_sorted_by_start() {
        let elements = parse("# A *b* [c](d)\n\n> e");
        assert!(
            elements
                .windows(2)
                .all(|w| w[0].range.start <= w[1].range.start)
        );
    }

    #[test]
    fn strikethrough_with_its_tildes() {
        assert_eq!(
            found("a ~~gone~~ b"),
            [(ElementKind::Strikethrough, "~~gone~~")]
        );
        assert_eq!(markers("~~gone~~"), ["~~", "~~"]);
        assert_eq!(markers("~one~"), ["~", "~"]);
    }

    #[test]
    fn task_lists() {
        let text = "- [ ] todo\n- [x] done\n1. [x] numbered\n";
        assert_eq!(
            found(text),
            [
                (ElementKind::TaskMarker(false), "[ ]"),
                (ElementKind::TaskMarker(true), "[x]"),
                (ElementKind::TaskDone, "done"),
                (ElementKind::TaskMarker(true), "[x]"),
                (ElementKind::TaskDone, "numbered"),
            ]
        );
        // The bullets become syntax, the number stays a list marker.
        assert_eq!(markers(text), ["- ", "- "]);
        let numbers: Vec<_> = parse(text)
            .into_iter()
            .filter(|e| e.kind == ElementKind::ListMarker)
            .map(|e| &text[e.range])
            .collect();
        assert_eq!(numbers, ["1."]);
    }

    #[test]
    fn brackets_outside_a_list_are_not_a_task() {
        assert!(found("[ ] not a task").is_empty());
    }

    #[test]
    fn bare_addresses_are_links() {
        assert_eq!(
            found("Visit www.example.com or https://a.b/c_d_e, mail me@x.org."),
            [
                (ElementKind::Link, "www.example.com"),
                (ElementKind::Link, "https://a.b/c_d_e"),
                (ElementKind::Link, "me@x.org"),
            ]
        );
    }

    #[test]
    fn addresses_in_code_or_links_are_left_alone() {
        assert_eq!(
            found("`www.a.com` [www.b.com](u)\n\n```\nwww.c.com\n```"),
            [
                (ElementKind::InlineCode, "`www.a.com`"),
                (ElementKind::Link, "[www.b.com](u)"),
                (ElementKind::CodeBlock, "```\nwww.c.com\n```"),
            ]
        );
    }

    #[test]
    fn footnotes_show_their_label() {
        let text = "Said[^1].\n\n[^1]: The note.\n";
        assert_eq!(
            found(text),
            [
                (ElementKind::Footnote, "[^1]"),
                (ElementKind::Footnote, "[^1]:"),
            ]
        );
        assert_eq!(markers(text), ["[^", "]", "[^", "]:"]);
    }

    #[test]
    fn reference_definitions() {
        let text = "A [link][r].\n\n[r]: https://x.com \"Title\"\n";
        assert_eq!(
            found(text),
            [
                (ElementKind::Link, "[link][r]"),
                (ElementKind::Definition, "[r]: https://x.com \"Title\""),
            ]
        );
    }

    #[test]
    fn table_syntax_is_everything_but_the_cells() {
        let text = "| a | **b** |\n|---|:-:|\n| c |   |\n";
        assert_eq!(
            markers(text),
            ["| ", " | ", "**", "**", " |", "|---|:-:|\n", "| ", " |   |"]
        );
        let kinds: Vec<_> = found(text).into_iter().map(|(kind, _)| kind).collect();
        assert_eq!(
            kinds,
            [
                ElementKind::Table,
                ElementKind::TableHeader,
                ElementKind::Strong,
                ElementKind::TableDelimiter
            ]
        );
    }

    #[test]
    fn alerts_are_quotes_with_a_title() {
        let text = "> [!WARNING]\n> Careful.\n\n> plain\n";
        assert_eq!(
            found(text),
            [
                (ElementKind::BlockQuote, "> [!WARNING]\n> Careful.\n"),
                (
                    ElementKind::Alert(AlertKind::Warning),
                    "> [!WARNING]\n> Careful.\n"
                ),
                (ElementKind::AlertTitle, "[!WARNING]"),
                (ElementKind::BlockQuote, "> plain\n"),
            ]
        );
        assert_eq!(markers(text), ["> ", "[!", "]", "> ", "> "]);
    }

    #[test]
    fn front_matter_only_at_the_start() {
        let text = "---\ntitle: Hello\n---\n\n# Body\n";
        assert_eq!(
            found(text),
            [
                (ElementKind::FrontMatter, "---\ntitle: Hello\n---"),
                (ElementKind::Heading(1), "# Body\n"),
            ]
        );
        // Further down, `---` stays a rule or a heading's underline.
        let later = "text\n\n---\nnot: meta\n---\n";
        assert_eq!(
            found(later),
            [
                (ElementKind::ThematicBreak, "---\n"),
                (ElementKind::Heading(2), "not: meta\n---\n"),
            ]
        );
        assert!(front_matter("---\nnever closed\n").is_none());
    }

    #[test]
    fn subscript_and_superscript() {
        let text = "H~2~O, x^2^, a ~b~ c and ~~gone~~";
        assert_eq!(
            found(text),
            [
                (ElementKind::Subscript, "~2~"),
                (ElementKind::Superscript, "^2^"),
                (ElementKind::Subscript, "~b~"),
                (ElementKind::Strikethrough, "~~gone~~"),
            ]
        );
        assert_eq!(markers(text), ["~", "~", "^", "^", "~", "~", "~~", "~~"]);
    }

    #[test]
    fn a_tilde_in_an_address_is_not_a_subscript() {
        let text = "see https://a.com/~me/x~y";
        assert_eq!(found(text), [(ElementKind::Link, "https://a.com/~me/x~y")]);
    }

    #[test]
    fn definition_lists() {
        let text = "Apple\n: A red fruit.\n:   A company.\n\nafter";
        assert_eq!(
            found(text),
            [
                (ElementKind::DefinitionTerm, "Apple"),
                (ElementKind::DefinitionDetail, ": A red fruit."),
                (ElementKind::DefinitionDetail, ":   A company."),
            ]
        );
        assert_eq!(markers(text), [": ", ":   "]);
    }

    #[test]
    fn highlights_outside_code() {
        let text = "a ==b== `==c==` ==**d**==\n\n```\n==e==\n```\n";
        let kinds: Vec<_> = found(text)
            .into_iter()
            .filter(|(kind, _)| *kind == ElementKind::Highlight)
            .map(|(_, source)| source)
            .collect();
        assert_eq!(kinds, ["==b==", "==**d**=="]);
    }

    #[test]
    fn emoji_shortcodes_in_text_only() {
        let text = "Hi :wave: `:wave:` https://a.com/:wave:";
        let emoji: Vec<_> = found(text)
            .into_iter()
            .filter(|(kind, _)| *kind == ElementKind::Emoji)
            .collect();
        assert_eq!(emoji, [(ElementKind::Emoji, ":wave:")]);
    }

    #[test]
    fn multiplication_is_not_emphasis() {
        assert!(parse("2 * 3 * 4").is_empty());
    }
}
