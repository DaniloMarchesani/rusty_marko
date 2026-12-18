//! The whole Markdown pipeline (parse, then flatten) and a cache around it.
//!
//! The cache remembers the last result so unchanged text is not parsed again.
//!
//! The editor lays out its text on every frame (many times per second); parsing only when
//! the text actually changed keeps typing smooth in long documents.

use super::{Table, parse, styled_spans, tables};
use crate::models::StyledSpan;

/// Parses `text` and returns its styled spans: the whole pipeline in one call.
pub fn highlight(text: &str) -> Vec<StyledSpan> {
    styled_spans(text.len(), &parse(text))
}

/// The styled spans of the last text seen.
#[derive(Debug, Default)]
pub struct HighlightCache {
    text: String,
    spans: Vec<StyledSpan>,
    tables: Vec<Table>,
    filled: bool,
    /// How many times the text was actually parsed.
    parses: u64,
}

impl HighlightCache {
    /// Creates an empty cache.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the styled spans of `text`, parsing it only if it differs from the last call.
    pub fn get(&mut self, text: &str) -> &[StyledSpan] {
        self.get_with_tables(text).0
    }

    /// Like [`Self::get`], with the tables of `text` too.
    pub fn get_with_tables(&mut self, text: &str) -> (&[StyledSpan], &[Table]) {
        if !self.filled || self.text != text {
            self.spans = highlight(text);
            self.tables = tables(text);
            self.text.clear();
            self.text.push_str(text);
            self.filled = true;
            self.parses += 1;
        }
        (&self.spans, &self.tables)
    }

    /// How many times the cache had to parse.
    pub fn parse_count(&self) -> u64 {
        self.parses
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_text_is_parsed_once() {
        let mut cache = HighlightCache::new();
        let first = cache.get("# Title").to_vec();
        let second = cache.get("# Title").to_vec();
        assert_eq!(first, second);
        assert_eq!(cache.parse_count(), 1);
    }

    #[test]
    fn changed_text_is_parsed_again() {
        let mut cache = HighlightCache::new();
        cache.get("# Title");
        let spans = cache.get("plain").to_vec();
        assert_eq!(cache.parse_count(), 2);
        assert_eq!(spans, highlight("plain"));
    }

    #[test]
    fn empty_text_is_cached_too() {
        let mut cache = HighlightCache::new();
        assert!(cache.get("").is_empty());
        assert!(cache.get("").is_empty());
        assert_eq!(cache.parse_count(), 1);
    }
}
