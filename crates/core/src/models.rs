//! Domain data structures.

mod buffer;
mod history;
mod markdown;

pub use buffer::Buffer;
pub use history::{History, Snapshot};
pub use markdown::{Element, ElementKind, Style, StyledSpan};
