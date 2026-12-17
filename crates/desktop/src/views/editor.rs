//! The main writing area: a centered text column that fills the window.

use eframe::egui::{
    self, Align2, CornerRadius, FontId, Frame, Galley, Id, Margin, Pos2, Rect, RichText,
    ScrollArea, Shape, TextBuffer, TextEdit, Ui, pos2,
    text::{CCursor, CCursorRange, CharIndex},
    text_edit::TextEditState,
    vec2,
};

use rusty_marko_core::{
    models::{Buffer, StyledSpan},
    services::HighlightCache,
};

use crate::{
    state::view::ViewOptions,
    views::{
        chrome,
        render::{self, BlockKind, RenderOptions},
        theme::{self, Palette},
    },
};

/// Smallest gap between the text and the window edges; leaves room for block decorations.
const MIN_SIDE_GAP: f32 = 40.0;
/// Space above the inline title. Leaves the window's top strip, which acts as the title bar
/// on macOS, free of text.
const TOP_PADDING: f32 = chrome::HEADER_HEIGHT + 24.0;
/// Size of the inline title, and the space under it.
const INLINE_TITLE_SIZE: f32 = 30.0;
const INLINE_TITLE_GAP: f32 = 18.0;
/// Space after the last line, so it never sits on the status bar.
const BOTTOM_PADDING: f32 = 48.0;
/// How far a code block's box reaches beyond the text, horizontally and vertically.
const CODE_BOX_PADDING: Margin = Margin::symmetric(14, 10);
/// Corner radius of a code block's box.
const CODE_BOX_RADIUS: u8 = 8;
/// Quote bar: width, and distance from the text.
const QUOTE_BAR_WIDTH: f32 = 3.0;
const QUOTE_BAR_GAP: f32 = 14.0;
/// Radius of the dot drawn for a list bullet.
const BULLET_RADIUS: f32 = 2.6;

/// What the app asks of the editor for this frame.
#[derive(Debug, Clone, Copy, Default)]
pub struct EditorRequest<'a> {
    /// Take keyboard focus.
    pub focus: bool,
    /// Move the cursor to this character index (e.g. after undo).
    pub cursor: Option<usize>,
    /// Display options from the View menu.
    pub view: ViewOptions,
    /// Where the cursor was last seen, as a character index; decides which line is revealed.
    pub last_cursor: usize,
    /// Large title shown above the text (not part of it).
    pub title: &'a str,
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
    request: EditorRequest<'_>,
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
    request: EditorRequest<'_>,
) -> EditorOutput {
    let palette = theme::palette(ui.ctx().theme());
    let id = Id::unique("editor");
    if let Some(cursor) = request.cursor {
        move_cursor(ui.ctx(), id, cursor);
    }

    let title_strip = ui
        .max_rect()
        .with_max_y(ui.max_rect().top() + chrome::HEADER_HEIGHT);
    chrome::title_bar_area(ui, title_strip, "editor_title_bar");

    // Read before the scroll area: inside it the available height is unbounded.
    let viewport_height = ui.available_height();

    ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            let max_width = request.view.text_width.max_points();
            let (side_gap, width) = column_layout(ui.available_width(), max_width);
            ui.add_space(TOP_PADDING);
            inline_title(ui, request.title, side_gap, width, palette);
            let output = ui
                .horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.add_space(side_gap);
                    // Reserved now, filled once the text is laid out: decorations go behind it.
                    let decorations = ui.painter().add(Shape::Noop);

                    let mut layouter = |ui: &Ui, text: &dyn TextBuffer, wrap_width: f32| {
                        let text = text.as_str();
                        let options = RenderOptions {
                            hide_markers: !request.view.show_syntax,
                            cursor: Some(byte_offset(text, request.last_cursor)),
                        };
                        let mut job = render::layout_job(text, cache.get(text), palette, options);
                        job.wrap.max_width = wrap_width;
                        ui.fonts_mut(|fonts| fonts.layout_job(job))
                    };
                    let min_height = (viewport_height - TOP_PADDING).max(0.0);
                    let output = TextEdit::multiline(buffer.text_mut())
                        .id(id)
                        .frame(Frame::NONE)
                        .margin(Margin::ZERO)
                        .font(FontId::proportional(theme::EDITOR_FONT_SIZE))
                        .layouter(&mut layouter)
                        .hint_text(RichText::new("Start writing…").weak())
                        .desired_width(width)
                        // Fill the viewport so a click anywhere below the text still focuses it.
                        .min_size(vec2(width, min_height))
                        .lock_focus(true)
                        .show(ui);

                    let text = buffer.text();
                    let spans = cache.get(text);
                    let options = RenderOptions {
                        hide_markers: !request.view.show_syntax,
                        cursor: Some(byte_offset(text, request.last_cursor)),
                    };
                    let bullets = render::concealed_bullets(text, spans, options);
                    let mut shapes = block_decorations(
                        ui,
                        &output.galley,
                        output.galley_pos,
                        width,
                        text,
                        spans,
                        palette,
                    );
                    shapes.extend(bullet_dots(
                        &output.galley,
                        output.galley_pos,
                        text,
                        &bullets,
                        palette,
                    ));
                    ui.painter().set(decorations, Shape::Vec(shapes));

                    if request.focus {
                        output.response.request_focus();
                    }
                    if let Some(cursor) = request.cursor {
                        // Jumps (outline, undo) may land off-screen: bring the line into view.
                        let line = output
                            .galley
                            .pos_from_cursor(CCursor::new(CharIndex(cursor)))
                            .translate(output.galley_pos.to_vec2());
                        ui.scroll_to_rect(line.expand(48.0), None);
                    }
                    EditorOutput {
                        changed: output.response.changed(),
                        cursor: output.cursor_range.map(|range| range.primary.index.0),
                    }
                })
                .inner;
            ui.add_space(BOTTOM_PADDING);
            output
        })
        .inner
}

/// The document's title, large, above the text column.
fn inline_title(ui: &mut Ui, title: &str, side_gap: f32, width: f32, palette: &Palette) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(side_gap);
        let text = RichText::new(title)
            .font(FontId::new(
                INLINE_TITLE_SIZE,
                egui::FontFamily::Name(theme::SEMIBOLD.into()),
            ))
            .color(palette.text);
        ui.allocate_ui_with_layout(
            vec2(width, INLINE_TITLE_SIZE * 1.3),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| ui.add(egui::Label::new(text).truncate()),
        );
    });
    ui.add_space(INLINE_TITLE_GAP);
}

/// A dot in place of each concealed list bullet, in screen coordinates.
fn bullet_dots(
    galley: &Galley,
    origin: Pos2,
    text: &str,
    bullets: &[usize],
    palette: &Palette,
) -> Vec<Shape> {
    bullets
        .iter()
        .map(|&byte| {
            let index = text[..byte].chars().count();
            let at = |index| galley.pos_from_cursor(CCursor::new(CharIndex(index)));
            let (before, after) = (at(index), at(index + 1));
            let center =
                pos2((before.left() + after.left()) / 2.0, before.center().y) + origin.to_vec2();
            Shape::circle_filled(center, BULLET_RADIUS, palette.text_muted)
        })
        .collect()
}

/// A box behind each code block and a bar beside each quote, in screen coordinates.
fn block_decorations(
    ui: &Ui,
    galley: &Galley,
    origin: Pos2,
    width: f32,
    text: &str,
    spans: &[StyledSpan],
    palette: &Palette,
) -> Vec<Shape> {
    let mut shapes = Vec::new();
    for block in render::blocks(text, spans) {
        let row_rect = |byte: usize| {
            let cursor = CCursor::new(CharIndex(text[..byte].chars().count()));
            galley.pos_from_cursor(cursor).translate(origin.to_vec2())
        };
        let top = row_rect(block.range.start).min.y;
        let bottom = row_rect(block.range.end).max.y;
        match block.kind {
            BlockKind::Code => {
                let rect = Rect::from_min_max(pos2(origin.x, top), pos2(origin.x + width, bottom))
                    + CODE_BOX_PADDING;
                shapes.push(Shape::rect_filled(
                    rect,
                    CornerRadius::same(CODE_BOX_RADIUS),
                    palette.code_background,
                ));
                if let Some(language) = block.language {
                    let label = ui.painter().layout_no_wrap(
                        language.to_owned(),
                        FontId::proportional(11.5),
                        palette.text_muted,
                    );
                    let anchor = rect.right_top() + vec2(-10.0, 6.0);
                    let position = Align2::RIGHT_TOP.anchor_size(anchor, label.size()).min;
                    shapes.push(Shape::galley(position, label, palette.text_muted));
                }
            }
            BlockKind::Quote => {
                let x = origin.x - QUOTE_BAR_GAP;
                let rect = Rect::from_min_max(pos2(x - QUOTE_BAR_WIDTH, top), pos2(x, bottom));
                shapes.push(Shape::rect_filled(
                    rect,
                    CornerRadius::same(2),
                    palette.accent_soft.gamma_multiply(0.7),
                ));
            }
        }
    }
    shapes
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

/// Splits the available width into the left gap and the text column width, centering a
/// column at most `max_width` wide (`None`: as wide as the window allows).
fn column_layout(available_width: f32, max_width: Option<f32>) -> (f32, f32) {
    let width = (available_width - 2.0 * MIN_SIDE_GAP)
        .max(0.0)
        .min(max_width.unwrap_or(f32::INFINITY));
    let side_gap = ((available_width - width) / 2.0).max(0.0);
    (side_gap, width)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrow_window_keeps_minimum_gaps() {
        assert_eq!(
            column_layout(600.0, Some(800.0)),
            (MIN_SIDE_GAP, 600.0 - 2.0 * MIN_SIDE_GAP)
        );
    }

    #[test]
    fn wide_window_centers_a_capped_column() {
        assert_eq!(column_layout(1800.0, Some(800.0)), (500.0, 800.0));
    }

    #[test]
    fn unlimited_column_fills_the_window() {
        assert_eq!(
            column_layout(1800.0, None),
            (MIN_SIDE_GAP, 1800.0 - 2.0 * MIN_SIDE_GAP)
        );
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
        let (side_gap, width) = column_layout(10.0, None);
        assert!(side_gap >= 0.0 && width >= 0.0);
    }
}
