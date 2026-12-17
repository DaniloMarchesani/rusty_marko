//! How the document is displayed: choices from the View menu.

/// How wide the text column may get.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextWidth {
    /// Short lines, for focused writing.
    Narrow,
    /// Comfortable reading width.
    #[default]
    Normal,
    /// Use the whole window.
    Wide,
}

impl TextWidth {
    /// Every width, in menu order.
    pub const ALL: [Self; 3] = [Self::Narrow, Self::Normal, Self::Wide];

    /// Largest column width in points, `None` for no limit.
    pub fn max_points(self) -> Option<f32> {
        match self {
            Self::Narrow => Some(620.0),
            Self::Normal => Some(820.0),
            Self::Wide => None,
        }
    }

    /// Name shown in the menu.
    pub fn label(self) -> &'static str {
        match self {
            Self::Narrow => "Narrow",
            Self::Normal => "Normal",
            Self::Wide => "Wide",
        }
    }
}

/// Display options of the editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewOptions {
    /// Show Markdown syntax everywhere. Off by default: syntax only shows on the cursor line.
    pub show_syntax: bool,
    pub text_width: TextWidth,
    /// Show the file sidebar on the left.
    pub show_sidebar: bool,
    /// Show the outline panel on the right (off by default: only the sidebar shows).
    pub show_outline: bool,
}

impl Default for ViewOptions {
    fn default() -> Self {
        Self {
            show_syntax: false,
            text_width: TextWidth::default(),
            show_sidebar: true,
            show_outline: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths_grow_in_menu_order() {
        let limit = |width: TextWidth| width.max_points().unwrap_or(f32::INFINITY);
        assert!(TextWidth::ALL.windows(2).all(|w| limit(w[0]) < limit(w[1])));
    }

    #[test]
    fn defaults_hide_syntax_at_normal_width() {
        let options = ViewOptions::default();
        assert!(!options.show_syntax);
        assert_eq!(options.text_width, TextWidth::Normal);
        assert!(options.show_sidebar);
        assert!(!options.show_outline);
    }
}
