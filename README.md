<p align="center"><img src="assets/icon/rusty-marko.png" width="128" alt="Rusty Marko icon"></p>

<h1 align="center">Rusty Marko</h1>

A lightweight desktop Markdown editor, written in Rust, that renders Markdown **as you type**:
`## Title` becomes a heading and `**bold**` becomes bold right away, while the file on disk
stays plain, standard Markdown.

## What it renders

[GitHub Flavored Markdown](https://github.github.com/gfm/): the syntax hides away from the cursor and
comes back where you edit.

- Headings, **bold**, *italic*, ~~strikethrough~~, `code`, code blocks (colored by language: ` ```rust `), quotes, lists and rules
- Task lists, with checkboxes you can click
- Tables, with their columns lined up
- Links, including bare `https://…` and `www.…` addresses: **`Cmd/Ctrl+click`** opens them (web pages
  in the browser, `#heading` links in the same document, other `.md` files in the editor)
- Footnotes (`Cmd/Ctrl+click` goes to the note and back), GitHub alerts (`> [!NOTE]`…) and YAML front
  matter
- Extras from other editors: `==highlight==`, `H~2~O` and `x^2^`, definition lists (`Term` then
  `: definition`) and emoji shortcodes like `:rocket:`. Other apps may show these as plain text.

## Download

Ready-to-run builds for macOS, Windows and Linux are on the
[Releases page](https://github.com/DaniloMarchesani/rusty_marko/releases/latest).

| System | File | Install |
|---|---|---|
| macOS 11+ | `…-macos-universal.dmg` | Open it and drag **Rusty Marko** to Applications |
| Windows 10+ | `…-windows-x86_64.zip` | Unzip and run **Rusty Marko.exe** |
| Linux | `…-linux-x86_64.tar.gz` | Unpack and run `rusty_marko` |

### First launch: the "unverified app" warning

The builds are not signed by Apple or Microsoft yet (signing needs paid developer accounts), so macOS
and Windows warn before opening them. The app is safe to open; this only has to be done once.

**macOS** — "Apple could not verify that Rusty Marko is free of malware":

1. Drag **Rusty Marko** to Applications and open it once. At the warning, click **Done**.
2. Open **System Settings → Privacy & Security**, scroll to **Security**, and click **Open Anyway**
   next to the message about Rusty Marko.
3. Confirm with your password or Touch ID, then click **Open**.

Or, in Terminal, after copying the app to Applications:

```sh
xattr -dr com.apple.quarantine "/Applications/Rusty Marko.app"
```

This also fixes the message "Rusty Marko is damaged and can't be opened".

**Windows** — "Windows protected your PC" (SmartScreen):

- Click **More info** → **Run anyway**.
- To avoid the warning: before unzipping, right-click the `.zip` → **Properties** → tick **Unblock** →
  **OK**, then unzip.

On Windows 11 with **Smart App Control** turned on, unsigned apps are blocked with no way to run them;
until the builds are signed, Rusty Marko cannot be used there.

**Linux**: no warning. If the file manager does not start it, run `chmod +x rusty_marko` once.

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

Once per clone, turn on the git hooks, which run these checks for you:

```sh
./scripts/install-hooks.sh
```

Then formatting is checked before each commit, and formatting, clippy and tests (the same checks as CI)
before each push. A failing check stops the commit or the push. In an emergency, `--no-verify` skips them.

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
