//! The pictures that the lines of a game name.

use linkify::{LinkFinder, LinkKind};
use mu_core::{Event, EventKind, Source, rules};
use url::Url;

/// The most pictures that one line names.
const PER_LINE: usize = 4;

/// The bytes of the visible text that the finder looks at.
const TEXT_MAX: usize = 8 * 1024;

/// The longest URL in bytes.
const URL_MAX: usize = 2048;

/// The ends of a path that name a picture, in lowercase.
const EXTENSIONS: [&str; 5] = [".png", ".jpg", ".jpeg", ".gif", ".webp"];

/// What the server accepts as the URL of a picture.
#[derive(Clone, Debug)]
pub struct Rules {
    port: u16,
}

impl Rules {
    /// The rules of the released server: only the port of `https`.
    #[must_use]
    pub fn public() -> Self {
        Self { port: 443 }
    }

    /// Whether the server may ask for `url`, as far as the URL alone tells it.
    fn allowed(&self, url: &Url) -> bool {
        url.scheme() == "https"
            && url.has_host()
            && url.username().is_empty()
            && url.password().is_none()
            && url.port_or_known_default() == Some(self.port)
            && url.as_str().len() <= URL_MAX
    }

    /// The URLs of the pictures that `event` names: those of a line from the game that shows in
    /// some stream of the user. The setting of the world is not part of it.
    #[must_use]
    pub fn of_event(&self, event: &Event) -> Vec<String> {
        let is_shown = event.streams.names().iter().any(|name| !name.is_internal());
        if event.kind != EventKind::Line || event.source != Source::Game || !is_shown {
            return Vec::new();
        }
        self.find(&event.text)
    }

    /// The URLs of the pictures in the visible text of `line`, in their order and each one time.
    fn find(&self, line: &str) -> Vec<String> {
        let visible = rules::plain(line);
        let text = &visible[..visible.floor_char_boundary(TEXT_MAX)];
        let is_cut = text.len() < visible.len();
        let mut found: Vec<String> = Vec::new();
        for link in LinkFinder::new().kinds(&[LinkKind::Url]).links(text) {
            // The end of a link in the last word of a cut text is not known.
            if is_cut && !text[link.end()..].contains(char::is_whitespace) {
                break;
            }
            let link = link.as_str();
            if self.names_picture(link) && !found.iter().any(|known| known == link) {
                found.push(link.to_owned());
                if found.len() == PER_LINE {
                    break;
                }
            }
        }
        found
    }

    fn names_picture(&self, link: &str) -> bool {
        link.len() <= URL_MAX
            && Url::parse(link).is_ok_and(|url| {
                let path = url.path().to_ascii_lowercase();
                self.allowed(&url) && EXTENSIONS.iter().any(|end| path.ends_with(end))
            })
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn find(line: &str) -> Vec<String> {
        Rules::public().find(line)
    }

    /// A URL of a picture with `len` bytes that starts with `start`.
    fn url_of(start: &str, len: usize) -> String {
        let name = "a".repeat(len - start.len() - ".png".len());
        format!("{start}{name}.png")
    }

    #[test]
    fn a_url_in_a_line() {
        assert_eq!(
            find("Image: https://example.com/aria.jpg"),
            ["https://example.com/aria.jpg"]
        );
    }

    #[test]
    fn punctuation_around_a_url() {
        assert_eq!(
            find("(see https://example.com/a.png), or <https://example.com/b.GIF?size=2>."),
            [
                "https://example.com/a.png",
                "https://example.com/b.GIF?size=2"
            ]
        );
    }

    #[test]
    fn a_color_inside_a_url() {
        assert_eq!(
            find("https://example.com/\u{1b}[31maria.png\u{1b}[0m"),
            ["https://example.com/aria.png"]
        );
    }

    #[test]
    fn urls_that_are_no_pictures() {
        for line in [
            "http://example.com/a.png",
            "https://example.com/a",
            "https://example.com/?f=a.png",
            "https://u:p@example.com/a.png",
            "https://u@example.com/a.png",
            "https://example.com:8443/a.png",
            "example.com/a.png",
        ] {
            assert_eq!(find(line), Vec::<String>::new(), "{line}");
        }
    }

    #[test]
    fn four_pictures_at_most() {
        let urls = ["a", "b", "c", "d", "e"].map(|name| format!("https://example.com/{name}.png"));
        assert_eq!(find(&urls.join(" ")), urls[..4]);
    }

    #[test]
    fn one_url_two_times() {
        let url = "https://example.com/a.webp";
        assert_eq!(find(&format!("{url} {url}")), [url]);
    }

    #[test]
    fn a_long_url() {
        let url = url_of("https://example.com/", 2049);
        assert_eq!(find(&url), Vec::<String>::new());
    }

    #[test]
    fn the_longest_url() {
        let url = url_of("https://example.com:443/", 2048);
        assert_eq!(find(&url), [url]);
    }

    #[test]
    fn a_url_after_8_kib() {
        let line = format!("{} https://example.com/a.png", "a".repeat(8192));
        assert_eq!(find(&line), Vec::<String>::new());
    }

    #[test]
    fn a_url_over_the_end_of_the_8_kib() {
        let url = "https://example.com/a.png";
        for rest in ["/x", "./x", ")x"] {
            // The text ends directly after the URL, or after the mark that follows it.
            for over in 0..rest.len() {
                let before = " ".repeat(8192 - url.len() - over);
                let line = format!("{before}{url}{rest}");
                assert_eq!(find(&line), Vec::<String>::new(), "{rest} {over}");
            }
        }
    }

    /// Text that often holds a URL, or a part of one.
    fn lines() -> impl Strategy<Value = String> {
        let part = prop_oneof![
            Just("https://".to_owned()),
            Just("http://".to_owned()),
            Just("example.com".to_owned()),
            Just("u:p@".to_owned()),
            Just(":8443".to_owned()),
            Just("/a.png".to_owned()),
            Just("/b.JPEG ".to_owned()),
            Just("https://example.com/c.gif ".to_owned()),
            Just("\u{1b}[31m".to_owned()),
            "[ -~]{1,3}",
            any::<char>().prop_map(String::from),
            (1_usize..3000).prop_map(|count| "x".repeat(count)),
        ];
        prop::collection::vec(part, 0..40).prop_map(|parts| parts.concat())
    }

    proptest! {
        #[test]
        fn each_found_url_is_allowed(line in lines()) {
            let found = find(&line);
            prop_assert!(found.len() <= 4);
            for url in &found {
                prop_assert!(Rules::public().allowed(&Url::parse(url).unwrap()), "{url}");
                prop_assert!(rules::plain(&line).contains(url.as_str()), "{url}");
            }
        }
    }
}
