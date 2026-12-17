# Rusty Marko

A lightweight desktop Markdown editor, written in Rust, that renders Markdown **as you type**:
`## Title` becomes a heading and `**bold**` becomes bold right away, while the file on disk
stays plain, standard Markdown.

## Run

```sh
cargo run                    # empty document
cargo run -- notes.md        # open (or create) a file
```

## Develop

```sh
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

## Workspace

| Crate | Path | Role |
|---|---|---|
| `rusty-marko-core` | `crates/core` | Pure domain: document buffer, undo history, Markdown parsing and styling |
| `rusty-marko-storage` | `crates/storage` | Reading and writing files on disk |
| `rusty-marko-desktop` | `crates/desktop` | The `rusty_marko` app: window, UI, OS integration |

## Versions

Releases are tagged `vX.Y.Z` ([SemVer](https://semver.org/)); what changed in each one is in
[CHANGELOG.md](CHANGELOG.md).

## Documentation

Project rules, structure, stack and roadmap live in [`docs/`](docs/README.md).
