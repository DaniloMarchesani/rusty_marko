//! The left side panel: the file explorer.

use std::path::Path;

use eframe::egui::{self, Align, Button, CollapsingHeader, Layout, RichText, ScrollArea, Ui, vec2};
use rusty_marko_storage::folders::{Entry, EntryKind};

use super::{chrome, icons, theme};
use crate::{platform::shortcuts, state::action::Action};

/// Width of the side panel, ribbon excluded.
pub const WIDTH: f32 = 240.0;

/// What the side panel shows.
#[derive(Debug, Clone, Copy)]
pub struct SidebarState<'a> {
    /// Name of the folder shown, if any.
    pub folder_name: Option<&'a str>,
    /// Its documents and subfolders.
    pub entries: &'a [Entry],
    /// The open document, highlighted in the list.
    pub current: Option<&'a Path>,
}

/// Shows the side panel and returns the command chosen, if any.
pub fn show(ui: &mut Ui, state: SidebarState<'_>) -> Option<Action> {
    let palette = theme::palette(ui.ctx().theme());
    let mut action = None;
    // Flush against the ribbon on the left, with a gap on the page side.
    let frame = chrome::floating_card(palette, 0, chrome::FLOAT_GAP);
    egui::Panel::left("sidebar")
        .frame(frame)
        .exact_size(WIDTH)
        .resizable(false)
        .show_separator_line(false)
        .show(ui, |ui| {
            // Top row: the folder's name, and buttons at its right end.
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), chrome::BUTTON_SIZE.y),
                Layout::right_to_left(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let buttons = [
                        (icons::OPEN_FOLDER, "Open Folder…", None, Action::OpenFolder),
                        (icons::NEW, "New Note", Some(shortcuts::NEW), Action::New),
                    ];
                    for (glyph, tip, shortcut, command) in buttons {
                        if chrome::icon_button(ui, glyph, tip, shortcut, false).clicked() {
                            action = Some(command);
                        }
                    }
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.add_space(4.0);
                        section_title(ui, state.folder_name.unwrap_or("No folder"));
                    });
                },
            );

            // Quiet selection, as in file lists: a gray row, not the accent color.
            let selection = &mut ui.visuals_mut().selection;
            selection.bg_fill = palette.hover;
            selection.stroke.color = palette.text;

            ui.add_space(4.0);
            match state.folder_name {
                Some(_) => {
                    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        if state.entries.is_empty() {
                            ui.label(RichText::new("No notes in this folder").weak());
                        }
                        tree(ui, state.entries, state.current, &mut action);
                    });
                }
                None => {
                    ui.add_space(4.0);
                    if ui.button("Open Folder…").clicked() {
                        action = Some(Action::OpenFolder);
                    }
                }
            }
        });
    action
}

/// Folders as collapsible groups (open if they hold the current document), documents as rows.
fn tree(ui: &mut Ui, entries: &[Entry], current: Option<&Path>, action: &mut Option<Action>) {
    for entry in entries {
        match &entry.kind {
            EntryKind::Folder(children) => {
                let holds_current = current.is_some_and(|path| path.starts_with(&entry.path));
                CollapsingHeader::new(RichText::new(&entry.name).color(ui.visuals().text_color()))
                    .id_salt(&entry.path)
                    .default_open(holds_current)
                    .show(ui, |ui| tree(ui, children, current, action));
            }
            EntryKind::Document => {
                let selected = current == Some(entry.path.as_path());
                let row = Button::selectable(selected, document_label(&entry.name))
                    .truncate()
                    .min_size(vec2(ui.available_width(), 26.0));
                let response = ui.add(row);
                if response.clicked() && !selected {
                    *action = Some(Action::OpenPath(entry.path.clone()));
                }
            }
        }
    }
}

/// A document's name as listed: without its Markdown extension, like a note title.
fn document_label(name: &str) -> &str {
    let lower = name.to_ascii_lowercase();
    [".md", ".markdown", ".mdown"]
        .iter()
        .find(|extension| lower.ends_with(*extension))
        .map_or(name, |extension| &name[..name.len() - extension.len()])
}

/// A small, muted, upper-case title above a group of items.
fn section_title(ui: &mut Ui, title: &str) {
    ui.label(RichText::new(title.to_uppercase()).small().strong().weak());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_extensions_are_dropped_from_labels() {
        assert_eq!(document_label("ideas.md"), "ideas");
        assert_eq!(document_label("Plan.MARKDOWN"), "Plan");
        assert_eq!(document_label("todo.txt"), "todo.txt");
        assert_eq!(document_label("md"), "md");
    }
}
