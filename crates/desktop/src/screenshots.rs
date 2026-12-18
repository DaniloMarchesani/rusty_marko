//! Renders the app off-screen to PNG files, to look at the UI without opening a window.
//!
//! Ignored by default (needs a GPU); run with
//! `SCREENSHOT_DIR=/some/dir cargo test -p rusty-marko-desktop screenshots -- --ignored`.

use std::path::PathBuf;

use eframe::egui::{self, Theme};
use egui_kittest::{Harness, kittest::Queryable};

use crate::{app::App, views::icons};

const SAMPLE: &str = "# Rusty Marko

A **lightweight** Markdown editor with *live* rendering and `inline code`.

## Lists

- First item
- Second item with a [link](https://example.com)

> A quote that stays readable.

```rust
fn main() {}
```
";

fn output_dir() -> PathBuf {
    std::env::var_os("SCREENSHOT_DIR").map_or_else(
        || std::env::temp_dir().join("rusty_marko_screenshots"),
        PathBuf::from,
    )
}

fn capture(name: &str, theme: Theme, size: egui::Vec2) {
    capture_after(name, theme, size, |_| {});
}

fn capture_after(
    name: &str,
    theme: Theme,
    size: egui::Vec2,
    interact: impl FnOnce(&mut Harness<'_, App>),
) {
    let dir = output_dir();
    std::fs::create_dir_all(&dir).expect("create screenshot dir");
    let notes = dir.join("Notes");
    for (name, text) in [
        ("Ideas.md", "# Ideas\n"),
        ("Reading list.md", "# Reading\n"),
        ("Projects/Roadmap.md", "# Roadmap\n"),
        ("Projects/Design.md", "# Design\n"),
        ("Journal/2026-12-17.md", "# Today\n"),
    ] {
        let path = notes.join(name);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("create folder");
        std::fs::write(path, text).expect("write note");
    }
    let file = notes.join("Welcome.md");
    std::fs::write(&file, SAMPLE).expect("write sample");

    let mut harness = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(2.0)
        .with_theme(theme)
        .wgpu()
        .build_eframe(|cc| {
            add_system_fonts(&cc.egui_ctx);
            App::new(cc, Some(file))
        });
    harness.run_steps(4);
    interact(&mut harness);
    harness.run_steps(4);
    let image = harness.render().expect("render");
    image
        .save(dir.join(format!("{name}.png")))
        .expect("save png");
}

/// The fallback to the system's fonts (emoji, scripts our fonts lack) that eframe installs
/// when it opens a window, which the test harness does not.
fn add_system_fonts(ctx: &egui::Context) {
    let provider = egui_system_font_provider::SystemFontProvider::new();
    ctx.add_font_provider(std::sync::Arc::new(provider));
}

/// Types `text` one character at a time, Enter for each line break.
fn type_text(harness: &mut Harness<'_, App>, text: &str) {
    for character in text.chars() {
        if character == '\n' {
            harness.key_press(egui::Key::Enter);
        } else {
            let event = egui::Event::Text(character.to_string());
            harness.input_mut().events.push(event);
        }
        harness.step();
    }
}

/// Picks a cursor style in the settings window, then closes it.
fn choose_cursor(harness: &mut Harness<'_, App>, style: &str) {
    harness.get_by_label(icons::SETTINGS).click();
    harness.run_steps(2);
    harness.get_by_label(style).click();
    harness.run_steps(2);
    harness.key_press(egui::Key::Escape);
    harness.run_steps(2);
}

#[test]
#[ignore = "renders with the GPU; run on demand"]
fn screenshots() {
    capture("light", Theme::Light, egui::vec2(1200.0, 780.0));
    capture("dark", Theme::Dark, egui::vec2(1200.0, 780.0));
    capture("wide", Theme::Light, egui::vec2(1600.0, 900.0));
    capture_after(
        "no-sidebar",
        Theme::Dark,
        egui::vec2(1200.0, 780.0),
        |harness| {
            harness.get_by_label(icons::SIDEBAR).click();
        },
    );
    capture_after(
        "typing",
        Theme::Light,
        egui::vec2(1200.0, 780.0),
        |harness| {
            // No space after `##`: the app adds it as soon as the `T` is typed.
            let typed = "\n##Typed heading\n\nSome **bold** and *italic* words";
            for character in typed.chars() {
                if character == '\n' {
                    harness.key_press(egui::Key::Enter);
                } else {
                    let event = egui::Event::Text(character.to_string());
                    harness.input_mut().events.push(event);
                }
                harness.step();
            }
        },
    );
    capture_after(
        "outline",
        Theme::Light,
        egui::vec2(1400.0, 800.0),
        |harness| {
            harness.get_by_label(icons::OUTLINE).click();
        },
    );
    capture_after(
        "theme-switched",
        Theme::Light,
        egui::vec2(1200.0, 780.0),
        |harness| {
            harness.get_by_label(icons::DARK).click();
            harness.run_steps(30);
        },
    );
    capture_after(
        "settings",
        Theme::Light,
        egui::vec2(1200.0, 780.0),
        |harness| {
            harness.get_by_label(icons::SETTINGS).click();
            harness.run_steps(2);
        },
    );
    capture_after(
        "settings-dark",
        Theme::Dark,
        egui::vec2(1200.0, 780.0),
        |harness| {
            harness.get_by_label(icons::SETTINGS).click();
            harness.run_steps(2);
        },
    );
    for (name, style) in [
        ("cursor-underline", "Underline  _"),
        ("cursor-block", "Block"),
    ] {
        capture_after(name, Theme::Light, egui::vec2(1200.0, 780.0), |harness| {
            harness.get_by_label(icons::SETTINGS).click();
            harness.run_steps(2);
            harness.get_by_label(style).click();
            harness.run_steps(2);
            harness.key_press(egui::Key::Escape);
            harness.run_steps(2);
            // Onto a word, so the cursor sits on a character.
            for key in [egui::Key::ArrowUp, egui::Key::ArrowUp, egui::Key::ArrowUp] {
                harness.key_press(key);
            }
            for _ in 0..4 {
                harness.key_press(egui::Key::ArrowRight);
            }
            harness.run_steps(2);
        });
    }
    // A heading, a line break, then body text: the cursor must shrink back to the body size.
    for (name, style) in [
        ("typing-bar", "Bar  |"),
        ("typing-underline", "Underline  _"),
        ("typing-block", "Block"),
    ] {
        capture_after(name, Theme::Light, egui::vec2(1200.0, 780.0), |harness| {
            choose_cursor(harness, style);
            type_text(harness, "\n## Big heading\nnormal text");
        });
    }
    capture_after("menu", Theme::Light, egui::vec2(1200.0, 780.0), |harness| {
        harness.get_by_label(icons::MORE).click();
        harness.run_steps(2);
        harness.get_by_label_contains("View").hover();
    });
}

/// Bluish pixels (the accent, alone or see-through) in the text area of a rendered frame:
/// in a new note only the cursor has that color.
fn cursor_pixels(harness: &mut Harness<'_, App>) -> usize {
    let image = harness.render().expect("render");
    image
        .enumerate_pixels()
        .filter(|(x, y, _)| *x > 600 && *y > 150 && *y < 1400)
        .filter(|(_, _, p)| p[2] > 140 && p[2] > p[0].saturating_add(40))
        .count()
}

/// Regression: the underline and block cursors used to be clipped away while typing.
#[test]
#[ignore = "renders with the GPU; run on demand"]
fn cursor_stays_visible_while_typing() {
    for style in ["Underline  _", "Block", "Bar  |"] {
        let mut harness = Harness::builder()
            .with_size(egui::vec2(1200.0, 780.0))
            .with_pixels_per_point(2.0)
            .with_theme(Theme::Light)
            .wgpu()
            .build_eframe(|cc| {
                add_system_fonts(&cc.egui_ctx);
                App::new(cc, None)
            });
        harness.run_steps(4);
        choose_cursor(&mut harness, style);
        let mut counts = Vec::new();
        for character in "## Title\nSome **bold** text".chars() {
            if character == '\n' {
                harness.key_press(egui::Key::Enter);
            } else {
                let event = egui::Event::Text(character.to_string());
                harness.input_mut().events.push(event);
            }
            harness.step();
            counts.push((character, cursor_pixels(&mut harness)));
        }
        let missing: Vec<_> = counts.iter().filter(|(_, pixels)| *pixels == 0).collect();
        assert!(missing.is_empty(), "{style}: no cursor after {missing:?}");
    }
}

/// Renders the Markdown file named by `MARKDOWN_FILE` (to check how any syntax looks).
#[test]
#[ignore = "renders with the GPU; run on demand"]
fn markdown_file() {
    let Some(path) = std::env::var_os("MARKDOWN_FILE") else {
        return;
    };
    let file = PathBuf::from(path);
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1200.0, 1100.0))
        .with_pixels_per_point(2.0)
        // `MARKDOWN_THEME=dark` for the dark theme.
        .with_theme(if std::env::var("MARKDOWN_THEME").is_ok_and(|t| t == "dark") {
            Theme::Dark
        } else {
            Theme::Light
        })
        .wgpu()
        .build_eframe(|cc| {
            add_system_fonts(&cc.egui_ctx);
            App::new(cc, Some(file))
        });
    harness.run_steps(6);
    // `MARKDOWN_UP=n` moves the cursor up n lines first (a file opens with it at the end).
    let up = std::env::var("MARKDOWN_UP")
        .ok()
        .and_then(|n| n.parse().ok());
    for _ in 0..up.unwrap_or(0) {
        harness.key_press(egui::Key::ArrowUp);
        harness.step();
    }
    harness.run_steps(4);
    let image = harness.render().expect("render");
    std::fs::create_dir_all(output_dir()).expect("create screenshot dir");
    image
        .save(output_dir().join("markdown-file.png"))
        .expect("save png");
}
