//! The main writing area: a centered text column that fills the window.

use std::sync::Arc;

use eframe::egui::{
    self, FontId, Frame, Galley, Id, Margin, RichText, ScrollArea, TextBuffer, TextEdit, Ui,
    text::{CCursor, CCursorRange, CharIndex},
    text_edit::TextEditState,
};

use crate::{
    editor::Buffer,
    markdown::HighlightCache,
    ui::{
        render::{self, RenderOptions},
        theme,
    },
};

/// Widest the text column gets, so lines stay comfortable to read on wide windows.
const MAX_COLUMN_WIDTH: f32 = 760.0;
/// Smallest gap between the text and the window edges.
const MIN_SIDE_GAP: f32 = 24.0;
/// Space above the first line and below the last one.
const VERTICAL_PADDING: i8 = 32;

/// What the app asks of the editor for this frame.
#[derive(Debug, Clone, Copy, Default)]
pub struct EditorRequest {
    /// Take keyboard focus.
    pub focus: bool,
    /// Move the cursor to this character index (e.g. after undo).
    pub cursor: Option<usize>,
    /// Hide Markdown syntax except on the cursor line.
    pub hide_markers: bool,
    /// Where the cursor was last seen, as a character index; decides which line is revealed.
    pub last_cursor: usize,
}

/// What happened in the editor during this frame.
#[derive(Debug, Clone, Copy, Default)]
pub struct EditorOutput {
    /// The user changed the text.
    pub changed: bool,
    /// Cursor position as a character index, if the editor has a cursor.
    pub cursor: Option<usize>,
}

/// Shows the editor in the central panel, rendering Markdown live.
pub fn show(
    ui: &mut Ui,
    buffer: &mut Buffer,
    cache: &mut HighlightCache,
    request: EditorRequest,
) -> EditorOutput {
    let frame = Frame::central_panel(ui.style()).inner_margin(0);
    egui::CentralPanel::default()
        .frame(frame)
        .show(ui, |ui| text_column(ui, buffer, cache, request))
        .inner
}

fn text_column(
    ui: &mut Ui,
    buffer: &mut Buffer,
    cache: &mut HighlightCache,
    request: EditorRequest,
) -> EditorOutput {
    let palette = theme::palette(ui.ctx().theme());
    let mut layouter = |ui: &Ui, text: &dyn TextBuffer, wrap_width: f32| -> Arc<Galley> {
        let text = text.as_str();
        let options = RenderOptions {
            hide_markers: request.hide_markers,
            cursor: Some(byte_offset(text, request.last_cursor)),
        };
        let mut job = render::layout_job(text, cache.get(text), palette, options);
        job.wrap.max_width = wrap_width;
        ui.fonts_mut(|fonts| fonts.layout_job(job))
    };

    let id = Id::unique("editor");
    if let Some(cursor) = request.cursor {
        move_cursor(ui.ctx(), id, cursor);
    }

    // Read before the scroll area: inside it the available height is unbounded.
    let viewport_height = ui.available_height();

    ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            let (side_gap, width) = column_layout(ui.available_width());
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.add_space(side_gap);

                let output = TextEdit::multiline(buffer.text_mut())
                    .id(id)
                    .frame(Frame::NONE)
                    .margin(Margin::symmetric(0, VERTICAL_PADDING))
                    .font(FontId::proportional(theme::EDITOR_FONT_SIZE))
                    .layouter(&mut layouter)
                    .hint_text(RichText::new("Start writing…").weak())
                    .desired_width(width)
                    // Fill the viewport so a click anywhere below the text still focuses it.
                    .min_size(egui::vec2(width, viewport_height))
                    .lock_focus(true)
                    .show(ui);

                if request.focus {
                    output.response.request_focus();
                }
                EditorOutput {
                    changed: output.response.changed(),
                    cursor: output.cursor_range.map(|range| range.primary.index.0),
                }
            })
            .inner
        })
        .inner
}

/// Places the editor's cursor at a character index before it is drawn.
fn move_cursor(ctx: &egui::Context, id: Id, cursor: usize) {
    let mut state = TextEditState::load(ctx, id).unwrap_or_default();
    let position = CCursor::new(CharIndex(cursor));
    state
        .cursor
        .set_char_range(Some(CCursorRange::one(position)));
    state.store(ctx, id);
}

/// Byte offset of character index `char_index`, clamped to the end of the text.
fn byte_offset(text: &str, char_index: usize) -> usize {
    text.char_indices()
        .nth(char_index)
        .map_or(text.len(), |(byte, _)| byte)
}

/// Splits the available width into the left gap and the text column width.
fn column_layout(available_width: f32) -> (f32, f32) {
    let width = (available_width - 2.0 * MIN_SIDE_GAP).clamp(0.0, MAX_COLUMN_WIDTH);
    let side_gap = ((available_width - width) / 2.0).max(0.0);
    (side_gap, width)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrow_window_keeps_minimum_gaps() {
        assert_eq!(
            column_layout(600.0),
            (MIN_SIDE_GAP, 600.0 - 2.0 * MIN_SIDE_GAP)
        );
    }

    #[test]
    fn wide_window_centers_a_capped_column() {
        assert_eq!(column_layout(1760.0), (500.0, MAX_COLUMN_WIDTH));
    }

    #[test]
    fn byte_offsets_account_for_multibyte_characters() {
        assert_eq!(byte_offset("aè☕b", 0), 0);
        assert_eq!(byte_offset("aè☕b", 2), 3);
        assert_eq!(byte_offset("aè☕b", 3), 6);
        assert_eq!(byte_offset("aè☕b", 99), 7);
    }

    #[test]
    fn tiny_window_never_goes_negative() {
        let (side_gap, width) = column_layout(10.0);
        assert!(side_gap >= 0.0 && width >= 0.0);
    }
}
