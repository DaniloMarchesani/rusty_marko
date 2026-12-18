//! The Settings window: the user's preferences, applied as soon as they change.

use std::ops::RangeInclusive;

use eframe::egui::{
    self, Align2, Button, Context, FontId, Grid, Key, RichText, Sense, Slider, Ui,
    text::{CCursor, CharIndex},
    vec2,
};
use rusty_marko_core::models::{CursorStyle, Settings};

use super::{cursor, theme};

/// Width of the window's content.
const WIDTH: f32 = 420.0;
/// Width of the sliders' tracks.
const SLIDER_WIDTH: f32 = 170.0;
/// Sample shown under the controls, at the chosen size and with the chosen cursor, which
/// sits before the last word.
const SAMPLE: &str = "The quick brown fox";
const SAMPLE_CURSOR: usize = 16;

/// Shows the window while `open` is true; the close button and Escape set it to false.
pub fn show(ctx: &Context, settings: &mut Settings, open: &mut bool) {
    if !*open {
        return;
    }
    if ctx.input(|input| input.key_pressed(Key::Escape)) {
        *open = false;
        return;
    }
    egui::Window::new("Settings")
        .open(open)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .fixed_size(vec2(WIDTH, 0.0))
        .show(ctx, |ui| contents(ui, settings));
}

fn contents(ui: &mut Ui, settings: &mut Settings) {
    let palette = theme::palette(ui.ctx().theme());
    ui.label(RichText::new("EDITOR").small().color(palette.text_muted));
    ui.add_space(4.0);
    ui.spacing_mut().slider_width = SLIDER_WIDTH;
    Grid::new("settings_editor")
        .num_columns(3)
        .spacing(vec2(16.0, 10.0))
        .show(ui, |ui| {
            let font = format!("{:.0} px", settings.font_size);
            slider_row(
                ui,
                "Font size",
                &mut settings.font_size,
                Settings::FONT_SIZES,
                1.0,
                font,
                true,
            );

            ui.label("Cursor style");
            ui.horizontal(|ui| {
                for style in CursorStyle::ALL {
                    ui.selectable_value(&mut settings.cursor_style, style, style_name(style));
                }
            });
            ui.end_row();

            let cursor = format!("{:.1} px", settings.cursor_width);
            // A block is as wide as its character: only a bar or an underline has a width.
            let has_width = settings.cursor_style != CursorStyle::Block;
            slider_row(
                ui,
                "Cursor width",
                &mut settings.cursor_width,
                Settings::CURSOR_WIDTHS,
                0.5,
                cursor,
                has_width,
            );
        });

    ui.add_space(12.0);
    sample(ui, *settings);
    ui.add_space(12.0);

    let reset = Button::new("Reset to Defaults");
    if ui
        .add_enabled(*settings != Settings::default(), reset)
        .clicked()
    {
        *settings = Settings::default();
    }
}

/// One row of the grid: the name, a slider named after it for screen readers, the value.
fn slider_row(
    ui: &mut Ui,
    name: &str,
    value: &mut f32,
    range: RangeInclusive<f32>,
    step: f64,
    shown: String,
    enabled: bool,
) {
    let label = ui.add_enabled(enabled, egui::Label::new(name));
    let slider = Slider::new(value, range).step_by(step).show_value(false);
    ui.add_enabled(enabled, slider).labelled_by(label.id);
    ui.add_enabled(enabled, egui::Label::new(shown));
    ui.end_row();
}

/// Name of a cursor style, with the character it looks like.
fn style_name(style: CursorStyle) -> &'static str {
    match style {
        CursorStyle::Bar => "Bar  |",
        CursorStyle::Underline => "Underline  _",
        CursorStyle::Block => "Block",
    }
}

/// A line of text at the chosen size, with the chosen cursor before its last word.
fn sample(ui: &mut Ui, settings: Settings) {
    let palette = theme::palette(ui.ctx().theme());
    let galley = ui.painter().layout_no_wrap(
        SAMPLE.to_owned(),
        FontId::proportional(settings.font_size),
        palette.text,
    );
    let padding = vec2(12.0, 10.0);
    let size = vec2(ui.available_width(), galley.size().y + 2.0 * padding.y);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 8.0, palette.code_background);
    let text_pos = rect.left_top() + padding;
    let place = cursor::place(
        &galley,
        CCursor::new(CharIndex(SAMPLE_CURSOR)),
        settings.font_size,
    );
    painter.galley(text_pos, galley, palette.text);
    cursor::paint(
        &painter,
        cursor::translated(place, text_pos),
        settings.cursor_style,
        settings.cursor_width,
        palette.accent,
    );
}

#[cfg(test)]
mod tests {
    use egui_kittest::{Harness, kittest::Queryable as _};

    use super::*;

    #[test]
    fn reset_restores_the_defaults() {
        let changed = Settings {
            font_size: 20.0,
            cursor_width: 4.0,
            cursor_style: rusty_marko_core::models::CursorStyle::Block,
        };
        let mut harness = Harness::new_ui_state(contents, changed);
        harness.get_by_label("Reset to Defaults").click();
        harness.run();
        assert_eq!(*harness.state(), Settings::default());
    }

    #[test]
    fn choosing_a_style_changes_the_cursor() {
        let mut harness = Harness::new_ui_state(contents, Settings::default());
        harness.get_by_label("Block").click();
        harness.run();
        assert_eq!(harness.state().cursor_style, CursorStyle::Block);
        harness.get_by_label("Underline  _").click();
        harness.run();
        assert_eq!(harness.state().cursor_style, CursorStyle::Underline);
    }

    #[test]
    fn sample_cursor_sits_before_the_last_word() {
        assert_eq!(&SAMPLE[SAMPLE_CURSOR..], "fox");
    }
}
