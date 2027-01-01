//! The output panes and their lines. A pane keeps its lines in chunks of a fixed number of lines.
//!
//! The number of a line is never used again, so a position stays valid after the pane drops its
//! oldest lines. A chunk holds the text of its lines in one string, the runs of their styles in
//! one list, one record for each line, and a table of the styles that its runs name.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::Arc;

use mu_config::layout::BlockName;

use crate::WorldId;
use crate::edge::{
    Bounds, Divider, Line, LineKind, Owner, Page, PaneId, PaneKey, StyleRun, StyledText, TextStyle,
};
use crate::key::moved_key;
use crate::state::dividers::{Boundaries, Stamp};
use crate::state::renames::swapped;
use crate::text::{clean_styled, without_controls};

#[cfg(test)]
mod tests;

/// The number of lines in one chunk.
const CHUNK_LINES: usize = 4096;

/// The number of lines that a pane keeps.
pub const CAPACITY: usize = 100_000;

/// The most lines of one page, so that one call holds the lock for a short time.
pub(crate) const PAGE_MAX: u32 = 1000;

/// The pane of `main` of no world, which is there from the start.
pub(crate) const CLIENT_MAIN: PaneId = PaneId::FIRST;

/// The id of a style in the style table of a chunk.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct StyleId(u32);

impl StyleId {
    /// The default style. Every chunk has it.
    const DEFAULT: Self = Self(0);
}

#[derive(Clone, Copy, Debug)]
struct Run {
    start: u32,
    end: u32,
    style: StyleId,
}

#[derive(Clone, Debug)]
struct Record {
    text_end: usize,
    run_end: usize,
    kind: LineKind,
    owner: Option<Arc<str>>,
    game: Option<WorldId>,
    left_out: bool,
}

/// A line to add to a pane.
#[derive(Clone, Copy)]
pub(crate) struct NewLine<'a> {
    kind: LineKind,
    text: &'a StyledText,
    /// The stamp of the line of an event, which gives the boundary above it.
    stamp: Option<&'a Stamp>,
    /// The world whose game sent the line, or none for each other line. The style rules of this
    /// world apply to the line.
    game: Option<WorldId>,
}

impl<'a> NewLine<'a> {
    /// A line of no event, such as a notice.
    pub(crate) const fn new(kind: LineKind, text: &'a StyledText) -> Self {
        Self {
            kind,
            text,
            stamp: None,
            game: None,
        }
    }

    /// The line of an event with the stamp `stamp`.
    pub(crate) const fn stamped(self, stamp: Option<&'a Stamp>) -> Self {
        Self { stamp, ..self }
    }

    /// The line that the game of the world `game` sent, or none if no game sent it.
    pub(crate) const fn sent_by(self, game: Option<WorldId>) -> Self {
        Self { game, ..self }
    }
}

#[derive(Debug)]
struct Chunk {
    text: String,
    runs: Vec<Run>,
    records: Vec<Record>,
    /// Each style of the runs, at the index of its id.
    styles: Vec<TextStyle>,
}

impl Chunk {
    fn new() -> Self {
        Self {
            text: String::new(),
            runs: Vec::new(),
            records: Vec::with_capacity(CHUNK_LINES),
            styles: vec![TextStyle::default()],
        }
    }

    fn style(&self, id: StyleId) -> TextStyle {
        let index = usize::try_from(id.0).ok();
        let style = index.and_then(|index| self.styles.get(index));
        style.copied().unwrap_or_default()
    }

    /// The id of `style`, which this adds to the table if it is new. `ids` holds the id of each
    /// style of the table.
    fn intern(&mut self, ids: &mut HashMap<TextStyle, StyleId>, style: TextStyle) -> StyleId {
        *ids.entry(style).or_insert_with(|| {
            // A chunk with more styles than an id counts does not fit into memory. Such a style
            // shows as the default style.
            let Ok(index) = u32::try_from(self.styles.len()) else {
                return StyleId::DEFAULT;
            };
            self.styles.push(style);
            StyleId(index)
        })
    }
}

/// The ids of the styles of a chunk with no line.
fn first_ids() -> HashMap<TextStyle, StyleId> {
    HashMap::from([(TextStyle::default(), StyleId::DEFAULT)])
}

/// The lines of one pane.
#[derive(Debug)]
struct LineStore {
    chunks: VecDeque<Chunk>,
    /// The number of the first record of the first chunk.
    base: u64,
    /// The number of the oldest line that the store keeps.
    first: u64,
    /// One past the number of the newest line.
    end: u64,
    capacity: usize,
    /// The id of each style of the newest chunk.
    style_ids: HashMap<TextStyle, StyleId>,
    /// The owner of the newest line that has one. The lines of one owner share its text.
    owner: Option<Arc<str>>,
    /// The boundary above each line that has one, by the number of the line. Few lines have one.
    dividers: BTreeMap<u64, Divider>,
}

impl LineStore {
    /// A store with no line that keeps at most `capacity` lines. A capacity of 0 counts as 1.
    fn new(capacity: usize) -> Self {
        Self {
            chunks: VecDeque::new(),
            base: 0,
            first: 0,
            end: 0,
            capacity: capacity.max(1),
            style_ids: first_ids(),
            owner: None,
            dividers: BTreeMap::new(),
        }
    }

    fn bounds(&self) -> Bounds {
        Bounds {
            oldest: self.first,
            newest: (self.end > self.first).then(|| self.end - 1),
        }
    }

    fn shared(&mut self, owner: &str) -> Arc<str> {
        match &self.owner {
            Some(shared) if **shared == *owner => Arc::clone(shared),
            _ => Arc::clone(self.owner.insert(owner.into())),
        }
    }

    /// Adds a line at the end with the boundary `divider` above it, and drops the oldest line if
    /// the store is then over its capacity. Gives the number of the line.
    fn push(
        &mut self,
        owner: Option<&str>,
        kind: LineKind,
        text: &StyledText,
        divider: Option<Divider>,
        game: Option<WorldId>,
    ) -> u64 {
        let owner = owner.map(|owner| self.shared(owner));
        if self
            .chunks
            .back()
            .is_none_or(|chunk| chunk.records.len() == CHUNK_LINES)
        {
            self.chunks.push_back(Chunk::new());
            self.style_ids = first_ids();
        }
        if let Some(chunk) = self.chunks.back_mut() {
            chunk.text.push_str(&text.text);
            for run in &text.runs {
                let style = chunk.intern(&mut self.style_ids, run.style);
                chunk.runs.push(Run {
                    start: run.start,
                    end: run.end,
                    style,
                });
            }
            chunk.records.push(Record {
                text_end: chunk.text.len(),
                run_end: chunk.runs.len(),
                kind,
                owner,
                game,
                left_out: text.left_out && kind == LineKind::Game,
            });
        }
        let number = self.end;
        if let Some(divider) = divider {
            self.dividers.insert(number, divider);
        }
        self.end += 1;
        self.drop_to(self.end.saturating_sub(self.capacity as u64));
        number
    }

    /// Drops each line before the line `first`, and frees each chunk with no live line.
    fn drop_to(&mut self, first: u64) {
        self.first = self.first.max(first).min(self.end);
        while let Some(oldest) = self.dividers.first_entry()
            && *oldest.key() < self.first
        {
            oldest.remove();
        }
        while let Some(front) = self.chunks.front() {
            let front_end = self.base + front.records.len() as u64;
            if front_end > self.first {
                break;
            }
            self.base = front_end;
            self.chunks.pop_front();
        }
        if self.chunks.is_empty() {
            self.base = self.end;
        }
    }

    /// Drops every line. The next line gets the next number.
    fn clear(&mut self) {
        // A chunk that is not full stays in front of the next line, because its records give the
        // place of each line. So the chunks go here too.
        self.chunks.clear();
        self.dividers.clear();
        self.style_ids = first_ids();
        self.first = self.end;
        self.base = self.end;
    }

    /// The world whose game sent the line `number`.
    fn game(&self, number: u64) -> Option<WorldId> {
        let offset = usize::try_from(number.checked_sub(self.base)?).ok()?;
        let chunk = self.chunks.get(offset / CHUNK_LINES)?;
        chunk.records.get(offset % CHUNK_LINES)?.game
    }

    /// Drops every line that is not a notice of the client. Each notice gets a new number.
    fn clear_events(&mut self) {
        let kinds = self.chunks.iter().flat_map(|chunk| &chunk.records);
        let notices: Vec<Line> = (self.base..)
            .zip(kinds)
            .filter(|(_, record)| matches!(record.kind, LineKind::Notice(_)))
            .filter_map(|(number, _)| self.line(number))
            .collect();
        self.clear();
        for notice in notices {
            let text = StyledText {
                text: notice.text,
                runs: notice.runs,
                left_out: notice.left_out,
            };
            self.push(notice.owner.as_deref(), notice.kind, &text, None, None);
        }
    }

    /// The line `number`, if the store keeps it.
    fn line(&self, number: u64) -> Option<Line> {
        if number < self.first || number >= self.end {
            return None;
        }
        let offset = usize::try_from(number - self.base).ok()?;
        let chunk = self.chunks.get(offset / CHUNK_LINES)?;
        let index = offset % CHUNK_LINES;
        let record = chunk.records.get(index)?;
        let (text_start, run_start) = match index.checked_sub(1) {
            Some(previous) => {
                let previous = chunk.records.get(previous)?;
                (previous.text_end, previous.run_end)
            }
            None => (0, 0),
        };
        let runs = chunk.runs.get(run_start..record.run_end)?;
        Some(Line {
            number,
            owner: record.owner.as_deref().map(str::to_owned),
            kind: record.kind,
            text: chunk.text.get(text_start..record.text_end)?.to_owned(),
            runs: runs
                .iter()
                .map(|run| StyleRun {
                    start: run.start,
                    end: run.end,
                    style: chunk.style(run.style),
                })
                .collect(),
            left_out: record.left_out,
            divider: self.dividers.get(&number).copied(),
        })
    }

    /// At most `count` lines directly before the line `before`, oldest first.
    fn before(&self, before: u64, count: u32) -> Vec<Line> {
        let end = before.min(self.end);
        let start = end
            .saturating_sub(u64::from(count.min(PAGE_MAX)))
            .max(self.first);
        (start..end)
            .filter_map(|number| self.line(number))
            .collect()
    }
}

#[derive(Debug)]
struct Pane {
    key: PaneKey,
    lines: LineStore,
    boundaries: Boundaries,
    unfinished: Option<StyledText>,
    /// The count of the changes of the styles that the rules give its lines.
    styles: u64,
}

impl Pane {
    fn new(key: PaneKey) -> Self {
        Self {
            key,
            lines: LineStore::new(CAPACITY),
            boundaries: Boundaries::default(),
            unfinished: None,
            styles: 0,
        }
    }
}

/// The output panes, and the id of each pane by its key. A new id comes only from
/// [`Panes::make`], and [`CLIENT_MAIN`] is the id of the first pane. Only the pane of a tab goes
/// away, and its id names no other pane after it.
#[derive(Debug)]
pub(crate) struct Panes {
    /// Each pane, at the index of its id, or none for a pane that went away.
    panes: Vec<Option<Pane>>,
    ids: HashMap<PaneKey, PaneId>,
}

impl Default for Panes {
    fn default() -> Self {
        Self::new()
    }
}

impl Panes {
    /// The pane of `main` of no world alone.
    pub(crate) fn new() -> Self {
        let key = PaneKey::main(None);
        Self {
            panes: vec![Some(Pane::new(key.clone()))],
            ids: HashMap::from([(key, CLIENT_MAIN)]),
        }
    }

    fn get(&self, id: PaneId) -> Option<&Pane> {
        self.panes.get(id.index())?.as_ref()
    }

    fn get_mut(&mut self, id: PaneId) -> Option<&mut Pane> {
        self.panes.get_mut(id.index())?.as_mut()
    }

    /// Removes the pane `id` with its lines, so they free their memory.
    pub(crate) fn remove(&mut self, id: PaneId) {
        if let Some(pane) = self.panes.get_mut(id.index()).and_then(Option::take) {
            self.ids.remove(&pane.key);
        }
    }

    /// Exchanges the keys of the panes of `owner` with the names `old` and `new`, tabs too.
    pub(crate) fn swap(&mut self, owner: &Owner, old: &BlockName, new: &BlockName) {
        let mut moved = Vec::new();
        for (index, pane) in self.panes.iter_mut().enumerate() {
            let Some(pane) = pane.as_mut().filter(|pane| pane.key.owner == *owner) else {
                continue;
            };
            if let Some(block) = swapped(&pane.key.block, old, new) {
                self.ids.remove(&pane.key);
                pane.key.block = block.clone();
                moved.push((pane.key.clone(), PaneId::at(index)));
            }
        }
        self.ids.extend(moved);
    }

    /// Gives each pane whose key names the world `from` the key that names the world `to`, as
    /// [`moved_key`] says.
    /// Gives the ids of these panes.
    pub(crate) fn move_world(&mut self, from: WorldId, to: WorldId) -> Vec<PaneId> {
        let mut moved = Vec::new();
        for (index, pane) in self.panes.iter_mut().enumerate() {
            let Some(pane) = pane.as_mut() else {
                continue;
            };
            if let Some(key) = moved_key(&pane.key, from, to) {
                self.ids.remove(&pane.key);
                self.ids.insert(key.clone(), PaneId::at(index));
                pane.key = key;
                moved.push(PaneId::at(index));
            }
        }
        moved
    }

    /// The key of the pane `id`, or none for a pane that is gone.
    pub(crate) fn key(&self, id: PaneId) -> Option<&PaneKey> {
        self.get(id).map(|pane| &pane.key)
    }

    /// The id of the pane of `key`, or none for a pane that does not exist yet.
    pub(crate) fn id(&self, key: &PaneKey) -> Option<PaneId> {
        self.ids.get(key).copied()
    }

    /// The id of the pane of `key`, which this makes if it does not exist yet.
    pub(crate) fn make(&mut self, key: &PaneKey) -> PaneId {
        if let Some(id) = self.id(key) {
            return id;
        }
        let id = PaneId::at(self.panes.len());
        self.panes.push(Some(Pane::new(key.clone())));
        self.ids.insert(key.clone(), id);
        id
    }

    /// Notes that the rules give the lines of `world` other styles. Gives the id of each pane that
    /// can hold such a line.
    pub(crate) fn restyle(&mut self, world: WorldId) -> Vec<PaneId> {
        let owner = Owner::World(world);
        let mut restyled = Vec::new();
        for (index, pane) in self.panes.iter_mut().enumerate() {
            let pane = pane.as_mut();
            if let Some(pane) =
                pane.filter(|pane| pane.key.owner == owner || pane.key.owner.is_shared())
            {
                pane.styles += 1;
                restyled.push(PaneId::at(index));
            }
        }
        restyled
    }

    /// The world whose game sent the line `number` of the pane `id`.
    pub(crate) fn game(&self, id: PaneId, number: u64) -> Option<WorldId> {
        self.get(id)?.lines.game(number)
    }

    /// Each pane, with its id, its key, the numbers of its lines and the count of the changes of
    /// their styles.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (PaneId, &PaneKey, Bounds, u64)> {
        self.panes.iter().enumerate().filter_map(|(index, pane)| {
            let pane = pane.as_ref()?;
            let bounds = pane.lines.bounds();
            Some((PaneId::at(index), &pane.key, bounds, pane.styles))
        })
    }

    /// The numbers of the lines of the pane `id`.
    pub(crate) fn bounds(&self, id: PaneId) -> Option<Bounds> {
        self.get(id).map(|pane| pane.lines.bounds())
    }

    /// Adds a line of `owner` at the bottom of the pane `id`. The unfinished line goes if the
    /// kind of the line ends it.
    /// Only a shared pane keeps the owner, as the text `label`: the name of the world of a line,
    /// or `client` for a line of no world. Gives the line as the pane holds it, with no style of a
    /// rule.
    pub(crate) fn push(
        &mut self,
        id: PaneId,
        owner: &Owner,
        label: &str,
        line: &NewLine<'_>,
    ) -> Option<Line> {
        let kind = line.kind;
        let pane = self.get_mut(id)?;
        debug_assert!(
            pane.key.owner.is_shared() || pane.key.owner == *owner,
            "a line of {owner:?} in a pane of {:?}",
            pane.key.owner
        );
        if kind.ends_unfinished() {
            pane.unfinished = None;
        }
        let owner = pane.key.owner.is_shared().then_some(label);
        let text = match kind {
            // The server gives the picture only for the URL as the event names it.
            LineKind::Image { .. } => without_controls(line.text),
            _ => clean_styled(line.text),
        };
        let divider = line.stamp.and_then(|stamp| pane.boundaries.take(stamp));
        let number = pane.lines.push(owner, kind, &text, divider, line.game);
        pane.lines.line(number)
    }

    /// Shows `text` as the unfinished line of the pane `id`. `true` if the pane changed.
    pub(crate) fn set_unfinished(&mut self, id: PaneId, text: &StyledText) -> bool {
        let Some(pane) = self.get_mut(id) else {
            return false;
        };
        let text = Some(clean_styled(text).into_owned());
        let changed = pane.unfinished != text;
        pane.unfinished = text;
        changed
    }

    /// Removes the unfinished line of each pane of `owner`. Gives the ids of the panes that had one.
    pub(crate) fn drop_unfinished(&mut self, owner: &Owner) -> Vec<PaneId> {
        let panes = self.panes.iter_mut().enumerate();
        panes
            .filter_map(|(index, pane)| {
                let pane = pane.as_mut().filter(|pane| pane.key.owner == *owner)?;
                pane.unfinished.take().map(|_| PaneId::at(index))
            })
            .collect()
    }

    /// The page of at most `count` lines directly before the line `before`, or of the newest
    /// lines. The page of the newest lines also holds the unfinished line. A pane that is not
    /// there gives an empty page.
    pub(crate) fn page(&self, id: PaneId, before: Option<u64>, count: u32) -> Page {
        let Some(pane) = self.get(id).filter(|_| count > 0) else {
            return Page::default();
        };
        Page {
            lines: pane.lines.before(before.unwrap_or(u64::MAX), count),
            unfinished: pane.unfinished.clone().filter(|_| before.is_none()),
        }
    }

    /// Clears each pane whose key `wanted` takes: its lines and its unfinished line go, and the
    /// numbers of its lines go on. Gives the ids of the panes that were not empty.
    pub(crate) fn clear_where(&mut self, wanted: impl Fn(&PaneKey) -> bool) -> Vec<PaneId> {
        self.empty_where(wanted, LineStore::clear)
    }

    /// Like [`Self::clear_where`], but each notice of the client stays, with a new number.
    pub(crate) fn clear_events_where(&mut self, wanted: impl Fn(&PaneKey) -> bool) -> Vec<PaneId> {
        self.empty_where(wanted, LineStore::clear_events)
    }

    fn empty_where(
        &mut self,
        wanted: impl Fn(&PaneKey) -> bool,
        empty: impl Fn(&mut LineStore),
    ) -> Vec<PaneId> {
        let mut cleared = Vec::new();
        for (index, pane) in self.panes.iter_mut().enumerate() {
            let Some(pane) = pane else {
                continue;
            };
            let is_empty = pane.lines.bounds().newest.is_none() && pane.unfinished.is_none();
            if !is_empty && wanted(&pane.key) {
                empty(&mut pane.lines);
                pane.boundaries = Boundaries::default();
                pane.unfinished = None;
                cleared.push(PaneId::at(index));
            }
        }
        cleared
    }
}
