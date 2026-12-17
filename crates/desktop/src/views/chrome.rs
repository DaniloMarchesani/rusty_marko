//! Window chrome shared by the panels: header height, icon buttons, and on macOS the
//! integration with the system title bar.
//!
//! On macOS the window content extends under the title bar: the panels' header rows act as the
//! title bar (dragging moves the window, double-clicking zooms it) and the system's
//! close/minimize/zoom buttons are placed in the top-left corner.

use eframe::egui::{
    self, CornerRadius, FontFamily, FontId, Frame, KeyboardShortcut, Margin, Rangef, Rect,
    Response, Sense, Shadow, Stroke, Ui, ViewportCommand, WidgetInfo, vec2,
};

/// Height of the header row at the top of every panel.
pub const HEADER_HEIGHT: f32 = 40.0;
/// Distance of the macOS close button from the window's left edge.
const WINDOW_BUTTONS_MARGIN: f32 = 14.0;
/// Size of an icon button: square, so the space around every icon is the same.
pub const BUTTON_SIZE: egui::Vec2 = vec2(30.0, 30.0);
/// Corner radius of an icon button's background.
const BUTTON_RADIUS: u8 = 6;
/// Icon glyph size in buttons.
pub const ICON_SIZE: f32 = 16.5;

/// Space between a floating panel and what surrounds it.
pub const FLOAT_GAP: i8 = 8;
/// Corner radius of a floating panel.
const FLOAT_RADIUS: u8 = 12;

/// The frame of a side panel floating above the page: a rounded card with a soft shadow,
/// clear of the window's top strip (which holds the macOS window buttons) and of its edges.
/// `left` and `right` are the gaps on each side, so a panel can sit flush against another.
pub fn floating_card(palette: &super::theme::Palette, left: i8, right: i8) -> Frame {
    let header = HEADER_HEIGHT as i8;
    Frame::NONE
        .fill(palette.sidebar)
        .stroke(Stroke::new(1.0, palette.border))
        .corner_radius(CornerRadius::same(FLOAT_RADIUS))
        .shadow(Shadow {
            offset: [0, 4],
            blur: 16,
            spread: 0,
            color: palette.shadow,
        })
        .inner_margin(Margin::symmetric(8, 6))
        .outer_margin(Margin {
            left,
            right,
            top: header,
            bottom: FLOAT_GAP,
        })
}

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

/// A flat, square icon button with a tooltip naming it (and its shortcut).
///
/// Drawn by hand rather than with [`egui::Button`]: the glyph is centered on its visible shape, so
/// every icon has the same space on all four sides whatever its font metrics. When
/// `selected`, the icon takes the accent color on a quiet gray square.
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
    let (rect, response) = ui.allocate_exact_size(BUTTON_SIZE, Sense::click());
    // The glyph is the button's label for accessibility (and for UI tests): the tooltip only
    // shows on hover.
    response.widget_info(|| WidgetInfo::selected(egui::Role::Button, true, selected, glyph));
    if ui.is_rect_visible(rect) {
        let visuals = ui.visuals();
        let background = if response.is_pointer_button_down_on() {
            Some(visuals.widgets.active.weak_bg_fill)
        } else if response.hovered() || selected {
            Some(visuals.widgets.hovered.weak_bg_fill)
        } else {
            None
        };
        let color = if selected {
            visuals.hyperlink_color
        } else if response.hovered() {
            visuals.text_color()
        } else {
            visuals.weak_text_color()
        };
        let painter = ui.painter();
        if let Some(fill) = background {
            painter.rect_filled(rect, CornerRadius::same(BUTTON_RADIUS), fill);
        }
        let font = FontId::new(ICON_SIZE, FontFamily::Name(super::theme::ICONS.into()));
        let galley = painter.layout_no_wrap(glyph.to_owned(), font, color);
        // Center what is drawn, not the line box: the font's ascent and descent differ.
        let offset = rect.center() - galley.mesh_bounds.center();
        painter.galley(offset.to_pos2(), galley, color);
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tip)
}
