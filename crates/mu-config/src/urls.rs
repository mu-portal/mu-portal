//! The URLs of a line of a game: the one finder of the server and of the clients, so they agree on
//! where a URL starts and ends.

use std::ops::Range;

use linkify::{LinkFinder, LinkKind};

/// The most bytes of a text that [`urls_in`] searches.
pub const TEXT_MAX: usize = 8 * 1024;

/// The bytes of each URL in the first 8 KiB of `text`, in order. A URL that this limit can cut is
/// not one of them, and neither is one after it.
pub fn urls_in(text: &str) -> impl Iterator<Item = Range<usize>> + '_ {
    let start = &text[..text.floor_char_boundary(TEXT_MAX)];
    let is_cut = start.len() < text.len();
    let mut finder = LinkFinder::new();
    finder.kinds(&[LinkKind::Url]);
    let mut from = 0;
    std::iter::from_fn(move || {
        let range = next_url(&finder, start, from)?;
        from = range.end;
        Some(range)
    })
    .take_while(move |range| !is_cut || start[range.end..].contains(ends_a_url))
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
