//! Rusty Marko core: the pure domain of the editor.
//!
//! - [`models`]: data structures (document buffer, undo history, Markdown elements and styles).
//! - [`services`]: logic on top of them (Markdown parsing and highlighting, text statistics).
//!
//! This crate must not depend on any UI or OS crate: everything here is testable on its own.

pub mod models;
pub mod services;
