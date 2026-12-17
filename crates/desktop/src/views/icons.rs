//! The icons used by the interface, from the Phosphor icon font (MIT license).
//!
//! Each icon is a single character of the font, installed by [`super::theme::install`]. It
//! must be drawn with the icon font family: use [`icon`] or [`labeled`].

use eframe::egui::{Atoms, FontFamily, RichText};

use super::theme;

pub use egui_phosphor::regular::{
    ARROW_CLOCKWISE as REDO, ARROW_COUNTER_CLOCKWISE as UNDO, CLOCK as READING_TIME,
    CODE as SYNTAX, CURSOR_TEXT as POSITION, DOTS_THREE_CIRCLE as MORE, EYE as VIEW_MENU,
    FILE as FILE_MENU, FILE_PLUS as NEW, FLOPPY_DISK as SAVE, FOLDER_NOTCH_OPEN as OPEN_FOLDER,
    FOLDER_OPEN as OPEN, LIST_BULLETS as OUTLINE, MARKDOWN_LOGO as MARKDOWN, MOON as DARK,
    PALETTE as THEME, PENCIL_SIMPLE as EDIT_MENU, SIDEBAR_SIMPLE as SIDEBAR, SUN as LIGHT,
    TEXT_AA as WORDS, TEXT_COLUMNS as TEXT_WIDTH,
};

/// An icon at the given size.
pub fn icon(glyph: &str, size: f32) -> RichText {
    RichText::new(glyph)
        .family(FontFamily::Name(theme::ICONS.into()))
        .size(size)
}

/// Size of icons next to menu labels.
const LABEL_ICON_SIZE: f32 = 15.0;

/// A label with an icon in front, for menus. `None` leaves a blank of the same width so all
/// the labels of a menu line up.
pub fn labeled(glyph: Option<&str>, label: &str) -> Atoms<'static> {
    let glyph = glyph.unwrap_or("\u{2003}");
    Atoms::new((icon(glyph, LABEL_ICON_SIZE), label.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_are_single_private_use_characters() {
        let all = [
            NEW,
            OPEN_FOLDER,
            OUTLINE,
            OPEN,
            SAVE,
            UNDO,
            REDO,
            SYNTAX,
            THEME,
            TEXT_WIDTH,
            MORE,
            DARK,
            LIGHT,
            FILE_MENU,
            EDIT_MENU,
            VIEW_MENU,
            READING_TIME,
            POSITION,
            MARKDOWN,
            WORDS,
        ];
        for icon in all {
            let mut chars = icon.chars();
            let glyph = chars.next().expect("one character");
            assert!(chars.next().is_none(), "{icon:?}");
            assert!(('\u{E000}'..='\u{F8FF}').contains(&glyph), "{icon:?}");
        }
    }
}
