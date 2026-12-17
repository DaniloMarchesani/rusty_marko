//! Domain logic.

mod highlight;
mod markers;
mod parser;
mod spans;
pub mod stats;

pub use highlight::{HighlightCache, highlight};
pub use parser::parse;
pub use spans::styled_spans;
