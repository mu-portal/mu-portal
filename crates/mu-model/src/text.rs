//! The text of a line.

use std::borrow::Cow;

use mu_config::ansi::SCREEN;

use crate::convert::offset;
use crate::edge::{StyleRun, StyledText};
use crate::hidden::hidden_in;

/// `text` with no control character and no hidden character, so remote text can neither send a
/// sequence to a terminal nor override the direction of the text after it.
#[must_use]
pub fn clean(text: &str) -> String {
    let hidden = hidden_in(text);
    text.char_indices()
        .filter(|(at, _)| hidden.binary_search(at).is_err())
        .map(|(_, c)| SCREEN.map(c))
        .collect()
}

/// `text` as [`clean`] gives it, with its runs in the order of their start. If a char changes or
/// goes, or the runs are not in order, each end of a run moves to the same char in the new text. An
/// end inside a char moves to the start of the next char, and a run that then holds no char goes.
/// Else the text comes back as it is. The text says if a hidden character was left out, now or
/// before.
#[must_use]
pub fn clean_styled(text: &StyledText) -> Cow<'_, StyledText> {
    without(text, &hidden_in(&text.text))
}

/// `text` with no control character. Each hidden character stays.
pub(crate) fn without_controls(text: &StyledText) -> Cow<'_, StyledText> {
    without(text, &[])
}

/// `text` with no control character and without the chars at the bytes `gone`, which are in order.
/// Its runs move as [`clean_styled`] says.
fn without<'a>(text: &'a StyledText, gone: &[usize]) -> Cow<'a, StyledText> {
    let keeps = gone.is_empty() && SCREEN.keeps(&text.text);
    if keeps && text.runs.is_sorted_by_key(|run| run.start) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.text.len());
    // The start of each char in the old text and in the new one.
    let mut starts: Vec<(u32, u32)> = Vec::new();
    for (at, c) in text.text.char_indices() {
        starts.push((offset(at), offset(out.len())));
        if gone.binary_search(&at).is_err() {
            out.push(SCREEN.map(c));
        }
    }
    let end = offset(out.len());
    let moved = |byte: u32| {
        let next = starts.partition_point(|(at, _)| *at < byte);
        starts.get(next).map_or(end, |(_, at)| *at)
    };
    let mut runs: Vec<StyleRun> = text
        .runs
        .iter()
        .map(|run| StyleRun {
            start: moved(run.start),
            end: moved(run.end),
            style: run.style,
        })
        .filter(|run| run.start < run.end)
        .collect();
    runs.sort_by_key(|run| run.start);
    Cow::Owned(StyledText {
        text: out,
        runs,
        left_out: text.left_out || !gone.is_empty(),
    })
}

/// The parts of the sent text `text` between each `line_break`, or the whole text for none. A line
/// break can hold a character that [`clean`] or `plain` changes, so `text` is the text as sent.
pub(crate) fn parts<'a>(text: &'a str, line_break: Option<&str>) -> Vec<&'a str> {
    match line_break {
        Some(line_break) if !line_break.is_empty() => text.split(line_break).collect(),
        _ => vec![text],
    }
}

/// The rows of the echo line of a player event. With a `line_break`, `text` splits at each one: the
/// first part goes after `> `, and each other part after two spaces. With none, the text is one row
/// after `> `. Each part shows as [`clean`] gives it.
#[must_use]
pub fn echo_rows(text: &str, line_break: Option<&str>) -> Vec<String> {
    parts(text, line_break)
        .into_iter()
        .enumerate()
        .map(|(index, part)| {
            let prefix = if index == 0 { "> " } else { "  " };
            format!("{prefix}{}", clean(part))
        })
        .collect()
}
