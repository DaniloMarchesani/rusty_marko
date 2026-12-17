//! Domain logic.

mod highlight;
mod markers;
mod outline;
mod parser;
mod spans;
pub mod stats;

pub use highlight::{HighlightCache, highlight};
pub use outline::{OutlineItem, current_section, outline};
pub use parser::parse;
pub use spans::styled_spans;
