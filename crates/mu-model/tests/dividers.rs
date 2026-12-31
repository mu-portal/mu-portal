//! The boundaries between two adjacent lines of a pane: a new date, and a reconnect.

mod support;

use std::collections::BTreeMap;

use jiff::Timestamp;
use jiff::tz::{TimeZone, offset};
use mu_client::ClientEvent;
use mu_config::{CountPart, Kind, TimeDividers};
use mu_model::{Changed, Divider, Input, Level, Line, NewDay, PaneId, Reconnect, Setup};
use mu_proto::{Event, EventKind, GetClientConfigResponse, Source};
use proptest::prelude::*;
use support::{ARIA, BRYN, Rig, event_of, grouped, named, reply};

const MINUTE: i64 = 60_000;
const HOUR: i64 = 60 * MINUTE;

/// The milliseconds of `time`, such as `2026-12-25 23:59`, in UTC.
fn ms(time: &str) -> i64 {
    let time: Timestamp = format!("{time}Z").parse().expect("a time");
    time.as_millisecond()
}

/// The layout with `main`, which shows every stream, and `pages`, which shows only pages of
/// `worlds` in the tabs of `group`.
fn setup(zone: TimeZone, worlds: &[&str], group: &str) -> Setup {
    let plan = grouped(
        &[
            "output",
            "output as pages right of main",
            "editor below main",
        ],
        &[
            ("main", &["*"], &[], ""),
            ("pages", &["pages"], worlds, group),
        ],
    );
    Setup {
        zone,
        configuration: Some(GetClientConfigResponse {
            layout_name: "mine".to_owned(),
            layout: plan.into(),
            ..reply("1")
        }),
        worlds: Some(vec![named(ARIA), named(BRYN)]),
        ..Setup::new(Kind::Tui, "laptop".to_owned())
    }
}

fn rig() -> Rig {
    let rig = Rig::of(setup(TimeZone::UTC, &[], ""));
    // A bad layout gives a notice, and the default layout stays.
    assert_eq!(rig.port.kept_notices(), []);
    rig
}

/// The event `text` of `kind` of `world` at `time_ms`.
fn event(world: &str, kind: EventKind, time_ms: i64, text: &str) -> Event {
    let source = match kind {
        EventKind::EVENT_KIND_CONNECTED | EventKind::EVENT_KIND_DISCONNECTED => {
            Source::SOURCE_SYSTEM
        }
        EventKind::EVENT_KIND_TYPED | EventKind::EVENT_KIND_INPUT => Source::SOURCE_PLAYER,
        EventKind::EVENT_KIND_ECHO | EventKind::EVENT_KIND_SCRIPT_ERROR => Source::SOURCE_SCRIPT,
        _ => Source::SOURCE_GAME,
    };
    Event {
        time_ms,
        ..event_of(world, kind, source, text)
    }
}

fn game(rig: &Rig, time_ms: i64, text: &str) {
    rig.next_event(event(ARIA, EventKind::EVENT_KIND_LINE, time_ms, text));
}

/// A page of `person` to the character of `world`.
fn page_of(rig: &Rig, world: &str, time_ms: i64, text: &str, person: &str) {
    rig.next_event(Event {
        streams: vec!["pages".to_owned()],
        page_names: vec![person.to_owned()],
        ..event(world, EventKind::EVENT_KIND_LINE, time_ms, text)
    });
}

fn page(rig: &Rig, time_ms: i64, text: &str) {
    page_of(rig, ARIA, time_ms, text, "Bryn");
}

fn connect(rig: &Rig, time_ms: i64) {
    let kind = EventKind::EVENT_KIND_CONNECTED;
    rig.next_event(event(ARIA, kind, time_ms, "connected"));
}

fn disconnect(rig: &Rig, time_ms: i64) {
    let kind = EventKind::EVENT_KIND_DISCONNECTED;
    rig.next_event(event(ARIA, kind, time_ms, "disconnected"));
}

fn lines(rig: &Rig, pane: PaneId) -> Vec<Line> {
    rig.core.lines(pane, None, 1000).lines
}

/// The text and the boundary of each line of `pane` that has one.
fn dividers(rig: &Rig, pane: PaneId) -> Vec<(String, Divider)> {
    let lines = lines(rig, pane).into_iter();
    lines
        .filter_map(|line| Some((line.text, line.divider?)))
        .collect()
}

fn in_main(rig: &Rig) -> Vec<(String, Divider)> {
    dividers(rig, rig.main(ARIA))
}

fn in_pages(rig: &Rig) -> Vec<(String, Divider)> {
    dividers(rig, rig.pane("pages"))
}

fn new_day(text: &str, time_ms: i64) -> (String, Divider) {
    let day = Some(NewDay {
        time_ms,
        other_year: false,
    });
    let reconnect = None;
    (text.to_owned(), Divider { day, reconnect })
}

/// A reconnect on the day of its line, which has the date of the line above it.
fn back(text: &str, connected_ms: i64, away_ms: i64) -> (String, Divider) {
    let reconnect = Some(Reconnect {
        connected_ms,
        other_day: false,
        away_ms,
    });
    let day = None;
    (text.to_owned(), Divider { day, reconnect })
}

#[test]
fn a_line_of_the_next_day() {
    let rig = rig();
    let next = ms("2026-12-26 00:01");
    game(&rig, ms("2026-12-25 23:59"), "old");
    game(&rig, next, "new");
    assert_eq!(in_main(&rig), [new_day("new", next)]);
}

#[test]
fn two_lines_of_one_day() {
    let rig = rig();
    game(&rig, ms("2026-12-26 00:01"), "one");
    game(&rig, ms("2026-12-26 23:59"), "two");
    assert_eq!(in_main(&rig), []);
}

#[test]
fn the_time_zone_of_the_client_decides() {
    let rig = Rig::of(setup(TimeZone::fixed(offset(-5)), &[], ""));
    let next = ms("2026-12-26 05:01");
    game(&rig, ms("2026-12-26 04:00"), "one");
    game(&rig, ms("2026-12-26 04:59"), "two");
    game(&rig, next, "three");
    assert_eq!(in_main(&rig), [new_day("three", next)]);
}

#[test]
fn a_new_year() {
    let rig = rig();
    let next = ms("2027-01-01 00:01");
    game(&rig, ms("2026-12-31 23:59"), "old");
    game(&rig, next, "new");
    let day = NewDay {
        time_ms: next,
        other_year: true,
    };
    let found = in_main(&rig).into_iter().map(|(_, divider)| divider.day);
    assert_eq!(found.collect::<Vec<_>>(), [Some(day)]);
}

#[test]
fn a_time_that_no_calendar_holds() {
    for time_ms in [i64::MAX, i64::MIN] {
        let rig = rig();
        game(&rig, ms("2026-12-26 10:00"), "one");
        game(&rig, time_ms, "far");
        disconnect(&rig, time_ms);
        connect(&rig, time_ms);
        game(&rig, ms("2026-12-26 10:01"), "two");
        assert_eq!(in_main(&rig), [], "{time_ms}");
    }
}

#[test]
fn a_night_away() {
    let rig = rig();
    let (left, came) = (ms("2026-12-25 20:41"), ms("2026-12-26 09:41"));
    game(&rig, left - MINUTE, "old");
    disconnect(&rig, left);
    connect(&rig, came);
    game(&rig, came + MINUTE, "new");
    let day = new_day("connected", came).1.day;
    let reconnect = back("connected", came, 13 * HOUR).1.reconnect;
    let want = ("connected".to_owned(), Divider { day, reconnect });
    assert_eq!(in_main(&rig), [want]);
}

#[test]
fn a_stream_with_no_line_of_the_system() {
    let rig = rig();
    let came = ms("2026-12-26 09:41");
    connect(&rig, ms("2026-12-26 00:01"));
    page(&rig, ms("2026-12-26 00:02"), "one");
    disconnect(&rig, came - 9 * HOUR);
    connect(&rig, came);
    page(&rig, ms("2026-12-26 10:02"), "two");
    assert_eq!(in_pages(&rig), [back("two", came, 9 * HOUR)]);
}

/// The boundaries in `main` after a world was away for `away_ms`.
fn after(away_ms: i64) -> Vec<(String, Divider)> {
    let rig = rig();
    let left = ms("2026-12-26 10:00");
    game(&rig, left, "old");
    disconnect(&rig, left);
    connect(&rig, left + away_ms);
    in_main(&rig)
}

#[test]
fn less_than_5_minutes() {
    assert_eq!(after(299_999), []);
}

#[test]
fn exactly_5_minutes() {
    let came = ms("2026-12-26 10:05");
    assert_eq!(after(300_000), [back("connected", came, 5 * MINUTE)]);
}

#[test]
fn two_short_losses_between_two_lines() {
    let rig = rig();
    let start = ms("2026-12-26 10:00");
    connect(&rig, start);
    page(&rig, start, "one");
    for left in [start + HOUR, start + 2 * HOUR] {
        disconnect(&rig, left);
        connect(&rig, left + 3 * MINUTE);
    }
    page(&rig, start + 3 * HOUR, "two");
    let second = start + 2 * HOUR + 3 * MINUTE;
    assert_eq!(in_pages(&rig), [back("two", second, 6 * MINUTE)]);
}

#[test]
fn two_short_losses_with_a_line_between_them() {
    let rig = rig();
    let start = ms("2026-12-26 10:00");
    connect(&rig, start);
    page(&rig, start, "one");
    for left in [start + HOUR, start + 2 * HOUR] {
        disconnect(&rig, left);
        connect(&rig, left + 3 * MINUTE);
        page(&rig, left + 4 * MINUTE, "next");
    }
    assert_eq!(in_pages(&rig), []);
}

#[test]
fn a_failed_attempt() {
    let rig = rig();
    let left = ms("2026-12-26 20:00");
    game(&rig, left - MINUTE, "old");
    disconnect(&rig, left);
    disconnect(&rig, left + 4 * MINUTE);
    connect(&rig, left + 6 * MINUTE);
    let want = back("connected", left + 6 * MINUTE, 6 * MINUTE);
    assert_eq!(in_main(&rig), [want]);
}

#[test]
fn the_first_connect_of_a_world() {
    let rig = rig();
    disconnect(&rig, ms("2026-12-26 20:00"));
    connect(&rig, ms("2026-12-26 21:00"));
    assert_eq!(in_main(&rig), []);
}

#[test]
fn a_connect_with_no_loss_in_the_journal() {
    let rig = rig();
    let last = ms("2026-12-26 20:00");
    connect(&rig, last - HOUR);
    game(&rig, last, "old");
    connect(&rig, last + 2 * HOUR);
    let want = back("connected", last + 2 * HOUR, 2 * HOUR);
    assert_eq!(in_main(&rig), [want]);
}

#[test]
fn a_welcome_text_before_the_connect() {
    let rig = rig();
    let last = ms("2026-12-26 20:00");
    let next = last + 2 * HOUR;
    connect(&rig, last - HOUR);
    game(&rig, last, "old");
    game(&rig, next - 20_000, "Welcome.");
    game(&rig, next - 1_000, "Type a name.");
    connect(&rig, next);
    let want = back("connected", next, 2 * HOUR);
    assert_eq!(in_main(&rig), [want]);
}

#[test]
fn a_silence_long_before_a_connect() {
    let rig = rig();
    let last = ms("2026-12-26 20:00");
    connect(&rig, last - 3 * HOUR);
    game(&rig, last, "old");
    connect(&rig, last + 4 * MINUTE);
    assert_eq!(in_main(&rig), []);
}

#[test]
fn a_clock_that_goes_back_after_a_silence() {
    let last = ms("2026-12-26 20:00");
    let left = last - 31 * MINUTE;
    // In the second case, the connect comes right after the time at which the silence ended. A
    // silence that stayed after the clock went back would give a longer time away.
    for next in [left + 6 * MINUTE, last + 10_000] {
        let rig = rig();
        connect(&rig, last - 3 * HOUR);
        game(&rig, last, "old");
        game(&rig, left, "new");
        connect(&rig, next);
        assert_eq!(in_main(&rig), [back("connected", next, next - left)]);
    }
}

#[test]
fn a_connect_before_the_end_of_a_silence() {
    let rig = rig();
    let last = ms("2026-12-26 20:00");
    connect(&rig, last - 3 * HOUR);
    game(&rig, last, "old");
    connect(&rig, last - HOUR);
    assert_eq!(in_main(&rig), []);
}

#[test]
fn a_typed_command_after_a_loss_with_no_event() {
    let rig = rig();
    let last = ms("2026-12-26 20:00");
    connect(&rig, last - HOUR);
    game(&rig, last, "old");
    for kind in [
        EventKind::EVENT_KIND_TYPED,
        EventKind::EVENT_KIND_ECHO,
        EventKind::EVENT_KIND_CUSTOM,
        EventKind::EVENT_KIND_SCRIPT_ERROR,
    ] {
        rig.next_event(event(ARIA, kind, last + 119 * MINUTE, "/connect"));
    }
    connect(&rig, last + 2 * HOUR);
    let want = back("connected", last + 2 * HOUR, 2 * HOUR);
    assert_eq!(in_main(&rig), [want]);
}

#[test]
fn a_journal_that_starts_in_a_connection() {
    let rig = rig();
    let left = ms("2026-12-26 20:00");
    game(&rig, left - HOUR, "old");
    disconnect(&rig, left);
    connect(&rig, left + 5 * MINUTE);
    let want = back("connected", left + 5 * MINUTE, 5 * MINUTE);
    assert_eq!(in_main(&rig), [want]);
}

#[test]
fn a_clock_that_goes_back() {
    let rig = rig();
    let left = ms("2026-12-26 20:00");
    connect(&rig, left - 2 * HOUR);
    page(&rig, left - 2 * HOUR, "one");
    disconnect(&rig, left);
    connect(&rig, left - HOUR);
    disconnect(&rig, left);
    connect(&rig, left + 5 * MINUTE);
    page(&rig, left + HOUR, "two");
    let want = back("two", left + 5 * MINUTE, 5 * MINUTE);
    assert_eq!(in_pages(&rig), [want]);
}

#[test]
fn a_pane_of_two_worlds() {
    let rig = Rig::of(setup(TimeZone::UTC, &["*"], ""));
    let start = ms("2026-12-26 01:00");
    let came = start + 13 * HOUR;
    connect(&rig, start);
    page_of(&rig, ARIA, start, "a1", "Cora");
    page_of(&rig, BRYN, start, "b1", "Cora");
    disconnect(&rig, start);
    connect(&rig, came);
    page_of(&rig, BRYN, came, "b2", "Cora");
    page_of(&rig, ARIA, came, "a2", "Cora");
    let pane = rig.pane("pages");
    let owners: Vec<_> = lines(&rig, pane)
        .into_iter()
        .filter(|line| line.divider.is_some())
        .map(|line| line.owner)
        .collect();
    assert_eq!(dividers(&rig, pane), [back("a2", came, 13 * HOUR)]);
    assert_eq!(owners, [Some(ARIA.to_owned())]);
}

#[test]
fn a_line_on_a_later_day_than_the_connect() {
    let rig = rig();
    let came = ms("2026-12-25 20:14");
    connect(&rig, came - 2 * HOUR);
    page(&rig, came - 2 * HOUR, "one");
    disconnect(&rig, came - HOUR);
    connect(&rig, came);
    page(&rig, ms("2026-12-26 08:00"), "two");
    let found = in_pages(&rig);
    let reconnects = found.into_iter().map(|(_, divider)| divider.reconnect);
    let want = Reconnect {
        connected_ms: came,
        other_day: true,
        away_ms: HOUR,
    };
    assert_eq!(reconnects.collect::<Vec<_>>(), [Some(want)]);
}

#[test]
fn two_outputs_with_different_streams() {
    let rig = rig();
    page(&rig, ms("2026-12-25 10:00"), "old");
    let (first, second) = (ms("2026-12-26 10:00"), ms("2026-12-26 11:00"));
    game(&rig, first, "line");
    page(&rig, second, "page");
    assert_eq!(in_main(&rig), [new_day("line", first)]);
    assert_eq!(in_pages(&rig), [new_day("page", second)]);
}

#[test]
fn a_tab_of_a_player() {
    let rig = Rig::of(setup(TimeZone::UTC, &[], "player"));
    let (bryn, cora) = (ms("2026-12-26 10:00"), ms("2026-12-26 11:00"));
    for (person, time_ms) in [("Bryn", bryn), ("Cora", cora)] {
        page_of(&rig, ARIA, time_ms - 24 * HOUR, "old", person);
    }
    page_of(&rig, ARIA, bryn, "of Bryn", "Bryn");
    page_of(&rig, ARIA, cora, "of Cora", "Cora");
    let snapshot = rig.snapshot();
    let all = rig.pane("pages");
    let info = snapshot.panes.into_iter().find(|info| info.id == all);
    let tabs = info.expect("the pane of the pages").tabs;
    let found: BTreeMap<String, _> = tabs
        .into_iter()
        .map(|tab| (tab.name, dividers(&rig, tab.pane)))
        .collect();
    let want = BTreeMap::from([
        ("Bryn".to_owned(), vec![new_day("of Bryn", bryn)]),
        ("Cora".to_owned(), vec![new_day("of Cora", cora)]),
        ("all".to_owned(), vec![new_day("of Bryn", bryn)]),
    ]);
    assert_eq!(found, want);
}

#[test]
fn a_notice_between_two_lines() {
    let rig = rig();
    let next = ms("2026-12-26 10:00");
    game(&rig, ms("2026-12-25 10:00"), "old");
    rig.tick(next);
    rig.core.say(Level::Info, "saved".to_owned(), true);
    game(&rig, next, "new");
    let texts: Vec<_> = lines(&rig, rig.main(ARIA))
        .into_iter()
        .map(|line| line.text)
        .collect();
    assert_eq!(texts, ["old", "saved", "new"]);
    assert_eq!(in_main(&rig), [new_day("new", next)]);
}

#[test]
fn a_prompt_of_the_next_day() {
    let rig = rig();
    let next = ms("2026-12-26 10:00");
    game(&rig, ms("2026-12-25 10:00"), "old");
    let prompt = EventKind::EVENT_KIND_PROMPT;
    rig.next_event(event(ARIA, prompt, next - HOUR, "HP>"));
    game(&rig, next, "new");
    assert_eq!(in_main(&rig), [new_day("new", next)]);
}

#[test]
fn the_journal_loads_again() {
    let rig = rig();
    let send = |rig: &Rig| {
        let left = ms("2026-12-25 20:41");
        rig.reset(4);
        connect(rig, left - HOUR);
        game(rig, left, "old");
        disconnect(rig, left);
        connect(rig, left + 13 * HOUR);
    };
    send(&rig);
    let first = in_main(&rig);
    send(&rig);
    assert_eq!(first.len(), 1);
    assert_eq!(in_main(&rig), first);
}

#[test]
fn a_journal_that_starts_with_a_loss_loads_again() {
    let rig = rig();
    let left = ms("2026-12-26 20:00");
    let send = |rig: &Rig| {
        rig.reset(3);
        disconnect(rig, left);
        connect(rig, left + HOUR);
        game(rig, left + HOUR, "new");
    };
    send(&rig);
    assert_eq!(in_main(&rig), []);
    send(&rig);
    assert_eq!(in_main(&rig), []);
}

#[test]
fn pages_of_one_line() {
    let rig = rig();
    let next = ms("2026-12-26 10:00");
    game(&rig, next - 24 * HOUR, "one");
    game(&rig, next, "two");
    game(&rig, next, "three");
    let found: Vec<_> = (1..=3)
        .flat_map(|before| rig.core.lines(rig.main(ARIA), Some(before), 1).lines)
        .map(|line| (line.number, line.divider))
        .collect();
    let (_, divider) = new_day("two", next);
    assert_eq!(found, [(0, None), (1, Some(divider)), (2, None)]);
}

#[test]
fn a_change_holds_the_boundary() {
    let rig = rig();
    let next = ms("2026-12-26 10:00");
    game(&rig, next - 24 * HOUR, "old");
    rig.take();
    game(&rig, next, "new");
    let found: Vec<_> = rig
        .changed()
        .into_iter()
        .filter_map(|changed| match changed {
            Changed::Lines(new) => Some(new.lines),
            Changed::Parts(_) => None,
        })
        .flatten()
        .filter_map(|line| Some((line.text, line.divider?)))
        .collect();
    assert_eq!(found, [new_day("new", next)]);
}

/// The configuration of `revision` with `date`, and with no settings of the time dividers for none.
fn configured(revision: &str, date: Option<bool>) -> GetClientConfigResponse {
    let kinds = date.map(|date| mu_proto::TimeDividers {
        date,
        reconnect: true,
        ..Default::default()
    });
    GetClientConfigResponse {
        time_dividers: kinds.into(),
        ..reply(revision)
    }
}

/// The configuration of `revision` with the list `show` of `[editor-counts]`, and with no such
/// table for none.
fn counting(revision: &str, show: Option<&[&str]>) -> GetClientConfigResponse {
    let table = show.map(|show| mu_proto::EditorCounts {
        show: show.iter().map(|each| (*each).to_owned()).collect(),
        labels: "words".to_owned(),
        ..Default::default()
    });
    GetClientConfigResponse {
        editor_counts: table.into(),
        ..reply(revision)
    }
}

#[test]
fn a_server_that_sends_no_editor_counts() {
    let rig = Rig::with_config(counting("1", None));
    let mut found = vec![rig.snapshot().configuration.counts.show];
    let replies: [(&str, Option<&[&str]>); 3] =
        [("2", Some(&[])), ("3", None), ("4", Some(&["mood"]))];
    for (revision, show) in replies {
        let config = counting(revision, show);
        rig.feed(ClientEvent::StoreHash(config.store_hash.clone().into()));
        rig.port.feed(Input::Config(Ok(Box::new(config))));
        found.push(rig.snapshot().configuration.counts.show);
    }
    assert_eq!(found, [CountPart::ALL.to_vec(), vec![], vec![], vec![]]);
    let alert = rig.snapshot().alert.expect("the notice of the bad list");
    assert!(
        alert.notice.text.contains("editor-counts.show"),
        "{alert:?}"
    );
}

const DATE_OFF: TimeDividers = TimeDividers {
    date: false,
    reconnect: true,
};

#[test]
fn a_server_that_sends_no_settings() {
    let rig = Rig::with_config(configured("1", None));
    let mut found = vec![rig.snapshot().configuration.dividers];
    for (revision, date) in [("2", Some(false)), ("3", None)] {
        let config = configured(revision, date);
        rig.feed(ClientEvent::StoreHash(config.store_hash.clone().into()));
        rig.port.feed(Input::Config(Ok(Box::new(config))));
        found.push(rig.snapshot().configuration.dividers);
    }
    assert_eq!(found, [TimeDividers::default(), DATE_OFF, DATE_OFF]);
}

#[test]
fn the_settings_are_off() {
    let rig = Rig::with_config(configured("1", Some(false)));
    let next = ms("2026-12-26 10:00");
    game(&rig, next - 24 * HOUR, "old");
    game(&rig, next, "new");
    assert_eq!(rig.snapshot().configuration.dividers, DATE_OFF);
    assert_eq!(in_main(&rig), [new_day("new", next)]);
}

/// An event of a random kind, and the time from the one before it. The time is negative if the
/// clock went back.
fn any_event() -> impl Strategy<Value = (EventKind, bool, i64)> {
    let kinds = prop_oneof![
        3 => Just(EventKind::EVENT_KIND_LINE),
        1 => Just(EventKind::EVENT_KIND_PROMPT),
        1 => Just(EventKind::EVENT_KIND_INPUT),
        2 => Just(EventKind::EVENT_KIND_CONNECTED),
        2 => Just(EventKind::EVENT_KIND_DISCONNECTED),
    ];
    let wait = prop_oneof![0..10 * MINUTE, 0..30 * HOUR, -HOUR..0];
    (kinds, any::<bool>(), wait)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn pages_and_changes_hold_the_same_boundaries(
        events in prop::collection::vec(any_event(), 1..60),
        count in 1..12_u32,
    ) {
        let rig = Rig::of(setup(TimeZone::UTC, &["*"], "player"));
        let mut time_ms = ms("2026-12-25 12:00");
        let mut told: BTreeMap<PaneId, Vec<Line>> = BTreeMap::new();
        for (index, (kind, aria, wait)) in events.into_iter().enumerate() {
            time_ms += wait;
            let world = if aria { ARIA } else { BRYN };
            let text = format!("e{index}");
            if kind == EventKind::EVENT_KIND_LINE && index % 2 == 0 {
                page_of(&rig, world, time_ms, &text, "Cora");
            } else {
                rig.next_event(event(world, kind, time_ms, &text));
            }
            for changed in rig.changed() {
                if let Changed::Lines(new) = changed {
                    told.entry(new.pane).or_default().extend(new.lines);
                }
            }
        }
        for (pane, told) in told {
            let mut read: Vec<Line> = Vec::new();
            let mut before = None;
            loop {
                let mut page = rig.core.lines(pane, before, count).lines;
                let Some(first) = page.first() else { break };
                before = Some(first.number);
                page.append(&mut read);
                read = page;
            }
            let numbers: Vec<u64> = read.iter().map(|line| line.number).collect();
            prop_assert_eq!(numbers, (0..read.len() as u64).collect::<Vec<_>>());
            prop_assert_eq!(read, told);
        }
    }
}
