//! Document text, edits and undo/redo history.
//!
//! This module must not depend on egui.

mod buffer;

pub use buffer::Buffer;
