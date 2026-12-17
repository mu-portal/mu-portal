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
    /// The lines of this step, each with the oldest line of its pane after it.
    lines: Vec<(PaneId, u64, Line)>,
    /// The panes that this step cleared. A client reads them again, so their lines give no change
    /// of their own.
    cleared: BTreeSet<PaneId>,
    /// The parts that the events of a load touched, until the load ends.
    gathered: BTreeSet<StatePart>,
}

impl Outbox {
    /// Adds `effect` for the driver.
    pub(crate) fn effect(&mut self, effect: Effect) {
        self.effects.push_back(effect);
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

    /// Marks `pane` as cleared by this step.
    pub(crate) fn clear(&mut self, pane: PaneId) {
        self.mark(StatePart::Pane(pane));
        self.lines.retain(|(of, _, _)| *of != pane);
        self.cleared.insert(pane);
    }

    /// Adds `line`, a new line of `pane`. `oldest` is the oldest line of the pane after it.
    pub(crate) fn line(&mut self, pane: PaneId, oldest: u64, line: Line) {
        if !self.cleared.contains(&pane) {
            self.lines.push((pane, oldest, line));
        }
    }

    /// Whether this step touched a part that is no pane.
    pub(crate) fn has_parts(&self) -> bool {
        // A pane is the last part in the order of the parts.
        let first = self.parts.first();
        first.is_some_and(|part| !matches!(part, StatePart::Pane(_)))
    }

    /// Ends the step: one change with the parts that `differs` takes, and then the lines. The marks
    /// of a pane count always. A client does not know the lines before a new line of a pane that
    /// the load touched, so the change names that pane, and the client reads it.
    pub(crate) fn flush(&mut self, differs: &dyn Fn(StatePart) -> bool) {
        self.keep_changed(differs);
        self.cleared.clear();
        let gathered = &self.gathered;
        let (unknown, lines): (Vec<_>, Vec<_>) = std::mem::take(&mut self.lines)
            .into_iter()
            .partition(|(pane, _, _)| gathered.contains(&StatePart::Pane(*pane)));
        let unknown = unknown.into_iter().map(|(pane, _, _)| pane);
        self.parts.extend(unknown.map(StatePart::Pane));
        let parts = std::mem::take(&mut self.parts);
        self.name(parts);
        for (pane, oldest, line) in lines {
            self.add_line(pane, oldest, line);
        }
    }

    /// Ends a step of a load: its parts and its panes wait for the end of the load.
    pub(crate) fn gather(&mut self) {
        self.gathered.append(&mut self.parts);
        self.cleared.clear();
        let panes = self.lines.drain(..).map(|(pane, _, _)| pane);
        self.gathered.extend(panes.map(StatePart::Pane));
    }

    /// Adds the marked parts that `differs` takes to the ones that wait for the end of the load.
    pub(crate) fn gather_changed(&mut self, differs: &dyn Fn(StatePart) -> bool) {
        self.keep_changed(differs);
        self.gather();
    }

    /// Ends the step that ended a load: one change with each part that the load touched, and with the
    /// parts of this step that `differs` takes.
    pub(crate) fn flush_load(&mut self, differs: &dyn Fn(StatePart) -> bool) {
        self.gather_changed(differs);
        let parts = std::mem::take(&mut self.gathered);
        self.name(parts);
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
            new.lines.push(line);
            return;
        }
        self.push(Changed::Lines(NewLines {
            pane,
            oldest,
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
