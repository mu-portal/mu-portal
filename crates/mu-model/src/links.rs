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

/// Whether no URL that the finder gives goes on past a `c` that follows it. The finder ends a URL
/// in front of each of the signs, and at most white space. It takes other white space into the
/// URL, so that space does not follow it.
fn ends_a_url(c: char) -> bool {
    c.is_whitespace() || matches!(c, '<' | '>' | '"' | '|' | '`')
}

/// The bytes of the first URL that `finder` finds in `text` from the byte `from` on.
///
/// A finder ends a URL in front of a fragment that follows its host at once. So a second search
/// reads the same text with a `/` in front of the fragment, and the rules of the finder give the
/// end.
fn next_url(finder: &LinkFinder, text: &str, from: usize) -> Option<Range<usize>> {
    let found = finder.links(&text[from..]).next()?;
    let range = from + found.start()..from + found.end();
    let rest = &text[range.end..];
    if !rest.starts_with('#') {
        return Some(range);
    }
    let fragment = rest.split(char::is_whitespace).next().unwrap_or_default();
    let with_slash = format!("{}/{fragment}", &text[from..range.end]);
    let end = finder
        .links(&with_slash)
        .next()
        .map_or(range.end, |whole| range.end.max(from + whole.end() - 1));
    Some(range.start..end)
}

/// The links in the first 8 KiB of `text`, in order. A URL that this limit can cut is no link, and
/// neither is one with a lost character in it or directly after it, which can be a part of it.
#[must_use]
pub fn links_in(text: &str) -> Vec<Link> {
    let start = &text[..text.floor_char_boundary(TEXT_MAX)];
    let is_cut = start.len() < text.len();
    let mut finder = LinkFinder::new();
    finder.kinds(&[LinkKind::Url]);
    let mut links = Vec::new();
    let mut from = 0;
    while let Some(range) = next_url(&finder, start, from) {
        from = range.end;
        let rest = &start[range.end..];
        if is_cut && !rest.contains(ends_a_url) {
            break;
        }
        if rest.starts_with(is_lost) {
            continue;
        }
        if let Some(target) = Target::new(&start[range.clone()]) {
            links.push(Link { range, target });
        }
    }
    links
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
            found("https://bücher.example.com/"),
            [(
                "https://bücher.example.com/",
                "https://xn--bcher-kva.example.com/".to_owned()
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
    fn a_fragment_after_the_host() {
        for (text, url, target) in [
            (
                "See https://example.com#rules, please",
                "https://example.com#rules",
                "https://example.com/#rules",
            ),
            (
                "(http://example.com:8080#a.b/c)",
                "http://example.com:8080#a.b/c",
                "http://example.com:8080/#a.b/c",
            ),
            (
                "https://example.com#https://example.org/ a",
                "https://example.com#https://example.org/",
                "https://example.com/#https://example.org/",
            ),
        ] {
            assert_eq!(found(text), [(url, target.to_owned())], "{text:?}");
        }
    }

    #[test]
    fn a_fragment_after_the_host_ends_as_after_a_path() {
        // The finder reads `https://example.com/#a` without help.
        for (before, after) in [
            ("'", "','https://example.org/b'"),
            ("\"", "\",\"https://example.org/b\""),
            ("(", "), https://example.org/b"),
            ("[", "](https://example.org/b)"),
            ("", "'s https://example.org/b"),
            ("é", "|https://example.org/b"),
            ("x", "...https://example.org/b"),
        ] {
            let ends = |url: &str| -> Vec<String> {
                found(&format!("{before}{url}{after}"))
                    .into_iter()
                    .map(|(_, target)| target)
                    .collect()
            };
            assert_eq!(
                ends("https://example.com#a"),
                ends("https://example.com/#a"),
                "{before:?} {after:?}"
            );
        }
    }

    #[test]
    fn a_fragment_after_the_host_that_is_not_safe() {
        for text in [
            "https://example.com#a\u{fffd}b".to_owned(),
            "https://example.com#a\u{7}b".to_owned(),
            format!("https://example.com#{}", "a".repeat(TARGET_MAX)),
            format!("{:<1$}https://example.com#abc end", "", TEXT_MAX - 21),
        ] {
            assert_eq!(found(&text), [], "{text:?}");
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
    fn a_complete_url_in_a_line_that_the_limit_cuts() {
        let url = "https://example.com/map";
        for end in [' ', '<', '>', '"', '|', '`'] {
            let text = format!("{url}{end}{}", "a".repeat(TEXT_MAX));
            assert_eq!(found(&text), same(url), "{end:?}");
        }
        // A URL can go on after `.`, `,` and `'`, and after `)` in some places. The text after
        // the limit starts right after the sign here, so the sign is what follows the URL.
        for part in ['.', ',', ')', '\''] {
            let start = format!("{:<1$}{url}{part}", "", TEXT_MAX - url.len() - 1);
            assert_eq!(found(&format!("{start}b end")), [], "{part:?}");
        }
    }

    #[test]
    fn a_character_across_the_end_of_the_searched_text() {
        let text = format!("https://example.com/map {:a<1$}é", "", TEXT_MAX - 25);
        assert!(!text.is_char_boundary(TEXT_MAX));
        assert_eq!(found(&text), same("https://example.com/map"));
    }

    /// Texts of the characters that change where the finder starts or ends a URL.
    fn around() -> impl Strategy<Value = String> {
        let part = prop::sample::select(vec![
            "'",
            "\"",
            "`",
            "(",
            ")",
            "[",
            "]",
            "{",
            "}",
            "<",
            ">",
            "|",
            "+",
            "-",
            ".",
            ",",
            ":",
            ";",
            "!",
            "?",
            "*",
            "1",
            "a",
            "é",
            "日",
            " ",
            "/",
            "#",
            "https://example.org/b",
            "http://b.example.org",
        ]);
        prop::collection::vec(part, 0..8).prop_map(|parts| parts.concat())
    }

    proptest! {
        #[test]
        fn a_text_with_no_fragment_has_the_links_of_the_finder(text in around()) {
            let text = text.replace('#', "");
            let of_the_finder: Vec<Target> = LinkFinder::new()
                .kinds(&[LinkKind::Url])
                .links(&text)
                .filter_map(|link| Target::new(link.as_str()))
                .collect();
            let targets: Vec<Target> = links_in(&text).into_iter().map(|link| link.target).collect();
            prop_assert_eq!(targets, of_the_finder);
        }

        #[test]
        fn a_fragment_after_the_host_ends_as_one_after_a_path(
            before in around(),
            after in around(),
        ) {
            let targets = |url: &str| -> Vec<String> {
                found(&format!("{before}{url}{after}"))
                    .into_iter()
                    // A URL that is a part of a longer one gets no `/` for its path.
                    .map(|(_, target)| target.replace("example.com/#a", "example.com#a"))
                    .collect()
            };
            // The finder reads the second URL without help.
            prop_assert_eq!(targets("https://example.com#a"), targets("https://example.com/#a"));
        }

        #[test]
        fn each_target_is_printable_and_short(
            parts in prop::collection::vec(
                prop_oneof![
                    Just("https://".to_owned()),
                    Just("http://example.com/".to_owned()),
                    Just("http://example.com#".to_owned()),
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
