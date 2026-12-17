//! Markdown parsing: turns text into logical styles with their byte ranges.
//!
//! This module must not depend on egui.

mod markers;
mod parser;
mod style;

pub use parser::{Element, ElementKind, parse};
pub use style::{Style, StyledSpan, styled_spans};
