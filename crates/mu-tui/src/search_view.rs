//! The search view: the content of the modal that searches the lines of the journal. It has two
//! lists. The first one holds the lines that match the search text, one row for each line. The
//! second one holds the lines around a chosen line, as a pane shows them. The core reads the
//! journal and holds the lines. The view holds the search text, the kinds, the scope and the
//! selection, and it draws the lines that the core gives.

use jiff::Timestamp;
use jiff::tz::TimeZone;
use mu_model::{AroundInfo, FoundLine, SearchInfo, SearchKinds, Toward};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use unicode_segmentation::UnicodeSegmentation;

use crate::completion::Anchor;
use crate::entry_view::{Styles, erase_last};
use crate::history_search::{BREAK, ELLIPSIS};
use crate::modal::ModalMove;
use crate::theme::spans_of;
use crate::width::Profile;
use crate::wrap::{Row, wrap};

/// The title of the search view, on the top row of its frame.
pub(crate) const TITLE: &str = "Search";
/// The row of a list with no line while a call runs.
pub(crate) const SEARCHING: &str = "searching";
/// The most bytes of the search text.
pub const TEXT_MAX: usize = 1024;
/// The most lines that a list holds, which is the most that the core holds.
pub const LINES_MAX: u32 = 1000;

/// The form of a date and a time in a row.
const MINUTE: &str = "%Y-%m-%d %H:%M";
/// The form of a date in the bottom row of the frame.
const DAY: &str = "%Y-%m-%d";

/// What the view needs from the journal after a move of the selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Want {
    /// Older lines of the search.
    Search,
    /// More of the lines around the line, on this side.
    Around(Toward),
}

/// One of the lines around a line, as the view draws it.
#[derive(Clone, Debug)]
struct Shown {
    seq: u64,
    time_ms: i64,
    /// Each part of the line that starts a row: its text, and pairs of a byte offset and the
    /// style that starts there. A line of the game is one part. A sent text has a part for each
    /// of its lines.
    parts: Vec<(String, Vec<(usize, Style)>)>,
    /// The rows of the wrap: the part of each row and its bytes.
    rows: Vec<(usize, Row)>,
}

impl Shown {
    fn of(line: &FoundLine) -> Self {
        let parts = if line.sent {
            let dim = Style::default().add_modifier(Modifier::DIM);
            let start = |index: usize| if index == 0 { "> " } else { "  " };
            let texts = line.text.split('\n').enumerate();
            texts
                .map(|(index, part)| (format!("{}{part}", start(index)), vec![(0, dim)]))
                .collect()
        } else {
            vec![(line.text.clone(), spans_of(&line.runs))]
        };
        Self {
            seq: line.seq,
            time_ms: line.time_ms,
            parts,
            rows: Vec::new(),
        }
    }

    /// The rows that the line takes: at least one, also before the first wrap.
    fn height(&self) -> usize {
        self.rows.len().max(1)
    }

    fn wrap_to(&mut self, width: u16, profile: &Profile) {
        self.rows.clear();
        let mut rows = Vec::new();
        for (part, (text, _)) in self.parts.iter().enumerate() {
            wrap(text, width, profile, &mut rows);
            self.rows.extend(rows.iter().map(|row| (part, *row)));
        }
    }
}

/// One row of the lines around a line on the screen.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ShownRow<'a> {
    /// The place of its line in the list.
    pub(crate) line: usize,
    /// The text of the row.
    pub(crate) text: &'a str,
    /// Pairs of a byte offset in the text of the part and the style that starts there.
    pub(crate) spans: &'a [(usize, Style)],
    /// The byte offset of the row in the text of the part.
    pub(crate) start: usize,
}

/// The list of the lines around a line.
#[derive(Clone, Debug)]
struct Around {
    world: String,
    /// The event of the chosen line, which is selected when its line comes.
    event: u64,
    lines: Vec<Shown>,
    selected: Option<usize>,
    /// The place of the first line on the screen.
    offset: usize,
    /// Whether the selected line sits in the middle of the rows. It does until the first move.
    centered: bool,
    /// The width of the last wrap.
    wrapped: Option<u16>,
    info: AroundInfo,
}

impl Around {
    fn selected_line(&self) -> Option<&Shown> {
        self.lines.get(self.selected?)
    }

    fn set_lines(&mut self, lines: &[FoundLine], info: AroundInfo) {
        let held = self.selected_line().map_or(self.event, |line| line.seq);
        let before = self.selected;
        self.lines = lines.iter().map(Shown::of).collect();
        self.info = info;
        self.wrapped = None;
        let end = self.lines.len().checked_sub(1);
        let found = self.lines.iter().position(|line| line.seq == held);
        self.selected = found.or_else(|| before.zip(end).map(|(at, end)| at.min(end)));
        if let (Some(now), Some(then)) = (found, before) {
            self.offset = (self.offset + now).saturating_sub(then);
        }
    }

    /// Brings the selected line into `rows` rows. Each line shows whole, if it fits. No empty row
    /// is under the lines while a line is above them.
    fn fit(&mut self, rows: usize) {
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

    /// The place of the last line that shows in `rows` rows, from the first one on the screen.
    fn last_shown(&self, rows: usize) -> usize {
        let mut used = 0;
        let mut last = self.offset;
        for (at, line) in self.lines.iter().enumerate().skip(self.offset) {
            used += line.height();
            if used > rows && at > self.offset {
                break;
            }
            last = at;
        }
        last
    }

    fn move_selection(&mut self, step: ModalMove, rows: usize) -> Option<Want> {
        let before = self.selected;
        let count = self.lines.len();
        self.selected = step.target(before, count, rows);
        self.centered = false;
        let down = match step {
            ModalMove::Lines(by) | ModalMove::Pages(by) => by > 0,
            ModalMove::Top => false,
            ModalMove::Bottom => true,
        };
        if down && before.is_some() && before == count.checked_sub(1) {
            return Some(Want::Around(Toward::Newer));
        }
        (self.selected == Some(0) && self.info.older).then_some(Want::Around(Toward::Older))
    }
}

/// The state of the search view.
#[derive(Clone, Debug)]
pub struct SearchView {
    /// The search text.
    text: String,
    kinds: SearchKinds,
    /// The world that had the focus when the view opened.
    world: Option<String>,
    /// Whether the search reads the lines of each world.
    all: bool,
    /// The lines of the search, the newest last. After a change of the search, they are the lines
    /// of the search before, until a line of the new search comes or its read reaches the oldest
    /// line.
    lines: Vec<FoundLine>,
    selected: Option<usize>,
    /// The place of the first line on the screen.
    offset: usize,
    info: SearchInfo,
    /// Whether no line for the search text, the kinds and the scope came yet.
    fresh: bool,
    /// Whether the core does not have the search text, the kinds and the scope yet.
    changed: bool,
    want: Option<Want>,
    around: Option<Around>,
    /// The warning of the last call, if it failed and no call ran after it.
    failed: Option<String>,
    anchor: Anchor,
    zone: TimeZone,
}

impl SearchView {
    /// The view of the world in focus `world`, or of all worlds for none, with the search text
    /// `text`, next to the editor at `anchor`. A row shows its time in `zone`.
    #[must_use]
    pub fn new(world: Option<String>, text: &str, zone: TimeZone, anchor: Anchor) -> Self {
        let mut view = Self {
            text: String::new(),
            kinds: SearchKinds::All,
            all: world.is_none(),
            world,
            lines: Vec::new(),
            selected: None,
            offset: 0,
            info: SearchInfo {
                lines: 0,
                reading: true,
                more: false,
                reached_ms: None,
                earlier: true,
                answers: 0,
            },
            fresh: true,
            changed: true,
            want: None,
            around: None,
            failed: None,
            anchor,
            zone,
        };
        push_limited(&mut view.text, &one_line(text));
        view
    }

    /// The search text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The kinds of line that the search reads.
    #[must_use]
    pub const fn kinds(&self) -> SearchKinds {
        self.kinds
    }

    /// The world that the search reads, or none for all worlds.
    #[must_use]
    pub fn scope(&self) -> Option<&str> {
        self.world.as_deref().filter(|_| !self.all)
    }

    /// Whether the view shows the lines around a line, and not the list of the search.
    #[must_use]
    pub const fn shows_around(&self) -> bool {
        self.around.is_some()
    }

    /// The lines of the search, the newest last.
    #[must_use]
    pub fn lines(&self) -> &[FoundLine] {
        &self.lines
    }

    /// The selected line of the search.
    #[must_use]
    pub fn selected_line(&self) -> Option<&FoundLine> {
        self.lines.get(self.selected?)
    }

    /// The event of the selected one of the lines around a line.
    #[must_use]
    pub fn selected_event(&self) -> Option<u64> {
        let around = self.around.as_ref()?;
        around.selected_line().map(|line| line.seq)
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

    /// The count of the rows of the list that shows: one for each line.
    #[must_use]
    pub(crate) fn row_count(&self) -> usize {
        match &self.around {
            Some(around) => around.lines.len(),
            None => self.lines.len(),
        }
    }

    /// The place of the selected line of the list that shows.
    #[must_use]
    pub(crate) fn selected(&self) -> Option<usize> {
        match &self.around {
            Some(around) => around.selected,
            None => self.selected,
        }
    }

    /// The place of the first line on the screen, of the list that shows.
    #[must_use]
    pub(crate) fn offset(&self) -> usize {
        match &self.around {
            Some(around) => around.offset,
            None => self.offset,
        }
    }

    /// Whether a call for the list that shows runs.
    #[must_use]
    pub(crate) fn reads(&self) -> bool {
        match &self.around {
            Some(around) => around.info.reading,
            None => self.info.reading,
        }
    }

    /// Shows the warning `text` of a failed call until the next call runs.
    pub(crate) fn fail(&mut self, text: String) {
        self.failed = Some(text);
    }

    /// The one row of a list with no line: the warning of a failed call, `searching` while a call
    /// runs, and else `no match`.
    #[must_use]
    pub(crate) fn waits(&self) -> &str {
        match &self.failed {
            Some(failed) => failed,
            None if self.reads() => SEARCHING,
            None => crate::completion::NO_MATCH,
        }
    }

    /// Adds `text` to the end of the search text, with one space for each tab and each line
    /// break. A text that does not fit in [`TEXT_MAX`] bytes loses its end. The lines around a line
    /// take no text.
    pub(crate) fn type_text(&mut self, text: &str) {
        if self.around.is_none() && push_limited(&mut self.text, &one_line(text)) {
            self.ask();
        }
    }

    /// Removes the last character of the search text.
    pub(crate) fn erase(&mut self) {
        if self.around.is_none() && erase_last(&mut self.text) {
            self.ask();
        }
    }

    /// Changes the kinds: all lines, then the lines of the game, then the sent lines.
    pub(crate) fn next_kinds(&mut self) {
        if self.around.is_some() {
            return;
        }
        self.kinds = match self.kinds {
            SearchKinds::All => SearchKinds::Game,
            SearchKinds::Game => SearchKinds::Sent,
            SearchKinds::Sent | SearchKinds::Ic => SearchKinds::All,
        };
        self.ask();
    }

    /// Changes the scope from the world of the view to all worlds, or back. A view with no world
    /// keeps all worlds.
    pub(crate) fn switch_worlds(&mut self) {
        if self.around.is_none() && self.world.is_some() {
            self.all = !self.all;
            self.ask();
        }
    }

    /// Notes a change of the search. The last row is selected.
    fn ask(&mut self) {
        self.changed = true;
        self.fresh = true;
        self.failed = None;
        self.selected = self.lines.len().checked_sub(1);
    }

    /// The scope, the search text and the kinds, one time after each change of one of them.
    pub(crate) fn take_query(&mut self) -> Option<(Option<String>, String, SearchKinds)> {
        std::mem::take(&mut self.changed).then(|| {
            (
                self.scope().map(str::to_owned),
                self.text.clone(),
                self.kinds,
            )
        })
    }

    /// What the last move of the selection needs from the journal, one time.
    pub(crate) const fn take_want(&mut self) -> Option<Want> {
        self.want.take()
    }

    /// Takes the lines of the search from the core. The first lines of a changed search select
    /// the last row. Else the selected line stays selected, and stays on its row of the screen.
    pub(crate) fn set_lines(&mut self, lines: Vec<FoundLine>, info: SearchInfo) {
        let first = self.fresh && !info.earlier;
        self.fresh &= !first;
        if info.reading {
            self.failed = None;
        }
        let held = self.selected_line().map(|line| line.seq);
        let before = self.selected;
        self.lines = lines;
        self.info = info;
        let found = held
            .filter(|_| !first)
            .and_then(|seq| self.lines.iter().position(|line| line.seq == seq));
        self.selected = found.or_else(|| self.lines.len().checked_sub(1));
        if let (Some(now), Some(then)) = (found, before) {
            self.offset = (self.offset + now).saturating_sub(then);
        }
    }

    /// Takes the lines around the line from the core.
    pub(crate) fn set_around(&mut self, lines: &[FoundLine], info: AroundInfo) {
        if let Some(around) = self.around.as_mut() {
            if info.reading {
                self.failed = None;
            }
            around.set_lines(lines, info);
        }
    }

    /// Opens the lines around the selected line of the search. Gives the world and the event of
    /// that line. With no selected line, and in the lines around a line, it does nothing.
    pub(crate) fn enter(&mut self) -> Option<(String, u64)> {
        if self.around.is_some() {
            return None;
        }
        let line = self.selected_line()?;
        let (world, event) = (line.world.clone(), line.seq);
        self.failed = None;
        self.around = Some(Around {
            world: world.clone(),
            event,
            lines: Vec::new(),
            selected: None,
            offset: 0,
            centered: true,
            wrapped: None,
            info: AroundInfo {
                lines: 0,
                reading: true,
                older: true,
                answers: 0,
                finding: false,
                found: None,
            },
        });
        Some((world, event))
    }

    /// Goes back from the lines around a line to the list of the search. Gives `false` if the
    /// view shows that list already.
    pub(crate) fn leave(&mut self) -> bool {
        let left = self.around.take().is_some();
        if left {
            self.failed = None;
        }
        left
    }

    /// Wraps the lines around a line to `width` cells, if the last wrap had another width.
    pub(crate) fn wrap_to(&mut self, width: u16, profile: &Profile) {
        if let Some(around) = self.around.as_mut()
            && around.wrapped != Some(width)
        {
            for line in &mut around.lines {
                line.wrap_to(width, profile);
            }
            around.wrapped = Some(width);
        }
    }

    /// Brings the selected line of the list that shows into `rows` rows.
    pub(crate) fn fit(&mut self, rows: usize) {
        if let Some(around) = self.around.as_mut() {
            around.fit(rows);
            return;
        }
        if let Some(selected) = self.selected {
            if selected < self.offset {
                self.offset = selected;
            } else if selected >= self.offset + rows {
                self.offset = selected + 1 - rows;
            }
        }
        self.offset = self.offset.min(self.lines.len().saturating_sub(rows));
    }

    /// Moves the selection of the list that shows by `step`, with `rows` rows in view.
    pub(crate) fn move_selection(&mut self, step: ModalMove, rows: usize) {
        if let Some(around) = self.around.as_mut() {
            self.want = around.move_selection(step, rows);
            return;
        }
        self.selected = step.target(self.selected, self.lines.len(), rows);
        let more = self.info.more && self.lines.len() < LINES_MAX as usize;
        self.want = (self.selected == Some(0) && more).then_some(Want::Search);
    }

    /// The text of the top row of the frame after the title: the scope and the kinds, or the
    /// world of the lines around a line and the time of the selected one.
    #[must_use]
    pub fn header(&self) -> String {
        let Some(around) = &self.around else {
            let kinds = match self.kinds {
                SearchKinds::All => "all lines",
                SearchKinds::Game => "game lines",
                SearchKinds::Sent => "sent lines",
                SearchKinds::Ic => "IC lines",
            };
            return format!(": {}, {kinds}", self.scope().unwrap_or("all worlds"));
        };
        match around.selected_line() {
            Some(line) => format!(": {}, {}", around.world, self.time(line.time_ms, MINUTE)),
            None => format!(": {}", around.world),
        }
    }

    /// The text of the bottom row of the frame, with `rows` rows in view: the first and the last
    /// line on the screen and the count of the loaded lines. For the search, `+` and the date of
    /// the oldest line that it read follow if older lines can match, and `narrow the search` at
    /// the most lines. For the lines around a line, `+` follows if the journal holds older ones.
    /// After a failed call, a list with lines has the warning of that call here.
    #[must_use]
    pub fn footer(&self, rows: usize) -> String {
        let held = self
            .around
            .as_ref()
            .map_or(self.lines.len(), |it| it.lines.len());
        if let Some(failed) = self.failed.as_ref().filter(|_| held > 0) {
            return failed.clone();
        }
        if let Some(around) = &self.around {
            let count = around.lines.len();
            if count == 0 {
                return String::new();
            }
            let (first, last) = (around.offset + 1, around.last_shown(rows) + 1);
            let more = if around.info.older { "+" } else { "" };
            return format!("{first}-{last}/{count}{more}");
        }
        let count = self.lines.len();
        let mut text = match count {
            0 if self.info.more => "0".to_owned(),
            0 => String::new(),
            _ => {
                let last = (self.offset + rows).min(count);
                format!("{}-{last}/{count}", self.offset + 1)
            }
        };
        if self.info.more {
            text.push('+');
            if let Some(reached) = self.info.reached_ms {
                text.push_str(" back to ");
                text.push_str(&self.time(reached, DAY));
            }
        }
        if count >= LINES_MAX as usize {
            text.push_str(", narrow the search");
        }
        text
    }

    /// The time `time_ms`, in milliseconds since the Unix epoch, in the zone of the view.
    fn time(&self, time_ms: i64, form: &str) -> String {
        Timestamp::from_millisecond(time_ms).map_or_else(
            |_| "?".to_owned(),
            |time| {
                let local = time.to_zoned_datetime(self.zone.clone());
                local.strftime(form).to_string()
            },
        )
    }

    /// The row of the line `at` of the search in a list `width` cells wide: the date and the time,
    /// the world in a search of all worlds, `> ` for a sent line, and the text. Each line break
    /// is `⏎` in `styles.filter`. A text that does not fit shows a part with its first matched
    /// character, with `…` at each end that the row cuts. The matched characters take
    /// `styles.matched`. The widths come from `profile`.
    #[must_use]
    pub fn row(
        &self,
        at: usize,
        styles: &Styles,
        width: usize,
        profile: &Profile,
    ) -> Line<'static> {
        let Some(line) = self.lines.get(at) else {
            return Line::default();
        };
        let mut lead = format!("{}  ", self.time(line.time_ms, MINUTE));
        if self.all {
            lead.push_str(&line.world);
            lead.push_str("  ");
        }
        if line.sent {
            lead.push_str("> ");
        }
        let room = width.saturating_sub(profile.width_of(&lead));
        let mut spans = vec![Span::raw(lead)];
        spans.extend(text_spans(line, styles, room, profile));
        Line::from(spans)
    }

    /// The rows of the lines around a line that show in `rows` rows, from top to bottom.
    pub(crate) fn shown_rows(&self, rows: usize) -> Vec<ShownRow<'_>> {
        let Some(around) = &self.around else {
            return Vec::new();
        };
        let lines = around.lines.iter().enumerate().skip(around.offset);
        lines
            .flat_map(|(at, line)| {
                line.rows.iter().filter_map(move |(part, row)| {
                    let (text, spans) = line.parts.get(*part)?;
                    Some(ShownRow {
                        line: at,
                        text: text.get(row.start..row.end)?,
                        spans,
                        start: row.start,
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

/// The spans of the text of `line` in `room` cells.
fn text_spans(
    line: &FoundLine,
    styles: &Styles,
    room: usize,
    profile: &Profile,
) -> Vec<Span<'static>> {
    let graphemes: Vec<&str> = line.text.graphemes(true).collect();
    let cells: Vec<usize> = graphemes
        .iter()
        .map(|each| profile.width(if *each == "\n" { BREAK } else { each }))
        .collect();
    let first = line.matched.first().map(|place| *place as usize);
    let (start, end) = window(&cells, first, room, profile.width(ELLIPSIS));
    let mut spans = Vec::new();
    if start > 0 {
        spans.push(Span::raw(ELLIPSIS));
    }
    let mut run = String::new();
    let mut run_on = false;
    let flush = |run: &mut String, on: bool, spans: &mut Vec<Span<'static>>| {
        if !run.is_empty() {
            let style = if on { styles.matched } else { Style::default() };
            spans.push(Span::styled(std::mem::take(run), style));
        }
    };
    for (place, grapheme) in graphemes.iter().enumerate().take(end).skip(start) {
        let place = u32::try_from(place).unwrap_or(u32::MAX);
        let on = line.matched.binary_search(&place).is_ok();
        if on != run_on || *grapheme == "\n" {
            flush(&mut run, run_on, &mut spans);
        }
        run_on = on;
        if *grapheme == "\n" {
            let style = if on {
                styles.filter.patch(styles.matched)
            } else {
                styles.filter
            };
            spans.push(Span::styled(BREAK, style));
        } else {
            run.push_str(grapheme);
        }
    }
    flush(&mut run, run_on, &mut spans);
    if end < graphemes.len() {
        spans.push(Span::raw(ELLIPSIS));
    }
    spans
}

/// The graphemes of a text that a row of `room` cells shows, as the place of the first one and
/// the place after the last one. `cells` holds the cells of each grapheme, `first` is the place of
/// the first matched grapheme, and `ellipsis` is the cells of `…`. A text that fits shows whole.
/// Else the row shows the start of the text, if that holds the match. Else it shows the end of the
/// text, if that holds the match. Else it shows a part with the match near its start. Each end
/// that the row cuts leaves the cells of `…` free.
fn window(cells: &[usize], first: Option<usize>, room: usize, ellipsis: usize) -> (usize, usize) {
    let count = cells.len();
    if cells.iter().sum::<usize>() <= room {
        return (0, count);
    }
    // The place after the last grapheme that fits in `room` cells from the place `start`.
    let fill = |start: usize, room: usize| {
        let mut used = 0;
        let fits = cells[start..].iter().take_while(|each| {
            used += **each;
            used <= room
        });
        start + fits.count()
    };
    let matched = first.unwrap_or(0).min(count.saturating_sub(1));
    let cut = room.saturating_sub(ellipsis);
    let end = fill(0, cut);
    if matched < end {
        return (0, end);
    }
    let mut start = count;
    let mut used = 0;
    while start > 0 && used + cells[start - 1] <= cut {
        start -= 1;
        used += cells[start];
    }
    if start <= matched {
        return (start, count);
    }
    let cut = cut.saturating_sub(ellipsis);
    let mut start = matched;
    let mut before = 0;
    while start > 0 && before + cells[start - 1] <= cut / 4 {
        start -= 1;
        before += cells[start];
    }
    (start, fill(start, cut))
}
