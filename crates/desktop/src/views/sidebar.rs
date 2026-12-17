//! The left side panel: the file explorer of the open document's folder.

use eframe::egui::{self, Align, Button, Frame, Layout, Margin, RichText, Stroke, Ui};

use super::{chrome, icons, theme};
use crate::state::action::Action;

/// Width of the side panel, ribbon excluded.
pub const WIDTH: f32 = 240.0;

/// What the side panel shows.
#[derive(Debug, Clone, Copy)]
pub struct SidebarState<'a> {
    /// Name of the folder holding the open document, if it has been saved.
    pub folder_name: Option<&'a str>,
    /// Name of the open document.
    pub document_name: &'a str,
}

/// Shows the side panel and returns the command chosen, if any.
pub fn show(ui: &mut Ui, state: SidebarState<'_>) -> Option<Action> {
    let palette = theme::palette(ui.ctx().theme());
    let mut action = None;
    let frame = Frame::NONE.fill(palette.sidebar).inner_margin(Margin {
        left: 8,
        right: 8,
        top: 0,
        bottom: 8,
    });
    egui::Panel::left("sidebar")
        .frame(frame)
        .exact_size(WIDTH)
        .resizable(false)
        .show_separator_line(false)
        .show(ui, |ui| {
            let rect = ui.max_rect().expand2(egui::vec2(8.0, 0.0));
            let header = rect.with_max_y(rect.top() + chrome::HEADER_HEIGHT);
            chrome::title_bar_area(ui, header, "sidebar_header");
            ui.painter().vline(
                rect.right() - 0.5,
                rect.y_range(),
                Stroke::new(1.0, palette.border),
            );

            // Header row: the collapse button sits at its right end, clear of the window
            // buttons that macOS draws on its left.
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), chrome::HEADER_HEIGHT),
                Layout::right_to_left(Align::Center),
                |ui| {
                    if chrome::icon_button(ui, icons::SIDEBAR, "Hide Sidebar", None, false)
                        .clicked()
                    {
                        action = Some(Action::ToggleSidebar);
                    }
                },
            );

            // Quiet selection, as in file lists: a gray row, not the accent color.
            let selection = &mut ui.visuals_mut().selection;
            selection.bg_fill = palette.hover;
            selection.stroke.color = palette.text;

            ui.add_space(6.0);
            section_title(ui, state.folder_name.unwrap_or("No folder"));
            ui.add_space(2.0);
            let item = icons::labeled(Some(icons::DOCUMENT), state.document_name);
            ui.add(Button::selectable(true, item).truncate());
        });
    action
}

/// A small, muted, upper-case title above a group of items.
fn section_title(ui: &mut Ui, title: &str) {
    ui.label(RichText::new(title.to_uppercase()).small().strong().weak());
}
