//! Top menu bar.
//!
//! Items whose feature does not exist yet are disabled placeholders
//! (see `docs/roadmap.md`).

use eframe::egui::{self, Button, Frame, KeyboardShortcut, Margin, ThemePreference, Ui};

use super::icons;
use crate::{
    platform::shortcuts,
    state::{
        action::Action,
        view::{TextWidth, ViewOptions},
    },
};

/// What the menu needs to know to enable or disable its items.
#[derive(Debug, Clone, Copy, Default)]
pub struct MenuState {
    pub can_undo: bool,
    pub can_redo: bool,
    pub view: ViewOptions,
}

/// Shows the menu bar in a panel at the top of the window and returns the chosen command.
pub fn show(ui: &mut Ui, state: MenuState) -> Option<Action> {
    let mut action = None;
    let frame = Frame::side_top_panel(ui.style()).inner_margin(Margin::symmetric(8, 4));
    egui::Panel::top("menu_bar").frame(frame).show(ui, |ui| {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("File", |ui| file_menu(ui, &mut action));
            ui.menu_button("Edit", |ui| edit_menu(ui, state, &mut action));
            ui.menu_button("View", |ui| view_menu(ui, state, &mut action));
        });
    });
    action
}

fn file_menu(ui: &mut Ui, action: &mut Option<Action>) {
    for (label, shortcut, command) in [
        (labeled(icons::NEW, "New"), shortcuts::NEW, Action::New),
        (labeled(icons::OPEN, "Open…"), shortcuts::OPEN, Action::Open),
        (labeled(icons::SAVE, "Save"), shortcuts::SAVE, Action::Save),
        (labeled("", "Save As…"), shortcuts::SAVE_AS, Action::SaveAs),
    ] {
        if command == Action::Save {
            ui.separator();
        }
        if item(ui, &label, shortcut, true) {
            *action = Some(command);
        }
    }
    ui.separator();
    if item(ui, &labeled("", "Quit"), shortcuts::QUIT, true) {
        *action = Some(Action::Quit);
    }
}

fn edit_menu(ui: &mut Ui, state: MenuState, action: &mut Option<Action>) {
    if item(
        ui,
        &labeled(icons::UNDO, "Undo"),
        shortcuts::UNDO,
        state.can_undo,
    ) {
        *action = Some(Action::Undo);
    }
    if item(
        ui,
        &labeled(icons::REDO, "Redo"),
        shortcuts::REDO,
        state.can_redo,
    ) {
        *action = Some(Action::Redo);
    }
    ui.separator();
    placeholder(ui, &labeled("", "Cut"), shortcuts::CUT);
    placeholder(ui, &labeled("", "Copy"), shortcuts::COPY);
    placeholder(ui, &labeled("", "Paste"), shortcuts::PASTE);
    ui.separator();
    placeholder(ui, &labeled("", "Select All"), shortcuts::SELECT_ALL);
}

fn view_menu(ui: &mut Ui, state: MenuState, action: &mut Option<Action>) {
    ui.menu_button(labeled(icons::THEME, "Theme"), theme_menu);
    ui.separator();
    ui.menu_button(labeled(icons::TEXT_WIDTH, "Text Width"), |ui| {
        for width in TextWidth::ALL {
            if ui
                .radio(state.view.text_width == width, width.label())
                .clicked()
            {
                *action = Some(Action::SetTextWidth(width));
            }
        }
    });
    ui.separator();
    let mut show = state.view.show_syntax;
    if ui
        .checkbox(&mut show, labeled(icons::SYNTAX, "Show Markdown Syntax"))
        .on_hover_text("When off, syntax such as # and ** only shows on the line being edited")
        .changed()
    {
        *action = Some(Action::ToggleSyntax);
    }
}

/// Lets the user follow the system theme or force light or dark.
fn theme_menu(ui: &mut Ui) {
    let mut preference = ui.ctx().options(|o| o.theme_preference);
    let before = preference;
    ui.radio_value(&mut preference, ThemePreference::System, "System");
    ui.radio_value(&mut preference, ThemePreference::Light, "Light");
    ui.radio_value(&mut preference, ThemePreference::Dark, "Dark");
    if preference != before {
        ui.ctx().set_theme(preference);
    }
}

/// Adds a menu item showing its shortcut, and returns whether it was clicked.
fn item(ui: &mut Ui, label: &str, shortcut: KeyboardShortcut, enabled: bool) -> bool {
    let button = Button::new(label).shortcut_text(ui.ctx().format_shortcut(&shortcut));
    ui.add_enabled(enabled, button).clicked()
}

/// Adds a disabled item for a feature that does not exist yet.
fn placeholder(ui: &mut Ui, label: &str, shortcut: KeyboardShortcut) {
    item(ui, label, shortcut, false);
}

/// A menu label with an icon in front; items without an icon get a blank of the same width
/// so all labels line up.
fn labeled(icon: &str, label: &str) -> String {
    let icon = if icon.is_empty() { "\u{2003}" } else { icon };
    format!("{icon}  {label}")
}
