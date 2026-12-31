//! The readout of the text of an editor: its counts, and the words that show them in the columns
//! of the editor.

use mu_config::{CountLabels, CountPart, EditorCounts};
use mu_model::{DRAFT_MAX, line_count, over_draft_max};

use crate::width::Profile;

/// The sign between two counts.
const BETWEEN: &str = " · ";

/// What the readout says for a text over the draft limit.
const NOT_SAVED: &str = "over 1 MiB, not saved";

/// The count of characters of `text`, as the readout and the segment `typed` show it.
pub(crate) fn chars(text: &str) -> usize {
    text.chars().count()
}

/// The counts of one text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Counts {
    chars: usize,
    words: usize,
    lines: usize,
    bytes: usize,
}

/// The readout of one editor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Readout {
    /// The counts, with one blank on each side.
    pub(crate) text: String,
    /// Whether the text is over the draft limit.
    pub(crate) over: bool,
}

impl Counts {
    /// The counts of `text`, which has an LF between each two lines.
    pub(crate) fn of(text: &str) -> Self {
        Self {
            chars: chars(text),
            words: text.split_whitespace().count(),
            lines: text.split('\n').count(),
            bytes: text.len(),
        }
    }

    /// Whether the text is empty.
    pub(crate) const fn is_empty(&self) -> bool {
        self.bytes == 0
    }

    /// The readout that `settings` gives an editor of `columns` columns. It leaves one cell of the
    /// divider line beside it. None for an empty list, and if no form fits.
    pub(crate) fn readout(
        &self,
        settings: &EditorCounts,
        columns: usize,
        profile: &Profile,
    ) -> Option<Readout> {
        if settings.show.is_empty() {
            return None;
        }
        let over = over_draft_max(self.bytes);
        let mut parts = settings.show.clone();
        if over && !parts.contains(&CountPart::Limit) {
            parts.push(CountPart::Limit);
        }
        // The warning stays to the last, so the characters go in place of the limit.
        let last = if over {
            CountPart::Chars
        } else {
            CountPart::Limit
        };
        let mut left_out = [CountPart::Lines, CountPart::Words, last].into_iter();
        while !parts.is_empty() {
            let words: Vec<String> = parts
                .iter()
                .map(|part| self.word(*part, settings.labels, over))
                .collect();
            let text = format!(" {} ", words.join(BETWEEN));
            if profile.width_of(&text) < columns {
                return Some(Readout { text, over });
            }
            let next = left_out.next()?;
            parts.retain(|part| *part != next);
        }
        None
    }

    /// The words of the count `part`.
    fn word(&self, part: CountPart, labels: CountLabels, over: bool) -> String {
        let (count, letter, one, many) = match part {
            CountPart::Chars => (self.chars, 'c', "char", "chars"),
            CountPart::Words => (self.words, 'w', "word", "words"),
            CountPart::Lines => (self.lines, 'l', "line", "lines"),
            CountPart::Limit if over => return NOT_SAVED.to_owned(),
            CountPart::Limit => return self.share(labels),
        };
        match labels {
            CountLabels::Words if part == CountPart::Lines => line_count(count),
            CountLabels::Words => format!("{count} {}", if count == 1 { one } else { many }),
            CountLabels::Letters => format!("{count}{letter}"),
            CountLabels::Bare => count.to_string(),
        }
    }

    /// The bytes of the text as a part of the draft limit.
    fn share(&self, labels: CountLabels) -> String {
        let percent = match self.bytes.saturating_mul(100) / DRAFT_MAX {
            0 => "<1%".to_owned(),
            percent => format!("{percent}%"),
        };
        match labels {
            CountLabels::Words => format!("{percent} of 1 MiB"),
            CountLabels::Letters | CountLabels::Bare => percent,
        }
    }
}
