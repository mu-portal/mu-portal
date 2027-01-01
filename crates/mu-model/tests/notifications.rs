//! The notifications about the lines of the games: which line notifies, when, and what shows.

mod support;

use mu_client::ClientEvent;
use mu_config::{Way, Ways};
use mu_model::{Input, Level, LineKind, NoticeInfo, Notification, PaneId, WorldId};
use mu_proto::{Event, GetClientConfigResponse, Notify, ReadPosition, WatchPresenceResponse};
use support::{
    ARIA, BRYN, JOURNAL, Rig, game_line, id, listed, listed_as, notice, other_id, reply,
};

const BELL: &[Way] = &[Way::Bell];
const NOTICE: &[Way] = &[Way::Notice];

/// The lines of a layout with no output for the notices.
const PLAIN: &[&str] = &["output", "editor below main", "statusline below editor"];

/// A core at the live point of the journal [`JOURNAL`], whose window has no focus.
fn away(rig: Rig) -> Rig {
    rig.reset(0);
    rig.core.window_focus(false);
    rig
}

/// The line `text` of the game of `world` with `ways`, which has the number `seq`.
fn line(rig: &Rig, world: &str, seq: u64, text: &str, ways: &[Way]) {
    rig.give_event(with_ways(game_line(world, seq, text), ways));
}

fn with_ways(event: Event, ways: &[Way]) -> Event {
    let ways = ways.iter().map(|way| match way {
        Way::Notice => mu_proto::Way::WAY_NOTICE.into(),
        Way::Bell => mu_proto::Way::WAY_BELL.into(),
        Way::Desktop => mu_proto::Way::WAY_DESKTOP.into(),
    });
    Event {
        ways: ways.collect(),
        ..event
    }
}

/// The line `text` of `alpha/aria` with the number `seq` in `stream`, as a replay gives it.
fn again(rig: &Rig, seq: u64, text: &str, stream: &str) {
    rig.give_event(Event {
        streams: vec![stream.to_owned()],
        ..game_line(ARIA, seq, text)
    });
}

/// Gives the time `now` to the core, and takes the notifications.
fn at(rig: &Rig, now: i64) -> Vec<Notification> {
    rig.tick(now);
    rig.core.take_notifications()
}

/// The text of each notification at the time `now`, with the count of the other lines.
fn bodies(rig: &Rig, now: i64) -> Vec<String> {
    at(rig, now).iter().map(Notification::body).collect()
}

fn none() -> Vec<String> {
    Vec::new()
}

/// A notification of `world` with its id of [`id`].
fn told(world: &str, text: &str, more: u32, ways: &[Way]) -> Notification {
    Notification {
        world: id(world),
        name: world.to_owned(),
        text: text.to_owned(),
        more,
        ways: ways.iter().copied().collect(),
    }
}

/// The person read the stream `main` of `alpha/aria` in `journal` up to `seq`.
fn read(rig: &Rig, journal: &str, seq: u64) {
    read_stream(rig, journal, "main", seq);
}

/// The [`read`] of the stream `stream`.
fn read_stream(rig: &Rig, journal: &str, stream: &str, seq: u64) {
    let presence = WatchPresenceResponse {
        journal_id: journal.to_owned(),
        positions: vec![ReadPosition {
            world: ARIA.to_owned(),
            world_id: id(ARIA).to_string(),
            stream: stream.to_owned(),
            seq,
            ..Default::default()
        }],
        ..Default::default()
    };
    rig.port.feed(Input::Presence(Box::new(presence)));
}

/// The configuration `revision` with the ways `on`.
fn with_notify(revision: &str, on: Ways) -> GetClientConfigResponse {
    GetClientConfigResponse {
        notify: Notify {
            notice: on.notice,
            bell: on.bell,
            desktop: on.desktop,
            ..Default::default()
        }
        .into(),
        ..reply(revision)
    }
}

const NO_BELL: Ways = Ways {
    bell: false,
    ..Ways::ALL
};

#[test]
fn nobody_sees_the_line() {
    let rig = away(Rig::new());
    line(&rig, ARIA, 1, "Hi", BELL);
    assert_eq!(rig.port.next_end(), Some(2000));
    assert_eq!(bodies(&rig, 1999), none());
    assert_eq!(bodies(&rig, 2000), ["Hi"]);
    assert_eq!(rig.port.next_end(), None);
}

#[test]
fn the_player_looks_at_the_pane() {
    let rig = away(Rig::new());
    rig.core.window_focus(true);
    rig.core.shows(vec![rig.main(ARIA)]);
    rig.core.used();
    rig.tick(60_000);
    line(&rig, ARIA, 1, "Hi", BELL);
    assert_eq!(bodies(&rig, 62_000), none());
}

#[test]
fn the_player_comes_back_in_time() {
    let rig = away(Rig::new());
    rig.core.shows(vec![rig.main(ARIA)]);
    line(&rig, ARIA, 1, "Hi", BELL);
    rig.tick(1500);
    rig.core.window_focus(true);
    assert_eq!(bodies(&rig, 2000), none());
}

#[test]
fn another_client_shows_the_line() {
    let rig = away(Rig::new());
    line(&rig, ARIA, 10, "Hi", BELL);
    rig.tick(1200);
    read(&rig, JOURNAL, 10);
    assert_eq!(bodies(&rig, 2000), none());
}

#[test]
fn a_seen_line_stays_seen() {
    for streams_change in [false, true] {
        let rig = away(Rig::new());
        rig.core.shows(vec![rig.main(ARIA)]);
        rig.core.window_focus(true);
        line(&rig, ARIA, 1, "Hi", BELL);
        rig.core.window_focus(false);
        if streams_change {
            rig.streams_changed(1);
            again(&rig, 1, "Hi", "chat");
        }
        assert_eq!(bodies(&rig, 2000), none(), "{streams_change}");
    }
}

#[test]
fn a_read_position_that_does_not_cover_the_line() {
    for (journal, seq) in [(JOURNAL, 9), ("another", 10)] {
        let rig = away(Rig::new());
        line(&rig, ARIA, 10, "Hi", BELL);
        read(&rig, journal, seq);
        assert_eq!(bodies(&rig, 2000), ["Hi"], "{journal} {seq}");
    }
}

#[test]
fn a_line_moves_to_a_stream_that_the_person_read() {
    for (seq, want) in [(9, vec!["Hi"]), (10, vec![])] {
        let rig = away(Rig::new());
        line(&rig, ARIA, 10, "Hi", BELL);
        read_stream(&rig, JOURNAL, "chat", seq);
        rig.streams_changed(10);
        again(&rig, 10, "Hi", "chat");
        assert_eq!(bodies(&rig, 2000), want, "{seq}");
    }
}

#[test]
fn a_client_takes_a_notification() {
    let rig = away(Rig::new());
    line(&rig, ARIA, 1, "Hi Aria", &[Way::Desktop]);
    rig.tick(2000);
    assert_eq!(rig.snapshot().notifications, 1);
    let first = rig.core.take_notifications();
    assert_eq!(first, [told(ARIA, "Hi Aria", 0, &[Way::Desktop])]);
    assert_eq!(rig.core.take_notifications(), []);
    assert_eq!(rig.snapshot().notifications, 0);
}

#[test]
fn five_lines_in_a_short_time() {
    let rig = away(Rig::new());
    let mut shown = Vec::new();
    for now in (0..=40_000).step_by(1000) {
        let bodies = bodies(&rig, now);
        shown.extend(bodies.into_iter().map(|body| (now, body)));
        let came = [0, 3000, 4000, 5000, 6000].iter().position(|at| *at == now);
        if let Some(index) = came {
            let seq = u64::try_from(index).unwrap() + 1;
            line(&rig, ARIA, seq, &format!("L{seq}"), BELL);
        }
    }
    let want = [(2000, "L1".to_owned()), (12_000, "L5 (+3 more)".to_owned())];
    assert_eq!(shown, want);
}

#[test]
fn a_line_that_is_too_young() {
    let rig = away(Rig::new());
    line(&rig, ARIA, 1, "L1", BELL);
    assert_eq!(bodies(&rig, 2000), ["L1"]);
    rig.tick(9000);
    line(&rig, ARIA, 2, "L2", BELL);
    rig.tick(11_000);
    line(&rig, ARIA, 3, "L3", BELL);
    assert_eq!(bodies(&rig, 12_000), ["L2"]);
    assert_eq!(bodies(&rig, 21_999), none());
    assert_eq!(bodies(&rig, 22_000), ["L3"]);
}

#[test]
fn two_worlds() {
    let rig = away(Rig::new());
    line(&rig, ARIA, 1, "a", BELL);
    rig.tick(500);
    line(&rig, BRYN, 2, "b", BELL);
    assert_eq!(at(&rig, 2000), [told(ARIA, "a", 0, BELL)]);
    assert_eq!(at(&rig, 2499), []);
    assert_eq!(at(&rig, 2500), [told(BRYN, "b", 0, BELL)]);
}

#[test]
fn the_ways_of_several_lines() {
    let rig = away(Rig::new());
    line(&rig, ARIA, 1, "L1", BELL);
    assert_eq!(bodies(&rig, 2000), ["L1"]);
    rig.tick(3000);
    line(&rig, ARIA, 2, "L2", BELL);
    rig.tick(4000);
    line(&rig, ARIA, 3, "L3", &[Way::Desktop]);
    let want = told(ARIA, "L3", 1, &[Way::Bell, Way::Desktop]);
    assert_eq!(at(&rig, 12_000), [want]);
}

#[test]
fn only_the_bell_is_off() {
    let rig = away(Rig::with_config(with_notify("1", NO_BELL)));
    line(&rig, ARIA, 1, "L1", BELL);
    line(&rig, ARIA, 2, "L2", &[Way::Bell, Way::Notice]);
    assert_eq!(at(&rig, 2000), [told(ARIA, "L2", 0, NOTICE)]);
}

#[test]
fn a_reload_turns_a_way_off() {
    let rig = away(Rig::with_config(with_notify("1", Ways::ALL)));
    line(&rig, ARIA, 1, "Hi", BELL);
    rig.tick(1000);
    rig.feed(ClientEvent::StoreHash("hash 2".to_owned().into()));
    let changed = Box::new(with_notify("2", NO_BELL));
    rig.port.feed(Input::Config(Ok(changed)));
    assert_eq!(at(&rig, 2000), []);
}

#[test]
fn a_world_goes() {
    let rig = away(Rig::new());
    line(&rig, ARIA, 1, "Hi", BELL);
    rig.tick(1000);
    rig.list(&[BRYN]);
    assert_eq!(bodies(&rig, 2000), none());
}

#[test]
fn a_list_that_is_older_than_a_change() {
    for (next, want) in [(vec![ARIA, BRYN], vec!["Hi"]), (vec![BRYN], vec![])] {
        let rig = away(Rig::new());
        line(&rig, ARIA, 1, "Hi", BELL);
        rig.feed(ClientEvent::ListChanges {
            instance_id: "one".to_owned().into(),
            count: 1,
        });
        rig.list(&[BRYN]);
        rig.list(&next);
        assert_eq!(bodies(&rig, 2000), want, "{next:?}");
    }
}

#[test]
fn a_world_gets_another_name() {
    let rig = away(Rig::new());
    line(&rig, ARIA, 1, "Hi", &[Way::Desktop]);
    rig.tick(1000);
    let renamed = vec![listed_as("alpha/bryn", id(ARIA)), listed(BRYN)];
    rig.port.feed(Input::Listed(Ok(renamed)));
    let want = Notification {
        name: "alpha/bryn".to_owned(),
        ..told(ARIA, "Hi", 0, &[Way::Desktop])
    };
    assert_eq!(at(&rig, 2000), [want]);
}

#[test]
fn a_change_of_the_rules_during_the_wait() {
    let rig = away(Rig::new());
    line(&rig, ARIA, 1, "Hi", BELL);
    rig.tick(1000);
    rig.streams_changed(1);
    again(&rig, 1, "Hi", "main");
    assert_eq!(bodies(&rig, 2000), ["Hi"]);
}

#[test]
fn a_waiting_line_takes_its_new_streams() {
    let lines = [
        "output",
        "editor below main",
        "output as chat right of main",
    ];
    let rig = away(Rig::with_layout(&lines, &[]));
    rig.core.shows(vec![rig.main(ARIA)]);
    line(&rig, ARIA, 1, "Hi", BELL);
    rig.streams_changed(1);
    again(&rig, 1, "Hi", "chat");
    // The pane of `main` showed the line before, and does not show it now.
    rig.core.window_focus(true);
    assert_eq!(bodies(&rig, 2000), ["Hi"]);
}

#[test]
fn another_journal_drops_the_lines() {
    let rig = away(Rig::new());
    line(&rig, ARIA, 1, "Hi", BELL);
    rig.reset_to("another", 0);
    assert_eq!(bodies(&rig, 2000), none());
}

#[test]
fn an_older_copy_of_the_journal_drops_the_lines_after_its_end() {
    let rig = away(Rig::new());
    line(&rig, ARIA, 1, "L1", BELL);
    line(&rig, ARIA, 2, "L2", BELL);
    rig.reset(1);
    again(&rig, 1, "L1", "main");
    assert_eq!(bodies(&rig, 2000), ["L1"]);
}

#[test]
fn a_world_that_comes_back_keeps_its_time() {
    let rig = away(Rig::new());
    line(&rig, ARIA, 1, "L1", BELL);
    assert_eq!(bodies(&rig, 2000), ["L1"]);
    rig.list(&[BRYN]);
    rig.tick(3000);
    rig.list(&[ARIA, BRYN]);
    line(&rig, ARIA, 2, "L2", BELL);
    assert_eq!(bodies(&rig, 11_999), none());
    assert_eq!(bodies(&rig, 12_000), ["L2"]);
}

#[test]
fn a_world_gets_another_id() {
    let rig = away(Rig::new());
    line(&rig, ARIA, 1, "L1", BELL);
    assert_eq!(bodies(&rig, 2000), ["L1"]);
    line(&rig, ARIA, 2, "L2", BELL);
    // After a Reset, the server can give the name of a world to another id.
    rig.reset(2);
    let moved = || vec![listed_as(ARIA, other_id(ARIA)), listed(BRYN)];
    rig.port.feed(Input::Listed(Ok(moved())));
    rig.port.feed(Input::Listed(Ok(moved())));
    again_as(&rig, other_id(ARIA), 2, "L2");
    assert_eq!(at(&rig, 11_999), []);
    let want = Notification {
        world: other_id(ARIA),
        ..told(ARIA, "L2", 0, BELL)
    };
    assert_eq!(at(&rig, 12_000), [want]);
}

/// The line `text` of the world `world` with the name `alpha/aria`, as a replay gives it.
fn again_as(rig: &Rig, world: WorldId, seq: u64, text: &str) {
    rig.give_event(Event {
        world_id: world.to_string(),
        ..game_line(ARIA, seq, text)
    });
}

#[test]
fn a_clock_that_goes_back() {
    let rig = away(Rig::new());
    rig.tick(50_000);
    line(&rig, ARIA, 1, "L1", BELL);
    assert_eq!(bodies(&rig, 1000), none());
    assert_eq!(bodies(&rig, 3000), ["L1"]);
    line(&rig, ARIA, 2, "L2", BELL);
    assert_eq!(bodies(&rig, 0), none());
    assert_eq!(bodies(&rig, 9999), none());
    assert_eq!(bodies(&rig, 10_000), ["L2"]);
}

#[test]
fn a_line_during_a_load() {
    let rig = away(Rig::new());
    rig.reset(3);
    line(&rig, ARIA, 1, "Hi", BELL);
    assert_eq!(bodies(&rig, 4999), none());
    // The timer of the client has nothing to wait for, so it does not run again and again.
    assert_eq!(rig.port.next_end(), None);
    rig.tick(5000);
    line(&rig, ARIA, 3, "last", &[]);
    assert_eq!(bodies(&rig, 5000), ["Hi"]);
}

/// The info notice of the statusline.
fn status(rig: &Rig) -> Option<NoticeInfo> {
    rig.snapshot().status
}

/// The info lines of `pane`, oldest first.
fn info_lines(rig: &Rig, pane: PaneId) -> Vec<String> {
    let lines = rig.core.lines(pane, None, 1000).lines.into_iter();
    lines
        .filter(|line| line.kind == LineKind::Notice(Level::Info))
        .map(|line| line.text)
        .collect()
}

#[test]
fn a_notice_of_another_world() {
    let rig = away(Rig::new());
    rig.focus(BRYN);
    line(&rig, ARIA, 1, "Bob pages: hi", NOTICE);
    rig.tick(2000);
    let want = Some(notice(Level::Info, "alpha/aria: Bob pages: hi"));
    assert_eq!(status(&rig), want);
    rig.focus(ARIA);
    rig.tick(6999);
    assert_eq!(status(&rig), want);
    rig.tick(7000);
    assert_eq!(status(&rig), None);
}

/// A core whose layout has an output for the notices.
fn with_notices() -> Rig {
    let lines = [
        "output",
        "editor below main",
        "output as notices right of main",
    ];
    away(Rig::with_layout(&lines, &[]))
}

#[test]
fn a_layout_with_an_output_for_the_notices() {
    let rig = with_notices();
    rig.focus(BRYN);
    line(&rig, ARIA, 1, "Bob pages: hi", NOTICE);
    rig.tick(2000);
    rig.focus(ARIA);
    assert_eq!(info_lines(&rig, rig.pane("notices")), ["Bob pages: hi"]);
    assert_eq!(rig.notices(ARIA, Level::Info), none());
}

/// Checks that a notification with the way `notice` shows in the statusline of `rig`, and adds no
/// line to the pane of `main`.
fn only_in_the_statusline(rig: &Rig) {
    line(rig, ARIA, 1, "Bob pages: hi", NOTICE);
    rig.tick(2000);
    assert_eq!(rig.notices(ARIA, Level::Info), none());
    let want = notice(Level::Info, "alpha/aria: Bob pages: hi");
    assert_eq!(status(rig), Some(want));
}

#[test]
fn a_layout_with_no_output_for_the_notices() {
    only_in_the_statusline(&away(Rig::with_layout(PLAIN, &[])));
}

#[test]
fn an_output_that_shows_each_stream() {
    let outputs: &[(&str, &[&str], &[&str])] = &[("main", &["*"], &[])];
    only_in_the_statusline(&away(Rig::with_layout(PLAIN, outputs)));
}

#[test]
fn the_line_of_a_notice_after_a_reset() {
    let rig = with_notices();
    line(&rig, ARIA, 1, "Bob pages: hi", NOTICE);
    rig.tick(2000);
    rig.reset(0);
    assert_eq!(info_lines(&rig, rig.pane("notices")), ["Bob pages: hi"]);
    assert_eq!(rig.notices(ARIA, Level::Info), none());
}
