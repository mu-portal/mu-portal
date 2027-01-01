//! The rules of the state, with the clock of the test, and what the file keeps.

use std::os::unix::fs::PermissionsExt as _;

use mu_config::stream::Streams;
use mu_core::{EventKind, MemoryJournal, NewEvent, Source};
use mu_proto as proto;
use proto::__buffa::oneof::report_presence_request::Current;

use super::*;
use crate::test_api::Logs;

const ARIA: &str = "alpha/aria";
const BRYN: &str = "beta/bryn";
/// An id that no world of a rig has.
const NO_WORLD: &str = "01JG3ZK0A1B2C3D4E5F6G7H8J9";

/// 14:02:10 on a day of 2026, in milliseconds since the Unix epoch.
const NOW: i64 = 1_798_034_530_000;

fn world(name: &str) -> WorldName {
    name.parse().unwrap()
}

fn stream(name: &str) -> StreamName {
    StreamName::new(name).unwrap()
}

/// The id of the device `name` of a rig.
fn device(name: &str) -> DeviceId {
    let last = match name {
        "desk" => 'A',
        "laptop" => 'B',
        "attic" => 'C',
        other => panic!("{other} is no device of a rig"),
    };
    DeviceId::parse(&format!("01JG3ZK0A1B2C3D4E5F6G7H8J{last}")).unwrap()
}

/// The surface `default` of the device `device` of a rig, or its surface `chat`.
fn surface(device: DeviceId, is_chat: bool) -> SurfaceKey {
    let last = if is_chat { 'E' } else { 'D' };
    let id = SurfaceId::parse(&format!("01JG3ZK0A1B2C3D4E5F6G7H8J{last}"));
    (device, id.unwrap())
}

/// A journal with `count` events.
fn journal(count: usize) -> MemoryJournal {
    let journal = MemoryJournal::new(16).unwrap();
    for _ in 0..count {
        let event = NewEvent {
            world: world(ARIA),
            kind: EventKind::Line,
            source: Source::Game,
            text: "a line".to_owned(),
            depth: 0,
            metadata: mu_core::Metadata::default(),
            streams: Streams::main(),
            ways: mu_config::Ways::NONE,
        };
        journal.append(&event).unwrap();
    }
    journal
}

/// A presence on a server with the worlds `alpha/aria`, `alpha/ann` and `beta/bryn`, unless a test
/// removes one.
struct Rig {
    presence: Arc<Presence>,
    journal: MemoryJournal,
    worlds: Vec<WorldName>,
}

impl Rig {
    fn new(events: usize) -> Self {
        let journal = journal(events);
        Self {
            presence: Arc::new(Presence::in_memory(&journal)),
            journal,
            worlds: [ARIA, "alpha/ann", BRYN].map(world).to_vec(),
        }
    }

    /// The last current world that a start of `surface` at the time `now_ms` gives.
    fn start(&self, surface: SurfaceKey, now_ms: i64) -> Option<Ulid> {
        self.presence
            .start_surface(surface, now_ms, &self.journal, || true)
    }

    fn known<T>(&self, now_ms: i64, take: impl FnOnce(&Known<'_>) -> T) -> T {
        take(&Known {
            now_ms,
            journal: &self.journal,
            id_of: &|world| self.worlds.contains(world).then(|| self.id(world.as_str())),
        })
    }

    /// The id that the journal of the rig holds for the world `name`.
    fn id(&self, name: &str) -> Ulid {
        self.journal.world_id(&world(name)).unwrap()
    }

    /// The world `name` as an answer gives it.
    fn named(&self, name: &str) -> Named {
        Named {
            name: world(name),
            id: self.id(name),
        }
    }

    /// Gives the world `old` the name `new`, as the server does: first in the journal.
    fn rename(&self, old: &str, new: &str) {
        self.journal.rename_world(&world(old), &world(new)).unwrap();
        self.presence.rename();
    }

    /// A report of the journal of the rig with the positions of `alpha/aria`.
    fn report(&self, positions: &[(&str, u64)]) -> Report {
        self.report_of(positions.iter().map(|(name, seq)| (ARIA, *name, *seq)))
    }

    fn report_of<'a>(
        &self,
        positions: impl IntoIterator<Item = (&'a str, &'a str, u64)>,
    ) -> Report {
        Report {
            journal: Some(self.journal.journal_id()),
            used_ago_ms: 0,
            current_world: None,
            positions: positions
                .into_iter()
                .map(|(world_name, name, seq)| (world(world_name), stream(name), seq))
                .collect(),
        }
    }

    /// The report that the server makes of `request`, with one read of the names of its list.
    fn read(&self, request: proto::ReportPresenceRequest) -> Report {
        let names = self.worlds.iter();
        let names = names.map(|name| (self.id(name.as_str()), name.clone()));
        api::report_of(request, &names.collect())
    }

    /// Attaches a client that runs the surface `default` of `device`.
    fn attach(&self, device: DeviceId, report: Report) -> Attached {
        self.attach_to(surface(device, false), report)
    }

    fn attach_to(&self, surface: SurfaceKey, report: Report) -> Attached {
        self.known(NOW, |known| {
            let attached = self.presence.attach(surface, report, known, || true);
            attached.unwrap()
        })
    }

    fn again(&self, client: &Attached, report: Report) {
        self.known(NOW, |known| client.report(report, known));
    }

    /// The part of the record of `device` that a reader gets.
    fn record(&self, device: DeviceId) -> Option<Seen> {
        self.presence.records(&self.journal).devices.remove(&device)
    }

    /// The part of the record of `surface` that a reader gets.
    fn surface_record(&self, surface: SurfaceKey) -> Option<SeenSurface> {
        let mut records = self.presence.records(&self.journal);
        records.surfaces.remove(&surface)
    }

    fn current_world(&self, device: DeviceId) -> Option<String> {
        let world = self.record(device).unwrap().current_world;
        world.map(|world| world.name.to_string())
    }

    /// The position of `owner` for the stream `name` of the world `world_name`.
    fn position(&self, owner: Owner, world_name: &str, name: &str) -> Option<u64> {
        let id = self.id(world_name);
        let mut inner = self.presence.lock();
        let streams = inner.positions_of(owner)?.get(&id)?;
        streams.get(&stream(name)).map(|position| position.seq)
    }

    fn person(&self, name: &str) -> Option<u64> {
        self.position(Owner::Person, ARIA, name)
    }
}

/// A report with no position.
fn used(used_ago_ms: u64, current_world: &str) -> Report {
    Report {
        used_ago_ms,
        current_world: Some(world(current_world)),
        ..Report::default()
    }
}

#[test]
fn two_clients_of_one_device() {
    let (rig, desk) = (Rig::new(0), device("desk"));
    let first = rig.attach(desk, Report::default());
    let second = rig.attach(desk, Report::default());
    drop(first);
    assert!(rig.record(desk).unwrap().is_attached);
    drop(second);
    assert!(!rig.record(desk).unwrap().is_attached);
}

#[test]
fn the_client_that_was_used_last() {
    let (rig, desk) = (Rig::new(0), device("desk"));
    let _late = rig.attach(desk, used(5_000, ARIA));
    let _early = rig.attach(desk, used(60_000, BRYN));
    assert_eq!(rig.current_world(desk).as_deref(), Some(ARIA));
    assert_eq!(rig.record(desk).unwrap().last_used_ms, NOW - 5_000);
}

#[test]
fn the_client_that_was_used_last_leaves() {
    let (rig, desk) = (Rig::new(0), device("desk"));
    let late = rig.attach(desk, used(5_000, ARIA));
    let _early = rig.attach(desk, used(60_000, BRYN));
    drop(late);
    assert_eq!(rig.current_world(desk).as_deref(), Some(BRYN));
    assert_eq!(rig.record(desk).unwrap().last_used_ms, NOW - 5_000);
}

#[test]
fn a_device_that_left() {
    let (rig, desk) = (Rig::new(0), device("desk"));
    drop(rig.attach(desk, used(5_000, ARIA)));
    let left = Seen {
        is_attached: false,
        last_used_ms: NOW - 5_000,
        current_world: Some(rig.named(ARIA)),
    };
    assert_eq!(rig.record(desk), Some(left));
}

#[test]
fn a_client_with_a_wrong_clock() {
    let (rig, desk) = (Rig::new(0), device("desk"));
    // The report holds an age, so the clock of the client has no place in it.
    let _client = rig.attach(desk, used(10_000, ARIA));
    assert_eq!(rig.record(desk).unwrap().last_used_ms, NOW - 10_000);
}

#[test]
fn the_highest_age() {
    let (rig, desk) = (Rig::new(0), device("desk"));
    let client = rig.attach(desk, used(u64::MAX, ARIA));
    assert_eq!(rig.record(desk).unwrap().last_used_ms, 0);
    rig.again(&client, used(0, ARIA));
    assert_eq!(rig.record(desk).unwrap().last_used_ms, NOW);
}

#[test]
fn a_first_report_after_a_revoke() {
    let (rig, laptop) = (Rig::new(0), device("laptop"));
    let attached = rig.known(NOW, |known| {
        rig.presence
            .attach(surface(laptop, false), Report::default(), known, || false)
    });
    assert!(attached.is_none());
    let last = rig
        .presence
        .start_surface(surface(laptop, false), NOW, &rig.journal, || false);
    assert_eq!(last, None);
    assert_eq!(rig.surface_record(surface(laptop, false)), None);
    assert_eq!(rig.record(laptop), None);
}

#[test]
fn a_report_with_no_world_keeps_the_last_world() {
    let (rig, desk) = (Rig::new(0), device("desk"));
    let chat = surface(desk, true);
    let client = rig.attach_to(chat, used(5_000, ARIA));
    rig.again(&client, Report::default());
    let kept = SeenSurface {
        last_used_ms: NOW,
        current_world: Some(rig.named(ARIA)),
    };
    assert_eq!(rig.surface_record(chat), Some(kept));
    assert_eq!(rig.current_world(desk), None);
    let last = rig.start(chat, NOW + 1_000);
    assert_eq!(last, Some(rig.id(ARIA)));
}

#[test]
fn a_late_report_of_an_older_call_keeps_the_last_world() {
    let (rig, chat) = (Rig::new(0), surface(device("desk"), true));
    let older = rig.attach_to(chat, used(60_000, ARIA));
    let newer = rig.attach_to(chat, used(5_000, BRYN));
    rig.again(&older, used(0, ARIA));
    assert_eq!(rig.start(chat, NOW), Some(rig.id(BRYN)));
    drop(newer);
}

#[test]
fn an_abandoned_call_that_attaches_late_does_not_mute_the_live_call() {
    let (rig, chat) = (Rig::new(0), surface(device("desk"), true));
    let live = rig.attach_to(chat, used(5_000, ARIA));
    drop(rig.attach_to(chat, used(60_000, ARIA)));
    rig.again(&live, used(0, BRYN));
    assert_eq!(rig.start(chat, NOW), Some(rig.id(BRYN)));
}

#[test]
fn a_new_call_leaves_the_other_surfaces_of_the_device() {
    let (rig, desk) = (Rig::new(0), device("desk"));
    let [default, chat] = [false, true].map(|is_chat| surface(desk, is_chat));
    let first = rig.attach_to(default, used(5_000, ARIA));
    let _second = rig.attach_to(chat, used(5_000, ARIA));
    rig.again(&first, used(0, BRYN));
    assert_eq!(rig.start(default, NOW), Some(rig.id(BRYN)));
}

#[test]
fn a_new_surface_has_the_time_of_its_start() {
    let (rig, desk) = (Rig::new(0), device("desk"));
    let chat = surface(desk, true);
    assert_eq!(rig.start(chat, NOW), None);
    // The start of an idle client is no use of the surface.
    rig.start(chat, NOW + 1_000);
    let new = SeenSurface {
        last_used_ms: NOW,
        current_world: None,
    };
    assert_eq!(rig.surface_record(chat), Some(new));
    assert_eq!(rig.record(desk).unwrap().last_used_ms, NOW);
}

#[test]
fn a_removed_surface_leaves_the_device_and_its_positions() {
    let (rig, desk) = (Rig::new(50), device("desk"));
    let [default, chat] = [false, true].map(|is_chat| surface(desk, is_chat));
    drop(rig.attach_to(default, used(0, BRYN)));
    drop(rig.attach_to(chat, rig.report(&[("main", 10)])));
    rig.presence.remove_surface(chat);
    assert_eq!(rig.surface_record(chat), None);
    assert!(rig.surface_record(default).is_some());
    assert_eq!(rig.person("main"), Some(10));
    rig.presence.remove_device(desk);
    assert_eq!(rig.surface_record(default), None);
}

#[test]
fn an_unknown_current_world() {
    let (rig, desk) = (Rig::new(0), device("desk"));
    let client = rig.attach(desk, used(0, ARIA));
    assert_eq!(rig.current_world(desk).as_deref(), Some(ARIA));
    let report = proto::ReportPresenceRequest {
        current: Some(Current::CurrentWorldId(NO_WORLD.to_owned())),
        ..Default::default()
    };
    rig.again(&client, rig.read(report));
    assert_eq!(rig.current_world(desk), None);
    assert!(rig.record(desk).unwrap().is_attached);
}

#[test]
fn a_position_only_goes_forward() {
    let (rig, laptop) = (Rig::new(100), device("laptop"));
    let _desk = rig.attach(device("desk"), rig.report(&[("main", 100)]));
    let _laptop = rig.attach(laptop, rig.report(&[("main", 80)]));
    assert_eq!(rig.person("main"), Some(100));
    let laptop = Owner::Device(laptop);
    assert_eq!(rig.position(laptop, ARIA, "main"), Some(80));
}

#[test]
fn a_lower_report_of_one_device() {
    let (rig, desk) = (Rig::new(100), device("desk"));
    let client = rig.attach(desk, rig.report(&[("main", 100)]));
    rig.again(&client, rig.report(&[("main", 90)]));
    assert_eq!(rig.person("main"), Some(100));
    assert_eq!(rig.position(Owner::Device(desk), ARIA, "main"), Some(100));
}

#[test]
fn a_world_that_another_client_removed() {
    let mut rig = Rig::new(50);
    // The journal still holds the id of the removed world.
    rig.worlds.retain(|name| *name != world(BRYN));
    let position = |world_id: String| proto::ReadPosition {
        world_id,
        stream: "main".to_owned(),
        seq: 10,
        ..Default::default()
    };
    let ids = [
        NO_WORLD.to_owned(),
        rig.id(BRYN).to_string(),
        rig.id(ARIA).to_string(),
    ];
    let report = proto::ReportPresenceRequest {
        journal_id: rig.journal.journal_id().to_string(),
        current: Some(proto::NoCurrentWorld::default().into()),
        positions: ids.map(position).to_vec(),
        ..Default::default()
    };
    let _client = rig.attach(device("desk"), rig.read(report));
    assert_eq!(rig.person("main"), Some(10));
    let mut inner = rig.presence.lock();
    let worlds = inner.positions_of(Owner::Person).unwrap();
    assert_eq!(worlds.keys().collect::<Vec<_>>(), [&rig.id(ARIA)]);
}

#[test]
fn the_last_event_and_the_one_after_it() {
    let rig = Rig::new(50);
    let report = rig.report(&[("main", 50), ("chat", 51), ("pages", 0)]);
    let _client = rig.attach(device("desk"), report);
    assert_eq!(rig.person("main"), Some(50));
    assert_eq!(rig.person("chat"), None);
    assert_eq!(rig.person("pages"), None);
}

#[test]
fn a_report_about_another_journal() {
    let (rig, desk) = (Rig::new(50), device("desk"));
    let report = Report {
        journal: Some(journal(0).journal_id()),
        ..rig.report(&[("main", 10)])
    };
    let _client = rig.attach(desk, report);
    assert_eq!(rig.person("main"), None);
    assert!(rig.record(desk).unwrap().is_attached);
}

#[test]
fn the_257th_stream() {
    let (rig, desk) = (Rig::new(50), device("desk"));
    let names: Vec<String> = (0..=STREAMS_MAX).map(|each| format!("s{each}")).collect();
    let full: Vec<_> = names[..STREAMS_MAX]
        .iter()
        .map(|name| (name.as_str(), 10))
        .collect();
    let client = rig.attach(desk, rig.report(&full));
    rig.again(&client, rig.report(&[("s256", 20), ("s0", 20)]));
    for owner in [Owner::Person, Owner::Device(desk)] {
        assert_eq!(rig.position(owner, ARIA, "s256"), None, "{owner:?}");
        assert_eq!(rig.position(owner, ARIA, "s0"), Some(20), "{owner:?}");
    }
}

#[test]
fn a_rename_moves_the_positions() {
    let (rig, desk) = (Rig::new(50), device("desk"));
    let _client = rig.attach(desk, rig.report(&[("main", 10)]));
    rig.rename(ARIA, "alpha/ann");
    for owner in [Owner::Person, Owner::Device(desk)] {
        assert_eq!(rig.position(owner, "alpha/ann", "main"), Some(10));
        assert_eq!(rig.position(owner, ARIA, "main"), None);
    }
}

#[test]
fn a_rename_moves_the_current_world() {
    let (rig, desk, attic) = (Rig::new(0), device("desk"), device("attic"));
    let first = rig.attach(desk, used(0, ARIA));
    let _second = rig.attach(desk, used(5_000, ARIA));
    drop(rig.attach(attic, used(0, ARIA)));
    rig.rename(ARIA, "alpha/ann");
    assert_eq!(rig.current_world(attic).as_deref(), Some("alpha/ann"));
    assert_eq!(rig.current_world(desk).as_deref(), Some("alpha/ann"));
    // The record now takes the value of the other client, which sent no report since then.
    drop(first);
    assert_eq!(rig.current_world(desk).as_deref(), Some("alpha/ann"));
}

#[test]
fn a_rename_onto_old_positions() {
    let rig = Rig::new(50);
    let report = rig.report_of([
        (ARIA, "main", 10),
        ("alpha/ann", "main", 40),
        ("alpha/ann", "chat", 40),
    ]);
    let _client = rig.attach(device("desk"), report);
    rig.rename(ARIA, "alpha/ann");
    let person = |name| rig.position(Owner::Person, "alpha/ann", name);
    assert_eq!((person("main"), person("chat")), (Some(10), None));
}

/// A journal in memory that notes, at each read of its worlds, whether `presence` is locked.
struct Watched {
    journal: MemoryJournal,
    presence: Arc<Presence>,
    was_locked: std::sync::atomic::AtomicBool,
}

impl Journal for Watched {
    fn append(&self, event: &NewEvent) -> Result<mu_core::Event, mu_core::JournalError> {
        self.journal.append(event)
    }

    fn read(&self, from: Seq, limit: usize) -> Result<mu_core::Page, mu_core::JournalError> {
        self.journal.read(from, limit)
    }

    fn read_world(
        &self,
        world: &WorldName,
        from: Seq,
        limit: usize,
    ) -> Result<Vec<mu_core::Event>, mu_core::JournalError> {
        self.journal.read_world(world, from, limit)
    }

    fn search(
        &self,
        request: &mu_core::SearchRequest,
    ) -> Result<mu_core::SearchPage, mu_core::JournalError> {
        self.journal.search(request)
    }

    fn rename_world(&self, old: &WorldName, new: &WorldName) -> Result<(), mu_core::JournalError> {
        self.journal.rename_world(old, new)
    }

    fn world_id(&self, world: &WorldName) -> Result<Ulid, mu_core::JournalError> {
        self.journal.world_id(world)
    }

    fn worlds(&self) -> Result<BTreeMap<Ulid, WorldName>, mu_core::JournalError> {
        self.was_locked.store(
            self.presence.inner.try_lock().is_err(),
            std::sync::atomic::Ordering::SeqCst,
        );
        self.journal.worlds()
    }

    fn open(&self, from: Seq, limit: usize) -> Result<mu_core::Opened, mu_core::JournalError> {
        self.journal.open(from, limit)
    }

    fn set_streams(
        &self,
        world: &WorldName,
        change: &mu_core::StreamsChange,
    ) -> Result<(), mu_core::JournalError> {
        self.journal.set_streams(world, change)
    }

    fn stream_rules(
        &self,
        world: &WorldName,
    ) -> Result<Option<mu_core::Fingerprint>, mu_core::JournalError> {
        self.journal.stream_rules(world)
    }

    fn stream_versions(&self) -> &mu_core::StreamVersions {
        self.journal.stream_versions()
    }

    fn last(&self) -> Seq {
        self.journal.last()
    }

    fn journal_id(&self) -> Ulid {
        self.journal.journal_id()
    }
}

#[test]
fn a_snapshot_reads_the_names_under_its_lock() {
    let journal = journal(1);
    let presence = Arc::new(Presence::in_memory(&journal));
    let watched = Watched {
        journal,
        presence: Arc::clone(&presence),
        was_locked: std::sync::atomic::AtomicBool::new(false),
    };
    let snapshot = presence.snapshot(None, &watched);
    assert!(snapshot.is_whole);
    assert!(watched.was_locked.load(std::sync::atomic::Ordering::SeqCst));
}

/// A presence with a file in `dir` for `journal`, and what writes the file.
fn opened(dir: &std::path::Path, journal: &MemoryJournal) -> (Arc<Presence>, Saver) {
    let (presence, saver) = Presence::open(Some(dir.join("j.presence")), journal, None);
    (Arc::new(presence), saver.unwrap())
}

/// Writes each change of `presence`, and ends.
async fn saved(presence: &Presence, saver: Saver) {
    let done = CancellationToken::new();
    done.cancel();
    presence.save(saver, done).await;
}

#[tokio::test]
async fn a_presence_comes_back_after_an_open() {
    let dir = tempfile::tempdir().unwrap();
    let (mut rig, desk) = (Rig::new(50), device("desk"));
    let paired = device("laptop");
    let (presence, saver) = opened(dir.path(), &rig.journal);
    rig.presence = presence;
    drop(rig.attach(desk, used(5_000, ARIA)));
    drop(rig.attach(paired, rig.report(&[("main", 10), ("chat", 20)])));
    saved(&rig.presence, saver).await;

    let (presence, _) = opened(dir.path(), &rig.journal);
    rig.presence = presence;
    let left = Seen {
        is_attached: false,
        last_used_ms: NOW - 5_000,
        current_world: Some(rig.named(ARIA)),
    };
    assert_eq!(rig.record(desk), Some(left));
    for owner in [Owner::Person, Owner::Device(paired)] {
        assert_eq!(rig.position(owner, ARIA, "main"), Some(10));
        assert_eq!(rig.position(owner, ARIA, "chat"), Some(20));
    }
}

#[tokio::test]
async fn a_failed_write_is_tried_again() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("missing");
    let logs = Logs::default();
    let _here = tracing::dispatcher::set_default(&logs.dispatch());
    let mut rig = Rig::new(50);
    let (presence, saver) = opened(&missing, &rig.journal);
    rig.presence = presence;
    let client = rig.attach(device("desk"), rig.report(&[("main", 10)]));

    let done = CancellationToken::new();
    let steps = async {
        // The warning goes out after the write failed and its rows came back.
        let warned = async {
            while logs.with("cannot keep the presence").is_empty() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        };
        tokio::time::timeout(Duration::from_secs(20), warned)
            .await
            .expect("a warning");
        std::fs::create_dir(&missing).unwrap();
        rig.again(&client, rig.report(&[("chat", 20)]));
        done.cancel();
    };
    tokio::join!(rig.presence.save(saver, done.clone()), steps);

    assert_eq!(logs.with("cannot keep the presence").len(), 1);
    let (presence, _) = opened(&missing, &rig.journal);
    rig.presence = presence;
    assert_eq!(
        (rig.person("main"), rig.person("chat")),
        (Some(10), Some(20))
    );
}

#[tokio::test]
async fn a_locked_file_does_not_hold_up_the_stop() {
    let dir = tempfile::tempdir().unwrap();
    let mut rig = Rig::new(50);
    let (presence, saver) = opened(dir.path(), &rig.journal);
    rig.presence = presence;
    drop(rig.attach(device("desk"), rig.report(&[("main", 10)])));
    saved(&rig.presence, saver).await;

    let (presence, saver) = opened(dir.path(), &rig.journal);
    rig.presence = presence;
    drop(rig.attach(device("desk"), rig.report(&[("main", 20)])));
    let other = rusqlite::Connection::open(dir.path().join("j.presence")).unwrap();
    other.execute_batch("BEGIN IMMEDIATE").unwrap();
    // The stop has 5 seconds, and it can wait for a second write.
    let limit = Duration::from_millis(2_500);
    let last = tokio::time::timeout(limit, saved(&rig.presence, saver)).await;
    last.expect("the last write ends");
}

#[tokio::test]
async fn a_locked_new_file_does_not_hold_up_the_stop() {
    let dir = tempfile::tempdir().unwrap();
    let mut rig = Rig::new(50);
    let (late, late_saver) = opened(dir.path(), &rig.journal);
    let (early, early_saver) = opened(dir.path(), &rig.journal);
    for presence in [&late, &early] {
        rig.presence = Arc::clone(presence);
        drop(rig.attach(device("desk"), rig.report(&[("main", 10)])));
    }
    saved(&early, early_saver).await;

    // The late one found no file at its start, so its first write opens the file.
    let other = rusqlite::Connection::open(dir.path().join("j.presence")).unwrap();
    other.execute_batch("BEGIN EXCLUSIVE").unwrap();
    let limit = Duration::from_millis(2_500);
    let last = tokio::time::timeout(limit, saved(&late, late_saver)).await;
    last.expect("the last write ends");
}

#[tokio::test]
async fn only_changed_rows_are_written() {
    let dir = tempfile::tempdir().unwrap();
    let mut rig = Rig::new(50);
    let (presence, saver) = opened(dir.path(), &rig.journal);
    rig.presence = presence;
    let _attic = rig.attach(device("attic"), rig.report(&[("main", 10), ("chat", 10)]));
    let desk = rig.attach(device("desk"), rig.report(&[("main", 5)]));
    saved(&rig.presence, saver).await;
    assert!(rig.presence.lock().unsaved(true).is_none());

    rig.again(&desk, rig.report(&[("main", 8), ("chat", 20)]));
    let changes = rig.presence.lock().unsaved(true).unwrap();
    assert_eq!(changes.records, []);
    let mut rows: Vec<_> = changes
        .positions
        .iter()
        .map(|(owner, _, stream, seq)| (format!("{owner:?}"), stream.as_str(), *seq))
        .collect();
    rows.sort();
    let desk = format!("{:?}", Owner::Device(device("desk")));
    let person = format!("{:?}", Owner::Person);
    assert_eq!(
        rows,
        [
            (desk.clone(), "chat", Some(20)),
            (desk, "main", Some(8)),
            (person, "chat", Some(20)),
        ]
    );
}

#[tokio::test]
async fn a_report_does_not_wait_for_the_disk() {
    let dir = tempfile::tempdir().unwrap();
    let mut rig = Rig::new(50);
    let (presence, saver) = opened(dir.path(), &rig.journal);
    rig.presence = presence;
    let client = rig.attach(device("desk"), rig.report(&[("main", 10)]));
    saved(&rig.presence, saver).await;

    let (_, saver) = opened(dir.path(), &rig.journal);
    let other = rusqlite::Connection::open(dir.path().join("j.presence")).unwrap();
    other.execute_batch("BEGIN EXCLUSIVE").unwrap();
    rig.again(&client, rig.report(&[("main", 20)]));
    let done = CancellationToken::new();
    done.cancel();
    let steps = async {
        // The write took its rows, and it waits for the lock of the file.
        let is_waiting = |inner: &Inner| {
            let unsaved = inner.unsaved.as_ref().unwrap();
            unsaved.positions.is_empty()
        };
        while !is_waiting(&rig.presence.lock()) {
            tokio::task::yield_now().await;
        }
        rig.again(&client, rig.report(&[("main", 30)]));
        assert_eq!(rig.person("main"), Some(30));
        other.execute_batch("COMMIT").unwrap();
    };
    tokio::join!(rig.presence.save(saver, done), steps);
}

/// Puts a file that nobody can read at `path`.
fn put_unreadable(path: &std::path::Path) {
    std::fs::write(path, "x").unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o000)).unwrap();
}

/// Deletes the copies as a revoke does, and then writes, which tries again.
async fn revoked(presence: &Presence, saver: Saver) {
    presence.delete_copies();
    presence.remove_device(device("laptop"));
    saved(presence, saver).await;
}

#[tokio::test]
async fn each_revoke_logs_a_copy_that_stays_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let rig = Rig::new(0);
    let logs = Logs::default();
    let _here = tracing::dispatcher::set_default(&logs.dispatch());
    let (presence, saver) = opened(dir.path(), &rig.journal);
    let copy = dir.path().join("j.presence.format-1");
    let count = || logs.with("j.presence.format-1:").len();
    put_unreadable(&copy);
    presence.delete_copies();
    assert_eq!(count(), 1);
    // The write tries again, and it adds no second warning.
    presence.remove_device(device("laptop"));
    saved(&presence, saver).await;
    assert_eq!(count(), 1);
    revoked(&presence, opened(dir.path(), &rig.journal).1).await;
    assert_eq!(count(), 2);
}

#[tokio::test]
async fn a_retry_logs_only_what_the_log_does_not_have() {
    let dir = tempfile::tempdir().unwrap();
    let rig = Rig::new(0);
    let logs = Logs::default();
    let _here = tracing::dispatcher::set_default(&logs.dispatch());
    let (presence, saver) = opened(dir.path(), &rig.journal);
    let (first, second) = (
        dir.path().join("j.presence.format-1"),
        dir.path().join("j.presence.format-1.2"),
    );
    put_unreadable(&first);
    presence.delete_copies();
    // A person deletes the copy that the log names, and another one stays.
    std::fs::remove_file(&first).unwrap();
    put_unreadable(&second);
    presence.remove_device(device("laptop"));
    saved(&presence, saver).await;
    assert_eq!(logs.with("j.presence.format-1.2:").len(), 1);
}

/// The change of the line `seq` from the streams `old` to the streams `new`.
fn moved(seq: u64, old: &[&str], new: &[&str]) -> MovedLine {
    let streams = |names: &[&str]| Streams::new(names.iter().map(|name| stream(name))).unwrap();
    MovedLine {
        seq: Seq(seq),
        old: streams(old),
        new: streams(new),
    }
}

/// The positions in `alpha/aria` after `lines` changed, for a device that read `read` before. The
/// person and the device have the same ones, in the order of the streams.
fn positions_after(read: &[(&str, u64)], lines: &[MovedLine]) -> Vec<(String, u64)> {
    let rig = Rig::new(80);
    let desk = device("desk");
    let _client = rig.attach(desk, rig.report(read));
    rig.presence.on_moved(rig.id(ARIA), lines);
    let positions = |owner: Owner| {
        let mut inner = rig.presence.lock();
        let positions = inner.positions_of(owner).unwrap();
        let mut rows: Vec<_> = rows(positions)
            .map(|(_, stream, position)| (stream.to_string(), position.seq))
            .collect();
        rows.sort();
        rows
    };
    let person = positions(Owner::Person);
    assert_eq!(positions(Owner::Device(desk)), person);
    person
}

fn expected(positions: &[(&str, u64)]) -> Vec<(String, u64)> {
    let positions = positions.iter();
    positions
        .map(|(name, seq)| ((*name).to_owned(), *seq))
        .collect()
}

#[test]
fn a_line_that_was_read_moves() {
    let after = positions_after(&[("main", 50)], &[moved(40, &["main"], &["pages"])]);
    assert_eq!(after, expected(&[("main", 50), ("pages", 40)]));
}

#[test]
fn a_line_that_was_not_read_moves() {
    let after = positions_after(&[("main", 50)], &[moved(60, &["main"], &["pages"])]);
    assert_eq!(after, expected(&[("main", 50)]));
}

#[test]
fn a_line_moves_below_a_line_that_was_read() {
    let read = [("main", 50), ("pages", 70)];
    let after = positions_after(&read, &[moved(60, &["main"], &["pages"])]);
    assert_eq!(after, expected(&read));
}

#[test]
fn an_unread_line_that_the_change_does_not_touch() {
    // Line 40 is in `pages` too, but only line 45 changes.
    let after = positions_after(&[("main", 50)], &[moved(45, &["main"], &["beeps"])]);
    assert_eq!(after, expected(&[("beeps", 45), ("main", 50)]));
}

#[test]
fn a_change_of_the_streams_lowers_no_position() {
    let read = [("main", 50), ("pages", 45)];
    let after = positions_after(&read, &[moved(40, &["main"], &["pages"])]);
    assert_eq!(after, expected(&read));
}

#[test]
fn a_line_that_leaves_a_stream_which_gets_a_read_line() {
    // Line 30 was not read, although the change gives `pages` the position 40.
    let lines = [
        moved(30, &["pages"], &["beeps"]),
        moved(40, &["main"], &["pages"]),
    ];
    let after = positions_after(&[("main", 50)], &lines);
    assert_eq!(after, expected(&[("main", 50), ("pages", 40)]));
}

#[test]
fn a_device_keeps_what_it_read() {
    let rig = Rig::new(80);
    let (desk, laptop) = (device("desk"), device("laptop"));
    let _desk = rig.attach(desk, rig.report(&[("main", 50)]));
    let _laptop = rig.attach(laptop, rig.report(&[("main", 20)]));
    let before = rig.presence.snapshot(None, &rig.journal).revision;
    let line = moved(40, &["main"], &["pages"]);
    rig.presence.on_moved(rig.id(ARIA), &[line]);
    let position = |owner| rig.position(owner, ARIA, "pages");
    assert_eq!(
        [Owner::Person, Owner::Device(desk), Owner::Device(laptop)].map(position),
        [Some(40), Some(40), None]
    );
    // A reader that has the state from before gets the new position alone.
    let after = rig.presence.snapshot(Some(before), &rig.journal);
    assert_eq!(after.positions, [(rig.named(ARIA), stream("pages"), 40)]);
}

/// The contract of an observer: a pass ends, and the journal has the new streams after it.
async fn a_pass_with(observer: Arc<dyn StreamObserver>) {
    let journal = Arc::new(journal(1));
    let pages = mu_core::StreamsChange {
        lines: vec![(Seq(1), Streams::new([stream("pages")]).unwrap())],
        rules: Some(
            mu_core::rules::Rules::default().fingerprint(mu_core::world::MatchKib::default()),
        ),
    };
    journal.set_streams(&world(ARIA), &pages).unwrap();
    let ids = Arc::new(mu_core::world_ids::WorldIds::new(journal.clone()));
    let portal = mu_core::Portal::start_with_ids(ids, Vec::new(), Vec::new(), observer, false);
    assert_eq!(portal.settle_streams().await, []);
    let line = &journal.read_world(&world(ARIA), Seq(1), 1).unwrap()[0];
    assert_eq!(line.streams, Streams::main());
}

#[tokio::test]
async fn a_pass_with_each_observer() {
    a_pass_with(Arc::new(())).await;
    a_pass_with(Arc::new(Presence::in_memory(&journal(0)))).await;
}
