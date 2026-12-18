//! The app menu: every command, grouped as File, Edit and View.
//!
//! Items whose feature does not exist yet are disabled placeholders
//! (see `docs/roadmap.md`).

use eframe::egui::{Atoms, Button, KeyboardShortcut, ThemePreference, Ui};

use super::icons::{self, labeled};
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

/// The whole menu as submenus, for the toolbar's "more" button.
pub fn show_all(ui: &mut Ui, state: MenuState, action: &mut Option<Action>) {
    ui.menu_button(labeled(Some(icons::FILE_MENU), "File"), |ui| {
        file_menu(ui, action)
    });
    ui.menu_button(labeled(Some(icons::EDIT_MENU), "Edit"), |ui| {
        edit_menu(ui, state, action)
    });
    ui.menu_button(labeled(Some(icons::VIEW_MENU), "View"), |ui| {
        view_menu(ui, state, action)
    });
    ui.separator();
    if item(
        ui,
        labeled(Some(icons::SETTINGS), "Settings…"),
        shortcuts::SETTINGS,
        true,
    ) {
        *action = Some(Action::OpenSettings);
    }
}

fn file_menu(ui: &mut Ui, action: &mut Option<Action>) {
    for (label, shortcut, command) in [
        (
            labeled(Some(icons::NEW), "New"),
            shortcuts::NEW,
            Action::New,
        ),
        (
            labeled(Some(icons::OPEN), "Open…"),
            shortcuts::OPEN,
            Action::Open,
        ),
        (
            labeled(Some(icons::SAVE), "Save"),
            shortcuts::SAVE,
            Action::Save,
        ),
        (
            labeled(None, "Save As…"),
            shortcuts::SAVE_AS,
            Action::SaveAs,
        ),
    ] {
        if command == Action::Save {
            ui.separator();
        }
        if item(ui, label, shortcut, true) {
            *action = Some(command);
        }
    }
    ui.separator();
    if item(ui, labeled(None, "Quit"), shortcuts::QUIT, true) {
        *action = Some(Action::Quit);
    }
}

fn edit_menu(ui: &mut Ui, state: MenuState, action: &mut Option<Action>) {
    if item(
        ui,
        labeled(Some(icons::UNDO), "Undo"),
        shortcuts::UNDO,
        state.can_undo,
    ) {
        *action = Some(Action::Undo);
    }
    if item(
        ui,
        labeled(Some(icons::REDO), "Redo"),
        shortcuts::REDO,
        state.can_redo,
    ) {
        *action = Some(Action::Redo);
    }
    ui.separator();
    placeholder(ui, labeled(None, "Cut"), shortcuts::CUT);
    placeholder(ui, labeled(None, "Copy"), shortcuts::COPY);
    placeholder(ui, labeled(None, "Paste"), shortcuts::PASTE);
    ui.separator();
    placeholder(ui, labeled(None, "Select All"), shortcuts::SELECT_ALL);
}

fn view_menu(ui: &mut Ui, state: MenuState, action: &mut Option<Action>) {
    ui.menu_button(labeled(Some(icons::THEME), "Theme"), theme_menu);
    ui.separator();
    ui.menu_button(labeled(Some(icons::TEXT_WIDTH), "Text Width"), |ui| {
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
    let mut sidebar = state.view.show_sidebar;
    if ui
        .checkbox(&mut sidebar, labeled(Some(icons::SIDEBAR), "Show Sidebar"))
        .changed()
    {
        *action = Some(Action::ToggleSidebar);
    }
    let mut outline = state.view.show_outline;
    if ui
        .checkbox(&mut outline, labeled(Some(icons::OUTLINE), "Show Outline"))
        .changed()
    {
        *action = Some(Action::ToggleOutline);
    }
    let mut show = state.view.show_syntax;
    if ui
        .checkbox(
            &mut show,
            labeled(Some(icons::SYNTAX), "Show Markdown Syntax"),
        )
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
fn item(ui: &mut Ui, label: Atoms<'_>, shortcut: KeyboardShortcut, enabled: bool) -> bool {
    let button = Button::new(label).shortcut_text(ui.ctx().format_shortcut(&shortcut));
    ui.add_enabled(enabled, button).clicked()
}

/// Adds a disabled item for a feature that does not exist yet.
fn placeholder(ui: &mut Ui, label: Atoms<'_>, shortcut: KeyboardShortcut) {
    item(ui, label, shortcut, false);
}
