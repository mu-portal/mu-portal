//! The words of a time divider, and the choice of the words for a width.

use jiff::Timestamp;
use jiff::tz::{TimeZone, offset};
use mu_config::TimeDividers;
use mu_model::{Divider, Line, LineKind, NewDay, Page, Reconnect};
use mu_tui::time_divider::TimeDivider;
use mu_tui::width::Profile;
use mu_tui::{Caps, Look, OutputPane, PaneState, Source};
use proptest::prelude::*;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::StatefulWidget;

const MINUTE: i64 = 60_000;
const HOUR: i64 = 60 * MINUTE;

/// The milliseconds of `time`, such as `2026-12-25 23:59`, in UTC.
fn ms(time: &str) -> i64 {
    let time: Timestamp = format!("{time}Z").parse().expect("a time");
    time.as_millisecond()
}

fn day(time: &str) -> NewDay {
    NewDay {
        time_ms: ms(time),
        other_year: false,
    }
}

/// A reconnect at `time` on the day of its line.
fn back(time: &str, away_ms: i64) -> Reconnect {
    Reconnect {
        connected_ms: ms(time),
        other_day: false,
        away_ms,
    }
}

const NOON: &str = "2026-12-26 12:00";

/// The date and the reconnect of the widest scenario.
fn both() -> Divider {
    Divider {
        day: Some(day(NOON)),
        reconnect: Some(back("2026-12-26 09:41", 13 * HOUR)),
    }
}

/// The row of `divider` in UTC, `width` cells wide, in a pane of the lines of `owner`.
fn row_in(divider: Divider, owner: Option<&str>, width: u16) -> String {
    let kinds = TimeDividers::default();
    TimeDivider::new(&divider, owner, kinds, &TimeZone::UTC)
        .expect("a time divider")
        .row(width, &Profile::default())
}

/// The row of `divider`, 60 cells wide, with one `─` for the rule after the words.
fn row(divider: Divider) -> String {
    let row = row_in(divider, None, 60);
    format!("{}─", row.trim_end_matches('─'))
}

/// The rows of a pane of `width` columns that holds only a line `x` with `divider`.
fn drawn(divider: Divider, width: u16) -> Vec<String> {
    let mut pane = PaneState::default();
    pane.push_line(line(divider, None));
    let mut buf = Buffer::empty(Rect::new(0, 0, width, 2));
    OutputPane.render(buf.area, &mut buf, &mut pane);
    let row = |y| (0..width).map(|x| buf[(x, y)].symbol()).collect::<String>();
    (0..2).map(|y| row(y).trim_end().to_owned()).collect()
}

fn line(divider: Divider, owner: Option<&str>) -> Line {
    Line {
        number: 0,
        text: "x".to_owned(),
        runs: Vec::new(),
        kind: LineKind::Game,
        owner: owner.map(str::to_owned),
        left_out: false,
        divider: Some(divider),
    }
}

#[test]
fn a_new_year_in_the_row() {
    let day = NewDay {
        time_ms: ms("2027-01-01 00:10"),
        other_year: true,
    };
    let divider = Divider {
        day: Some(day),
        reconnect: None,
    };
    assert_eq!(row(divider), "── Fri 1 Jan 2027 ─");
}

#[test]
fn the_units_of_the_time_away() {
    let away = [
        5 * MINUTE,
        HOUR - 1000,
        HOUR,
        24 * HOUR - MINUTE,
        24 * HOUR,
        80 * HOUR,
    ];
    let rows = away.map(|away_ms| {
        let reconnect = Some(back("2026-12-26 09:41", away_ms));
        row(Divider {
            day: None,
            reconnect,
        })
    });
    let words = ["5 min", "59 min", "1 h", "23 h", "1 d", "3 d"];
    assert_eq!(
        rows,
        words.map(|away| format!("── reconnected 09:41, away {away} ─"))
    );
}

#[test]
fn a_reconnect_on_another_day() {
    let reconnect = Reconnect {
        connected_ms: ms("2026-12-25 20:14"),
        other_day: true,
        away_ms: 3 * HOUR,
    };
    let divider = Divider {
        day: Some(day(NOON)),
        reconnect: Some(reconnect),
    };
    assert_eq!(
        row(divider),
        "── Sat 26 Dec · reconnected 25 Dec 20:14, away 3 h ─"
    );
}

#[test]
fn a_row_that_names_its_world() {
    let divider = Divider {
        day: None,
        ..both()
    };
    assert_eq!(
        row_in(divider, Some("alpha/aria"), 47),
        "── alpha/aria reconnected 09:41, away 13 h ────"
    );
}

#[test]
fn a_date_names_no_world() {
    let divider = Divider {
        reconnect: None,
        ..both()
    };
    assert_eq!(row_in(divider, Some("alpha/aria"), 15), "── Sat 26 Dec ─");
}

#[test]
fn the_times_are_in_the_zone() {
    let kinds = TimeDividers::default();
    let zone = TimeZone::fixed(offset(-10));
    let row =
        TimeDivider::new(&both(), None, kinds, &zone).map(|row| row.row(33, &Profile::default()));
    assert_eq!(row.as_deref(), Some("── Sat 26 Dec · reconnected 23:41"));
}

#[test]
fn each_step_of_a_narrow_pane() {
    let rows = [44, 43, 33, 32, 12].map(|width| drawn(both(), width).remove(0));
    assert_eq!(
        rows,
        [
            "── Sat 26 Dec · reconnected 09:41, away 13 h",
            "── Sat 26 Dec · reconnected 09:41 ─────────",
            "── Sat 26 Dec · reconnected 09:41",
            "── Sat 26 Dec ──────────────────",
            "── Sat 26 De",
        ]
    );
}

#[test]
fn a_reconnect_alone_in_a_narrow_pane() {
    let divider = Divider {
        day: None,
        ..both()
    };
    assert_eq!(drawn(divider, 10), ["── reconne", "x"]);
}

fn any_divider() -> impl Strategy<Value = Divider> {
    let time = || 0..4_000_000_000_000i64;
    let day = (time(), any::<bool>()).prop_map(|(time_ms, other_year)| NewDay {
        time_ms,
        other_year,
    });
    let reconnect = (time(), any::<bool>(), 5 * MINUTE..10_000 * HOUR).prop_map(
        |(connected_ms, other_day, away_ms)| Reconnect {
            connected_ms,
            other_day,
            away_ms,
        },
    );
    (proptest::option::of(day), proptest::option::of(reconnect))
        .prop_filter("a boundary", |(day, back)| day.is_some() || back.is_some())
        .prop_map(|(day, reconnect)| Divider { day, reconnect })
}

proptest! {
    /// The row of a pane inside a larger screen ends at the last column of the pane, and the line
    /// is directly below it.
    #[test]
    fn a_time_divider_stays_in_its_row(
        divider in any_divider(),
        owner in proptest::option::of("[a-z日本é/\u{1b}]{1,12}"),
        width in 1u16..70,
    ) {
        let source = Source::new(|_, _| Page::default());
        let mut pane = PaneState::of(source, Look::default(), std::sync::Arc::new(Caps::default()));
        // The line of an owner starts with the name, so the pane has room for its rows.
        pane.push_line(line(divider, owner.as_deref()));
        let mut buf = Buffer::filled(
            Rect::new(0, 0, width + 4, 34),
            ratatui::buffer::Cell::new("#"),
        );
        let area = Rect::new(2, 1, width, 32);
        for at in area.positions() {
            buf[at].reset();
        }
        OutputPane.render(area, &mut buf, &mut pane);
        for at in buf.area.positions() {
            prop_assert_eq!(buf[at].symbol() == "#", !area.contains(at), "{:?}", at);
        }
        let row = |y| (2..2 + width).map(|x| buf[(x, y)].symbol()).collect::<String>();
        prop_assert!(row(1).starts_with('─'));
        prop_assert!(!row(2).starts_with('─'), "{}", row(2));
        prop_assert_eq!(pane.position(0, 1), None);
        prop_assert_eq!(pane.position(2, 1), None);
        prop_assert_eq!(pane.position(2, 2).map(|at| at.byte), Some(0));

        let kinds = TimeDividers::default();
        let text = TimeDivider::new(&divider, owner.as_deref(), kinds, &TimeZone::UTC)
            .expect("a boundary")
            .row(width, &Profile::default());
        prop_assert!(!text.contains(char::is_control));
        prop_assert!(Profile::default().width_of(&text) >= usize::from(width), "{}", text);
    }
}
