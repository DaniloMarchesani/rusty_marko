//! Live Markdown rendering: turns styled spans into an egui [`LayoutJob`].
//!
//! The text itself is never changed (what you see is still the Markdown you typed);
//! only fonts, sizes and colors vary.

use std::ops::Range;

use eframe::egui::{
    Align, Color32, CornerRadius, FontFamily, FontId, Stroke, TextFormat,
    text::{ByteIndex, LayoutJob, LayoutSection},
};

use super::theme::{self, Palette};
use rusty_marko_core::{
    models::{AlertKind, Settings, Style, StyledSpan},
    services::{ColumnAlign, Table},
};

/// Line height as a multiple of the font size, for comfortable reading.
pub const LINE_SPACING: f32 = 1.5;
/// Headings are large already: tighter lines look better.
const HEADING_LINE_SPACING: f32 = 1.3;
/// Code font size relative to the surrounding text: monospace looks larger at equal size.
const CODE_SCALE: f32 = 0.9;
/// Size of a footnote's label, raised like a superscript, relative to the text around it.
const FOOTNOTE_SCALE: f32 = 0.75;
/// Size of subscript and superscript text, relative to the text around it.
const SCRIPT_SCALE: f32 = 0.75;
/// Height of the box a subscript or superscript is aligned in, relative to its size.
const SCRIPT_LINE_HEIGHT: f32 = 1.15;
/// Font size of each heading level (H1 to H6), relative to body text.
const HEADING_SCALE: [f32; 6] = [2.0, 1.6, 1.35, 1.2, 1.05, 1.0];

/// Rendering choices that are not part of the theme.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderOptions {
    /// Hide syntax markers, except the ones the cursor touches (Typora-style).
    pub hide_markers: bool,
    /// Cursor position as a byte offset into the text, if known.
    pub cursor: Option<usize>,
    /// Size of the body text in points (from the settings); headings and code scale from it.
    pub font_size: f32,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            hide_markers: false,
            cursor: None,
            font_size: Settings::DEFAULT_FONT_SIZE,
        }
    }
}

/// Room left for an emoji in place of its hidden `:shortcode:`, relative to the text size.
pub const EMOJI_WIDTH_SCALE: f32 = 1.3;
/// How far a definition (`: text`) is indented once its `:` is hidden, relative to the text size.
const DEFINITION_INDENT_SCALE: f32 = 1.6;
/// Space between a table cell's content and the column's edges, relative to the text size.
const CELL_PADDING_SCALE: f32 = 0.8;

/// Where a table's columns go once its syntax is hidden (the cursor is elsewhere), from the
/// widths of its cells' content.
#[derive(Debug, Clone, PartialEq)]
pub struct TableGeometry {
    pub range: Range<usize>,
    /// The left edge of each column, then the table's right edge, from the text's left edge.
    pub edges: Vec<f32>,
    /// Where each row starts, header first.
    pub rows: Vec<usize>,
    /// Space to put before each non-empty cell, by the byte where its content starts.
    leadings: Vec<(usize, f32)>,
}

/// The geometry of each table of `text` whose syntax is hidden. `measure` gives the width of
/// a laid-out job (the caller has the fonts).
pub fn table_geometry(
    text: &str,
    spans: &[StyledSpan],
    tables: &[Table],
    palette: &Palette,
    options: RenderOptions,
    measure: &mut dyn FnMut(LayoutJob) -> f32,
) -> Vec<TableGeometry> {
    let padding = options.font_size * CELL_PADDING_SCALE;
    tables
        .iter()
        .filter(|table| options.hide_markers && !touches(options.cursor, &table.range))
        .map(|table| {
            let rows: Vec<_> = std::iter::once(&table.header).chain(&table.rows).collect();
            let columns = table.alignments.len();
            let cell_width = |cell: &Range<usize>, measure: &mut dyn FnMut(LayoutJob) -> f32| {
                let job = cell_job(text, spans, cell, palette, options);
                measure(job)
            };
            let measured: Vec<Vec<f32>> = rows
                .iter()
                .map(|row| {
                    row.cells
                        .iter()
                        .take(columns)
                        .map(|cell| cell_width(cell, measure))
                        .collect()
                })
                .collect();
            let mut widths = vec![options.font_size; columns];
            for row in &measured {
                for (width, cell) in widths.iter_mut().zip(row) {
                    *width = width.max(*cell);
                }
            }
            let mut edges = vec![0.0];
            for width in &widths {
                edges.push(edges.last().copied().unwrap_or(0.0) + width + 2.0 * padding);
            }
            let mut leadings = Vec::new();
            for (row, cells) in rows.iter().zip(&measured) {
                let mut x = 0.0;
                for (column, (cell, width)) in row.cells.iter().zip(cells).enumerate() {
                    if cell.is_empty() {
                        continue;
                    }
                    let free = widths[column] - width;
                    let offset = match table.alignments[column] {
                        ColumnAlign::Left => 0.0,
                        ColumnAlign::Center => free / 2.0,
                        ColumnAlign::Right => free,
                    };
                    let content_x = edges[column] + padding + offset;
                    leadings.push((cell.start, (content_x - x).max(0.0)));
                    x = content_x + width;
                }
            }
            TableGeometry {
                range: table.range.clone(),
                edges,
                rows: rows.iter().map(|row| row.range.start).collect(),
                leadings,
            }
        })
        .collect()
}

/// The layout of one cell's content on its own, syntax hidden, to measure it.
fn cell_job(
    text: &str,
    spans: &[StyledSpan],
    cell: &Range<usize>,
    palette: &Palette,
    options: RenderOptions,
) -> LayoutJob {
    let local: Vec<StyledSpan> = spans
        .iter()
        .filter(|span| span.range.start < cell.end && cell.start < span.range.end)
        .map(|span| StyledSpan {
            range: span.range.start.max(cell.start) - cell.start
                ..span.range.end.min(cell.end) - cell.start,
            style: span.style,
        })
        .collect();
    let options = RenderOptions {
        hide_markers: true,
        cursor: None,
        ..options
    };
    layout_job(&text[cell.clone()], &local, palette, options)
}

/// Builds the layout of `text`, styling each span. `spans` must cover the text in order.
pub fn layout_job(
    text: &str,
    spans: &[StyledSpan],
    palette: &Palette,
    options: RenderOptions,
) -> LayoutJob {
    layout_job_with_tables(text, spans, palette, options, &[])
}

/// The code of each fenced block that names its language: the language, and the byte range of
/// the lines between the fences.
pub fn code_bodies<'a>(text: &'a str, spans: &[StyledSpan]) -> Vec<(&'a str, Range<usize>)> {
    blocks(text, spans)
        .into_iter()
        .filter(|block| block.kind == BlockKind::Code && block.range.start < text.len())
        .filter(|block| !(block.range.start == 0 && text.starts_with("---")))
        .filter_map(|block| {
            let language = block.language?;
            let source = &text[block.range.clone()];
            let start = block.range.start + source.find('\n')? + 1;
            let last_line_start = block.range.start + source.rfind('\n')? + 1;
            let last_line = text[last_line_start..block.range.end].trim();
            let closed = last_line.len() >= 3
                && (last_line.chars().all(|c| c == '`') || last_line.chars().all(|c| c == '~'));
            let end = if closed {
                last_line_start
            } else {
                block.range.end
            };
            (start <= end).then_some((language, start..end))
        })
        .collect()
}

/// What [`layout_job_with`] adds to a plain layout.
#[derive(Debug, Clone, Copy, Default)]
pub struct LayoutExtras<'a> {
    /// Tables to line up (from [`table_geometry`]), their delimiter lines hidden.
    pub tables: &'a [TableGeometry],
    /// Colors of code tokens, by byte range of the text, in order.
    pub code_colors: &'a [(Range<usize>, Color32)],
}

/// Like [`layout_job`], lining up the columns of the tables in `tables` (from
/// [`table_geometry`]) and hiding their delimiter lines.
pub fn layout_job_with_tables(
    text: &str,
    spans: &[StyledSpan],
    palette: &Palette,
    options: RenderOptions,
    tables: &[TableGeometry],
) -> LayoutJob {
    let extras = LayoutExtras {
        tables,
        ..LayoutExtras::default()
    };
    layout_job_with(text, spans, palette, options, extras)
}

/// Like [`layout_job`], with tables lined up and code colored (see [`LayoutExtras`]).
pub fn layout_job_with(
    text: &str,
    spans: &[StyledSpan],
    palette: &Palette,
    options: RenderOptions,
    extras: LayoutExtras<'_>,
) -> LayoutJob {
    let tables = extras.tables;
    let leadings: std::collections::HashMap<usize, f32> = tables
        .iter()
        .flat_map(|table| table.leadings.iter().copied())
        .collect();
    // The table the cursor is in shows all of its syntax, so it can be edited as a grid.
    let editing_table = table_ranges(spans)
        .into_iter()
        .find(|table| touches(options.cursor, table));
    // Dashes being typed under a paragraph: it stays a paragraph until they are done.
    let setext = options
        .cursor
        .and_then(|cursor| setext_in_progress(text, spans, cursor));
    let mut job = LayoutJob::default();
    for span in spans {
        let plain;
        let span = match &setext {
            Some(heading) if heading.contains(&span.range.start) => {
                let mut style = span.style;
                style.heading = None;
                plain = StyledSpan {
                    range: span.range.clone(),
                    style,
                };
                &plain
            }
            _ => span,
        };
        let source = &text[span.range.clone()];
        let in_table = tables.iter().any(|table| {
            table.range.start <= span.range.start && span.range.start < table.range.end
        });
        if in_table && span.style.table_delimiter {
            // The whole line, its break too, so it takes no height at all.
            job.append(source, 0.0, hidden_format());
            continue;
        }
        let mut leading = leadings.get(&span.range.start).copied().unwrap_or(0.0);
        let editing = editing_table
            .as_ref()
            .is_some_and(|table| span.style.table && table.contains(&span.range.start));
        let concealed =
            options.hide_markers && !editing && !touches(options.cursor, &visible(text, span));
        if concealed && span.style.definition_detail && span.style.marker && source.starts_with(':')
        {
            // The hidden `:` leaves the definition indented under its term.
            leading += options.font_size * DEFINITION_INDENT_SCALE;
        }
        if span.style.thematic_break && opens_front_matter(text, span) {
            // Front matter being written: the dashes stay as typed until it is closed.
            let format = TextFormat {
                color: palette.marker,
                strikethrough: Stroke::NONE,
                ..text_format(span.style, palette, options.font_size)
            };
            append_with_plain_newlines(
                &mut job,
                source,
                leading,
                format,
                palette,
                options.font_size,
            );
            continue;
        }
        if concealed && span.style.thematic_break {
            // Invisible but still a line of text: the editor draws the rule across the column.
            let format = TextFormat {
                color: Color32::TRANSPARENT,
                strikethrough: Stroke::NONE,
                ..text_format(span.style, palette, options.font_size)
            };
            append_with_plain_newlines(
                &mut job,
                source,
                leading,
                format,
                palette,
                options.font_size,
            );
            continue;
        }
        if concealed && span.style.emoji {
            // The editor draws the emoji in the room left before the hidden shortcode.
            let room = options.font_size * EMOJI_WIDTH_SCALE;
            job.append(source, leading + room, hidden_format());
            continue;
        }
        let format = if concealed && is_hideable(span.style) {
            hidden_format()
        } else if concealed && (is_bullet(span.style, source) || span.style.task.is_some()) {
            // Keeps its width so the text does not move; the editor draws a dot or a checkbox
            // instead.
            TextFormat {
                color: Color32::TRANSPARENT,
                ..text_format(span.style, palette, options.font_size)
            }
        } else {
            text_format(span.style, palette, options.font_size)
        };
        if span.style.code_block && !span.style.marker && !extras.code_colors.is_empty() {
            append_colored(
                &mut job,
                text,
                span.range.clone(),
                &format,
                extras,
                palette,
                options,
            );
            continue;
        }
        append_with_plain_newlines(
            &mut job,
            source,
            leading,
            format,
            palette,
            options.font_size,
        );
    }
    if options.hide_markers {
        collapse_rule_separators(&mut job, text, spans);
    }
    job
}

/// The hint shown in an empty document: body text, so it lines up with the cursor and with
/// what will be typed, but faint and in italics.
pub fn placeholder_job(text: &str, palette: &Palette, font_size: f32) -> LayoutJob {
    let mut format = text_format(Style::default(), palette, font_size);
    format.italics = true;
    format.color = palette.text_muted.gamma_multiply(PLACEHOLDER_OPACITY);
    LayoutJob::single_section(text.to_owned(), format)
}

/// The empty line that keeps a horizontal rule apart from the text above it (or it would
/// underline the text into a heading) takes no room: the rule sits right under the text.
fn collapse_rule_separators(job: &mut LayoutJob, text: &str, spans: &[StyledSpan]) {
    for separator in rule_separators(text, spans) {
        // Sections of the same format are merged: cut the line break out of its section.
        let Some(index) = job.sections.iter().position(|section| {
            section.byte_range.start.0 <= separator && separator < section.byte_range.end.0
        }) else {
            continue;
        };
        let section = job.sections.remove(index);
        let (start, end) = (section.byte_range.start.0, section.byte_range.end.0);
        let base = section.clone();
        let piece = |range: Range<usize>, leading_space: f32, format: TextFormat| LayoutSection {
            leading_space,
            byte_range: ByteIndex(range.start)..ByteIndex(range.end),
            format,
            ..base.clone()
        };
        let mut pieces = Vec::new();
        if start < separator {
            pieces.push(piece(
                start..separator,
                section.leading_space,
                section.format.clone(),
            ));
        }
        let leading = if start < separator {
            0.0
        } else {
            section.leading_space
        };
        pieces.push(piece(separator..separator + 1, leading, hidden_format()));
        if separator + 1 < end {
            pieces.push(piece(separator + 1..end, 0.0, section.format));
        }
        job.sections.splice(index..index, pieces);
    }
}

/// Byte of the empty line right above each horizontal rule (below another line): the line
/// break that makes up the empty line. Under text it keeps the rule from underlining the text
/// into a heading; it stays hidden when the line above is empty too (a new line opened there),
/// so only the empty lines the user made show.
pub fn rule_separators(text: &str, spans: &[StyledSpan]) -> Vec<usize> {
    let mut separators: Vec<usize> = spans
        .iter()
        .filter(|span| span.style.thematic_break)
        .filter_map(|span| {
            let rule_line = text[..span.range.start].rfind('\n')? + 1;
            let separator = rule_line.checked_sub(1)?;
            let above_end = separator.checked_sub(1)?;
            (text.as_bytes().get(above_end) == Some(&b'\n')).then_some(separator)
        })
        .collect();
    separators.dedup();
    separators
}

/// Appends the code in `range`, each token in its color (text not covered keeps `format`).
fn append_colored(
    job: &mut LayoutJob,
    text: &str,
    range: Range<usize>,
    format: &TextFormat,
    extras: LayoutExtras<'_>,
    palette: &Palette,
    options: RenderOptions,
) {
    let colors = extras.code_colors;
    let size = options.font_size;
    // The first token that ends after the span starts.
    let first = colors.partition_point(|(token, _)| token.end <= range.start);
    let mut at = range.start;
    for (token, color) in &colors[first..] {
        if token.start >= range.end {
            break;
        }
        let start = token.start.max(at);
        if start > at {
            append_with_plain_newlines(job, &text[at..start], 0.0, format.clone(), palette, size);
        }
        let end = token.end.min(range.end);
        let colored = TextFormat {
            color: *color,
            ..format.clone()
        };
        append_with_plain_newlines(job, &text[start..end], 0.0, colored, palette, size);
        at = end;
    }
    if at < range.end {
        append_with_plain_newlines(
            job,
            &text[at..range.end],
            0.0,
            format.clone(),
            palette,
            size,
        );
    }
}

/// The byte ranges of the tables, from the spans: runs of spans in a table.
fn table_ranges(spans: &[StyledSpan]) -> Vec<Range<usize>> {
    let mut tables: Vec<Range<usize>> = Vec::new();
    for span in spans.iter().filter(|span| span.style.table) {
        match tables.last_mut() {
            Some(last) if last.end == span.range.start => last.end = span.range.end,
            _ => tables.push(span.range.clone()),
        }
    }
    tables
}

/// Appends `source` in `format`, but each line break in the body text's format: egui gives
/// the empty line after a break the height of the break's font, so a break styled as a
/// heading would leave a heading-sized cursor on the plain line below it.
///
/// `leading` is empty space before the first character (to line up table cells).
fn append_with_plain_newlines(
    job: &mut LayoutJob,
    source: &str,
    mut leading: f32,
    format: TextFormat,
    palette: &Palette,
    font_size: f32,
) {
    for piece in source.split_inclusive('\n') {
        match piece.strip_suffix('\n') {
            Some(line) => {
                if !line.is_empty() {
                    job.append(line, std::mem::take(&mut leading), format.clone());
                }
                let line_break = text_format(Style::default(), palette, font_size);
                job.append("\n", std::mem::take(&mut leading), line_break);
            }
            None => job.append(piece, std::mem::take(&mut leading), format.clone()),
        }
    }
}

/// Byte offsets of the list bullets (`-`, `+`, `*`) that [`layout_job`] makes invisible, for
/// the editor to draw as dots.
pub fn concealed_bullets(text: &str, spans: &[StyledSpan], options: RenderOptions) -> Vec<usize> {
    if !options.hide_markers {
        return Vec::new();
    }
    spans
        .iter()
        .filter(|span| is_bullet(span.style, &text[span.range.clone()]))
        .filter(|span| !touches(options.cursor, &span.range))
        .map(|span| span.range.start)
        .collect()
}

/// The `:shortcode:`s that [`layout_job`] hides for the editor to draw as emoji: where each
/// starts, and its emoji.
pub fn concealed_emoji(
    text: &str,
    spans: &[StyledSpan],
    options: RenderOptions,
) -> Vec<(usize, &'static str)> {
    if !options.hide_markers {
        return Vec::new();
    }
    spans
        .iter()
        .filter(|span| span.style.emoji && !touches(options.cursor, &span.range))
        .filter_map(|span| {
            rusty_marko_core::services::emoji(&text[span.range.clone()])
                .map(|emoji| (span.range.start, emoji))
        })
        .collect()
}

/// Start of each thematic break (`---`) that [`layout_job`] makes invisible, for the editor to
/// draw as a line across the text column.
pub fn concealed_rules(text: &str, spans: &[StyledSpan], options: RenderOptions) -> Vec<usize> {
    if !options.hide_markers {
        return Vec::new();
    }
    spans
        .iter()
        .filter(|span| span.style.thematic_break && !opens_front_matter(text, span))
        .filter(|span| !touches(options.cursor, &visible(text, span)))
        .map(|span| span.range.start)
        .collect()
}

/// Whether `span` is a `---` on the document's first line: the opening of front matter not
/// closed yet (closed front matter is not a rule), never a horizontal rule (as in Typora).
fn opens_front_matter(text: &str, span: &StyledSpan) -> bool {
    span.range.start == 0 && text[span.range.clone()].trim_end() == "---"
}

/// The part of `span` the cursor must touch to reveal its syntax. A horizontal rule's line
/// ends with its line break: the cursor on the next line must not count as on the rule.
fn visible(text: &str, span: &StyledSpan) -> Range<usize> {
    if span.style.thematic_break {
        let body = text[span.range.clone()].trim_end_matches(['\n', '\r']);
        span.range.start..span.range.start + body.len()
    } else {
        span.range.clone()
    }
}

/// A task's checkbox that [`layout_job`] makes invisible, for the editor to draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Checkbox {
    /// Byte offset of the `[`; the box covers `[ ]`, three characters.
    pub start: usize,
    pub checked: bool,
}

/// The task checkboxes that [`layout_job`] makes invisible.
pub fn concealed_checkboxes(spans: &[StyledSpan], options: RenderOptions) -> Vec<Checkbox> {
    if !options.hide_markers {
        return Vec::new();
    }
    spans
        .iter()
        .filter(|span| !touches(options.cursor, &span.range))
        .filter_map(|span| {
            span.style.task.map(|checked| Checkbox {
                start: span.range.start,
                checked,
            })
        })
        .collect()
}

/// Whether the cursor is inside `range` or right at one of its ends: the syntax it touches
/// stays visible so it can be edited, everything else disappears as soon as it is typed.
/// The setext heading whose `-` underline holds the cursor, from the start of its text to the
/// end of the underline: the dashes are being written, so [`layout_job`] keeps the text
/// a paragraph (Typora-like) instead of turning it into a heading at the first `-`.
pub fn setext_in_progress(text: &str, spans: &[StyledSpan], cursor: usize) -> Option<Range<usize>> {
    let line = dash_line(text, cursor)?;
    let underline = spans.iter().position(|span| {
        span.range.contains(&line.start) && span.style.heading == Some(2) && span.style.marker
    })?;
    // The heading's text: the spans right before the underline that belong to it.
    let mut start = spans[underline].range.start;
    for span in spans[..underline].iter().rev() {
        if span.style.heading != Some(2) || span.range.end != start {
            break;
        }
        start = span.range.start;
    }
    Some(start..line.end)
}

/// The line holding `cursor`, if it is only dashes (up to three spaces before, any after) and
/// not the first line: the range from its first dash to the end of its dashes.
pub fn dash_line(text: &str, cursor: usize) -> Option<Range<usize>> {
    let cursor = cursor.min(text.len());
    let line_start = text[..cursor].rfind('\n')? + 1;
    let line_end = text[cursor..]
        .find('\n')
        .map_or(text.len(), |at| cursor + at);
    let line = &text[line_start..line_end];
    let indent = line.len() - line.trim_start_matches(' ').len();
    let dashes = line[indent..].trim_end_matches([' ', '\t']);
    let only_dashes = !dashes.is_empty() && dashes.bytes().all(|byte| byte == b'-');
    (indent <= 3 && only_dashes).then(|| line_start + indent..line_start + indent + dashes.len())
}

fn touches(cursor: Option<usize>, range: &Range<usize>) -> bool {
    cursor.is_some_and(|cursor| range.start <= cursor && cursor <= range.end)
}

/// An unordered list marker; numbers (`1.`) are kept as they are.
fn is_bullet(style: Style, source: &str) -> bool {
    style.list_marker && matches!(source, "-" | "+" | "*")
}

/// A block drawn with a decoration behind its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block<'a> {
    pub kind: BlockKind,
    /// Bytes from the start of the first line to the end of the last one (newline excluded).
    pub range: Range<usize>,
    /// Language of a fenced code block (` ```rust ` gives `rust`).
    pub language: Option<&'a str>,
    /// For a quote that is a GitHub alert, its kind.
    pub alert: Option<AlertKind>,
}

/// How a [`Block`] is decorated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockKind {
    /// A box behind the code.
    Code,
    /// A bar left of the quote.
    Quote,
}

/// Code blocks and quotes of `text`, in order, from its styled spans.
pub fn blocks<'a>(text: &'a str, spans: &[StyledSpan]) -> Vec<Block<'a>> {
    let mut blocks: Vec<Block<'a>> = Vec::new();
    for span in spans {
        let kind = if span.style.code_block || span.style.front_matter {
            BlockKind::Code
        } else if span.style.quote {
            BlockKind::Quote
        } else {
            continue;
        };
        match blocks.last_mut() {
            Some(last)
                if last.kind == kind
                    && last.alert == span.style.alert
                    && last.range.end == span.range.start =>
            {
                last.range.end = span.range.end;
            }
            _ => blocks.push(Block {
                kind,
                range: span.range.clone(),
                language: None,
                alert: span.style.alert,
            }),
        }
    }
    for block in &mut blocks {
        let start = text[..block.range.start].rfind('\n').map_or(0, |i| i + 1);
        let source = text[block.range.clone()].trim_end_matches(['\n', '\r']);
        block.range = start..block.range.start + source.len();
        if block.kind == BlockKind::Code {
            block.language = if block.range.start == 0 && text.starts_with("---") {
                // Front matter: only ever at the very start, and always YAML.
                Some("yaml")
            } else {
                fence_language(&text[block.range.clone()])
            };
        }
    }
    blocks
}

/// The info string of a fenced code block, if it has one.
fn fence_language(block: &str) -> Option<&str> {
    let first_line = block.lines().next()?.trim_start();
    let fence = first_line
        .chars()
        .next()
        .filter(|c| matches!(c, '`' | '~'))?;
    let info = first_line.trim_start_matches(fence).trim();
    info.split_whitespace().next()
}

/// Whether a span may be hidden: any syntax marker. Quotes and code blocks stay recognizable
/// because the editor draws a bar or a box around them (see [`blocks`]); list markers are
/// not markers and always show.
fn is_hideable(style: Style) -> bool {
    style.marker
}

/// How much of the muted text color the empty document's hint keeps: fainter than any text.
const PLACEHOLDER_OPACITY: f32 = 0.6;

/// Size of hidden syntax: small enough that even a long link address takes no visible room
/// (at 1 point each character still took half a point).
const HIDDEN_FONT_SIZE: f32 = 0.05;

/// Practically invisible: transparent and almost zero-width, but still in the text so the
/// cursor and editing keep working.
fn hidden_format() -> TextFormat {
    TextFormat {
        font_id: FontId::proportional(HIDDEN_FONT_SIZE),
        color: Color32::TRANSPARENT,
        ..TextFormat::default()
    }
}

/// How a span with the given logical style looks.
fn text_format(style: Style, palette: &Palette, base: f32) -> TextFormat {
    let (size, spacing) = match style.heading {
        Some(level) => (base * heading_scale(level), HEADING_LINE_SPACING),
        None => (base, LINE_SPACING),
    };
    let family = if style.heading.is_some()
        || style.strong
        || style.list_marker
        || style.table_header
        || style.definition_term
    {
        semibold()
    } else {
        FontFamily::Proportional
    };
    let mut format = TextFormat {
        font_id: FontId::new(size, family),
        // Computed from the surrounding size so code or markers never change the row height.
        line_height: Some((size * spacing).round()),
        color: palette.text,
        italics: style.emphasis,
        ..TextFormat::default()
    };

    if style.highlight {
        format.background = palette.highlight;
        format.background_corner_radius = CornerRadius::same(3);
    }
    if style.subscript || style.superscript {
        format.font_id.size = size * SCRIPT_SCALE;
        // A short box, pushed to the top or bottom of the row: the shift is the room left over.
        format.line_height = Some(size * SCRIPT_SCALE * SCRIPT_LINE_HEIGHT);
        format.valign = if style.subscript {
            Align::BOTTOM
        } else {
            Align::TOP
        };
    }
    if style.strikethrough {
        format.strikethrough = Stroke::new(1.0, palette.text);
    }
    if style.inline_code {
        format.font_id = FontId::monospace(size * CODE_SCALE);
        format.background = palette.code_background;
        format.background_corner_radius = CornerRadius::same(3);
    }
    if style.code_block {
        // No glyph background: the editor draws one box behind the whole block.
        format.font_id = FontId::monospace(size * CODE_SCALE);
    }
    if style.front_matter {
        format.font_id = FontId::monospace(size * CODE_SCALE);
        format.color = palette.text_muted;
    }
    if style.html {
        format.font_id = FontId::monospace(size * CODE_SCALE);
        format.color = palette.text_muted;
    }
    if style.quote {
        format.color = palette.text_muted;
    }
    if let Some(kind) = style.alert {
        // An alert is meant to be read: its text is not dimmed like a quote's.
        format.color = palette.text;
        if style.alert_title {
            format.font_id = FontId::new(size, semibold());
            format.color = palette.alert(kind);
        }
    }
    if style.list_marker {
        format.color = palette.accent;
    }
    if style.task.is_some() {
        format.font_id = FontId::monospace(size * CODE_SCALE);
        format.color = palette.marker;
    }
    if style.task_done {
        format.color = palette.text_muted;
        format.strikethrough = Stroke::new(1.0, palette.text_muted);
    }
    if style.thematic_break {
        // The dashes become a line.
        format.color = palette.text_muted;
        format.strikethrough = Stroke::new(1.5, palette.border);
    }
    if style.link || style.image || style.footnote {
        format.color = palette.accent;
    }
    if style.footnote {
        format.font_id = FontId::new(size * FOOTNOTE_SCALE, semibold());
        format.line_height = Some(size * FOOTNOTE_SCALE * SCRIPT_LINE_HEIGHT);
        format.valign = Align::TOP;
    }
    if style.definition {
        // Bookkeeping for links elsewhere: present, but out of the way.
        format.color = palette.text_muted;
    }
    if style.link {
        format.underline = Stroke::new(1.0, palette.accent.gamma_multiply(0.5));
    }
    // Last, so syntax is dimmed whatever it is part of.
    if style.marker {
        // Syntax recedes so the content stands out; it keeps its size so it stays editable.
        format.color = palette.marker;
        format.underline = Stroke::NONE;
        format.strikethrough = Stroke::NONE;
    }
    format
}

/// Size multiplier of a heading level; out-of-range levels are clamped to 1-6.
fn heading_scale(level: u8) -> f32 {
    HEADING_SCALE[usize::from(level.clamp(1, 6)) - 1]
}

fn semibold() -> FontFamily {
    FontFamily::Name(theme::SEMIBOLD.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusty_marko_core::services::highlight;

    use crate::views::theme::LIGHT;

    fn job(text: &str) -> LayoutJob {
        layout_job(text, &highlight(text), &LIGHT, RenderOptions::default())
    }

    fn hiding(text: &str, cursor: Option<usize>) -> LayoutJob {
        let options = RenderOptions {
            hide_markers: true,
            cursor,
            ..RenderOptions::default()
        };
        layout_job(text, &highlight(text), &LIGHT, options)
    }

    /// Whether the section starting at byte `start` is hidden.
    fn hidden_at(job: &LayoutJob, start: usize) -> bool {
        job.sections
            .iter()
            .find(|s| s.byte_range.start.0 <= start && start < s.byte_range.end.0)
            .is_some_and(|s| s.format.color == Color32::TRANSPARENT)
    }

    #[test]
    fn job_contains_the_whole_text_unchanged() {
        let text = "# Title\n\nSome **bold** text with `code`.\n";
        assert_eq!(job(text).text, text);
        assert_eq!(hiding(text, None).text, text);
    }

    #[test]
    fn markers_are_shown_unless_hiding_is_on() {
        let text = "## Title";
        assert!(!hidden_at(&job(text), 0));
        assert!(hidden_at(&hiding(text, None), 0));
    }

    #[test]
    fn only_markers_touching_the_cursor_stay_visible() {
        let text = "# One\n\n**two**";
        // Typing the heading's text: its `# ` is already gone.
        assert!(hidden_at(&hiding(text, Some(5)), 0));
        // Right after `# `: visible, so it can be edited.
        assert!(!hidden_at(&hiding(text, Some(2)), 0));
        assert!(!hidden_at(&hiding(text, Some(0)), 0));

        // Right after the closing `**`: that one shows, the opening one does not.
        let at_end = hiding(text, Some(text.len()));
        assert!(hidden_at(&at_end, 7));
        assert!(!hidden_at(&at_end, text.len() - 2));
        // Inside the bold word: both are gone.
        let inside = hiding(text, Some(text.find("wo").unwrap_or_default()));
        assert!(hidden_at(&inside, 7));
        assert!(hidden_at(&inside, text.len() - 2));
    }

    #[test]
    fn block_markers_hide_and_numbered_list_markers_stay() {
        let quote = "> quoted";
        assert!(hidden_at(&hiding(quote, None), 0));
        let fence = "```\ncode\n```";
        assert!(hidden_at(&hiding(fence, None), 0));
        assert!(!hidden_at(&hiding(fence, None), 4));
        let numbered = "1. item";
        assert!(!hidden_at(&hiding(numbered, None), 0));
    }

    #[test]
    fn bullets_are_concealed_away_from_the_cursor() {
        let text = "- one\n- two\n1. three";
        let spans = highlight(text);
        let hide = |cursor| RenderOptions {
            hide_markers: true,
            cursor,
            ..RenderOptions::default()
        };
        assert_eq!(concealed_bullets(text, &spans, hide(None)), [0, 6]);
        assert_eq!(concealed_bullets(text, &spans, hide(Some(1))), [6]);
        assert!(concealed_bullets(text, &spans, RenderOptions::default()).is_empty());

        let job = layout_job(text, &spans, &LIGHT, hide(None));
        assert!(hidden_at(&job, 0), "bullet is transparent");
        let bullet = job.sections.iter().find(|s| s.byte_range.start.0 == 0);
        let size = bullet.map(|s| s.format.font_id.size);
        assert_eq!(
            size,
            Some(Settings::DEFAULT_FONT_SIZE),
            "bullet keeps its width"
        );
        assert!(!hidden_at(&job, text.find("1.").unwrap_or_default()));
    }

    fn blocks_of(text: &str) -> Vec<Block<'_>> {
        blocks(text, &highlight(text))
    }

    #[test]
    fn fenced_code_block_spans_its_fences() {
        let text = "intro\n\n```rust\nfn main() {}\n```\n\nafter";
        let found = blocks_of(text);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].kind, BlockKind::Code);
        assert_eq!(&text[found[0].range.clone()], "```rust\nfn main() {}\n```");
        assert_eq!(found[0].language, Some("rust"));
    }

    #[test]
    fn fence_without_language() {
        assert_eq!(blocks_of("~~~\nx\n~~~")[0].language, None);
        assert_eq!(blocks_of("    indented")[0].language, None);
    }

    #[test]
    fn quote_lines_form_one_block() {
        let text = "> one\n> two\n\nplain";
        let found = blocks_of(text);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].kind, BlockKind::Quote);
        assert_eq!(&text[found[0].range.clone()], "> one\n> two");
    }

    #[test]
    fn plain_text_has_no_blocks() {
        assert!(blocks_of("# Title\n\n**bold** and `code`").is_empty());
    }

    #[test]
    fn content_is_never_hidden() {
        let text = "# Title **bold**";
        let job = hiding(text, None);
        assert!(!hidden_at(&job, text.find("Title").unwrap_or_default()));
        assert!(!hidden_at(&job, text.find("bold").unwrap_or_default()));
    }

    #[test]
    fn sections_cover_the_text_in_order() {
        let text = "a **b** c\n> d";
        let job = job(text);
        let mut end = 0;
        for section in &job.sections {
            assert_eq!(section.byte_range.start.0, end);
            end = section.byte_range.end.0;
        }
        assert_eq!(end, text.len());
    }

    fn heading(level: u8) -> TextFormat {
        let style = Style {
            heading: Some(level),
            ..Style::default()
        };
        text_format(style, &LIGHT, Settings::DEFAULT_FONT_SIZE)
    }

    #[test]
    fn headings_shrink_with_level() {
        for level in 1..6 {
            assert!(heading(level).font_id.size > heading(level + 1).font_id.size);
        }
        assert!(heading(6).font_id.size >= Settings::DEFAULT_FONT_SIZE);
    }

    #[test]
    fn headings_are_semibold() {
        assert_eq!(heading(1).font_id.family, semibold());
        assert_eq!(heading(6).font_id.family, semibold());
    }

    #[test]
    fn heading_lines_are_tall_enough() {
        let h1 = heading(1);
        assert!(
            h1.line_height
                .is_some_and(|height| height >= h1.font_id.size)
        );
    }

    fn styled(style: Style) -> TextFormat {
        text_format(style, &LIGHT, Settings::DEFAULT_FONT_SIZE)
    }

    #[test]
    fn emphasis_is_italic() {
        assert!(
            styled(Style {
                emphasis: true,
                ..Style::default()
            })
            .italics
        );
        assert!(!styled(Style::default()).italics);
    }

    #[test]
    fn strong_is_semibold() {
        let format = styled(Style {
            strong: true,
            ..Style::default()
        });
        assert_eq!(format.font_id.family, semibold());
    }

    #[test]
    fn strong_emphasis_is_semibold_italic() {
        let format = styled(Style {
            strong: true,
            emphasis: true,
            ..Style::default()
        });
        assert_eq!(format.font_id.family, semibold());
        assert!(format.italics);
    }

    #[test]
    fn inline_code_is_monospace_on_a_background() {
        let format = styled(Style {
            inline_code: true,
            ..Style::default()
        });
        assert_eq!(format.font_id.family, FontFamily::Monospace);
        assert_eq!(format.background, LIGHT.code_background);
    }

    #[test]
    fn inline_code_keeps_the_row_height() {
        let plain = styled(Style::default());
        let code = styled(Style {
            inline_code: true,
            ..Style::default()
        });
        assert_eq!(code.line_height, plain.line_height);
    }

    #[test]
    fn links_are_accented_and_underlined() {
        let format = styled(Style {
            link: true,
            ..Style::default()
        });
        assert_eq!(format.color, LIGHT.accent);
        assert!(format.underline.width > 0.0);
    }

    #[test]
    fn strikethrough_crosses_the_text_but_not_its_tildes() {
        let struck = Style {
            strikethrough: true,
            ..Style::default()
        };
        assert!(styled(struck).strikethrough.width > 0.0);
        let tildes = Style {
            marker: true,
            ..struck
        };
        assert_eq!(styled(tildes).strikethrough, Stroke::NONE);
    }

    #[test]
    fn checkboxes_hide_away_from_the_cursor() {
        let text = "- [ ] todo\n- [x] done\n";
        let options = |cursor| RenderOptions {
            hide_markers: true,
            cursor,
            ..RenderOptions::default()
        };
        let spans = highlight(text);
        assert_eq!(
            concealed_checkboxes(&spans, options(None)),
            [
                Checkbox {
                    start: 2,
                    checked: false
                },
                Checkbox {
                    start: 13,
                    checked: true
                },
            ]
        );
        // The cursor on the first task shows its syntax instead.
        assert_eq!(concealed_checkboxes(&spans, options(Some(4))).len(), 1);
        let job = hiding(text, None);
        assert!(hidden_at(&job, 0), "the bullet is hidden");
        assert!(hidden_at(&job, 2), "the box is drawn by the editor");
        assert!(!hidden_at(&job, 6), "the task text shows");
    }

    #[test]
    fn done_tasks_are_muted_and_crossed_out() {
        let format = styled(Style {
            task_done: true,
            ..Style::default()
        });
        assert_eq!(format.color, LIGHT.text_muted);
        assert!(format.strikethrough.width > 0.0);
    }

    #[test]
    fn footnote_labels_are_small_raised_and_accented() {
        let format = styled(Style {
            footnote: true,
            ..Style::default()
        });
        assert_eq!(format.color, LIGHT.accent);
        assert_eq!(format.valign, Align::TOP);
        assert!(format.font_id.size < styled(Style::default()).font_id.size);
        let definition = styled(Style {
            definition: true,
            ..Style::default()
        });
        assert_eq!(definition.color, LIGHT.text_muted);
    }

    /// Table geometry with every character 10 points wide.
    fn geometry(text: &str, cursor: Option<usize>) -> Vec<TableGeometry> {
        let spans = highlight(text);
        let tables = rusty_marko_core::services::tables(text);
        let options = RenderOptions {
            hide_markers: true,
            cursor,
            ..RenderOptions::default()
        };
        let mut measure = |job: LayoutJob| job.text.chars().count() as f32 * 10.0;
        table_geometry(text, &spans, &tables, &LIGHT, options, &mut measure)
    }

    #[test]
    fn table_columns_line_up_by_their_widest_cell() {
        let text = "| a | bb |\n|---|--:|\n| ccc | d |\n\nafter";
        let tables = geometry(text, Some(text.len()));
        assert_eq!(tables.len(), 1);
        let table = &tables[0];
        let padding = Settings::DEFAULT_FONT_SIZE * CELL_PADDING_SCALE;
        // Columns of 30 and 20 points, each with padding on both sides.
        let widths: Vec<f32> = table.edges.windows(2).map(|w| w[1] - w[0]).collect();
        assert_eq!(widths, [30.0 + 2.0 * padding, 20.0 + 2.0 * padding]);
        assert_eq!(table.rows, [0, 21]);
        let leading = |cell: &str| {
            let start = text.find(cell).expect("cell");
            let found = table.leadings.iter().find(|(at, _)| *at == start);
            found.map(|(_, leading)| *leading).expect("leading")
        };
        assert_eq!(leading("a "), padding);
        // Right-aligned: "d" sits 10 points in from the right of its 20-point column.
        let d_x = table.edges[1] + padding + 10.0;
        assert!((leading("d ") - (d_x - (padding + 30.0))).abs() < 0.01);
    }

    #[test]
    fn a_table_shows_its_syntax_while_the_cursor_is_in_it() {
        let text = "| a |\n|---|\n| b |\n";
        assert!(geometry(text, Some(2)).is_empty());
        let job = |cursor| {
            let spans = highlight(text);
            let options = RenderOptions {
                hide_markers: true,
                cursor,
                ..RenderOptions::default()
            };
            let tables = geometry(text, cursor);
            layout_job_with_tables(text, &spans, &LIGHT, options, &tables)
        };
        let delimiter = text.find("|---").expect("delimiter");
        assert!(
            hidden_at(&job(None), delimiter),
            "away from it, the delimiter hides"
        );
        assert!(!hidden_at(&job(Some(2)), delimiter), "inside, it shows");
    }

    #[test]
    fn table_headers_are_bold() {
        let format = styled(Style {
            table_header: true,
            ..Style::default()
        });
        assert_eq!(format.font_id.family, semibold());
    }

    #[test]
    fn alerts_are_readable_with_a_colored_title() {
        let text = "> [!TIP]\n> Do this.\n";
        let blocks = blocks(text, &highlight(text));
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].alert, Some(AlertKind::Tip));
        let title = styled(Style {
            quote: true,
            alert: Some(AlertKind::Tip),
            alert_title: true,
            ..Style::default()
        });
        assert_eq!(title.color, LIGHT.alert(AlertKind::Tip));
        let body = styled(Style {
            quote: true,
            alert: Some(AlertKind::Tip),
            ..Style::default()
        });
        assert_eq!(body.color, LIGHT.text);
    }

    #[test]
    fn front_matter_is_a_muted_yaml_box() {
        let text = "---\ntitle: A\n---\n\nBody\n";
        let blocks = blocks(text, &highlight(text));
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].kind, BlockKind::Code);
        assert_eq!(blocks[0].language, Some("yaml"));
        assert_eq!(&text[blocks[0].range.clone()], "---\ntitle: A\n---");
        let format = styled(Style {
            front_matter: true,
            ..Style::default()
        });
        assert_eq!(format.font_id.family, FontFamily::Monospace);
        assert_eq!(format.color, LIGHT.text_muted);
    }

    #[test]
    fn subscripts_sit_low_and_superscripts_high() {
        let body = styled(Style::default()).font_id.size;
        let sub = styled(Style {
            subscript: true,
            ..Style::default()
        });
        let sup = styled(Style {
            superscript: true,
            ..Style::default()
        });
        assert!(sub.font_id.size < body && sup.font_id.size < body);
        assert_eq!(sub.valign, Align::BOTTOM);
        assert_eq!(sup.valign, Align::TOP);
    }

    #[test]
    fn definitions_are_indented_under_a_bold_term() {
        let text = "Term\n: Meaning\n";
        let job = hiding(text, None);
        let marker = job
            .sections
            .iter()
            .find(|s| s.byte_range.start.0 == 5)
            .expect("the definition's marker");
        assert!(marker.leading_space > 0.0);
        assert!(hidden_at(&job, 5));
        assert_eq!(job.sections[0].format.font_id.family, semibold());
        // With the cursor on the definition, its `:` shows and nothing is indented.
        let editing = hiding(text, Some(6));
        assert!(editing.sections.iter().all(|s| s.leading_space == 0.0));
    }

    #[test]
    fn highlights_have_a_background() {
        let format = styled(Style {
            highlight: true,
            ..Style::default()
        });
        assert_eq!(format.background, LIGHT.highlight);
    }

    #[test]
    fn shortcodes_hide_and_leave_room_for_the_emoji() {
        let text = "Hi :wave: there";
        let options = |cursor| RenderOptions {
            hide_markers: true,
            cursor,
            ..RenderOptions::default()
        };
        let spans = highlight(text);
        assert_eq!(concealed_emoji(text, &spans, options(None)), [(3, "👋")]);
        let job = hiding(text, None);
        assert!(hidden_at(&job, 3));
        let section = job.sections.iter().find(|s| s.byte_range.start.0 == 3);
        assert!(section.is_some_and(|s| s.leading_space > 0.0));
        // The cursor on it shows the shortcode, to edit it.
        assert!(concealed_emoji(text, &spans, options(Some(5))).is_empty());
        assert!(!hidden_at(&hiding(text, Some(5)), 3));
    }

    #[test]
    fn code_bodies_are_between_the_fences() {
        let text = "```rust\nfn a() {}\n```\n\n```\nplain\n```\n\n~~~py\nx = 1";
        let bodies: Vec<_> = code_bodies(text, &highlight(text))
            .into_iter()
            .map(|(language, range)| (language, &text[range]))
            .collect();
        assert_eq!(bodies, [("rust", "fn a() {}\n"), ("py", "x = 1")]);
    }

    #[test]
    fn code_tokens_take_their_colors() {
        let text = "```rust\nfn a\n```\n";
        let red = Color32::from_rgb(200, 0, 0);
        let body = text.find("fn").expect("code");
        let colors = [(body..body + 2, red)];
        let extras = LayoutExtras {
            code_colors: &colors,
            ..LayoutExtras::default()
        };
        let job = layout_job_with(
            text,
            &highlight(text),
            &LIGHT,
            RenderOptions::default(),
            extras,
        );
        assert_eq!(job.text, text, "the text is unchanged");
        let color_at = |at: usize| {
            job.sections
                .iter()
                .find(|s| s.byte_range.start.0 <= at && at < s.byte_range.end.0)
                .map(|s| s.format.color)
        };
        assert_eq!(color_at(body), Some(red));
        assert_eq!(color_at(body + 3), Some(LIGHT.text), "not covered: plain");
    }

    #[test]
    fn code_blocks_are_monospace_without_glyph_background() {
        let format = styled(Style {
            code_block: true,
            ..Style::default()
        });
        assert_eq!(format.font_id.family, FontFamily::Monospace);
        // The editor paints one box behind the whole block instead.
        assert_eq!(format.background, Color32::TRANSPARENT);
        assert_eq!(format.line_height, styled(Style::default()).line_height);
    }

    #[test]
    fn quotes_are_muted() {
        assert_eq!(
            styled(Style {
                quote: true,
                ..Style::default()
            })
            .color,
            LIGHT.text_muted
        );
    }

    #[test]
    fn list_markers_are_accented() {
        let format = styled(Style {
            list_marker: true,
            ..Style::default()
        });
        assert_eq!(format.color, LIGHT.accent);
        assert_eq!(format.font_id.family, semibold());
    }

    #[test]
    fn dashes_being_typed_keep_the_text_a_paragraph() {
        for text in ["Ciao\n-", "Ciao\n---", "Two words\nhere\n--  "] {
            let spans = highlight(text);
            let on_dashes = RenderOptions {
                hide_markers: true,
                cursor: Some(text.trim_end().len()),
                ..RenderOptions::default()
            };
            let heading = setext_in_progress(text, &spans, text.trim_end().len());
            assert_eq!(heading.map(|r| r.start), Some(0), "{text:?}");
            let job = layout_job(text, &spans, &LIGHT, on_dashes);
            let first = &job.sections[0].format;
            assert_eq!(
                first.font_id.size, on_dashes.font_size,
                "{text:?}: not a heading yet"
            );
            let dashes = job.sections.last().expect("dashes");
            assert!(
                dashes.format.font_id.size > 1.0,
                "{text:?}: the dashes show"
            );

            let away = RenderOptions {
                cursor: Some(0),
                ..on_dashes
            };
            let job = layout_job(text, &spans, &LIGHT, away);
            assert!(
                job.sections[0].format.font_id.size > away.font_size,
                "{text:?}: a heading once the cursor leaves"
            );
        }
        assert!(setext_in_progress("# Title\n", &highlight("# Title\n"), 8).is_none());
        assert!(dash_line("- item", 3).is_none(), "first line");
        assert!(dash_line("a\n- item", 4).is_none(), "a list item");
        assert_eq!(dash_line("a\n   ---  ", 6), Some(5..8));
    }

    #[test]
    fn the_empty_line_between_text_and_a_rule_takes_no_room() {
        let text = "Ciao\n\n---\n\nNext\n\n\n---\n";
        let spans = highlight(text);
        // Under `Next` the user opened a line: it shows, the rule's own empty line does not.
        assert_eq!(rule_separators(text, &spans), [5, 17]);
        assert!(rule_separators("Ciao\n---\n\n***\n", &highlight("Ciao\n---\n\n***\n")).len() == 1);
        let options = RenderOptions {
            hide_markers: true,
            cursor: Some(text.len()),
            ..RenderOptions::default()
        };
        let job = layout_job(text, &spans, &LIGHT, options);
        let separator = job
            .sections
            .iter()
            .find(|s| s.byte_range.start.0 == 5)
            .expect("separator");
        assert_eq!(separator.format.font_id.size, HIDDEN_FONT_SIZE);
        let shown = layout_job(text, &spans, &LIGHT, RenderOptions::default());
        let separator = shown
            .sections
            .iter()
            .find(|s| s.byte_range.start.0 <= 5 && 5 < s.byte_range.end.0);
        assert!(
            separator.is_some_and(|s| s.format.font_id.size > 1.0),
            "syntax shown"
        );
    }

    #[test]
    fn dashes_on_the_first_line_open_front_matter() {
        let text = "---\nname: test\n";
        let spans = highlight(text);
        let away = RenderOptions {
            hide_markers: true,
            cursor: Some(text.len()),
            ..RenderOptions::default()
        };
        assert!(concealed_rules(text, &spans, away).is_empty(), "not a line");
        let job = layout_job(text, &spans, &LIGHT, away);
        let dashes = &job.sections[0].format;
        assert_eq!(dashes.color, LIGHT.marker, "the dashes show");
        assert_eq!(dashes.strikethrough, Stroke::NONE);
        // Lower down, the same dashes are a rule.
        let text = "Intro\n\n---\n";
        assert_eq!(concealed_rules(text, &highlight(text), away).len(), 1);
    }

    #[test]
    fn rules_away_from_the_cursor_are_left_to_the_editor() {
        let text = "Intro\n\n---\n\nEnd";
        let spans = highlight(text);
        let rule = text.find("---").expect("rule");
        let away = RenderOptions {
            hide_markers: true,
            cursor: Some(0),
            ..RenderOptions::default()
        };
        assert_eq!(concealed_rules(text, &spans, away), [rule]);
        let next_line = RenderOptions {
            cursor: Some(rule + 4),
            ..away
        };
        assert_eq!(
            concealed_rules(text, &spans, next_line),
            [rule],
            "cursor on the next line"
        );
        let job = layout_job(text, &spans, &LIGHT, away);
        let dashes = job
            .sections
            .iter()
            .find(|s| s.byte_range.start.0 <= rule && rule < s.byte_range.end.0)
            .expect("section");
        assert_eq!(dashes.format.color, Color32::TRANSPARENT);
        assert_eq!(
            dashes.format.font_id.size,
            RenderOptions::default().font_size,
            "keeps its line"
        );

        let on_it = RenderOptions {
            cursor: Some(rule + 1),
            ..away
        };
        assert!(
            concealed_rules(text, &spans, on_it).is_empty(),
            "editable on its line"
        );
    }

    #[test]
    fn thematic_break_is_drawn_as_a_line() {
        let format = styled(Style {
            thematic_break: true,
            ..Style::default()
        });
        assert!(format.strikethrough.width > 0.0);
    }

    #[test]
    fn html_is_muted_monospace() {
        let format = styled(Style {
            html: true,
            ..Style::default()
        });
        assert_eq!(format.font_id.family, FontFamily::Monospace);
        assert_eq!(format.color, LIGHT.text_muted);
    }

    #[test]
    fn markers_are_dimmed_everywhere() {
        for style in [
            Style {
                marker: true,
                ..Style::default()
            },
            Style {
                marker: true,
                heading: Some(1),
                ..Style::default()
            },
            Style {
                marker: true,
                link: true,
                ..Style::default()
            },
            Style {
                marker: true,
                quote: true,
                ..Style::default()
            },
        ] {
            let format = styled(style);
            assert_eq!(format.color, LIGHT.marker, "{style:?}");
            assert_eq!(format.underline, Stroke::NONE, "{style:?}");
        }
    }

    #[test]
    fn heading_markers_keep_the_heading_size() {
        let title = styled(Style {
            heading: Some(1),
            ..Style::default()
        });
        let marker = styled(Style {
            heading: Some(1),
            marker: true,
            ..Style::default()
        });
        assert_eq!(marker.font_id, title.font_id);
    }

    #[test]
    fn plain_text_uses_the_editor_font() {
        let format = text_format(Style::default(), &LIGHT, Settings::DEFAULT_FONT_SIZE);
        assert_eq!(
            format.font_id,
            FontId::proportional(Settings::DEFAULT_FONT_SIZE)
        );
        assert_eq!(format.color, LIGHT.text);
    }

    #[test]
    fn everything_scales_with_the_font_size() {
        let at = |size: f32, style: Style| text_format(style, &LIGHT, size).font_id.size;
        let title = Style {
            heading: Some(1),
            ..Style::default()
        };
        let code = Style {
            inline_code: true,
            ..Style::default()
        };
        assert_eq!(at(20.0, Style::default()), 20.0);
        assert_eq!(at(20.0, title), 2.0 * at(10.0, title));
        assert_eq!(at(20.0, code), 2.0 * at(10.0, code));
    }

    #[test]
    fn line_breaks_take_the_body_size_so_the_next_line_is_not_a_heading() {
        for text in ["# Title\n", "## Title\n\nbody", "```\ncode\n```\n"] {
            let job = job(text);
            for section in &job.sections {
                let range = section.byte_range.start.0..section.byte_range.end.0;
                if text[range].contains('\n') {
                    assert_eq!(
                        section.format.font_id.size,
                        Settings::DEFAULT_FONT_SIZE,
                        "{text:?}"
                    );
                }
            }
            assert_eq!(job.text, text, "text is unchanged");
        }
    }
}
#[cfg(test)]
mod layout_tests {
    use super::*;
    use eframe::egui;
    use rusty_marko_core::services::highlight;

    /// Width taken by the hidden syntax of `text`: the laid-out width minus the visible one.
    fn hidden_width(text: &str, visible: &str) -> f32 {
        let ctx = egui::Context::default();
        let mut width = 0.0;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let options = RenderOptions {
                hide_markers: true,
                ..RenderOptions::default()
            };
            let job = layout_job(text, &highlight(text), &theme::LIGHT, options);
            let plain = layout_job(visible, &highlight(visible), &theme::LIGHT, options);
            let laid = ui.fonts_mut(|fonts| fonts.layout_job(job)).size().x;
            let bare = ui.fonts_mut(|fonts| fonts.layout_job(plain)).size().x;
            width = laid - bare;
        });
        // Nothing renders here: drop the font atlas updates on purpose.
        output.textures_delta.clear();
        width
    }

    #[test]
    fn hidden_syntax_leaves_no_gap() {
        // A long address used to leave a visible gap after the link text.
        assert!(hidden_width("x [link](https://example.com/a/long/path) y", "x link y") < 1.0);
        assert!(hidden_width("x ~~both~~ *it* y", "x both it y") < 1.0);
    }
}
