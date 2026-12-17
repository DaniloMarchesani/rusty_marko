//! A document as stored on disk: its text and how the file was encoded.

/// Line ending style of a file on disk.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LineEnding {
    #[default]
    Lf,
    CrLf,
}

/// How a file was encoded on disk, besides its text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FileFormat {
    pub line_ending: LineEnding,
    /// The file started with a UTF-8 byte order mark.
    pub bom: bool,
}

/// A document as loaded from disk: normalized text plus how to write it back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    pub text: String,
    pub format: FileFormat,
}
