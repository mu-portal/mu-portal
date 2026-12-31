//! The statusline: one row of segments about the current world.

use mu_config::Segment;

use std::ops::Range;

use crate::editor_counts;
use crate::keymap::Hint;
use crate::model::Model;
use mu_model::{Level, clean};

/// The text between two segments of one side.
const BETWEEN: &str = " | ";

/// The row of the statusline with no current world, in front of the notice.
const NO_WORLD: &str = "no world";

/// A time of `ms` milliseconds as `M:SS`, or as `H:MM:SS` from one hour. A time before 0 is
/// `0:00`.
#[must_use]
pub fn time(ms: i64) -> String {
    let seconds = ms.max(0) / 1000;
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// The value of `segment` for the current world, or none for a segment with no value now. The
/// segment `notice` holds no world, so it has its value with no current world too.
fn value(model: &Model, segment: Segment) -> Option<String> {
    if segment == Segment::Notice {
        return model
            .status_notice()
            .map(|shown| model.led(Level::Info, &shown.text));
    }
    let world = model.seen.focused()?;
    match segment {
        Segment::World => Some(clean(&world.name)),
        Segment::State => world.state.name().map(str::to_owned),
        Segment::Connected => world.connected_ms.map(|since| time(model.now_ms - since)),
        Segment::Idle => world.sent_ms.map(|since| time(model.now_ms - since)),
        Segment::Typed => Some(editor_counts::chars(&model.input()).to_string()),
        Segment::Notice => None,
    }
}

/// The text of one side, and the bytes of the segment `notice` in it.
fn side(model: &Model, segments: &[Segment]) -> (String, Option<Range<usize>>) {
    let mut text = String::new();
    let mut notice = None;
    for (segment, value) in segments
        .iter()
        .filter_map(|segment| value(model, *segment).map(|value| (*segment, value)))
    {
        if !text.is_empty() {
            text.push_str(BETWEEN);
        }
        if segment == Segment::Notice {
            notice = Some(text.len()..text.len() + value.len());
        }
        text.push_str(&value);
    }
    (text, notice)
}

/// The row of the statusline in `width` columns: the left segments from the left edge, and the
/// right segments to the right edge. If the two sides do not fit, the right side shows in
/// full and the left side is cut at its end. With no current world, the row is `no world` and
/// the segment `notice` of either side.
#[must_use]
pub fn row(model: &Model, width: u16) -> String {
    cells(model, width).0
}

/// The row of [`row`], and the bytes of each copy of the segment `notice` in it, in order.
pub(crate) fn cells(model: &Model, width: u16) -> (String, Vec<Range<usize>>) {
    let configuration = &model.seen.configuration;
    let segments = (&configuration.left, &configuration.right);
    let width = usize::from(width);
    let profile = &model.caps.profile;
    if !model.waiting().is_empty() {
        let text = hint(model);
        let cut = profile.cut(&text, width, false).0.len();
        return (text[..cut].to_owned(), Vec::new());
    }
    if model.seen.focus.is_none() {
        let (left, right) = segments;
        let notice = (left.contains(&Segment::Notice) || right.contains(&Segment::Notice))
            .then(|| value(model, Segment::Notice))
            .flatten();
        let mut text = NO_WORLD.to_owned();
        let range = notice.map(|notice| {
            text.push_str(BETWEEN);
            let start = text.len();
            text.push_str(&notice);
            start..text.len()
        });
        let cut = profile.cut(&text, width, false).0.len();
        text.truncate(cut);
        return (text, within(range, 0, cut).into_iter().collect());
    }
    let (left, left_notice) = side(model, segments.0);
    let (right, right_notice) = side(model, segments.1);
    // The right side shows in full as far as the row has room, from its end.
    let (right_cut, right_width) = profile.cut(&right, width, true);
    let right_start = right.len() - right_cut.len();
    if right_cut.is_empty() {
        let left_cut = profile.cut(&left, width, false).0;
        let notice = within(left_notice, 0, left_cut.len());
        return (left_cut.to_owned(), notice.into_iter().collect());
    }
    // One column stays free between the two sides.
    let (left_cut, left_width) = profile.cut(&left, (width - right_width).saturating_sub(1), false);
    let gap = " ".repeat(width - right_width - left_width);
    let text = format!("{left_cut}{gap}{right_cut}");
    let right_at = left_cut.len() + gap.len();
    let left_range = within(left_notice, 0, left_cut.len());
    let right_range = within(right_notice, right_start, right.len())
        .map(|range| range.start - right_start + right_at..range.end - right_start + right_at);
    (text, left_range.into_iter().chain(right_range).collect())
}

/// The hint of a waiting key sequence: its steps so far, then `: ` and each next step, two
/// spaces between them. A step that ends a sequence shows the name of its entry, then a space and
/// the argument of its binding, if it has one. A step that goes on shows the group of the entries
/// under it, or `more` if they are in more than one group.
fn hint(model: &Model) -> String {
    let words: Vec<String> = model.waiting().iter().map(ToString::to_string).collect();
    let next: Vec<String> = model
        .keymap()
        .hint(model.waiting())
        .into_iter()
        .map(|(step, leads)| match leads {
            Hint::Entry(bound) => match &bound.arg {
                Some(arg) => format!("{step} {} {arg}", bound.entry.entry().name),
                None => format!("{step} {}", bound.entry.entry().name),
            },
            Hint::Under(entries) => match entries.first().map(|entry| entry.entry().group) {
                Some(group) if entries.iter().all(|entry| entry.entry().group == group) => {
                    format!("{step} {}", group.heading())
                }
                _ => format!("{step} more"),
            },
        })
        .collect();
    format!("{}: {}", words.join(" "), next.join("  "))
}

/// The part of `range` between the bytes `start` and `end`, if it is not empty.
fn within(range: Option<Range<usize>>, start: usize, end: usize) -> Option<Range<usize>> {
    range
        .map(|range| range.start.max(start)..range.end.min(end))
        .filter(|range| range.start < range.end)
}
