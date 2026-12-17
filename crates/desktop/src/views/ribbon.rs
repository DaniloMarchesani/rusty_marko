//! The ribbon: a thin column of icons on the window's left edge, always visible.

use eframe::egui::{self, Align, Frame, Layout, Margin, Stroke, Theme, ThemePreference, Ui};

use super::{chrome, icons, theme};
use crate::{platform::shortcuts, state::action::Action};

/// Width of the ribbon.
pub const WIDTH: f32 = 44.0;

/// Shows the ribbon and returns the command chosen, if any.
pub fn show(ui: &mut Ui) -> Option<Action> {
    let palette = theme::palette(ui.ctx().theme());
    let mut action = None;
    let frame = Frame::NONE
        .fill(palette.sidebar)
        .inner_margin(Margin::symmetric(0, 8));
    egui::Panel::left("ribbon")
        .frame(frame)
        .exact_size(WIDTH)
        .resizable(false)
        .show_separator_line(false)
        .show(ui, |ui| {
            let rect = ui.max_rect().expand2(egui::vec2(0.0, 8.0));
            let header = rect.with_max_y(rect.top() + chrome::HEADER_HEIGHT);
            chrome::title_bar_area(ui, header, "ribbon_header");
            // The border starts below the header row, which belongs to the title bar.
            ui.painter().vline(
                rect.right() - 0.5,
                header.bottom()..=rect.bottom(),
                Stroke::new(1.0, palette.border),
            );
            ui.add_space(chrome::HEADER_HEIGHT - 8.0 + 6.0);

            ui.with_layout(Layout::top_down(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                let buttons = [
                    (icons::NEW, "New Note", shortcuts::NEW, Action::New),
                    (icons::OPEN, "Open File…", shortcuts::OPEN, Action::Open),
                    (icons::SAVE, "Save", shortcuts::SAVE, Action::Save),
                ];
                for (glyph, tip, shortcut, command) in buttons {
                    if chrome::icon_button(ui, glyph, tip, Some(shortcut), false).clicked() {
                        action = Some(command);
                    }
                }

                ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                    theme_toggle(ui);
                });
            });
        });
    action
}

/// Switches between light and dark; the icon shows the theme it switches to.
fn theme_toggle(ui: &mut Ui) {
    let (glyph, tip, next) = match ui.ctx().theme() {
        Theme::Light => (icons::DARK, "Dark Theme", ThemePreference::Dark),
        Theme::Dark => (icons::LIGHT, "Light Theme", ThemePreference::Light),
    };
    if chrome::icon_button(ui, glyph, tip, None, false).clicked() {
        ui.ctx().set_theme(next);
    }
}
