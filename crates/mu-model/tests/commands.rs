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
fn a_line_goes_to_the_world_of_its_editor() {
    let rig = Rig::new();
    rig.focus(BRYN);
    assert_eq!(rig.send_for(Some(ARIA), "look"), Sent::Taken);
    let sent = support::send_of(&rig.take().0).map(|send| Send::world(&send).to_owned());
    assert_eq!(
        (sent.as_deref(), rig.core.history(BRYN.to_owned())),
        (Some(ARIA), vec![])
    );
}

#[test]
fn a_line_of_a_world_that_left_the_list_is_refused() {
    let rig = Rig::new();
    rig.list(&[BRYN]);
    assert_eq!(
        (rig.send_for(Some(ARIA), "look"), rig.alert()),
        (
            Sent::Refused,
            Some(notice(
                Level::Warning,
                "no world is named alpha/aria, so the line goes nowhere"
            ))
        )
    );
}

#[test]
fn a_command_with_no_world_is_for_the_world_of_its_editor() {
    let rig = Rig::new();
    rig.focus(BRYN);
    rig.take();
    assert_eq!(rig.send_for(Some(ARIA), "/world-connect"), Sent::Taken);
    let world = ARIA.to_owned();
    assert_eq!(rig.take().0, [Effect::Connect { world }]);
}

#[test]
fn a_shared_command_runs() {
    let rig = Rig::new();
    assert_eq!(
        (
            rig.send("/world-switch beta/bryn"),
            rig.snapshot().focus.as_deref()
        ),
        (Sent::Taken, Some(BRYN))
    );
}

#[test]
fn an_unknown_command_is_refused() {
    let rig = Rig::new();
    assert_eq!(
        (rig.send("/nosuch"), rig.alert()),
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
    let alert = rig.alert().expect("a warning");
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
        (rig.send("/scroll-top 3"), rig.alert()),
        (
            Sent::Refused,
            Some(notice(Level::Warning, "/scroll-top takes no argument"))
        )
    );
}

#[test]
fn two_words_are_no_entry_name() {
    let rig = Rig::new();
    assert_eq!(
        (rig.send("/block hide main"), rig.alert()),
        (
            Sent::Refused,
            Some(notice(Level::Warning, "unknown command /block"))
        )
    );
}

#[test]
fn an_old_name_with_a_word_after_it_is_unknown() {
    let rig = with_entries(&["search-open"]);
    assert_eq!(
        (rig.send("/search open door"), rig.alert()),
        (
            Sent::Refused,
            Some(notice(Level::Warning, "unknown command /search"))
        )
    );
}

#[test]
fn an_entry_of_another_client_is_unknown() {
    let rig = Rig::new();
    assert_eq!(
        (rig.send("/scroll-top"), rig.alert()),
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
        ["editor-next", "world-next"]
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
    assert_eq!(matches(&rig, "/world-switch", 14), None);
}

#[test]
fn entries_that_come_twice_match_once() {
    let rig = with_entries(&["scroll-top"]);
    rig.core.add_entries(vec![EntryInfo {
        name: "scroll-top".to_owned(),
        arg: None,
        no_command: None,
    }]);
    assert_eq!(
        matches(&rig, "/scroll-top", 11),
        Some(vec!["scroll-top".to_owned()])
    );
}

#[test]
fn a_client_cannot_hide_a_shared_command() {
    let rig = Rig::new();
    rig.core.add_entries(vec![EntryInfo {
        name: "world-next".to_owned(),
        arg: None,
        no_command: Some("it is a key".to_owned()),
    }]);
    assert_eq!(
        (
            matches(&rig, "/world-next", 11),
            rig.send("/world-next"),
            rig.snapshot().focus.as_deref()
        ),
        (Some(vec!["world-next".to_owned()]), Sent::Taken, Some(BRYN))
    );
}
