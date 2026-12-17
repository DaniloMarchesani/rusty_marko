//! Markdown parsing: turns text into logical styles with their byte ranges.
//!
//! This module must not depend on egui.

mod parser;

pub use parser::{Element, ElementKind, parse};
