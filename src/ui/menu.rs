//! Top menu bar.
//!
//! Most items are disabled placeholders until the features behind them exist
//! (see `docs/roadmap.md`); their shortcuts are only displayed for now.

use eframe::egui::{
    self, Button, Frame, Key, KeyboardShortcut, Margin, Modifiers, ThemePreference, Ui,
};

/// Shows the menu bar in a panel at the top of the window.
pub fn show(ui: &mut Ui) {
    let frame = Frame::side_top_panel(ui.style()).inner_margin(Margin::symmetric(8, 4));
    egui::Panel::top("menu_bar").frame(frame).show(ui, |ui| {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("File", file_menu);
            ui.menu_button("Edit", edit_menu);
            ui.menu_button("View", view_menu);
        });
    });
}

fn file_menu(ui: &mut Ui) {
    placeholder(ui, "New", Some(command(Key::N)));
    placeholder(ui, "Open…", Some(command(Key::O)));
    ui.separator();
    placeholder(ui, "Save", Some(command(Key::S)));
    placeholder(ui, "Save As…", Some(command_shift(Key::S)));
    ui.separator();
    let quit = Button::new("Quit").shortcut_text(ui.ctx().format_shortcut(&command(Key::Q)));
    if ui.add(quit).clicked() {
        ui.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

fn edit_menu(ui: &mut Ui) {
    placeholder(ui, "Undo", Some(command(Key::Z)));
    placeholder(ui, "Redo", Some(command_shift(Key::Z)));
    ui.separator();
    placeholder(ui, "Cut", Some(command(Key::X)));
    placeholder(ui, "Copy", Some(command(Key::C)));
    placeholder(ui, "Paste", Some(command(Key::V)));
    ui.separator();
    placeholder(ui, "Select All", Some(command(Key::A)));
}

fn view_menu(ui: &mut Ui) {
    ui.menu_button("Theme", theme_menu);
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

/// Adds a disabled menu item, optionally showing its future shortcut.
fn placeholder(ui: &mut Ui, label: &str, shortcut: Option<KeyboardShortcut>) {
    let mut button = Button::new(label);
    if let Some(shortcut) = shortcut {
        button = button.shortcut_text(ui.ctx().format_shortcut(&shortcut));
    }
    ui.add_enabled(false, button);
}

/// `Cmd` on macOS, `Ctrl` elsewhere, plus `key`.
fn command(key: Key) -> KeyboardShortcut {
    KeyboardShortcut::new(Modifiers::COMMAND, key)
}

/// `Cmd+Shift` on macOS, `Ctrl+Shift` elsewhere, plus `key`.
fn command_shift(key: Key) -> KeyboardShortcut {
    KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, key)
}
