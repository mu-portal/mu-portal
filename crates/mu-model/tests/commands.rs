//! The texts that run a command or go to a world, and the matches of a command.

mod support;

use mu_client::Send;
use mu_config::Kind;
use mu_model::{Effect, EntryCall, EntryInfo, Input, Level, Sent, Setup};
use support::{ARIA, BRYN, Rig, notice};

/// A core whose client has the commands `names`, with no argument.
fn with_entries(names: &[&str]) -> Rig {
    let rig = Rig::new();
    let entries = names.iter().map(|name| EntryInfo {
        name: (*name).to_owned(),
        arg: None,
        no_command: None,
    });
    rig.core.add_entries(entries.collect());
    rig
}

/// The texts of the matches of `text` with the cursor at `cursor`.
fn matches(rig: &Rig, text: &str, cursor: u32) -> Option<Vec<String>> {
    let matches = rig.core.matches(text.to_owned(), cursor)?;
    Some(matches.found.into_iter().map(|each| each.text).collect())
}

#[test]
fn a_line_goes_to_the_world_in_focus() {
    let rig = Rig::new();
    assert_eq!(rig.send("look"), Sent::Taken);
    let sends: Vec<(String, String)> = rig
        .take()
        .0
        .iter()
        .filter_map(|effect| match effect {
            Effect::Send(send) => Some((Send::world(send).to_owned(), send.text().to_owned())),
            _ => None,
        })
        .collect();
    assert_eq!(sends, [(ARIA.to_owned(), "look".to_owned())]);
    assert_eq!(rig.core.history(ARIA.to_owned()), ["look"]);
}

#[test]
fn a_shared_command_runs() {
    let rig = Rig::new();
    assert_eq!(
        (
            rig.send("/focus beta/bryn"),
            rig.snapshot().focus.as_deref()
        ),
        (Sent::Taken, Some(BRYN))
    );
}

#[test]
fn an_unknown_command_is_refused() {
    let rig = Rig::new();
    assert_eq!(
        (rig.send("/nosuch"), rig.snapshot().alert),
        (
            Sent::Refused,
            Some(notice(Level::Warning, "unknown command /nosuch"))
        )
    );
}

#[test]
fn a_line_with_no_world_is_refused() {
    let rig = Rig::of(Setup::new(Kind::Tui, "laptop".to_owned()));
    rig.port.feed(Input::Listed(Ok(Vec::new())));
    let sent = rig.send("look");
    let alert = rig.snapshot().alert.expect("a warning");
    assert_eq!((sent, alert.level), (Sent::Refused, Level::Warning));
    assert!(alert.text.contains("the line goes nowhere"), "{alert:?}");
}

#[test]
fn an_entry_of_the_client_comes_back() {
    let rig = with_entries(&["scroll-top"]);
    let call = EntryCall {
        name: "scroll-top".to_owned(),
        arg: None,
    };
    assert_eq!(rig.send("/scroll-top"), Sent::Entry(call));
}

#[test]
fn an_entry_of_the_client_takes_no_argument() {
    let rig = with_entries(&["scroll-top"]);
    assert_eq!(
        (rig.send("/scroll-top 3"), rig.snapshot().alert),
        (
            Sent::Refused,
            Some(notice(Level::Warning, "/scroll-top takes no argument"))
        )
    );
}

#[test]
fn an_entry_of_another_client_is_unknown() {
    let rig = Rig::new();
    assert_eq!(
        (rig.send("/scroll-top"), rig.snapshot().alert),
        (
            Sent::Refused,
            Some(notice(Level::Warning, "unknown command /scroll-top"))
        )
    );
}

#[test]
fn the_matches_hold_both_tables() {
    let rig = with_entries(&["editor-next"]);
    let found = matches(&rig, "/next", 5).expect("matches");
    assert!(
        ["editor-next", "focus-next"]
            .iter()
            .all(|name| found.iter().any(|each| each == name)),
        "{found:?}"
    );
}

#[test]
fn a_cursor_inside_a_character_gives_no_matches() {
    let rig = Rig::new();
    assert_eq!(matches(&rig, "/é", 2), None);
}

#[test]
fn a_cursor_past_the_end_gives_no_matches() {
    let rig = Rig::new();
    assert_eq!(matches(&rig, "/focus", 7), None);
}
