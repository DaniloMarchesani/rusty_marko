//! Domain data structures.

mod buffer;
mod document;
mod history;
mod markdown;
mod settings;

pub use buffer::Buffer;
pub use document::{Document, FileFormat, LineEnding};
pub use history::{History, Snapshot};
pub use markdown::{AlertKind, Element, ElementKind, Style, StyledSpan};
pub use settings::{CursorStyle, Settings};
