//! The editor's header row: where the document lives ("folder / file") and view controls.

use eframe::egui::{self, Align, Align2, FontId, Frame, Layout, Margin, Ui, pos2};

use super::{
    chrome, icons,
    menu::{self, MenuState},
    theme,
};
use crate::state::action::Action;

/// What the header shows.
#[derive(Debug, Clone, Copy)]
pub struct HeaderState<'a> {
    pub menu: MenuState,
    /// Folder of the open document, if it has been saved.
    pub folder_name: Option<&'a str>,
    /// Name of the open document.
    pub document_name: &'a str,
    /// Whether the document has unsaved changes.
    pub modified: bool,
    /// Whether the header is the window's top-left corner (side panel hidden).
    pub at_window_corner: bool,
}

/// Shows the header and returns the command chosen, if any.
pub fn show(ui: &mut Ui, state: HeaderState<'_>) -> Option<Action> {
    let mut action = None;
    let palette = theme::palette(ui.ctx().theme());
    let frame = Frame::NONE
        .fill(palette.background)
        .inner_margin(Margin::symmetric(8, 0));
    egui::Panel::top("view_header")
        .frame(frame)
        .exact_size(chrome::HEADER_HEIGHT)
        .show_separator_line(false)
        .show(ui, |ui| {
            let bar = ui.max_rect();
            chrome::title_bar_area(ui, bar.expand2(egui::vec2(8.0, 0.0)), "view_header");
            breadcrumb(ui, bar, state);

            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                if !state.menu.view.show_sidebar {
                    if state.at_window_corner && chrome::replaces_title_bar() {
                        // Clear of the macOS window buttons, which overlap the ribbon.
                        let ribbon_width = super::ribbon::WIDTH;
                        ui.add_space((chrome::WINDOW_BUTTONS_WIDTH - ribbon_width).max(0.0));
                    }
                    if chrome::icon_button(ui, icons::SIDEBAR, "Show Sidebar", None, false)
                        .clicked()
                    {
                        action = Some(Action::ToggleSidebar);
                    }
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let more = ui.menu_button(chrome::icon_text(icons::MORE).weak(), |ui| {
                        menu::show_all(ui, state.menu, &mut action);
                    });
                    more.response.on_hover_text("More");
                    let outline_on = state.menu.view.show_outline;
                    if chrome::icon_button(ui, icons::OUTLINE, "Outline", None, outline_on)
                        .clicked()
                    {
                        action = Some(Action::ToggleOutline);
                    }
                    let syntax_on = state.menu.view.show_syntax;
                    let tip = "Show Markdown Syntax";
                    if chrome::icon_button(ui, icons::SYNTAX, tip, None, syntax_on).clicked() {
                        action = Some(Action::ToggleSyntax);
                    }
                });
            });
        });
    action
}

/// "folder / file" centered in the header; the folder is muted and the file name has a dot
/// after it while there are unsaved changes.
fn breadcrumb(ui: &Ui, bar: egui::Rect, state: HeaderState<'_>) {
    let palette = theme::palette(ui.ctx().theme());
    let painter = ui.painter();
    let font = FontId::proportional(13.5);
    let mut parts = Vec::new();
    if let Some(folder) = state.folder_name {
        parts.push((format!("{folder}  /  "), palette.text_muted));
    }
    parts.push((state.document_name.to_owned(), palette.text));
    if state.modified {
        parts.push(("  ●".to_owned(), palette.text_muted));
    }

    let galleys: Vec<_> = parts
        .into_iter()
        .map(|(text, color)| (painter.layout_no_wrap(text, font.clone(), color), color))
        .collect();
    let total: f32 = galleys.iter().map(|(g, _)| g.size().x).sum();
    let mut x = bar.center().x - total / 2.0;
    for (galley, color) in galleys {
        let rect = Align2::LEFT_CENTER.anchor_size(pos2(x, bar.center().y), galley.size());
        x += galley.size().x;
        painter.galley(rect.min, galley, color);
    }
}
