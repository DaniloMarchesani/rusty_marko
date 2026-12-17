//! Window chrome shared by the panels: header height, icon buttons, and on macOS the
//! integration with the system title bar.
//!
//! On macOS the window content extends under the title bar: the panels' header rows act as the
//! title bar (dragging moves the window, double-clicking zooms it) and the system's
//! close/minimize/zoom buttons are placed in the top-left corner.

use eframe::egui::{
    self, Button, KeyboardShortcut, Rangef, Rect, Response, RichText, Sense, Ui, ViewportCommand,
    vec2,
};

use super::icons;

/// Height of the header row at the top of every panel.
pub const HEADER_HEIGHT: f32 = 40.0;
/// Room taken by the macOS window buttons, from the window's left edge.
pub const WINDOW_BUTTONS_WIDTH: f32 = 78.0;
/// Distance of the macOS close button from the window's left edge.
const WINDOW_BUTTONS_MARGIN: f32 = 14.0;
/// Size of an icon button.
const BUTTON_SIZE: egui::Vec2 = vec2(28.0, 26.0);
/// Icon glyph size in buttons.
pub const ICON_SIZE: f32 = 16.5;

/// Whether the window draws its own title bar instead of the system one.
pub const fn replaces_title_bar() -> bool {
    cfg!(target_os = "macos")
}

/// Puts the macOS window buttons in the header row. Call every frame; no-op elsewhere.
pub fn place_window_buttons(ui: &Ui, frame: &eframe::Frame) {
    if replaces_title_bar() {
        frame.set_traffic_lights_position(
            ui.ctx(),
            Rangef::new(0.0, HEADER_HEIGHT),
            WINDOW_BUTTONS_MARGIN,
        );
    }
}

/// Makes `rect` behave like a title bar: drag to move the window, double-click to zoom.
/// Call before adding the widgets inside it, so they keep their own clicks.
pub fn title_bar_area(ui: &Ui, rect: Rect, id_salt: &str) {
    if !replaces_title_bar() {
        return;
    }
    let response = ui.interact(rect, ui.scope_id().with(id_salt), Sense::click_and_drag());
    if response.drag_started() {
        ui.send_viewport_cmd(ViewportCommand::StartDrag);
    }
    if response.double_clicked() {
        let maximized = ui.input(|input| input.viewport().maximized.unwrap_or(false));
        ui.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
    }
}

/// An icon in the size used by buttons.
pub fn icon_text(glyph: &str) -> RichText {
    icons::icon(glyph, ICON_SIZE)
}

/// A flat icon button with a tooltip naming it (and its shortcut).
pub fn icon_button(
    ui: &mut Ui,
    glyph: &str,
    tip: &str,
    shortcut: Option<KeyboardShortcut>,
    selected: bool,
) -> Response {
    let tip = match shortcut {
        Some(shortcut) => format!("{tip}  {}", ui.ctx().format_shortcut(&shortcut)),
        None => tip.to_owned(),
    };
    // On: accent icon on a quiet gray background. Off: a muted icon.
    let text = if selected {
        icon_text(glyph).color(ui.visuals().hyperlink_color)
    } else {
        icon_text(glyph).weak()
    };
    let button = Button::new(text).min_size(BUTTON_SIZE).selected(selected);
    let response = ui
        .scope(|ui| {
            let visuals = ui.visuals_mut();
            visuals.selection.bg_fill = visuals.widgets.hovered.weak_bg_fill;
            ui.add(button)
        })
        .inner;
    response.on_hover_text(tip)
}
