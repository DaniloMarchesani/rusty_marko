//! Rusty Marko: a lightweight desktop Markdown editor with live rendering.
//!
//! See `docs/project-structure.md` for the role of each module.

pub mod app;
pub mod config;
pub mod editor;
pub mod io;
pub mod markdown;
pub mod ui;

/// Application name, used for the window title and the eframe app id.
pub const APP_NAME: &str = "Rusty Marko";
