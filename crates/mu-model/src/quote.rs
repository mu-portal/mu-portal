//! The rules of a quote: which texts go to a game for some lines of the journal. Each client uses
//! these rules, so a quote is the same in each of them. The module holds no state and makes no
//! call.

use std::collections::BTreeMap;

use mu_config::ansi::plain;
use mu_config::{QUOTE_END_MAX, QUOTE_PREFIX_MAX, QuoteTextError, check_quote_text};

use crate::WorldId;
use crate::edge::{FoundLine, QuoteEnds};

/// The most lines of one quote.
const LINES_MAX: usize = 1000;

/// The wait between two texts of a quote, for a world whose server gave no quote values.
const DEFAULT_WAIT_MS: u32 = 1000;

/// The quote values of a world, as the list of the worlds gave them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct QuoteValues {
    /// The text that the review step puts before each text of a quote at first.
    prefix: String,
    /// The text that replaces a character of a line.
    escape: BTreeMap<char, String>,
    /// The most bytes of one text as the game gets it. With 0, each line is its own text.
    max_bytes: u32,
    /// The wait between two texts, in milliseconds.
    wait_ms: u32,
    /// The header and the footer that the review step shows at first.
    ends: QuoteEnds,
}

impl Default for QuoteValues {
    /// The values of a world whose server gave none.
    fn default() -> Self {
        Self {
            prefix: String::new(),
            escape: BTreeMap::new(),
            max_bytes: 0,
            wait_ms: DEFAULT_WAIT_MS,
            ends: QuoteEnds::default(),
        }
    }
}

impl QuoteValues {
    /// The values of `listed`, the message of a world in the list of the worlds. With no message,
    /// the defaults. Inside a message, each value counts as it is, also a wait of 0 ms.
    pub(crate) fn of(listed: Option<&mu_proto::QuoteValues>) -> Self {
        let Some(listed) = listed else {
            return Self::default();
        };
        // A key of the table is one character.
        let escape = listed.escape.iter().filter_map(|(key, value)| {
            let mut characters = key.chars();
            let key = characters.next().filter(|_| characters.next().is_none())?;
            Some((key, value.clone()))
        });
        Self {
            prefix: listed.prefix.clone(),
            escape: escape.collect(),
            max_bytes: listed.max_bytes,
            wait_ms: listed.wait_ms,
            ends: QuoteEnds {
                header: listed.header.clone(),
                footer: listed.footer.clone(),
            },
        }
    }

    /// The prefix of the world.
    pub(crate) fn prefix(&self) -> &str {
        &self.prefix
    }

    /// The header and the footer of the world.
    pub(crate) const fn ends(&self) -> &QuoteEnds {
        &self.ends
    }

    /// The wait between two texts, in milliseconds.
    pub(crate) const fn wait_ms(&self) -> u32 {
        self.wait_ms
    }

    /// `text` with each character that is a key of the escape table replaced one time.
    fn escaped(&self, text: &str) -> String {
        let mut escaped = String::with_capacity(text.len());
        for character in text.chars() {
            match self.escape.get(&character) {
                Some(replacement) => escaped.push_str(replacement),
                None => escaped.push(character),
            }
        }
        escaped
    }
}

/// Why the core does not take a quote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// A line is one that the player sent.
    SentLine,
    /// A line is of the world of this name, and not of the world of the quote.
    OtherWorld(String),
    /// The quote has this count of lines, which is too high.
    Lines(usize),
    /// The text around the lines of this name, such as `prefix`, breaks a rule.
    Text {
        name: &'static str,
        most: usize,
        error: QuoteTextError,
    },
    /// No line holds a character other than white space.
    NoLine,
}

impl Refusal {
    /// The text of the warning for a quote to `world`.
    pub(crate) fn text(&self, world: &str) -> String {
        match self {
            Self::SentLine => "a quote takes only lines of the game".to_owned(),
            Self::OtherWorld(other) => format!("a quote for {world} takes no line of {other}"),
            Self::Lines(count) => {
                format!("a quote takes at most {LINES_MAX} lines, and this one has {count}")
            }
            Self::Text { name, most, error } => match error {
                QuoteTextError::Long(count) => format!(
                    "the {name} of a quote has at most {most} characters, and this one has {count}"
                ),
                QuoteTextError::Control => {
                    format!("the {name} of a quote takes no control character")
                }
            },
            Self::NoLine => "no line to send".to_owned(),
        }
    }
}

/// The texts of a quote.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Quote {
    /// The texts that go to the game, in order. A text holds a line feed between two lines, and
    /// the server puts the line break of the world in its place.
    pub(crate) texts: Vec<String>,
    /// The count of the lines that go, with one for a header and one for a footer.
    pub(crate) lines: usize,
}

/// The quote of `lines` for `world`, whose quote values are `values` and whose line break is
/// `line_break`, with `prefix` before each text and `ends` around the lines.
///
/// The lines go in the order of their sequence numbers, each one time. A line is blank if its
/// text holds no character other than white space, before the escape. With `max_bytes` 0 or no
/// line break, each line that is not blank is one text. Else the lines join into groups: a group
/// takes the next line while the prefix, its lines and the line break of the world for each line
/// feed are at most `max_bytes` bytes. A group never starts or ends with a blank line, and a line
/// that is too long goes alone.
///
/// The header is the first text and the footer the last one. They join no group, and the escape
/// table does not change them.
pub(crate) fn quote(
    world: WorldId,
    lines: &[FoundLine],
    values: &QuoteValues,
    line_break: Option<&str>,
    prefix: &str,
    ends: &QuoteEnds,
) -> Result<Quote, Refusal> {
    if lines.iter().any(|line| line.sent) {
        return Err(Refusal::SentLine);
    }
    if let Some(other) = lines.iter().find(|line| line.world != world) {
        return Err(Refusal::OtherWorld(other.world_name.clone()));
    }
    if lines.len() > LINES_MAX {
        return Err(Refusal::Lines(lines.len()));
    }
    let QuoteEnds { header, footer } = ends;
    for (name, text, most) in [
        ("prefix", prefix, QUOTE_PREFIX_MAX),
        ("header", header, QUOTE_END_MAX),
        ("footer", footer, QUOTE_END_MAX),
    ] {
        check_quote_text(text, most).map_err(|error| Refusal::Text { name, most, error })?;
    }

    let mut ordered: Vec<&FoundLine> = lines.iter().collect();
    ordered.sort_by_key(|line| line.seq);
    ordered.dedup_by_key(|line| line.seq);
    // Each line after the escape, and whether it is blank. The text before the escape says
    // whether it is blank, so a white-space key of the escape table never makes a line to send.
    let escaped: Vec<(String, bool)> = ordered
        .iter()
        .map(|line| {
            let text = plain(&line.text);
            let blank = text.chars().all(char::is_whitespace);
            (values.escaped(&text), blank)
        })
        .collect();
    if escaped.iter().all(|(_, blank)| *blank) {
        return Err(Refusal::NoLine);
    }

    let max_bytes = usize::try_from(values.max_bytes).unwrap_or(usize::MAX);
    let mut groups = match line_break.filter(|text| !text.is_empty()) {
        Some(line_break) if max_bytes > 0 => {
            groups(&escaped, prefix.len(), line_break.len(), max_bytes)
        }
        _ => {
            let alone = escaped.iter().filter(|(_, blank)| !blank);
            alone.map(|(text, _)| vec![text.as_str()]).collect()
        }
    };
    if !header.is_empty() {
        groups.insert(0, vec![header]);
    }
    if !footer.is_empty() {
        groups.push(vec![footer]);
    }
    Ok(Quote {
        lines: groups.iter().map(Vec::len).sum(),
        texts: groups
            .iter()
            .map(|group| format!("{prefix}{}", group.join("\n")))
            .collect(),
    })
}

/// The groups of `lines`, each line with whether it is blank. A text starts with `prefix` bytes,
/// and it has `line_break` bytes between two lines.
fn groups(
    lines: &[(String, bool)],
    prefix: usize,
    line_break: usize,
    max_bytes: usize,
) -> Vec<Vec<&str>> {
    let mut groups: Vec<Vec<&str>> = Vec::new();
    // The open group: its lines, the count of them up to its last line that is not blank, and its
    // bytes.
    let mut open: Vec<&str> = Vec::new();
    let mut kept = 0;
    let mut bytes = prefix;
    for (text, blank) in lines {
        let fits = bytes + line_break + text.len() <= max_bytes;
        if !open.is_empty() && !fits {
            open.truncate(kept);
            groups.push(std::mem::take(&mut open));
        }
        if open.is_empty() {
            // A group does not start with a blank line.
            if !blank {
                bytes = prefix + text.len();
                open.push(text);
                kept = 1;
            }
            continue;
        }
        bytes += line_break + text.len();
        open.push(text);
        if !blank {
            kept = open.len();
        }
    }
    open.truncate(kept);
    if !open.is_empty() {
        groups.push(open);
    }
    groups
}
