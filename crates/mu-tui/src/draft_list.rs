//! The draft list: the content of the modal that lists the drafts of this device. A world and a
//! typed text narrow them. It says which draft to pull or to delete.

use mu_config::EditorTarget;
use mu_model::rank::rank_words;
use mu_model::{DraftAsk, DraftHolder, DraftId, ListedDraft, WorldId, clean};
use ratatui::style::Style;
use ratatui::text::{Line, Span};

use crate::completion::{Anchor, NO_MATCH};
use crate::drafts::target_words;
use crate::entry_view::{Styles, erase_last};
use crate::modal::ModalMove;
use crate::model::{Owner, PaneKey};
use crate::text_row::{ELLIPSIS, one_line, text_row};
use crate::width::Profile;

/// The question of the row that asks, before the text of its draft.
const QUESTION: &str = "Enter deletes this: ";
/// The characters at the end of the id of a world that tell it from the others.
const SHORT_ID: usize = 8;
/// The spaces between two columns.
const GAP: usize = 2;

/// The worlds whose drafts the list shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// One world.
    World(WorldId),
    /// Every world, also one that the client does not know.
    All,
}

impl Scope {
    fn holds(self, draft: &ListedDraft) -> bool {
        match self {
            Self::World(world) => draft.world == world,
            Self::All => true,
        }
    }
}

/// What the list does now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    /// It waits for its first drafts.
    Loading,
    /// It takes each input.
    Ready,
    /// The row of the draft asks whether to delete it.
    Asks(DraftId),
    /// A pull, a delete or the load after it runs.
    Waits,
}

/// What Enter does with the selected draft.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Choice {
    Pull(DraftId),
    Delete(DraftId),
}

/// A row of the list.
#[derive(Clone, Debug)]
struct Row {
    /// The index of the draft.
    draft: usize,
    /// The places of the matched graphemes, in order.
    matched: Vec<u32>,
}

/// The state of the draft list.
#[derive(Clone, Debug)]
pub struct DraftList {
    /// The editor that had the input focus when the list opened.
    target: PaneKey,
    scope: Scope,
    title: String,
    /// The search text.
    filter: String,
    /// Each draft but the one of the target, the newest first.
    drafts: Vec<ListedDraft>,
    /// The target of each draft in the words of the label, or nothing for an unbound one.
    targets: Vec<String>,
    /// The drafts of the scope that match, in the order of the screen: the best match last.
    rows: Vec<Row>,
    selected: Option<usize>,
    anchor: Anchor,
    state: State,
    /// The last load.
    asked: Option<DraftAsk>,
    /// The worlds of the client with their names, in their order.
    worlds: Vec<(WorldId, String)>,
    /// The current world.
    current: Option<WorldId>,
    /// The time, in milliseconds since the Unix epoch.
    now_ms: i64,
}

impl DraftList {
    /// The list of the drafts of `scope` for the editor `target`, which is at `anchor`. It waits
    /// for its drafts.
    pub(crate) const fn new(target: PaneKey, scope: Scope, anchor: Anchor) -> Self {
        Self {
            target,
            scope,
            title: String::new(),
            filter: String::new(),
            drafts: Vec::new(),
            targets: Vec::new(),
            rows: Vec::new(),
            selected: None,
            anchor,
            state: State::Loading,
            asked: None,
            worlds: Vec::new(),
            current: None,
            now_ms: 0,
        }
    }

    /// The editor that a pull fills.
    pub(crate) const fn target(&self) -> &PaneKey {
        &self.target
    }

    /// Follows the editor `from` to the key `to`, and the editor `to` to the key `from`. The key
    /// of the list keeps its tab, as the states of a bound editor do.
    pub(crate) fn swap(&mut self, from: &PaneKey, to: &PaneKey) {
        let is =
            |name: &PaneKey| self.target.owner == name.owner && self.target.block == name.block;
        let name = if is(from) {
            to
        } else if is(to) {
            from
        } else {
            return;
        };
        let tab = self.target.tab.take();
        self.target = PaneKey {
            tab,
            ..name.clone()
        };
    }

    /// Follows the world `from` to its new id `to`.
    pub(crate) fn move_world(&mut self, from: WorldId, to: WorldId) {
        if self.target.owner == Owner::World(from) {
            self.target.owner = Owner::World(to);
        }
        if self.scope == Scope::World(from) {
            self.scope = Scope::World(to);
        }
        for draft in self.drafts.iter_mut().filter(|draft| draft.world == from) {
            draft.world = to;
        }
        let (before, draft) = (self.selected, self.selected_draft().map(|draft| draft.id));
        self.build_at(before, draft);
    }

    /// Takes the worlds of the client in their order, the current one, and the time.
    pub(crate) fn follow(
        &mut self,
        worlds: Vec<(WorldId, String)>,
        current: Option<WorldId>,
        now_ms: i64,
    ) {
        self.worlds = worlds;
        self.current = current;
        self.now_ms = now_ms;
        self.set_title();
    }

    fn set_title(&mut self) {
        self.title = match self.scope {
            Scope::World(world) => format!("Drafts: {}", clean(&self.name_of(world))),
            Scope::All => "Drafts: all worlds".to_owned(),
        };
    }

    /// The title, on the top row of the frame.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The name of `world`, or the end of its id for a world that the client does not know.
    fn name_of(&self, world: WorldId) -> String {
        self.known(world).map_or_else(
            || {
                let id = world.to_string();
                let start = id.len().saturating_sub(SHORT_ID);
                format!("unknown world {}", &id[start..])
            },
            str::to_owned,
        )
    }

    fn known(&self, world: WorldId) -> Option<&str> {
        let mut worlds = self.worlds.iter();
        let (_, name) = worlds.find(|(id, _)| *id == world)?;
        Some(name)
    }

    /// Notes the load `ask`, whose answer the list takes. A list that shows drafts keeps them until
    /// the answer, and takes no other input.
    pub(crate) fn load(&mut self, ask: DraftAsk) {
        self.asked = Some(ask);
        if self.state != State::Loading {
            self.state = State::Waits;
        }
    }

    /// Whether `ask` is the last load.
    pub(crate) fn asked(&self, ask: DraftAsk) -> bool {
        self.asked == Some(ask)
    }

    /// Takes `drafts`, the newest first, without the draft `own` of the target. The selected draft
    /// stays selected. If it is gone, the row at its place is selected, or the last row.
    pub(crate) fn set_drafts(
        &mut self,
        mut drafts: Vec<ListedDraft>,
        own: Option<DraftId>,
        words: &EditorTarget,
    ) {
        let before = self.selected;
        let draft = self.selected_draft().map(|draft| draft.id);
        drafts.retain(|draft| Some(draft.id) != own);
        let named = |draft: &ListedDraft| {
            let target = draft.target.as_ref();
            target.map_or_default(|target| one_line(&target_words(words, target)))
        };
        self.targets = drafts.iter().map(named).collect();
        self.drafts = drafts;
        self.state = State::Ready;
        self.build_at(before, draft);
    }

    /// Notes that a pull or a delete runs, so the list takes no input until the next load ends.
    pub(crate) const fn wait(&mut self) {
        self.state = State::Waits;
    }

    /// Whether a pull, a delete or the load after it runs.
    pub(crate) const fn waits(&self) -> bool {
        matches!(self.state, State::Waits)
    }

    /// Ends the question of a row, and keeps its draft.
    pub(crate) const fn keep(&mut self) {
        if matches!(self.state, State::Asks(_)) {
            self.state = State::Ready;
        }
    }

    /// Ends the question of a row, if one asks. Gives whether one did.
    pub(crate) const fn leave(&mut self) -> bool {
        let asks = matches!(self.state, State::Asks(_));
        self.keep();
        asks
    }

    /// Whether the list takes an input that changes what it shows. Such an input ends the question
    /// of a row.
    const fn takes_input(&mut self) -> bool {
        self.keep();
        !self.waits()
    }

    /// Lets the selected row ask whether to delete its draft. Gives `false`, and asks nothing, if
    /// another client holds the draft.
    pub(crate) fn ask_delete(&mut self) -> bool {
        if self.state != State::Ready {
            return true;
        }
        let Some(draft) = self.selected_draft() else {
            return true;
        };
        if draft.holder == DraftHolder::Another {
            return false;
        }
        self.state = State::Asks(draft.id);
        true
    }

    /// What Enter does now, or none if there is nothing to do.
    pub(crate) fn choice(&self) -> Option<Choice> {
        match self.state {
            State::Loading | State::Waits => None,
            State::Ready => self.selected_draft().map(|draft| Choice::Pull(draft.id)),
            State::Asks(id) => Some(Choice::Delete(id)),
        }
    }

    /// The draft `id` of the list.
    pub(crate) fn draft(&self, id: DraftId) -> Option<&ListedDraft> {
        self.drafts.iter().find(|draft| draft.id == id)
    }

    /// The text of the draft `id` in the list.
    pub(crate) fn text_of(&self, id: DraftId) -> Option<&str> {
        let mut drafts = self.drafts.iter();
        let draft = drafts.find(|draft| draft.id == id)?;
        Some(&draft.text)
    }

    fn selected_draft(&self) -> Option<&ListedDraft> {
        let row = self.rows.get(self.selected?)?;
        self.drafts.get(row.draft)
    }

    /// Shows the drafts of the next scope. The order is the current world, all worlds, each other
    /// world with a draft, and each unknown world with a draft. The other worlds keep the order of
    /// the client.
    pub(crate) fn next_scope(&mut self) {
        if !self.takes_input() {
            return;
        }
        let others = self.worlds.iter().map(|(world, _)| *world);
        let others = others.filter(|world| self.drafts.iter().any(|draft| draft.world == *world));
        let unknown = self.drafts.iter().map(|draft| draft.world);
        let unknown = unknown.filter(|world| self.known(*world).is_none());
        let mut scopes: Vec<Scope> = self.current.map(Scope::World).into_iter().collect();
        scopes.push(Scope::All);
        for scope in others.chain(unknown).map(Scope::World) {
            if !scopes.contains(&scope) {
                scopes.push(scope);
            }
        }
        let now = scopes.iter().position(|scope| *scope == self.scope);
        self.scope = scopes[now.map_or(0, |at| (at + 1) % scopes.len())];
        self.set_title();
        self.build();
    }

    /// The search text.
    #[must_use]
    pub fn filter(&self) -> &str {
        &self.filter
    }

    /// Adds `text`, which holds no line break, to the end of the search text, with one space for
    /// each tab.
    pub(crate) fn type_text(&mut self, text: &str) {
        if self.takes_input() && !text.is_empty() {
            self.filter.push_str(&one_line(text));
            self.build();
        }
    }

    /// Removes the last character of the search text. With an empty search text, no row changes.
    pub(crate) fn erase(&mut self) {
        if self.takes_input() && erase_last(&mut self.filter) {
            self.build();
        }
    }

    /// Moves the selection by `step`, with `rows` rows in view.
    pub(crate) fn move_selection(&mut self, step: ModalMove, rows: usize) {
        if self.takes_input() {
            self.selected = step.target(self.selected, self.rows.len(), rows);
        }
    }

    /// The count of the drafts of the scope, with no search text.
    pub(crate) fn draft_count(&self) -> usize {
        self.in_scope().count()
    }

    fn in_scope(&self) -> impl Iterator<Item = (usize, &ListedDraft)> {
        let drafts = self.drafts.iter().enumerate();
        drafts.filter(|(_, draft)| self.scope.holds(draft))
    }

    /// The count of the rows.
    pub(crate) const fn row_count(&self) -> usize {
        self.rows.len()
    }

    /// The place of the selected row, or `None` with no row.
    #[must_use]
    pub const fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// Where the list can sit next to its editor.
    pub(crate) const fn anchor(&self) -> Anchor {
        self.anchor
    }

    /// Puts the list next to the editor at `anchor`.
    pub(crate) const fn set_anchor(&mut self, anchor: Anchor) {
        self.anchor = anchor;
    }

    /// The one row of a list with no row.
    pub(crate) fn empty_text(&self) -> &'static str {
        if self.state == State::Loading {
            "reading the drafts"
        } else if self.draft_count() == 0 {
            "no draft"
        } else {
            NO_MATCH
        }
    }

    /// The text at the right end of the search row. While a row asks, it says what ends the
    /// question. In a list of one world, it is the count of the drafts of the other worlds.
    pub(crate) fn note(&self) -> Option<String> {
        if matches!(self.state, State::Asks(_)) {
            return Some("any other key keeps the draft".to_owned());
        }
        let others = self.drafts.len() - self.draft_count();
        (others > 0).then(|| format!("{others} more in other worlds"))
    }

    /// The line of the row `at` in a list `width` cells wide. It has the editor, the world in a list
    /// of all worlds, the age, and the text. The widths come from `profile`.
    pub(crate) fn line(
        &self,
        at: usize,
        styles: &Styles,
        width: usize,
        profile: &Profile,
    ) -> Line<'static> {
        let Some(row) = self.rows.get(at) else {
            return Line::default();
        };
        let draft = &self.drafts[row.draft];
        let widest = |cell: &dyn Fn(&ListedDraft) -> String| {
            let widths = self
                .in_scope()
                .map(|(_, each)| profile.width_of(&cell(each)));
            widths.max().unwrap_or_default()
        };
        let quarter = width / 4;
        let editor = |each: &ListedDraft| each.editor.to_string();
        let age = |each: &ListedDraft| self.age_of(each);
        let columns = widest(&editor).min(quarter);
        let mut spans = column(&editor(draft), columns, styles.name, false, profile);
        let target_widths = self.in_scope().map(|(at, _)| &self.targets[at]);
        let target_widths = target_widths.map(|target| profile.width_of(target));
        let targets = target_widths.max().unwrap_or_default().min(quarter);
        if targets > 0 {
            let target = &self.targets[row.draft];
            spans.extend(column(target, targets, styles.argument, false, profile));
        }
        if self.scope == Scope::All {
            let world = |each: &ListedDraft| self.name_of(each.world);
            // The name takes more than a quarter while the text keeps a quarter.
            let others = columns + targets + widest(&age) + 3 * GAP + quarter;
            let columns = widest(&world).min(quarter.max(width.saturating_sub(others)));
            // The end of an unknown world tells it from the others.
            let keeps_end = self.known(draft.world).is_none();
            let style = styles.argument;
            spans.extend(column(&world(draft), columns, style, keeps_end, profile));
        }
        spans.extend(column(
            &age(draft),
            widest(&age),
            styles.description,
            false,
            profile,
        ));
        let mut room = width.saturating_sub(spans.iter().map(|span| cells(span, profile)).sum());
        if self.state == State::Asks(draft.id) {
            let question = profile.width_of(QUESTION);
            if room <= question {
                spans.clear();
                room = width;
            }
            spans.push(Span::raw(QUESTION));
            room = room.saturating_sub(question);
        }
        spans.extend(text_row(&draft.text, &row.matched, styles, room, profile));
        Line::from(spans)
    }

    /// The time since the last change of `draft`, or `in use` for a draft of another client.
    fn age_of(&self, draft: &ListedDraft) -> String {
        const MINUTE: i64 = 60;
        const HOUR: i64 = 60 * MINUTE;
        const DAY: i64 = 24 * HOUR;
        if draft.holder == DraftHolder::Another {
            return "in use".to_owned();
        }
        match self.now_ms.saturating_sub(draft.changed_ms) / 1_000 {
            ..MINUTE => "now".to_owned(),
            age @ MINUTE..HOUR => format!("{} m ago", age / MINUTE),
            age @ HOUR..DAY => format!("{} h ago", age / HOUR),
            age => format!("{} d ago", age / DAY),
        }
    }

    /// Ranks the drafts of the scope again, and selects `draft`. If it is gone, it selects the row
    /// at the place `before`, or the last row.
    fn build_at(&mut self, before: Option<usize>, draft: Option<DraftId>) {
        self.build();
        let mut rows = self.rows.iter();
        let same = rows.position(|row| Some(self.drafts[row.draft].id) == draft);
        if let Some(place) = same.or(before) {
            self.selected = self.rows.len().checked_sub(1).map(|last| place.min(last));
        }
    }

    /// Ranks the drafts of the scope again, and selects the last row.
    fn build(&mut self) {
        let (places, texts): (Vec<usize>, Vec<&str>) = self
            .in_scope()
            .map(|(place, draft)| (place, draft.text.as_str()))
            .unzip();
        self.rows = rank_words(&self.filter, &texts)
            .into_iter()
            .rev()
            .map(|(at, matched)| Row {
                draft: places[at],
                matched,
            })
            .collect();
        self.selected = self.rows.len().checked_sub(1);
    }
}

/// The cells that `span` takes.
fn cells(span: &Span<'_>, profile: &Profile) -> usize {
    profile.width_of(&span.content)
}

/// `text` in `style` as a column of `width` cells, and then the gap. A text that does not fit
/// loses its end, or with `keeps_end` its start, and shows `…` there.
fn column(
    text: &str,
    width: usize,
    style: Style,
    keeps_end: bool,
    profile: &Profile,
) -> Vec<Span<'static>> {
    let whole = profile.width_of(text);
    let (shown, used) = if whole <= width {
        (text.to_owned(), whole)
    } else {
        let sign = profile.width(ELLIPSIS);
        let (part, used) = profile.cut(text, width.saturating_sub(sign), keeps_end);
        let shown = if keeps_end {
            format!("{ELLIPSIS}{part}")
        } else {
            format!("{part}{ELLIPSIS}")
        };
        (shown, used + sign)
    };
    vec![
        Span::styled(shown, style),
        Span::raw(" ".repeat(width.saturating_sub(used) + GAP)),
    ]
}
