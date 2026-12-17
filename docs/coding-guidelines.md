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
- Use `anyhow::Result` at the app boundaries (`app`, `io`), and dedicated error types in library modules
  when needed.

## Tests

- Every Markdown rendering rule has at least one test in `markdown` (input → expected styles with positions).
- Every bug fix comes with a test that reproduces the bug.
- Tests never open windows: the logic under test lives outside `ui`.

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
