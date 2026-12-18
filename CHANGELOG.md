# Changelog

All notable changes to Rusty Marko are listed here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html). How releases are made: [docs/releasing.md](docs/releasing.md).

## [Unreleased]

## [0.2.0] - 2026-12-18

### Added

- Settings window (gear button, menu, or `Cmd/Ctrl+,`): font size and cursor width, applied as you move the sliders and kept between sessions.
- Cursor style in the settings: bar `|`, underline `_` or block, blinking like the usual cursor.
- Strikethrough: `~~text~~` is crossed out, with its tildes hidden like the other markers.
- Task lists: `- [ ]` and `- [x]` are drawn as checkboxes; click one to check or uncheck it. Done tasks are muted and crossed out.
- Web addresses (`https://…`, `www.…`) and e-mail addresses written without `<>` are recognized as links.
- `Cmd/Ctrl+click` on a link opens it: web and e-mail addresses in the browser or mail app, `#heading` links jump to that heading, links to other `.md` files open them in the editor.
- Footnotes: `[^1]` shows as a small raised number; `Cmd/Ctrl+click` it to reach the note's text, and on the note's label to go back. Link reference definitions (`[id]: url`) are muted.
- Tables: away from the cursor, columns are lined up (left, center or right, as the `:---:` line says), the header is bold, and a grid is drawn; the pipes and the `---` line are hidden. With the cursor in the table, its Markdown shows for editing.
- GitHub alerts: `> [!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` and `[!CAUTION]` quotes get a colored bar, title and background.
- YAML front matter (a `---` block at the very top of a file) shows as a muted box labelled "yaml", and no longer reads as a rule and a heading.
- Subscript and superscript: `H~2~O` and `x^2^` are drawn small, lowered or raised. A single `~` now means subscript; strikethrough is `~~text~~`.
- Definition lists: a term followed by `: definition` lines shows the term in bold and the definitions indented under it.
- Highlights: `==text==` gets a soft yellow background, like a highlighter.
- Emoji: GitHub shortcodes like `:rocket:` or `:+1:` show as the emoji, in color, using the system's emoji font.
- Code highlighting: fenced code blocks that name their language (`rust`, `py`, `js`…) are colored by syntax, in the light and the dark theme. Every color reads at least 4.5:1 on the code background (WCAG AA).

### Changed

- The document's text is smaller by default (14 points instead of 16); headings, code and the title scale with it.
- Frozen mint is now the main color (cursor, links, checkboxes, active buttons); azure moves to quote bars and the selection.
- The document's name sits small and centered in the window's top strip, and stays there while the text scrolls; it no longer scrolls away as a large title above the text.
- The "Start writing…" hint of an empty document is lighter and in italics, and the cursor lines up with it.

### Fixed

- On the empty line after a heading, the cursor has the size of normal text instead of the heading's.
- The cursor is as tall as the letters, not the whole line, so it no longer looks oversized in body text.
- The underline and block cursors no longer disappear while typing.
- Hidden Markdown syntax no longer leaves a gap: a link with a long address showed extra space after its text.
- A horizontal rule (`---`) is drawn as a line across the text column, instead of three short dashes; on the cursor's line the dashes show so they can be edited.
- Typing `---` under a line of text no longer turns the text into a heading while you type: the text stays a paragraph, and Enter after three or more dashes adds an empty line above them so they become a horizontal rule (as in Typora). Setext headings already in a file stay headings.
- A horizontal rule shows as a line again as soon as the cursor moves to the next line.
- A `---` on the first line opens front matter (as in Typora): while the block is being written it stays three dashes instead of a line across the page, and becomes the gray front matter box once closed.
- Writing on the empty line above a horizontal rule no longer turns your text into a heading and the rule into its hidden underline: an empty line stays between them (as in Typora). Front matter is left as it is.
- The empty line that keeps a horizontal rule apart from the text above it takes no room and the cursor skips it, so the rule sits right under the text; if it is deleted, it comes back when the cursor leaves the dashes, and the text never turns into a heading.
- Enter at the end of the text above a horizontal rule opens one empty line, not two: the rule's own empty line stays hidden.

## [0.1.2] - 2026-12-18

### Added

- An app icon: a `#` in azure and mint, in the Dock, the taskbar, the window and the file manager.

## [0.1.1] - 2026-12-17

First downloadable version.

### Added

- Downloads for macOS (universal `.dmg`), Windows (`.zip`) and Linux (`.tar.gz`) on each GitHub Release,
  with the licenses of everything they contain.
- Licensed under MIT OR Apache-2.0.

### Fixed

- Windows builds no longer open a console window next to the editor.

## [0.1.0] - 2026-12-17

First usable version: a Markdown note editor that renders as you type.

### Added

- Live Markdown rendering while typing: headings, bold, italic, strikethrough, inline code, code blocks,
  quotes, lists and links are styled in place, and the file on disk stays plain Markdown.
- Syntax markers (`#`, `**`, `` ` ``…) disappear as soon as the cursor leaves them; View → Show Markdown
  Syntax shows them all.
- Typing `##Title` inserts the missing space, so the heading forms immediately.
- List bullets drawn as dots, code blocks in a rounded box with their language, quotes with a side bar.
- Open, save and save as, with atomic saves that keep the file's line endings, and a warning before
  unsaved changes are lost.
- Undo and redo.
- File explorer for the document's folder, with subfolders; Open Folder to browse another one.
- Outline panel listing the headings; a click jumps to the section.
- Status box with line, column, word count and reading time.
- Light and dark themes following the system, switched with a short fade.
- Text width options (narrow, normal, wide).
- On macOS the window has no title bar: its top strip moves the window.

### Changed

- Layout with an icon ribbon and floating, rounded side panels.

### Fixed

- The document's text no longer disappears after switching theme.
- Large documents no longer slow down every frame.

[Unreleased]: https://github.com/DaniloMarchesani/rusty_marko/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/DaniloMarchesani/rusty_marko/compare/v0.1.2...v0.2.0
[0.1.2]: https://github.com/DaniloMarchesani/rusty_marko/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/DaniloMarchesani/rusty_marko/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/DaniloMarchesani/rusty_marko/releases/tag/v0.1.0
