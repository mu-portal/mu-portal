//! The words of a time divider, the row above a line that a new date or a lost connection keeps
//! apart from the line above it.

use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};
use mu_config::TimeDividers;
use mu_model::{Divider, NewDay, Reconnect, clean};

use crate::entry_view::{RULE, RULE_START};
use crate::width::Profile;

/// The sign between the date and the reconnect.
const AND: &str = " · ";

/// The words of one time divider.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimeDivider {
    /// The words in each length, from the longest to the shortest. There is one or more.
    words: Vec<String>,
}

impl TimeDivider {
    /// The words of the parts of `divider` that `kinds` shows, with each time in `zone`. A pane of
    /// many worlds gives the `owner` of the line, which names the world of a reconnect. None if no
    /// part is left.
    #[must_use]
    pub fn new(
        divider: &Divider,
        owner: Option<&str>,
        kinds: TimeDividers,
        zone: &TimeZone,
    ) -> Option<Self> {
        let day = divider
            .day
            .filter(|_| kinds.date)
            .and_then(|day| date(day, zone));
        let back = divider
            .reconnect
            .filter(|_| kinds.reconnect)
            .and_then(|reconnect| {
                let back = back(reconnect, owner, zone)?;
                Some([format!("{back}, {}", away(reconnect.away_ms)), back])
            });
        let words = match (day, back) {
            (None, None) => return None,
            (Some(day), None) => vec![day],
            (None, Some(back)) => back.into(),
            (Some(day), Some([long, short])) => vec![
                format!("{day}{AND}{long}"),
                format!("{day}{AND}{short}"),
                day,
            ],
        };
        Some(Self { words })
    }

    /// The text of the row for an area of `width` cells: the longest words that fit, and a rule up
    /// to the last cell. If no words fit, the text is the shortest words, and it is wider than the
    /// area.
    #[must_use]
    pub fn row(&self, width: u16, profile: &Profile) -> String {
        let width = usize::from(width);
        let mut row = String::new();
        for words in &self.words {
            row = format!("{RULE_START}{words}");
            if profile.width_of(&row) <= width {
                break;
            }
        }
        let room = width.saturating_sub(profile.width_of(&row));
        if room > 0 {
            row.push(' ');
            row.push_str(&RULE.repeat(room - 1));
        }
        row
    }
}

/// `format` of the time `time_ms` in `zone`, or none for a time that no calendar holds. The core
/// gives no such time.
fn time(time_ms: i64, zone: &TimeZone, format: &str) -> Option<String> {
    let time = Timestamp::from_millisecond(time_ms).ok()?;
    let time = time.to_zoned_datetime(zone.clone());
    Some(time.strftime(format).to_string())
}

/// The date of `day`, such as `Sat 26 Dec`.
fn date(day: NewDay, zone: &TimeZone) -> Option<String> {
    let format = if day.other_year {
        "%a %-d %b %Y"
    } else {
        "%a %-d %b"
    };
    time(day.time_ms, zone, format)
}

/// The words of `reconnect` with no time away, such as `reconnected 09:41`.
fn back(reconnect: Reconnect, owner: Option<&str>, zone: &TimeZone) -> Option<String> {
    let format = if reconnect.other_day {
        "%-d %b %H:%M"
    } else {
        "%H:%M"
    };
    let time = time(reconnect.connected_ms, zone, format)?;
    let world = owner.map(|owner| format!("{} ", clean(owner)));
    Some(format!("{}reconnected {time}", world.unwrap_or_default()))
}

/// The time away in one unit, rounded down, such as `away 13 h`.
fn away(away_ms: i64) -> String {
    let away = SignedDuration::from_millis(away_ms);
    match (away.as_hours(), away.as_mins()) {
        (0, minutes) => format!("away {minutes} min"),
        (hours @ 1..24, _) => format!("away {hours} h"),
        (hours, _) => format!("away {} d", hours / 24),
    }
}
