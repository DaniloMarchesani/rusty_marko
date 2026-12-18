//! The user's preferences, kept between sessions.

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

/// What the user can customize. Stored as TOML (see `rusty_marko_storage::settings`): a
/// missing key takes its default, so older or hand-written files keep working.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Settings {
    /// Size of the document's body text, in points; headings scale from it.
    pub font_size: f32,
    /// Width of the text cursor, in points (the thickness of the line for a bar or an
    /// underline; a block is as wide as the character under it).
    pub cursor_width: f32,
    /// Shape of the text cursor.
    pub cursor_style: CursorStyle,
}

/// Shape of the text cursor, as in most code editors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CursorStyle {
    /// A vertical line between two characters: `|`.
    #[default]
    Bar,
    /// A line under the next character: `_`.
    Underline,
    /// A box over the next character.
    Block,
}

impl CursorStyle {
    /// Every style, in the order the settings show them.
    pub const ALL: [Self; 3] = [Self::Bar, Self::Underline, Self::Block];
}

impl Settings {
    pub const DEFAULT_FONT_SIZE: f32 = 14.0;
    pub const FONT_SIZES: RangeInclusive<f32> = 10.0..=28.0;

    pub const DEFAULT_CURSOR_WIDTH: f32 = 2.0;
    pub const CURSOR_WIDTHS: RangeInclusive<f32> = 1.0..=6.0;

    /// The same settings with every value inside its allowed range, so a hand-edited file
    /// cannot make the text unreadable. A value that is not a number takes its default.
    #[must_use]
    pub fn clamped(self) -> Self {
        Self {
            font_size: clamp(self.font_size, &Self::FONT_SIZES, Self::DEFAULT_FONT_SIZE),
            cursor_width: clamp(
                self.cursor_width,
                &Self::CURSOR_WIDTHS,
                Self::DEFAULT_CURSOR_WIDTH,
            ),
            cursor_style: self.cursor_style,
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            font_size: Self::DEFAULT_FONT_SIZE,
            cursor_width: Self::DEFAULT_CURSOR_WIDTH,
            cursor_style: CursorStyle::default(),
        }
    }
}

fn clamp(value: f32, range: &RangeInclusive<f32>, default: f32) -> f32 {
    if value.is_nan() {
        default
    } else {
        value.clamp(*range.start(), *range.end())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_14_point_text_and_a_2_point_cursor() {
        let settings = Settings::default();
        assert_eq!(settings.font_size, 14.0);
        assert_eq!(settings.cursor_width, 2.0);
        assert_eq!(settings.cursor_style, CursorStyle::Bar);
        assert_eq!(settings.clamped(), settings);
    }

    #[test]
    fn values_outside_their_range_are_brought_back() {
        let wild = Settings {
            font_size: 300.0,
            cursor_width: 0.0,
            cursor_style: CursorStyle::Block,
        };
        assert_eq!(
            wild.clamped(),
            Settings {
                font_size: 28.0,
                cursor_width: 1.0,
                cursor_style: CursorStyle::Block,
            }
        );
        let broken = Settings {
            font_size: f32::NAN,
            cursor_width: f32::INFINITY,
            ..Settings::default()
        };
        assert_eq!(
            broken.clamped(),
            Settings {
                font_size: 14.0,
                cursor_width: 6.0,
                ..Settings::default()
            }
        );
    }
}
