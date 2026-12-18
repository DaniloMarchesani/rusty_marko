# Tech stack

## Core choices

| Area | Choice | Reason |
|---|---|---|
| Language | Rust (edition 2024) | Performance, memory safety, single executable |
| Layout | Cargo workspace: `core`, `storage`, `desktop` | Pure, testable domain; UI and disk access isolated |
| UI | `eframe` / `egui` | Pure Rust, easy to start with. `TextEdit` has a customizable *layouter* to style text while typing |
| Markdown parser | `pulldown-cmark` | Fast, CommonMark compliant, supports GFM extensions and returns the **position** of every element in the text (`into_offset_iter`), which live rendering needs |

## Planned libraries

Each one is added when the matching [roadmap](roadmap.md) feature is developed.

| Crate | Use | Roadmap feature |
|---|---|---|
| `eframe` 0.38 | Window, app loop, egui included. Default features (`wgpu` backend) | F00 ✅ |
| `pulldown-cmark` 0.13 | Markdown parsing. No default features: no HTML renderer, no CLI. The `html` feature will be added for export (F12) | F00 ✅ |
| Inter 4.1 (font) | UI and body text. Regular and SemiBold bundled in `assets/fonts/`, SIL OFL 1.1 | F01 ✅ |
| JetBrains Mono 2.304 (font) | Code and monospace text. Bundled in `assets/fonts/`, SIL OFL 1.1 | F01 ✅ |
| `egui-phosphor` 0.15 | Phosphor icon font (MIT) for toolbar and menus | F17 ✅ |
| `thiserror` 2.0 | Typed domain errors in `core` (replaced `anyhow`) | F16 ✅ |
| `rfd` 0.18 | Native open/save dialogs and message boxes | F05 ✅ |
| `serde` + `toml` | Settings stored in `settings.toml` (serde derives in `core`, TOML in `storage`) | F08 ✅ |
| `emojis` 0.9 | GitHub emoji shortcodes (`:rocket:` → 🚀). MIT OR Apache-2.0, data under Unicode-3.0 | F26 ✅ |
| `epaint` 0.38 (`color_fonts`) | Not used directly: turns on color glyphs, so emoji from the system font (found by eframe's default `system_fonts`) are drawn in color | F26 ✅ |
| `egui_system_font_provider` 0.38 (tests) | Screenshots install the system font fallback themselves, as eframe does for a real window | F26 ✅ |
| `syntect` 5.3 | Syntax highlighting in code blocks. No default features: pure Rust regexes (`regex-fancy`, no Oniguruma C code), built-in grammars and themes | F07 ✅ |
| `ropey` | Efficient buffer for very large files (if needed) | F14 |
| `notify` | Reload the file when it changes outside the app | F14 |
| `cargo-packager` (tool) | Installers for macOS, Windows and Linux | F15 |

## Alternatives considered

| Option | Why not now |
|---|---|
| **GPUI** + gpui-component | The most powerful option for editors (Zed uses it), but still pre-1.0 with frequently changing APIs and a steep learning curve. Worth revisiting if egui cannot hide Markdown markers Typora-style. |
| **Iced** | More limited rich text editing |
| **Slint** | Poorly suited to a rich text editor, license needs evaluating |
| **Tauri** | The UI would be HTML/JS, not Rust |
| **comrak** | Great parser, but `pulldown-cmark` is lighter and makes source positions easier to get |

## Decision log

| Date | Decision |
|---|---|
| 2026-12-17 | Chose egui/eframe and pulldown-cmark for the first version |
| 2026-12-18 | Our own scanners where pulldown-cmark falls short: bare autolinks, in-word sub/superscript, `==highlight==`, emoji shortcodes, front matter only at the top |
| 2026-12-18 | Emoji from the system font (no bundled emoji font): color, nothing added to the download |
| 2026-12-17 | Added `eframe` 0.38.1 and `pulldown-cmark` 0.13.6 (without default features) |
| 2026-12-17 | Bundled Inter and JetBrains Mono (SIL OFL 1.1, licenses next to the files) for a modern look; indigo accent, light and dark palettes checked for WCAG contrast by unit tests |
| 2026-12-17 | Added `rfd` 0.18 and `anyhow` 1.0 for file management; saves are atomic (temporary file + rename) |
| 2026-12-17 | Moved to a Cargo workspace (`core`, `storage`, `desktop`); replaced `anyhow` with typed `thiserror` errors |
| 2026-12-17 | Added `egui-phosphor` for icons and `egui_kittest` (dev) for off-screen screenshots of the UI |
| 2026-12-17 | Dependencies are built with `opt-level = 2` in the dev profile: unoptimized egui made `cargo run` lag on large documents |
| 2026-12-17 | Licensed under MIT OR Apache-2.0; `cargo-about` lists the licenses of every shipped dependency (permissive ones only) |
| 2026-12-18 | The settings folder is computed in `storage::settings` instead of with `directories`, which depends on an MPL-2.0 crate (`option-ext`) outside the accepted licenses |
