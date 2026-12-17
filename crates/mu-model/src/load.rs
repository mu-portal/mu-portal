//! The load of the journal: its replay, from a Reset to the live point.

use crate::edge::{EditKind, LoadInfo};

/// The load that runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Load {
    /// The number of the oldest event of the replay.
    first: u64,
    /// The number of the last event of the replay, which ends the load.
    last: u64,
    /// The number of the last event that the core read since the Reset, or 0 for none. The numbers
    /// of the events start at 1.
    read: u64,
    /// The edit of the layout that the Reset ended, to say at the live point.
    pub(crate) ended: Option<EditKind>,
}

impl Load {
    /// The load of a journal with the events `first` to `last`, with no event read and no
    /// ended edit. A journal with no event has the first number 0, and gives none.
    pub(crate) const fn new(first: u64, last: u64) -> Option<Self> {
        if first == 0 || last < first {
            return None;
        }
        Some(Self {
            first,
            last,
            read: 0,
            ended: None,
        })
    }

    /// Takes the event `seq`.
    pub(crate) const fn read(&mut self, seq: u64) {
        self.read = seq;
    }

    /// Takes the last number `last` of the stream that resumed.
    pub(crate) const fn resume(&mut self, last: u64) {
        self.last = last;
    }

    /// Whether the core read the last event of the replay, or an event after it.
    pub(crate) const fn is_done(&self) -> bool {
        self.read >= self.last
    }

    /// The count of the events that the core read, and of all events of the replay. Both count the
    /// numbers from the first one.
    pub(crate) fn info(&self) -> LoadInfo {
        let count = |seq: u64| seq.saturating_add(1).saturating_sub(self.first);
        let all = count(self.last);
        LoadInfo {
            read: count(self.read).min(all),
            all,
        }
    }
}
