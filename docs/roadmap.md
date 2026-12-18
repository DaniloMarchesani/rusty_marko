# Roadmap

This file tracks all development. Every **milestone** is a version, every **feature** is a branch
`feat/<area>`, every **task** is a sub-branch `<area>/<task>` that merges into its feature.
IDs (`F01`, `01.3`) are for reference only and are not part of branch names.
Finished features merge into `develop`. Details in [git-workflow.md](git-workflow.md).

**Status legend:** ⬜ to do · 🟨 in progress · ✅ done · ⏸️ paused · ❌ cancelled

## How to update this file

1. When a feature starts: set 🟨 in the milestone table and in the feature section.
2. When a task is merged into its feature: tick its checkbox `- [x]` and add a row to the [development log](#development-log).
3. When the feature is merged into `develop`: set ✅ and add a row to the development log.
4. New ideas go into the [Backlog](#backlog) until they are assigned to a milestone.

---

## Overview

| Milestone | Version | Goal | Status |
|---|---|---|---|
| M0 | `v0.0.1` | Foundations: project, documentation, empty window | ✅ |
| M1 | `v0.1.0` | MVP: type, see Markdown rendered live, open and save files | ✅ released 2026-12-17 |
| M2 | `v0.2.0` | GFM, Markdown extras, code highlighting, settings | 🟨 |
| M3 | `v0.3.0` | Writing tools: search, outline, images, export | ⬜ |
| M4 | `v1.0.0` | Polish, performance, installers | ⬜ |

---

## Where we are

*Last updated: 2026-12-18 (frozen mint, centered name). Read this first when starting a new session; update it at the end of each one.*

### Released

- **`v0.1.0`** (M1 · MVP), **`v0.1.1`** (first downloads) and **`v0.1.2`** (app icon) are on `main`,
  tagged; `develop` contains `main`.
- [GitHub Release v0.1.2](https://github.com/DaniloMarchesani/rusty_marko/releases/tag/v0.1.2): macOS
  universal `.dmg`, Windows `.zip`, Linux `.tar.gz`, built by `release.yml`. Checked after download: the
  `.app` holds `AppIcon.icns`, the `.exe` embeds all 7 icon sizes, the Linux archive has the PNG. The
  Windows and Linux builds were never run on a real machine.

### In progress

Nothing: the last features are done on `develop`, not released yet.

- **F08 · Settings** (first round): Settings window with font size (14 px by default), cursor style
  (bar, underline, block) and cursor width, saved in `settings.toml`. Later rounds: 08.5 (theme, text
  width, font) and 08.6 (recent files).
- **F06 · GFM extensions**: strikethrough, task lists with clickable checkboxes, bare links, links
  opened with `Cmd/Ctrl+click` (web, `#heading`, other `.md` files), footnotes, reference definitions,
  aligned tables, GitHub alerts, YAML front matter.
- **F26 · Markdown extras**: subscript and superscript, definition lists, `==highlight==`, emoji
  shortcodes in color.
- **F07 · Code highlighting**: fenced blocks that name their language are colored by `syntect`, in both
  themes, every color at least 4.5:1 on the code background. With F07 every M2 feature is done.

### Next steps, in order

1. **Release `v0.2.0`** with settings, GFM, extras and highlighting: `release/0.2.0`, dry run, PR or
   merge to `main`, tag (see `docs/releasing.md`).
2. **Choose an easier install method** for unsigned builds (decision pending, F15). Proposed first:
   install scripts (`curl … | sh` for macOS/Linux, `irm … | iex` for Windows, task 15.1), which avoid the
   Gatekeeper and SmartScreen warnings because the files are not downloaded by a browser.
3. Optional: a social preview image (1280×640, icon and name) for the repository, uploaded by the owner in
   GitHub → Settings → General → Social preview.

### Decisions taken

- License: MIT OR Apache-2.0. Platforms: macOS, Windows, Linux.
- No code signing for now: the Apple Developer Program costs 99 $/year and Windows certificates more; to
  reconsider when the app is meant for people other than the owner (F15).
- App icon: the "hash" concept (azure and mint `#` on a dark rounded square). Concepts compared on a
  private design canvas.
- Local git hooks (`.githooks/`, turned on with `./scripts/install-hooks.sh`): fmt before each commit,
  the CI checks before each push. Turned on in the owner's clone.
- Main color: frozen mint (`#0F7B5C` light, `#8EE6CB` dark, at least 4.5:1); azure is decorative
  (quote bars, selection) and stays in the icon and NOTE alerts. The document's name is small and
  centered in the top strip, instead of a large title above the text.
- After a release, `main` is merged back into `develop` (not the release branch), so GitHub does not show
  `develop` behind `main`.

### Known caveats

- `gh` is not installed locally: GitHub is checked through its public pages, and the unauthenticated API
  allows only 60 requests per hour.
- GitHub's macOS runners are sometimes busy: a release job can wait or be cancelled ("not acquired by
  Runner").
- `qlmanage` hangs when asked for an app's thumbnail: to see an app's Finder icon, render it with
  `NSWorkspace.icon(forFile:)` in a Swift script instead.
- Tables wider than the text column wrap their rows and lose their alignment: a horizontal scroll or
  narrower cells would be needed.
- To look at how any Markdown renders without opening a window:
  `MARKDOWN_FILE=file.md SCREENSHOT_DIR=dir cargo test -p rusty-marko-desktop markdown_file -- --ignored`
  (`MARKDOWN_UP=n` moves the cursor up n lines first).
- Emoji come from the system's emoji font (Apple Color Emoji, Segoe UI Emoji, Noto Color Emoji on most
  Linux desktops): without one they show as boxes. A few symbols (❤, ⚠) are found first in a text font
  and drawn in one color. Only checked on macOS.

---

## M0 — Foundations (`v0.0.1`)

### F00 · Project setup — ✅
Branch: `feat/setup`

- [x] **00.1** `setup/docs` — `docs/` folder with rules, structure, stack and roadmap
- [x] **00.2** `setup/deps` — Add `eframe` and `pulldown-cmark` to `Cargo.toml`
- [x] **00.3** `setup/skeleton` — `lib.rs`, minimal `main.rs`, top-level modules as in [project-structure.md](project-structure.md)
- ✅ **00.4** `setup/ci` — GitHub Actions: `fmt`, `clippy`, `test`. *Done in F24 (`dist/ci`) once the repository was on GitHub.*
- [x] **00.5** `setup/docs-english` — Translate all documentation to English

**Done when:** `cargo run` opens an empty window titled "Rusty Marko". (CI moved out of scope until the repository is on GitHub.)

---

## M1 — MVP (`v0.1.0`)

Suggested order: F01 → F02 → F03 → F04 → F05. F03 has no UI dependency and can be developed in parallel
with F01/F02.

### F01 · App shell — ✅
Branch: `feat/shell`

- [x] **01.1** `shell/window` — Default and minimum window size, title showing the file name (`Untitled` for a new document)
- [x] **01.2** `shell/layout` — Top menu bar (File, Edit, View — items can be disabled placeholders), central area, bottom status bar
- [x] **01.3** `shell/theme` — Light and dark theme following the system setting, base fonts and sizes in `ui/theme.rs`

**Done when:** the window has a menu bar, an empty central area and a status bar, and switches between light
and dark theme.

### F02 · Text editor — ✅
Branch: `feat/editor`

- [x] **02.1** `editor/buffer` — `editor::Buffer` holding the text and a "modified" flag, with unit tests
- [x] **02.2** `editor/view` — Full-page multiline `TextEdit` with scrolling, bound to the buffer, focused on start
- [x] **02.3** `editor/undo` — Undo and redo (`Cmd/Ctrl+Z`, `Cmd/Ctrl+Shift+Z`), also available from the Edit menu
- [x] **02.4** `editor/status` — Line, column and word count in the status bar

**Done when:** you can type plain text in a full-page editor, undo/redo works and the status bar shows
cursor position and word count.

### F03 · Markdown parser — ✅
Branch: `feat/parser`

- [x] **03.1** `parser/core` — `markdown::parse(&str)` using `pulldown-cmark` with source offsets
- [x] **03.2** `parser/spans` — `StyledSpan { range, style }` type with logical styles (H1-H6, emphasis, strong, code, marker...)
- [x] **03.3** `parser/markers` — Locate syntax markers (`#`, `**`, `` ` ``) so they can be dimmed
- [x] **03.4** `parser/tests` — Tests for every element and edge case in [markdown-support.md](markdown-support.md)
- [x] **03.5** `parser/cache` — Re-parse only when the text changes

**Done when:** `parse` returns correct spans for all M1 elements, covered by tests, with no dependency on egui.

### F04 · Live rendering — ✅
Branch: `feat/render`

- [x] **04.1** `render/layouter` — egui layouter that turns `StyledSpan`s into a `LayoutJob`
- [x] **04.2** `render/headings` — Headings H1-H6 with different sizes
- [x] **04.3** `render/inline` — Italic, bold, inline code, links
- [x] **04.4** `render/blocks` — Code blocks, blockquotes, lists, thematic breaks
- [x] **04.5** `render/dim-markers` — Dimmed syntax markers
- [x] **04.6** `render/hide-markers` — *(experimental)* Markers hidden except on the cursor line

**Done when:** typing `## Hello` instantly shows a large heading with a dimmed `##`, and all M1 elements in
[markdown-support.md](markdown-support.md) are marked ✅.

### F05 · File management — ✅
Branch: `feat/files`

- [x] **05.1** `files/open-save` — New, Open, Save, Save As (`rfd`)
- [x] **05.2** `files/shortcuts` — `Cmd/Ctrl+N`, `O`, `S`, `Shift+S`
- [x] **05.3** `files/unsaved-guard` — Warning when closing or opening another file with unsaved changes
- [x] **05.4** `files/cli-open` — `rusty_marko file.md` opens the file directly
- [x] **05.5** `files/errors` — Read and write errors shown to the user

**Done when:** a `.md` file can be opened, edited and saved without ever losing changes by accident.

### F16 · Workspace layout — ✅
Branch: `feat/workspace`

- [x] **16.1** `workspace/setup` — Root workspace manifest with shared dependency versions, `rustfmt.toml`, `README.md`; app moved to `crates/desktop`
- [x] **16.2** `workspace/core` — `crates/core`: models and services (buffer, history, Markdown pipeline, stats) with no UI or OS dependency
- [x] **16.3** `workspace/storage` — `crates/storage`: reading and writing files; typed errors in `core::error` with `thiserror`
- [x] **16.4** `workspace/desktop` — `crates/desktop` organized into `state/`, `views/` and `platform/`
- [x] **16.5** `workspace/docs` — Documentation updated for the workspace

**Done when:** the three crates build and test independently, `core` depends on no UI or OS crate, and the app
behaves exactly as before.

### F17 · Modern UI — ✅
Branch: `feat/ui`

- [x] **17.1** `ui/snapshots` — Off-screen screenshots of the app (`egui_kittest`) to review the UI without opening a window
- [x] **17.2** `ui/syntax` — Markdown syntax hidden by default except on the cursor line (Typora-style); "Show Markdown Syntax" toggle
- [x] **17.3** `ui/layout` — Comfortable text column: breathing room under the toolbar, width that scales with the window
- [x] **17.4** `ui/icons` — Phosphor icon font
- [x] **17.5** `ui/toolbar` — Native-looking window: unified title bar on macOS, toolbar with icon buttons, menus behind an icon
- [x] **17.6** `ui/status-bar` — Cleaner status bar with icons
- [x] **17.7** `ui/docs` — Docs for the new UI files and the screenshot workflow

**Done when:** the app looks like a modern native editor in light and dark mode, and headings, bold and links show no
syntax unless the cursor is on their line.

### F18 · Workspace look — ✅
Branch: `feat/look` — a layout in the spirit of Obsidian-style note apps (own colors, icons and naming)

- [x] **18.1** `look/palette` — Neutral grays with a violet accent; separate side-panel color
- [x] **18.2** `look/shell` — Window layout: icon ribbon and file sidebar on the left, view header with breadcrumb, large inline title; replaces the toolbar
- [x] **18.3** `look/explorer` — File explorer of the current folder (folders collapsible), Open Folder, click to open
- [x] **18.4** `look/outline` — Right panel listing the document's headings; click to jump
- [x] **18.5** `look/bullets` — List markers drawn as bullets away from the cursor line
- [x] **18.6** `look/status` — Small floating status box at the bottom right
- [x] **18.7** `look/docs` — Documentation for the new layout

**Done when:** the window shows ribbon, explorer, editor and outline like a modern note-taking app, in light and dark.

### F19 · Focused writing — ✅
Branch: `feat/focus`

- [x] **19.1** `focus/sidebar-only` — No header bar: only the sidebar; syntax, outline and menu buttons move to the ribbon; outline off by default; "Edited" in the status box
- [x] **19.2** `focus/reveal` — Syntax disappears as soon as the cursor leaves it, also on the line being edited (Typora-style)
- [x] **19.3** `focus/heading-space` — Typing `##title` inserts the space after the `#`s, so the heading forms immediately
- [x] **19.4** `focus/docs` — Documentation

**Done when:** typing `##Title` immediately shows a level-2 heading with no `#` visible, and the window has no top bar.

### F20 · Our palette — ✅
Branch: `feat/palette`

- [x] **20.1** `palette/colors` — Neutral grays as before; frozen azure replaces the violet accent, frozen mint for quote bars and text selection

**Done when:** no violet is left, and both themes pass the contrast tests.

### F21 · Prototype polish — ✅
Branch: `feat/polish`

- [x] **21.1** `polish/chrome` — Square icon buttons with the glyph centered on its visible shape; on macOS, the top strip takes the page color when the sidebar is hidden, so the window buttons sit on one surface

**Done when:** every icon button has equal space on all sides, and the macOS window buttons never straddle two colors.

### F22 · Floating panels — ✅
Branch: `feat/float`

- [x] **22.1** `float/panels` — Sidebar, outline and status box become rounded cards with a soft shadow, floating on the page color below an empty top strip

**Done when:** the side panels look like cards floating above the page, in both themes.

### F23 · Smooth theme switch — ✅
Branch: `feat/theme-switch`

- [x] **23.1** `theme-switch/fast` — Cache the laid-out text and its decorations, locate positions in one pass, optimize dependencies in dev builds, fade between themes

**Done when:** switching theme on a large document is smooth, with a short fade, also with `cargo run`.

### F24 · Downloadable builds — ✅
Branch: `feat/dist` — released as `v0.1.1`

- [x] **24.1** `dist/license` — MIT OR Apache-2.0 license, font and icon notices, third-party licenses generated with `cargo about`
- [x] **24.2** `dist/macos` — Script that builds `Rusty Marko.app` (universal when both Mac targets are installed) and a `.dmg`
- [x] **24.3** `dist/ci` — GitHub Actions: checks on every push and pull request; on a `v*` tag, builds macOS, Windows and Linux and publishes a GitHub Release with the changelog notes
- [x] **24.4** `dist/docs` — How to download and open the app, how releases are built

**Done when:** pushing a `v*` tag publishes a GitHub Release with downloads for macOS, Windows and Linux.

### F25 · App icon — ✅
Branch: `feat/icon` — the "hash" concept: a `#` in the app's azure and mint on a dark rounded square

- [x] **25.1** `icon/assets` — Master SVG and a generator for the macOS `.icns`, Windows `.ico` and PNG files
- [x] **25.2** `icon/platforms` — Icon in the macOS `.app`, embedded in the Windows `.exe`, on the window, in the Linux package

**Done when:** the Dock, the taskbar and the window show the Rusty Marko icon instead of a generic one.

---

## M2 — GFM and customization (`v0.2.0`)

### F06 · GFM extensions — ✅
Branch: `feat/gfm`

Found missing by rendering a document with every GitHub Flavored Markdown feature (2026-12-18).

- [x] **06.1** `gfm/strikethrough` — `~~text~~` crossed out, the tildes hidden like other markers
- [x] **06.2** `gfm/task-lists` — `- [ ]` and `- [x]` drawn as checkboxes, toggled with a click
- [x] **06.3** `gfm/autolinks` — Bare `https://…`, `www.…` and e-mail addresses recognized as links
- [x] **06.4** `gfm/open-links` — `Cmd/Ctrl+click` opens a link: web addresses in the browser, `#heading`
  anchors scroll to the heading, relative `.md` paths open in the editor
- [x] **06.5** `gfm/references` — Reference definitions (`[id]: url`) and footnotes (`[^1]`) styled as
  syntax; `Cmd/Ctrl+click` on a footnote jumps to its text
- [x] **06.6** `gfm/tables` — Aligned tables: columns lined up, pipes and the separator row hidden away
  from the cursor, header in bold, grid lines drawn by the editor
- [x] **06.7** `gfm/alerts` — GitHub alerts (`> [!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`,
  `[!CAUTION]`) as colored quotes with a title
- [x] **06.8** `gfm/front-matter` — YAML front matter (`---` block at the top) shown as muted metadata

Not GitHub Flavored Markdown, planned in F26: `==highlight==`, `H~2~O` and `x^2^`, `:emoji:`
shortcodes, definition lists. Images are F09, math formulas are in the Backlog.

### F07 · Code highlighting — ✅
Branch: `feat/highlight`

- [x] **07.1** `highlight/syntect` — Integrate `syntect` in code blocks that declare a language
- [x] **07.2** `highlight/themes` — Highlighting theme consistent with the light or dark theme

### F08 · Settings — 🟨
Branch: `feat/settings` — first round: the editor's font size (14 px by default) and cursor width

- [x] **08.1** `settings/model` — `Settings` in core (font size, cursor width, limits, defaults); the editor and the cursor follow them; body text 14 px by default
- [x] **08.2** `settings/config-file` — `settings.toml` in the user's config folder, read at startup and written when a setting changes
- [x] **08.3** `settings/window` — Settings window (ribbon button, menu, `Cmd/Ctrl+,`) with live sliders and "Reset to defaults"
- [x] **08.4** `settings/docs` — Documentation
- [x] **08.7** `settings/cursor-style` — Cursor shape in the settings: bar `|`, underline `_` or block, drawn by the editor with the usual blinking
- ⏸️ **08.5** `settings/more` — Later: theme, text width and the editor font in the settings window
- ⏸️ **08.6** `settings/recent-files` — Later: recent files list and reopening the last file

**Done when:** the font size and cursor width chosen in the settings window apply at once and are still there after a restart.

### F26 · Markdown extras — ✅
Branch: `feat/extras` — syntax beyond GitHub Flavored Markdown, common in other editors (Obsidian,
Typora, Pandoc). Files using it still open anywhere; other apps show the syntax as plain text.

- [x] **26.1** `extras/sub-superscript` — `H~2~O` and `x^2^`, small and lowered or raised (`~~text~~`
  stays strikethrough; a single `~` now means subscript)
- [x] **26.2** `extras/definition-lists` — `Term` then `: definition`: term in bold, definition indented
- [x] **26.3** `extras/highlight` — `==text==` on a colored background
- [x] **26.4** `extras/emoji` — `:smile:` shortcodes shown as the emoji (egui draws emoji in one color)

**Done when:** each of these renders live like the rest of the syntax, its markers hidden away from the
cursor.

---

## M3 — Writing tools (`v0.3.0`)

### F09 · Images — ⬜
Branch: `feat/images` — preview of local and remote images below the `![]()` line

### F10 · Find and replace — ⬜
Branch: `feat/search` — `Cmd/Ctrl+F`, `Cmd/Ctrl+H`, case sensitivity, highlighted matches

### F11 · Outline — ✅
Done earlier as **18.4** `look/outline`: side panel listing headings, click to jump to a section

### F12 · Export — ⬜
Branch: `feat/export` — export to HTML (and later PDF)

### F13 · Formatting shortcuts — ⬜
Branch: `feat/shortcuts` — `Cmd/Ctrl+B` bold, `Cmd/Ctrl+I` italic, `Cmd/Ctrl+1..6` headings, automatic list continuation on Enter

---

## M4 — Version 1.0 (`v1.0.0`)

### F14 · Performance and robustness — ⬜
Branch: `feat/perf` — large files (`ropey`), incremental parsing, reload when the file changes outside the app (`notify`), autosave

### F15 · Distribution — ⬜
Branch: `feat/packaging`. Already done: downloads on GitHub Releases (F24), app icon (F25).

- [ ] **15.1** `packaging/install-scripts` — One-line install scripts for macOS/Linux and Windows that fetch the latest release (no browser download, so no unsigned-app warning)
- [ ] **15.2** `packaging/checksums` — SHA-256 checksums published with every release
- [ ] **15.3** `packaging/homebrew` — Homebrew tap (`brew install danilomarchesani/tap/rusty-marko`)
- [ ] **15.4** `packaging/scoop` — Scoop bucket for Windows (later maybe winget)
- [ ] **15.5** `packaging/file-association` — Open `.md` files from Finder / Explorer (needs handling macOS open-file events, which egui does not do)
- [ ] **15.6** `packaging/linux` — `.desktop` file and an `.AppImage` or `.deb`
- [ ] **15.7** `packaging/macos-signing` — Developer ID signature and notarization in `release.yml` (needs the Apple Developer Program, 99 $/year)
- [ ] **15.8** `packaging/windows-signing` — Code signing for Windows, so SmartScreen and Smart App Control accept the app

---

## Backlog

Ideas not yet planned:

- Tabs for multiple open files
- Focus mode (only the current paragraph highlighted)
- Math formulas (LaTeX)
- Mermaid diagrams
- Spell checking
- Pure source mode (Markdown without styles)

---

## Development log

One row per merged task or feature, and per release.

| Date | Branch | Description |
|---|---|---|
| 2026-12-17 | `task/00.1-docs` | Created the project documentation in `docs/` |
| 2026-12-17 | `task/00.2-dependencies` | Added `eframe` and `pulldown-cmark` |
| 2026-12-17 | `task/00.5-docs-english` | Translated all documentation to English |
| 2026-12-17 | `task/00.3-module-skeleton` | Library/binary split, top-level modules, empty eframe window |
| 2026-12-17 | `feature/00-project-setup` | F00 merged into `develop` (CI postponed) |
| 2026-12-17 | `task/01.1-window` | Default (900×650) and minimum (400×300) window size, title with file name |
| 2026-12-17 | `task/01.2-layout` | Menu bar (File, Edit, View) with placeholder items and working Quit, status bar with document name |
| 2026-12-17 | `feat/shell` | New branch naming: `feat/<area>` for features, `<area>/<task>` for tasks |
| 2026-12-17 | `shell/theme` | Light/dark themes following the system, View → Theme menu, Inter + JetBrains Mono fonts, WCAG contrast tests |
| 2026-12-17 | `feat/shell` | F01 merged into `develop`: window, menu bar, status bar, themes |
| 2026-12-17 | `editor/buffer` | `editor::Buffer`: document text with modified tracking against the last saved version |
| 2026-12-17 | `editor/view` | Centered writing column (max 760 px) with scrolling and placeholder, focused on start; `●` in the title for unsaved changes |
| 2026-12-17 | `editor/undo` | Own undo/redo history (snapshots grouped by 1 s pauses, 200 steps), shortcuts and Edit menu, cursor restored |
| 2026-12-17 | `editor/status` | Line, column and word count in the status bar, recomputed only on change |
| 2026-12-17 | `feat/editor` | F02 merged into `develop`: buffer, editor view, undo/redo, status info |
| 2026-12-17 | `parser/core` | `markdown::parse` returns elements (headings, emphasis, code, quotes, links, images, rules, HTML) with byte ranges |
| 2026-12-17 | `parser/spans` | `Style` and `styled_spans`: nested elements flattened into consecutive, non-overlapping spans |
| 2026-12-17 | `parser/markers` | Syntax markers (heading #, emphasis delimiters, backticks, fences, quote >, link brackets/URL, escapes) and list markers |
| 2026-12-17 | `parser/tests` | 25 integration tests in `tests/markdown.rs` covering every M1 element and edge case; `markdown::highlight` helper |
| 2026-12-17 | `parser/cache` | `HighlightCache` re-parses only when the text changes |
| 2026-12-17 | `feat/parser` | F03 merged into `develop`: parser, styled spans, markers, tests, cache |
| 2026-12-17 | `render/layouter` | egui layouter turns cached styled spans into a `LayoutJob` (1.5 line spacing) |
| 2026-12-17 | `render/headings` | Headings H1-H6 rendered larger (2x down to 1x) in Inter SemiBold |
| 2026-12-17 | `render/inline` | Italic, bold (SemiBold), inline code (JetBrains Mono on a rounded background), accented underlined links |
| 2026-12-17 | `render/blocks` | Code blocks (monospace on background), muted quotes, accented list markers, thematic break drawn as a line, muted HTML |
| 2026-12-17 | `render/dim-markers` | Syntax markers dimmed with a dedicated palette color; all M1 elements marked done in markdown-support.md |
| 2026-12-17 | `render/hide-markers` | Experimental View > Hide Markdown Syntax: inline markers hidden except on the cursor line; quote, list and fence markers always shown |
| 2026-12-17 | `feat/render` | F04 merged into `develop`: live rendering of every M1 element, dimmed or hidden markers |
| 2026-12-17 | `files/open-save` | New, Open, Save, Save As with native dialogs; atomic saves preserving line endings and BOM |
| 2026-12-17 | `files/shortcuts` | Cmd/Ctrl+N, O, S, Shift+S and Q from one ordered shortcut table; Quit routed through the app |
| 2026-12-17 | `files/unsaved-guard` | Native Save / Don't Save / Cancel prompt before New, Open, Quit and window close when there are unsaved changes |
| 2026-12-17 | `files/cli-open` | `rusty_marko file.md` opens the file; a missing file starts a new document saved there; flags like `-psn_…` ignored |
| 2026-12-17 | `files/errors` | Plain-language error messages (missing file, permission, folder, disk full, read-only) shown in native dialogs |
| 2026-12-17 | `feat/files` | F05 merged into `develop`: open/save with atomic writes, shortcuts, unsaved-changes guard, CLI open, clear errors |
| 2026-12-17 | `workspace/setup` | Cargo workspace root (shared versions), `rustfmt.toml`, `README.md`; app moved unchanged to `crates/desktop` |
| 2026-12-17 | `workspace/core` | `crates/core` with `models/` (Buffer, History, Markdown types) and `services/` (parser, markers, spans, highlight, stats); depends only on pulldown-cmark |
| 2026-12-17 | `workspace/storage` | `crates/storage` (`files.rs`: read/write); `core::error::Error` typed with thiserror, user messages tested in core; anyhow removed |
| 2026-12-17 | `workspace/desktop` | `crates/desktop` (binary `rusty_marko`) organized into `state/` (action, document, status), `views/` and `platform/` (cli, dialogs, shortcuts) |
| 2026-12-17 | `workspace/docs` | Docs updated for the workspace: structure, crate dependency rules, typed errors, tech stack |
| 2026-12-17 | `feat/workspace` | F16 merged: Cargo workspace with core, storage and desktop crates |
| 2026-12-17 | `ui/snapshots` | Ignored `screenshots` test renders light, dark and wide PNGs via egui_kittest + wgpu |
| 2026-12-17 | `ui/syntax` | Syntax hidden by default except on the cursor line; View > Show Markdown Syntax brings it back |
| 2026-12-17 | `ui/layout` | Top/bottom padding, View > Text Width (Narrow/Normal/Wide), one rounded box per code block with its language, bar beside quotes; quote and fence markers hidden off the cursor line |
| 2026-12-17 | `ui/icons` | Phosphor icon font installed after Inter; `views::icons` names the icons; menu items show them |
| 2026-12-17 | `ui/toolbar` | Toolbar replaces the menu bar: New/Open/Save, centered document name with "Edited", Undo/Redo, syntax and theme toggles, File/Edit/View behind ⋯; on macOS it is the title bar (traffic lights inside, drag to move, double-click to zoom) |
| 2026-12-17 | `ui/status-bar` | Status bar without the file name (now in the toolbar): Markdown badge, position, words and reading time, each with a small icon |
| 2026-12-17 | `ui/docs` | Project structure lists toolbar, icons, view state and screenshots; guidelines explain how to review the UI |
| 2026-12-17 | `feat/ui` | F17 merged: toolbar, icons, hidden syntax, code boxes and quote bars, text width, restyled status bar |
| 2026-12-17 | `look/palette` | New light/dark palettes (white/#1E1E1E page, gray side panels, violet accent); `sidebar` color with contrast tests |
| 2026-12-17 | `look/shell` | Ribbon + file sidebar (toggle) on the left, view header with folder / file breadcrumb, inline title; macOS window buttons in the top-left header; toolbar removed; window 1200×780 |
| 2026-12-17 | `look/explorer` | `storage::folders::list` (documents only, folders first, hidden/empty skipped, capped); `state::Explorer` re-reads every 2 s and follows opened/saved files; sidebar tree with collapsible folders, Open Folder and New Note |
| 2026-12-17 | `look/outline` | `core::services::outline` (headings without syntax, current section); right Outline panel (default on) with indented headings, current section highlighted, click jumps and scrolls; header toggle; quieter toggled buttons |
| 2026-12-17 | `look/bullets` | Bullets (-, +, *) away from the cursor line keep their width but turn transparent; the editor draws a dot in their place; numbers unchanged |
| 2026-12-17 | `look/status` | Full-width status bar replaced by a small box in the window's bottom-right corner (position, words, reading time) |
| 2026-12-17 | `look/docs` | Project structure lists the new panels, explorer, outline and folder listing; window layout diagram |
| 2026-12-17 | `feat/look` | F18 merged: palette, ribbon, file explorer, header, inline title, outline, bullet dots, status box |
| 2026-12-17 | `focus/sidebar-only` | Header bar removed; ribbon holds sidebar, new/open/save, syntax and outline toggles, theme and the full menu; outline off by default; status box shows Edited |
| 2026-12-17 | `focus/reveal` | Syntax is revealed only where the cursor touches it (inside or at either end of the marker), so it disappears as soon as it is typed, even on the current line; typing screenshot scenario |
| 2026-12-17 | `focus/heading-space` | Typing the first character after 1–6 #s at a line start inserts the missing space, so the heading forms at once; single typed characters only, not pastes |
| 2026-12-17 | `focus/docs` | Project structure without the header; syntax-hiding and heading auto-space rules in markdown-support |
| 2026-12-17 | `feat/focus` | F19 merged: no header bar, syntax hidden as soon as the cursor leaves it, space inserted after # while typing |
| 2026-12-17 | `palette/colors` | Grays unchanged; accent is frozen azure (#1C72AE light, #6CC4F2 dark); new accent_soft frozen mint (#5CCB9F / #7FE0BE) for quote bars and text selection |
| 2026-12-17 | `feat/palette` | F20 merged: azure accent and mint details on the neutral grays |
| 2026-12-17 | `polish/chrome` | Hand-drawn 30×30 icon buttons centered on the glyph's mesh bounds, with accessibility labels; ⋯ menu uses the same button; page-colored top strip on macOS without the sidebar |
| 2026-12-17 | `feat/polish` | F21 merged: even icon buttons, clean title strip on macOS |
| 2026-12-17 | `float/panels` | chrome::floating_card (radius 12, shadow, border, gaps); ribbon on the page color; one title-bar strip for the whole window; status box as a rounded card, left of the outline when shown; outline screenshot |
| 2026-12-17 | `feat/float` | F22 merged: rounded, shadowed cards for sidebar, outline and status box |
| 2026-12-17 | `theme-switch/fast` | ~250 KB doc, release: idle frame 39→~10 ms, theme switch 55→~30 ms; debug: switch 640→~44 ms. EditorCache (galley + decorations), single-pass Locator, dev opt-level 2 for deps, 0.22 s fade; perf test |
| 2026-12-17 | `feat/theme-switch` | F23 merged: cached layout and decorations, fade between themes |
| 2026-12-17 | `fix/theme-content` | Text stayed invisible after a theme switch: the editor no longer keeps galleys across frames (egui rebuilds its font atlas) |
| 2026-12-17 | `release/0.1.0` | **v0.1.0 released** (M1 · MVP): CHANGELOG.md, release procedure in releasing.md, git-cliff config |
| 2026-12-17 | `dist/license` | LICENSE-MIT, LICENSE-APACHE, license metadata in every crate, Phosphor notice, about.toml/about.hbs (permissive licenses only, no dev/build deps, 4 targets) |
| 2026-12-17 | `dist/macos` | scripts/package-macos.sh: release build per installed Mac target (lipo when both), .app with Info.plist, licenses in Resources, ad-hoc signature, UDZO .dmg with Applications link; tried locally: app launches, dmg mounts (7.4 MB, arm64) |
| 2026-12-17 | `dist/ci` | ci.yml (fmt, clippy, test on ubuntu-22.04); release.yml: licenses once, macOS universal .dmg, Windows .zip, Linux .tar.gz; dry run on release/* branches, GitHub Release on v* tags with notes from CHANGELOG; no console window on Windows release builds |
| 2026-12-17 | `dist/docs` | README Download section (unsigned-build warnings), releasing.md: dry run on release/* push, publish on tag, package table; project structure and roadmap (setup/ci done), CHANGELOG Unreleased |
| 2026-12-17 | `feat/dist` | F24 merged: license, macOS .app/.dmg script, CI and release workflows (untested until pushed) |
| 2026-12-17 | `release/0.1.1` | **v0.1.1**: first downloadable release (macOS, Windows, Linux) built by GitHub Actions |
| 2026-12-17 | `fix/readme-install` | README: first-launch steps for unsigned builds (macOS Open Anyway / `xattr`, Windows Run anyway / Unblock, Smart App Control) |
| 2026-12-17 | `icon/assets` | assets/icon: master SVG, AppIcon.icns, rusty-marko.ico, 512 px PNGs (full and macOS grid); scripts/make-icons.sh regenerates them with Swift + iconutil |
| 2026-12-17 | `icon/platforms` | Icon in the .app (CFBundleIconFile), embedded in the Windows .exe by build.rs (winresource), window icon from the PNG, icon in the Linux archive |
| 2026-12-17 | `feat/icon` | F25 merged: the hash icon on macOS (checked in Finder), Windows (.exe resource, built by CI only) and the window |
| 2026-12-17 | `fix/roadmap-status` | "Where we are" section (released, unreleased, next steps, decisions, caveats); F11 marked done by 18.4; F15 split into tasks |
| 2026-12-17 | `fix/readme-icon` | App icon at the top of the README |
| 2026-12-18 | `release/0.1.2` | **v0.1.2**: app icon on every platform, clearer first-launch steps |
| 2026-12-18 | `fix/roadmap-status-0.1.2` | "Where we are" updated after v0.1.2: released, verified downloads, next steps |
| 2026-12-17 | `settings/model` | core::models::Settings (font size 10–28, default 14; cursor width 1–6, default 2; clamped; serde with defaults); RenderOptions.font_size scales text, headings, code, title and bullets; cursor width via theme::set_cursor_width |
| 2026-12-17 | `settings/config-file` | storage::settings: default_path per OS (own code, no MPL dependency), load (missing → defaults, clamped, InvalidSettings error), save (folder created, atomic, commented header); app loads at startup and saves when a change is done |
| 2026-12-17 | `settings/window` | views::settings window (gear in the ribbon, ⋯ menu item, Cmd/Ctrl+,; Escape or × closes): font size and cursor width sliders labelled for screen readers, live sample, Reset to Defaults; settings and settings-dark screenshots |
| 2026-12-17 | `settings/docs` | Tech stack (serde + toml done, directories dropped for its MPL dependency), project structure (three settings.rs), roadmap status |
| 2026-12-18 | `feat/settings` | F08 first round merged: Settings window, font size 14 px by default, cursor width, settings.toml; 08.5 and 08.6 parked for later |
| 2026-12-18 | `fix/cursor-after-heading` | Line breaks are laid out in the body format, so the empty line after a heading (or a hidden fence) gets a body-sized cursor; tested on egui's real layout |
| 2026-12-17 | `settings/cursor-style` | CursorStyle (bar, underline, block) in Settings and settings.toml; views::cursor places the cursor on the text's height and paints underline/block over egui's hidden bar, blinking like egui; picker and shaped sample in the window (width disabled for block); editor refocused when settings close; tests never touch the real settings file; cursor screenshots |
| 2026-12-18 | `feat/settings` | Cursor style merged into `develop` |
| 2026-12-18 | `fix/cursor-while-typing` | Underline/block cursor was clipped to the text area while typing (painted with the scroll area's clip now); the bar is drawn by the editor too, on the letters' height; empty-document fallback; ignored GPU regression test checks the cursor after every typed character |
| 2026-12-18 | `gfm/strikethrough` | Strikethrough parsed with `ENABLE_STRIKETHROUGH`, tildes as markers, crossed out in the text color |
| 2026-12-18 | `fix/hidden-marker-gap` | Hidden syntax drawn at 0.05 pt instead of 1 pt: each hidden character still took half a point, so long link addresses left a gap |
| 2026-12-18 | `gfm/task-lists` | `ENABLE_TASKLISTS`: `[ ]`/`[x]` as task markers, the bullet becomes syntax, done text muted and crossed out; the editor draws checkboxes and toggles them on click (a widget added after the text, so the click does not move the cursor) |
| 2026-12-18 | `gfm/autolinks` | Own scanner for GFM extended autolinks (`https://`, `http://`, `www.`, e-mail) over runs of plain text outside code and links; trailing punctuation, unbalanced `)` and entities left out |
| 2026-12-18 | `gfm/open-links` | `link_at` finds a link's destination (written, reference or bare) and sorts it into URL, heading anchor (GitHub slugs, `-1` for repeats) or file; Cmd/Ctrl+click opens URLs with `ctx.open_url`, jumps to headings, opens relative files (`.md` may be left out); pointing hand while Cmd is held over a link |
| 2026-12-18 | `gfm/references` | `ENABLE_FOOTNOTES`: footnote references and definition labels as small raised accented labels with `[^`/`]` as markers; reference definitions (from `reference_definitions()`, no events) muted; Cmd/Ctrl+click goes from a reference to its note and back |
| 2026-12-18 | `gfm/tables` | `ENABLE_TABLES`; `services::tables` gives rows, trimmed cells and alignments (delimiter line inferred); pipes and padding are markers; away from the cursor each cell gets leading space from measured column widths, the delimiter line collapses, the editor draws frame, header fill and lines; geometry cached by parse, options and palette |
| 2026-12-18 | `gfm/alerts` | `ENABLE_GFM` gives the quote kind; `[!KIND]` is a semibold colored title with `[!`/`]` as markers; alert text not dimmed; the editor colors the bar and washes the background with the kind's color (five alert colors added to both palettes) |
| 2026-12-18 | `gfm/front-matter` | Front matter detected only at the start (pulldown-cmark's metadata option finds it anywhere); blanked out before parsing so offsets stay; shown as a muted monospace box labelled yaml |
| 2026-12-18 | `feat/gfm` | GitHub Flavored Markdown: strikethrough, task lists, bare links, opening links, footnotes and reference definitions, aligned tables, alerts, front matter; hidden syntax no longer leaves gaps |
| 2026-12-18 | `extras/sub-superscript` | `ENABLE_SUBSCRIPT`/`ENABLE_SUPERSCRIPT` (single `~` no longer strikes) plus an own in-word scanner (Pandoc rule, no spaces) for `H~2~O`/`x^2^`, which the parser treats like `_`; drawn at 0.75 size in a short box aligned to the row's bottom or top; footnote labels raised the same way |
| 2026-12-18 | `extras/definition-lists` | `ENABLE_DEFINITION_LIST`: terms semibold, each definition's `:` and spaces a marker that, once hidden, leaves leading space so the definition sits indented |
| 2026-12-18 | `extras/highlight` | Own scanner for `==text==` on one line, outside code, HTML and front matter (so it may hold other styles); soft yellow background, a new palette color |
| 2026-12-18 | `extras/emoji` | `emojis` crate (GitHub shortcodes; MIT OR Apache-2.0 and Unicode-3.0) finds `:name:` in plain text; away from the cursor the shortcode hides and leaves room where the editor draws the emoji; epaint `color_fonts` on, so eframe's system font fallback draws them in color (screenshots register the system fonts themselves) |
| 2026-12-18 | `feat/extras` | Subscript and superscript, definition lists, `==highlight==`, emoji shortcodes in color |
| 2026-12-18 | `highlight/syntect` | `syntect` 5.3 without C code (`regex-fancy`), built-in grammars and themes; each block's colors cached by language and code, so typing in one block does not highlight the others; 2000 distinct blocks: 0.3 s on open, 0.5 ms per keystroke; first block 24 ms (grammar load) |
| 2026-12-18 | `highlight/themes` | InspiredGitHub (light) and base16-ocean.dark (dark); token colors under 4.5:1 on our code background move toward the text color (light comments were 2.66:1); contrast helpers moved out of the theme tests; test over 9 languages in both themes |
| 2026-12-18 | `feat/highlight` | `syntect` colors fenced blocks that name their language, in both themes, every token at least 4.5:1 on the code background |
| 2026-12-18 | `feat/frozen-mint` | Frozen mint becomes the accent (cursor, links, checkboxes, active buttons), darkened to `#0F7B5C` in the light theme for 5.2:1 contrast; azure becomes the decorative color |
| 2026-12-18 | `feat/centered-title` | The large inline title gives way to the document's name, small and centered in the top strip; text scrolls under the strip |
| 2026-12-18 | `fix/git-hooks` | `.githooks/` pre-commit (fmt) and pre-push (fmt, clippy, tests); `scripts/install-hooks.sh` |
| 2026-12-18 | `fix/thematic-break` | `---` away from the cursor: dashes transparent (the line keeps its height), the editor draws a line across the column; text then `---` stays a setext heading, as CommonMark says |
| 2026-12-18 | `fix/setext-typing` | Typora-like `---` under text: while the cursor is on a `-` underline the text stays a paragraph (`setext_in_progress`); Enter after 3+ typed dashes inserts an empty line above (`dashes_to_rule`), so they become a rule; the rule's line break no longer counts as the cursor being on it |
| 2026-12-18 | `fix/dashes-between` | Text typed on the empty line right above a `---` rule (where the arrows land after the Typora-like conversion) gets an empty line put back below it (`keep_rule_apart`), so the rule does not become a setext underline; the front matter's closing `---` is not a rule and is left alone |
| 2026-12-18 | `fix/rule-separator` | The empty line between text and a `---` rule (`rule_separators`) is collapsed (its line break cut out of the merged section, hidden size) and skipped by the cursor; typed dashes turn into a rule when the cursor leaves their line by any key, not only Enter, so deleting the empty line puts it back |
| 2026-12-18 | `fix/rule-separator-enter` | The empty line right above a rule is hidden whatever is above it, so Enter after the text above a rule shows one empty line (the user's), not two |
| 2026-12-18 | `fix/placeholder` | Empty-document hint drawn by the editor as body text (italic, muted at 60%) at the text's position; the cursor is measured on it, so they line up; egui's hint stays, transparent, as the accessible name |
