//! The structure of GitHub Flavored Markdown tables: rows, cells and column alignment, for
//! the editor to line the columns up.

use std::ops::Range;

use pulldown_cmark::{Alignment, Event, Parser, Tag, TagEnd};

use super::parser;

/// How a column's cells are aligned, from the delimiter row (`:--`, `:-:`, `--:`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ColumnAlign {
    #[default]
    Left,
    Center,
    Right,
}

/// A row of a table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableRow {
    /// The row's line, without its line break.
    pub range: Range<usize>,
    /// Each cell's content, trimmed of the spaces around it (empty for an empty cell).
    pub cells: Vec<Range<usize>>,
}

/// A table, its header row first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    /// From the start of the header row to the end of the last row (line break excluded).
    pub range: Range<usize>,
    pub alignments: Vec<ColumnAlign>,
    pub header: TableRow,
    /// The `|---|:--:|` line, with its line break.
    pub delimiter: Range<usize>,
    pub rows: Vec<TableRow>,
}

/// The tables of `text`, in order.
pub fn tables(text: &str) -> Vec<Table> {
    let mut tables = Vec::new();
    let mut current: Option<Table> = None;
    let mut row: Option<TableRow> = None;
    let source = parser::parsable(text);
    for (event, range) in Parser::new_ext(&source, parser::options()).into_offset_iter() {
        match event {
            Event::Start(Tag::Table(alignments)) => {
                current = Some(Table {
                    range: range.start..trim_line_break(text, range).end,
                    alignments: alignments.into_iter().map(column_align).collect(),
                    header: TableRow::empty(),
                    delimiter: 0..0,
                    rows: Vec::new(),
                });
            }
            Event::Start(Tag::TableHead | Tag::TableRow) => {
                row = Some(TableRow {
                    range: trim_line_break(text, range),
                    cells: Vec::new(),
                });
            }
            Event::Start(Tag::TableCell) => {
                if let Some(row) = &mut row {
                    row.cells.push(trim_spaces(text, range));
                }
            }
            Event::End(TagEnd::TableHead) => {
                if let (Some(table), Some(header)) = (&mut current, row.take()) {
                    let start = line_end(text, header.range.end);
                    table.delimiter = start..line_end(text, start);
                    table.header = header;
                }
            }
            Event::End(TagEnd::TableRow) => {
                if let (Some(table), Some(row)) = (&mut current, row.take()) {
                    table.rows.push(row);
                }
            }
            Event::End(TagEnd::Table) => tables.extend(current.take()),
            _ => {}
        }
    }
    tables
}

impl TableRow {
    fn empty() -> Self {
        Self {
            range: 0..0,
            cells: Vec::new(),
        }
    }
}

fn column_align(alignment: Alignment) -> ColumnAlign {
    match alignment {
        Alignment::Center => ColumnAlign::Center,
        Alignment::Right => ColumnAlign::Right,
        Alignment::None | Alignment::Left => ColumnAlign::Left,
    }
}

/// `range` without a line break at its end.
fn trim_line_break(text: &str, range: Range<usize>) -> Range<usize> {
    let kept = text[range.clone()].trim_end_matches(['\n', '\r']).len();
    range.start..range.start + kept
}

/// `range` without the spaces around its content; an all-space range becomes empty, at its
/// start.
fn trim_spaces(text: &str, range: Range<usize>) -> Range<usize> {
    let source = &text[range.clone()];
    let start = range.start + source.len() - source.trim_start().len();
    let end = (range.start + source.trim_end().len()).max(start);
    start..end
}

/// Just past the line break at or after `from` (the end of the text if there is none).
fn line_end(text: &str, from: usize) -> usize {
    text[from..]
        .find('\n')
        .map_or(text.len(), |newline| from + newline + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str = "| Left | **Mid** | R |\n|:-----|:------:|------:|\n| a    | b      |   |\nlonger cell | x | 42\n\nafter";

    fn cells(text: &str, row: &TableRow) -> Vec<String> {
        row.cells
            .iter()
            .map(|r| text[r.clone()].to_owned())
            .collect()
    }

    #[test]
    fn a_table_has_its_header_delimiter_and_rows() {
        let tables = tables(TABLE);
        assert_eq!(tables.len(), 1);
        let table = &tables[0];
        assert_eq!(
            table.alignments,
            [ColumnAlign::Left, ColumnAlign::Center, ColumnAlign::Right]
        );
        assert_eq!(cells(TABLE, &table.header), ["Left", "**Mid**", "R"]);
        assert_eq!(
            &TABLE[table.delimiter.clone()],
            "|:-----|:------:|------:|\n"
        );
        assert_eq!(table.rows.len(), 2);
        assert_eq!(cells(TABLE, &table.rows[0]), ["a", "b", ""]);
        assert_eq!(cells(TABLE, &table.rows[1]), ["longer cell", "x", "42"]);
        assert_eq!(&TABLE[table.rows[1].range.clone()], "longer cell | x | 42");
        assert!(TABLE[table.range.clone()].ends_with("| 42"));
    }

    #[test]
    fn a_header_alone_is_a_table() {
        let text = "| a | b |\n|---|---|";
        let tables = tables(text);
        assert_eq!(tables.len(), 1);
        assert!(tables[0].rows.is_empty());
        assert_eq!(&text[tables[0].delimiter.clone()], "|---|---|");
    }

    #[test]
    fn pipes_without_a_delimiter_row_are_text() {
        assert!(tables("| a | b |\n| c | d |").is_empty());
    }
}
