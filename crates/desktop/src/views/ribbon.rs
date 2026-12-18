//! The ribbon: a thin column of icons on the window's left edge, always visible. It holds
//! every control of the window: panels, files, view options and the full menu.

use eframe::egui::{self, Align, Frame, Layout, Margin, Theme, ThemePreference, Ui};

use super::{
    chrome, icons,
    menu::{self, MenuState},
    theme,
};
use crate::{platform::shortcuts, state::action::Action};

/// Width of the ribbon.
pub const WIDTH: f32 = 44.0;
/// Space between groups of buttons.
const GROUP_GAP: f32 = 10.0;

/// Shows the ribbon and returns the command chosen, if any.
pub fn show(ui: &mut Ui, state: MenuState) -> Option<Action> {
    let palette = theme::palette(ui.ctx().theme());
    let mut action = None;
    let frame = Frame::NONE
        .fill(palette.background)
        .inner_margin(Margin::symmetric(0, 8));
    egui::Panel::left("ribbon")
        .frame(frame)
        .exact_size(WIDTH)
        .resizable(false)
        .show_separator_line(false)
        .show(ui, |ui| {
            ui.add_space(chrome::HEADER_HEIGHT - 8.0);

            ui.with_layout(Layout::top_down(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                let view = state.view;
                let buttons: [(&str, &str, Option<_>, bool, Action); 6] = [
                    (
                        icons::SIDEBAR,
                        if view.show_sidebar {
                            "Hide Sidebar"
                        } else {
                            "Show Sidebar"
                        },
                        None,
                        view.show_sidebar,
                        Action::ToggleSidebar,
                    ),
                    (
                        icons::NEW,
                        "New Note",
                        Some(shortcuts::NEW),
                        false,
                        Action::New,
                    ),
                    (
                        icons::OPEN,
                        "Open File…",
                        Some(shortcuts::OPEN),
                        false,
                        Action::Open,
                    ),
                    (
                        icons::SAVE,
                        "Save",
                        Some(shortcuts::SAVE),
                        false,
                        Action::Save,
                    ),
                    (
                        icons::SYNTAX,
                        "Show Markdown Syntax",
                        None,
                        view.show_syntax,
                        Action::ToggleSyntax,
                    ),
                    (
                        icons::OUTLINE,
                        "Outline",
                        None,
                        view.show_outline,
                        Action::ToggleOutline,
                    ),
                ];
                for (index, (glyph, tip, shortcut, on, command)) in buttons.into_iter().enumerate()
                {
                    if index == 1 || index == 4 {
                        ui.add_space(GROUP_GAP);
                    }
                    if chrome::icon_button(ui, glyph, tip, shortcut, on).clicked() {
                        action = Some(command);
                    }
                }

                ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                    let more = chrome::icon_button(ui, icons::MORE, "Menu", None, false);
                    egui::Popup::menu(&more).show(|ui| {
                        menu::show_all(ui, state, &mut action);
                    });
                    theme_toggle(ui);
                    let settings = chrome::icon_button(
                        ui,
                        icons::SETTINGS,
                        "Settings",
                        Some(shortcuts::SETTINGS),
                        false,
                    );
                    if settings.clicked() {
                        action = Some(Action::OpenSettings);
                    }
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
