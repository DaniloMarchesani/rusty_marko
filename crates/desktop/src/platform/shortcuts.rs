//! Keyboard shortcuts, in one place so menus and key handling always agree.
//!
//! `COMMAND` is `Cmd` on macOS and `Ctrl` elsewhere.

use eframe::egui::{Context, Key, KeyboardShortcut, Modifiers};

use crate::state::action::Action;

const COMMAND_SHIFT: Modifiers = Modifiers {
    shift: true,
    ..Modifiers::COMMAND
};

const fn command(key: Key) -> KeyboardShortcut {
    KeyboardShortcut::new(Modifiers::COMMAND, key)
}

pub const NEW: KeyboardShortcut = command(Key::N);
pub const OPEN: KeyboardShortcut = command(Key::O);
pub const SAVE: KeyboardShortcut = command(Key::S);
pub const SAVE_AS: KeyboardShortcut = KeyboardShortcut::new(COMMAND_SHIFT, Key::S);
pub const QUIT: KeyboardShortcut = command(Key::Q);
pub const SETTINGS: KeyboardShortcut = command(Key::Comma);

pub const UNDO: KeyboardShortcut = command(Key::Z);
pub const REDO: KeyboardShortcut = KeyboardShortcut::new(COMMAND_SHIFT, Key::Z);
/// Alternative redo, standard on Windows. The text widget also reacts to it, so it must
/// be handled too.
pub const REDO_ALT: KeyboardShortcut = command(Key::Y);
pub const CUT: KeyboardShortcut = command(Key::X);
pub const COPY: KeyboardShortcut = command(Key::C);
pub const PASTE: KeyboardShortcut = command(Key::V);
pub const SELECT_ALL: KeyboardShortcut = command(Key::A);

/// Shortcuts that trigger app commands. Most specific first: `consume_shortcut` ignores
/// extra Shift, so Cmd+Shift+S must be checked before Cmd+S.
const BINDINGS: [(KeyboardShortcut, Action); 9] = [
    (REDO, Action::Redo),
    (REDO_ALT, Action::Redo),
    (UNDO, Action::Undo),
    (SAVE_AS, Action::SaveAs),
    (SAVE, Action::Save),
    (NEW, Action::New),
    (OPEN, Action::Open),
    (QUIT, Action::Quit),
    (SETTINGS, Action::OpenSettings),
];

/// Takes the first bound shortcut pressed this frame out of the input, so the text editor
/// never sees it (e.g. undo goes through our history, not the widget's own).
pub fn consume(ctx: &Context) -> Option<Action> {
    ctx.input_mut(|input| {
        BINDINGS
            .iter()
            .find(|(shortcut, _)| input.consume_shortcut(shortcut))
            .map(|(_, action)| action.clone())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn specific_shortcuts_come_before_the_ones_they_contain() {
        for (i, (later, _)) in BINDINGS.iter().enumerate() {
            for (earlier, _) in &BINDINGS[..i] {
                let shadows = earlier.logical_key == later.logical_key
                    && later.modifiers.contains(earlier.modifiers)
                    && later.modifiers != earlier.modifiers;
                assert!(!shadows, "{earlier:?} would swallow {later:?}");
            }
        }
    }

    #[test]
    fn every_shortcut_is_unique() {
        for (i, (a, _)) in BINDINGS.iter().enumerate() {
            assert!(BINDINGS[i + 1..].iter().all(|(b, _)| a != b), "{a:?}");
        }
    }
}
