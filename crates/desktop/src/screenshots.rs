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
        .build_eframe(|cc| App::new(cc, Some(file)));
    harness.run_steps(4);
    interact(&mut harness);
    harness.run_steps(4);
    let image = harness.render().expect("render");
    image
        .save(dir.join(format!("{name}.png")))
        .expect("save png");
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
    capture_after("menu", Theme::Light, egui::vec2(1200.0, 780.0), |harness| {
        harness.get_by_label(icons::MORE).click();
        harness.run_steps(2);
        harness.get_by_label_contains("View").hover();
    });
}
