//! The search view: the content of the modal that shows the lines of the journal of one world,
//! as a pane shows them. The core reads the journal and holds the lines. The view holds the search
//! text, the kinds and the selection, it asks the core for lines and for a find, and it draws the
//! lines that the core gives.

use std::collections::BTreeMap;
use std::ops::{Range, RangeInclusive};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use mu_config::QUOTE_PREFIX_MAX;
use mu_model::{
    AroundInfo, FindResult, FoundLine, QuoteEnds, QuotePlan, SearchKinds, Toward, WorldId,
};
use ratatui::style::{Modifier, Style};
use unicode_segmentation::UnicodeSegmentation;

use crate::completion::Anchor;
use crate::entry_view::erase_last;
use crate::modal::ModalMove;
use crate::theme::spans_of;
use crate::width::Profile;
use crate::window::Status;
use crate::wrap::{Row, wrap};

/// The title of the search view, on the top row of its frame.
pub(crate) const TITLE: &str = "Search";
/// The title of the review step of a quote.
pub(crate) const QUOTE: &str = "Quote";
/// The text of an empty prefix row of the review step.
pub(crate) const NO_PREFIX: &str = "no prefix";
/// The warning of the review key with no marked line.
pub(crate) const NO_MARK: &str = "no line is marked";
/// The one row of a view with no line while a call for its lines runs.
pub(crate) const LOADING: &str = "loading";
/// The one row of a view whose world has no line of its kinds.
pub(crate) const NO_LINE: &str = "no line";
/// The note of the bottom row of the frame while a find runs.
pub(crate) const SEARCHING: &str = "searching";
/// The text of an empty search row.
pub(crate) const TYPE_TO_FIND: &str = "type to find";
/// The most bytes of the search text.
pub const TEXT_MAX: usize = 1024;
/// The most lines that the view holds, which is the most that the core holds.
pub const LINES_MAX: u32 = 1000;
/// The warning of a mark on a line that the player sent.
pub(crate) const ONLY_GAME: &str = "only a game line can be marked";
/// The warning of a change that gives more than [`MARKS_MAX`] marked lines.
pub(crate) const TOO_MANY: &str = "a quote holds at most 1000 lines";
/// The most marked lines, which is the most lines of a quote that the core takes.
const MARKS_MAX: usize = 1000;
/// The most lines of an open range for which the view still asks for more lines. The core reads
/// 100 lines and holds at most [`LINES_MAX`], so past this count a read can drop a line of the
/// range.
const RANGE_ASKS_MAX: usize = 900;

/// The form of a date and a time in the top row of the frame.
const MINUTE: &str = "%Y-%m-%d %H:%M";

/// What the view asks the core for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Ask {
    /// The newest lines of these kinds.
    Newest(SearchKinds),
    /// The lines of these kinds around this event.
    Around(u64, SearchKinds),
    /// This search text for the lines.
    Text(String),
    /// A find from this event to this side, or from the newest line for no event.
    Find(Option<u64>, Toward),
    /// More lines on this side.
    More(Toward),
}

/// A part of a line that starts a row. A line of the game is one part. A sent text has a part for
/// each of its lines.
#[derive(Clone, Debug)]
struct Part {
    text: String,
    /// Pairs of a byte offset and the style that starts there.
    spans: Vec<(usize, Style)>,
    /// The bytes of the characters that match the search text.
    matched: Vec<Range<usize>>,
}

/// What the rows of the view show.
#[derive(Clone, Debug)]
enum Source {
    /// A line of the journal.
    Line(FoundLine),
    /// The header of the quote, only in the review step.
    Header,
    /// The footer of the quote, only in the review step.
    Footer,
}

/// A line of the view, as the view draws it.
#[derive(Clone, Debug)]
struct Shown {
    source: Source,
    parts: Vec<Part>,
    /// The rows of the wrap: the part of each row and its bytes.
    rows: Vec<(usize, Row)>,
}

impl Shown {
    fn of(line: &FoundLine) -> Self {
        Self {
            parts: parts_of(line),
            source: Source::Line(line.clone()),
            rows: Vec::new(),
        }
    }

    /// `text` of `source` as plain text: with no style of the game and no matched character.
    fn plain(source: Source, text: &str) -> Self {
        Self {
            parts: vec![Part {
                text: text.to_owned(),
                spans: Vec::new(),
                matched: Vec::new(),
            }],
            source,
            rows: Vec::new(),
        }
    }

    /// The line of the journal, or none for the header and the footer of a quote.
    const fn line(&self) -> Option<&FoundLine> {
        match &self.source {
            Source::Line(line) => Some(line),
            Source::Header | Source::Footer => None,
        }
    }

    /// The event of the line of the journal.
    fn seq(&self) -> Option<u64> {
        self.line().map(|line| line.seq)
    }

    /// The rows that the line takes: at least one, also before the first wrap.
    fn height(&self) -> usize {
        self.rows.len().max(1)
    }

    fn wrap_to(&mut self, width: u16, profile: &Profile) {
        self.rows.clear();
        let mut rows = Vec::new();
        for (at, part) in self.parts.iter().enumerate() {
            wrap(&part.text, width, profile, &mut rows);
            self.rows.extend(rows.iter().map(|row| (at, *row)));
        }
    }
}

/// The parts of `line`. A sent text starts with `> `, and each later line of it with two spaces.
fn parts_of(line: &FoundLine) -> Vec<Part> {
    // The bytes of each matched character in the text of the line.
    let mut matched = Vec::new();
    if !line.matched.is_empty() {
        for (place, (start, grapheme)) in line.text.grapheme_indices(true).enumerate() {
            let place = u32::try_from(place).unwrap_or(u32::MAX);
            if line.matched.binary_search(&place).is_ok() {
                matched.push(start..start + grapheme.len());
            }
        }
    }
    if !line.sent {
        return vec![Part {
            text: line.text.clone(),
            spans: spans_of(&line.runs),
            matched,
        }];
    }
    let dim = Style::default().add_modifier(Modifier::DIM);
    let mut parts = Vec::new();
    let mut start = 0;
    for (index, text) in line.text.split('\n').enumerate() {
        let lead = if index == 0 { "> " } else { "  " };
        let bytes = start..start + text.len();
        let inside = matched.iter().filter(|each| bytes.contains(&each.start));
        parts.push(Part {
            text: format!("{lead}{text}"),
            spans: vec![(0, dim)],
            matched: inside
                .map(|each| each.start - start + lead.len()..each.end - start + lead.len())
                .collect(),
        });
        start = bytes.end + 1;
    }
    parts
}

/// One row of a line on the screen.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ShownRow<'a> {
    /// The place of its line in the view.
    pub(crate) line: usize,
    /// The text of the row.
    pub(crate) text: &'a str,
    /// Pairs of a byte offset in the text of the part and the style that starts there.
    pub(crate) spans: &'a [(usize, Style)],
    /// The bytes of the part that match the search text.
    pub(crate) matched: &'a [Range<usize>],
    /// The byte offset of the row in the text of the part.
    pub(crate) start: usize,
    /// Whether the row is of the header or the footer of a quote.
    pub(crate) end: bool,
    /// What the status column shows on the row.
    pub(crate) status: Option<Status>,
}

/// The lines of the search view and their selection, while the review step shows in their place.
#[derive(Clone, Debug)]
struct Behind {
    lines: Vec<Shown>,
    selected: Option<usize>,
    held: u64,
    offset: usize,
    centered: bool,
}

/// The state of the search view.
#[derive(Clone, Debug)]
pub struct SearchView {
    /// The search text.
    text: String,
    kinds: SearchKinds,
    /// The world of the view, which had the focus when the view opened.
    world: WorldId,
    /// The lines, the oldest first.
    lines: Vec<Shown>,
    selected: Option<usize>,
    /// The event of the line that the view selects: the newest line that is not newer than it,
    /// or the oldest line with no such line.
    held: u64,
    /// The place of the first line on the screen.
    offset: usize,
    /// Whether the selected line sits in the middle of the rows. It does after a find and after a
    /// change of the kinds, until the next move.
    centered: bool,
    /// The width of the last wrap.
    wrapped: Option<u16>,
    info: AroundInfo,
    /// What the core does not have yet.
    asks: Vec<Ask>,
    /// Whether the view waits for the result of a find.
    finds: bool,
    /// The side of the last find, if it gave no line.
    note: Option<Toward>,
    /// The move that ran at the newest line, with the rows in view then. It goes on when newer
    /// lines come.
    pending: Option<(ModalMove, usize)>,
    /// The warning of the last call, if it failed and the view asked for nothing after it.
    failed: Option<String>,
    /// The marked lines by their event, each as the core gave it. A mark stays when the view no
    /// longer holds its line.
    marks: BTreeMap<u64, FoundLine>,
    /// The event of the line where the open range starts. The range ends at the selected line.
    range: Option<u64>,
    /// The warning of the last change, until the client shows it.
    warning: Option<&'static str>,
    /// The lines of the view while the review step shows. The review step then has its lines,
    /// the copies of the marked lines between the header and the footer, in the place of the lines
    /// of the view.
    behind: Option<Behind>,
    /// The prefix of the quote. It starts as the prefix of the world, when the review step
    /// first opens, and it stays until the view closes.
    prefix: Option<String>,
    /// The header and the footer that the review step shows. They start as those of the world
    /// each time the review step opens.
    ends: Option<QuoteEnds>,
    /// What the core sends for the quote of the review step.
    plan: Option<QuotePlan>,
    /// Whether the review step waits for the counts of the core.
    plans: bool,
    anchor: Anchor,
    zone: TimeZone,
}

impl SearchView {
    /// The view of the lines of `kinds` of `world`, with the search text `text`, next to the
    /// editor at `anchor`. The top row shows the time of a line in `zone`.
    #[must_use]
    pub fn new(
        world: WorldId,
        kinds: SearchKinds,
        text: &str,
        zone: TimeZone,
        anchor: Anchor,
    ) -> Self {
        let mut view = Self {
            text: String::new(),
            kinds,
            world,
            lines: Vec::new(),
            selected: None,
            held: u64::MAX,
            offset: 0,
            centered: false,
            wrapped: None,
            info: AroundInfo {
                lines: 0,
                reading: true,
                older: true,
                answers: 0,
                finding: false,
                found: None,
            },
            asks: vec![Ask::Newest(kinds)],
            finds: false,
            note: None,
            pending: None,
            failed: None,
            marks: BTreeMap::new(),
            range: None,
            warning: None,
            behind: None,
            prefix: None,
            ends: None,
            plan: None,
            plans: false,
            anchor,
            zone,
        };
        if push_limited(&mut view.text, &one_line(text)) {
            view.text_changed();
        }
        view
    }

    /// The search text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The kinds of line that the view shows.
    #[must_use]
    pub const fn kinds(&self) -> SearchKinds {
        self.kinds
    }

    /// The world of the view.
    #[must_use]
    pub const fn world(&self) -> WorldId {
        self.world
    }

    /// Keeps the view of the world `from` as the view of `to`, after a move of that world to
    /// another id.
    pub(crate) fn move_world(&mut self, from: WorldId, to: WorldId) {
        if self.world == from {
            self.world = to;
        }
    }

    /// The lines of the journal in the view, the oldest first.
    pub fn lines(&self) -> impl Iterator<Item = &FoundLine> {
        self.lines.iter().filter_map(Shown::line)
    }

    /// The selected line of the journal. A selected header or footer of a quote is none.
    #[must_use]
    pub fn selected_line(&self) -> Option<&FoundLine> {
        self.lines.get(self.selected?)?.line()
    }

    /// Where the view can sit next to its editor.
    #[must_use]
    pub const fn anchor(&self) -> Anchor {
        self.anchor
    }

    /// Puts the view next to the editor at `anchor`.
    pub(crate) const fn set_anchor(&mut self, anchor: Anchor) {
        self.anchor = anchor;
    }

    /// The count of the lines.
    #[must_use]
    pub(crate) const fn row_count(&self) -> usize {
        self.lines.len()
    }

    /// The place of the selected line.
    #[must_use]
    pub(crate) const fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// The place of the first line on the screen.
    #[must_use]
    pub(crate) const fn offset(&self) -> usize {
        self.offset
    }

    /// Shows the warning `text` of a failed call until the view asks for something. The find and
    /// the move that waited for that call end.
    pub(crate) fn fail(&mut self, text: String) {
        self.failed = Some(text);
        self.finds = false;
        self.pending = None;
    }

    /// The one row of a view with no line: the warning of a failed call, `loading` while a call
    /// runs, and else `no line`.
    #[must_use]
    pub(crate) fn waits(&self) -> &str {
        match &self.failed {
            Some(failed) => failed,
            None if self.info.reading => LOADING,
            None => NO_LINE,
        }
    }

    /// Whether the review step shows.
    #[must_use]
    pub const fn in_review(&self) -> bool {
        self.behind.is_some()
    }

    /// The title on the top row of the frame.
    #[must_use]
    pub const fn title(&self) -> &'static str {
        if self.in_review() { QUOTE } else { TITLE }
    }

    /// The text of the last row inside the frame: the search text, or the prefix in the review
    /// step.
    #[must_use]
    pub(crate) fn typed(&self) -> &str {
        if self.in_review() {
            self.prefix.as_deref().unwrap_or_default()
        } else {
            &self.text
        }
    }

    /// What the last row inside the frame shows for an empty text.
    #[must_use]
    pub(crate) const fn hint(&self) -> &'static str {
        if self.in_review() {
            NO_PREFIX
        } else {
            TYPE_TO_FIND
        }
    }

    /// Shows the review step: the marked lines as plain text, the oldest first and selected. It
    /// first keeps an open range. With no selected line and in the review step, it does nothing.
    /// With no marked line, the view has a warning.
    pub(crate) fn review(&mut self) {
        if self.in_review() || self.selected.is_none() || !self.keep_range() {
            return;
        }
        if self.marks.is_empty() {
            self.warning = Some(NO_MARK);
            return;
        }
        let plain = |line: &FoundLine| Shown::plain(Source::Line(line.clone()), &line.text);
        let lines = self.marks.values().map(plain).collect();
        self.behind = Some(Behind {
            lines: std::mem::replace(&mut self.lines, lines),
            selected: self.selected.replace(0),
            held: self.held,
            offset: std::mem::take(&mut self.offset),
            centered: std::mem::take(&mut self.centered),
        });
        self.wrapped = None;
        self.ends = None;
        self.plan = None;
        self.plans = true;
    }

    /// Puts the lines of the view back in the place of the review step.
    fn end_review(&mut self) -> bool {
        let Some(behind) = self.behind.take() else {
            return false;
        };
        self.lines = behind.lines;
        self.selected = behind.selected;
        self.held = behind.held;
        self.offset = behind.offset;
        self.centered = behind.centered;
        self.wrapped = None;
        self.plans = false;
        true
    }

    /// The quote of the review step: the marked lines in the order of the journal, the prefix,
    /// and the header and the footer that show.
    #[must_use]
    pub(crate) fn quote(&self) -> Option<(Vec<FoundLine>, String, QuoteEnds)> {
        self.in_review().then(|| {
            (
                self.marks.values().cloned().collect(),
                self.prefix.clone().unwrap_or_default(),
                self.ends.clone().unwrap_or_default(),
            )
        })
    }

    /// The marked lines, the prefix, and the header and the footer for which the review step
    /// needs the counts of the core, one time. The prefix is `None` before the view has one. The
    /// header and the footer are `None` before the first plan of the open review step.
    pub(crate) fn take_quote(
        &mut self,
    ) -> Option<(Vec<FoundLine>, Option<String>, Option<QuoteEnds>)> {
        if !std::mem::take(&mut self.plans) {
            return None;
        }
        let lines = self.marks.values().cloned().collect();
        Some((lines, self.prefix.clone(), self.ends.clone()))
    }

    /// Takes what the core sends for the quote of the review step. The first plan of
    /// the view gives the prefix of the world. The first plan of each open review step gives the
    /// header and the footer, which then get their rows. The selected line stays selected.
    pub(crate) fn set_plan(&mut self, plan: QuotePlan) {
        if self.prefix.is_none() {
            self.prefix = Some(plan.prefix.chars().take(QUOTE_PREFIX_MAX).collect());
        }
        if self.in_review() && self.ends.is_none() {
            let QuoteEnds { header, footer } = &plan.ends;
            if !header.is_empty() {
                self.lines.insert(0, Shown::plain(Source::Header, header));
                self.selected = self.selected.map(|at| at + 1);
            }
            if !footer.is_empty() {
                self.lines.push(Shown::plain(Source::Footer, footer));
            }
            self.wrapped = None;
            self.ends = Some(plan.ends.clone());
        }
        self.plan = Some(plan);
    }

    /// Adds `text` to the end of the prefix, with no control character and at most
    /// [`QUOTE_PREFIX_MAX`] characters.
    fn type_prefix(&mut self, text: &str) {
        let prefix = self.prefix.get_or_insert_default();
        let room = QUOTE_PREFIX_MAX.saturating_sub(prefix.chars().count());
        let before = prefix.len();
        prefix.extend(text.chars().filter(|c| !c.is_control()).take(room));
        self.plans |= prefix.len() != before;
    }

    /// Adds `text` to the end of the search text, with one space for each tab and each line
    /// break. A text that does not fit in [`TEXT_MAX`] bytes loses its end. A change of the text
    /// first keeps an open range. In the review step, the text goes to the prefix.
    pub(crate) fn type_text(&mut self, text: &str) {
        if self.in_review() {
            self.type_prefix(text);
            return;
        }
        let mut next = self.text.clone();
        if push_limited(&mut next, &one_line(text)) && self.keep_range() {
            self.text = next;
            self.text_changed();
        }
    }

    /// Removes the last character of the search text. A change of the text first keeps an open
    /// range. In the review step, it removes the last character of the prefix.
    pub(crate) fn erase(&mut self) {
        if self.in_review() {
            self.plans |= self.prefix.as_mut().is_some_and(erase_last);
            return;
        }
        if !self.text.is_empty() && self.keep_range() && erase_last(&mut self.text) {
            self.text_changed();
        }
    }

    /// The lines of the open range that take a mark: the held lines of the game from the start
    /// of the range to the selected line.
    fn range_lines(&self) -> impl Iterator<Item = &FoundLine> {
        let ends = self.range_ends();
        self.lines().filter(move |line| {
            !line.sent && ends.as_ref().is_some_and(|ends| ends.contains(&line.seq))
        })
    }

    /// The events of the two ends of the open range.
    fn range_ends(&self) -> Option<RangeInclusive<u64>> {
        let start = self.range?;
        let end = self.selected_line()?.seq;
        Some(start.min(end)..=start.max(end))
    }

    /// The count of the held lines of the open range, the sent lines included.
    fn range_len(&self) -> usize {
        let Some(ends) = self.range_ends() else {
            return 0;
        };
        self.lines().filter(|line| ends.contains(&line.seq)).count()
    }

    /// The count of the lines that are marked or in the open range.
    #[must_use]
    pub fn marked_count(&self) -> usize {
        let ranged = self.range_lines();
        let new = ranged.filter(|line| !self.marks.contains_key(&line.seq));
        self.marks.len() + new.count()
    }

    /// Whether the line at the place `at` is marked or in the open range.
    #[must_use]
    pub(crate) fn is_marked(&self, at: usize) -> bool {
        !self.in_review()
            && self
                .lines
                .get(at)
                .and_then(Shown::line)
                .is_some_and(|line| {
                    let ends = self.range_ends();
                    let ranged = !line.sent && ends.is_some_and(|ends| ends.contains(&line.seq));
                    ranged || self.marks.contains_key(&line.seq)
                })
    }

    /// Marks the selected line, or removes its mark. Only a line of the game takes a mark. While
    /// a range is open, and with no selected line, it does nothing. In the review step, it drops
    /// the selected row from the quote.
    pub(crate) fn mark(&mut self) {
        if self.in_review() {
            self.drop_row();
            return;
        }
        if self.range.is_some() {
            return;
        }
        let Some(line) = self.selected_line().cloned() else {
            return;
        };
        if self.marks.remove(&line.seq).is_some() {
            return;
        }
        if line.sent {
            self.warning = Some(ONLY_GAME);
        } else if self.marks.len() >= MARKS_MAX {
            self.warning = Some(TOO_MANY);
        } else {
            self.marks.insert(line.seq, line);
        }
    }

    /// Drops the selected row of the review step from the quote: a line with its mark, or the
    /// header or the footer. The next newer line is then selected, or else the next older one,
    /// and never the header or the footer. With no line left, the review step closes.
    fn drop_row(&mut self) {
        let Some(at) = self.selected.filter(|at| *at < self.lines.len()) else {
            return;
        };
        let dropped = self.lines.remove(at);
        match dropped.source {
            Source::Line(line) => {
                self.marks.remove(&line.seq);
            }
            Source::Header => self.ends.get_or_insert_default().header.clear(),
            Source::Footer => self.ends.get_or_insert_default().footer.clear(),
        }
        if self.marks.is_empty() {
            self.end_review();
            return;
        }
        let is_line = |shown: &Shown| shown.line().is_some();
        let (older, newer) = self.lines.split_at(at);
        let next = newer.iter().position(is_line).map(|after| at + after);
        self.selected = next.or_else(|| older.iter().rposition(is_line));
        self.plans = true;
    }

    /// Opens a range that starts at the selected line. With an open range, it keeps the range:
    /// each of its lines gets a mark, and the range closes. In the review step, it does nothing.
    pub(crate) fn range(&mut self) {
        if self.in_review() {
            return;
        }
        if self.range.is_some() {
            self.keep_range();
        } else {
            self.range = self.selected_line().map(|line| line.seq);
        }
    }

    /// Gives each line of the open range a mark and closes the range. If that gives more than
    /// [`MARKS_MAX`] marked lines, the range stays open, and the view has the warning of the
    /// limit. Gives whether no range is open then.
    fn keep_range(&mut self) -> bool {
        if self.range.is_none() {
            return true;
        }
        if self.marked_count() > MARKS_MAX {
            self.warning = Some(TOO_MANY);
            return false;
        }
        let lines: Vec<FoundLine> = self.range_lines().cloned().collect();
        for line in lines {
            self.marks.entry(line.seq).or_insert(line);
        }
        self.range = None;
        true
    }

    /// Leaves the review step, or else drops the open range: its lines get no mark. Gives
    /// whether it did one of them, so the view stays open then.
    pub(crate) fn leave(&mut self) -> bool {
        self.end_review() || self.range.take().is_some()
    }

    /// The warning of the last change, one time.
    pub(crate) const fn take_warning(&mut self) -> Option<&'static str> {
        self.warning.take()
    }

    /// Gives the core the search text. A text that is not empty starts a find for the newest line
    /// that matches and that is not newer than the selected line.
    fn text_changed(&mut self) {
        self.ask(Ask::Text(self.text.clone()));
        self.note = None;
        self.finds = false;
        if !self.text.is_empty() {
            // The find reads the lines before its event, so the selected line can be the match.
            let from = self.selected_line().map(|line| line.seq.saturating_add(1));
            self.ask(Ask::Find(from, Toward::Older));
            self.finds = true;
        }
    }

    /// Starts a find for the next line that matches the search text on the side `toward` of the
    /// selected line. It first keeps an open range. With an empty search text, it does nothing.
    pub(crate) fn find(&mut self, toward: Toward) {
        if self.in_review() || self.text.is_empty() || !self.keep_range() {
            return;
        }
        let from = self.selected_line().map(|line| line.seq);
        self.note = None;
        self.ask(Ask::Find(from, toward));
        self.finds = true;
    }

    /// Changes the kinds: all lines, then the lines of the game, then the IC lines, then the sent
    /// lines. The view then shows the lines of the new kinds around the selected line. It first
    /// keeps an open range.
    pub(crate) fn next_kinds(&mut self) {
        if self.in_review() || !self.keep_range() {
            return;
        }
        self.kinds = match self.kinds {
            SearchKinds::All => SearchKinds::Game,
            SearchKinds::Game => SearchKinds::Ic,
            SearchKinds::Ic => SearchKinds::Sent,
            SearchKinds::Sent => SearchKinds::All,
        };
        self.note = None;
        self.finds = false;
        self.centered = true;
        let ask = match self.selected_line() {
            Some(line) => Ask::Around(line.seq, self.kinds),
            None => Ask::Newest(self.kinds),
        };
        self.ask(ask);
    }

    /// Notes what the core does not have yet. The warning of a failed call goes.
    fn ask(&mut self, ask: Ask) {
        self.failed = None;
        self.pending = None;
        self.asks.push(ask);
    }

    /// What the view asks the core for, one time.
    pub(crate) fn take_asks(&mut self) -> Vec<Ask> {
        std::mem::take(&mut self.asks)
    }

    /// Takes the lines from the core. The view selects the line that a find gave. Else it keeps
    /// its line: the newest line that is not newer than the selected one, or the oldest line. A
    /// line that stays selected stays on its row of the screen. A move that ran at the newest
    /// line goes on if newer lines came. If the selection came to the oldest line, the view asks
    /// for older lines, as a move to that line does. A find or a read can be on its way when a
    /// range opens. If the find then gives a line, or the lines lose the start of the range, the
    /// view first keeps the range as marks, or it drops a range that passes the limit.
    pub(crate) fn set_lines(&mut self, lines: &[FoundLine], info: AroundInfo) {
        // The lines of the core go behind an open review step.
        if let Some(behind) = self.behind.take() {
            let review = Behind {
                lines: std::mem::replace(&mut self.lines, behind.lines),
                selected: std::mem::replace(&mut self.selected, behind.selected),
                held: std::mem::replace(&mut self.held, behind.held),
                offset: std::mem::replace(&mut self.offset, behind.offset),
                centered: std::mem::replace(&mut self.centered, behind.centered),
            };
            // The review step reads no line from the journal.
            let asked = self.asks.len();
            self.set_lines(lines, info);
            self.asks.truncate(asked);
            self.behind = Some(Behind {
                lines: std::mem::replace(&mut self.lines, review.lines),
                selected: std::mem::replace(&mut self.selected, review.selected),
                held: std::mem::replace(&mut self.held, review.held),
                offset: std::mem::replace(&mut self.offset, review.offset),
                centered: std::mem::replace(&mut self.centered, review.centered),
            });
            self.wrapped = None;
            return;
        }
        let then = self.selected.zip(self.selected_line().map(|line| line.seq));
        let newest = self.lines.last().and_then(Shown::seq);
        let lands = self.finds && !info.finding && matches!(info.found, Some(FindResult::Line(_)));
        let start = self.range;
        let gone = start.is_some_and(|start| lines.iter().all(|line| line.seq != start));
        if (lands || gone) && !self.keep_range() {
            self.range = None;
        }
        self.lines = lines.iter().map(Shown::of).collect();
        self.wrapped = None;
        self.info = info;
        if self.finds && !info.finding {
            self.finds = false;
            match info.found {
                Some(FindResult::Line(event)) => {
                    self.held = event;
                    self.centered = true;
                }
                Some(FindResult::NoLine(toward)) => self.note = Some(toward),
                None => {}
            }
        }
        let after = self
            .lines
            .partition_point(|shown| shown.seq() <= Some(self.held));
        let end = self.lines.len().checked_sub(1);
        self.selected = end.map(|_| after.saturating_sub(1));
        let grew = newest
            .zip(self.lines.last().and_then(Shown::seq))
            .is_some_and(|(then, now)| now > then);
        if grew && let Some((step, rows)) = self.pending.take() {
            self.selected = step.target(self.selected, self.lines.len(), rows);
        }
        if !info.reading {
            self.pending = None;
        }
        if let Some(line) = self.selected_line() {
            self.held = line.seq;
        }
        if let (Some(now), Some((then, seq))) = (self.selected, then)
            && self.held == seq
        {
            self.offset = (self.offset + now).saturating_sub(then);
        }
        // A find or new lines can bring the selection to the oldest line, as a move does.
        let came = self.selected == Some(0) && then != Some((0, self.held));
        let idle = !info.reading && !info.finding;
        if came && idle && info.older && self.range_len() <= RANGE_ASKS_MAX {
            self.ask(Ask::More(Toward::Older));
        }
    }

    /// Wraps the lines to `width` cells, if the last wrap had another width.
    pub(crate) fn wrap_to(&mut self, width: u16, profile: &Profile) {
        if self.wrapped != Some(width) {
            for line in &mut self.lines {
                line.wrap_to(width, profile);
            }
            self.wrapped = Some(width);
        }
    }

    /// Brings the selected line into `rows` rows. Each line shows whole, if it fits. No empty row
    /// is under the lines while a line is above them.
    pub(crate) fn fit(&mut self, rows: usize) {
        let height = |at: usize| self.lines[at].height();
        let Some(selected) = self.selected else {
            self.offset = 0;
            return;
        };
        // The first line that leaves the selected line whole on the screen.
        let mut first = selected;
        let mut used = height(selected);
        let middle = rows.saturating_sub(used) / 2 + used;
        let mut center = selected;
        while first > 0 && used + height(first - 1) <= rows {
            first -= 1;
            used += height(first);
            if used <= middle {
                center = first;
            }
        }
        let mut offset = if self.centered {
            center
        } else {
            self.offset.clamp(first, selected)
        };
        let mut tail: usize = (offset..self.lines.len()).map(height).sum();
        while offset > 0 && tail + height(offset - 1) <= rows {
            offset -= 1;
            tail += height(offset);
        }
        self.offset = offset;
    }

    /// Moves the selection by `step`, with `rows` rows in view. A move to the oldest line asks
    /// for older lines, and a move down from the newest line asks for newer ones. While a range
    /// is open, the view asks only if the range holds at most [`RANGE_ASKS_MAX`] lines, so no
    /// line of the range leaves the lines that the core holds.
    pub(crate) fn move_selection(&mut self, step: ModalMove, rows: usize) {
        let before = self.selected;
        let count = self.lines.len();
        self.selected = step.target(before, count, rows);
        self.centered = false;
        if self.in_review() {
            // The review step reads no line from the journal.
            return;
        }
        self.note = None;
        self.pending = None;
        if let Some(line) = self.selected_line() {
            self.held = line.seq;
        }
        let down = match step {
            ModalMove::Lines(by) | ModalMove::Pages(by) => by > 0,
            ModalMove::Top => false,
            ModalMove::Bottom => true,
        };
        if self.range_len() > RANGE_ASKS_MAX {
            return;
        }
        if down && before.is_some() && before == count.checked_sub(1) {
            self.ask(Ask::More(Toward::Newer));
            self.pending = Some((step, rows));
        } else if self.selected == Some(0) && self.info.older {
            self.ask(Ask::More(Toward::Older));
        }
    }

    /// The text of the top row of the frame after the title: `world`, then the kinds, and the date
    /// and the time of the selected line. `world` is the name of the world of the view. In the
    /// review step, it is the name, the counts of the lines and of the sends of the quote, and the
    /// wait.
    #[must_use]
    pub fn header(&self, world: &str) -> String {
        if self.in_review() {
            let count = |count: u32, unit: &str| {
                let plural = if count == 1 { "" } else { "s" };
                format!("{count} {unit}{plural}")
            };
            let (lines, sends, wait_ms) = self
                .plan
                .as_ref()
                .map_or((0, 0, 0), |plan| (plan.lines, plan.texts, plan.wait_ms));
            return format!(
                ": {world}, {}, {}, wait {wait_ms} ms",
                count(lines, "line"),
                count(sends, "send")
            );
        }
        let kinds = match self.kinds {
            SearchKinds::All => "all lines",
            SearchKinds::Game => "game lines",
            SearchKinds::Ic => "IC lines",
            SearchKinds::Sent => "sent lines",
        };
        let mut text = format!(": {world}, {kinds}");
        if let Some(line) = self.selected_line() {
            text.push_str(", ");
            text.push_str(&self.time(line.time_ms));
        }
        text
    }

    /// The text of the bottom row of the frame: `searching` while a find runs, or the side with
    /// no match after a find that gave no line. After a failed call, a view with lines has the
    /// warning of that call here, because the view covers the warning line of the pane. Then
    /// comes the count of the lines that are marked or in the open range, if there is one. In the
    /// review step, the row is empty.
    #[must_use]
    pub fn footer(&self) -> String {
        if self.in_review() {
            return String::new();
        }
        let failed = self.failed.as_deref().filter(|_| !self.lines.is_empty());
        let note = match self.note {
            _ if failed.is_some() => failed,
            _ if self.finds => Some(SEARCHING),
            Some(Toward::Older) => Some("no older match"),
            Some(Toward::Newer) => Some("no newer match"),
            None => None,
        };
        let count = self.marked_count();
        let marked = (count > 0).then(|| format!("{count} marked"));
        let parts = note.into_iter().chain(marked.as_deref());
        parts.collect::<Vec<_>>().join(", ")
    }

    /// The date and the time `time_ms`, in milliseconds since the Unix epoch, in the zone of the
    /// view.
    fn time(&self, time_ms: i64) -> String {
        Timestamp::from_millisecond(time_ms).map_or_else(
            |_| "?".to_owned(),
            |time| {
                let local = time.to_zoned_datetime(self.zone.clone());
                local.strftime(MINUTE).to_string()
            },
        )
    }

    /// The rows of the lines that show in `rows` rows, from top to bottom.
    pub(crate) fn shown_rows(&self, rows: usize) -> Vec<ShownRow<'_>> {
        let lines = self.lines.iter().enumerate().skip(self.offset);
        lines
            .flat_map(|(at, line)| {
                line.rows.iter().filter_map(move |(part, row)| {
                    let part = line.parts.get(*part)?;
                    Some(ShownRow {
                        line: at,
                        text: part.text.get(row.start..row.end)?,
                        spans: &part.spans,
                        matched: &part.matched,
                        start: row.start,
                        end: line.line().is_none(),
                        status: line
                            .line()
                            .and_then(|found| Status::of(found.sent, found.left_out)),
                    })
                })
            })
            .take(rows)
            .collect()
    }
}

/// `text` with one space for each tab and each line break.
fn one_line(text: &str) -> String {
    text.replace(['\t', '\n'], " ")
}

/// Adds to `text` the longest start of `more` that ends at the end of a character and keeps
/// `text` in [`TEXT_MAX`] bytes. Gives whether it added a character.
fn push_limited(text: &mut String, more: &str) -> bool {
    let mut end = more.len().min(TEXT_MAX.saturating_sub(text.len()));
    while !more.is_char_boundary(end) {
        end -= 1;
    }
    text.push_str(&more[..end]);
    end > 0
}
