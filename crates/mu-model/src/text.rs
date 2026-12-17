//! The text of a line.

use std::borrow::Cow;

use mu_config::ansi::SCREEN;

use crate::convert::offset;
use crate::edge::{StyleRun, StyledText};

/// `text` with no control character, so remote text cannot send a sequence to a terminal.
#[must_use]
pub fn clean(text: &str) -> String {
    text.chars().map(|c| SCREEN.map(c)).collect()
}

/// `text` as [`clean`] gives it, with its runs in the order of their start. If the text has a
/// char that [`clean`] replaces, each end of a run moves to the same char in the new text, and an
/// end inside a char moves to the start of the next char.
#[must_use]
pub fn clean_styled(text: &StyledText) -> Cow<'_, StyledText> {
    let keeps = SCREEN.keeps(&text.text);
    if keeps && text.runs.is_sorted_by_key(|run| run.start) {
        return Cow::Borrowed(text);
    }
    let moved = |byte: u32| {
        if keeps {
            return byte;
        }
        text.text
            .char_indices()
            .take_while(|(at, _)| offset(*at) < byte)
            .map(|(_, c)| offset(SCREEN.map(c).len_utf8()))
            .sum()
    };
    let mut runs: Vec<StyleRun> = text
        .runs
        .iter()
        .map(|run| StyleRun {
            start: moved(run.start),
            end: moved(run.end),
            style: run.style,
        })
        .collect();
    runs.sort_by_key(|run| run.start);
    Cow::Owned(StyledText {
        text: clean(&text.text),
        runs,
    })
}

/// The rows of the echo line of a player event, with the control characters of `text` replaced.
/// With a `line_break`, the text splits at each one: the first part goes after `> `, and each
/// other part after two spaces. With none, the text is one row after `> `.
#[must_use]
pub fn echo_rows(text: &str, line_break: Option<&str>) -> Vec<String> {
    let text = clean(text);
    let parts: Vec<&str> = match line_break {
        Some(line_break) if !line_break.is_empty() => text.split(line_break).collect(),
        _ => vec![text.as_str()],
    };
    parts
        .iter()
        .enumerate()
        .map(|(index, part)| {
            let prefix = if index == 0 { "> " } else { "  " };
            format!("{prefix}{part}")
        })
        .collect()
}
