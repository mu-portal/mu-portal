//! The bytes that the terminal client writes for a notification.

use mu_client::ClientEvent;
use mu_proto::{Event, Way};
use mu_tui::notify::Desktop;
use mu_tui::probe::Outcome;
use support::{Client, Effect, Msg, clocked, game_event, reset_to, update};
use termina::Event as TermEvent;

mod support;

const ARIA: &str = "alpha/aria";

/// A client whose terminal knows `desktop`, and whose window has no focus.
fn away(desktop: Desktop) -> Client {
    away_from(ARIA, desktop)
}

/// The client of [`away`], whose one world has the name `world`.
fn away_from(world: &str, desktop: Desktop) -> Client {
    let mut client = clocked(Client::new([world.to_owned()]));
    let outcome = Outcome {
        complete: true,
        measured: true,
        desktop,
        ..Outcome::default()
    };
    update(&mut client, Msg::Probe(outcome));
    update(&mut client, Msg::Client(reset_to(0, 0)));
    update(&mut client, Msg::Terminal(TermEvent::FocusOut));
    client
}

/// The game sends the line `text` with the number `seq`, and it notifies in the way `way`.
fn line(client: &mut Client, seq: u64, text: &str, way: Way) {
    line_of(ARIA, client, seq, text, way);
}

/// The [`line`] of the world `world`.
fn line_of(world: &str, client: &mut Client, seq: u64, text: &str, way: Way) {
    let ClientEvent::Event(event) = game_event(world, text, &["main"]) else {
        unreachable!("a game event is an event");
    };
    let event = Event {
        seq,
        ways: vec![way.into()],
        ..event
    };
    update(client, Msg::Client(ClientEvent::Event(event)));
}

/// What the client writes for the notifications at the time `now`.
fn written(client: &mut Client, now: i64) -> Vec<Vec<u8>> {
    let effects = update(client, Msg::Tick(now)).into_iter();
    effects
        .filter_map(|effect| match effect {
            Effect::Notify(bytes) => Some(bytes),
            _ => None,
        })
        .collect()
}

#[test]
fn the_sequence_osc_99() {
    let mut client = away(Desktop::Osc99);
    line(&mut client, 1, "Hi Aria", Way::WAY_DESKTOP);
    assert_eq!(
        written(&mut client, 2000),
        [b"\x1b]99;i=mu1:d=0:e=1:p=title;YWxwaGEvYXJpYQ==\x1b\\\
           \x1b]99;i=mu1:d=1:e=1:p=body;SGkgQXJpYQ==\x1b\\"]
    );
}

#[test]
fn the_sequence_osc_9() {
    let mut client = away(Desktop::Osc9);
    line(&mut client, 1, "4;1;50", Way::WAY_DESKTOP);
    assert_eq!(
        written(&mut client, 2000),
        [b"\x1b]9;alpha/aria: 4;1;50\x1b\\"]
    );
}

#[test]
fn a_bad_name_from_the_server_does_not_end_the_sequence() {
    let name = "alpha/aria\x1b\\\x07\u{9c}\x1b]52;c;eA==";
    let mut client = away_from(name, Desktop::Osc9);
    line_of(name, &mut client, 1, "Hi", Way::WAY_DESKTOP);
    assert_eq!(
        written(&mut client, 2000),
        [b"\x1b]9;alpha/aria\\]52;c;eA==: Hi\x1b\\"]
    );
}

#[test]
fn a_bad_name_from_the_server_is_no_command_of_osc_9() {
    for name in ["4;1;50", "\x1b4;1;50"] {
        let mut client = away_from(name, Desktop::Osc9);
        line_of(name, &mut client, 1, "Hi", Way::WAY_DESKTOP);
        assert_eq!(written(&mut client, 2000), [b"\x1b]9;Hi\x1b\\"]);
    }
}

#[test]
fn a_bad_name_from_the_server_has_no_hidden_character() {
    let name = "alpha/\u{202e}ar\x1bia";
    for (desktop, want) in [
        (Desktop::Osc9, b"\x1b]9;alpha/aria: Hi\x1b\\".as_slice()),
        (
            Desktop::Osc99,
            b"\x1b]99;i=mu1:d=0:e=1:p=title;YWxwaGEvYXJpYQ==\x1b\\\
              \x1b]99;i=mu1:d=1:e=1:p=body;SGk=\x1b\\",
        ),
    ] {
        let mut client = away_from(name, desktop);
        line_of(name, &mut client, 1, "Hi", Way::WAY_DESKTOP);
        assert_eq!(written(&mut client, 2000), [want]);
    }
}

#[test]
fn a_second_id() {
    let mut client = away(Desktop::Osc99);
    line(&mut client, 1, "Hi Aria", Way::WAY_DESKTOP);
    written(&mut client, 2000);
    line(&mut client, 2, "Hi Aria", Way::WAY_DESKTOP);
    assert_eq!(
        written(&mut client, 12_000),
        [b"\x1b]99;i=mu2:d=0:e=1:p=title;YWxwaGEvYXJpYQ==\x1b\\\
           \x1b]99;i=mu2:d=1:e=1:p=body;SGkgQXJpYQ==\x1b\\"]
    );
}

#[test]
fn one_bell_for_several_lines() {
    let mut client = away(Desktop::Osc99);
    for seq in 1..=4 {
        line(&mut client, seq, "Hi Aria", Way::WAY_BELL);
    }
    assert_eq!(written(&mut client, 2000), [b"\x07"]);
}
