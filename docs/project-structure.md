# Project structure

A single Cargo package with a **library** (`src/lib.rs`) holding all the logic and a minimal **binary**
(`src/main.rs`) that opens the window. This follows the
[official Cargo guide](https://doc.rust-lang.org/cargo/guide/project-layout.html) and lets us test the
logic without opening the UI.

```
rusty_marko/
├── Cargo.toml
├── Cargo.lock
├── assets/
│   └── fonts/              # Inter and JetBrains Mono (SIL OFL 1.1, licenses alongside)
├── docs/                   # project documentation (this folder)
├── src/
│   ├── main.rs             # entry point: reads the file argument, opens the eframe window
│   ├── lib.rs              # declares the public modules
│   ├── app.rs              # struct App: state, commands, shortcuts, the per-frame UI loop
│   ├── editor.rs           # editor module (declares its submodules)
│   ├── editor/
│   │   ├── buffer.rs       # document text, "modified" state, undo/redo entry points
│   │   ├── history.rs      # undo / redo snapshots grouped by typing pauses
│   │   └── stats.rs        # cursor line/column and word count
│   ├── markdown.rs         # markdown module: `highlight(text)` runs the whole pipeline
│   ├── markdown/
│   │   ├── parser.rs       # text → elements with their byte ranges (pulldown-cmark)
│   │   ├── markers.rs      # where the syntax characters are inside each element
│   │   ├── style.rs        # nested elements → consecutive spans with a logical style
│   │   └── cache.rs        # re-parse only when the text changes
│   ├── ui.rs               # ui module
│   ├── ui/
│   │   ├── editor_view.rs  # centered writing column (egui TextEdit + layouter)
│   │   ├── render.rs       # logical style → fonts, sizes, colors; hides markers if asked
│   │   ├── menu.rs         # menu bar, returns the chosen command
│   │   ├── shortcuts.rs    # every keyboard shortcut in one place
│   │   ├── status_bar.rs   # status bar (document, line, column, words)
│   │   ├── dialogs.rs      # native open/save/error/"save changes?" dialogs
│   │   └── theme.rs        # palettes, fonts, light/dark styles
│   ├── io.rs               # read/write files (atomic saves, line endings, BOM, errors)
│   └── config.rs           # user settings (empty until F08)
└── tests/
    └── markdown.rs         # every M1 Markdown element and edge case, via the public API
```

The structure grows step by step following the [roadmap](roadmap.md): top-level modules exist from the
start, submodule files are added when they are actually needed.

## Module responsibilities and dependencies

```
main.rs ──► app ──► ui ──► markdown
                │     └──► editor
                ├──► io
                └──► config
```

| Module | Does | Does not |
|---|---|---|
| `markdown` | Parses text and produces **logical** styles with their positions | Know about egui: no colors, fonts or widgets |
| `editor` | Manages text, edits, undo/redo | Draw anything |
| `ui` | Turns logical styles into visual styles and draws | Parse or touch files |
| `io` | Reads and writes files | Show dialogs by itself: it receives paths |
| `config` | Loads and saves settings | — |
| `app` | Wires everything together and holds state | Complex logic: that is delegated to modules |

The most important rule: **`markdown` and `editor` do not depend on `egui`**. They can be tested on their
own, and if the GUI framework ever changes (e.g. to GPUI), only `ui` needs rewriting.

## Module conventions

- A module with submodules is declared with `name.rs` next to the `name/` folder, **not** with `name/mod.rs`.
- Unit tests live in the same file, at the bottom, inside `#[cfg(test)] mod tests { ... }`.
- Tests that span several modules live in `tests/`.

## When to move to a workspace

If the project grows (for example a second frontend or a CLI), split it into a Cargo workspace with crates
under `crates/` (`crates/marko-core`, `crates/marko-gui`). Until then a single package is simpler.
