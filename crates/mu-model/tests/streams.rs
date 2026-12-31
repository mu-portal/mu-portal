//! The names of the streams that the core keeps for the clients.

mod support;

use mu_config::stream::StreamName;
use mu_model::StatePart;
use support::{ARIA, BRYN, Rig, parts};

#[test]
fn the_snapshot_names_each_stream_seen_with_no_internal_one() {
    let rig = Rig::new();
    rig.line_in(ARIA, "[Public] Bob: hi", &["chan-public"]);
    rig.line_in(ARIA, "Alice, Bob", &["__player_names"]);
    rig.line_in(ARIA, "[Public] Bob: ho", &["chan-public", "pages"]);
    assert_eq!(rig.snapshot().streams, ["chan-public", "pages"]);
}

#[test]
fn the_stream_seen_longest_ago_goes() {
    let rig = Rig::new();
    for number in 0..64 {
        rig.line_in(ARIA, "x", &[&format!("s{number}")]);
    }
    rig.line_in(ARIA, "x", &["s0"]);
    rig.line_in(ARIA, "x", &["new"]);
    let streams = rig.snapshot().streams;
    assert_eq!(streams.len(), 64);
    let held = |name: &str| streams.iter().any(|each| each == name);
    assert_eq!((held("s0"), held("s1"), held("new")), (true, false, true));
}

/// The sets of the current world as texts.
fn sets(rig: &Rig) -> Vec<String> {
    rig.core
        .stream_sets()
        .iter()
        .map(|set| {
            let names: Vec<&str> = set.iter().map(StreamName::as_str).collect();
            names.join(" ")
        })
        .collect()
}

#[test]
fn the_sets_of_the_current_world_are_kept() {
    let rig = Rig::new();
    rig.list(&[ARIA, BRYN]);
    rig.focus(ARIA);
    rig.line_in(ARIA, "x", &["pages", "main"]);
    rig.line_in(BRYN, "x", &["chan-ooc"]);
    rig.line_in(ARIA, "x", &["main", "pages"]);
    assert_eq!(sets(&rig), ["main pages"]);
}

#[test]
fn the_oldest_set_of_streams_goes() {
    let rig = Rig::new();
    rig.list(&[ARIA]);
    rig.focus(ARIA);
    let see = |name: &str| rig.line_in(ARIA, "x", &[name]);
    see("old");
    see("again");
    for number in 0..254 {
        see(&format!("s{number}"));
    }
    see("again");
    let held = |name: &str| sets(&rig).iter().any(|each| each == name);
    assert!(held("old"), "254 newer sets and one seen again");
    see("new");
    assert_eq!((held("old"), held("again")), (false, true));
    // The next oldest set goes, and not the one that was seen again.
    see("newer");
    assert_eq!((held("again"), held("s0")), (true, false));
}

#[test]
fn an_internal_stream_is_in_no_set() {
    let rig = Rig::new();
    rig.list(&[ARIA]);
    rig.focus(ARIA);
    rig.line_in(ARIA, "Alice, Bob", &["__player_names"]);
    rig.line_in(ARIA, "x", &["pages", "__player_names"]);
    assert_eq!(sets(&rig), ["pages"]);
}

#[test]
fn a_new_set_of_the_current_world_is_a_change() {
    let rig = Rig::new();
    rig.list(&[ARIA]);
    rig.focus(ARIA);
    rig.line_in(ARIA, "x", &["a"]);
    rig.line_in(ARIA, "x", &["b"]);
    rig.changed();
    // No pane shows the line, and each of its warnings was given before.
    rig.line_in(ARIA, "x", &["a", "b"]);
    let new = rig.changed();
    rig.line_in(ARIA, "x", &["b", "a"]);
    assert_eq!(
        (new, rig.changed()),
        (vec![parts(&[StatePart::Streams])], vec![])
    );
}
