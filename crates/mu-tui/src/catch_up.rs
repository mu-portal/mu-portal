//! The catch-up: the replay of the journal, from a reset of the client to the live point.

use std::time::Duration;

use crate::config::Ended;

/// The longest wait before the box of a catch-up shows, and the wait between two of its frames.
pub const LOADING_FRAME: Duration = Duration::from_millis(100);

/// The state of the catch-up that runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CatchUp {
    /// The number of the oldest event of the replay.
    first: u64,
    /// The number of the last event of the replay, which ends the catch-up.
    last: u64,
    /// The number of the last event that the client read since the reset, or 0 for none. The
    /// numbers of the events start at 1.
    read: u64,
    /// The edit on the screen that a reset ended, to say at the live point.
    pub(crate) ended: Ended,
    /// Whether this catch-up, or one that it replaced, dropped a paste or typed text. At the
    /// live point, the client then warns and holds a send.
    pub(crate) dropped: bool,
}

impl CatchUp {
    /// The catch-up of a journal with the events `first` to `last`, with no event read, no
    /// ended edit and no dropped text. A journal with no event has the first number 0, and gives none.
    pub(crate) const fn new(first: u64, last: u64) -> Option<Self> {
        if first == 0 || last < first {
            return None;
        }
        Some(Self {
            first,
            last,
            read: 0,
            ended: Ended::Nothing,
            dropped: false,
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

    /// Whether the client read the last event of the replay, or an event after it.
    pub(crate) const fn is_done(&self) -> bool {
        self.read >= self.last
    }

    /// The count of the events that the client read, and of all events of the replay. Both count
    /// the numbers from the first one.
    pub(crate) fn counts(&self) -> (u64, u64) {
        let count = |seq: u64| seq.saturating_add(1).saturating_sub(self.first);
        let all = count(self.last);
        (count(self.read).min(all), all)
    }

    /// The part of the replay that the client read, from 0 to 1.
    #[expect(
        clippy::cast_precision_loss,
        reason = "the bar of a screen shows far fewer steps than the digits that f64 keeps"
    )]
    pub(crate) fn ratio(&self) -> f64 {
        let (read, all) = self.counts();
        if all == 0 {
            return 0.0;
        }
        read as f64 / all as f64
    }
}
