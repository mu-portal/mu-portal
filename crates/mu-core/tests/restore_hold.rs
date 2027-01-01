//! The hold of a portal that waits for a restore of its journal, and the server handlers after
//! a restore.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use mu_core::{
    Chain, EventKind, FileJournal, Journal, NewEvent, Note, NoteKind, Portal, PortalError,
    SCRIPTS_APPLIED, Seq, Source, WorldState,
};

use support::*;

mod support;

const PW: &str = "s3cret-pw";

fn memory() -> Arc<dyn Journal> {
    Arc::new(mu_core::MemoryJournal::new(mu_core::journal::DEFAULT_CAPACITY).unwrap())
}

#[tokio::test(start_paused = true)]
async fn a_held_portal_refuses_a_connect() {
    let (aria, game) = world("alpha/aria", PW);
    let portal = Portal::start_held(memory(), vec![aria], Vec::new());
    portal.connect_at_start().await;
    assert_eq!(
        portal.connect(&world_name("alpha/aria")).await,
        Err(PortalError::WaitsForRestore)
    );
    assert_eq!(
        portal
            .state(&world_name("alpha/aria"))
            .unwrap()
            .borrow()
            .state,
        WorldState::Disconnected
    );
    assert_eq!(game.lines(), Vec::<String>::new());
}

#[tokio::test(start_paused = true)]
async fn a_held_portal_skips_an_autoconnect_add() {
    let (aria, game) = world("alpha/aria", PW);
    let portal = Portal::start_held(memory(), Vec::new(), Vec::new());
    assert_eq!(portal.add(aria).await, Ok(()));
    assert_eq!(
        portal
            .state(&world_name("alpha/aria"))
            .unwrap()
            .borrow()
            .state,
        WorldState::Disconnected
    );
    assert_eq!(game.lines(), Vec::<String>::new());
}

#[tokio::test(start_paused = true)]
async fn release_connects_the_autoconnect_worlds() {
    let (aria, game) = world("alpha/aria", PW);
    let portal = Portal::start_held(memory(), vec![aria], Vec::new());
    portal.connect_at_start().await;
    portal.release(portal.take_restore().unwrap()).await;
    assert!(!portal.is_held());
    wait_event(&portal, |event| event.text == "Welcome, aria.").await;
    game.wait_for_connects(1).await;
}

#[tokio::test(start_paused = true)]
async fn the_worlds_to_connect_are_unknown_until_the_release_finds_them() {
    let (aria, _game) = world("alpha/aria", PW);
    let portal = Portal::start_held(memory(), vec![aria], Vec::new());
    portal.connect_at_start().await;
    assert_eq!(portal.to_connect(), None);
    let release = portal.release(portal.take_restore().unwrap());
    assert!(!portal.is_held());
    assert_eq!(portal.to_connect(), None);
    release.await;
    assert_eq!(portal.to_connect(), Some(BTreeSet::new()));
}

#[tokio::test(start_paused = true)]
async fn a_held_session_records_nothing() {
    let (aria, _game) = world("alpha/aria", PW);
    let note = || Note::Error {
        kind: NoteKind::Load,
        text: "boom.lua: it does not load".to_owned(),
    };
    let aria = aria.with_notes(vec![note()]);
    let portal = Portal::start_held(memory(), vec![aria], Vec::new());
    let world = world_name("alpha/aria");
    portal
        .set_hooks(&world, Some(Vec::new()), vec![note()], true)
        .unwrap();
    idle(&portal).await;
    assert_eq!(portal.journal().last(), Seq(0));
    portal.release(portal.take_restore().unwrap()).await;
    let errors = |portal: &Portal| {
        events(portal)
            .iter()
            .filter(|event| event.text.contains("boom.lua"))
            .count()
    };
    wait_event(&portal, |event| event.text == "Welcome, aria.").await;
    assert_eq!(errors(&portal), 2);
    assert!(
        events(&portal)
            .iter()
            .all(|event| event.text != SCRIPTS_APPLIED)
    );
}

fn new_event(text: &str) -> NewEvent {
    NewEvent {
        world: world_name("alpha/aria"),
        kind: EventKind::Line,
        source: Source::Game,
        text: text.to_owned(),
        depth: 0,
        metadata: mu_core::Metadata::default(),
        streams: mu_config::stream::Streams::main(),
        ways: mu_config::Ways::NONE,
    }
}

/// A file journal with `count` events and its directory.
fn file_journal(count: u64) -> (tempfile::TempDir, FileJournal) {
    let dir = tempfile::tempdir().unwrap();
    let journal = FileJournal::open(&dir.path().join("j.db")).unwrap();
    for i in 1..=count {
        journal.append(&new_event(&i.to_string())).unwrap();
    }
    (dir, journal)
}

#[tokio::test]
async fn server_handlers_go_on_after_a_restore() {
    let (_source_dir, source) = file_journal(2);
    let head = source.head().unwrap();
    let stored = source.stored(Seq(1), 10).unwrap();
    let (_dir, target) = file_journal(0);
    let target: Arc<dyn Journal> = Arc::new(target);
    let seen = Arc::new(Mutex::new(Vec::new()));
    let handler = on({
        let seen = Arc::clone(&seen);
        move |event| {
            seen.lock().unwrap().push(event.seq);
            Vec::new()
        }
    });
    let portal = Portal::start(Arc::clone(&target), Vec::new(), vec![handler]);
    {
        let mut restore = target.restore(&head, Chain::V3).unwrap();
        for row in &stored {
            restore.event(row).unwrap();
        }
        restore.finish().unwrap();
    }
    target.append(&new_event("3")).unwrap();
    idle(&portal).await;
    assert_eq!(*seen.lock().unwrap(), [Seq(3)]);
}
