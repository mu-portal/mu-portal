//! The scenarios of the journal-backup capability, run on the built binary.

use std::path::{Path, PathBuf};
use std::process::Output;
use std::sync::Arc;

use mu_proto::__buffa::oneof::subscribe_response::Message;
use mu_proto::{EventKind, Hello, WorldState};
use rusqlite::Connection;
use rustix::process::Signal;
use serde_json::Value;
use sha3::{Digest as _, Sha3_512};
use tempfile::TempDir;

use support::process::{
    BOUND, ServerBuilder, ServerProcess, private_tempdir, server_url, wait_until,
};
use support::{ConfigDir, game, mode, mu_async, stderr, stdout};

mod support;

use support::SendText as _;

const WORLD: &str = "alpha/aria";

/// A server in `dir` with the journal file `name` of `dir`.
fn on_file(dir: &Arc<TempDir>, name: &str) -> ServerBuilder {
    ServerBuilder::new()
        .in_dir(dir)
        .journal_file(&dir.path().join(name))
}

/// A server in `dir` on the journal file `name`, which waits for a restore.
fn waiting(dir: &Arc<TempDir>, name: &str) -> ServerBuilder {
    on_file(dir, name).arg("--wait-for-restore")
}

/// A new private directory for the servers and files of one test.
fn shared_dir() -> Arc<TempDir> {
    Arc::new(private_tempdir())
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

async fn backup(server: &ServerProcess, file: &Path) -> Output {
    let url = server_url(server.socket());
    mu_async(
        &[
            "journal",
            "backup",
            file.to_str().unwrap(),
            "--server",
            &url,
        ],
        &[],
    )
    .await
}

async fn restore_on(socket: &Path, file: &Path) -> Output {
    let url = server_url(socket);
    mu_async(
        &[
            "journal",
            "restore",
            file.to_str().unwrap(),
            "--server",
            &url,
        ],
        &[],
    )
    .await
}

async fn restore(server: &ServerProcess, file: &Path) -> Output {
    restore_on(server.socket(), file).await
}

/// A journal file `src.db` in `dir` with the five events of `alpha/aria`: the connect, the
/// login, the greeting, one input and its echo. The server is killed, so that it records no
/// disconnect at its stop.
async fn five_events(dir: &Arc<TempDir>) -> PathBuf {
    let mut server = on_file(dir, "src.db").fake_worlds(&[WORLD]).start().await;
    holds(&server, 3).await;
    server.client().send_text(WORLD, "one").await.unwrap();
    holds(&server, 5).await;
    server.signal(Signal::KILL);
    server.wait_exit().await;
    dir.path().join("src.db")
}

/// A backup `b.jsonl` in `dir` of a journal with five events, and its journal id.
async fn backup_of_five(dir: &Arc<TempDir>) -> (PathBuf, String) {
    five_events(dir).await;
    let server = on_file(dir, "src.db").start().await;
    let file = dir.path().join("b.jsonl");
    let output = backup(&server, &file).await;
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let id = hello(&server).await.journal_id;
    stop(server).await;
    (file, id)
}

/// A backup `empty.jsonl` in `dir` of a journal with no events, and its journal id.
async fn backup_of_empty(dir: &Arc<TempDir>) -> (PathBuf, String) {
    let server = on_file(dir, "empty.db").start().await;
    let file = dir.path().join("empty.jsonl");
    let output = backup(&server, &file).await;
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let id = hello(&server).await.journal_id;
    stop(server).await;
    (file, id)
}

fn lines(file: &Path) -> Vec<Value> {
    std::fs::read_to_string(file)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

/// Writes `values` as the lines of `file`.
fn write_lines(file: &Path, values: &[Value]) {
    let rows: Vec<String> = values.iter().map(Value::to_string).collect();
    std::fs::write(file, rows.join("\n") + "\n").unwrap();
}

/// A copy of the backup `from` as `name` in its directory, with `change` applied to its lines.
fn changed(from: &Path, name: &str, change: impl FnOnce(&mut Vec<Value>)) -> PathBuf {
    let mut values = lines(from);
    change(&mut values);
    let to = from.with_file_name(name);
    write_lines(&to, &values);
    to
}

fn fails_with(output: &Output, text: &str) {
    assert_eq!(output.status.code(), Some(1), "{}", stderr(output));
    assert!(stderr(output).contains(text), "{}", stderr(output));
}

/// A server that waits for a restore still waits, with an empty journal.
/// The server refuses a connect of [`WORLD`] and holds no event. The session of the world
/// answers the connect only after it handled the notes of its start, so the count of the
/// events comes after them.
async fn still_waits(server: &ServerProcess) {
    let refused = server.client().connect(WORLD).await.unwrap_err();
    assert_eq!(refused.code_name(), "failed_precondition");
    assert_eq!(hello(server).await.last_seq, 0);
}

// mu journal backup writes the journal to a file

#[tokio::test]
async fn a_backup_of_five_events() {
    let dir = shared_dir();
    five_events(&dir).await;
    let server = on_file(&dir, "src.db").start().await;
    let file = dir.path().join("b.jsonl");
    let output = backup(&server, &file).await;
    let id = hello(&server).await.journal_id;
    let seen = events(&server).await;
    stop(server).await;
    assert_eq!(
        stdout(&output),
        format!("{}: 5 events of the journal {id}\n", file.display())
    );
    assert_eq!(mode(&file), 0o600);
    let values = lines(&file);
    assert_eq!(values.len(), 6);
    let db = Connection::open(dir.path().join("src.db")).unwrap();
    for (value, event) in values[1..].iter().zip(&seen) {
        let hash: Vec<u8> = db
            .query_row(
                "SELECT hash FROM events WHERE seq = ?1",
                [i64::try_from(event.seq).unwrap()],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(
            (
                value["seq"].as_u64(),
                value["id"].as_str(),
                value["world"].as_str(),
                value["text"].as_str(),
                value["hash"].as_str(),
            ),
            (
                Some(event.seq),
                Some(event.id.as_str()),
                Some(event.world.as_str()),
                Some(event.text.as_str()),
                Some(hex::encode(hash).as_str()),
            )
        );
    }
}

#[tokio::test]
async fn a_backup_of_an_empty_journal() {
    let dir = shared_dir();
    let (file, _) = backup_of_empty(&dir).await;
    assert_eq!(lines(&file).len(), 1);
}

// The header of a backup names the journal

#[tokio::test]
async fn the_header_names_the_journal() {
    let dir = shared_dir();
    let (file, id) = backup_of_five(&dir).await;
    let header = &lines(&file)[0];
    assert_eq!(
        (
            header["format"].as_str(),
            header["version"].as_u64(),
            header["journal_id"].as_str(),
            header["anchor_seq"].as_u64(),
            header["last_seq"].as_u64(),
        ),
        (
            Some("mu-journal-backup"),
            Some(2),
            Some(id.as_str()),
            Some(0),
            Some(5)
        )
    );
    let mut genesis = b"mu-journal-v2\0".to_vec();
    genesis.extend(ulid::Ulid::from_string(&id).unwrap().to_bytes());
    assert_eq!(
        header["anchor_hash"].as_str(),
        Some(hex::encode(Sha3_512::digest(&genesis)).as_str())
    );
    assert_eq!(header["last_hash"], lines(&file)[5]["hash"]);
}

// The repository defines the lines of a backup with a JSON Schema

#[tokio::test]
async fn a_backup_matches_its_schema() {
    let dir = shared_dir();
    let (file, _) = backup_of_five(&dir).await;
    let schema: Value = serde_json::from_str(&support::repo_file(
        "crates/mu-cli/schemas/journal-backup-v2.schema.json",
    ))
    .unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    let errors: Vec<String> = lines(&file)
        .iter()
        .flat_map(|line| {
            validator
                .iter_errors(line)
                .map(|error| error.to_string())
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(errors, Vec::<String>::new());
}

// A backup refuses what it cannot write

#[tokio::test]
async fn a_file_that_exists_is_kept() {
    let dir = shared_dir();
    let server = on_file(&dir, "j.db").start().await;
    let file = dir.path().join("b.jsonl");
    std::fs::write(&file, "keep").unwrap();
    let output = backup(&server, &file).await;
    fails_with(&output, &file.display().to_string());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "keep");
}

#[tokio::test]
async fn a_backup_of_a_memory_journal_fails() {
    let server = ServerBuilder::new()
        .arg("--journal-kind")
        .arg("memory")
        .start()
        .await;
    let file = server.dir().path().join("b.jsonl");
    let output = backup(&server, &file).await;
    fails_with(&output, "the server keeps its journal in memory");
    assert!(!file.exists());
}

// mu journal restore puts a backup in the place of an empty journal

#[tokio::test]
async fn restore_into_a_new_journal() {
    let dir = shared_dir();
    let (file, id) = backup_of_five(&dir).await;
    let server = waiting(&dir, "new.db").start().await;
    let output = restore(&server, &file).await;
    assert_eq!(
        stdout(&output),
        format!(
            "{}: 5 events restored to the journal {id}\n",
            file.display()
        ),
        "{}",
        stderr(&output)
    );
    assert_eq!(hello(&server).await.journal_id, id);
    let seqs: Vec<u64> = events(&server)
        .await
        .iter()
        .map(|event| event.seq)
        .collect();
    assert_eq!(seqs, [1, 2, 3, 4, 5]);
    stop(server).await;
    let server = on_file(&dir, "new.db").start().await;
    let again = dir.path().join("again.jsonl");
    let output = backup(&server, &again).await;
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let without_mu = |file: &Path| {
        let mut values = lines(file);
        values[0].as_object_mut().unwrap().remove("mu");
        values
    };
    assert_eq!(without_mu(&again), without_mu(&file));
}

// A restored journal keeps the identity of the backup

#[tokio::test]
async fn the_journal_goes_on_after_a_restore() {
    let dir = shared_dir();
    let (file, id) = backup_of_five(&dir).await;
    let server = waiting(&dir, "new.db").fake_worlds(&[WORLD]).start().await;
    let output = restore(&server, &file).await;
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    holds(&server, 8).await;
    stop(server).await;
    let server = on_file(&dir, "new.db").start().await;
    let hello = hello(&server).await;
    assert_eq!((hello.journal_id, hello.last_seq >= 8), (id, true));
}

#[tokio::test]
async fn a_restored_file_keeps_its_journal_id() {
    let dir = shared_dir();
    let (file, id) = backup_of_five(&dir).await;
    let server = waiting(&dir, "new.db").start().await;
    let output = restore(&server, &file).await;
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    stop(server).await;
    let db = Connection::open(dir.path().join("new.db")).unwrap();
    let stored: String = db
        .query_row(
            "SELECT value FROM meta WHERE key = 'journal_id'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(stored, id);
}

#[tokio::test]
async fn a_restored_world_keeps_its_key() {
    let dir = shared_dir();
    let (file, _) = backup_of_five(&dir).await;
    let key = lines(&file)[1]["world_key"].clone();
    assert_eq!(key.as_str().map(str::len), Some(26));
    let server = waiting(&dir, "new.db").fake_worlds(&[WORLD]).start().await;
    let output = restore(&server, &file).await;
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    holds(&server, 6).await;
    let again = dir.path().join("again.jsonl");
    let output = backup(&server, &again).await;
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let new = &lines(&again)[6];
    assert_eq!((new["seq"].as_u64(), &new["world_key"]), (Some(6), &key));
}

// A restore reads a backup of the version 1

/// A copy of the version 1 backup of the fixtures as `b1.jsonl` in `dir`. It holds the
/// events 1 to 5 of `alpha/aria` and `beta/bryn`.
fn version_1(dir: &TempDir) -> PathBuf {
    let file = dir.path().join("b1.jsonl");
    std::fs::copy(support::fixture_path("journal-backup-v1.jsonl"), &file).unwrap();
    file
}

#[tokio::test]
async fn a_restore_of_a_version_1_backup() {
    let dir = shared_dir();
    let file = version_1(&dir);
    let values = lines(&file);
    let id = values[0]["journal_id"].as_str().unwrap().to_owned();
    assert_eq!(values[0]["version"].as_u64(), Some(1));
    let server = waiting(&dir, "new.db").start().await;
    let output = restore(&server, &file).await;
    assert_eq!(
        stdout(&output),
        format!(
            "{}: 5 events restored to the journal {id}\n",
            file.display()
        ),
        "{}",
        stderr(&output)
    );
    assert_eq!(hello(&server).await.journal_id, id);
    let seen = events(&server).await;
    assert_eq!(seen.len(), 5);
    for (value, event) in values[1..].iter().zip(&seen) {
        let time_ns: i64 = value["time_ns"].as_str().unwrap().parse().unwrap();
        assert_eq!(
            (
                value["seq"].as_u64(),
                value["id"].as_str(),
                value["world"].as_str(),
                value["text"].as_str(),
                time_ns.div_euclid(1_000_000),
            ),
            (
                Some(event.seq),
                Some(event.id.as_str()),
                Some(event.world.as_str()),
                Some(event.text.as_str()),
                event.time_ms,
            )
        );
    }
    stop(server).await;
    // The start checks the chain of the restored file.
    let server = on_file(&dir, "new.db").start().await;
    assert_eq!(hello(&server).await.last_seq, 5);
}

#[tokio::test]
async fn a_backup_of_the_restored_journal_has_the_version_2() {
    let dir = shared_dir();
    let file = version_1(&dir);
    let server = waiting(&dir, "new.db").start().await;
    let output = restore(&server, &file).await;
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let again = dir.path().join("b2.jsonl");
    let output = backup(&server, &again).await;
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let values = lines(&again);
    assert_eq!(values[0]["version"].as_u64(), Some(2));
    let keys_of = |world: &str| -> Vec<&str> {
        values[1..]
            .iter()
            .filter(|value| value["world"] == world)
            .map(|value| value["world_key"].as_str().expect("a world key"))
            .collect()
    };
    let (alpha, beta) = (keys_of("alpha/aria"), keys_of("beta/bryn"));
    assert_eq!((alpha.len(), beta.len()), (2, 3));
    assert_eq!(alpha[0], alpha[1]);
    assert_ne!(alpha[0], beta[0]);
}

/// Restores the version 1 backup of the fixtures, changed by `change`, into a server that
/// waits, and gives the output. The server still waits after the refusal.
async fn refused_version_1(name: &str, change: impl FnOnce(&mut Vec<Value>)) -> Output {
    let dir = shared_dir();
    let bad = changed(&version_1(&dir), name, change);
    let server = waiting(&dir, "new.db").fake_worlds(&[WORLD]).start().await;
    let output = restore(&server, &bad).await;
    still_waits(&server).await;
    output
}

#[tokio::test]
async fn a_changed_text_in_a_version_1_backup() {
    let output =
        refused_version_1("text.jsonl", |values| values[3]["text"] = "changed".into()).await;
    fails_with(&output, "line 4");
}

#[tokio::test]
async fn a_version_1_line_with_a_world_key_is_refused() {
    let output = refused_version_1("key.jsonl", |values| {
        values[3]["world_key"] = "01KCA6WZ4S8N7Q5Y3B2X1V0T9T".into();
    })
    .await;
    fails_with(&output, "line 4");
}

// A restore refuses a journal that holds events

#[tokio::test]
async fn a_restore_into_a_journal_with_events_fails() {
    let dir = shared_dir();
    let (file, _) = backup_of_five(&dir).await;
    let server = on_file(&dir, "src.db").start().await;
    let output = restore(&server, &file).await;
    fails_with(&output, "the journal holds events");
    assert_eq!(hello(&server).await.last_seq, 5);
}

#[tokio::test]
async fn a_restore_into_a_memory_journal_fails() {
    let dir = shared_dir();
    let (file, _) = backup_of_empty(&dir).await;
    let server = ServerBuilder::new()
        .arg("--journal-kind")
        .arg("memory")
        .start()
        .await;
    let output = restore(&server, &file).await;
    fails_with(&output, "the server keeps its journal in memory");
}

// A restore refuses a backup that does not check

/// Restores the backup of five events, changed by `change`, into a server that waits, and
/// gives the output. The server still waits after the refusal.
async fn refused(name: &str, change: impl FnOnce(&mut Vec<Value>)) -> Output {
    let dir = shared_dir();
    let (file, _) = backup_of_five(&dir).await;
    let bad = changed(&file, name, change);
    let server = waiting(&dir, "new.db").fake_worlds(&[WORLD]).start().await;
    let output = restore(&server, &bad).await;
    still_waits(&server).await;
    output
}

#[tokio::test]
async fn a_changed_text_names_its_line() {
    let output = refused("text.jsonl", |values| values[3]["text"] = "changed".into()).await;
    fails_with(&output, "line 4");
}

#[tokio::test]
async fn a_version_2_line_without_a_world_key_is_refused() {
    let output = refused("nokey.jsonl", |values| {
        values[3].as_object_mut().unwrap().remove("world_key");
    })
    .await;
    fails_with(&output, "line 4");
}

#[tokio::test]
async fn a_key_with_two_world_ids_is_refused() {
    // The hash covers the key and not the id, so only the check of the keys finds this line.
    let output = refused("twoids.jsonl", |values| {
        values[3]["world"] = "beta/bryn".into();
    })
    .await;
    fails_with(&output, "line 4");
}

#[tokio::test]
async fn a_backup_that_ends_early_fails() {
    let output = refused("short.jsonl", |values| {
        values.pop();
    })
    .await;
    fails_with(&output, "the backup ends before event 5");
}

#[tokio::test]
async fn a_later_version_names_line_1() {
    let output = refused("later.jsonl", |values| values[0]["version"] = 3.into()).await;
    fails_with(&output, "line 1");
    assert!(
        stderr(&output).contains("version is 3"),
        "{}",
        stderr(&output)
    );
}

#[tokio::test]
async fn a_line_that_is_not_json_names_its_line() {
    let dir = shared_dir();
    let (file, _) = backup_of_five(&dir).await;
    let text = std::fs::read_to_string(&file).unwrap();
    let mut rows: Vec<&str> = text.lines().collect();
    rows[2] = "{\"seq\":";
    let bad = dir.path().join("cut.jsonl");
    std::fs::write(&bad, rows.join("\n") + "\n").unwrap();
    let server = waiting(&dir, "new.db").fake_worlds(&[WORLD]).start().await;
    let output = restore(&server, &bad).await;
    fails_with(&output, "line 3");
    still_waits(&server).await;
}

#[tokio::test]
async fn another_format_names_line_1() {
    let output = refused("format.jsonl", |values| {
        values[0]["format"] = "mu-journal-export".into();
    })
    .await;
    fails_with(&output, "line 1");
}

#[tokio::test]
async fn a_backup_past_its_head_fails() {
    // The header names event 4 as the last, and line 6 holds event 5.
    let output = refused("past.jsonl", |values| {
        values[0]["last_seq"] = 4.into();
        values[0]["last_hash"] = values[4]["hash"].clone();
    })
    .await;
    fails_with(&output, "line 6");
}

// A refused backup names its first bad line

#[tokio::test]
async fn the_line_of_a_bad_hash() {
    let output = refused("hash.jsonl", |values| {
        values[2]["hash"] = "0".repeat(128).into();
    })
    .await;
    fails_with(&output, "line 3");
}

#[tokio::test]
async fn a_line_without_its_hash_names_its_line() {
    let output = refused("nohash.jsonl", |values| {
        values[2].as_object_mut().unwrap().remove("hash");
    })
    .await;
    fails_with(&output, "line 3");
}

#[tokio::test]
async fn a_restore_of_an_empty_backup() {
    let dir = shared_dir();
    let (file, id) = backup_of_empty(&dir).await;
    let server = waiting(&dir, "new.db").start().await;
    let output = restore(&server, &file).await;
    assert_eq!(
        stdout(&output),
        format!(
            "{}: 0 events restored to the journal {id}\n",
            file.display()
        )
    );
    assert_eq!(hello(&server).await.journal_id, id);
}

// mu journal restore starts no server

#[tokio::test]
async fn a_restore_starts_no_server() {
    let dir = shared_dir();
    let (file, _) = backup_of_empty(&dir).await;
    let socket = dir.path().join("none.sock");
    let output = restore_on(&socket, &file).await;
    fails_with(&output, "--wait-for-restore");
    assert!(!socket.exists());
}

// A server can wait for a restore

#[tokio::test]
async fn an_autoconnect_world_waits() {
    let dir = shared_dir();
    let server = waiting(&dir, "new.db").fake_worlds(&[WORLD]).start().await;
    let states: Vec<_> = server
        .client()
        .list_worlds()
        .await
        .unwrap()
        .into_iter()
        .map(|world| (world.id, world.state))
        .collect();
    assert_eq!(
        states,
        [(
            WORLD.to_owned(),
            WorldState::WORLD_STATE_DISCONNECTED.into()
        )]
    );
    let refused = server.client().connect(WORLD).await.unwrap_err();
    assert_eq!(refused.code_name(), "failed_precondition");
    assert!(
        refused.message().contains("waits for a restore"),
        "{refused}"
    );
}

#[tokio::test]
async fn a_held_world_with_a_bad_script_records_nothing() {
    let (_game, listening) = game().await;
    let config = ConfigDir::tcp_world(listening.addr().port(), "autoconnect = true\n")
        .file("scripts/global/a.lua", "this is not lua (");
    let dir = shared_dir();
    let (file, _) = backup_of_empty(&dir).await;
    let server = waiting(&dir, "new.db")
        .arg("--config")
        .arg(config.path())
        .start()
        .await;
    still_waits(&server).await;
    let output = restore(&server, &file).await;
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    wait_until(BOUND, "the script error", async {
        while !events(&server)
            .await
            .iter()
            .any(|event| event.kind == EventKind::EVENT_KIND_SCRIPT_ERROR)
        {
            tokio::task::yield_now().await;
        }
    })
    .await;
}

// The worlds connect after a restore

#[tokio::test]
async fn the_worlds_connect_after_a_restore() {
    let dir = shared_dir();
    let (file, _) = backup_of_empty(&dir).await;
    let server = waiting(&dir, "new.db").fake_worlds(&[WORLD]).start().await;
    let output = restore(&server, &file).await;
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    server.up(WORLD).await;
}

// A wait for a restore needs a journal with no events

#[tokio::test]
async fn a_wait_on_a_journal_with_events_fails() {
    let dir = shared_dir();
    five_events(&dir).await;
    let output = waiting(&dir, "src.db").output().await;
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("the journal holds events"),
        "{}",
        stderr(&output)
    );
}

// A restart keeps --wait-for-restore

/// Runs `mu server restart` on `server` with `flags`, and waits until a server with another
/// instance id answers on its socket.
async fn restart(server: &ServerProcess, flags: &[&str]) {
    let before = hello(server).await.instance_id;
    let url = server_url(server.socket());
    let mut args = vec!["server", "restart", "--server", &url];
    args.extend_from_slice(flags);
    let output = mu_async(&args, &[]).await;
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    wait_until(BOUND, "the restarted server", async {
        loop {
            if let Ok(mut stream) = server.client().subscribe(1).await
                && let Ok(Some(message)) = stream.next().await
                && let Some(Message::Hello(hello)) = message.message
                && hello.instance_id != before
            {
                return;
            }
            tokio::task::yield_now().await;
        }
    })
    .await;
}

#[tokio::test]
async fn a_restart_after_a_restore_does_not_wait() {
    let dir = shared_dir();
    let (file, _) = backup_of_five(&dir).await;
    let server = waiting(&dir, "new.db").fake_worlds(&[WORLD]).start().await;
    let output = restore(&server, &file).await;
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    server.up(WORLD).await;
    restart(&server, &["--force"]).await;
    server.up(WORLD).await;
}

#[tokio::test]
async fn a_restart_while_waiting_keeps_the_autoconnect() {
    let dir = shared_dir();
    let (file, _) = backup_of_empty(&dir).await;
    let server = waiting(&dir, "new.db").fake_worlds(&[WORLD]).start().await;
    restart(&server, &[]).await;
    still_waits(&server).await;
    let output = restore(&server, &file).await;
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    server.up(WORLD).await;
}

#[tokio::test]
async fn the_world_of_an_event_after_a_rename() {
    let dir = shared_dir();
    let (_game, listening) = game().await;
    let conf = ConfigDir::tcp_world(listening.addr().port(), "");
    let server = on_file(&dir, "src.db")
        .arg("--config")
        .arg(conf.path())
        .start()
        .await;
    let client = server.client();
    client.connect(WORLD).await.unwrap();
    server.up(WORLD).await;
    client.send_text(WORLD, "one").await.unwrap();
    client.disconnect(WORLD).await.unwrap();
    wait_until(BOUND, "the disconnect", async {
        while client.list_worlds().await.unwrap()[0].state != WorldState::WORLD_STATE_DISCONNECTED {
            tokio::task::yield_now().await;
        }
    })
    .await;
    let url = server_url(server.socket());
    let rename = ["world", "rename", WORLD, "beta/bryn", "--server", &url];
    let output = mu_async(&rename, &[]).await;
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let file = dir.path().join("b.jsonl");
    let output = backup(&server, &file).await;
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = lines(&file);
    let events = &lines[1..];
    assert!(events.len() >= 3, "{events:?}");
    for event in events {
        assert_eq!(
            (&event["world"], &event["world_key"]),
            (&serde_json::json!("beta/bryn"), &events[0]["world_key"])
        );
    }
}
