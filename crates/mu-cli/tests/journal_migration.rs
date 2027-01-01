//! The scenarios of the journal-migration capability, run on the built binary.
//!
//! The files `journal-format-1.db.hex`, `journal-format-1-empty.db.hex` and
//! `journal-backup-v1.jsonl` of `tests/fixtures` are old data. A build that writes the journal
//! format 1 made them, in a worktree of its own:
//!
//! 1. `git worktree add --detach <dir> <commit>`, and in `<dir>` `cargo build -p mu-cli --locked`.
//! 2. A test of that worktree opened a new file with `FileJournal::open`, and closed it. That
//!    file is `journal-format-1-empty.db`.
//! 3. The test opened a second file and appended five events with `Journal::append`: the lines
//!    `Welcome, aria.` and `Welcome, bryn.` of `alpha/aria` and `beta/bryn`, the inputs `look`
//!    and `say hello`, and the line `You say, "hello"` of `beta/bryn`. That file is
//!    `journal-format-1.db`.
//! 4. The test started `mu server --journal-file <second file>` of that build, and ran
//!    `mu journal backup journal-backup-v1.jsonl --server <its socket>`.
//!
//! 5. `xxd -p -c 32 <file>` wrote each journal file as hexadecimal text, to the file
//!    `<name>.hex`. The repository holds text only, so that a review can read each file.
//!
//! The file `journal-format-2.db.hex` is old data too. The last build that writes the journal
//! format 2 made it, by the steps 1, 3 and 5, with the same five events. That file is
//! `journal-format-2.db`.
//!
//! The files `journal-format-3.db.hex`, `journal-format-3-prompts.db.hex` and
//! `journal-backup-v2-prompts.jsonl` are old data of the last build that writes the journal
//! format 3. The steps 1, 3 and 5 made the first one, with the same five events. The second one
//! has seven events of `alpha/aria`, but the third is of `beta/bryn`: the line `Welcome, aria.`,
//! a prompt of the color reset ESC `[0m`, the line `Welcome, bryn.`, the prompt `HP 10> `, a
//! prompt of two color resets, the input `look`, and a prompt of two spaces. Step 4 made the
//! backup from the second one.
//!
//! The files `journal-format-4-streams.db.hex` and `journal-backup-v2.jsonl` are old data of the
//! last build that writes the journal format 4. The steps 1, 3 and 5 made the first one, with five
//! events: the lines `Bob pages: hi` in the stream `old`, `Bob waves.` in the stream `main` and
//! `Bob  1:02  3m` in the stream `__player_names` of `alpha/aria`, the line `Welcome, bryn.` of
//! `beta/bryn`, and the input `look` of `alpha/aria`. The backup comes from a second file of
//! `alpha/aria` by the steps 3 and 4: the lines `Bob waves.` in the stream `old`, `Bob  1:02  3m`
//! in the stream `__player_names` and `Welcome, aria.`, the input `look`, and the line `Bob bows.`.
//!
//! The worlds and each text are made up. Each test works on a copy in a temporary directory.

use std::fs;
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use mu_proto::__buffa::oneof::subscribe_response::Message;
use mu_proto::{EventKind, Hello, SearchLinesRequest, Source};
use rusqlite::Connection;
use rusqlite::config::DbConfig;
use rustix::process::Signal;
use tempfile::TempDir;
use ulid::Ulid;

use support::old_journal::{OldRow, genesis, hash_of_format_1, journal_id};
use support::process::{BOUND, ServerBuilder, ServerProcess, private_tempdir, wait_until};
use support::{BASE_GAME, ConfigDir, journal_fixture, mode, stderr, write_journal_fixture};

mod support;

const WORLD: &str = "alpha/aria";

/// A new private directory with a copy of the fixture `name` as `j.db`.
fn copy_of(name: &str) -> (Arc<TempDir>, PathBuf) {
    let dir = Arc::new(private_tempdir());
    let path = dir.path().join("j.db");
    write_journal_fixture(name, &path);
    (dir, path)
}

/// A new private directory with the format 1 journal of five events as `j.db`.
fn format_1() -> (Arc<TempDir>, PathBuf) {
    copy_of("journal-format-1.db")
}

/// A new private directory with the format 2 journal of five events as `j.db`.
fn format_2() -> (Arc<TempDir>, PathBuf) {
    copy_of("journal-format-2.db")
}

/// A new private directory with the format 3 journal of seven events as `j.db`. The events 2, 5
/// and 7 are prompts with no visible text.
fn with_empty_prompts() -> (Arc<TempDir>, PathBuf) {
    copy_of("journal-format-3-prompts.db")
}

/// The path `<path><suffix>`.
fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

/// A server in `dir` on the journal file `path`.
fn on(dir: &Arc<TempDir>, path: &Path) -> ServerBuilder {
    ServerBuilder::new().in_dir(dir).journal_file(path)
}

async fn stop(mut server: ServerProcess) {
    server.signal(Signal::TERM);
    server.wait_exit().await;
}

/// The `Hello` of a new stream of `server`.
async fn hello(server: &ServerProcess) -> Hello {
    let mut stream = server.client().subscribe(1).await.unwrap();
    match stream
        .next()
        .await
        .unwrap()
        .and_then(|message| message.message)
    {
        Some(Message::Hello(hello)) => *hello,
        other => panic!("not a Hello: {other:?}"),
    }
}

/// The events of `server` from the first, up to its last at the call.
async fn events(server: &ServerProcess) -> Vec<mu_proto::Event> {
    let mut stream = server.client().subscribe(1).await.unwrap();
    let Some(Message::Hello(hello)) = stream.next().await.unwrap().and_then(|m| m.message) else {
        panic!("no Hello");
    };
    let mut events = Vec::new();
    while events.len() < usize::try_from(hello.last_seq).unwrap() {
        match stream.next().await.unwrap().and_then(|m| m.message) {
            Some(Message::Event(event)) => events.push(*event),
            other => panic!("not an event: {other:?}"),
        }
    }
    events
}

/// Waits until the journal of `server` holds `last` events.
async fn holds(server: &ServerProcess, last: u64) {
    wait_until(BOUND, format_args!("event {last}"), async {
        while hello(server).await.last_seq < last {
            tokio::task::yield_now().await;
        }
    })
    .await;
}

fn format_of(path: &Path) -> i64 {
    Connection::open(path)
        .unwrap()
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap()
}

/// The rows of the format 1 file at `path`, in order. The read works on a copy, so the file
/// keeps its bytes.
fn old_rows(path: &Path) -> Vec<OldRow> {
    rows_with(
        path,
        "SELECT seq, id, origin_journal, origin_seq, world, kind, source, text, time_ns, \
         depth, streams, hash FROM events ORDER BY seq",
    )
}

/// The rows of the file of the format 2 or later at `path`, in order, each with the name of its
/// world. The read works on a copy, so the file keeps its bytes. The field `streams` stays empty,
/// because a file of the format 5 has no such column.
fn rows_of(path: &Path) -> Vec<OldRow> {
    rows_with(
        path,
        "SELECT e.seq, e.id, e.origin_journal, e.origin_seq, w.name AS world, e.kind, e.source, e.text, \
         e.time_ns, e.depth, '' AS streams, e.hash \
         FROM events e JOIN worlds w ON w.key = e.world_key ORDER BY e.seq",
    )
}

/// The rows that the statement `sql` gives for a copy of the file at `path`.
fn rows_with(path: &Path, sql: &str) -> Vec<OldRow> {
    let dir = private_tempdir();
    let copy = dir.path().join("read.db");
    fs::copy(path, &copy).unwrap();
    let conn = Connection::open(&copy).unwrap();
    let mut statement = conn.prepare(sql).unwrap();
    statement
        .query_map([], |row| {
            Ok(OldRow {
                seq: row.get("seq")?,
                id: row.get("id")?,
                origin_journal: row.get("origin_journal")?,
                origin_seq: row.get("origin_seq")?,
                world: row.get("world")?,
                kind: row.get("kind")?,
                source: row.get("source")?,
                text: row.get("text")?,
                time_ns: row.get("time_ns")?,
                depth: row.get("depth")?,
                streams: row.get("streams")?,
                hash: row.get("hash")?,
            })
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn kind_name(kind: EventKind) -> &'static str {
    match kind {
        EventKind::EVENT_KIND_LINE => "line",
        EventKind::EVENT_KIND_PROMPT => "prompt",
        EventKind::EVENT_KIND_INPUT => "input",
        other => panic!("the fixture holds no {other:?}"),
    }
}

fn source_name(source: Source) -> &'static str {
    match source {
        Source::SOURCE_GAME => "game",
        Source::SOURCE_PLAYER => "player",
        other => panic!("the fixture holds no {other:?}"),
    }
}

/// Runs a server on `path` to its exit, and checks that it exits with 1 and that `path` keeps
/// its bytes. It returns stderr.
async fn refused(builder: ServerBuilder, path: &Path) -> String {
    let before = fs::read(path).unwrap();
    let output = builder.output().await;
    let text = stderr(&output);
    assert_eq!(
        output.status.code(),
        Some(1),
        "{text}\n{}",
        support::ended(&output)
    );
    assert_eq!(fs::read(path).unwrap(), before, "{text}");
    text
}

// The old data

#[test]
fn the_old_data_hold_the_format_1() {
    for (name, count) in [("journal-format-1.db", 5), ("journal-format-1-empty.db", 0)] {
        let (_dir, path) = copy_of(name);
        let events: i64 = Connection::open(&path)
            .unwrap()
            .query_row("SELECT count(*) FROM events", [], |row| row.get(0))
            .unwrap();
        assert_eq!((format_of(&path), events), (1, count), "{name}");
    }
}

// The server moves an older journal file to the current format

#[tokio::test]
async fn a_journal_of_the_format_1_opens() {
    let (dir, path) = format_1();
    let read = fixture_copy_for_read(&dir);
    let id = journal_id(&read);
    let old = old_rows(&read);
    let inode = fs::metadata(&path).unwrap().ino();
    let server = on(&dir, &path).start().await;
    assert_eq!(hello(&server).await.journal_id, id);
    // The server wrote the new journal beside the file: only the rename of another file into
    // the place of the journal file gives that path another inode.
    assert_ne!(fs::metadata(&path).unwrap().ino(), inode);
    held_by(&server, &old).await;
    stop(server).await;
    assert_eq!(format_of(&path), 5);
}

/// Checks that the stream of `server` gives one event for each row of `old`, and that each one has
/// the number, the id, the world, the kind, the source, the text and the time of its row.
async fn held_by(server: &ServerProcess, old: &[OldRow]) {
    let seen = events(server).await;
    assert_eq!(seen.len(), old.len());
    for (row, event) in old.iter().zip(&seen) {
        assert_eq!(
            (
                u64::try_from(row.seq).unwrap(),
                Ulid::from_bytes(row.id.clone().try_into().unwrap()).to_string(),
                row.world.as_str(),
                row.kind.as_str(),
                row.source.as_str(),
                row.text.as_str(),
                row.time_ns.div_euclid(1_000_000),
            ),
            (
                event.seq,
                event.id.clone(),
                event.world.as_str(),
                kind_name(event.kind.as_known().unwrap()),
                source_name(event.source.as_known().unwrap()),
                event.text.as_str(),
                event.time_ms,
            ),
            "event {}",
            row.seq
        );
    }
}

/// A copy of the format 1 fixture in `dir` that a test reads with SQLite.
fn fixture_copy_for_read(dir: &TempDir) -> PathBuf {
    let copy = dir.path().join("read.db");
    write_journal_fixture("journal-format-1.db", &copy);
    copy
}

#[tokio::test]
async fn a_journal_of_the_format_2() {
    let (dir, path) = format_2();
    let id = journal_id(&path);
    let old = rows_of(&path);
    let server = on(&dir, &path).start().await;
    assert_eq!(hello(&server).await.journal_id, id);
    held_by(&server, &old).await;
    stop(server).await;
    assert_eq!(format_of(&path), 5);
}

#[tokio::test]
async fn a_journal_of_the_format_3() {
    let (dir, path) = copy_of("journal-format-3.db");
    let id = journal_id(&path);
    let old = rows_of(&path);
    assert_eq!((format_of(&path), old.len()), (3, 5));
    let server = on(&dir, &path).start().await;
    assert_eq!(hello(&server).await.journal_id, id);
    held_by(&server, &old).await;
    stop(server).await;
    assert_eq!(format_of(&path), 5);
}

#[tokio::test]
async fn a_journal_of_the_format_4() {
    let (dir, path) = copy_of("journal-format-4-streams.db");
    let id = journal_id(&path);
    let old = rows_of(&path);
    assert_eq!((format_of(&path), old.len()), (4, 5));
    let server = on(&dir, &path).start().await;
    assert_eq!(hello(&server).await.journal_id, id);
    held_by(&server, &old).await;
    stop(server).await;
    assert_eq!(format_of(&path), 5);
}

// The move to the format 5 takes the streams out

#[tokio::test]
async fn the_lines_of_a_file_of_the_format_4() {
    let (dir, path) = copy_of("journal-format-4-streams.db");
    let conf = ConfigDir::base().file(
        "global.toml",
        "disable.rules = [\"mux-page\"]\n\n\
         [rules.mine]\npattern = 'pages: '\nstream = \"new\"\n",
    );
    let server = on(&dir, &path)
        .arg("--config")
        .arg(conf.path())
        .start()
        .await;
    let seen: Vec<(String, Vec<String>)> = events(&server)
        .await
        .into_iter()
        .take(3)
        .map(|event| (event.text, event.streams))
        .collect();
    let line = |text: &str, stream: &str| (text.to_owned(), vec![stream.to_owned()]);
    assert_eq!(
        seen,
        [
            line("Bob pages: hi", "new"),
            line("Bob waves.", "main"),
            line("Bob  1:02  3m", "__player_names"),
        ]
    );
    stop(server).await;
    let metadata: Vec<(i64, String)> = Connection::open(&path)
        .unwrap()
        .prepare("SELECT seq, metadata FROM events WHERE metadata IS NOT NULL")
        .unwrap()
        .query_map([], |row| Ok((row.get("seq")?, row.get("metadata")?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(metadata, [(3, r#"{"mu.reply":"player_names"}"#.to_owned())]);
}

// The move of a file before the format 4 removes each prompt with no visible text

#[tokio::test]
async fn a_journal_of_the_format_3_with_empty_prompts() {
    let (dir, path) = with_empty_prompts();
    let mut kept = rows_of(&path);
    assert_eq!((format_of(&path), kept.len()), (3, 7));
    kept.retain(|row| [1, 3, 4, 6].contains(&row.seq));
    for (row, seq) in kept.iter_mut().zip(1..) {
        row.seq = seq;
    }
    let server = on(&dir, &path).start().await;
    held_by(&server, &kept).await;
    stop(server).await;
    let origins = |rows: &[OldRow]| -> Vec<(Vec<u8>, i64)> {
        rows.iter()
            .map(|row| (row.origin_journal.clone(), row.origin_seq))
            .collect()
    };
    let moved = rows_of(&path);
    assert_eq!(origins(&moved), origins(&kept));
    assert_eq!(
        moved.iter().map(|row| row.origin_seq).collect::<Vec<_>>(),
        [1, 3, 4, 6]
    );
}

#[tokio::test]
async fn the_next_event_after_a_removal() {
    let (dir, path) = with_empty_prompts();
    let server = on(&dir, &path).fake_worlds(&[WORLD]).start().await;
    holds(&server, 5).await;
    let fifth = events(&server).await.remove(4);
    assert_eq!((fifth.seq, fifth.world.as_str()), (5, WORLD));
    stop(server).await;
    // The start checks the chain of the file.
    let server = on(&dir, &path).start().await;
    assert!(hello(&server).await.last_seq >= 5);
}

#[tokio::test]
async fn a_search_after_a_removal() {
    let (dir, path) = with_empty_prompts();
    // A search needs a world of the configuration. This one never connects, so it records no line.
    let conf = ConfigDir::empty()
        .file("games/beta.toml", BASE_GAME)
        .file("characters/beta/bryn.toml", "");
    let server = on(&dir, &path)
        .arg("--config")
        .arg(conf.path())
        .start()
        .await;
    let request = SearchLinesRequest {
        query: "Welcome".to_owned(),
        ..Default::default()
    };
    let bryn = server.named("beta/bryn").await;
    let client = server.client();
    let reply = client.search_lines(Some(&bryn), request).await.unwrap();
    let found: Vec<_> = reply
        .events
        .iter()
        .map(|event| (event.seq, event.text.as_str()))
        .collect();
    assert_eq!(found, [(2, "Welcome, bryn.")]);
}

#[tokio::test]
async fn a_removal_gives_a_new_journal_id() {
    let (dir, path) = with_empty_prompts();
    let id = journal_id(&path);
    let server = on(&dir, &path).start().await;
    let new = hello(&server).await.journal_id;
    assert_eq!(new.len(), 26);
    assert_ne!(new, id);
    stop(server).await;
    let second = &rows_of(&path)[1];
    let origin = Ulid::from_bytes(second.origin_journal.clone().try_into().unwrap());
    assert_eq!((origin.to_string(), second.origin_seq), (id, 3));
}

#[tokio::test]
async fn the_journal_goes_on_after_a_migration() {
    let (dir, path) = format_1();
    let server = on(&dir, &path).fake_worlds(&[WORLD]).start().await;
    holds(&server, 6).await;
    let sixth = events(&server).await.remove(5);
    assert_eq!((sixth.seq, sixth.world.as_str()), (6, WORLD));
    stop(server).await;
    // The start checks the chain of the file.
    let server = on(&dir, &path).start().await;
    assert!(hello(&server).await.last_seq >= 6);
}

#[tokio::test]
async fn an_empty_journal_of_the_format_1_opens() {
    let (dir, path) = copy_of("journal-format-1-empty.db");
    let read = dir.path().join("read.db");
    fs::copy(&path, &read).unwrap();
    let id = journal_id(&read);
    let server = on(&dir, &path).start().await;
    let hello = hello(&server).await;
    assert_eq!((hello.journal_id, hello.last_seq), (id, 0));
    stop(server).await;
    assert_eq!(format_of(&path), 5);
}

// A migration checks the old chain first

#[tokio::test]
async fn a_changed_event_stops_the_migration() {
    let (dir, path) = format_1();
    Connection::open(&path)
        .unwrap()
        .execute("UPDATE events SET text = 'changed' WHERE seq = 3", [])
        .unwrap();
    let text = refused(on(&dir, &path), &path).await;
    // The check of the old file gives this text. A failure inside the migration has the name of
    // the migration library between the path and the reason.
    let chain = format!("{}: the hash chain breaks at event 3", path.display());
    assert!(text.contains(&chain), "{text}");
    assert!(!beside(&path, ".format-1").exists());
}

// A migration keeps a copy of the old file

#[tokio::test]
async fn the_copy_of_a_migration() {
    let (dir, path) = format_1();
    let server = on(&dir, &path).start().await;
    stop(server).await;
    let copy = beside(&path, ".format-1");
    assert_eq!(mode(&copy), 0o600);
    let rows = old_rows(&copy);
    let read = dir.path().join("read.db");
    fs::copy(&copy, &read).unwrap();
    assert_eq!(format_of(&read), 1);
    assert_eq!(
        rows.iter().map(|row| row.seq).collect::<Vec<_>>(),
        [1, 2, 3, 4, 5]
    );
    let mut previous = genesis(&journal_id(&read));
    for row in &rows {
        let computed = hash_of_format_1(&previous, row);
        assert_eq!(computed, row.hash, "event {}", row.seq);
        previous = computed;
    }
}

#[tokio::test]
async fn the_copy_of_a_file_of_the_format_2() {
    let (dir, path) = format_2();
    let server = on(&dir, &path).start().await;
    stop(server).await;
    let copy = beside(&path, ".format-2");
    assert_eq!(mode(&copy), 0o600);
    assert_eq!(
        fs::read(&copy).unwrap(),
        journal_fixture("journal-format-2.db")
    );
    let read = dir.path().join("read.db");
    fs::copy(&copy, &read).unwrap();
    assert_eq!(format_of(&read), 2);
    assert!(!beside(&path, ".format-1").exists());
}

#[tokio::test]
async fn the_copy_keeps_the_removed_prompts() {
    let (dir, path) = with_empty_prompts();
    let server = on(&dir, &path).start().await;
    stop(server).await;
    let copy = beside(&path, ".format-3");
    assert_eq!(mode(&copy), 0o600);
    assert_eq!(
        fs::read(&copy).unwrap(),
        journal_fixture("journal-format-3-prompts.db")
    );
}

#[tokio::test]
async fn the_copy_outlives_a_restart() {
    let (dir, path) = format_2();
    let server = on(&dir, &path).fake_worlds(&[WORLD]).start().await;
    holds(&server, 6).await;
    stop(server).await;
    let copy = beside(&path, ".format-2");
    let before = fs::read(&copy).unwrap();
    assert_eq!(before, journal_fixture("journal-format-2.db"));
    let server = on(&dir, &path).start().await;
    stop(server).await;
    assert_eq!(fs::read(&copy).unwrap(), before);
}

// A migration never replaces a copy

#[tokio::test]
async fn a_copy_of_another_journal_stops_the_start() {
    let (dir, path) = format_1();
    let copy = beside(&path, ".format-1");
    fs::write(&copy, "keep").unwrap();
    let text = refused(on(&dir, &path), &path).await;
    assert!(text.contains(&copy.display().to_string()), "{text}");
    assert_eq!(fs::read_to_string(&copy).unwrap(), "keep");
}

#[tokio::test]
async fn a_copy_of_another_journal_beside_a_file_of_the_format_2() {
    let (dir, path) = format_2();
    let copy = beside(&path, ".format-2");
    fs::write(&copy, "keep").unwrap();
    let text = refused(on(&dir, &path), &path).await;
    assert!(text.contains(&copy.display().to_string()), "{text}");
    assert_eq!(fs::read_to_string(&copy).unwrap(), "keep");
}

/// Leaves the last change of the journal file `path` in its `-wal` file, as a server does that
/// stops with no clean close.
fn leave_a_wal(path: &Path) {
    let conn = Connection::open(path).unwrap();
    let mode: String = conn
        .query_row("PRAGMA journal_mode = wal", [], |row| row.get(0))
        .unwrap();
    assert_eq!(mode, "wal");
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true)
        .unwrap();
    conn.execute("UPDATE events SET text = text WHERE seq = 5", [])
        .unwrap();
}

#[tokio::test]
async fn a_copy_of_another_journal_beside_a_file_with_a_wal() {
    let (dir, path) = format_2();
    leave_a_wal(&path);
    let wal = beside(&path, "-wal");
    let frames = fs::read(&wal).unwrap();
    let copy = beside(&path, ".format-2");
    fs::write(&copy, "keep").unwrap();
    let text = refused(on(&dir, &path), &path).await;
    assert!(text.contains(&copy.display().to_string()), "{text}");
    assert_eq!(fs::read(&wal).unwrap(), frames);
}

#[tokio::test]
async fn the_copy_of_an_older_move_stays() {
    let (dir, path) = format_2();
    let older = beside(&path, ".format-1");
    fs::write(&older, "keep").unwrap();
    let server = on(&dir, &path).start().await;
    assert_eq!(hello(&server).await.last_seq, 5);
    stop(server).await;
    assert_eq!(fs::read_to_string(&older).unwrap(), "keep");
}

#[tokio::test]
async fn an_equal_copy_of_an_earlier_try() {
    let (dir, path) = format_1();
    let copy = beside(&path, ".format-1");
    fs::copy(&path, &copy).unwrap();
    let before = fs::read(&copy).unwrap();
    let server = on(&dir, &path).start().await;
    let seqs: Vec<u64> = events(&server)
        .await
        .iter()
        .map(|event| event.seq)
        .collect();
    assert_eq!(seqs, [1, 2, 3, 4, 5]);
    assert_eq!(fs::read(&copy).unwrap(), before);
}

// The new file takes the place of the journal only when it is complete

#[tokio::test]
async fn a_file_of_an_earlier_try_is_removed() {
    let (dir, path) = format_1();
    let new = beside(&path, ".new");
    fs::write(&new, "half").unwrap();
    let server = on(&dir, &path).start().await;
    let seqs: Vec<u64> = events(&server)
        .await
        .iter()
        .map(|event| event.seq)
        .collect();
    assert_eq!(seqs, [1, 2, 3, 4, 5]);
    assert!(!new.exists());
}

#[tokio::test]
async fn a_migration_that_fails_on_the_new_file_keeps_the_old_file() {
    let (dir, path) = format_1();
    // The second migration makes the table `worlds`, so it fails on the copy of this file.
    Connection::open(&path)
        .unwrap()
        .execute_batch("CREATE TABLE worlds (x INTEGER)")
        .unwrap();
    let text = refused(on(&dir, &path), &path).await;
    assert!(
        text.contains(&format!("{}: ", path.display())) && text.contains("format 5"),
        "{text}"
    );
    assert!(!beside(&path, ".format-1").exists());
    assert!(!beside(&path, ".new").exists());
    let mut left: Vec<String> = fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("j.db"))
        .collect();
    left.sort();
    assert_eq!(left, ["j.db", "j.db.lock"], "{text}");
}

#[tokio::test]
async fn a_directory_that_takes_no_new_file() {
    if rustix::process::geteuid().is_root() {
        // The user root writes into a directory of the mode 0500.
        return;
    }
    let (dir, path) = format_1();
    fs::write(beside(&path, ".lock"), "").unwrap();
    // SQLite makes no file for the read of the old journal, so the run reaches the new file.
    fs::write(beside(&path, "-wal"), "").unwrap();
    let sockets = Arc::new(private_tempdir());
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o500)).unwrap();
    let before = fs::read(&path).unwrap();
    let output = ServerBuilder::new()
        .in_dir(&sockets)
        .journal_file(&path)
        .output()
        .await;
    let after = fs::read(&path).unwrap();
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).unwrap();
    let text = stderr(&output);
    assert_eq!(
        output.status.code(),
        Some(1),
        "{text}\n{}",
        support::ended(&output)
    );
    assert!(
        text.contains(&beside(&path, ".new").display().to_string()),
        "{text}"
    );
    assert_eq!(after, before);
}

// The server reports a migration

#[tokio::test]
async fn a_directory_that_does_not_sync_keeps_the_line() {
    if rustix::process::geteuid().is_root() {
        // The user root opens a directory of the mode 0300.
        return;
    }
    let (dir, path) = format_1();
    let sockets = Arc::new(private_tempdir());
    // The server writes each file of the migration by its name, and it cannot open the
    // directory for the sync after the new file is in its place.
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o300)).unwrap();
    let mut server = ServerBuilder::new()
        .in_dir(&sockets)
        .journal_file(&path)
        .start()
        .await;
    server.signal(Signal::TERM);
    server.wait_exit().await;
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).unwrap();
    let lines = server.stderr();
    let moved: Vec<&String> = lines
        .iter()
        .filter(|line| line.contains("format 1") && line.contains("format 5"))
        .collect();
    assert_eq!(moved.len(), 1, "{lines:?}");
    assert!(
        lines.iter().any(|line| line.contains("did not sync")),
        "{lines:?}"
    );
}

#[tokio::test]
async fn the_line_of_a_migration() {
    let (dir, path) = format_1();
    let mut server = on(&dir, &path).start().await;
    server.signal(Signal::TERM);
    server.wait_exit().await;
    let copy = beside(&path, ".format-1");
    let lines: Vec<String> = server
        .stderr()
        .into_iter()
        .filter(|line| line.contains("format 1"))
        .collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    let line = &lines[0];
    assert!(
        line.contains(&path.display().to_string())
            && line.contains("format 5")
            && line.contains(&copy.display().to_string()),
        "{line}"
    );
}

#[tokio::test]
async fn the_line_of_a_move_from_the_format_2() {
    let (dir, path) = format_2();
    let mut server = on(&dir, &path).start().await;
    server.signal(Signal::TERM);
    server.wait_exit().await;
    let copy = beside(&path, ".format-2");
    let lines: Vec<String> = server
        .stderr()
        .into_iter()
        .filter(|line| line.contains("format 2"))
        .collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    let line = &lines[0];
    assert!(
        line.contains(&path.display().to_string())
            && line.contains("format 5")
            && line.contains(&copy.display().to_string()),
        "{line}"
    );
}

/// The lines of stderr of a server that starts on `path` and stops.
async fn lines_of_a_start(dir: &Arc<TempDir>, path: &Path) -> Vec<String> {
    let mut server = on(dir, path).start().await;
    server.signal(Signal::TERM);
    server.wait_exit().await;
    server.stderr()
}

#[tokio::test]
async fn the_line_of_the_server_with_a_removal() {
    let (dir, path) = with_empty_prompts();
    let lines = lines_of_a_start(&dir, &path).await;
    let copy = beside(&path, ".format-3").display().to_string();
    let parts = [
        "format 3",
        "format 5",
        "3 prompts with no visible text",
        &copy,
    ];
    let moved = lines
        .iter()
        .filter(|line| parts.iter().all(|part| line.contains(part)));
    assert_eq!(moved.count(), 1, "{lines:?}");
}

#[tokio::test]
async fn the_line_of_a_move_with_no_removal() {
    let (dir, path) = format_2();
    let lines = lines_of_a_start(&dir, &path).await;
    assert!(
        lines.iter().any(|line| line.contains("format 2")),
        "{lines:?}"
    );
    assert!(
        !lines.iter().any(|line| line.contains("no visible text")),
        "{lines:?}"
    );
}

#[tokio::test]
async fn no_line_for_a_current_file() {
    let dir = Arc::new(private_tempdir());
    let path = dir.path().join("j.db");
    let server = on(&dir, &path).start().await;
    stop(server).await;
    let mut server = on(&dir, &path).start().await;
    server.signal(Signal::TERM);
    server.wait_exit().await;
    let lines: Vec<String> = server
        .stderr()
        .into_iter()
        .filter(|line| line.contains("moved from format"))
        .collect();
    assert_eq!(lines, Vec::<String>::new());
    assert!(!beside(&path, ".format-5").exists());
}

// A journal file of a later format stops the start

#[tokio::test]
async fn a_journal_of_a_later_format_stops_the_start() {
    let dir = Arc::new(private_tempdir());
    let path = dir.path().join("j.db");
    let server = on(&dir, &path).start().await;
    stop(server).await;
    Connection::open(&path)
        .unwrap()
        .pragma_update(None, "user_version", 6)
        .unwrap();
    let text = refused(on(&dir, &path), &path).await;
    assert!(
        text.contains(&path.display().to_string())
            && text.contains("format 6")
            && text.contains("format 5"),
        "{text}"
    );
}
