//! Markdown parsing: turns text into logical styles with their byte ranges.
//!
//! This module must not depend on egui.

mod cache;
mod markers;
mod parser;
mod style;

pub use cache::HighlightCache;
pub use parser::{Element, ElementKind, parse};
pub use style::{Style, StyledSpan, styled_spans};

/// Parses `text` and returns its styled spans: the whole pipeline in one call.
pub fn highlight(text: &str) -> Vec<StyledSpan> {
    styled_spans(text.len(), &parse(text))
}
