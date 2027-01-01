//! The scenarios of the journal-backup capability, run on the built binary.

use std::collections::BTreeMap;
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::Output;
use std::sync::Arc;

use age::armor::{ArmoredReader, ArmoredWriter, Format};
use age::secrecy::{ExposeSecret as _, SecretString};
use age::{Decryptor, Encryptor, pq, scrypt};
use mu_proto::__buffa::oneof::subscribe_response::Message;
use mu_proto::{EventKind, Hello, WorldState};
use rusqlite::Connection;
use rustix::process::Signal;
use serde_json::Value;
use sha3::{Digest as _, Sha3_512};
use tempfile::TempDir;

use support::process::{
    BOUND, PtyVerb, ServerBuilder, ServerProcess, named, private_tempdir, server_url, wait_until,
};
use support::{ConfigDir, game, mode, mu_async, mu_stdin, stderr, stdout};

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
    support::succeeded(&output);
    let id = hello(&server).await.journal_id;
    stop(server).await;
    (file, id)
}

/// A backup `empty.jsonl` in `dir` of a journal with no events, and its journal id.
async fn backup_of_empty(dir: &Arc<TempDir>) -> (PathBuf, String) {
    let server = on_file(dir, "empty.db").start().await;
    let file = dir.path().join("empty.jsonl");
    let output = backup(&server, &file).await;
    support::succeeded(&output);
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
    assert_eq!(
        output.status.code(),
        Some(1),
        "{}\n{}",
        stderr(output),
        support::ended(output)
    );
    assert!(stderr(output).contains(text), "{}", stderr(output));
}

/// A server that waits for a restore still waits, with an empty journal.
/// The server refuses a connect of [`WORLD`] and holds no event. The session of the world
/// answers the connect only after it handled the notes of its start, so the count of the
/// events comes after them.
async fn still_waits(server: &ServerProcess) {
    let refused = server
        .client()
        .connect(&named(&server.client(), WORLD).await)
        .await
        .unwrap_err();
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
            Some(3),
            Some(id.as_str()),
            Some(0),
            Some(5)
        )
    );
    let mut genesis = b"mu-journal-v3\0".to_vec();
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
        "crates/mu-cli/schemas/journal-backup-v3.schema.json",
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
    support::succeeded(&output);
    let without_mu = |file: &Path| {
        let mut values = lines(file);
        values[0].as_object_mut().unwrap().remove("mu");
        values
    };
    assert_eq!(without_mu(&again), without_mu(&file));
}

// A restored journal has the identity of its backup

#[tokio::test]
async fn the_journal_goes_on_after_a_restore() {
    let dir = shared_dir();
    let (file, id) = backup_of_five(&dir).await;
    let server = waiting(&dir, "new.db").fake_worlds(&[WORLD]).start().await;
    let output = restore(&server, &file).await;
    support::succeeded(&output);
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
    support::succeeded(&output);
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
    support::succeeded(&output);
    holds(&server, 6).await;
    let again = dir.path().join("again.jsonl");
    let output = backup(&server, &again).await;
    support::succeeded(&output);
    let new = &lines(&again)[6];
    assert_eq!((new["seq"].as_u64(), &new["world_key"]), (Some(6), &key));
}

#[tokio::test]
async fn the_id_in_a_line_of_a_backup() {
    let dir = shared_dir();
    let server = on_file(&dir, "j.db").fake_worlds(&[WORLD]).start().await;
    holds(&server, 3).await;
    let worlds = server.client().list_worlds().await.unwrap();
    let id = &worlds[0].id;
    assert_eq!((worlds[0].name.as_str(), id.len()), (WORLD, 26));
    let file = dir.path().join("b.jsonl");
    let output = backup(&server, &file).await;
    support::succeeded(&output);
    let event = &lines(&file)[1];
    assert_eq!(
        (event["world"].as_str(), event["world_key"].as_str()),
        (Some(WORLD), Some(id.as_str()))
    );
}

// A restore gives each world the id of the backup

/// The `world_key` of the first event of the backup `file`.
fn key_of(file: &Path) -> String {
    let key = lines(file)[1]["world_key"].as_str().unwrap().to_owned();
    assert_eq!(key.len(), 26, "{key:?}");
    key
}

/// The id of each world of `client`, by the name of the world.
async fn ids(client: &mu_client::PortalClient) -> std::collections::BTreeMap<String, String> {
    let worlds = client.list_worlds().await.unwrap();
    worlds
        .into_iter()
        .map(|world| (world.name, world.id))
        .collect()
}

#[tokio::test]
async fn a_world_of_the_backup() {
    const BRYN: &str = "beta/bryn";
    let dir = shared_dir();
    let (file, _) = backup_of_five(&dir).await;
    let key = key_of(&file);
    let worlds = [WORLD, BRYN];
    let server = waiting(&dir, "new.db").fake_worlds(&worlds).start().await;
    let before = ids(&server.client()).await;
    assert_ne!(before[WORLD], key);

    let output = restore(&server, &file).await;
    support::succeeded(&output);
    let after = ids(&server.client()).await;
    assert_eq!(after[WORLD], key);
    assert_eq!(after[BRYN].len(), 26);
    assert_ne!(after[BRYN], key);
    assert_ne!(after[BRYN], before[BRYN]);
}

#[tokio::test]
async fn a_client_that_reads_the_list() {
    let dir = shared_dir();
    let (file, _) = backup_of_five(&dir).await;
    let key = key_of(&file);
    let server = waiting(&dir, "new.db").fake_worlds(&[WORLD]).start().await;
    let client = server.client();
    let mut watch = client.watch_config().await.unwrap();
    let mut changes = async || {
        let message = wait_until(BOUND, "a message of the watch", watch.next()).await;
        message.unwrap().expect("an open watch").list_changes
    };
    let start = changes().await;

    let output = restore(&server, &file).await;
    support::succeeded(&output);
    assert!(changes().await > start);
    assert_eq!(ids(&client).await[WORLD], key);
}

#[tokio::test]
async fn a_restore_with_no_loaded_world() {
    let dir = shared_dir();
    let (file, _) = backup_of_five(&dir).await;
    let server = waiting(&dir, "new.db").start().await;
    let client = server.client();
    assert_eq!(client.list_worlds().await.unwrap(), []);
    let mut watch = client.watch_config().await.unwrap();
    let mut changes = async || {
        let message = wait_until(BOUND, "a message of the watch", watch.next()).await;
        message.unwrap().expect("an open watch").list_changes
    };
    let start = changes().await;

    let output = restore(&server, &file).await;
    support::succeeded(&output);
    assert!(changes().await > start);
}

#[tokio::test]
async fn the_id_of_the_world_after_a_restore() {
    let dir = shared_dir();
    let (file, _) = backup_of_five(&dir).await;
    let key = key_of(&file);
    let game = mu_fake_server::ScriptedGame::new(mu_fake_server::Script::new().send("go\r\n"));
    let listening = game.listen().await.unwrap();
    let config = ConfigDir::tcp_world(listening.addr().port(), "autoconnect = true\n")
        .file("scripts/global/a.lua", support::ID_SCRIPT);
    let snapshot = mu_core::world::DirSnapshot::take(config.path()).unwrap();
    let journal = mu_core::FileJournal::open(&dir.path().join("new.db")).unwrap();
    let host = mu_server::HostBuilder::new(Some(config.path()), snapshot)
        .handler(Arc::new(support::Go))
        .journal(Arc::new(journal))
        .wait_for_restore(true);
    let server = support::InTest::start(host);
    assert_ne!(ids(&server.client()).await[WORLD], key);

    let output = restore_on(server.socket(), &file).await;
    support::succeeded(&output);
    // The world connects after the restore, and the game then says `go`.
    assert_eq!(support::lines_at(&game, 1).await, [key]);
}

// A restore leaves out each prompt with no visible text

/// A copy of the backup of the fixtures with seven events as `b.jsonl` in `dir`. The events 2, 5
/// and 7 are prompts with no visible text.
fn with_empty_prompts(dir: &TempDir) -> PathBuf {
    let file = dir.path().join("b.jsonl");
    std::fs::copy(
        support::fixture_path("journal-backup-v2-prompts.jsonl"),
        &file,
    )
    .unwrap();
    file
}

#[tokio::test]
async fn a_restore_of_a_backup_with_empty_prompts() {
    let dir = shared_dir();
    let file = with_empty_prompts(&dir);
    let old = lines(&file);
    let server = waiting(&dir, "new.db").start().await;
    let output = restore(&server, &file).await;
    let new = hello(&server).await.journal_id;
    let shown = file.display();
    assert_eq!(
        (stdout(&output), output.status.code()),
        (
            format!(
                "{shown}: 4 events restored to the journal {new}\n\
                 {shown}: left out 3 prompts with no visible text\n"
            ),
            Some(0)
        ),
        "{}",
        support::ended(&output)
    );
    assert_ne!(Some(new.as_str()), old[0]["journal_id"].as_str());
    let logged = server.wait_stderr(|line| {
        line.contains("3 prompts with no visible text") && line.contains(new.as_str())
    });
    wait_until(BOUND, "line of the restore", logged)
        .await
        .expect("the server runs");
    let seen: Vec<_> = events(&server)
        .await
        .into_iter()
        .map(|event| (event.seq, event.id, event.text))
        .collect();
    let kept: Vec<_> = [1, 3, 4, 6]
        .into_iter()
        .zip(1..)
        .map(|(line, seq)| {
            let text = |key: &str| old[line][key].as_str().unwrap().to_owned();
            (seq, text("id"), text("text"))
        })
        .collect();
    assert_eq!(seen, kept);
    stop(server).await;
    // The start checks the chain of the file.
    let server = on_file(&dir, "new.db").start().await;
    let hello = hello(&server).await;
    assert_eq!((hello.journal_id, hello.last_seq), (new, 4));
}

#[tokio::test]
async fn a_restore_that_leaves_out_one_prompt() {
    let dir = shared_dir();
    let file = changed(&with_empty_prompts(&dir), "one.jsonl", |values| {
        values.truncate(4);
        values[0]["last_seq"] = values[3]["seq"].clone();
        values[0]["last_hash"] = values[3]["hash"].clone();
    });
    let server = waiting(&dir, "new.db").start().await;
    let output = restore(&server, &file).await;
    let out = stdout(&output);
    let left_out = format!("{}: left out 1 prompt with no visible text", file.display());
    assert_eq!(
        out.lines().nth(1),
        Some(left_out.as_str()),
        "{out}{}",
        stderr(&output)
    );
}

#[tokio::test]
async fn a_changed_empty_prompt_is_refused() {
    let dir = shared_dir();
    let file = changed(&with_empty_prompts(&dir), "changed.jsonl", |values| {
        values[2]["text"] = "  ".into();
    });
    let server = waiting(&dir, "new.db").fake_worlds(&[WORLD]).start().await;
    fails_with(&restore(&server, &file).await, "line 3");
    still_waits(&server).await;
}

// A restore reads a version 1 backup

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
async fn a_backup_of_the_restored_journal_has_the_version_3() {
    let dir = shared_dir();
    let file = version_1(&dir);
    let server = waiting(&dir, "new.db").start().await;
    let output = restore(&server, &file).await;
    support::succeeded(&output);
    let again = dir.path().join("b2.jsonl");
    let output = backup(&server, &again).await;
    support::succeeded(&output);
    let values = lines(&again);
    assert_eq!(values[0]["version"].as_u64(), Some(3));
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

// A restore reads a version 2 backup

/// A copy of the version 2 backup of the fixtures as `b2.jsonl` in `dir`. It holds the events 1
/// to 5 of `alpha/aria`: the event 1 is in the stream `old`, and the event 2 answers a command
/// of mu.
fn version_2(dir: &TempDir) -> PathBuf {
    let file = dir.path().join("b2.jsonl");
    std::fs::copy(support::fixture_path("journal-backup-v2.jsonl"), &file).unwrap();
    file
}

#[tokio::test]
async fn a_restore_of_a_version_2_backup() {
    let dir = shared_dir();
    let file = changed(&version_2(&dir), "two.jsonl", |values| {
        values.truncate(3);
        values[0]["last_seq"] = values[2]["seq"].clone();
        values[0]["last_hash"] = values[2]["hash"].clone();
    });
    let id = lines(&file)[0]["journal_id"].as_str().unwrap().to_owned();
    let server = waiting(&dir, "new.db").start().await;
    let output = restore(&server, &file).await;
    assert_eq!(
        stdout(&output),
        format!(
            "{}: 2 events restored to the journal {id}\n",
            file.display()
        ),
        "{}",
        stderr(&output)
    );
    let seen: Vec<_> = events(&server)
        .await
        .into_iter()
        .map(|event| (event.text, event.streams))
        .collect();
    let line = |text: &str, stream: &str| (text.to_owned(), vec![stream.to_owned()]);
    assert_eq!(
        seen,
        [
            line("Bob waves.", "main"),
            line("Bob  1:02  3m", "__player_names")
        ]
    );
    stop(server).await;
    // The start checks the chain of the restored file.
    let server = on_file(&dir, "new.db").start().await;
    let hello = hello(&server).await;
    assert_eq!((hello.journal_id, hello.last_seq), (id, 2));
}

/// Restores the version 2 backup of the fixtures, changed by `change`, into a server that waits,
/// and gives the output. The server still waits after the refusal.
async fn refused_version_2(name: &str, change: impl FnOnce(&mut Vec<Value>)) -> Output {
    let dir = shared_dir();
    let bad = changed(&version_2(&dir), name, change);
    let server = waiting(&dir, "new.db").fake_worlds(&[WORLD]).start().await;
    let output = restore(&server, &bad).await;
    still_waits(&server).await;
    output
}

#[tokio::test]
async fn a_changed_stream_in_a_version_2_backup() {
    let output = refused_version_2("stream.jsonl", |values| {
        values[3]["streams"] = vec!["other"].into();
    })
    .await;
    fails_with(&output, "line 4");
}

// An event holds metadata

/// The hash of the event line `line` of the version 3 after the hash `previous`.
fn hash_after(previous: &[u8], line: &Value) -> Vec<u8> {
    let with_length = |text: &str| {
        let mut bytes = (text.len() as u64).to_be_bytes().to_vec();
        bytes.extend(text.as_bytes());
        bytes
    };
    let id = |key: &str| {
        ulid::Ulid::from_string(line[key].as_str().unwrap())
            .unwrap()
            .to_bytes()
    };
    let number = |key: &str| line[key].as_u64().unwrap().to_be_bytes();
    let mut message = previous.to_vec();
    message.extend(number("seq"));
    message.extend(id("id"));
    message.extend(id("origin_journal"));
    message.extend(number("origin_seq"));
    message.extend(id("world_key"));
    for key in ["kind", "source", "text"] {
        message.extend(with_length(line[key].as_str().unwrap()));
    }
    let time_ns: i64 = line["time_ns"].as_str().unwrap().parse().unwrap();
    message.extend(time_ns.to_be_bytes());
    message.extend(number("depth"));
    // The hash takes the keys in the order of their bytes. The table of `serde_json` can keep the
    // order of the file.
    let metadata: BTreeMap<_, _> = line["metadata"].as_object().unwrap().iter().collect();
    message.extend((metadata.len() as u64).to_be_bytes());
    for (key, value) in metadata {
        message.extend(with_length(key));
        message.extend(with_length(value.as_str().unwrap()));
    }
    Sha3_512::digest(&message).to_vec()
}

/// A version 3 backup `name` in `dir` with the one event 1, the line `Bob waves.` with the
/// metadata `key` = `value`, and with hashes that match.
async fn with_metadata(dir: &Arc<TempDir>, name: &str, key: &str, value: &str) -> PathBuf {
    let (file, _) = backup_of_five(dir).await;
    changed(&file, name, |values| {
        values.truncate(2);
        values[1]["kind"] = "line".into();
        values[1]["source"] = "game".into();
        values[1]["text"] = "Bob waves.".into();
        values[1]["metadata"] = serde_json::json!({ key: value });
        let anchor = hex::decode(values[0]["anchor_hash"].as_str().unwrap()).unwrap();
        let hash = hex::encode(hash_after(&anchor, &values[1]));
        values[1]["hash"] = hash.as_str().into();
        values[0]["last_seq"] = 1.into();
        values[0]["last_hash"] = hash.into();
    })
}

#[tokio::test]
async fn the_metadata_of_an_event_line() {
    let dir = shared_dir();
    let path = dir.path().join("j.db");
    let journal = mu_core::FileJournal::open(&path).unwrap();
    for (text, metadata) in [
        ("Bob waves.", mu_core::Metadata::default()),
        ("Bob  1:02  3m", mu_core::Metadata::player_names()),
    ] {
        let event = mu_core::NewEvent {
            world: WORLD.parse().unwrap(),
            kind: mu_core::EventKind::Line,
            source: mu_core::Source::Game,
            text: text.to_owned(),
            depth: 0,
            metadata,
            streams: mu_config::stream::Streams::main(),
            ways: mu_config::Ways::NONE,
        };
        mu_core::Journal::append(&journal, &event).unwrap();
    }
    drop(journal);
    let server = on_file(&dir, "j.db").start().await;
    let file = dir.path().join("b.jsonl");
    support::succeeded(&backup(&server, &file).await);
    let values = lines(&file);
    assert_eq!(values.len(), 3);
    assert_eq!(values[1]["metadata"], serde_json::json!({}));
    assert_eq!(
        values[2]["metadata"],
        serde_json::json!({ "mu.reply": "player_names" })
    );
    let with_streams = values.iter().filter(|line| line.get("streams").is_some());
    assert_eq!(with_streams.count(), 0);
}

#[tokio::test]
async fn metadata_of_4096_bytes_and_one_more() {
    let dir = shared_dir();
    let most = with_metadata(&dir, "most.jsonl", "x.a", &"v".repeat(4093)).await;
    let server = waiting(&dir, "most.db").start().await;
    support::succeeded(&restore(&server, &most).await);
    assert_eq!(hello(&server).await.last_seq, 1);
    stop(server).await;

    let dir = shared_dir();
    let more = with_metadata(&dir, "more.jsonl", "x.a", &"v".repeat(4094)).await;
    let server = waiting(&dir, "more.db").fake_worlds(&[WORLD]).start().await;
    fails_with(&restore(&server, &more).await, "line 2");
    still_waits(&server).await;
}

#[tokio::test]
async fn a_key_two_times_in_a_backup_line() {
    let dir = shared_dir();
    let file = with_metadata(&dir, "b.jsonl", "x.a", "2").await;
    let once = std::fs::read_to_string(&file).unwrap();
    let twice = once.replace(r#"{"x.a":"2"}"#, r#"{"x.a":"1","x.a":"2"}"#);
    assert_ne!(once, twice);
    std::fs::write(&file, twice).unwrap();
    let server = waiting(&dir, "new.db").fake_worlds(&[WORLD]).start().await;
    fails_with(&restore(&server, &file).await, "line 2");
    still_waits(&server).await;
}

// An unknown key of the metadata stays

#[tokio::test]
async fn a_key_of_a_later_build() {
    let dir = shared_dir();
    let file = with_metadata(&dir, "b.jsonl", "mu.later", "x").await;
    let server = waiting(&dir, "new.db").start().await;
    support::succeeded(&restore(&server, &file).await);
    let again = dir.path().join("c.jsonl");
    support::succeeded(&backup(&server, &again).await);
    let (old, new) = (lines(&file).remove(1), lines(&again).remove(1));
    assert_eq!(new["metadata"], serde_json::json!({ "mu.later": "x" }));
    assert_eq!(new["hash"], old["hash"]);
    let seen: Vec<_> = events(&server)
        .await
        .into_iter()
        .map(|event| (event.text, event.streams))
        .collect();
    assert_eq!(seen, [("Bob waves.".to_owned(), vec!["main".to_owned()])]);
}

// A restore refuses a journal that holds events

#[tokio::test]
async fn a_restore_into_a_journal_with_events_fails() {
    let dir = shared_dir();
    let (file, _) = backup_of_five(&dir).await;
    let server = on_file(&dir, "src.db").start().await;
    let output = restore(&server, &file).await;
    fails_with(&output, "the journal holds events");
    // A start with the flag refuses such a journal too, so the error does not name it.
    assert!(!stderr(&output).contains("--wait-for-restore"));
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

// A restore needs a server that waits for it

#[tokio::test]
async fn a_restore_needs_the_flag() {
    let dir = shared_dir();
    let (file, _) = backup_of_five(&dir).await;
    let server = on_file(&dir, "new.db").start().await;
    let id = hello(&server).await.journal_id;
    let output = restore(&server, &file).await;
    fails_with(
        &output,
        "the server does not wait for a restore: start it with mu server --wait-for-restore",
    );
    assert_eq!(hello(&server).await.journal_id, id);
    assert!(!dir.path().join("new.db.new").exists());
}

#[tokio::test]
async fn a_second_restore_after_an_empty_backup() {
    let dir = shared_dir();
    let (empty, _) = backup_of_empty(&dir).await;
    let (file, _) = backup_of_five(&dir).await;
    let server = waiting(&dir, "new.db").start().await;
    support::succeeded(&restore(&server, &empty).await);
    fails_with(&restore(&server, &file).await, "--wait-for-restore");
    assert_eq!(hello(&server).await.last_seq, 0);
}

// A restore refuses a backup that fails its check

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
    let output = refused_version_2("nokey.jsonl", |values| {
        values[3].as_object_mut().unwrap().remove("world_key");
    })
    .await;
    fails_with(&output, "line 4");
}

#[tokio::test]
async fn an_id_with_two_world_names_is_refused() {
    // The hash covers the id and not the name, so only the check of the ids finds this line.
    let output = refused_version_2("twoids.jsonl", |values| {
        values[3]["world"] = "beta/bryn".into();
    })
    .await;
    fails_with(&output, "line 4");
    fails_with(&output, "names the worlds alpha/aria and beta/bryn");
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
    let output = refused("later.jsonl", |values| values[0]["version"] = 4.into()).await;
    fails_with(&output, "line 1");
    assert!(
        stderr(&output).contains("version is 4"),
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
        .map(|world| (world.name, world.state))
        .collect();
    assert_eq!(
        states,
        [(
            WORLD.to_owned(),
            WorldState::WORLD_STATE_DISCONNECTED.into()
        )]
    );
    let refused = server
        .client()
        .connect(&named(&server.client(), WORLD).await)
        .await
        .unwrap_err();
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
    support::succeeded(&output);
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
    support::succeeded(&output);
    server.up(WORLD).await;
}

// A wait for a restore needs a journal with no events

#[tokio::test]
async fn a_wait_on_a_journal_with_events_fails() {
    let dir = shared_dir();
    five_events(&dir).await;
    let output = waiting(&dir, "src.db").output().await;
    assert_eq!(output.status.code(), Some(1), "{}", support::ended(&output));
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
    support::succeeded(&output);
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
    support::succeeded(&output);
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
    support::succeeded(&output);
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
    client.connect(&named(&client, WORLD).await).await.unwrap();
    server.up(WORLD).await;
    client.send_text(WORLD, "one").await.unwrap();
    client
        .disconnect(&named(&client, WORLD).await)
        .await
        .unwrap();
    wait_until(BOUND, "the disconnect", async {
        while client.list_worlds().await.unwrap()[0].state != WorldState::WORLD_STATE_DISCONNECTED {
            tokio::task::yield_now().await;
        }
    })
    .await;
    let url = server_url(server.socket());
    let rename = ["world", "rename", WORLD, "beta/bryn", "--server", &url];
    let output = mu_async(&rename, &[]).await;
    support::succeeded(&output);
    let file = dir.path().join("b.jsonl");
    let output = backup(&server, &file).await;
    support::succeeded(&output);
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

// The encryption of a backup

const PASSPHRASE: &str = "made-up phrase";

/// The size of one encrypted part of an age file, without its tag.
const PART: usize = 64 * 1024;

/// Runs `mu journal <args>` on the server of `socket` with `input` on stdin, off the runtime of
/// the test.
async fn journal_stdin(socket: &Path, args: &[&str], input: &str) -> Output {
    let mut all = vec!["journal".to_owned()];
    all.extend(args.iter().map(|&arg| arg.to_owned()));
    all.extend(["--server".to_owned(), server_url(socket)]);
    let input = input.to_owned();
    tokio::task::spawn_blocking(move || {
        let args: Vec<&str> = all.iter().map(String::as_str).collect();
        mu_stdin(&args, &[], input.as_bytes())
    })
    .await
    .unwrap()
}

/// Runs `mu journal <args>` on the server of `socket` with an empty stdin.
async fn journal(socket: &Path, args: &[&str]) -> Output {
    journal_stdin(socket, args, "").await
}

/// Starts `mu journal <args>` on the server of `socket` on a terminal.
fn journal_on_a_terminal(socket: &Path, args: &[&str]) -> PtyVerb {
    let url = server_url(socket);
    PtyVerb::start(&[&["journal"], args, &["--server", &url]].concat())
}

fn path(file: &Path) -> &str {
    file.to_str().unwrap()
}

/// The text of the secret key `key`, as an identity file holds it.
fn secret(key: &pq::Identity) -> String {
    key.to_string().expose_secret().to_owned()
}

/// The file `name` in `dir` with `text`.
fn file_with(dir: &TempDir, name: &str, text: &str) -> PathBuf {
    let file = dir.path().join(name);
    std::fs::write(&file, text).unwrap();
    file
}

/// The text that `identity` decrypts from the age file `file`.
fn decrypted(file: &Path, identity: &dyn age::Identity) -> String {
    let bytes = std::fs::read(file).unwrap();
    let mut text = String::new();
    Decryptor::new_buffered(ArmoredReader::new(bytes.as_slice()))
        .unwrap()
        .decrypt(std::iter::once(identity))
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
    text
}

/// `text` as an age file for `recipient`.
fn encrypted(text: &[u8], recipient: &dyn age::Recipient) -> Vec<u8> {
    let encryptor = Encryptor::with_recipients(std::iter::once(recipient)).unwrap();
    let mut out = encryptor.wrap_output(Vec::new()).unwrap();
    out.write_all(text).unwrap();
    out.finish().unwrap()
}

/// `text` with spaces before its last line end, so that it is `length` bytes long.
fn padded(text: &str, length: usize) -> String {
    let body = text.strip_suffix('\n').unwrap();
    format!("{body}{}\n", " ".repeat(length - text.len()))
}

/// A backup of five events, and a key to encrypt it to.
struct Sealed {
    dir: Arc<TempDir>,
    plain: PathBuf,
    journal_id: String,
    key: pq::Identity,
    /// The identity file of `key`.
    identity: PathBuf,
}

impl Sealed {
    /// A plain backup of five events and a new key.
    async fn new() -> Self {
        let dir = shared_dir();
        let (plain, journal_id) = backup_of_five(&dir).await;
        let key = pq::Identity::generate();
        let identity = file_with(&dir, "key.txt", &format!("# a key\n\n{}\n", secret(&key)));
        Self {
            dir,
            plain,
            journal_id,
            key,
            identity,
        }
    }

    fn text(&self) -> String {
        std::fs::read_to_string(&self.plain).unwrap()
    }

    /// `text` encrypted to the key, with `change` applied to the bytes, as the file `b.age`.
    fn seal(&self, text: &str, change: impl FnOnce(&mut Vec<u8>)) -> PathBuf {
        let mut bytes = encrypted(text.as_bytes(), &self.key.to_public());
        change(&mut bytes);
        let file = self.dir.path().join("b.age");
        std::fs::write(&file, bytes).unwrap();
        file
    }

    /// The backup encrypted with [`PASSPHRASE`], as the file `p.age`.
    fn with_passphrase(&self) -> PathBuf {
        let mut recipient = scrypt::Recipient::new(SecretString::from(PASSPHRASE));
        // A low cost keeps the test fast.
        recipient.set_work_factor(2);
        let file = self.dir.path().join("p.age");
        std::fs::write(&file, encrypted(self.text().as_bytes(), &recipient)).unwrap();
        file
    }

    async fn waiting(&self) -> ServerProcess {
        waiting(&self.dir, "new.db")
            .fake_worlds(&[WORLD])
            .start()
            .await
    }

    /// Restores `file` with `args` and `input` into a server that waits. The restore must fail
    /// with `text`, and the server still waits.
    async fn refuses(&self, file: &Path, args: &[&str], input: &str, text: &str) -> Output {
        let server = self.waiting().await;
        let args = [&["restore", path(file)], args].concat();
        let output = journal_stdin(server.socket(), &args, input).await;
        fails_with(&output, text);
        still_waits(&server).await;
        // The next server of the test can take the same socket and journal file.
        stop(server).await;
        output
    }

    /// [`Self::refuses`] with the identity file of the key.
    async fn refuses_with_key(&self, file: &Path, text: &str) {
        self.refuses(file, &["--identity", path(&self.identity)], "", text)
            .await;
    }

    /// Restores `file` with `args` and `input`, which must restore five events.
    async fn restores(&self, file: &Path, args: &[&str], input: &str) -> ServerProcess {
        let server = waiting(&self.dir, "new.db").start().await;
        let args = [&["restore", path(file)], args].concat();
        let output = journal_stdin(server.socket(), &args, input).await;
        assert_eq!(
            stdout(&output),
            format!(
                "{}: 5 events restored to the journal {}\n",
                file.display(),
                self.journal_id
            ),
            "{}",
            stderr(&output)
        );
        support::succeeded(&output);
        server
    }
}

const DAMAGED: &str = "the backup is damaged or ends early";

/// The two backups hold the same lines.
fn same_lines(one: &str, other: &str) {
    let values = |text: &str| -> Vec<Value> {
        text.lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    };
    assert_eq!(values(one), values(other));
}

// A backup can be encrypted to public keys

#[tokio::test]
async fn a_backup_for_a_recipients_file() {
    let sealed = Sealed::new().await;
    let keys = file_with(
        &sealed.dir,
        "keys.txt",
        &format!("# a comment\n\n{}\n", sealed.key.to_public()),
    );
    let server = on_file(&sealed.dir, "src.db").start().await;
    let file = sealed.dir.path().join("b.age");
    let args = ["backup", path(&file), "--recipients-file", path(&keys)];
    let output = journal(server.socket(), &args).await;
    assert_eq!(
        stdout(&output),
        format!(
            "{}: 5 events of the journal {}\n",
            file.display(),
            sealed.journal_id
        ),
        "{}",
        stderr(&output)
    );
    assert_eq!(mode(&file), 0o600);
    same_lines(&decrypted(&file, &sealed.key), &sealed.text());
}

#[tokio::test]
async fn a_backup_for_two_recipients() {
    let sealed = Sealed::new().await;
    let other = pq::Identity::generate();
    let keys = file_with(&sealed.dir, "keys.txt", &other.to_public().to_string());
    let server = on_file(&sealed.dir, "src.db").start().await;
    let file = sealed.dir.path().join("b.age");
    let key = sealed.key.to_public().to_string();
    let args = [
        "backup",
        path(&file),
        "--recipient",
        &key,
        "--recipients-file",
        path(&keys),
    ];
    let output = journal(server.socket(), &args).await;
    support::succeeded(&output);
    for identity in [&sealed.key, &other] {
        same_lines(&decrypted(&file, identity), &sealed.text());
    }
}

// An encrypted backup is an age file with the lines of a plain backup

#[tokio::test]
async fn an_empty_journal_for_a_recipient() {
    let dir = shared_dir();
    let server = on_file(&dir, "j.db").start().await;
    let key = pq::Identity::generate();
    let file = dir.path().join("b.age");
    let public = key.to_public().to_string();
    let args = ["backup", path(&file), "--recipient", &public];
    let output = journal(server.socket(), &args).await;
    support::succeeded(&output);
    let text = decrypted(&file, &key);
    let header: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        (text.lines().count(), header["version"].as_u64()),
        (1, Some(3))
    );
}

#[tokio::test]
async fn a_file_that_exists_asks_for_no_backup_passphrase() {
    let dir = shared_dir();
    let file = file_with(&dir, "b.age", "keep");
    let socket = dir.path().join("none.sock");
    let mut verb = journal_on_a_terminal(&socket, &["backup", path(&file), "--passphrase"]);
    assert_eq!(verb.exit_code().await, 1);
    let shown = String::from_utf8_lossy(&verb.output()).into_owned();
    assert!(shown.contains("something is at the path"), "{shown}");
    assert!(!shown.contains("passphrase for"), "{shown}");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "keep");
}

// A backup can be encrypted with a passphrase

#[tokio::test]
async fn a_backup_passphrase_on_stdin() {
    let sealed = Sealed::new().await;
    let server = on_file(&sealed.dir, "src.db").start().await;
    let file = sealed.dir.path().join("b.age");
    let args = ["backup", path(&file), "--passphrase"];
    let output = journal_stdin(server.socket(), &args, &format!("{PASSPHRASE}\n")).await;
    support::succeeded(&output);
    let identity = scrypt::Identity::new(SecretString::from(PASSPHRASE));
    same_lines(&decrypted(&file, &identity), &sealed.text());
}

#[tokio::test]
async fn a_backup_passphrase_on_a_terminal() {
    let dir = shared_dir();
    let server = on_file(&dir, "j.db").start().await;
    let file = dir.path().join("b.age");
    let args = ["backup", path(&file), "--passphrase"];
    let mut verb = journal_on_a_terminal(server.socket(), &args);
    verb.answer("b.age: ", PASSPHRASE).await;
    verb.answer("passphrase again: ", PASSPHRASE).await;
    assert_eq!(verb.exit_code().await, 0);
    let shown = String::from_utf8_lossy(&verb.output()).into_owned();
    assert!(!shown.contains(PASSPHRASE), "{shown}");
    assert!(file.exists());
}

#[tokio::test]
async fn two_backup_passphrases_that_differ() {
    let dir = shared_dir();
    let file = dir.path().join("b.age");
    let socket = dir.path().join("none.sock");
    let mut verb = journal_on_a_terminal(&socket, &["backup", path(&file), "--passphrase"]);
    verb.answer("b.age: ", PASSPHRASE).await;
    verb.answer("passphrase again: ", "another phrase").await;
    assert_eq!(verb.exit_code().await, 1);
    let shown = String::from_utf8_lossy(&verb.output()).into_owned();
    assert!(shown.contains("the two answers differ"), "{shown}");
    assert_eq!((file.exists(), socket.exists()), (false, false));
}

#[tokio::test]
async fn an_empty_backup_passphrase() {
    let dir = shared_dir();
    let file = dir.path().join("b.age");
    let socket = dir.path().join("none.sock");
    let output = journal(&socket, &["backup", path(&file), "--passphrase"]).await;
    fails_with(&output, "stdin gave no passphrase");
    assert!(!file.exists());
}

#[tokio::test]
async fn a_backup_passphrase_with_a_key() {
    let dir = shared_dir();
    let file = dir.path().join("b.age");
    let socket = dir.path().join("none.sock");
    for option in ["--recipient", "--recipients-file"] {
        let args = ["backup", path(&file), "--passphrase", option, "value"];
        let output = journal(&socket, &args).await;
        assert_eq!(output.status.code(), Some(2), "{}", support::ended(&output));
        for name in ["--passphrase", option] {
            assert!(stderr(&output).contains(name), "{}", stderr(&output));
        }
    }
}

// A backup refuses a key that it cannot use

/// Runs a backup with `option` and `value` and no server. It must fail with each of `texts`, and
/// make no file and no server.
async fn refused_key(dir: &TempDir, option: &str, value: &str, texts: &[&str]) -> Output {
    let file = dir.path().join("b.age");
    let socket = dir.path().join("none.sock");
    let output = journal(&socket, &["backup", path(&file), option, value]).await;
    for text in texts {
        fails_with(&output, text);
    }
    assert_eq!((file.exists(), socket.exists()), (false, false));
    output
}

#[tokio::test]
async fn a_secret_key_as_a_recipient_is_not_shown() {
    let dir = shared_dir();
    let secret = secret(&pq::Identity::generate());
    let output = refused_key(&dir, "--recipient", &secret, &["--recipient", "age1pq1"]).await;
    assert!(!stderr(&output).contains(&secret), "{}", stderr(&output));
}

#[tokio::test]
async fn a_cut_key_as_a_recipient() {
    let dir = shared_dir();
    let mut key = pq::Identity::generate().to_public().to_string();
    key.truncate(1000);
    refused_key(&dir, "--recipient", &key, &["--recipient", "is incomplete"]).await;
}

#[tokio::test]
async fn a_bad_line_in_a_recipients_file() {
    // The public key of the example in the age documentation, which is a classic key.
    const CLASSIC: &str = "age1ql3z7hjy54pw3hyww5ayyfg7zqgvc7w3j2elw8zmrj2kg5sfn9aqmcac8p";
    let dir = shared_dir();
    let key = pq::Identity::generate().to_public();
    let keys = file_with(&dir, "keys.txt", &format!("{key}\n{CLASSIC}\n"));
    let texts = [path(&keys), "line 2"];
    let output = refused_key(&dir, "--recipients-file", path(&keys), &texts).await;
    assert!(!stderr(&output).contains(CLASSIC), "{}", stderr(&output));
}

#[tokio::test]
async fn a_missing_recipients_file() {
    let dir = shared_dir();
    let keys = dir.path().join("none.txt");
    refused_key(&dir, "--recipients-file", path(&keys), &[path(&keys)]).await;
}

#[tokio::test]
async fn a_recipients_file_with_no_key() {
    let dir = shared_dir();
    let keys = file_with(&dir, "keys.txt", "# a comment\n");
    let texts = [path(&keys), "holds no public key"];
    refused_key(&dir, "--recipients-file", path(&keys), &texts).await;
}

// A restore reads the secret key from a file

#[tokio::test]
async fn a_restore_with_an_identity_file() {
    let sealed = Sealed::new().await;
    let file = sealed.seal(&sealed.text(), |_| {});
    let server = sealed
        .restores(&file, &["--identity", path(&sealed.identity)], "")
        .await;
    stop(server).await;
    let server = on_file(&sealed.dir, "new.db").start().await;
    let again = sealed.dir.path().join("again.jsonl");
    let output = backup(&server, &again).await;
    support::succeeded(&output);
    same_lines(&std::fs::read_to_string(&again).unwrap(), &sealed.text());
}

#[tokio::test]
async fn a_restore_with_the_second_identity_file() {
    let sealed = Sealed::new().await;
    let file = sealed.seal(&sealed.text(), |_| {});
    let other = secret(&pq::Identity::generate());
    let other = file_with(&sealed.dir, "other.txt", &other);
    let args = [
        "--identity",
        path(&other),
        "--identity",
        path(&sealed.identity),
    ];
    sealed.restores(&file, &args, "").await;
}

#[tokio::test]
async fn a_restore_with_a_secret_key_from_a_pipe() {
    let sealed = Sealed::new().await;
    let file = sealed.seal(&sealed.text(), |_| {});
    sealed
        .restores(&file, &["--identity", "/dev/stdin"], &secret(&sealed.key))
        .await;
}

// A restore detects an encrypted backup

#[tokio::test]
async fn a_restore_of_the_text_form() {
    let sealed = Sealed::new().await;
    let file = sealed.seal(&sealed.text(), |bytes| {
        let mut out = ArmoredWriter::wrap_output(Vec::new(), Format::AsciiArmor).unwrap();
        out.write_all(bytes).unwrap();
        *bytes = out.finish().unwrap();
    });
    sealed
        .restores(&file, &["--identity", path(&sealed.identity)], "")
        .await;
}

#[tokio::test]
async fn a_restore_of_an_encrypted_version_1_backup() {
    let sealed = Sealed::new().await;
    let old = std::fs::read_to_string(version_1(&sealed.dir)).unwrap();
    let file = sealed.seal(&old, |_| {});
    let server = waiting(&sealed.dir, "new.db").start().await;
    let args = ["restore", path(&file), "--identity", path(&sealed.identity)];
    let output = journal(server.socket(), &args).await;
    assert!(
        stdout(&output).contains("5 events restored"),
        "{}",
        stderr(&output)
    );
    support::succeeded(&output);
}

#[tokio::test]
async fn a_changed_text_inside_an_encrypted_backup() {
    let sealed = Sealed::new().await;
    let bad = changed(&sealed.plain, "text.jsonl", |values| {
        values[3]["text"] = "changed".into();
    });
    let file = sealed.seal(&std::fs::read_to_string(bad).unwrap(), |_| {});
    sealed.refuses_with_key(&file, "line 4").await;
}

// A restore asks for the passphrase of a backup

#[tokio::test]
async fn a_restore_passphrase_on_stdin() {
    let sealed = Sealed::new().await;
    let file = sealed.with_passphrase();
    sealed
        .restores(&file, &[], &format!("{PASSPHRASE}\n"))
        .await;
}

#[tokio::test]
async fn a_restore_passphrase_on_a_terminal() {
    let sealed = Sealed::new().await;
    let file = sealed.with_passphrase();
    let server = waiting(&sealed.dir, "new.db").start().await;
    let mut verb = journal_on_a_terminal(server.socket(), &["restore", path(&file)]);
    verb.answer("p.age: ", PASSPHRASE).await;
    assert_eq!(verb.exit_code().await, 0);
    let shown = String::from_utf8_lossy(&verb.output()).into_owned();
    assert!(!shown.contains(PASSPHRASE), "{shown}");
    assert_eq!(hello(&server).await.last_seq, 5);
}

#[tokio::test]
async fn an_empty_restore_passphrase() {
    let sealed = Sealed::new().await;
    let file = sealed.with_passphrase();
    sealed
        .refuses(&file, &[], "", "stdin gave no passphrase")
        .await;
}

#[tokio::test]
async fn an_empty_restore_passphrase_on_a_terminal() {
    let sealed = Sealed::new().await;
    let file = sealed.with_passphrase();
    let server = sealed.waiting().await;
    let mut verb = journal_on_a_terminal(server.socket(), &["restore", path(&file)]);
    verb.answer("p.age: ", "").await;
    assert_eq!(verb.exit_code().await, 1);
    let shown = String::from_utf8_lossy(&verb.output()).into_owned();
    assert!(shown.contains("no passphrase was typed"), "{shown}");
    still_waits(&server).await;
}

#[tokio::test]
async fn no_server_asks_for_no_restore_passphrase() {
    let sealed = Sealed::new().await;
    let file = sealed.with_passphrase();
    let socket = sealed.dir.path().join("none.sock");
    let mut verb = journal_on_a_terminal(&socket, &["restore", path(&file)]);
    assert_eq!(verb.exit_code().await, 1);
    let shown = String::from_utf8_lossy(&verb.output()).into_owned();
    assert!(shown.contains("--wait-for-restore"), "{shown}");
    assert!(!shown.contains("passphrase for"), "{shown}");
}

// A restore says why it cannot open a backup

#[tokio::test]
async fn no_identity_is_refused() {
    let sealed = Sealed::new().await;
    let file = sealed.seal(&sealed.text(), |_| {});
    sealed.refuses(&file, &[], "", "--identity").await;
}

#[tokio::test]
async fn another_identity_is_refused() {
    let sealed = Sealed::new().await;
    let file = sealed.seal(&sealed.text(), |_| {});
    let other = secret(&pq::Identity::generate());
    let other = file_with(&sealed.dir, "other.txt", &other);
    let args = ["--identity", path(&other)];
    sealed
        .refuses(&file, &args, "", "no identity opens the backup")
        .await;
}

#[tokio::test]
async fn a_wrong_passphrase_is_refused() {
    let sealed = Sealed::new().await;
    let file = sealed.with_passphrase();
    let text = "the passphrase is wrong or the backup is damaged";
    sealed.refuses(&file, &[], "another phrase\n", text).await;
}

#[tokio::test]
async fn a_passphrase_cost_above_the_limit() {
    let sealed = Sealed::new().await;
    let file = sealed.with_passphrase();
    let mut bytes = std::fs::read(&file).unwrap();
    // The line of the key ends with the work factor 2.
    let end = bytes.windows(3).position(|part| part == b" 2\n").unwrap();
    bytes.splice(end..end + 3, *b" 23\n");
    std::fs::write(&file, bytes).unwrap();
    sealed
        .refuses(&file, &[], &format!("{PASSPHRASE}\n"), "the work factor 23")
        .await;
}

#[tokio::test]
async fn an_identity_for_a_plain_backup_is_refused() {
    let sealed = Sealed::new().await;
    sealed
        .refuses_with_key(&sealed.plain, "the backup is not encrypted")
        .await;
}

#[tokio::test]
async fn an_identity_for_a_passphrase_backup_is_refused() {
    let sealed = Sealed::new().await;
    let file = sealed.with_passphrase();
    sealed
        .refuses_with_key(&file, "the backup has a passphrase")
        .await;
}

#[tokio::test]
async fn a_bad_identity_file() {
    let sealed = Sealed::new().await;
    let file = sealed.seal(&sealed.text(), |_| {});
    let bad = file_with(&sealed.dir, "bad.txt", "# a key\nnot-a-key\n");
    let args = ["--identity", path(&bad)];
    let output = sealed.refuses(&file, &args, "", path(&bad)).await;
    let shown = stderr(&output);
    assert!(shown.contains("line 2"), "{shown}");
    assert!(!shown.contains("not-a-key"), "{shown}");
}

#[tokio::test]
async fn a_missing_identity_file() {
    let sealed = Sealed::new().await;
    let file = sealed.seal(&sealed.text(), |_| {});
    let missing = sealed.dir.path().join("missing.txt");
    let args = ["--identity", path(&missing)];
    sealed.refuses(&file, &args, "", path(&missing)).await;
}

#[tokio::test]
async fn an_identity_file_with_no_key() {
    let sealed = Sealed::new().await;
    let file = sealed.seal(&sealed.text(), |_| {});
    let none = file_with(&sealed.dir, "none.txt", "# a comment\n");
    let args = ["--identity", path(&none)];
    let output = sealed.refuses(&file, &args, "", path(&none)).await;
    fails_with(&output, "holds no identity");
}

#[tokio::test]
async fn a_secret_key_in_the_place_of_a_file_is_not_shown() {
    let sealed = Sealed::new().await;
    let file = sealed.seal(&sealed.text(), |_| {});
    let upper = secret(&sealed.key);
    let lower = upper.to_lowercase();
    let whole_file = format!("# created: today\n# public key: none\n{upper}");
    for (value, key) in [(&lower, &lower), (&upper, &upper), (&whole_file, &upper)] {
        let restore = sealed
            .refuses(&file, &["--identity", value], "", "--identity")
            .await;
        std::fs::remove_file(sealed.dir.path().join("new.db")).unwrap();
        let dir = shared_dir();
        let backup = refused_key(&dir, "--recipients-file", value, &["--recipients-file"]).await;
        for output in [restore, backup] {
            assert!(!stderr(&output).contains(key), "{}", stderr(&output));
        }
    }
}

#[tokio::test]
async fn an_identity_file_with_the_name_of_a_secret_key() {
    let sealed = Sealed::new().await;
    let file = sealed.seal(&sealed.text(), |_| {});
    let named = sealed.dir.path().join("age-secret-key-pq-1-mu.txt");
    let args = ["--identity", path(&named)];
    sealed.refuses(&file, &args, "", path(&named)).await;
    std::fs::copy(&sealed.identity, &named).unwrap();
    sealed.restores(&file, &args, "").await;
}

// A restore refuses a damaged encrypted backup

fn flip_near_the_end(bytes: &mut [u8]) {
    let at = bytes.len() - 50;
    bytes[at] ^= 1;
}

#[tokio::test]
async fn a_changed_byte_in_an_encrypted_backup() {
    let sealed = Sealed::new().await;
    let file = sealed.seal(&sealed.text(), |bytes| flip_near_the_end(bytes));
    sealed.refuses_with_key(&file, DAMAGED).await;
}

#[tokio::test]
async fn a_changed_byte_in_the_last_line_of_the_header() {
    let sealed = Sealed::new().await;
    let file = sealed.seal(&sealed.text(), |bytes| {
        let mark = b"\n--- ";
        let line = bytes.windows(mark.len()).position(|part| part == mark);
        let byte = &mut bytes[line.unwrap() + mark.len()];
        *byte = if *byte == b'A' { b'B' } else { b'A' };
    });
    sealed.refuses_with_key(&file, DAMAGED).await;
}

#[tokio::test]
async fn damage_after_good_lines() {
    let sealed = Sealed::new().await;
    let text = padded(&sealed.text(), PART + 1000);
    let file = sealed.seal(&text, |bytes| flip_near_the_end(bytes));
    sealed.refuses_with_key(&file, DAMAGED).await;
}

#[tokio::test]
async fn damage_after_the_last_event() {
    let sealed = Sealed::new().await;
    let text = padded(&sealed.text(), PART);
    let file = sealed.seal(&text, |bytes| bytes.push(0));
    sealed.refuses_with_key(&file, DAMAGED).await;
}

#[tokio::test]
async fn an_encrypted_backup_that_ends_early() {
    let sealed = Sealed::new().await;
    let file = sealed.seal(&sealed.text(), |bytes| bytes.truncate(bytes.len() - 20));
    sealed.refuses_with_key(&file, DAMAGED).await;
    std::fs::remove_file(sealed.dir.path().join("new.db")).unwrap();
    // The last part holds 1000 bytes of text and a tag of 16 bytes.
    let text = padded(&sealed.text(), PART + 1000);
    let file = sealed.seal(&text, |bytes| bytes.truncate(bytes.len() - 1016));
    sealed.refuses_with_key(&file, DAMAGED).await;
}

#[tokio::test]
async fn an_encrypted_backup_cut_in_its_header() {
    let sealed = Sealed::new().await;
    let file = sealed.seal(&sealed.text(), |bytes| bytes.truncate(100));
    sealed.refuses_with_key(&file, DAMAGED).await;
}
