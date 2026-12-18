//! The editor's text cursor in the shape chosen in the settings: bar, underline or block.
//!
//! egui draws a bar itself; for the other two shapes the editor hides egui's cursor and
//! paints its own with [`paint`], blinking the same way.

use eframe::egui::{
    Color32, Painter, Pos2, Rect, Stroke, Visuals,
    epaint::text::{Galley, cursor::CCursor},
    pos2, vec2,
};
use rusty_marko_core::models::CursorStyle;

use super::render;

/// Where a cursor goes: the text's height on its row, and the width of the character
/// after it (for an underline or a block).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CursorPlace {
    /// Left edge at the cursor, top and bottom of the text (not of the whole row, which has
    /// extra line spacing above and below).
    pub text: Rect,
    /// Width of the character after the cursor, or of a typical character at a line end.
    pub glyph_width: f32,
}

/// Where the cursor at `cursor` sits in `galley`, relative to the galley's top-left corner.
pub fn place(galley: &Galley, cursor: CCursor) -> CursorPlace {
    let row_rect = galley.pos_from_cursor(cursor);
    let layout = galley.layout_from_cursor(cursor);
    let glyphs = galley
        .rows
        .get(layout.row)
        .map_or(&[][..], |row| &row.glyphs[..]);
    // The character after the cursor; at a line end, the one before it sets the size.
    let column = layout.column.0;
    let after = glyphs.get(column).filter(|glyph| glyph.chr != '\n');
    let near = after.or_else(|| column.checked_sub(1).and_then(|i| glyphs.get(i)));
    // An empty line has no glyph: its row is the body line height.
    let font_height = near.map_or(row_rect.height() / render::LINE_SPACING, |g| g.font_height);
    let glyph_width = after.map_or(font_height * 0.45, |glyph| glyph.advance_width);
    let top = row_rect.center().y - font_height / 2.0;
    CursorPlace {
        text: Rect::from_min_size(pos2(row_rect.left(), top), vec2(0.0, font_height)),
        glyph_width,
    }
}

/// Paints the cursor at `place` (in screen coordinates).
pub fn paint(
    painter: &Painter,
    place: CursorPlace,
    style: CursorStyle,
    width: f32,
    color: Color32,
) {
    let text = place.text;
    match style {
        CursorStyle::Bar => {
            painter.line_segment(
                [text.center_top(), text.center_bottom()],
                Stroke::new(width, color),
            );
        }
        CursorStyle::Underline => {
            // Just below the letters' baseline, inside the text's height.
            let y = text.bottom() - width / 2.0;
            painter.line_segment(
                [
                    pos2(text.left(), y),
                    pos2(text.left() + place.glyph_width, y),
                ],
                Stroke::new(width, color),
            );
        }
        CursorStyle::Block => {
            let block = Rect::from_min_size(text.min, vec2(place.glyph_width, text.height()));
            // See-through, so the character under it stays readable.
            painter.rect_filled(block, 1.0, color.gamma_multiply(0.45));
        }
    }
}

/// Whether a blinking cursor is visible now, `since` seconds after the last edit or move,
/// and in how many seconds that changes (for the next repaint).
pub fn blink(visuals: &Visuals, since: f64) -> (bool, f32) {
    let style = &visuals.text_cursor;
    if !style.blink {
        return (true, f32::INFINITY);
    }
    let cycle = style.on_duration + style.off_duration;
    let in_cycle = (since % f64::from(cycle)) as f32;
    if in_cycle < style.on_duration {
        (true, style.on_duration - in_cycle)
    } else {
        (false, cycle - in_cycle)
    }
}

/// Moves `place` from galley coordinates to the screen.
pub fn translated(place: CursorPlace, galley_pos: Pos2) -> CursorPlace {
    CursorPlace {
        text: place.text.translate(galley_pos.to_vec2()),
        ..place
    }
}
