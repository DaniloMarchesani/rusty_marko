//! Rusty Marko storage: everything that touches the disk.
//!
//! - [`files`]: reading and writing Markdown documents.
//! - [`folders`]: listing the documents of a folder.
//! - [`settings`]: the user's settings file.

pub mod files;
pub mod folders;
pub mod settings;
