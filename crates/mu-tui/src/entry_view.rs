//! The entry view: the content of the modal that shows the help and the palette. The palette is
//! the list of commands that the entry `commands` opens, with the title `Commands`. The view
//! holds one list of the entries of the registry in two layouts, a filter, a selection and the
//! argument step of the palette.

use std::borrow::Cow;
use std::cmp::Reverse;
use std::collections::HashSet;

use mu_config::{KeyContext, KeySequence, LEADER, LEADER_ENTRY, Step};
use nucleo_matcher::pattern::{AtomKind, CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher, Utf32Str};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

use crate::keymap::{Chord, Keymap};
use crate::modal::ModalMove;
use crate::pane::page_step;
use crate::registry::{EntryId, Group};

/// The spaces after the name column and after the keys column.
const GAP: usize = 2;

/// The rows of the detail area: a rule, then two rows of the keys and the description.
pub const DETAIL_ROWS: usize = 3;

/// The layout of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// With an empty filter, each entry under the heading of its group. With a filter, the
    /// ranked matches. Enter opens the page of the selected entry and runs nothing.
    Help,
    /// One flat list of the entries that run outside a modal, or the ranked matches. Enter runs
    /// the selected entry, or opens the argument step of an entry with an argument.
    Palette,
}

/// One row of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Row {
    /// The heading of a group: a rule that holds its name.
    Heading(Group),
    /// The empty row between two groups.
    Gap,
    /// An entry, with the places of the characters of `<name> <description>` that match the
    /// filter.
    Entry {
        /// The entry.
        id: EntryId,
        /// The matched places, in order, by character.
        matched: Vec<u32>,
    },
    /// A value of the argument step, with the places of its characters that match the input.
    Value {
        /// The value.
        text: String,
        /// The matched places, in order, by character.
        matched: Vec<u32>,
    },
    /// The row of an empty result.
    NoMatch,
}

impl Row {
    /// Whether the selection can be on the row.
    const fn selectable(&self) -> bool {
        matches!(self, Self::Entry { .. } | Self::Value { .. })
    }
}

/// The argument step of an entry of the palette.
#[derive(Clone, Debug)]
pub struct ArgStep {
    entry: EntryId,
    input: String,
    values: Vec<String>,
    rows: Vec<Row>,
    selected: Option<usize>,
}

/// What Enter asks the client to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Run {
    /// Nothing.
    Nothing,
    /// Open the argument step of the entry, with the values of its argument.
    Step(EntryId),
    /// Close the view, then run the entry with the argument.
    Entry(EntryId, Option<String>),
    /// Open the page of the entry.
    Page(EntryId),
}

/// The text of the keys of each entry, and the widths of the columns of the help layout.
#[derive(Clone, Debug)]
struct Columns {
    keys: Vec<String>,
    name: usize,
    key: usize,
}

/// The styles of the parts of the view.
#[derive(Clone, Copy, Debug, Default)]
pub struct Styles {
    /// The name in a heading.
    pub heading: Style,
    /// The `─` cells of a rule.
    pub frame: Style,
    /// The name of an entry, and a value of the argument step.
    pub name: Style,
    /// The text of the argument of an entry.
    pub argument: Style,
    /// The description of an entry.
    pub description: Style,
    /// The keys of an entry.
    pub key: Style,
    /// A matched character, added to the style of its cell.
    pub matched: Style,
    /// The hint of an empty filter, and the labels of the page of an entry.
    pub filter: Style,
}

/// The state of the entry view.
#[derive(Clone, Debug)]
pub struct EntryView {
    layout: Layout,
    filter: String,
    rows: Vec<Row>,
    selected: Option<usize>,
    step: Option<ArgStep>,
    page: Option<EntryId>,
    columns: Columns,
}

impl EntryView {
    /// The view in `layout` with an empty filter. The keys of an entry that runs in the panes
    /// come from `panes`, the keys of an arrange entry from `arrange`, and the keys of each other
    /// entry from `modal`.
    #[must_use]
    pub fn new(layout: Layout, panes: &Keymap, modal: &Keymap, arrange: &Keymap) -> Self {
        let leader = leader_text(panes);
        let keys: Vec<String> = EntryId::all()
            .map(|id| {
                let keymap = if !is_modal(id) {
                    panes
                } else if id.entry().runs_in(KeyContext::Arrange) {
                    arrange
                } else {
                    modal
                };
                let chords = keymap.keys_of(id).into_iter().map(|chord| {
                    // Each chord of a keymap comes from a key name of the configuration.
                    let name = Chord::name(chord);
                    debug_assert!(name.is_some(), "a bound chord has no name: {chord:?}");
                    name.map(|name| name.to_string())
                });
                let sequences = keymap
                    .sequences_of(id)
                    .into_iter()
                    .map(|sequence| Some(sequence_text(sequence, &leader)));
                let wheel = keymap
                    .wheel_of(id)
                    .into_iter()
                    .map(|step| Some(step.name().to_owned()));
                chords
                    .chain(sequences)
                    .chain(wheel)
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .collect();
        let name = EntryId::all()
            .map(|id| name_text(id).width())
            .max()
            .unwrap_or(0);
        let key = keys.iter().map(|text| text.width()).max().unwrap_or(0);
        let mut view = Self {
            layout,
            filter: String::new(),
            rows: Vec::new(),
            selected: None,
            step: None,
            page: None,
            columns: Columns { keys, name, key },
        };
        view.build();
        view
    }

    /// The layout.
    #[must_use]
    pub const fn layout(&self) -> Layout {
        self.layout
    }

    /// The title: `Help`, `Commands`, or the name of the entry of the argument step or of the
    /// page.
    #[must_use]
    pub fn title(&self) -> &'static str {
        if let Some(id) = self.page {
            return id.entry().name;
        }
        match (&self.step, self.layout) {
            (Some(step), _) => step.entry.entry().name,
            (None, Layout::Help) => "Help",
            (None, Layout::Palette) => "Commands",
        }
    }

    /// The text of the filter row: the input of the argument step, or the filter of the list.
    #[must_use]
    pub fn filter(&self) -> &str {
        self.step.as_ref().map_or(&self.filter, |step| &step.input)
    }

    /// The rows of the list, or of the argument step.
    #[must_use]
    pub fn rows(&self) -> &[Row] {
        self.step.as_ref().map_or(&self.rows, |step| &step.rows)
    }

    /// The place of the selected row.
    #[must_use]
    pub fn selected(&self) -> Option<usize> {
        self.step
            .as_ref()
            .map_or(self.selected, |step| step.selected)
    }

    /// Whether the argument step is open.
    #[must_use]
    pub const fn in_step(&self) -> bool {
        self.step.is_some()
    }

    /// The entry whose page is open.
    #[must_use]
    pub const fn page_entry(&self) -> Option<EntryId> {
        self.page
    }

    /// Opens the page of `entry`. The list keeps its filter and its selection.
    pub fn open_page(&mut self, entry: EntryId) {
        self.page = Some(entry);
    }

    /// The text of each row, as the view draws it in a list 0 cells wide: a heading is the start
    /// of its rule, `── <name> `.
    #[must_use]
    pub fn texts(&self) -> Vec<String> {
        self.rows()
            .iter()
            .map(|row| self.line(row, &Styles::default(), 0).to_string())
            .collect()
    }

    /// The text of the selected row.
    #[must_use]
    pub fn selected_text(&self) -> Option<String> {
        let row = self.rows().get(self.selected()?)?;
        Some(self.line(row, &Styles::default(), 0).to_string())
    }

    /// The columns and the rows of the full help layout, its filter row and its detail area:
    /// the size of the content of the view.
    #[must_use]
    pub fn full_size(&self) -> (usize, usize) {
        let rows = help_rows();
        let width = rows
            .iter()
            .map(|row| self.row_line(row, &Styles::default(), true, 0).width())
            .max()
            .unwrap_or(0);
        (width, rows.len() + 1 + DETAIL_ROWS)
    }

    /// Switches to `layout`, and keeps the filter. On the page or in the argument step, leaves it
    /// first.
    pub fn set_layout(&mut self, layout: Layout) {
        self.step = None;
        self.page = None;
        self.layout = layout;
        self.build();
    }

    /// Leaves the page or the argument step. The list keeps its filter and its selection. With
    /// neither, it does nothing and gives `false`.
    pub fn leave(&mut self) -> bool {
        self.page.take().is_some() || self.step.take().is_some()
    }

    /// Opens the argument step of `entry`, with `values` as its list.
    pub fn open_step(&mut self, entry: EntryId, values: Vec<String>) {
        debug_assert!(
            self.layout == Layout::Palette && entry.entry().arg.is_some(),
            "a step is for a palette entry with an argument"
        );
        let mut step = ArgStep {
            entry,
            input: String::new(),
            values,
            rows: Vec::new(),
            selected: None,
        };
        step.build();
        self.step = Some(step);
    }

    /// Adds `text` to the end of the filter, or of the input of the argument step. On the page,
    /// it does nothing.
    pub fn type_text(&mut self, text: &str) {
        if text.is_empty() || self.page.is_some() {
            return;
        }
        if let Some(step) = self.step.as_mut() {
            step.input.push_str(text);
            step.build();
        } else {
            self.filter.push_str(text);
            self.build();
        }
    }

    /// Removes the last character of the filter, or of the input of the argument step. An
    /// empty text stays as it is. On the page, it does nothing.
    pub fn erase(&mut self) {
        if self.page.is_some() {
            return;
        }
        let text = match self.step.as_mut() {
            Some(step) => &mut step.input,
            None => &mut self.filter,
        };
        let Some((at, _)) = text.grapheme_indices(true).next_back() else {
            return;
        };
        text.truncate(at);
        match self.step.as_mut() {
            Some(step) => step.build(),
            None => self.build(),
        }
    }

    /// Moves the selection by `step`, over the rows that it can be on. `rows` is the count of
    /// rows in view, for a page. On the page of an entry, it does nothing.
    pub fn move_selection(&mut self, step: ModalMove, rows: usize) {
        if self.page.is_some() {
            return;
        }
        let (list, selected) = match self.step.as_mut() {
            Some(arg) => (&arg.rows, &mut arg.selected),
            None => (&self.rows, &mut self.selected),
        };
        let places: Vec<usize> = list
            .iter()
            .enumerate()
            .filter(|(_, row)| row.selectable())
            .map(|(place, _)| place)
            .collect();
        let Some(end) = places.len().checked_sub(1) else {
            return;
        };
        let Some(now) = selected.and_then(|at| places.iter().position(|&place| place == at)) else {
            // Only the argument step has no selection: a move forward selects the first value,
            // and a move back the last.
            let forward = match step {
                ModalMove::Lines(count) | ModalMove::Pages(count) => count > 0,
                ModalMove::Top => true,
                ModalMove::Bottom => false,
            };
            *selected = Some(places[if forward { 0 } else { end }]);
            return;
        };
        let by = |count: i32, size: usize| {
            let size = isize::try_from(size).unwrap_or(isize::MAX);
            isize::try_from(count)
                .unwrap_or(isize::MAX)
                .saturating_mul(size)
        };
        let delta = match step {
            ModalMove::Lines(count) => by(count, 1),
            ModalMove::Pages(count) => by(count, page_step(rows)),
            ModalMove::Top => isize::MIN,
            ModalMove::Bottom => isize::MAX,
        };
        let next = if delta < 0 {
            now.saturating_sub(delta.unsigned_abs())
        } else {
            now.saturating_add(delta.unsigned_abs()).min(end)
        };
        *selected = Some(places[next]);
    }

    /// What Enter asks for. On the page it asks for nothing. In the help, the selected entry asks
    /// for its page. In the palette, an entry with an argument asks for its step, and each other
    /// entry asks to run. In the step, the selected value or the text runs the entry. With no selected value and an empty input, an entry with an
    /// optional argument runs with no argument, and an entry with a required one asks for nothing.
    #[must_use]
    pub fn run(&self) -> Run {
        if self.page.is_some() {
            return Run::Nothing;
        }
        if let Some(step) = &self.step {
            let value = step
                .selected
                .and_then(|at| step.rows.get(at))
                .and_then(|row| match row {
                    Row::Value { text, .. } => Some(text.clone()),
                    _ => None,
                });
            let arg = value.or_else(|| (!step.input.is_empty()).then(|| step.input.clone()));
            let required = step.entry.entry().arg.is_some_and(|arg| arg.required);
            return match arg {
                None if required => Run::Nothing,
                arg => Run::Entry(step.entry, arg),
            };
        }
        match self.selected.and_then(|at| self.rows.get(at)) {
            Some(Row::Entry { id, .. }) if self.layout == Layout::Help => Run::Page(*id),
            Some(Row::Entry { id, .. }) if id.entry().arg.is_some() => Run::Step(*id),
            Some(Row::Entry { id, .. }) => Run::Entry(*id, None),
            _ => Run::Nothing,
        }
    }

    /// The line of the filter row: `> ` and the filter, or `> ` and the hint of an empty
    /// filter in `styles.filter`.
    #[must_use]
    pub fn filter_line(&self, styles: &Styles) -> Line<'static> {
        let text = self.filter();
        if text.is_empty() {
            Line::from(vec![
                Span::raw("> "),
                Span::styled("type to filter", styles.filter),
            ])
        } else {
            Line::from(format!("> {text}"))
        }
    }

    /// The line of `row` in a list `width` cells wide. A row of an entry in the help has three
    /// columns: the name and the argument, the keys, and the description. In the palette it has
    /// no keys column. A heading is a rule as wide as the list.
    #[must_use]
    pub fn line(&self, row: &Row, styles: &Styles, width: usize) -> Line<'static> {
        self.row_line(row, styles, self.layout == Layout::Help, width)
    }

    /// The line of the detail area: the keys of the selected entry, or `no key`, then ` · ` and
    /// its full description. In the argument step it is the entry of the step. With no entry
    /// selected, it is empty.
    #[must_use]
    pub fn detail(&self, styles: &Styles) -> Line<'static> {
        let id = match &self.step {
            Some(step) => Some(step.entry),
            None => match self.selected.and_then(|at| self.rows.get(at)) {
                Some(Row::Entry { id, .. }) => Some(*id),
                _ => None,
            },
        };
        let Some(id) = id else {
            return Line::default();
        };
        Line::from(vec![
            Span::styled(self.keys_text(id).to_owned(), styles.key),
            Span::raw(" · "),
            Span::styled(id.entry().description, styles.description),
        ])
    }

    /// The page of the open entry: its rows and its hint. The rows hold the name and the
    /// argument, `group` and `keys` with their values in one column, an empty row and the full
    /// description. The hint holds the keys of `modal-close`, then ` · back`. With no page open,
    /// both are empty.
    #[must_use]
    pub fn page(&self, styles: &Styles) -> (Vec<Line<'static>>, Line<'static>) {
        let Some(id) = self.page else {
            return (Vec::new(), Line::default());
        };
        let entry = id.entry();
        let width = "group".width().max("keys".width()) + GAP;
        let label = |text: &str| Span::styled(format!("{text}{}", pad(text, width)), styles.filter);
        let rows = vec![
            Line::from(vec![
                Span::styled(entry.name, styles.name),
                Span::styled(arg_text(id), styles.argument),
            ]),
            Line::from(vec![label("group"), Span::raw(entry.group.heading())]),
            Line::from(vec![
                label("keys"),
                Span::styled(self.keys_text(id).to_owned(), styles.key),
            ]),
            Line::default(),
            Line::styled(entry.description, styles.description),
        ];
        let close = self.keys_text(EntryId::of("modal-close"));
        let hint = Line::from(vec![
            Span::styled(close.to_owned(), styles.key),
            Span::raw(" · back"),
        ]);
        (rows, hint)
    }

    /// The keys of `id`, joined by `, `, or `no key`.
    fn keys_text(&self, id: EntryId) -> &str {
        let keys = &self.columns.keys[id.index()];
        if keys.is_empty() { "no key" } else { keys }
    }

    /// The line of `row` in a list `width` cells wide, with the keys column if `with_keys`.
    fn row_line(&self, row: &Row, styles: &Styles, with_keys: bool, width: usize) -> Line<'static> {
        match row {
            Row::Heading(group) => rule(width, Some(group.heading()), styles),
            Row::Gap => Line::default(),
            Row::NoMatch => Line::from("no match"),
            Row::Value { text, matched } => {
                Line::from(marked(text, 0, matched, styles.name, styles.matched))
            }
            Row::Entry { id, matched } => {
                let entry = id.entry();
                let name_places = entry.name.graphemes(true).count();
                let mut spans = marked(entry.name, 0, matched, styles.name, styles.matched);
                let name = name_text(*id);
                spans.push(Span::styled(arg_text(*id), styles.argument));
                spans.push(Span::raw(pad(&name, self.columns.name + GAP)));
                if with_keys {
                    let keys = &self.columns.keys[id.index()];
                    spans.push(Span::styled(keys.clone(), styles.key));
                    spans.push(Span::raw(pad(keys, self.columns.key + GAP)));
                }
                let start = u32::try_from(name_places + 1).unwrap_or(u32::MAX);
                spans.extend(marked(
                    entry.description,
                    start,
                    matched,
                    styles.description,
                    styles.matched,
                ));
                Line::from(spans)
            }
        }
    }

    /// Builds the rows of the list again, and selects the first row of an entry.
    fn build(&mut self) {
        let palette = self.layout == Layout::Palette;
        let ids: Vec<EntryId> = EntryId::all()
            .filter(|id| !(palette && is_modal(*id)))
            .collect();
        self.rows = if self.filter.is_empty() {
            if palette {
                ids.into_iter()
                    .map(|id| Row::Entry {
                        id,
                        matched: Vec::new(),
                    })
                    .collect()
            } else {
                help_rows()
            }
        } else {
            let ranked = rank_entries(&self.filter, &ids);
            if ranked.is_empty() {
                vec![Row::NoMatch]
            } else {
                ranked
                    .into_iter()
                    .map(|(place, matched)| Row::Entry {
                        id: ids[place],
                        matched,
                    })
                    .collect()
            }
        };
        self.selected = self.rows.iter().position(Row::selectable);
    }
}

impl ArgStep {
    /// Builds the rows again. With an empty input the list holds every value and nothing is
    /// selected. With text, it holds the values that match, and the first one is selected.
    fn build(&mut self) {
        if self.input.is_empty() {
            self.rows = self
                .values
                .iter()
                .map(|text| Row::Value {
                    text: text.clone(),
                    matched: Vec::new(),
                })
                .collect();
            self.selected = None;
            return;
        }
        let values: Vec<&str> = self.values.iter().map(String::as_str).collect();
        let ranked = rank_words(&self.input, &values);
        self.rows = if ranked.is_empty() && !self.values.is_empty() {
            vec![Row::NoMatch]
        } else {
            ranked
                .into_iter()
                .map(|(place, matched)| Row::Value {
                    text: self.values[place].clone(),
                    matched,
                })
                .collect()
        };
        self.selected = self.rows.iter().position(Row::selectable);
    }
}

/// The places of `texts` that match `filter`, best first, each with the places of its matched
/// characters. Places with the same score keep their order. The match ignores case, unless the
/// filter holds an uppercase letter. The filter is parsed as nucleo-matcher parses it: each word
/// must match, and `^`, `$`, `!` and `'` at the edge of a word change how it matches.
#[must_use]
pub fn rank<'a>(filter: &str, texts: impl IntoIterator<Item = &'a str>) -> Vec<(usize, Vec<u32>)> {
    ranked_by(
        &Pattern::parse(filter, CaseMatching::Smart, Normalization::Smart),
        texts,
    )
}

/// The longest text, in bytes, that nucleo-matcher matches. The matrix of nucleo-matcher 0.3.1
/// takes a slice past its allocation for a long text, so the view keeps its texts well below that
/// size. Every entry and every name of mu is shorter. A longer text of the input history matches
/// only if it holds each word of the filter.
const LONGEST_MATCH: usize = 256;

/// `text` as nucleo-matcher reads it, with one place for each grapheme. `Utf32Str::new` can
/// count bytes for a text with combining marks, so the view builds the places itself.
fn haystack<'a>(text: &'a str, buf: &'a mut Vec<char>) -> Utf32Str<'a> {
    if text.is_ascii() {
        return Utf32Str::Ascii(text.as_bytes());
    }
    buf.clear();
    buf.extend(
        text.graphemes(true)
            .filter_map(|grapheme| grapheme.chars().next()),
    );
    Utf32Str::Unicode(buf)
}

/// The places of `texts` that `pattern` matches, best first, each with its matched places in
/// order. Places with the same score keep their order.
fn ranked_by<'a>(
    pattern: &Pattern,
    texts: impl IntoIterator<Item = &'a str>,
) -> Vec<(usize, Vec<u32>)> {
    let mut matcher = Matcher::new(Config::DEFAULT);
    let mut buf = Vec::new();
    let mut found: Vec<(usize, u32, Vec<u32>)> = Vec::new();
    for (place, text) in texts.into_iter().enumerate() {
        if text.len() > LONGEST_MATCH {
            continue;
        }
        let mut indices = Vec::new();
        if let Some(score) = pattern.indices(haystack(text, &mut buf), &mut matcher, &mut indices) {
            indices.sort_unstable();
            indices.dedup();
            found.push((place, score, indices));
        }
    }
    found.sort_by_key(|(_, score, _)| Reverse(*score));
    found
        .into_iter()
        .map(|(place, _, indices)| (place, indices))
        .collect()
}

/// The places of `ids` that match `filter`, with their matched places in `<name>
/// <description>`, in four tiers: the two tiers of [`rank_words`] on the name, then the two
/// tiers on the text `<name> <description>`. An entry is in its first tier only.
fn rank_entries(filter: &str, ids: &[EntryId]) -> Vec<(usize, Vec<u32>)> {
    let names: Vec<&str> = ids.iter().map(|id| id.entry().name).collect();
    let texts: Vec<String> = ids.iter().map(|id| search_text(*id)).collect();
    let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
    let mut ranked = rank_words(filter, &names);
    add_tier(&mut ranked, rank_words(filter, &texts));
    ranked
}

/// The places of `texts` that match `filter`, with their matched places, in two tiers: the
/// text holds each word of the filter, then the text is a fuzzy match. In the first tier a text
/// equal to the filter comes first, then the texts that start with it, then the others. A text is
/// in its first tier only. Inside a part the score of the match orders the texts, and the order of
/// `texts` breaks a tie. The palette ranks the names of the entries and the values of an argument
/// with it, and so do completion and the history search.
#[must_use]
pub fn rank_words(filter: &str, texts: &[&str]) -> Vec<(usize, Vec<u32>)> {
    let mut ranked = ranked_by_words(filter, texts);
    add_tier(
        &mut ranked,
        ranked_by(&fuzzy(filter), texts.iter().copied()),
    );
    ranked
}

/// Adds the matches of `tier` after `ranked`, without the texts that `ranked` holds.
fn add_tier(ranked: &mut Vec<(usize, Vec<u32>)>, tier: Vec<(usize, Vec<u32>)>) {
    let taken: HashSet<usize> = ranked.iter().map(|(place, _)| *place).collect();
    ranked.extend(tier.into_iter().filter(|(place, _)| !taken.contains(place)));
}

/// The pattern of the fuzzy tier: each word of `filter`, with no special character.
fn fuzzy(filter: &str) -> Pattern {
    let case = if reads_case(filter) {
        CaseMatching::Respect
    } else {
        CaseMatching::Ignore
    };
    Pattern::new(filter, case, Normalization::Never, AtomKind::Fuzzy)
}

/// Whether a match of `filter` reads the case: the filter holds an uppercase letter.
fn reads_case(filter: &str) -> bool {
    filter.chars().any(char::is_uppercase)
}

/// `text` with the case of the match: as it is if the match reads the case, else in lowercase.
/// Each character folds alone, so a text and a filter fold the same way.
fn folded(text: &str, reads_case: bool) -> Cow<'_, str> {
    if reads_case {
        text.into()
    } else {
        text.chars()
            .flat_map(char::to_lowercase)
            .collect::<String>()
            .into()
    }
}

/// The first tier of [`rank_words`]: the texts that hold each word of `filter`, at any length.
/// A filter with no word matches each text. The substring match of nucleo-matcher 0.3.1 misses
/// words at the end of some texts and reads a backslash before a space as part of the word, so mu
/// compares the graphemes itself.
fn ranked_by_words(filter: &str, texts: &[&str]) -> Vec<(usize, Vec<u32>)> {
    let reads_case = reads_case(filter);
    let filter = folded(filter, reads_case);
    let words: Vec<Vec<&str>> = filter
        .split_whitespace()
        .map(|word| word.graphemes(true).collect())
        .collect();
    let mut found = Vec::new();
    for (place, text) in texts.iter().enumerate() {
        let text = folded(text, reads_case);
        // The test of the bytes is much faster than the split, and most texts fail it.
        if !filter.split_whitespace().all(|word| text.contains(word)) {
            continue;
        }
        let graphemes: Vec<&str> = text.graphemes(true).collect();
        let Some((score, matched)) = word_places(&graphemes, &words) else {
            continue;
        };
        let part = if text == filter {
            0
        } else if text.starts_with(&*filter) {
            1
        } else {
            2
        };
        found.push((place, (part, Reverse(score)), matched));
    }
    found.sort_by_key(|(_, rank, _)| *rank);
    found
        .into_iter()
        .map(|(place, _, matched)| (place, matched))
        .collect()
}

/// The score of `words` in `text` and the places of their graphemes, in order and each one time.
/// A word takes its best place: the first one at the start of a word, else the first one after a
/// character that is no letter and no digit, else the first one. `None` if `text` does not hold
/// each word.
fn word_places(text: &[&str], words: &[Vec<&str>]) -> Option<(u32, Vec<u32>)> {
    let mut score = 0;
    let mut matched = Vec::new();
    for word in words {
        let (start, Reverse(place)) = (0..)
            .zip(text.windows(word.len()))
            .filter(|(_, part)| part == word)
            .map(|(place, _)| (start_score(text, place), Reverse(place)))
            .max()?;
        score += start;
        matched.extend(
            (0..)
                .zip(text)
                .skip(place)
                .take(word.len())
                .map(|(at, _)| at),
        );
    }
    matched.sort_unstable();
    matched.dedup();
    Some((score, matched))
}

/// How well a word starts at `place` of `text`: 2 at the start of the text or after white space,
/// 1 after another character that is no letter and no digit, and 0 after a letter or a digit.
fn start_score(text: &[&str], place: usize) -> u32 {
    let before = place
        .checked_sub(1)
        .and_then(|before| text.get(before))
        .and_then(|grapheme| grapheme.chars().next());
    match before {
        Some(c) if c.is_alphanumeric() => 0,
        Some(c) if !c.is_whitespace() => 1,
        _ => 2,
    }
}

/// Whether `id` does not run in the panes: a modal entry or an arrange entry.
fn is_modal(id: EntryId) -> bool {
    !id.entry().runs_in(KeyContext::Panes)
}

/// The rows of the help layout with an empty filter: each group under its heading.
fn help_rows() -> Vec<Row> {
    let mut rows = Vec::new();
    for group in Group::ALL {
        if !rows.is_empty() {
            rows.push(Row::Gap);
        }
        rows.push(Row::Heading(group));
        rows.extend(
            EntryId::all()
                .filter(|id| id.entry().group == group)
                .map(|id| Row::Entry {
                    id,
                    matched: Vec::new(),
                }),
        );
    }
    rows
}

/// The text that the filter matches for `id`: its name, a space and its description.
fn search_text(id: EntryId) -> String {
    let entry = id.entry();
    format!("{} {}", entry.name, entry.description)
}

/// The text of the argument of `id`: ` <word>` for a required argument, ` [word]` for an
/// optional one, and nothing for none.
pub(crate) fn arg_text(id: EntryId) -> String {
    match id.entry().arg {
        None => String::new(),
        Some(arg) if arg.required => format!(" <{}>", arg.kind.word()),
        Some(arg) => format!(" [{}]", arg.kind.word()),
    }
}

/// The name of `id` and the text of its argument.
fn name_text(id: EntryId) -> String {
    format!("{}{}", id.entry().name, arg_text(id))
}

/// The spaces that bring `text` to the width `width`, and at least one.
fn pad(text: &str, width: usize) -> String {
    " ".repeat(width.saturating_sub(text.width()).max(1))
}

/// A rule `width` cells wide: `─` in `styles.frame`. With a label, it starts with `── `, the
/// label in `styles.heading` and a space. A width narrower than that start gives the start
/// alone, so the line is then wider than `width`.
#[must_use]
pub fn rule(width: usize, label: Option<&str>, styles: &Styles) -> Line<'static> {
    let Some(label) = label else {
        return Line::styled("─".repeat(width), styles.frame);
    };
    let start = 3 + label.width() + 1;
    Line::from(vec![
        Span::styled("── ", styles.frame),
        Span::styled(label.to_owned(), styles.heading),
        Span::styled(
            format!(" {}", "─".repeat(width.saturating_sub(start))),
            styles.frame,
        ),
    ])
}

/// The spans of `text`, whose first grapheme is at the place `start` of the matched text. Each
/// grapheme takes `base`, and the graphemes at the places of `matched` take `style` on top. A
/// place counts one grapheme, as in [`haystack`].
fn marked(
    text: &str,
    start: u32,
    matched: &[u32],
    base: Style,
    style: Style,
) -> Vec<Span<'static>> {
    let mut spans: Vec<Span<'static>> = Vec::new();
    let mut run = String::new();
    let mut run_on = false;
    for (place, grapheme) in (start..).zip(text.graphemes(true)) {
        let on = matched.binary_search(&place).is_ok();
        if on != run_on && !run.is_empty() {
            spans.push(span(std::mem::take(&mut run), run_on, base, style));
        }
        run_on = on;
        run.push_str(grapheme);
    }
    if !run.is_empty() {
        spans.push(span(run, run_on, base, style));
    }
    spans
}

fn span(text: String, on: bool, base: Style, style: Style) -> Span<'static> {
    Span::styled(text, if on { base.patch(style) } else { base })
}

/// The text of the word `leader` in the help: the first chord of `panes` that runs `leader`, else
/// its first wheel step that runs it, else `leader`.
fn leader_text(panes: &Keymap) -> String {
    let leader = EntryId::of(LEADER_ENTRY);
    panes
        .keys_of(leader)
        .into_iter()
        .find_map(Chord::name)
        .map(|name| name.to_string())
        .or_else(|| {
            panes
                .wheel_of(leader)
                .first()
                .map(|step| step.name().to_owned())
        })
        .unwrap_or_else(|| LEADER.to_owned())
}

/// The text of `sequence` in the help: each step by its key name, the word `leader` as `leader`
/// shows, joined by one space.
fn sequence_text(sequence: &KeySequence, leader: &str) -> String {
    sequence
        .steps()
        .iter()
        .map(|step| match step {
            Step::Leader => leader.to_owned(),
            Step::Key(name) => name.to_string(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}
