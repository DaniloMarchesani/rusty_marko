# Markdown support

References: the [CommonMark Spec](https://spec.commonmark.org/) and
[GitHub Flavored Markdown (GFM)](https://github.github.com/gfm/), which extends CommonMark.

## Live rendering principle

1. The document is **always plain Markdown text**. What gets saved is exactly what was typed.
2. After every edit the text is parsed and every element gets a style based on its position.
3. Syntax **markers** (`#`, `**`, `` ` ``, `>`...) are **hidden** as soon as the cursor leaves them,
   also on the line being edited. A marker shows again only while the cursor is inside it or right
   next to it, so it can be edited. View → Show Markdown Syntax shows them all, dimmed.
4. List bullets (`-`, `+`, `*`) become dots; numbers stay as typed.
5. Typing `##Title` inserts the missing space (`## Title`), so the heading forms immediately and the
   file stays valid Markdown.

## Syntax and status

Legend: ⬜ to do · 🟨 in progress · ✅ done

### CommonMark (milestone M1)

| Element | Syntax | Rendering | Status |
|---|---|---|---|
| Headings 1-6 | `# H1` … `###### H6` | Larger bold text, shrinking with level | ✅ |
| Setext headings | text underlined with `===` (H1) or `---` (H2) | Same as headings | ✅ |
| Italic | `*text*` or `_text_` | Italic | ✅ |
| Bold | `**text**` or `__text__` | Bold | ✅ |
| Bold + italic | `***text***` | Both | ✅ |
| Inline code | `` `code` `` | Monospace font, background | ✅ |
| Code block | ```` ``` ```` or `~~~` (optionally with a language) or 4-space indent | Monospace, block background | ✅ |
| Blockquote | `> text` | Muted text, dimmed `>` markers | ✅ |
| Bullet list | `-`, `*` or `+` followed by a space | Accented marker | ✅ |
| Ordered list | `1.` or `1)` | Highlighted number | ✅ |
| Link | `[text](url "title")` | Colored, underlined text, dimmed url | ✅ |
| Autolink | `<https://...>` | Same as a link | ✅ |
| Image | `![alt](path)` | Accented like a link; a preview comes with F09 | ✅ |
| Thematic break | `---`, `***` or `___` on its own line | Dashes drawn as a line | ✅ |
| Escape | `\*` | The character stays literal, the backslash is dimmed | ✅ |
| Inline HTML | `<br>`, `<kbd>`... | Shown as dimmed text | ✅ |

### GFM extensions (milestone M2)

| Element | Syntax | Rendering | Status |
|---|---|---|---|
| Strikethrough | `~~text~~` | Struck-through text | ⬜ |
| Tables | rows with `\|` and a `---` separator row | Aligned columns, bold header | ⬜ |
| Task lists | `- [ ]` / `- [x]` | Clickable checkbox that edits the text | ⬜ |
| Extended autolink | `https://...` without `<>` | Same as a link | ⬜ |
| Footnotes | `[^1]` | Colored superscript | ⬜ |

## Edge cases to test

- `**bold *italic* inside**` (nested emphasis)
- `2 * 3 * 4` must not become italic
- `#title` without a space is **not** a heading
- A `---` line right below a paragraph is a setext H2, not a thematic break
- Text inside a code block gets no other styles
