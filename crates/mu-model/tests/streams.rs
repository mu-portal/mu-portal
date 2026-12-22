//! The names of the streams that the core keeps for the clients.

mod support;

use support::{ARIA, Rig};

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
