//! The unfinished line of a pane, such as a prompt: what ends it, and what a change says about it.

mod support;

use mu_model::{Changed, NewLines, PaneId, StatePart};
use mu_proto::{EventKind, Source};
use support::{ARIA, BRYN, Rig, event_of, login, sent_event};

const PROMPT: &str = "HP: 10>";

/// A core whose pane of `main` of `alpha/aria` has the unfinished line [`PROMPT`]. The output
/// `main` shows the streams `shown` and the notices, and the output `other` the stream `beside`.
fn with_prompt(shown: &[&str], beside: &str) -> Rig {
    let main = [shown, &["notices"]].concat();
    let rig = Rig::with_layout(
        &[
            "output",
            "editor below main",
            "output as other right of main",
        ],
        &[("main", &main, &[]), ("other", &[beside], &[])],
    );
    rig.prompt(ARIA, PROMPT);
    rig.take();
    rig
}

/// The texts of the newest line and of the unfinished line of the pane `id`.
fn bottom(rig: &Rig, id: PaneId) -> (Option<String>, Option<String>) {
    let mut page = rig.core.lines(id, None, 1);
    let newest = page.lines.pop().map(|line| line.text);
    (newest, page.unfinished.map(|line| line.text))
}

/// [`bottom`] of the pane of `main` of `alpha/aria`.
fn main_bottom(rig: &Rig) -> (Option<String>, Option<String>) {
    bottom(rig, rig.main(ARIA))
}

/// The bottom of a pane with the newest line `newest` and the prompt after it.
fn above_prompt(newest: &str) -> (Option<String>, Option<String>) {
    (Some(newest.to_owned()), Some(PROMPT.to_owned()))
}

fn disconnect(rig: &Rig, world: &str) {
    rig.next_event(event_of(
        world,
        EventKind::EVENT_KIND_DISCONNECTED,
        Source::SOURCE_SYSTEM,
        "disconnected",
    ));
}

/// The new lines of each change that waits.
fn new_lines(rig: &Rig) -> Vec<NewLines> {
    let changes = rig.changed().into_iter();
    changes
        .filter_map(|change| match change {
            Changed::Lines(new) => Some(new),
            Changed::Parts(_) => None,
        })
        .collect()
}

#[test]
fn a_notice_keeps_it() {
    let rig = with_prompt(&["main"], "sent");
    rig.send("/nosuch");
    assert_eq!(main_bottom(&rig), above_prompt("unknown command /nosuch"));
}

#[test]
fn a_line_of_the_system_keeps_it() {
    let rig = with_prompt(&["main"], "sent");
    rig.next_event(login(ARIA, "connect aria ****"));
    assert_eq!(main_bottom(&rig), above_prompt("connect aria ****"));
}

#[test]
fn an_anti_idle_line_keeps_it() {
    let rig = with_prompt(&["main", "sent"], "pages");
    rig.next_event(event_of(
        ARIA,
        EventKind::EVENT_KIND_INPUT,
        Source::SOURCE_SYSTEM,
        "@@",
    ));
    assert_eq!(main_bottom(&rig), above_prompt("> @@"));
}

#[test]
fn the_echo_in_the_same_pane_ends_it() {
    let rig = with_prompt(&["main", "sent"], "pages");
    rig.next_event(sent_event(ARIA, 0, "look"));
    assert_eq!(main_bottom(&rig), (Some("> look".to_owned()), None));
}

#[test]
fn the_echo_in_another_pane_keeps_it() {
    let rig = with_prompt(&["main"], "sent");
    rig.next_event(sent_event(ARIA, 0, "look"));
    assert_eq!(
        (main_bottom(&rig), bottom(&rig, rig.pane("other"))),
        (
            (None, Some(PROMPT.to_owned())),
            (Some("> look".to_owned()), None)
        )
    );
}

#[test]
fn a_line_of_a_script_ends_it() {
    let rig = with_prompt(&["main"], "sent");
    rig.next_event(event_of(
        ARIA,
        EventKind::EVENT_KIND_ECHO,
        Source::SOURCE_SCRIPT,
        "a line of a script",
    ));
    let line = Some("a line of a script".to_owned());
    assert_eq!(main_bottom(&rig), (line, None));
}

#[test]
fn a_disconnect_ends_it_in_each_pane() {
    let rig = with_prompt(&["main"], "chat");
    rig.event(ARIA, EventKind::EVENT_KIND_PROMPT, "chat>", &["chat"]);
    let panes = [rig.main(ARIA), rig.pane("other")];
    let before = panes.map(|pane| bottom(&rig, pane).1.is_some());
    rig.take();
    disconnect(&rig, ARIA);
    let changes = rig.changed();
    let named = panes.map(|pane| {
        changes.iter().any(|change| {
            matches!(change, Changed::Parts(parts) if parts.contains(&StatePart::Pane(pane)))
        })
    });
    let after = panes.map(|pane| bottom(&rig, pane).1);
    assert_eq!(
        (before, named, after),
        ([true, true], [true, true], [None, None])
    );
}

#[test]
fn a_connect_ends_it() {
    let rig = with_prompt(&["main"], "sent");
    rig.next_event(event_of(
        ARIA,
        EventKind::EVENT_KIND_CONNECTED,
        Source::SOURCE_SYSTEM,
        "connected",
    ));
    assert_eq!(main_bottom(&rig), (Some("connected".to_owned()), None));
}

#[test]
fn a_disconnect_of_another_world_keeps_it() {
    let rig = with_prompt(&["main"], "sent");
    disconnect(&rig, BRYN);
    assert_eq!(main_bottom(&rig), (None, Some(PROMPT.to_owned())));
}

#[test]
fn a_change_with_only_a_notice() {
    let rig = with_prompt(&["main"], "sent");
    rig.send("/nosuch");
    let new = new_lines(&rig).into_iter();
    let ends: Vec<_> = new
        .map(|new| (new.lines.len(), new.ends_unfinished))
        .collect();
    assert_eq!(ends, [(1, false)]);
}

#[test]
fn a_change_with_a_game_line_and_a_line_of_the_system() {
    let rig = with_prompt(&["main"], "sent");
    rig.line(ARIA, "a line");
    rig.next_event(login(ARIA, "connect aria ****"));
    let new = new_lines(&rig).into_iter();
    let ends: Vec<_> = new
        .map(|new| (new.lines.len(), new.ends_unfinished))
        .collect();
    assert_eq!(ends, [(2, true)]);
}
