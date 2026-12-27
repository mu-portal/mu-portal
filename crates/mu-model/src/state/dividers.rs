//! The boundaries between two adjacent lines of a pane: a new date, and a connection that was lost
//! between them.
//!
//! [`Links`] follows the connection of each world from its events, and gives each event a
//! [`Stamp`]. [`Boundaries`] compares the stamp of a line with the lines that its pane got before.

use std::collections::HashMap;
use std::sync::Arc;

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use mu_proto::{Event, EventKind};

use crate::edge::{Divider, NewDay, Reconnect};

/// The shortest time away that gives a reconnect, in milliseconds.
const AWAY_MIN_MS: i64 = 5 * 60 * 1000;

/// The longest time from the first text of the game to the connect in the journal, in milliseconds.
/// The server waits up to 10 seconds with the login, and its write can take 10 seconds more.
const LOGIN_MAX_MS: i64 = 20 * 1000;

/// A time and its date in the time zone of the client.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Moment {
    ms: i64,
    date: Date,
}

/// What the line of an event needs to find its boundary.
#[derive(Clone, Debug)]
pub(crate) struct Stamp {
    at: Moment,
    world: Arc<str>,
    /// The time that the world was away in all, up to the event.
    away_ms: i64,
    /// The last connect of the world.
    connected: Option<Moment>,
}

/// The connection of a world, as its events say.
#[derive(Clone, Copy, Debug, Default)]
enum Link {
    /// No event said yet whether the world is connected.
    #[default]
    Unknown,
    /// The world is connected. Its last event of a connected world has the time `last`.
    Up { last: i64, silence: Option<Silence> },
    /// The world lost its connection at the time `since`.
    Down { since: i64 },
}

/// The last time without an event of a connected world that was longer than a login takes.
#[derive(Clone, Copy, Debug)]
struct Silence {
    from: i64,
    to: i64,
}

impl Link {
    /// The link after an event of a connected world at the time `at`.
    fn heard(self, at: i64) -> Self {
        let silence = match self {
            Self::Up { last, .. } if at - last > LOGIN_MAX_MS => {
                Some(Silence { from: last, to: at })
            }
            // After a clock that went back, the times of the silence say nothing.
            Self::Up { last, silence } if at >= last => silence,
            _ => None,
        };
        Self::Up { last: at, silence }
    }

    /// When the world lost the connection that it had before a connect at the time `at`.
    fn lost(self, at: i64) -> Option<i64> {
        match self {
            Self::Unknown => None,
            Self::Down { since } => Some(since),
            // With no event for the loss, the world was there until its last event. The journal
            // holds the welcome text of the game before the connect, so that text is no such event.
            Self::Up { last, silence } => Some(
                silence
                    .filter(|silence| (0..=LOGIN_MAX_MS).contains(&(at - silence.to)))
                    .map_or(last, |silence| silence.from),
            ),
        }
    }
}

#[derive(Debug, Default)]
struct World {
    link: Link,
    away_ms: i64,
    connected: Option<Moment>,
}

impl World {
    /// Follows an event of `kind` at the time `at`.
    fn follow(&mut self, kind: Option<EventKind>, at: Moment) {
        match kind {
            Some(EventKind::EVENT_KIND_CONNECTED) => {
                if let Some(lost) = self.link.lost(at.ms) {
                    // A clock can go back, and the sum must not.
                    self.away_ms += (at.ms - lost).max(0);
                }
                self.connected = Some(at);
                self.link = Link::Up {
                    last: at.ms,
                    silence: None,
                };
            }
            Some(EventKind::EVENT_KIND_DISCONNECTED) => {
                // Any other disconnect is a failed attempt to connect.
                if matches!(self.link, Link::Up { .. }) {
                    self.link = Link::Down { since: at.ms };
                }
            }
            // The server records these only with a connection, also before the connect event.
            Some(
                EventKind::EVENT_KIND_LINE
                | EventKind::EVENT_KIND_PROMPT
                | EventKind::EVENT_KIND_MESSAGE
                | EventKind::EVENT_KIND_INPUT
                | EventKind::EVENT_KIND_LOGIN,
            ) if !matches!(self.link, Link::Down { .. }) => {
                self.link = self.link.heard(at.ms);
            }
            _ => {}
        }
    }
}

/// The connection of each world, and the time zone of the dates.
#[derive(Debug)]
pub(crate) struct Links {
    zone: TimeZone,
    worlds: HashMap<Arc<str>, World>,
}

impl Links {
    pub(crate) fn new(zone: TimeZone) -> Self {
        Self {
            zone,
            worlds: HashMap::new(),
        }
    }

    /// Forgets each world, before the journal gives its events again.
    pub(crate) fn clear(&mut self) {
        self.worlds.clear();
    }

    /// Follows `event`, and gives the stamp of its lines. An event whose time no calendar holds
    /// changes nothing and gives none.
    pub(crate) fn stamp(&mut self, event: &Event) -> Option<Stamp> {
        let time = Timestamp::from_millisecond(event.time_ms).ok()?;
        let at = Moment {
            ms: event.time_ms,
            date: self.zone.to_datetime(time).date(),
        };
        let name = match self.worlds.get_key_value(event.world.as_str()) {
            Some((name, _)) => Arc::clone(name),
            None => event.world.as_str().into(),
        };
        let world = self.worlds.entry(Arc::clone(&name)).or_default();
        world.follow(event.kind.as_known(), at);
        Some(Stamp {
            at,
            world: name,
            away_ms: world.away_ms,
            connected: world.connected,
        })
    }
}

/// What a pane keeps of its lines to find the next boundary.
#[derive(Debug, Default)]
pub(crate) struct Boundaries {
    /// The date of the last line.
    date: Option<Date>,
    /// For each world, the time that it was away in all, up to its last line.
    away_ms: HashMap<Arc<str>, i64>,
}

impl Boundaries {
    /// Takes the next line of the pane, and gives the boundary directly above it.
    pub(crate) fn take(&mut self, stamp: &Stamp) -> Option<Divider> {
        let date = stamp.at.date;
        let day = self
            .date
            .replace(date)
            .filter(|last| *last != date)
            .map(|last| NewDay {
                time_ms: stamp.at.ms,
                other_year: last.year() != date.year(),
            });
        let before = match self.away_ms.get_mut(&stamp.world) {
            Some(away_ms) => Some(std::mem::replace(away_ms, stamp.away_ms)),
            None => self.away_ms.insert(Arc::clone(&stamp.world), stamp.away_ms),
        };
        let reconnect = before
            .map(|before| stamp.away_ms - before)
            .filter(|away_ms| *away_ms >= AWAY_MIN_MS)
            .zip(stamp.connected)
            .map(|(away_ms, connected)| Reconnect {
                connected_ms: connected.ms,
                other_day: connected.date != date,
                away_ms,
            });
        (day.is_some() || reconnect.is_some()).then_some(Divider { day, reconnect })
    }
}
