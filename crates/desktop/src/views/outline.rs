//! The right side panel: the document's headings, to see its structure and jump around.

use eframe::egui::{self, Button, Frame, Margin, RichText, ScrollArea, Stroke, Ui, vec2};
use rusty_marko_core::services::OutlineItem;

use super::{chrome, theme};
use crate::state::action::Action;

/// Width of the panel.
pub const WIDTH: f32 = 240.0;
/// Indentation per heading level.
const INDENT: f32 = 14.0;
// Levels are 1-6, so the indentation stays far below `i8::MAX`.

/// What the panel shows.
#[derive(Debug, Clone, Copy)]
pub struct OutlineState<'a> {
    pub items: &'a [OutlineItem],
    /// Character index where each heading starts, matching `items`.
    pub starts: &'a [usize],
    /// The item whose section holds the cursor.
    pub current: Option<usize>,
}

/// Shows the panel and returns the command chosen, if any.
pub fn show(ui: &mut Ui, state: OutlineState<'_>) -> Option<Action> {
    let palette = theme::palette(ui.ctx().theme());
    let mut action = None;
    let frame = Frame::NONE.fill(palette.sidebar).inner_margin(Margin {
        left: 10,
        right: 10,
        top: 0,
        bottom: 8,
    });
    egui::Panel::right("outline")
        .frame(frame)
        .exact_size(WIDTH)
        .resizable(false)
        .show_separator_line(false)
        .show(ui, |ui| {
            let rect = ui.max_rect().expand2(vec2(10.0, 0.0));
            chrome::title_bar_area(
                ui,
                rect.with_max_y(rect.top() + chrome::HEADER_HEIGHT),
                "outline_header",
            );
            ui.painter().vline(
                rect.left() + 0.5,
                rect.y_range(),
                Stroke::new(1.0, palette.border),
            );

            ui.allocate_ui(vec2(ui.available_width(), chrome::HEADER_HEIGHT), |ui| {
                ui.centered_and_justified(|ui| {
                    ui.label(RichText::new("Outline").strong());
                });
            });
            ui.add_space(6.0);

            let selection = &mut ui.visuals_mut().selection;
            selection.bg_fill = palette.hover;
            selection.stroke.color = palette.accent;

            if state.items.is_empty() {
                ui.label(RichText::new("No headings yet").weak());
                return;
            }
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                let base = state.items.iter().map(|item| item.level).min().unwrap_or(1);
                for (index, (item, &start)) in state.items.iter().zip(state.starts).enumerate() {
                    let indent = f32::from(item.level - base) * INDENT;
                    let margin = Margin {
                        left: indent as i8,
                        ..Margin::ZERO
                    };
                    Frame::NONE.inner_margin(margin).show(ui, |ui| {
                        let selected = state.current == Some(index);
                        let title = if item.title.is_empty() {
                            "(untitled)"
                        } else {
                            &item.title
                        };
                        let row = Button::selectable(selected, title)
                            .truncate()
                            .min_size(vec2(ui.available_width(), 24.0));
                        if ui.add(row).clicked() {
                            action = Some(Action::GoTo(start));
                        }
                    });
                }
            });
        });
    action
}
