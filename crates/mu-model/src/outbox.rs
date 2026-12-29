//! The changes that the listener did not get yet, with their numbers, and the effects that the
//! driver did not perform yet.

use std::collections::{BTreeSet, VecDeque};

use crate::edge::{Change, Changed, Line, NewLines, PaneId, StatePart};
use crate::input::Effect;

/// The changes and the effects of the state. A step marks the parts that it touches and adds its
/// lines, and [`Self::flush`] or [`Self::gather`] ends it.
#[derive(Debug, Default)]
pub(crate) struct Outbox {
    /// The number of the last change.
    revision: u64,
    /// The changes that the listener did not take, oldest first.
    changes: VecDeque<Change>,
    /// Whether a snapshot holds the number of the last change, so that it gets no more lines.
    closed: bool,
    effects: VecDeque<Effect>,
    /// The parts that this step touched.
    parts: BTreeSet<StatePart>,
    /// The panes that this step made. At the end of a load, also each part of its change.
    made: BTreeSet<StatePart>,
    /// The lines of this step, each with the oldest line of its pane after it.
    lines: Vec<(PaneId, u64, Line)>,
    /// The parts that the events of a load touched, until the load ends.
    gathered: BTreeSet<StatePart>,
}

impl Outbox {
    /// Adds `effect` for the driver.
    pub(crate) fn effect(&mut self, effect: Effect) {
        self.effects.push_back(effect);
    }

    /// Adds each effect of `effects` for the driver.
    pub(crate) fn effects(&mut self, effects: impl IntoIterator<Item = Effect>) {
        self.effects.extend(effects);
    }

    /// Takes out the effects, in their order.
    pub(crate) fn take_effects(&mut self) -> Vec<Effect> {
        self.effects.drain(..).collect()
    }

    /// Takes out the oldest change.
    pub(crate) fn take_change(&mut self) -> Option<Change> {
        self.changes.pop_front()
    }

    /// Forgets each change and each mark before the first snapshot. The effects stay.
    pub(crate) fn forget_changes(&mut self) {
        *self = Self {
            effects: std::mem::take(&mut self.effects),
            ..Self::default()
        };
    }

    /// The number of the last change, for a snapshot. That change then gets no more lines.
    pub(crate) const fn close(&mut self) -> u64 {
        self.closed = true;
        self.revision
    }

    /// Marks `part` as touched by this step.
    pub(crate) fn mark(&mut self, part: StatePart) {
        self.parts.insert(part);
    }

    /// Whether this step marked `part`.
    pub(crate) fn is_marked(&self, part: StatePart) -> bool {
        self.parts.contains(&part)
    }

    /// Notes that this step made `pane`.
    pub(crate) fn made(&mut self, pane: PaneId) {
        self.made.insert(StatePart::Pane(pane));
    }

    /// Adds `line`, a new line of `pane`. `oldest` is the oldest line of the pane after it.
    pub(crate) fn line(&mut self, pane: PaneId, oldest: u64, line: Line) {
        self.lines.push((pane, oldest, line));
    }

    /// The lines of this step, each with its pane, to lay styles over them.
    pub(crate) fn lines_mut(&mut self) -> impl Iterator<Item = (PaneId, &mut Line)> {
        self.lines.iter_mut().map(|(pane, _, line)| (*pane, line))
    }

    /// Whether this step touched a part that is no pane.
    pub(crate) fn has_parts(&self) -> bool {
        // A pane is the last part in the order of the parts.
        let first = self.parts.first();
        first.is_some_and(|part| !matches!(part, StatePart::Pane(_)))
    }

    /// Ends the step: one change with the parts that `differs` takes and with the panes that the
    /// step made, and then the lines. The marks of a pane count always. New lines can end the
    /// unfinished line of their pane. So a marked pane that also got lines has a change of its own
    /// after them, and a client then reads the pane as it is.
    ///
    /// A client does not know the lines before a new line of a pane that the load touched. So the
    /// first change names that pane too.
    pub(crate) fn flush(&mut self, differs: &dyn Fn(StatePart) -> bool) {
        self.keep_changed(differs);
        let lines = std::mem::take(&mut self.lines);
        let got: BTreeSet<_> = lines
            .iter()
            .map(|(pane, _, _)| StatePart::Pane(*pane))
            .collect();
        let (after, mut parts): (BTreeSet<_>, BTreeSet<_>) = std::mem::take(&mut self.parts)
            .into_iter()
            .partition(|part| got.contains(part));
        parts.append(&mut self.made);
        parts.extend(got.intersection(&self.gathered));
        self.name(parts);
        for (pane, oldest, line) in lines {
            self.add_line(pane, oldest, line);
        }
        self.name(after);
    }

    /// Ends a step of a load: its parts and its panes wait for the end of the load.
    pub(crate) fn gather(&mut self) {
        self.gather_panes();
        self.gathered.append(&mut self.parts);
    }

    /// Lets each pane that an event of the journal touched wait for the end of the load. The change
    /// of the end names the pane, and no change holds the lines of the event.
    pub(crate) fn gather_panes(&mut self) {
        let marked = self
            .parts
            .extract_if(.., |part| matches!(part, StatePart::Pane(_)));
        self.gathered.extend(marked);
        self.gathered.append(&mut self.made);
        let panes = self.lines.drain(..).map(|(pane, _, _)| pane);
        self.gathered.extend(panes.map(StatePart::Pane));
    }

    /// Adds the marked parts that `differs` takes to the ones that wait for the end of the load.
    pub(crate) fn gather_changed(&mut self, differs: &dyn Fn(StatePart) -> bool) {
        self.keep_changed(differs);
        self.gather();
    }

    /// Ends the step that ended a load: one change with each part that the load touched, and with the
    /// parts of this step that `differs` takes. The lines that do not come from the journal follow
    /// it, such as the notice of an edit that the load ended. No prompt comes after them, so no pane
    /// needs a second change.
    pub(crate) fn flush_load(&mut self, differs: &dyn Fn(StatePart) -> bool) {
        self.keep_changed(differs);
        self.made.append(&mut self.parts);
        self.made.append(&mut self.gathered);
        self.flush(differs);
    }

    /// Forgets the marks of the parts that `differs` does not take. The marks of a pane stay.
    fn keep_changed(&mut self, differs: &dyn Fn(StatePart) -> bool) {
        self.parts
            .retain(|part| matches!(part, StatePart::Pane(_)) || differs(*part));
    }

    /// Adds a change with `parts`, unless it is empty.
    fn name(&mut self, parts: BTreeSet<StatePart>) {
        if !parts.is_empty() {
            self.push(Changed::Parts(parts.into_iter().collect()));
        }
    }

    /// Adds `line` to the last change if that change holds lines of `pane`, and if neither the
    /// listener nor a snapshot has it. Otherwise it makes a new change.
    fn add_line(&mut self, pane: PaneId, oldest: u64, line: Line) {
        let last = self.changes.back_mut().filter(|_| !self.closed);
        if let Some(Change {
            what: Changed::Lines(new),
            ..
        }) = last
            && new.pane == pane
        {
            new.oldest = oldest;
            new.ends_unfinished |= line.kind.ends_unfinished();
            new.lines.push(line);
            return;
        }
        self.push(Changed::Lines(NewLines {
            pane,
            oldest,
            ends_unfinished: line.kind.ends_unfinished(),
            lines: vec![line],
        }));
    }

    fn push(&mut self, what: Changed) {
        self.revision += 1;
        self.closed = false;
        self.changes.push_back(Change {
            revision: self.revision,
            what,
        });
    }
}
