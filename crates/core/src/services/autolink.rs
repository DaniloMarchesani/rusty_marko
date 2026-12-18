//! Web addresses and e-mail addresses written without `<>`, which GitHub Flavored Markdown
//! turns into links ("extended autolinks"). CommonMark, and so the parser, does not.

use std::ops::Range;

/// Characters an address may not end with: they are punctuation of the sentence around it.
const TRAILING_PUNCTUATION: &[char] = &['?', '!', '.', ',', ':', '*', '_', '~', '\'', '"'];

/// The extended autolinks in `text`: `https://…`, `http://…`, `www.…` and `name@domain.tld`.
///
/// `text` is plain inline text (not code, not an existing link); ranges are byte offsets.
pub fn autolinks(text: &str) -> Vec<Range<usize>> {
    let mut links: Vec<Range<usize>> = Vec::new();
    let mut i = 0;
    while i < text.len() {
        if !can_start_at(text, i) {
            i += char_len(text, i);
            continue;
        }
        let rest = &text[i..];
        let address = ["https://", "http://", "www."]
            .iter()
            .find(|prefix| starts_with_ignore_case(rest, prefix))
            .and_then(|prefix| web_address(rest, prefix.len()));
        match address.or_else(|| email(rest)) {
            Some(len) => {
                links.push(i..i + len);
                i += len;
            }
            None => i += char_len(text, i),
        }
    }
    links
}

/// Where an autolink found by [`autolinks`] points: the address itself, with `https://` before
/// a bare `www.` and `mailto:` before an e-mail address.
pub fn autolink_target(link: &str) -> String {
    if starts_with_ignore_case(link, "www.") {
        format!("https://{link}")
    } else if !link.contains("://") && link.contains('@') {
        format!("mailto:{link}")
    } else {
        link.to_owned()
    }
}

/// Addresses start a word: at the start, or after a space or an opening `(`, `*`, `_`, `~`.
fn can_start_at(text: &str, i: usize) -> bool {
    text[..i]
        .chars()
        .next_back()
        .is_none_or(|c| c.is_whitespace() || matches!(c, '(' | '*' | '_' | '~'))
}

/// Length of the web address at the start of `rest`, whose prefix is `prefix_len` bytes long.
fn web_address(rest: &str, prefix_len: usize) -> Option<usize> {
    let domain_len = rest[prefix_len..]
        .find(|c: char| !(c.is_alphanumeric() || matches!(c, '-' | '_' | '.')))
        .unwrap_or(rest.len() - prefix_len);
    let domain = &rest[prefix_len..prefix_len + domain_len];
    let labels: Vec<&str> = domain.trim_end_matches('.').split('.').collect();
    // A host of dot-separated names; the last two have no `_`.
    let valid = !domain.is_empty()
        && labels.iter().all(|label| !label.is_empty())
        && labels
            .iter()
            .rev()
            .take(2)
            .all(|label| !label.contains('_'));
    if !valid {
        return None;
    }
    let end = rest
        .find(|c: char| c.is_whitespace() || c == '<')
        .unwrap_or(rest.len());
    let len = trim_trailing(&rest[..end]);
    (len > prefix_len).then_some(len)
}

/// Length of the address with trailing punctuation and unbalanced closing parentheses removed.
fn trim_trailing(address: &str) -> usize {
    let mut end = address.len();
    loop {
        let current = &address[..end];
        let Some(last) = current.chars().next_back() else {
            return 0;
        };
        let unbalanced_paren =
            last == ')' && current.matches(')').count() > current.matches('(').count();
        // An entity reference like `&amp;` at the end is not part of the address.
        let entity = (last == ';')
            .then(|| current.rfind('&'))
            .flatten()
            .filter(|&amp| current[amp + 1..end - 1].chars().all(char::is_alphanumeric));
        if let Some(amp) = entity {
            end = amp;
        } else if TRAILING_PUNCTUATION.contains(&last) || unbalanced_paren {
            end -= last.len_utf8();
        } else {
            return end;
        }
    }
}

/// Length of the e-mail address at the start of `rest`, if there is one.
fn email(rest: &str) -> Option<usize> {
    let local = rest
        .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '+' | '-' | '_')))
        .unwrap_or(rest.len());
    if local == 0 || !rest[local..].starts_with('@') {
        return None;
    }
    let domain_start = local + 1;
    let domain_len = rest[domain_start..]
        .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')))
        .unwrap_or(rest.len() - domain_start);
    let domain = rest[domain_start..domain_start + domain_len].trim_end_matches('.');
    let valid = domain.contains('.')
        && domain.split('.').all(|label| !label.is_empty())
        && !domain.ends_with(['-', '_']);
    valid.then_some(domain_start + domain.len())
}

fn starts_with_ignore_case(text: &str, prefix: &str) -> bool {
    text.get(..prefix.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(prefix))
}

fn char_len(text: &str, i: usize) -> usize {
    text[i..].chars().next().map_or(1, char::len_utf8)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(text: &str) -> Vec<&str> {
        autolinks(text).into_iter().map(|r| &text[r]).collect()
    }

    #[test]
    fn web_addresses() {
        assert_eq!(
            found("see https://example.com/a?b=1 and www.rust-lang.org today"),
            ["https://example.com/a?b=1", "www.rust-lang.org"]
        );
        assert_eq!(found("HTTP://EXAMPLE.COM"), ["HTTP://EXAMPLE.COM"]);
    }

    #[test]
    fn sentence_punctuation_is_left_out() {
        assert_eq!(found("Go to www.example.com."), ["www.example.com"]);
        assert_eq!(found("(see https://a.b/c)"), ["https://a.b/c"]);
        assert_eq!(
            found("https://en.wikipedia.org/wiki/Rust_(language)!"),
            ["https://en.wikipedia.org/wiki/Rust_(language)"]
        );
        assert_eq!(found("www.example.com/a&amp;"), ["www.example.com/a"]);
    }

    #[test]
    fn email_addresses() {
        assert_eq!(found("mail me@example.com, ok"), ["me@example.com"]);
        assert!(found("not@an-address").is_empty());
        assert!(found("a@b.").is_empty());
    }

    #[test]
    fn only_at_the_start_of_a_word() {
        assert!(found("xwww.example.com").is_empty());
        assert!(found("www.").is_empty());
        assert!(found("https://").is_empty());
        assert_eq!(found("*www.example.com*"), ["www.example.com"]);
    }

    #[test]
    fn invalid_domains_are_not_links() {
        assert!(found("www.exa_mple.com").is_empty());
        assert!(found("www..com").is_empty());
    }

    #[test]
    fn targets() {
        assert_eq!(autolink_target("www.a.com"), "https://www.a.com");
        assert_eq!(autolink_target("https://a.com"), "https://a.com");
        assert_eq!(autolink_target("me@a.com"), "mailto:me@a.com");
    }

    #[test]
    fn multibyte_text_is_safe() {
        assert_eq!(found("è www.città.it è"), ["www.città.it"]);
    }
}
