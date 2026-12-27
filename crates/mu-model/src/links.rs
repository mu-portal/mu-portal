//! The links of a text: where each URL of a web page is, and the target that it opens. A client
//! draws them in its own way.

use std::ops::Range;

use linkify::{LinkFinder, LinkKind};
use url::Url;

/// The most bytes of a text that [`links_in`] searches.
const TEXT_MAX: usize = 8 * 1024;

/// The most bytes of a target. Ghostty reads at most 2,048 bytes of one OSC sequence, and a
/// terminal client puts more than the target into it.
const TARGET_MAX: usize = 1900;

/// The URL that a link opens, in its encoded form: an `http` or `https` URL of at most 1,900
/// bytes, each one from 33 to 126. Only [`links_in`] makes one, so a target can go into an escape
/// sequence as it is.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Target(String);

impl Target {
    /// The target of the URL `text`, or none if it is not safe or too long.
    fn new(text: &str) -> Option<Self> {
        if text.contains(is_lost) {
            return None;
        }
        let url = Url::parse(text).ok()?;
        let safe = matches!(url.scheme(), "http" | "https")
            && url.as_str().len() <= TARGET_MAX
            && url.as_str().bytes().all(|byte| byte.is_ascii_graphic());
        safe.then(|| Self(url.into()))
    }

    /// The URL.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A URL in a text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    /// The bytes of the URL in the text.
    pub range: Range<usize>,
    /// What the link opens.
    pub target: Target,
}

/// Whether `c` is a control character, or the sign that [`clean`](crate::clean) puts in its place.
/// With one of them, a URL is not the one that the game sent.
fn is_lost(c: char) -> bool {
    c == char::REPLACEMENT_CHARACTER || c.is_control()
}

/// The links in the first 8 KiB of `text`, in order. A URL that this limit can cut is no link, and
/// neither is one next to a lost character, which can be a part of it.
#[must_use]
pub fn links_in(text: &str) -> Vec<Link> {
    let start = &text[..text.floor_char_boundary(TEXT_MAX)];
    let is_cut = start.len() < text.len();
    LinkFinder::new()
        .kinds(&[LinkKind::Url])
        .links(start)
        .take_while(|link| !is_cut || start[link.end()..].contains(char::is_whitespace))
        .filter(|link| !start[link.end()..].starts_with(is_lost))
        .filter_map(|link| {
            Some(Link {
                range: link.start()..link.end(),
                target: Target::new(link.as_str())?,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// The text and the target of each link in `text`.
    fn found(text: &str) -> Vec<(&str, String)> {
        links_in(text)
            .into_iter()
            .map(|link| (&text[link.range], link.target.0))
            .collect()
    }

    fn same(url: &str) -> Vec<(&str, String)> {
        vec![(url, url.to_owned())]
    }

    /// `https://example.com/` and as many `a` as give `len` bytes.
    fn url_of(len: usize) -> String {
        format!("{:a<len$}", "https://example.com/")
    }

    #[test]
    fn a_url_in_a_sentence() {
        assert_eq!(
            found("See https://example.com/map, please"),
            same("https://example.com/map")
        );
    }

    #[test]
    fn another_scheme() {
        assert_eq!(
            found("file:///etc/passwd ftp://example.com/a javascript:alert(1)"),
            []
        );
    }

    #[test]
    fn a_letter_outside_ascii() {
        assert_eq!(
            found("https://example.com/café"),
            [(
                "https://example.com/café",
                "https://example.com/caf%C3%A9".to_owned()
            )]
        );
    }

    #[test]
    fn a_host_outside_ascii() {
        assert_eq!(
            found("https://bücher.example/"),
            [(
                "https://bücher.example/",
                "https://xn--bcher-kva.example/".to_owned()
            )]
        );
    }

    #[test]
    fn a_lost_character_in_each_part_of_a_url() {
        for text in [
            "https://example.com/a\u{fffd}b",
            "https://exam\u{fffd}ple.com/a",
            "https://example.com/a\u{fffd}",
            "https://example.com/a\u{7}b",
        ] {
            assert_eq!(found(text), [], "{text:?}");
        }
    }

    #[test]
    fn the_longest_link() {
        let longest = url_of(TARGET_MAX);
        assert_eq!(found(&longest), same(&longest));
        assert_eq!(found(&url_of(TARGET_MAX + 1)), []);
    }

    #[test]
    fn the_limit_counts_the_encoded_form() {
        // Each `é` has 2 bytes in the text and 6 in the target.
        let encoded_in = |len: usize| {
            let letters = "é".repeat(300);
            format!("{}{letters}", url_of(len - 6 * 300))
        };
        assert_eq!(found(&encoded_in(TARGET_MAX)).len(), 1);
        assert_eq!(found(&encoded_in(TARGET_MAX + 1)), []);
    }

    #[test]
    fn a_url_at_the_end_of_the_searched_text() {
        let url = "https://example.com/a.b/c";
        for inside in 1..url.len() {
            let text = format!("{:<1$}{url} end", "", TEXT_MAX - inside);
            assert_eq!(found(&text), [], "{inside} bytes of the URL are inside");
        }
    }

    #[test]
    fn a_url_before_the_end_of_the_searched_text() {
        let url = "https://example.com/map";
        let text = format!("{:<1$}{url} end", "", TEXT_MAX - url.len() - 1);
        assert_eq!(found(&text), same(url));
    }

    #[test]
    fn a_character_across_the_end_of_the_searched_text() {
        let text = format!("https://example.com/map {:a<1$}é", "", TEXT_MAX - 25);
        assert!(!text.is_char_boundary(TEXT_MAX));
        assert_eq!(found(&text), same("https://example.com/map"));
    }

    proptest! {
        #[test]
        fn each_target_is_printable_and_short(
            parts in prop::collection::vec(
                prop_oneof![
                    Just("https://".to_owned()),
                    Just("http://example.com/".to_owned()),
                    Just(" ".to_owned()),
                    "\\PC{0,8}",
                    any::<char>().prop_map(String::from),
                    (any::<char>(), 1..900usize).prop_map(|(c, count)| c.to_string().repeat(count)),
                ],
                0..12,
            ),
        ) {
            let text = parts.concat();
            for link in links_in(&text) {
                let target = link.target.as_str();
                prop_assert!(target.len() <= 1900);
                prop_assert!(target.bytes().all(|byte| (33..=126).contains(&byte)));
                prop_assert!(target.starts_with("http://") || target.starts_with("https://"));
                prop_assert!(text.get(link.range).is_some());
            }
        }
    }
}
