//! The notices of the client: the kept notices, what the statusline and the alert bar show, and
//! the memory of the streams with no output. It knows neither the clock nor the focus, so a method
//! that needs one takes it as an argument. The state finds the panes of a notice and adds its
//! line.

use crate::state::renames::swapped;
use mu_config::layout::BlockName;
use std::collections::{HashMap, HashSet, VecDeque};

use crate::WorldId;
use crate::edge::{AlertId, Level, Owner, PaneKey};
use crate::key::moved_key;
use crate::state::lines::CAPACITY;

/// How long an info notice shows in the statusline, in milliseconds.
const STATUS_NOTICE_MS: i64 = 5_000;

/// How long a warning shows in the alert bar, in milliseconds. An error shows until a dismiss.
const ALERT_WARNING_MS: i64 = 10_000;

/// The most pairs of a stream and a world that the client remembers for the hint of a stream
/// with no output.
pub const NO_OUTPUT_MAX: usize = 256;

/// A notice that shows in one place for a time. It knows nothing of the place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Shown {
    level: Level,
    text: String,
    /// The world of the notice, or `Client` for none. The notice shows while that world has
    /// the focus. A notice of no world shows with each focus.
    owner: Owner,
    /// The time of the clock when the notice came, in milliseconds.
    since: i64,
    /// How long the notice shows, in milliseconds, or none to show until a dismiss.
    lasts: Option<i64>,
}

impl Shown {
    /// The level of the notice.
    pub(crate) const fn level(&self) -> Level {
        self.level
    }

    /// The full text of the notice, with no leader. A draw function cuts it.
    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    /// Whether the time of the notice did not end at the clock time `now`.
    fn lasts_at(&self, now: i64) -> bool {
        self.lasts.is_none_or(|lasts| now - self.since < lasts)
    }

    /// Whether the notice shows at `now` with the world `focused` as the current world.
    fn shows(&self, focused: Option<WorldId>, now: i64) -> bool {
        self.lasts_at(now) && (self.owner == Owner::Client || self.owner.world() == focused)
    }
}

/// A warning or an error with its id.
#[derive(Debug)]
pub(crate) struct Alert {
    id: AlertId,
    shown: Shown,
}

impl Alert {
    /// The id, which no other alert has.
    pub(crate) const fn id(&self) -> AlertId {
        self.id
    }

    /// The notice.
    pub(crate) const fn shown(&self) -> &Shown {
        &self.shown
    }
}

/// A notice of the client, which a reset of the panes keeps.
#[derive(Clone, Debug)]
pub(crate) struct Kept {
    level: Level,
    text: String,
    owner: Owner,
    /// Which outputs take the line.
    outputs: Outputs,
    /// The panes that hold the line.
    panes: HashSet<PaneKey>,
}

/// Which outputs take the line of a notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Outputs {
    /// Each output that shows the stream `notices`.
    Showing,
    /// Each output that shows the stream `notices` by its name, for the line of a notification.
    Naming,
}

impl Kept {
    /// The level of the notice.
    pub(crate) const fn level(&self) -> Level {
        self.level
    }

    /// The text of the notice, with no leader.
    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    /// The world that the notice belongs to, or `Client` for none.
    pub(crate) const fn owner(&self) -> &Owner {
        &self.owner
    }

    /// Which outputs take the line of the notice.
    pub(crate) const fn outputs(&self) -> Outputs {
        self.outputs
    }

    /// Whether the pane of `key` holds the line of the notice.
    pub(crate) fn is_in(&self, key: &PaneKey) -> bool {
        self.panes.contains(key)
    }
}

/// The notices that show now, and the ones that come back after a reset of the panes.
#[derive(Debug)]
pub(crate) struct Notices {
    /// The notices that a reset of the panes keeps, oldest first.
    kept: Vec<Kept>,
    /// The newest info notice, which the segment `notice` of the statusline shows.
    status: Option<Shown>,
    /// The newest warning or error of each world, and of no world.
    alerts: HashMap<Owner, Alert>,
    /// The id of the last alert, so each alert has an id of its own.
    last_alert: AlertId,
    /// The newest pairs of a stream and a world that got the hint of a stream with no output,
    /// at most [`NO_OUTPUT_MAX`], oldest first.
    no_output: VecDeque<(String, WorldId)>,
}

impl Default for Notices {
    fn default() -> Self {
        Self {
            kept: Vec::new(),
            status: None,
            alerts: HashMap::new(),
            last_alert: AlertId::NONE,
            no_output: VecDeque::new(),
        }
    }
}

impl Notices {
    /// Shows the new notice `text` of `level` in its place from the time `now`: an info notice
    /// in the statusline, and a warning or an error in the alert slot of `owner`. A newer info
    /// notice replaces the one of the statusline. A newer warning or error replaces only the one
    /// of its owner.
    pub(crate) fn place(&mut self, owner: &Owner, level: Level, text: &str, now: i64) {
        let lasts = match level {
            Level::Info => Some(STATUS_NOTICE_MS),
            Level::Warning => Some(ALERT_WARNING_MS),
            Level::Error => None,
        };
        let shown = Shown {
            level,
            text: text.to_owned(),
            owner: owner.clone(),
            since: now,
            lasts,
        };
        if level == Level::Info {
            self.status = Some(shown);
        } else {
            let id = self.last_alert.next();
            self.last_alert = id;
            self.alerts.insert(owner.clone(), Alert { id, shown });
        }
    }

    /// Keeps the notice `text` of `level`, whose line `panes` hold, for [`Self::replay`].
    pub(crate) fn keep(&mut self, owner: Owner, level: Level, text: &str, panes: HashSet<PaneKey>) {
        self.kept.push(Kept {
            level,
            text: text.to_owned(),
            owner,
            outputs: Outputs::Showing,
            panes,
        });
    }

    /// Keeps the info line `text` of a notification of `world`, which `panes` hold, for
    /// [`Self::replay`]. A game can give any number of them, so only the newest [`CAPACITY`] of a
    /// world stay. A pane holds no more lines.
    pub(crate) fn keep_notification(
        &mut self,
        world: WorldId,
        text: &str,
        panes: HashSet<PaneKey>,
    ) {
        let owner = Owner::World(world);
        let is_old = |kept: &Kept| kept.outputs == Outputs::Naming && kept.owner == owner;
        if self.kept.iter().filter(|kept| is_old(kept)).count() >= CAPACITY
            && let Some(oldest) = self.kept.iter().position(is_old)
        {
            self.kept.remove(oldest);
        }
        self.kept.push(Kept {
            level: Level::Info,
            text: text.to_owned(),
            owner,
            outputs: Outputs::Naming,
            panes,
        });
    }

    /// Exchanges the names `old` and `new` in the keys of `owner` that hold a kept notice.
    pub(crate) fn swap(&mut self, owner: &Owner, old: &BlockName, new: &BlockName) {
        for kept in &mut self.kept {
            kept.panes = std::mem::take(&mut kept.panes)
                .into_iter()
                .map(|mut key| {
                    if key.owner == *owner
                        && let Some(block) = swapped(&key.block, old, new)
                    {
                        key.block = block.clone();
                    }
                    key
                })
                .collect();
        }
    }

    /// The kept notices, oldest first.
    pub(crate) fn kept(&self) -> &[Kept] {
        &self.kept
    }

    /// Gives each kept notice to `route`, which adds its line to each pane that shows it and
    /// does not hold it yet, and which gives the keys of the panes that show it. Each of them
    /// then holds the line.
    pub(crate) fn replay(&mut self, mut route: impl FnMut(&Kept) -> Vec<PaneKey>) {
        for kept in &mut self.kept {
            let keys = route(kept);
            kept.panes.extend(keys);
        }
    }

    /// Notes that the panes of each world and the shared panes of a list of worlds lost their
    /// lines. The panes of no world keep theirs.
    pub(crate) fn clear_worlds(&mut self) {
        for kept in &mut self.kept {
            kept.panes.retain(|key| key.owner == Owner::Client);
        }
    }

    /// Makes each kept notice of no world a notice of `world`.
    pub(crate) fn give_to(&mut self, world: WorldId) {
        for kept in &mut self.kept {
            if kept.owner == Owner::Client {
                kept.owner = Owner::World(world);
            }
        }
    }

    /// Gives the world `to` each notice of the world `from`, with the memory of its streams with
    /// no output.
    pub(crate) fn move_world(&mut self, from: WorldId, to: WorldId) {
        let (old, new) = (Owner::World(from), Owner::World(to));
        for kept in &mut self.kept {
            if kept.owner == old {
                kept.owner = new.clone();
            }
            let moved: Vec<PaneKey> = kept
                .panes
                .extract_if(|key| moved_key(key, from, to).is_some())
                .collect();
            let moved = moved.iter().filter_map(|key| moved_key(key, from, to));
            kept.panes.extend(moved);
        }
        if let Some(status) = self.status.as_mut().filter(|shown| shown.owner == old) {
            status.owner = new.clone();
        }
        if let Some(mut alert) = self.alerts.remove(&old) {
            alert.shown.owner = new.clone();
            self.alerts.insert(new, alert);
        }
        for (_, world) in &mut self.no_output {
            if *world == from {
                *world = to;
            }
        }
    }

    /// The info notice that the statusline shows at `now` with the world `focused` as the current
    /// world.
    pub(crate) fn status(&self, focused: Option<WorldId>, now: i64) -> Option<&Shown> {
        self.status
            .as_ref()
            .filter(|shown| shown.shows(focused, now))
    }

    /// The warning or the error that the alert bar shows at `now`: the newer of the notice of
    /// the world `focused` and the notice of no world, of the ones whose time did not end. Of two
    /// notices of the same time, the notice of the world shows.
    pub(crate) fn alert(&self, focused: Option<WorldId>, now: i64) -> Option<&Alert> {
        [Owner::of(focused), Owner::Client]
            .iter()
            .filter_map(|owner| self.alerts.get(owner))
            .filter(|alert| alert.shown.shows(focused, now))
            .max_by_key(|alert| (alert.shown.since, alert.shown.owner != Owner::Client))
    }

    /// The id of the last alert.
    pub(crate) const fn last_alert(&self) -> AlertId {
        self.last_alert
    }

    /// Removes the alert `id`, also while another one hides it or while its world is not the
    /// current world. An older notice that it hid then shows, if its time did not end. If the alert
    /// is gone, nothing changes.
    pub(crate) fn dismiss(&mut self, id: AlertId) {
        self.alerts.retain(|_, alert| alert.id != id);
    }

    /// The time of the next end of a notice after `now`, also of a notice of a world without the
    /// focus.
    pub(crate) fn next_end(&self, now: i64) -> Option<i64> {
        self.status
            .iter()
            .chain(self.alerts.values().map(Alert::shown))
            .filter_map(|shown| Some(shown.since.saturating_add(shown.lasts?)))
            .filter(|end| *end > now)
            .min()
    }

    /// Whether the stream `stream` of `world` gets the hint of a stream with no output: true the
    /// first time, and again after [`NO_OUTPUT_MAX`] newer pairs pushed the pair out. A game
    /// can make a new stream name for each line, so the memory of the pairs has a limit.
    pub(crate) fn first_no_output(&mut self, stream: &str, world: WorldId) -> bool {
        let pair = (stream.to_owned(), world);
        if self.no_output.contains(&pair) {
            return false;
        }
        if self.no_output.len() == NO_OUTPUT_MAX {
            self.no_output.pop_front();
        }
        self.no_output.push_back(pair);
        true
    }

    /// Forgets the streams with no output, so each one gets its hint again.
    pub(crate) fn forget_no_output(&mut self) {
        self.no_output.clear();
    }
}
