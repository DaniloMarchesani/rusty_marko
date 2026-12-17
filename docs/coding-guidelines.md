# Coding guidelines

## Language

- **Everything is written in English**: code, identifiers, comments, commit messages, branch names
  and every Markdown file (including everything in `docs/`).

## Style and quality

- Rust edition **2024** (see `Cargo.toml`).
- Formatting is whatever `cargo fmt` produces, no exceptions.
- `cargo clippy --all-targets -- -D warnings` must pass. An ignored lint is justified with
  `#[allow(...)]` plus a comment explaining why.
- Naming: `snake_case` for functions and variables, `PascalCase` for types and traits,
  `SCREAMING_SNAKE_CASE` for constants.
- Short functions with a single job. If a function needs a comment for every block, it probably
  needs splitting.
- Minimal visibility: everything is private until it is needed outside its module (`pub(crate)` before `pub`).

## Errors

- No `unwrap()` or `expect()` in app code, unless an error is impossible by construction (with a comment
  explaining why). They are allowed in tests.
- I/O errors (file not found, permissions...) are shown to the user and must never crash the app.
- Errors are typed: `rusty_marko_core::Error` (built with `thiserror`) covers what can go wrong with a
  document, and `Error::user_message()` turns it into plain words for dialogs. Add a variant rather than
  passing strings around.

## Tests

- Every Markdown rendering rule has at least one test in `markdown` (input → expected styles with positions).
- Every bug fix comes with a test that reproduces the bug.
- Tests never open windows: logic under test lives in `core`, `storage` or `desktop::state`, not in views.
- `core` must stay free of UI and OS dependencies (see [project-structure.md](project-structure.md)).

## Performance

- Parsing runs on every edit and the egui layouter runs on every frame: the parse result must be cached
  and recomputed only when the text changes.
- Target: smooth typing in a 10,000-line file.

## Dependencies

- A new dependency is added with `cargo add` and recorded in [tech-stack.md](tech-stack.md) with the reason.
- Before adding it, check that it is maintained and that its license is compatible (MIT / Apache-2.0 preferred).

## In-code documentation

- `pub` items have a `///` comment saying what they do.
- Comments explain **why**, not what.

## Reviewing the UI

The UI can be checked without opening a window: the ignored `screenshots` test renders the app off-screen
(light, dark, wide window, open menu) to PNG files.

```sh
SCREENSHOT_DIR=/some/folder cargo test -p rusty-marko-desktop screenshots -- --ignored
```

Look at these images before merging any visual change.

## Performance on large documents

egui lays out and paints every frame, so any work proportional to the document must not run on frames where
nothing changed. The editor keeps its parsed spans and the decorations of the last galley (`EditorCache`);
the galley itself comes from egui's cache. Never keep a galley across frames yourself: egui rebuilds its
font atlas on a theme switch or when the atlas fills up, and a galley kept past that draws no text. Positions in the laid-out text are
found in a single pass (`Locator`), never one search from the start per item.

The ignored `perf` test times frames on a ~250 KB document, idle and around a theme switch:

```sh
cargo test --release -p rusty-marko-desktop perf -- --ignored --nocapture
```

Run it after touching the editor or rendering; idle frames should stay around 10 ms in release.
