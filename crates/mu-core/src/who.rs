//! The reply of a list of the players of a game: where it starts and ends, and the names in its
//! rows.

use std::sync::Arc;
use std::time::{Duration, SystemTime};

use mu_config::PlayerName;
use tokio::time::Instant;

use crate::player_names::guarded_captures;
use crate::rules::{Guard, MatchGuard, RuleError};
use crate::world::WhoList;

/// The most lines of one reply, the first line included.
pub(crate) const MAX_LINES: u16 = 500;

/// The longest time from the first line of a reply to another line of it, and the longest wait of
/// a command for that first line.
pub(crate) const MAX_TIME: Duration = Duration::from_secs(10);

/// A time of a line: the time of its event, or the moment that the session read it.
pub(crate) trait Clock: Copy {
    /// The time from `earlier` to `self`, or zero when `earlier` is later.
    fn since(self, earlier: Self) -> Duration;
}

impl Clock for SystemTime {
    fn since(self, earlier: Self) -> Duration {
        self.duration_since(earlier).unwrap_or_default()
    }
}

impl Clock for Instant {
    fn since(self, earlier: Self) -> Duration {
        self.saturating_duration_since(earlier)
    }
}

/// What one line is to a reply.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct ListLine {
    /// Whether the line is a part of a reply, its first and last lines included.
    pub inside: bool,
    /// The name of a row.
    pub name: Option<PlayerName>,
    /// Whether the line ends its reply.
    pub ended: bool,
    /// Whether the count of lines ended the reply, not its last line.
    pub cut: bool,
}

/// A command of the list that the session sent, and whose reply it waits for.
#[derive(Debug)]
pub(crate) struct PendingList {
    pub reader: ListReader<Instant>,
    /// The moment of the command.
    pub sent: Instant,
}

impl PendingList {
    /// Whether the wait is over at `now`: the reply did not end in time, or never started.
    pub(crate) fn expired(&self, now: Instant) -> bool {
        now.since(self.reader.first_at().unwrap_or(self.sent)) > MAX_TIME
    }
}

/// Reads the replies of one list, line by line.
#[derive(Debug)]
pub(crate) struct ListReader<T> {
    list: Arc<WhoList>,
    /// The time of the first line of the open reply, and the count of its lines.
    open: Option<(T, u16)>,
}

impl<T: Clock> ListReader<T> {
    pub(crate) fn new(list: Arc<WhoList>) -> Self {
        Self { list, open: None }
    }

    /// Reads the next lines with the patterns of `list`. An open reply stays open.
    pub(crate) fn set_list(&mut self, list: Arc<WhoList>) {
        self.list = list;
    }

    /// The time of the first line of the open reply.
    pub(crate) fn first_at(&self) -> Option<T> {
        self.open.map(|(at, _)| at)
    }

    /// What the line `text` with no colors is, which came at `now`. A reply whose time ran out
    /// ends before the line. `guard` holds the patterns that are off, and lasts until the world
    /// connects again or gets a new list.
    pub(crate) fn read(
        &mut self,
        guard: &mut MatchGuard,
        matches: &mut impl Guard,
        errors: &mut Vec<RuleError>,
        text: &str,
        now: T,
    ) -> ListLine {
        if self
            .first_at()
            .is_some_and(|first| now.since(first) > MAX_TIME)
        {
            self.open = None;
        }
        let Some((first, lines)) = self.open else {
            let inside = guarded_captures(
                guard,
                matches,
                errors,
                "names.who.first",
                self.list.first(),
                text,
            )
            .is_some();
            self.open = inside.then_some((now, 1));
            return ListLine {
                inside,
                ..ListLine::default()
            };
        };
        let lines = lines + 1;
        let last = guarded_captures(
            guard,
            matches,
            errors,
            "names.who.last",
            self.list.last(),
            text,
        )
        .is_some();
        let name = if last {
            None
        } else {
            guarded_captures(
                guard,
                matches,
                errors,
                "names.who.row",
                self.list.row(),
                text,
            )
            .and_then(|captures| PlayerName::new(captures.get(1)?.as_str()))
        };
        let ended = last || lines >= MAX_LINES;
        self.open = (!ended).then_some((first, lines));
        ListLine {
            inside: true,
            name,
            ended,
            cut: ended && !last,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::{UNTIL_CONNECT, Watch};
    use crate::world::{Names, WhoFields};

    fn reader() -> ListReader<SystemTime> {
        let fields = WhoFields {
            command: Some("WHO".to_owned()),
            first: Some("^first$".to_owned()),
            row: Some("^row (\\w+)$".to_owned()),
            last: Some("^last$".to_owned()),
            auto: None,
        };
        let names = Names::new(Vec::new(), &[], &fields).unwrap();
        ListReader::new(Arc::clone(names.who().unwrap()))
    }

    fn read(reader: &mut ListReader<SystemTime>, text: &str, after: Duration) -> ListLine {
        let now = SystemTime::UNIX_EPOCH + after;
        let mut guard = MatchGuard::new("pattern", UNTIL_CONNECT);
        reader.read(&mut guard, &mut Watch, &mut Vec::new(), text, now)
    }

    fn at_once(reader: &mut ListReader<SystemTime>, text: &str) -> ListLine {
        read(reader, text, Duration::ZERO)
    }

    #[test]
    fn a_row_between_the_first_and_the_last_line_gives_its_name() {
        let mut reader = reader();
        let lines = ["row Ann", "first", "row Bob", "other", "last", "row Cid"].map(|text| {
            let line = at_once(&mut reader, text);
            (
                line.inside,
                line.name.map(|name| name.as_str().to_owned()),
                line.ended,
            )
        });
        assert_eq!(
            lines,
            [
                (false, None, false),
                (true, None, false),
                (true, Some("Bob".to_owned()), false),
                (true, None, false),
                (true, None, true),
                (false, None, false),
            ]
        );
    }

    #[test]
    fn a_reply_holds_500_lines() {
        let mut reader = reader();
        at_once(&mut reader, "first");
        for _ in 2..MAX_LINES {
            at_once(&mut reader, "other");
        }
        let line_500 = at_once(&mut reader, "other");
        let line_501 = at_once(&mut reader, "other");
        assert_eq!(
            (line_500.inside, line_500.ended, line_501.inside),
            (true, true, false)
        );
    }

    #[test]
    fn a_line_at_10_seconds_is_in_the_reply() {
        let mut reader = reader();
        at_once(&mut reader, "first");
        assert!(read(&mut reader, "row Bob", MAX_TIME).inside);
    }

    #[test]
    fn a_line_after_10_seconds_is_outside() {
        let mut reader = reader();
        at_once(&mut reader, "first");
        let late = MAX_TIME + Duration::from_millis(1);
        assert!(!read(&mut reader, "row Bob", late).inside);
    }
}
