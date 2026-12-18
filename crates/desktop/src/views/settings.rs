//! The Settings window: the user's preferences, applied as soon as they change.

use std::ops::RangeInclusive;

use eframe::egui::{
    self, Align2, Button, Context, FontId, Grid, Key, RichText, Sense, Slider, Stroke, Ui, vec2,
};
use rusty_marko_core::models::Settings;

use super::theme;

/// Width of the window's content.
const WIDTH: f32 = 420.0;
/// Width of the sliders' tracks.
const SLIDER_WIDTH: f32 = 170.0;
/// Sample shown under the controls, at the chosen size and with the chosen cursor.
const SAMPLE: &str = "The quick brown fox";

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
            );
            let cursor = format!("{:.1} px", settings.cursor_width);
            slider_row(
                ui,
                "Cursor width",
                &mut settings.cursor_width,
                Settings::CURSOR_WIDTHS,
                0.5,
                cursor,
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
) {
    let label = ui.label(name);
    ui.add(Slider::new(value, range).step_by(step).show_value(false))
        .labelled_by(label.id);
    ui.label(shown);
    ui.end_row();
}

/// A line of text at the chosen size, followed by a cursor of the chosen width.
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
    let cursor_x = text_pos.x + galley.size().x + 2.0;
    let height = galley.size().y;
    painter.galley(text_pos, galley, palette.text);
    painter.line_segment(
        [
            egui::pos2(cursor_x, text_pos.y),
            egui::pos2(cursor_x, text_pos.y + height),
        ],
        Stroke::new(settings.cursor_width, palette.accent),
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
        };
        let mut harness = Harness::new_ui_state(contents, changed);
        harness.get_by_label("Reset to Defaults").click();
        harness.run();
        assert_eq!(*harness.state(), Settings::default());
    }
}
