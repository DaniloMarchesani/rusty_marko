# Project structure

A single Cargo package with a **library** (`src/lib.rs`) holding all the logic and a minimal **binary**
(`src/main.rs`) that opens the window. This follows the
[official Cargo guide](https://doc.rust-lang.org/cargo/guide/project-layout.html) and lets us test the
logic without opening the UI.

```
rusty_marko/
├── Cargo.toml
├── Cargo.lock
├── assets/                 # fonts, icons, resources bundled into the app
├── docs/                   # project documentation (this folder)
├── src/
│   ├── main.rs             # entry point: creates the eframe window and runs App
│   ├── lib.rs              # declares the public modules
│   ├── app.rs              # struct App: global state and the UI update loop
│   ├── editor.rs           # editor module (declares its submodules)
│   ├── editor/
│   │   ├── buffer.rs       # document text, edits, "modified" state
│   │   └── history.rs      # undo / redo
│   ├── markdown.rs         # markdown module
│   ├── markdown/
│   │   ├── parser.rs       # text → list of elements with their position (byte range)
│   │   └── style.rs        # element → logical style (H1, bold, code, marker to dim...)
│   ├── ui.rs               # ui module
│   ├── ui/
│   │   ├── editor_view.rs  # editor widget: applies styles to the text (egui layouter)
│   │   ├── menu.rs         # menu bar
│   │   ├── status_bar.rs   # status bar (line, column, words)
│   │   └── theme.rs        # colors, fonts, light/dark theme
│   ├── io.rs               # open, save, save as, recent files
│   └── config.rs           # user settings (read from and written to disk)
└── tests/                  # integration tests (e.g. "## x" yields an H2 style)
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
