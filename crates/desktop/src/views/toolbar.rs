//! The bar at the top of the window: icon buttons, the document name, and every other
//! command behind the "more" button.
//!
//! On macOS the window has no separate title bar: the toolbar takes its place, the system's
//! close/minimize/zoom buttons sit at its left, and dragging it moves the window.

use eframe::egui::{
    self, Align, Align2, Button, FontFamily, FontId, Frame, KeyboardShortcut, Layout, Margin,
    RichText, Sense, Theme, ThemePreference, Ui, ViewportCommand, vec2,
};

use super::{
    icons,
    menu::{self, MenuState},
    theme,
};
use crate::{platform::shortcuts, state::action::Action};

/// Height of the toolbar, in points.
pub const HEIGHT: f32 = 46.0;

/// Room left for the macOS window buttons.
const MACOS_WINDOW_BUTTONS_WIDTH: f32 = 72.0;
/// Distance of the macOS close button from the window's left edge.
const MACOS_WINDOW_BUTTONS_MARGIN: f32 = 16.0;
/// Size of an icon button.
const BUTTON_SIZE: egui::Vec2 = vec2(30.0, 28.0);
/// Icon glyph size.
const ICON_SIZE: f32 = 17.0;
/// Space between groups of buttons.
const GROUP_GAP: f32 = 10.0;

/// What the toolbar shows.
#[derive(Debug, Clone, Copy)]
pub struct ToolbarState<'a> {
    pub menu: MenuState,
    /// Name of the open document.
    pub document_name: &'a str,
    /// Whether the document has unsaved changes.
    pub modified: bool,
}

/// Whether the window draws its own title bar (the toolbar) instead of the system one.
pub const fn replaces_title_bar() -> bool {
    cfg!(target_os = "macos")
}

/// Shows the toolbar and returns the command chosen, if any.
pub fn show(ui: &mut Ui, frame: &eframe::Frame, state: ToolbarState<'_>) -> Option<Action> {
    let mut action = None;
    let panel_frame = Frame::side_top_panel(ui.style()).inner_margin(Margin::symmetric(10, 0));
    egui::Panel::top("toolbar")
        .frame(panel_frame)
        .exact_size(HEIGHT)
        .show(ui, |ui| {
            let bar = ui.max_rect();
            if replaces_title_bar() {
                frame.set_traffic_lights_position(
                    ui.ctx(),
                    bar.y_range(),
                    MACOS_WINDOW_BUTTONS_MARGIN,
                );
                move_window_by_dragging(ui, bar);
            }
            document_title(ui, bar, state);

            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                if replaces_title_bar() {
                    ui.add_space(MACOS_WINDOW_BUTTONS_WIDTH);
                }
                let buttons = [
                    (icons::NEW, "New", shortcuts::NEW, Action::New),
                    (icons::OPEN, "Open…", shortcuts::OPEN, Action::Open),
                    (icons::SAVE, "Save", shortcuts::SAVE, Action::Save),
                ];
                for (icon, tip, shortcut, command) in buttons {
                    if icon_button(ui, icon, tip, Some(shortcut), true, false) {
                        action = Some(command);
                    }
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let more = ui.menu_button(icon_text(icons::MORE), |ui| {
                        menu::show_all(ui, state.menu, &mut action);
                    });
                    more.response.on_hover_text("More");

                    theme_toggle(ui);
                    let syntax_tip = "Show Markdown Syntax";
                    let syntax_on = state.menu.view.show_syntax;
                    if icon_button(ui, icons::SYNTAX, syntax_tip, None, true, syntax_on) {
                        action = Some(Action::ToggleSyntax);
                    }

                    ui.add_space(GROUP_GAP);
                    let menu = state.menu;
                    if icon_button(
                        ui,
                        icons::REDO,
                        "Redo",
                        Some(shortcuts::REDO),
                        menu.can_redo,
                        false,
                    ) {
                        action = Some(Action::Redo);
                    }
                    if icon_button(
                        ui,
                        icons::UNDO,
                        "Undo",
                        Some(shortcuts::UNDO),
                        menu.can_undo,
                        false,
                    ) {
                        action = Some(Action::Undo);
                    }
                });
            });
        });
    action
}

/// The document's name, centered in the whole bar, with a quiet "Edited" when modified.
fn document_title(ui: &Ui, bar: egui::Rect, state: ToolbarState<'_>) {
    let palette = theme::palette(ui.ctx().theme());
    let painter = ui.painter();
    let name = painter.layout_no_wrap(
        state.document_name.to_owned(),
        FontId::new(13.5, FontFamily::Name(theme::SEMIBOLD.into())),
        palette.text,
    );
    let edited = state.modified.then(|| {
        painter.layout_no_wrap(
            "Edited".to_owned(),
            FontId::proportional(12.5),
            palette.text_muted,
        )
    });
    let gap = 8.0;
    let total = name.size().x + edited.as_ref().map_or(0.0, |e| gap + e.size().x);
    let left = bar.center().x - total / 2.0;
    let name_rect = Align2::LEFT_CENTER.anchor_size(egui::pos2(left, bar.center().y), name.size());
    let after_name = name_rect.right() + gap;
    painter.galley(name_rect.min, name, palette.text);
    if let Some(edited) = edited {
        let rect =
            Align2::LEFT_CENTER.anchor_size(egui::pos2(after_name, bar.center().y), edited.size());
        painter.galley(rect.min, edited, palette.text_muted);
    }
}

/// Dragging the empty part of the bar moves the window; double-clicking it zooms, as with a
/// native title bar. Must run before the buttons are added so they take precedence.
fn move_window_by_dragging(ui: &Ui, bar: egui::Rect) {
    let response = ui.interact(
        bar,
        ui.scope_id().with("title_bar"),
        Sense::click_and_drag(),
    );
    if response.drag_started() {
        ui.send_viewport_cmd(ViewportCommand::StartDrag);
    }
    if response.double_clicked() {
        let maximized = ui.input(|input| input.viewport().maximized.unwrap_or(false));
        ui.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
    }
}

/// Switches between light and dark; the icon shows the theme it switches to.
fn theme_toggle(ui: &mut Ui) {
    let (icon, tip, next) = match ui.ctx().theme() {
        Theme::Light => (icons::DARK, "Dark Theme", ThemePreference::Dark),
        Theme::Dark => (icons::LIGHT, "Light Theme", ThemePreference::Light),
    };
    if icon_button(ui, icon, tip, None, true, false) {
        ui.ctx().set_theme(next);
    }
}

fn icon_text(glyph: &str) -> RichText {
    icons::icon(glyph, ICON_SIZE)
}

/// A flat icon button with a tooltip (and its shortcut); returns whether it was clicked.
fn icon_button(
    ui: &mut Ui,
    icon: &str,
    tip: &str,
    shortcut: Option<KeyboardShortcut>,
    enabled: bool,
    selected: bool,
) -> bool {
    let tip = match shortcut {
        Some(shortcut) => format!("{tip}  {}", ui.ctx().format_shortcut(&shortcut)),
        None => tip.to_owned(),
    };
    let button = Button::new(icon_text(icon))
        .min_size(BUTTON_SIZE)
        .selected(selected);
    ui.add_enabled(enabled, button)
        .on_hover_text(tip)
        .on_disabled_hover_text("Nothing to do")
        .clicked()
}
