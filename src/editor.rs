//! Document text, edits and undo/redo history.
//!
//! This module must not depend on egui.

mod buffer;
mod history;
pub mod stats;

pub use buffer::Buffer;
