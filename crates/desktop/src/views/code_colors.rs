//! Syntax highlighting of fenced code blocks that name their language (` ```rust `), with
//! `syntect`'s built-in grammars and themes.
//!
//! Highlighting is not free, so each block's colors are kept and reused for as long as its
//! code and language stay the same: typing in one block does not highlight the others again.

use std::{
    collections::{HashMap, HashSet},
    ops::Range,
    sync::OnceLock,
};

use eframe::egui::Color32;

use super::theme::{self, DARK, LIGHT};
use syntect::{
    easy::HighlightLines,
    highlighting::{Theme, ThemeSet},
    parsing::SyntaxSet,
    util::LinesWithEndings,
};

/// syntect's theme for each of our themes: chosen to sit well on our code background.
/// Colors too faint on it are made darker or lighter, see [`MIN_CONTRAST`].
const LIGHT_THEME: &str = "InspiredGitHub";
const DARK_THEME: &str = "base16-ocean.dark";

/// Every token reads at least this well on the code background: WCAG AA for text.
const MIN_CONTRAST: f32 = 4.5;

/// The color of each token of a code block: byte ranges into the block's code.
pub type TokenColors = Vec<(Range<usize>, Color32)>;

/// Highlights code blocks, remembering the result of each.
#[derive(Debug, Default)]
pub struct CodeColors {
    /// Colors by language, code and dark theme.
    cache: HashMap<(String, String, bool), TokenColors>,
}

impl CodeColors {
    /// The token colors of `code` in `language`, or `None` for a language syntect does not
    /// know. Unchanged blocks come from the cache.
    pub fn colors(&mut self, language: &str, code: &str, dark: bool) -> Option<&TokenColors> {
        let key = (language.to_owned(), code.to_owned(), dark);
        if !self.cache.contains_key(&key) {
            let colors = highlight(language, code, dark)?;
            self.cache.insert(key.clone(), colors);
        }
        self.cache.get(&key)
    }

    /// Forgets the blocks not in `keep` (language and code): the cache does not grow with
    /// every version of every block ever typed.
    pub fn retain(&mut self, keep: &[(&str, &str)]) {
        let keep: HashSet<(&str, &str)> = keep.iter().copied().collect();
        self.cache
            .retain(|(language, code, _), _| keep.contains(&(language.as_str(), code.as_str())));
    }
}

/// The grammars, loaded once, the first time a block needs them.
fn syntaxes() -> &'static SyntaxSet {
    static SYNTAXES: OnceLock<SyntaxSet> = OnceLock::new();
    SYNTAXES.get_or_init(SyntaxSet::load_defaults_newlines)
}

fn theme(dark: bool) -> &'static Theme {
    static THEMES: OnceLock<ThemeSet> = OnceLock::new();
    let themes = THEMES.get_or_init(ThemeSet::load_defaults);
    &themes.themes[if dark { DARK_THEME } else { LIGHT_THEME }]
}

/// Highlights `code` as `language` (a name or extension: `rust`, `rs`, `py`, `js`…).
fn highlight(language: &str, code: &str, dark: bool) -> Option<TokenColors> {
    let syntaxes = syntaxes();
    let syntax = syntaxes.find_syntax_by_token(language)?;
    let mut highlighter = HighlightLines::new(syntax, theme(dark));
    let palette = if dark { &DARK } else { &LIGHT };
    let readable = |color: syntect::highlighting::Color| {
        let color = Color32::from_rgb(color.r, color.g, color.b);
        theme::readable(color, palette.code_background, palette.text, MIN_CONTRAST)
    };
    let mut colors = Vec::new();
    let mut offset = 0;
    for line in LinesWithEndings::from(code) {
        // A grammar that fails on a line leaves the rest of the block plain.
        let Ok(regions) = highlighter.highlight_line(line, syntaxes) else {
            break;
        };
        for (style, piece) in regions {
            let color = style.foreground;
            let range = offset..offset + piece.len();
            offset += piece.len();
            colors.push((range, readable(color)));
        }
    }
    Some(colors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_languages_get_colors() {
        let mut colors = CodeColors::default();
        let code = "fn main() {\n    let x = 1;\n}\n";
        let tokens = colors
            .colors("rust", code, false)
            .expect("rust is known")
            .clone();
        // Every byte is covered, in order.
        assert_eq!(tokens.first().map(|(r, _)| r.start), Some(0));
        assert_eq!(tokens.last().map(|(r, _)| r.end), Some(code.len()));
        assert!(tokens.windows(2).all(|w| w[0].0.end == w[1].0.start));
        // The keyword `fn` and the name `main` are colored differently.
        let color_at = |at: usize| {
            tokens
                .iter()
                .find(|(r, _)| r.contains(&at))
                .map(|(_, c)| *c)
        };
        assert_ne!(color_at(0), color_at(3));
        assert!(
            colors.colors("rs", code, true).is_some(),
            "extensions work too"
        );
    }

    #[test]
    fn every_token_is_readable() {
        let samples = [
            (
                "rust",
                "// comment\n/// doc\nfn a<'a>(x: &'a str) -> u8 { 1 + 0x2 } // \"s\"\n",
            ),
            (
                "python",
                "# comment\n@deco\ndef f(a: int = 1) -> None:\n    '''doc'''\n    return f\"{a}\"\n",
            ),
            (
                "js",
                "/* c */ const a = `t ${b}`; class C extends D { #p = /re/g; }\n",
            ),
            ("html", "<!-- c --><a href=\"x\" class='y'>t &amp;</a>\n"),
            (
                "css",
                ".a > #b:hover { color: #fff; margin: 1px !important; }\n",
            ),
            (
                "sh",
                "# c\nfor f in *.md; do echo \"$f\" | grep -v x; done\n",
            ),
            ("json", "{\"a\": [1, true, null, \"s\"]}\n"),
            ("yaml", "# c\nkey: value\nlist:\n  - 1\n"),
            ("diff", "--- a\n+++ b\n@@ -1 +1 @@\n-old\n+new\n"),
        ];
        let mut colors = CodeColors::default();
        for dark in [false, true] {
            let background = if dark {
                DARK.code_background
            } else {
                LIGHT.code_background
            };
            for (language, code) in samples {
                let tokens = colors.colors(language, code, dark).expect(language);
                for (range, color) in tokens {
                    let ratio = theme::contrast(*color, background);
                    assert!(
                        ratio >= MIN_CONTRAST,
                        "{language} {:?} dark={dark}: {ratio:.2}",
                        &code[range.clone()]
                    );
                }
            }
        }
    }

    #[test]
    fn unknown_languages_stay_plain() {
        let mut colors = CodeColors::default();
        assert!(colors.colors("no-such-language", "x", false).is_none());
    }

    #[test]
    fn the_cache_keeps_only_current_blocks() {
        let mut colors = CodeColors::default();
        colors.colors("rust", "let a = 1;", false);
        colors.colors("rust", "let b = 2;", false);
        colors.retain(&[("rust", "let b = 2;")]);
        assert_eq!(colors.cache.len(), 1);
    }
}
