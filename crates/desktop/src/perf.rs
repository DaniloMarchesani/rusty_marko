//! Frame timings on a large document, to catch work that grows with the document's size.
//!
//! Ignored by default (timings depend on the machine); run with
//! `cargo test --release -p rusty-marko-desktop perf -- --ignored --nocapture`.

use std::time::{Duration, Instant};

use eframe::egui::{self, Theme, ThemePreference};
use egui_kittest::Harness;

use crate::app::App;

/// About 250 KB of headings, paragraphs, inline styles and lists.
fn large_document() -> String {
    (0..1500)
        .map(|i| {
            format!(
                "## Section {i}\n\nSome **bold** and *italic* text with a [link](https://example.com) \
                 and `code`, padding words to make a longer paragraph line here.\n\n\
                 - item one\n- item two\n\n"
            )
        })
        .collect()
}

fn time_frame(harness: &mut Harness<'_, App>) -> Duration {
    let start = Instant::now();
    harness.step();
    start.elapsed()
}

#[test]
#[ignore = "timing; run on demand"]
fn frames_stay_cheap_on_a_large_document() {
    let dir = std::env::temp_dir().join("rusty_marko_perf");
    std::fs::create_dir_all(&dir).expect("create dir");
    let file = dir.join("large.md");
    std::fs::write(&file, large_document()).expect("write document");

    let mut harness = Harness::builder()
        .with_size(egui::vec2(1200.0, 780.0))
        .with_theme(Theme::Light)
        .build_eframe(|cc| App::new(cc, Some(file)));
    harness.step();

    let idle: Vec<_> = (0..5).map(|_| time_frame(&mut harness)).collect();
    harness.ctx.set_theme(ThemePreference::Dark);
    let switch = time_frame(&mut harness);
    let after: Vec<_> = (0..5).map(|_| time_frame(&mut harness)).collect();
    println!("idle frames: {idle:?}");
    println!("theme switch frame: {switch:?}");
    println!("frames after the switch (fading): {after:?}");
}
