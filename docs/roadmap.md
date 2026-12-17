# Roadmap

This file tracks all development. Every **milestone** is a version, every **feature** is a branch
`feature/<ID>-<name>`, every **task** is a sub-branch `task/<ID>.<n>-<name>` that merges into its feature.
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
| M1 | `v0.1.0` | MVP: type, see Markdown rendered live, open and save files | 🟨 |
| M2 | `v0.2.0` | GFM, code highlighting, settings | ⬜ |
| M3 | `v0.3.0` | Writing tools: search, outline, images, export | ⬜ |
| M4 | `v1.0.0` | Polish, performance, installers | ⬜ |

---

## M0 — Foundations (`v0.0.1`)

### F00 · Project setup — ✅
Branch: `feature/00-project-setup`

- [x] `task/00.1-docs` — `docs/` folder with rules, structure, stack and roadmap
- [x] `task/00.2-dependencies` — Add `eframe` and `pulldown-cmark` to `Cargo.toml`
- [x] `task/00.3-module-skeleton` — `lib.rs`, minimal `main.rs`, top-level modules as in [project-structure.md](project-structure.md)
- ⏸️ `task/00.4-ci` — GitHub Actions: `fmt`, `clippy`, `test` on macOS, Windows and Linux. *Postponed: the repository is local only for now; to be done once it is on GitHub.*
- [x] `task/00.5-docs-english` — Translate all documentation to English

**Done when:** `cargo run` opens an empty window titled "Rusty Marko". (CI moved out of scope until the repository is on GitHub.)

---

## M1 — MVP (`v0.1.0`)

Suggested order: F01 → F02 → F03 → F04 → F05. F03 has no UI dependency and can be developed in parallel
with F01/F02.

### F01 · App shell — 🟨
Branch: `feature/01-app-shell`

- [x] `task/01.1-window` — Default and minimum window size, title showing the file name (`Untitled` for a new document)
- [x] `task/01.2-layout` — Top menu bar (File, Edit, View — items can be disabled placeholders), central area, bottom status bar
- [ ] `task/01.3-theme` — Light and dark theme following the system setting, base fonts and sizes in `ui/theme.rs`

**Done when:** the window has a menu bar, an empty central area and a status bar, and switches between light
and dark theme.

### F02 · Text editor — ⬜
Branch: `feature/02-editor-core`

- [ ] `task/02.1-text-buffer` — `editor::Buffer` holding the text and a "modified" flag, with unit tests
- [ ] `task/02.2-editor-view` — Full-page multiline `TextEdit` with scrolling, bound to the buffer, focused on start
- [ ] `task/02.3-undo-redo` — Undo and redo (`Cmd/Ctrl+Z`, `Cmd/Ctrl+Shift+Z`), also available from the Edit menu
- [ ] `task/02.4-status-info` — Line, column and word count in the status bar

**Done when:** you can type plain text in a full-page editor, undo/redo works and the status bar shows
cursor position and word count.

### F03 · Markdown parser — ⬜
Branch: `feature/03-markdown-parser`

- [ ] `task/03.1-pulldown-wrapper` — `markdown::parse(&str)` using `pulldown-cmark` with source offsets
- [ ] `task/03.2-span-model` — `StyledSpan { range, style }` type with logical styles (H1-H6, emphasis, strong, code, marker...)
- [ ] `task/03.3-marker-detection` — Locate syntax markers (`#`, `**`, `` ` ``) so they can be dimmed
- [ ] `task/03.4-tests` — Tests for every element and edge case in [markdown-support.md](markdown-support.md)
- [ ] `task/03.5-cache` — Re-parse only when the text changes

**Done when:** `parse` returns correct spans for all M1 elements, covered by tests, with no dependency on egui.

### F04 · Live rendering — ⬜
Branch: `feature/04-live-rendering`

- [ ] `task/04.1-layouter` — egui layouter that turns `StyledSpan`s into a `LayoutJob`
- [ ] `task/04.2-headings` — Headings H1-H6 with different sizes
- [ ] `task/04.3-inline` — Italic, bold, inline code, links
- [ ] `task/04.4-blocks` — Code blocks, blockquotes, lists, thematic breaks
- [ ] `task/04.5-dim-markers` — Dimmed syntax markers
- [ ] `task/04.6-hide-markers` — *(experimental)* Markers hidden except on the cursor line

**Done when:** typing `## Hello` instantly shows a large heading with a dimmed `##`, and all M1 elements in
[markdown-support.md](markdown-support.md) are marked ✅.

### F05 · File management — ⬜
Branch: `feature/05-file-io`

- [ ] `task/05.1-open-save` — New, Open, Save, Save As (`rfd`)
- [ ] `task/05.2-shortcuts` — `Cmd/Ctrl+N`, `O`, `S`, `Shift+S`
- [ ] `task/05.3-unsaved-guard` — Warning when closing or opening another file with unsaved changes
- [ ] `task/05.4-open-from-cli` — `rusty_marko file.md` opens the file directly
- [ ] `task/05.5-errors` — Read and write errors shown to the user

**Done when:** a `.md` file can be opened, edited and saved without ever losing changes by accident.

---

## M2 — GFM and customization (`v0.2.0`)

### F06 · GFM extensions — ⬜
Branch: `feature/06-gfm`

- [ ] `task/06.1-strikethrough` — Strikethrough
- [ ] `task/06.2-task-lists` — Task lists with clickable checkboxes
- [ ] `task/06.3-tables` — Aligned tables
- [ ] `task/06.4-autolinks` — Links without `<>`, opened in the browser with `Cmd/Ctrl+click`

### F07 · Code highlighting — ⬜
Branch: `feature/07-code-highlighting`

- [ ] `task/07.1-syntect` — Integrate `syntect` in code blocks that declare a language
- [ ] `task/07.2-themes` — Highlighting theme consistent with the light or dark theme

### F08 · Settings — ⬜
Branch: `feature/08-settings`

- [ ] `task/08.1-config-file` — TOML config file in the user's config folder
- [ ] `task/08.2-settings-ui` — Settings window: font, size, theme, text width
- [ ] `task/08.3-recent-files` — Recent files list and reopening the last file

---

## M3 — Writing tools (`v0.3.0`)

### F09 · Images — ⬜
Branch: `feature/09-images` — preview of local and remote images below the `![]()` line

### F10 · Find and replace — ⬜
Branch: `feature/10-find-replace` — `Cmd/Ctrl+F`, `Cmd/Ctrl+H`, case sensitivity, highlighted matches

### F11 · Outline — ⬜
Branch: `feature/11-outline` — side panel listing headings, click to jump to a section

### F12 · Export — ⬜
Branch: `feature/12-export` — export to HTML (and later PDF)

### F13 · Formatting shortcuts — ⬜
Branch: `feature/13-format-shortcuts` — `Cmd/Ctrl+B` bold, `Cmd/Ctrl+I` italic, `Cmd/Ctrl+1..6` headings, automatic list continuation on Enter

---

## M4 — Version 1.0 (`v1.0.0`)

### F14 · Performance and robustness — ⬜
Branch: `feature/14-performance` — large files (`ropey`), incremental parsing, reload when the file changes outside the app (`notify`), autosave

### F15 · Distribution — ⬜
Branch: `feature/15-packaging` — app icon, installers for macOS (`.dmg`), Windows (`.msi`) and Linux (`.AppImage`/`.deb`), `.md` file association

---

## Backlog

Ideas not yet planned:

- CI with GitHub Actions (`task/00.4-ci`), once the repository is published on GitHub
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
