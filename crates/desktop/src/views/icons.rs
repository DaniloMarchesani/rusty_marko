//! The icons used by the interface, from the Phosphor icon font (MIT license).
//!
//! Each icon is a single character of the font, installed by [`super::theme::install`], so it
//! can be used in any label or button text.

pub use egui_phosphor::regular::{
    ARROW_CLOCKWISE as REDO, ARROW_COUNTER_CLOCKWISE as UNDO, CODE as SYNTAX, FILE_PLUS as NEW,
    FLOPPY_DISK as SAVE, FOLDER_OPEN as OPEN, PALETTE as THEME, TEXT_COLUMNS as TEXT_WIDTH,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_are_single_private_use_characters() {
        let all = [NEW, OPEN, SAVE, UNDO, REDO, SYNTAX, THEME, TEXT_WIDTH];
        for icon in all {
            let mut chars = icon.chars();
            let glyph = chars.next().expect("one character");
            assert!(chars.next().is_none(), "{icon:?}");
            assert!(('\u{E000}'..='\u{F8FF}').contains(&glyph), "{icon:?}");
        }
    }
}
