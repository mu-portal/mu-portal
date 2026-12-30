//! The rules of one connection of a world: when the login goes out, and why the connection
//! ended.

use std::fmt::Debug;
use std::time::Duration;

use tokio::time::Instant;

use crate::command::Origin;

/// When a world sends its login line. Each kind is pure: it gives a deadline from times that
/// the session passes, and holds no timer.
pub trait LoginMoment: Debug + Send + Sync {
    /// The time of the login line, from the time of the connect and the time of the last byte
    /// from the game. `last_byte` is `None` before the first byte.
    fn deadline(&self, connect: Instant, last_byte: Option<Instant>) -> Instant;
}

/// The login goes out at the connect.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Immediate;

impl LoginMoment for Immediate {
    fn deadline(&self, connect: Instant, _last_byte: Option<Instant>) -> Instant {
        connect
    }
}

/// The login goes out after a quiet time with no byte from the game, and at the latest at a cap
/// after the connect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quiet {
    quiet: Duration,
    cap: Duration,
}

impl Quiet {
    /// A login after `quiet` with no byte, and at the latest `cap` after the connect.
    #[must_use]
    pub fn new(quiet: Duration, cap: Duration) -> Self {
        Self { quiet, cap }
    }
}

impl Default for Quiet {
    /// One quiet second, and at the latest 10 seconds after the connect.
    fn default() -> Self {
        Self::new(Duration::from_secs(1), Duration::from_secs(10))
    }
}

impl LoginMoment for Quiet {
    fn deadline(&self, connect: Instant, last_byte: Option<Instant>) -> Instant {
        let last = last_byte.map_or(connect, |last_byte| last_byte.max(connect));
        (last + self.quiet).min(connect + self.cap)
    }
}

/// Why a connection of a world ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// The connect of the transport failed.
    ConnectFailed,
    /// The connect failed in a way that a reconnect cannot fix, such as a refused certificate or
    /// a host that TLS cannot name. The world then does not connect again by itself.
    Refused,
    /// The connect of the transport took longer than its timeout.
    Timeout,
    /// A read or a write failed.
    Lost,
    /// The game closed the connection.
    Closed,
    /// A `Disconnect` command from this origin.
    Requested(Origin),
    /// The journal failed to record an event for too long.
    Journal,
}

impl Cause {
    /// Whether this cause lets the world connect again, with a reconnect that is not off. A quit
    /// command can still keep the world down after `Closed` or `Lost`.
    #[must_use]
    pub fn reconnects(self) -> bool {
        !matches!(self, Self::Requested(_) | Self::Journal | Self::Refused)
    }

    /// The value of the span attribute `mu.connection.end`.
    #[must_use]
    pub fn end(self) -> &'static str {
        match self {
            Self::ConnectFailed | Self::Refused => "connect_failed",
            Self::Timeout => "timeout",
            Self::Lost => "lost",
            Self::Closed => "closed",
            Self::Journal => "journal",
            Self::Requested(Origin::Player | Origin::Script) => "player",
            Self::Requested(Origin::System) => "stopped",
        }
    }

    /// Whether the span of the connection ends with the status `error`.
    #[must_use]
    pub fn is_error(self) -> bool {
        matches!(
            self,
            Self::ConnectFailed | Self::Refused | Self::Timeout | Self::Lost | Self::Journal
        )
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn cause_map() {
        for (cause, reconnects, end, is_error) in [
            (Cause::ConnectFailed, true, "connect_failed", true),
            (Cause::Refused, false, "connect_failed", true),
            (Cause::Timeout, true, "timeout", true),
            (Cause::Lost, true, "lost", true),
            (Cause::Closed, true, "closed", false),
            (Cause::Journal, false, "journal", true),
            (Cause::Requested(Origin::Player), false, "player", false),
            (Cause::Requested(Origin::Script), false, "player", false),
            (Cause::Requested(Origin::System), false, "stopped", false),
        ] {
            assert_eq!(
                (cause.reconnects(), cause.end(), cause.is_error()),
                (reconnects, end, is_error),
                "{cause:?}"
            );
        }
    }

    fn ms(millis: u64) -> Duration {
        Duration::from_millis(millis)
    }

    #[test]
    fn immediate_logs_in_at_the_connect() {
        let connect = Instant::now();
        assert_eq!(
            Immediate.deadline(connect, Some(connect + ms(300))),
            connect
        );
    }

    #[test]
    fn quiet_after_a_banner() {
        let connect = Instant::now();
        let deadline = Quiet::default().deadline(connect, Some(connect + ms(300)));
        assert_eq!(deadline, connect + ms(1_300));
    }

    #[test]
    fn quiet_for_a_silent_game() {
        let connect = Instant::now();
        assert_eq!(
            Quiet::default().deadline(connect, None),
            connect + ms(1_000)
        );
    }

    #[test]
    fn quiet_for_a_game_that_is_never_quiet() {
        let connect = Instant::now();
        let deadline = Quiet::default().deadline(connect, Some(connect + ms(9_500)));
        assert_eq!(deadline, connect + ms(10_000));
    }

    proptest! {
        #[test]
        fn quiet_login_is_at_the_first_of_the_quiet_time_and_the_cap(
            quiet in 0..=20_000_u64,
            cap in 0..=20_000_u64,
            connect in 0..=20_000_u64,
            last_byte in proptest::option::of(0..=60_000_u64),
        ) {
            let start = Instant::now();
            let deadline = Quiet::new(ms(quiet), ms(cap))
                .deadline(start + ms(connect), last_byte.map(|at| start + ms(at)));
            // A byte from before the connect counts as no byte.
            let after_quiet = start + ms(last_byte.unwrap_or(connect).max(connect) + quiet);
            let at_cap = start + ms(connect + cap);
            prop_assert!(deadline <= after_quiet && deadline <= at_cap, "after a bound");
            prop_assert!(deadline == after_quiet || deadline == at_cap, "at neither bound");
        }
    }

    #[test]
    fn quiet_never_passes_the_cap() {
        let connect = Instant::now();
        let deadline = Quiet::default().deadline(connect, Some(connect + ms(60_000)));
        assert_eq!(deadline, connect + ms(10_000));
    }
}
