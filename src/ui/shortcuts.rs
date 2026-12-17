//! Keyboard shortcuts, in one place so menus and key handling always agree.
//!
//! `COMMAND` is `Cmd` on macOS and `Ctrl` elsewhere.

use eframe::egui::{Key, KeyboardShortcut, Modifiers};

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

pub const UNDO: KeyboardShortcut = command(Key::Z);
pub const REDO: KeyboardShortcut = KeyboardShortcut::new(COMMAND_SHIFT, Key::Z);
/// Alternative redo, standard on Windows. The text widget also reacts to it, so it must
/// be handled too.
pub const REDO_ALT: KeyboardShortcut = command(Key::Y);
pub const CUT: KeyboardShortcut = command(Key::X);
pub const COPY: KeyboardShortcut = command(Key::C);
pub const PASTE: KeyboardShortcut = command(Key::V);
pub const SELECT_ALL: KeyboardShortcut = command(Key::A);
