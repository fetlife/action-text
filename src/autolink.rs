use std::{ops::Range, sync::LazyLock};

use regex::Regex;

static URL_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)https?://[^\x09-\x0d <>]+").expect("valid URL token pattern")
});

/// Byte ranges of HTTP(S) candidates in one decoded, autolinkable HTML text node.
/// The caller selects eligible nodes and validates destinations. Bare domains and
/// Markdown syntax have no special meaning here.
pub fn autolink_ranges(text: &str) -> impl Iterator<Item = Range<usize>> + '_ {
    URL_PATTERN.find_iter(text).map(|found| {
        let start = found.start();
        start..start + trimmed_len(found.as_str())
    })
}

fn trimmed_len(raw: &str) -> usize {
    const TRAILING: [char; 8] = ['.', ',', ';', ':', '!', '?', '\'', '"'];
    let mut url = raw.trim_end_matches(TRAILING);
    if !url.ends_with([')', ']']) {
        return url.len();
    }

    // Only unmatched closing punctuation is outside the URL.
    let (mut parens, mut brackets) = (0isize, 0isize);
    for byte in url.bytes() {
        match byte {
            b')' => parens += 1,
            b'(' => parens -= 1,
            b']' => brackets += 1,
            b'[' => brackets -= 1,
            _ => (),
        }
    }
    loop {
        match url.as_bytes().last() {
            Some(b')') if parens > 0 => parens -= 1,
            Some(b']') if brackets > 0 => brackets -= 1,
            _ => return url.len(),
        }
        url = url[..url.len() - 1].trim_end_matches(TRAILING);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_schemes_at_any_offset_in_a_decoded_node() {
        let node = "👈FollowHTTPS://example.org/one<http://two.test> www.example.net //other.test";
        let urls: Vec<_> = autolink_ranges(node).map(|range| &node[range]).collect();
        assert_eq!(urls, ["HTTPS://example.org/one", "http://two.test"]);
    }

    #[test]
    fn leaves_trailing_punctuation_outside_balanced_destinations() {
        let node = "(https://a.test/A_(b)). [https://b.test/q[x]!],\n'https://c.test?x=1&y=2'.";
        let urls: Vec<_> = autolink_ranges(node).map(|range| &node[range]).collect();
        assert_eq!(
            urls,
            [
                "https://a.test/A_(b)",
                "https://b.test/q[x]",
                "https://c.test?x=1&y=2"
            ]
        );
    }
}
