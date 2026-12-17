# Rusty Marko

A lightweight desktop Markdown editor, written in Rust, that renders Markdown **as you type**:
`## Title` becomes a heading and `**bold**` becomes bold right away, while the file on disk
stays plain, standard Markdown.

## Download

Ready-to-run builds for macOS, Windows and Linux are on the
[Releases page](https://github.com/DaniloMarchesani/rusty_marko/releases/latest).

| System | File | Install |
|---|---|---|
| macOS 11+ | `…-macos-universal.dmg` | Open it and drag **Rusty Marko** to Applications |
| Windows 10+ | `…-windows-x86_64.zip` | Unzip and run **Rusty Marko.exe** |
| Linux | `…-linux-x86_64.tar.gz` | Unpack and run `rusty_marko` |

The builds are not signed yet, so the first launch shows a warning:

- **macOS**: right-click the app → **Open** → **Open** (or System Settings → Privacy & Security →
  **Open Anyway**).
- **Windows**: on "Windows protected your PC", click **More info** → **Run anyway**.

## Run from source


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

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT),
at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this
project, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional
terms or conditions.

Bundled fonts and icons keep their own licenses: [Inter](assets/fonts/Inter-LICENSE.txt) and
[JetBrains Mono](assets/fonts/JetBrainsMono-LICENSE.txt) (SIL Open Font License 1.1),
[Phosphor Icons](assets/fonts/Phosphor-LICENSE.txt) (MIT). The licenses of all Rust dependencies are
listed in `THIRD-PARTY-LICENSES.txt`, generated with `cargo about` and shipped with every download.
