//! Top menu bar.
//!
//! Items whose feature does not exist yet are disabled placeholders
//! (see `docs/roadmap.md`).

use eframe::egui::{self, Button, Frame, KeyboardShortcut, Margin, ThemePreference, Ui};

use super::shortcuts;

/// What the menu needs to know to enable or disable its items.
#[derive(Debug, Clone, Copy, Default)]
pub struct MenuState {
    pub can_undo: bool,
    pub can_redo: bool,
    pub hide_markers: bool,
}

/// A command chosen from the menu, for the app to carry out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    New,
    Open,
    Save,
    SaveAs,
    Undo,
    Redo,
    ToggleHideMarkers,
}

/// Shows the menu bar in a panel at the top of the window and returns the chosen command.
pub fn show(ui: &mut Ui, state: MenuState) -> Option<MenuAction> {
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

fn file_menu(ui: &mut Ui, action: &mut Option<MenuAction>) {
    for (label, shortcut, command) in [
        ("New", shortcuts::NEW, MenuAction::New),
        ("Open…", shortcuts::OPEN, MenuAction::Open),
        ("Save", shortcuts::SAVE, MenuAction::Save),
        ("Save As…", shortcuts::SAVE_AS, MenuAction::SaveAs),
    ] {
        if command == MenuAction::Save {
            ui.separator();
        }
        if item(ui, label, shortcut, true) {
            *action = Some(command);
        }
    }
    ui.separator();
    if item(ui, "Quit", shortcuts::QUIT, true) {
        ui.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

fn edit_menu(ui: &mut Ui, state: MenuState, action: &mut Option<MenuAction>) {
    if item(ui, "Undo", shortcuts::UNDO, state.can_undo) {
        *action = Some(MenuAction::Undo);
    }
    if item(ui, "Redo", shortcuts::REDO, state.can_redo) {
        *action = Some(MenuAction::Redo);
    }
    ui.separator();
    placeholder(ui, "Cut", shortcuts::CUT);
    placeholder(ui, "Copy", shortcuts::COPY);
    placeholder(ui, "Paste", shortcuts::PASTE);
    ui.separator();
    placeholder(ui, "Select All", shortcuts::SELECT_ALL);
}

fn view_menu(ui: &mut Ui, state: MenuState, action: &mut Option<MenuAction>) {
    ui.menu_button("Theme", theme_menu);
    ui.separator();
    let mut hide = state.hide_markers;
    if ui
        .checkbox(&mut hide, "Hide Markdown Syntax")
        .on_hover_text("Experimental: show syntax only on the line being edited")
        .changed()
    {
        *action = Some(MenuAction::ToggleHideMarkers);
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
