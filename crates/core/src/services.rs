//! Domain logic.

mod autoformat;
mod autolink;
mod emoji;
mod highlight;
mod links;
mod mark;
mod markers;
mod outline;
mod parser;
mod scripts;
mod spans;
pub mod stats;
mod tables;

pub use autoformat::heading_space;
pub use autolink::{autolink_target, autolinks};
pub use emoji::emoji;
pub use highlight::{HighlightCache, highlight};
pub use links::{LinkTarget, classify, find_heading, heading_anchor, link_at};
pub use outline::{OutlineItem, current_section, outline};
pub use parser::parse;
pub use spans::styled_spans;
pub use tables::{ColumnAlign, Table, TableRow, tables};
