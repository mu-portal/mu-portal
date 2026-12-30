//! A text of several lines in one row of a list next to the editor.

use ratatui::style::Style;
use ratatui::text::Span;
use unicode_segmentation::UnicodeSegmentation;

use crate::entry_view::{Styles, marked};
use crate::width::Profile;

/// The sign of a line break in a row.
const BREAK: &str = "\u{23ce}";
/// The end of a row that does not show its whole text.
pub(crate) const ELLIPSIS: &str = "\u{2026}";

/// The spans of `text` in `width` cells, with the graphemes at the places `matched` in
/// `styles.matched`. Each line break is `⏎` in `styles.filter`, and each tab is one space. A text
/// that does not fit ends with `…`. The widths come from `profile`.
pub(crate) fn text_row(
    text: &str,
    matched: &[u32],
    styles: &Styles,
    width: usize,
    profile: &Profile,
) -> Vec<Span<'static>> {
    let (shown, fits) = cut(text, width, profile);
    let mut spans = Vec::new();
    let mut place = 0;
    for piece in shown.split_inclusive(['\n', '\t']) {
        let words = piece.trim_end_matches(['\n', '\t']);
        spans.extend(marked(
            words,
            place,
            matched,
            Style::default(),
            styles.matched,
        ));
        if piece.ends_with('\n') {
            spans.push(Span::styled(BREAK, styles.filter));
        } else if piece.ends_with('\t') {
            spans.push(Span::raw(" "));
        }
        let count = piece.graphemes(true).count();
        place = place.saturating_add(u32::try_from(count).unwrap_or(u32::MAX));
    }
    if !fits {
        spans.push(Span::raw(ELLIPSIS));
    }
    spans
}

/// `text` with one space for each tab, as a search text holds it.
pub(crate) fn one_line(text: &str) -> String {
    text.replace('\t', " ")
}

/// The start of `text` that shows in `width` cells, and whether it is the whole text. The start
/// of a text that does not fit leaves the cells of `…` free.
fn cut<'a>(text: &'a str, width: usize, profile: &Profile) -> (&'a str, bool) {
    let room = width.saturating_sub(profile.width(ELLIPSIS));
    let mut used = 0;
    let mut kept = 0;
    for (at, grapheme) in text.grapheme_indices(true) {
        used += match grapheme {
            "\n" => profile.width(BREAK),
            "\t" => 1,
            _ => profile.width(grapheme),
        };
        if used > width {
            return (&text[..kept], false);
        }
        if used <= room {
            kept = at + grapheme.len();
        }
    }
    (text, true)
}
