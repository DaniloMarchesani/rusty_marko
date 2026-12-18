//! Markdown elements found in a text and the logical styles derived from them.

use std::ops::Range;

/// The kind of a Markdown element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ElementKind {
    /// ATX (`# Title`) or setext (underlined) heading, with its level 1-6.
    Heading(u8),
    /// `*text*` or `_text_`.
    Emphasis,
    /// `**text**` or `__text__`.
    Strong,
    /// `~~text~~` (GitHub Flavored Markdown).
    Strikethrough,
    /// `==highlighted==`.
    Highlight,
    /// A known `:shortcode:`, shown as its emoji.
    Emoji,
    /// `H~2~O`.
    Subscript,
    /// `x^2^`.
    Superscript,
    /// `` `code` ``.
    InlineCode,
    /// Fenced or indented code block.
    CodeBlock,
    /// `> quote`.
    BlockQuote,
    /// A quote that is a GitHub alert (`> [!NOTE]`), over the whole quote.
    Alert(AlertKind),
    /// The `[!NOTE]` that makes a quote an alert.
    AlertTitle,
    /// `[text](url)`, `<url>` and reference links.
    Link,
    /// `![alt](src)`.
    Image,
    /// A footnote's label: the reference `[^1]` in the text, or the `[^1]:` that starts its
    /// definition.
    Footnote,
    /// A link reference definition: `[id]: https://… "title"`.
    Definition,
    /// The term of a definition list (the line before `: definition`).
    DefinitionTerm,
    /// A definition of a term, `: text`, its `:` included.
    DefinitionDetail,
    /// YAML front matter: a block between `---` lines at the very start of the document.
    FrontMatter,
    /// A whole table.
    Table,
    /// A table's header row.
    TableHeader,
    /// A table's `|---|:--:|` line, with its line break.
    TableDelimiter,
    /// `---`, `***` or `___` on its own line.
    ThematicBreak,
    /// Raw HTML, inline or as a block.
    Html,
    /// A list bullet (`-`) or number (`1.`).
    ListMarker,
    /// The `[ ]` or `[x]` of a task list item, and whether it is checked.
    TaskMarker(bool),
    /// The text of a checked task, after its `[x]`, to the end of the line.
    TaskDone,
    /// Syntax characters rather than content: `#`, `**`, backticks, `](url)`, `>`...
    Marker,
}

/// The kind of a GitHub alert, a quote starting with `[!NOTE]`, `[!TIP]`…
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AlertKind {
    Note,
    Tip,
    Important,
    Warning,
    Caution,
}

/// A Markdown element and the byte range it covers in the source, syntax included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    pub range: Range<usize>,
    pub kind: ElementKind,
}

/// Logical style of a piece of text: everything that applies to it at once.
///
/// This says *what* the text is, not how it looks; the UI decides colors and fonts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Style {
    /// Heading level 1-6, if inside a heading.
    pub heading: Option<u8>,
    pub emphasis: bool,
    pub strong: bool,
    pub strikethrough: bool,
    pub highlight: bool,
    pub emoji: bool,
    pub subscript: bool,
    pub superscript: bool,
    pub inline_code: bool,
    pub code_block: bool,
    pub quote: bool,
    /// Inside a GitHub alert of this kind.
    pub alert: Option<AlertKind>,
    pub alert_title: bool,
    pub link: bool,
    pub image: bool,
    pub footnote: bool,
    pub definition: bool,
    pub definition_term: bool,
    pub definition_detail: bool,
    pub front_matter: bool,
    pub table: bool,
    pub table_header: bool,
    pub table_delimiter: bool,
    pub thematic_break: bool,
    pub html: bool,
    /// A list bullet or number.
    pub list_marker: bool,
    /// The `[ ]` (`Some(false)`) or `[x]` (`Some(true)`) of a task.
    pub task: Option<bool>,
    /// The text of a checked task.
    pub task_done: bool,
    /// Markdown syntax (`#`, `**`, `` ` ``, `](url)`...) rather than content.
    pub marker: bool,
}

impl Style {
    /// Adds the effect of being inside an element of `kind`.
    pub(crate) fn apply(&mut self, kind: ElementKind) {
        match kind {
            ElementKind::Heading(level) => self.heading = Some(level),
            ElementKind::Emphasis => self.emphasis = true,
            ElementKind::Strong => self.strong = true,
            ElementKind::Strikethrough => self.strikethrough = true,
            ElementKind::Highlight => self.highlight = true,
            ElementKind::Emoji => self.emoji = true,
            ElementKind::Subscript => self.subscript = true,
            ElementKind::Superscript => self.superscript = true,
            ElementKind::InlineCode => self.inline_code = true,
            ElementKind::CodeBlock => self.code_block = true,
            ElementKind::BlockQuote => self.quote = true,
            ElementKind::Alert(kind) => self.alert = Some(kind),
            ElementKind::AlertTitle => self.alert_title = true,
            ElementKind::Link => self.link = true,
            ElementKind::Image => self.image = true,
            ElementKind::Footnote => self.footnote = true,
            ElementKind::Definition => self.definition = true,
            ElementKind::DefinitionTerm => self.definition_term = true,
            ElementKind::DefinitionDetail => self.definition_detail = true,
            ElementKind::FrontMatter => self.front_matter = true,
            ElementKind::Table => self.table = true,
            ElementKind::TableHeader => self.table_header = true,
            ElementKind::TableDelimiter => self.table_delimiter = true,
            ElementKind::ThematicBreak => self.thematic_break = true,
            ElementKind::Html => self.html = true,
            ElementKind::ListMarker => self.list_marker = true,
            ElementKind::TaskMarker(checked) => self.task = Some(checked),
            ElementKind::TaskDone => self.task_done = true,
            ElementKind::Marker => self.marker = true,
        }
    }
}

/// A byte range of the source with the style that applies to all of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StyledSpan {
    pub range: Range<usize>,
    pub style: Style,
}
