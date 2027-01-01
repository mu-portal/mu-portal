//! The paced sends: for each world at most one list of texts that go to the server one after the
//! other, with a wait between two of them. It does no I/O and gives no effect, so its methods say
//! what the caller must do.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::time::Duration;

use mu_client::{SendId, WorldId};

use crate::edge::PacedInfo;
use crate::target::Line;

/// The most texts of one paced send.
pub(crate) const TEXTS_MAX: usize = 10_000;

/// The longest wait between two texts of a paced send, in milliseconds.
pub(crate) const WAIT_MAX_MS: u32 = 60_000;

/// One paced send.
#[derive(Debug)]
struct Paced {
    /// The number of this paced send among the paced sends of the core.
    run: u64,
    /// The texts that did not go to the server yet, in their order.
    left: VecDeque<String>,
    /// The count of all the texts.
    total: usize,
    /// The count of the texts that the server took.
    taken: usize,
    /// The send of the text that is with the server.
    at_server: Option<SendId>,
    /// The typed texts for the world that wait for the end of the paced send, in their order.
    kept: Vec<Line>,
    /// The wait after an answer, before the next text goes.
    wait: Duration,
    /// Whether a stop came while a text was with the server. The paced send then ends at the
    /// answer to that text.
    stopped: bool,
}

/// A paced send that ended.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Ended {
    world: WorldId,
    kept: Vec<Line>,
    taken: usize,
    total: usize,
}

impl Ended {
    /// The world of the paced send.
    pub(crate) const fn world(&self) -> WorldId {
        self.world
    }

    /// The world of the paced send, and the typed texts that waited for its end, in their order.
    pub(crate) fn into_kept(self) -> (WorldId, Vec<Line>) {
        (self.world, self.kept)
    }

    /// The text of the notice of a paced send that did not send each of its texts, with `reason`
    /// if it has one.
    pub(crate) fn text(&self, reason: Option<&str>) -> String {
        let counts = format!("the send stopped: {} of {} sent", self.taken, self.total);
        match reason {
            Some(reason) => format!("{counts} ({reason})"),
            None => counts,
        }
    }
}

/// What follows the answer to a send.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Step {
    /// The send is no text of a paced send.
    Typed,
    /// The send is a text of a paced send that ended before this answer.
    Late,
    /// The next text of the paced send of `world` goes now.
    Next {
        /// The world of the paced send.
        world: WorldId,
        /// The text.
        text: String,
    },
    /// The next text of the paced send `run` of `world` goes after the wait `after`.
    Wait {
        /// The world of the paced send.
        world: WorldId,
        /// The number of the paced send.
        run: u64,
        /// The wait.
        after: Duration,
    },
    /// The server took the last text.
    Done(Ended),
    /// The server took the text that was with it at a stop.
    Stopped(Ended),
    /// The server refused the text.
    Refused(Ended),
}

/// What a stop of the paced send of a world does.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Stop {
    /// The world has no paced send.
    None,
    /// A text is with the server, so the paced send ends at its answer.
    AtAnswer,
    /// The paced send ended.
    Now(Ended),
}

/// The paced sends of the core.
#[derive(Debug, Default)]
pub(crate) struct PacedSends {
    /// The count of the paced sends that started.
    runs: u64,
    /// The paced send of each world that has one.
    worlds: BTreeMap<WorldId, Paced>,
    /// The sends of the texts that were with the server when their paced send ended, until the
    /// answer to each one comes.
    late: BTreeSet<SendId>,
}

impl PacedSends {
    /// Whether `world` has a paced send.
    pub(crate) fn runs(&self, world: WorldId) -> bool {
        self.worlds.contains_key(&world)
    }

    /// Starts a paced send of `texts` to `world` with the wait `wait`, and gives its first text,
    /// which goes now. None for no text. The caller makes sure that `world` has no paced send.
    pub(crate) fn start(
        &mut self,
        world: WorldId,
        texts: Vec<String>,
        wait: Duration,
    ) -> Option<String> {
        let total = texts.len();
        let mut left = VecDeque::from(texts);
        let first = left.pop_front()?;
        self.runs += 1;
        let paced = Paced {
            run: self.runs,
            left,
            total,
            taken: 0,
            at_server: None,
            kept: Vec::new(),
            wait,
            stopped: false,
        };
        self.worlds.insert(world, paced);
        Some(first)
    }

    /// Notes that the send `id` is the text of the paced send of `world` that is with the server.
    pub(crate) fn sent(&mut self, world: WorldId, id: SendId) {
        if let Some(paced) = self.worlds.get_mut(&world) {
            paced.at_server = Some(id);
        }
    }

    /// Keeps the typed `texts` for `world` until its paced send ends. The caller makes sure that
    /// `world` has a paced send.
    pub(crate) fn keep(&mut self, world: WorldId, texts: Vec<Line>) {
        if let Some(paced) = self.worlds.get_mut(&world) {
            paced.kept.extend(texts);
        }
    }

    /// The count of the typed texts that wait for the end of the paced send of `world`.
    pub(crate) fn kept(&self, world: WorldId) -> usize {
        self.worlds.get(&world).map_or(0, |paced| paced.kept.len())
    }

    /// The count of the typed texts that wait for the end of a paced send, of all the worlds.
    pub(crate) fn kept_of_all(&self) -> usize {
        self.worlds.values().map(|paced| paced.kept.len()).sum()
    }

    /// The count of the texts of the paced sends that did not go to the server yet, of all the
    /// worlds.
    pub(crate) fn left_of_all(&self) -> usize {
        self.worlds.values().map(|paced| paced.left.len()).sum()
    }

    /// The paced send of `world`, as a snapshot names it.
    pub(crate) fn info(&self, world: WorldId) -> Option<PacedInfo> {
        let paced = self.worlds.get(&world)?;
        let count = |count: usize| u32::try_from(count).unwrap_or(u32::MAX);
        Some(PacedInfo {
            total: count(paced.total),
            current: count((paced.taken + 1).min(paced.total)),
        })
    }

    /// Takes the answer to the send `id`: the server took it if `taken`, else it did not.
    pub(crate) fn answered(&mut self, id: SendId, taken: bool) -> Step {
        if self.late.remove(&id) {
            return Step::Late;
        }
        let found = self
            .worlds
            .iter_mut()
            .find(|(_, paced)| paced.at_server == Some(id));
        let Some((world, paced)) = found else {
            return Step::Typed;
        };
        let world = *world;
        paced.at_server = None;
        if !taken {
            return self.end(world).map_or(Step::Typed, Step::Refused);
        }
        paced.taken += 1;
        if paced.stopped {
            return self.end(world).map_or(Step::Typed, Step::Stopped);
        }
        if paced.wait.is_zero() {
            return match paced.left.pop_front() {
                Some(text) => Step::Next { world, text },
                None => self.end(world).map_or(Step::Typed, Step::Done),
            };
        }
        if paced.left.is_empty() {
            return self.end(world).map_or(Step::Typed, Step::Done);
        }
        Step::Wait {
            run: paced.run,
            after: paced.wait,
            world,
        }
    }

    /// The end of the wait of the paced send `run` of `world`: its next text, which goes now. None
    /// if that paced send ended, also while `world` has a newer one, and after a stop.
    pub(crate) fn wait_ended(&mut self, world: WorldId, run: u64) -> Option<String> {
        let paced = self.worlds.get_mut(&world)?;
        if paced.run != run || paced.at_server.is_some() || paced.stopped {
            return None;
        }
        paced.left.pop_front()
    }

    /// Stops the paced send of `world`: the texts that did not go to the server go away.
    pub(crate) fn stop(&mut self, world: WorldId) -> Stop {
        let Some(paced) = self.worlds.get_mut(&world) else {
            return Stop::None;
        };
        if paced.at_server.is_some() {
            paced.left.clear();
            paced.stopped = true;
            return Stop::AtAnswer;
        }
        self.end(world).map_or(Stop::None, Stop::Now)
    }

    /// Ends the paced send of `world`, if it has one. A text of it that is with the server keeps
    /// its send until the answer comes.
    pub(crate) fn end(&mut self, world: WorldId) -> Option<Ended> {
        let paced = self.worlds.remove(&world)?;
        self.late.extend(paced.at_server);
        Some(Ended {
            world,
            kept: paced.kept,
            taken: paced.taken,
            total: paced.total,
        })
    }

    /// Ends each paced send, in the order of the ids of the worlds.
    pub(crate) fn end_each(&mut self) -> Vec<Ended> {
        let worlds: Vec<WorldId> = self.worlds.keys().copied().collect();
        worlds
            .into_iter()
            .filter_map(|world| self.end(world))
            .collect()
    }

    /// Gives the world `to` the paced send of the world `from`.
    pub(crate) fn move_world(&mut self, from: WorldId, to: WorldId) {
        if let Some(paced) = self.worlds.remove(&from) {
            self.worlds.insert(to, paced);
        }
    }
}
