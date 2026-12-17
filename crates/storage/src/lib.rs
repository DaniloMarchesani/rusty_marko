//! Rusty Marko storage: everything that touches the disk.
//!
//! - [`files`]: reading and writing Markdown documents.
//! - [`folders`]: listing the documents of a folder.
//!
//! User settings (roadmap F08) will live here too.

pub mod files;
pub mod folders;
