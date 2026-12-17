# Project structure

The project is a **Cargo workspace** with three crates. The domain logic lives in a pure library with no UI
or OS dependency, storage is isolated, and the desktop app wires everything together. This keeps the core
fully testable and lets the UI be replaced (e.g. with GPUI) without touching the rest.

```
rusty_marko/
├── Cargo.toml                  # workspace manifest: members and shared dependency versions
├── Cargo.lock                  # exact dependency versions (committed: this is an app)
├── rustfmt.toml                # shared formatting rules
├── .gitignore                  # ignores /target
├── README.md
├── assets/
│   └── fonts/                  # Inter and JetBrains Mono (SIL OFL 1.1, licenses alongside)
├── docs/                       # project documentation (this folder)
└── crates/
    ├── core/                   # rusty-marko-core: pure domain, no UI or OS dependency
    │   ├── Cargo.toml
    │   ├── src/
    │   │   ├── lib.rs          # public modules and re-exports
    │   │   ├── error.rs        # typed errors (thiserror) with user-facing messages
    │   │   ├── models.rs
    │   │   ├── models/
    │   │   │   ├── buffer.rs   # document text, "modified" state, undo/redo entry points
    │   │   │   ├── history.rs  # undo/redo snapshots grouped by typing pauses
    │   │   │   ├── document.rs # text + file format (line endings, BOM) as stored on disk
    │   │   │   └── markdown.rs # Element, ElementKind, Style, StyledSpan
    │   │   ├── services.rs
    │   │   └── services/
    │   │       ├── parser.rs   # text → elements with byte ranges (pulldown-cmark)
    │   │       ├── markers.rs  # where the syntax characters are inside each element
    │   │       ├── spans.rs    # nested elements → consecutive spans with a logical style
    │   │       ├── highlight.rs# the whole pipeline + a cache that re-parses only on change
    │   │       └── stats.rs    # cursor line/column and word count
    │   └── tests/
    │       └── markdown.rs     # every M1 Markdown element and edge case, via the public API
    │
    ├── storage/                # rusty-marko-storage: everything that touches the disk
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       └── files.rs        # read/write documents: atomic saves, line endings, BOM
    │
    └── desktop/                # rusty-marko-desktop: the `rusty_marko` binary
        ├── Cargo.toml
        └── src/
            ├── main.rs         # bootstrap: command line, window options, launch
            ├── app.rs          # main state and per-frame UI loop, wires everything together
            ├── state.rs
            ├── state/
            │   ├── action.rs   # commands from menu or keyboard
            │   ├── document.rs # the open document: path, format, buffer, open/save, title
            │   ├── status.rs   # status bar data, recomputed only on change
            │   └── view.rs     # View menu choices: syntax shown or hidden, text width
            ├── views.rs
            ├── views/
            │   ├── editor.rs   # centered writing column (TextEdit + layouter), code boxes, quote bars
            │   ├── render.rs   # logical style → fonts, sizes, colors; hides markers if asked
            │   ├── toolbar.rs  # top bar: icon buttons, document name; the title bar on macOS
            │   ├── menu.rs     # File/Edit/View menus, behind the toolbar's ⋯ button
            │   ├── icons.rs    # Phosphor icons and helpers to draw them
            │   ├── status_bar.rs
            │   └── theme.rs    # palettes, fonts, light/dark styles
            ├── screenshots.rs  # test only: renders the UI to PNG files (ignored by default)
            ├── platform.rs
            └── platform/
                ├── shortcuts.rs# every keyboard shortcut and its action
                ├── dialogs.rs  # native open/save/error/"save changes?" dialogs
                └── cli.rs      # command line arguments
```

Folders from the reference layout that are not needed yet are created when they are: `assets/icons/` with the
app icon (F15), and in `storage` a settings module (F08) or `db.rs` / `migrations/` should a database ever be
needed.

## Crate dependencies

```
desktop ──► storage ──► core
   └──────────────────► core
```

| Crate | May depend on | Must not depend on |
|---|---|---|
| `core` | `pulldown-cmark`, `thiserror` | egui/eframe, rfd, the filesystem, any other workspace crate |
| `storage` | `core`, `std::fs` | egui/eframe, rfd |
| `desktop` | everything | — |

Check with `cargo tree -p rusty-marko-core -e normal`.

## Responsibilities

| Place | Does | Does not |
|---|---|---|
| `core::models` | Hold domain data and keep it consistent | Parse, draw or touch files |
| `core::services` | Pure logic: parsing, styling, statistics | Know about colors, fonts or widgets |
| `storage` | Read and write files, report typed errors | Show dialogs |
| `desktop::state` | Hold app state and operations on it | Draw |
| `desktop::views` | Turn state into widgets; return what the user did | Change state directly or touch files |
| `desktop::platform` | Talk to the OS: keys, native dialogs, command line | Hold state |
| `desktop::app` | Wire state, views and platform; run the frame loop | Complex logic: delegate it |

## Conventions

- Crates are named `rusty-marko-<name>` (`core` alone would clash with Rust's built-in `core` crate).
- Shared dependency versions live in the root `Cargo.toml` under `[workspace.dependencies]`; crates use
  `name.workspace = true`.
- A module with submodules is declared with `name.rs` next to the `name/` folder, **not** with `name/mod.rs`.
- Unit tests live at the bottom of the file they test, in `#[cfg(test)] mod tests`; tests that use a crate
  only through its public API live in that crate's `tests/` folder.
- Commands from the workspace root apply to every crate: `cargo test`, `cargo clippy --all-targets`.
  Add `-p <crate>` to target one.
