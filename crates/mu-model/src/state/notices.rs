//! The notices of the client: the kept notices, what the statusline and the alert bar show, and
//! the memory of the streams with no output. It knows neither the clock nor the focus, so a method
//! that needs one takes it as an argument. The state finds the panes of a notice and adds its
//! line.

use std::collections::{HashMap, HashSet, VecDeque};

use crate::edge::{Level, Owner, PaneKey};

/// How long an info notice shows in the statusline, in milliseconds.
const STATUS_NOTICE_MS: i64 = 5_000;

/// How long a warning shows in the alert bar, in milliseconds. An error shows until a dismiss.
const ALERT_WARNING_MS: i64 = 10_000;

/// The most pairs of a stream and a world that the client remembers for the hint of a stream
/// with no output.
pub const NO_OUTPUT_MAX: usize = 256;

/// A notice that shows in one place for a time. It knows nothing of the place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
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
    pub const fn level(&self) -> Level {
        self.level
    }

    /// The full text of the notice, with no leader. A draw function cuts it.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether the time of the notice did not end at the clock time `now`.
    fn lasts_at(&self, now: i64) -> bool {
        self.lasts.is_none_or(|lasts| now - self.since < lasts)
    }

    /// Whether the notice shows at `now` with the world `focused` in focus.
    fn shows(&self, focused: Option<&str>, now: i64) -> bool {
        self.lasts_at(now) && (self.owner == Owner::Client || self.owner.world() == focused)
    }
}

/// A notice of the client, which a reset of the panes keeps.
#[derive(Clone, Debug)]
pub struct Kept {
    level: Level,
    text: String,
    owner: Owner,
    /// The panes that hold the line.
    panes: HashSet<PaneKey>,
}

impl Kept {
    /// The level of the notice.
    pub const fn level(&self) -> Level {
        self.level
    }

    /// The text of the notice, with no leader. A replay draws it with the theme of that time.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The world that the notice belongs to, or `Client` for none.
    pub const fn owner(&self) -> &Owner {
        &self.owner
    }

    /// Whether the pane of `key` holds the line of the notice.
    pub fn is_in(&self, key: &PaneKey) -> bool {
        self.panes.contains(key)
    }
}

/// The notices that show now, and the ones that come back after a reset of the panes.
#[derive(Debug, Default)]
pub struct Notices {
    /// The notices that a reset of the panes keeps, oldest first.
    kept: Vec<Kept>,
    /// The newest info notice, which the segment `notice` of the statusline shows.
    status: Option<Shown>,
    /// The newest warning or error of each world, and of no world.
    alerts: HashMap<Owner, Shown>,
    /// The newest pairs of a stream and a world that got the hint of a stream with no output,
    /// at most [`NO_OUTPUT_MAX`], oldest first.
    no_output: VecDeque<(String, String)>,
}

impl Notices {
    /// Shows the new notice `text` of `level` in its place from the time `now`: an info notice
    /// in the statusline, and a warning or an error in the alert slot of `owner`. A newer info
    /// notice replaces the one of the statusline. A newer warning or error replaces only the one
    /// of its owner.
    pub fn place(&mut self, owner: &Owner, level: Level, text: &str, now: i64) {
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
            self.alerts.insert(owner.clone(), shown);
        }
    }

    /// Keeps the notice `text` of `level`, whose line `panes` hold, for [`Self::replay`].
    pub fn keep(&mut self, owner: Owner, level: Level, text: &str, panes: HashSet<PaneKey>) {
        self.kept.push(Kept {
            level,
            text: text.to_owned(),
            owner,
            panes,
        });
    }

    /// The kept notices, oldest first.
    pub fn kept(&self) -> &[Kept] {
        &self.kept
    }

    /// Gives each kept notice to `route`, which adds its line to each pane that shows it and
    /// does not hold it yet, and which gives the keys of the panes that show it. Each of them
    /// then holds the line.
    pub fn replay(&mut self, mut route: impl FnMut(&Kept) -> Vec<PaneKey>) {
        for kept in &mut self.kept {
            let keys = route(kept);
            kept.panes.extend(keys);
        }
    }

    /// Notes that the panes of each world and the panes of all worlds lost their lines. The
    /// panes of no world keep theirs.
    pub fn clear_worlds(&mut self) {
        for kept in &mut self.kept {
            kept.panes.retain(|key| key.owner == Owner::Client);
        }
    }

    /// Makes each kept notice of no world a notice of `world`.
    pub fn give_to(&mut self, world: &str) {
        for kept in &mut self.kept {
            if kept.owner == Owner::Client {
                kept.owner = Owner::World(world.to_owned());
            }
        }
    }

    /// The info notice that the statusline shows at `now` with the world `focused` in focus.
    pub fn status(&self, focused: Option<&str>, now: i64) -> Option<&Shown> {
        self.status
            .as_ref()
            .filter(|shown| shown.shows(focused, now))
    }

    /// The warning or the error that the alert bar shows at `now`: the newer of the notice of
    /// the world `focused` and the notice of no world, of the ones whose time did not end. Of two
    /// notices of the same time, the notice of the world shows.
    pub fn alert(&self, focused: Option<&str>, now: i64) -> Option<&Shown> {
        [Owner::of(focused), Owner::Client]
            .iter()
            .filter_map(|owner| self.alerts.get(owner))
            .filter(|shown| shown.shows(focused, now))
            .max_by_key(|shown| (shown.since, shown.owner != Owner::Client))
    }

    /// Removes the notice that [`Self::alert`] gives, if it gives one. An older notice that it
    /// hid then shows, if its time did not end. An alert of a world without the focus stays until
    /// that world has the focus again.
    pub fn dismiss(&mut self, focused: Option<&str>, now: i64) {
        if let Some(owner) = self.alert(focused, now).map(|shown| shown.owner.clone()) {
            self.alerts.remove(&owner);
        }
    }

    /// The time of the next end of a notice after `now`, also of a notice of a world without the
    /// focus.
    pub fn next_end(&self, now: i64) -> Option<i64> {
        self.status
            .iter()
            .chain(self.alerts.values())
            .filter_map(|shown| Some(shown.since.saturating_add(shown.lasts?)))
            .filter(|end| *end > now)
            .min()
    }

    /// Whether a notice goes at a time after `now`. A notice of a world without the focus
    /// counts too.
    pub fn ends_later(&self, now: i64) -> bool {
        self.status
            .iter()
            .chain(self.alerts.values())
            .any(|shown| shown.lasts.is_some() && shown.lasts_at(now))
    }

    /// Whether the stream `stream` of `world` gets the hint of a stream with no output: true the
    /// first time, and again after [`NO_OUTPUT_MAX`] newer pairs pushed the pair out. A game
    /// can make a new stream name for each line, so the memory of the pairs has a limit.
    pub fn first_no_output(&mut self, stream: &str, world: &str) -> bool {
        let pair = (stream.to_owned(), world.to_owned());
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
    pub fn forget_no_output(&mut self) {
        self.no_output.clear();
    }
}
