//! The scenarios of the event-journal capability, run on the built binary.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use mu_proto::__buffa::oneof::subscribe_response::Message;
use mu_proto::{EventKind, Hello, Source, SubscribeResponse};
use rusqlite::Connection;
use rustix::process::Signal;
use sha3::{Digest as _, Sha3_512};
use tempfile::TempDir;
use ulid::Ulid;

use support::process::{
    BOUND, PW, ServerBuilder, ServerProcess, Session, TWO_WORLDS, named, private_tempdir,
    read_until, restart, wait_until,
};
use support::{rule, stderr};

mod support;

use support::SendText as _;

/// The instance id, the oldest number and the last number of a `Hello`.
fn hello(message: Option<SubscribeResponse>) -> (String, u64, u64) {
    match message.and_then(|message| message.message) {
        Some(Message::Hello(hello)) => (hello.instance_id, hello.first_seq, hello.last_seq),
        other => panic!("not a Hello: {other:?}"),
    }
}

/// The journal id of the `Hello` of a stream of `session`.
async fn journal_id(session: &Session) -> String {
    let mut stream = session.client.subscribe(1).await.unwrap();
    match stream
        .next()
        .await
        .unwrap()
        .and_then(|message| message.message)
    {
        Some(Message::Hello(hello)) => hello.journal_id,
        other => panic!("not a Hello: {other:?}"),
    }
}

fn seq(message: Option<SubscribeResponse>) -> u64 {
    match message.and_then(|message| message.message) {
        Some(Message::Event(event)) => event.seq,
        other => panic!("not an event: {other:?}"),
    }
}

/// A server whose journal holds the events 1 to 6: the connect, login and greeting of two
/// worlds.
async fn six_events() -> Session {
    let session = Session::with_worlds(TWO_WORLDS).await;
    assert_eq!(session.seen().last().map(|event| event.seq), Some(6));
    session
}

fn no_password(session: &Session, password: &str) {
    for event in session.seen() {
        assert!(
            !event.text.contains(password),
            "event {} holds the password: {:?}",
            event.seq,
            event.text
        );
    }
}

#[tokio::test]
async fn events_of_two_worlds_share_one_sequence() {
    let mut session = Session::with_worlds(TWO_WORLDS).await;
    session.client.send_text("alpha/aria", "one").await.unwrap();
    session.client.send_text("beta/bryn", "two").await.unwrap();
    session.line("alpha/aria", "You say, \"one\"").await;
    session.line("beta/bryn", "You say, \"two\"").await;
    let seqs: Vec<u64> = session.seen().iter().map(|event| event.seq).collect();
    let want: Vec<u64> = (1..=seqs.len() as u64).collect();
    assert_eq!(seqs, want);
    assert!(
        session
            .seen()
            .iter()
            .all(|event| event.world == "alpha/aria" || event.world == "beta/bryn")
    );
}

#[tokio::test]
async fn sources_of_a_session() {
    let mut session = Session::with_worlds(&["alpha/aria"]).await;
    session
        .client
        .send_text("alpha/aria", "hello")
        .await
        .unwrap();
    let echo = session.line("alpha/aria", "You say, \"hello\"").await;
    let source = |kind: EventKind, text: Option<&str>| {
        session
            .seen()
            .iter()
            .find(|event| event.kind == kind && text.is_none_or(|text| event.text == text))
            .unwrap()
            .source
    };
    assert_eq!(
        source(EventKind::EVENT_KIND_CONNECTED, None),
        Source::SOURCE_SYSTEM
    );
    assert_eq!(
        source(EventKind::EVENT_KIND_LOGIN, None),
        Source::SOURCE_CREDENTIAL
    );
    assert_eq!(
        source(EventKind::EVENT_KIND_INPUT, Some("hello")),
        Source::SOURCE_PLAYER
    );
    assert_eq!(echo.source, Source::SOURCE_GAME);
}

#[tokio::test]
async fn password_is_replaced() {
    let session = Session::with_worlds(&["alpha/aria"]).await;
    let login: Vec<&str> = session
        .seen()
        .iter()
        .filter(|event| event.kind == EventKind::EVENT_KIND_LOGIN)
        .map(|event| event.text.as_str())
        .collect();
    assert_eq!(login, ["connect aria ****"]);
    no_password(&session, PW);
    assert!(
        session
            .server
            .stderr()
            .iter()
            .all(|line| !line.contains(PW))
    );
}

#[tokio::test]
async fn typed_password_is_masked() {
    let mut session = Session::with_worlds(&["alpha/aria"]).await;
    session
        .client
        .send_text("alpha/aria", &format!("my pw is {PW}"))
        .await
        .unwrap();
    session
        .line("alpha/aria", "You say, \"my pw is ****\"")
        .await;
    assert!(session.seen().iter().any(|event| {
        event.kind == EventKind::EVENT_KIND_INPUT && event.text == "my pw is ****"
    }));
    no_password(&session, PW);
}

#[tokio::test]
async fn password_with_star_masks_whole_text() {
    let mut session =
        Session::start(ServerBuilder::new().fake_world("alpha/aria", "ARIA_PW", "a*")).await;
    session.welcome("alpha/aria").await;
    let seq = session
        .client
        .send_text("alpha/aria", "aa*")
        .await
        .unwrap()
        .unwrap();
    let input = session.until("the input", |event| event.seq == seq).await;
    assert_eq!(input.text, "****");
    session.line("alpha/aria", "****").await;
    no_password(&session, "a*");
}

#[tokio::test]
async fn password_of_stars_is_refused() {
    let output = ServerBuilder::new()
        .fake_world("alpha/aria", "ALPHA_PW", "**")
        .output()
        .await;
    let stderr = stderr(&output);
    assert_eq!(output.status.code(), Some(1), "{}", support::ended(&output));
    assert!(
        stderr.contains("alpha/aria") && stderr.contains("ALPHA_PW"),
        "{stderr}"
    );
}

#[tokio::test]
async fn stream_from_the_middle() {
    let session = six_events().await;
    let mut stream = session.client.subscribe(4).await.unwrap();
    let (instance, first, last) = hello(stream.next().await.unwrap());
    assert_ne!(instance, "");
    assert_eq!((first, last), (1, 6));
    for want in 4..=6 {
        assert_eq!(seq(stream.next().await.unwrap()), want);
    }
    session
        .client
        .send_text("alpha/aria", "next")
        .await
        .unwrap();
    assert_eq!(
        seq(wait_until(BOUND, "event 7", stream.next()).await.unwrap()),
        7
    );
}

#[tokio::test]
async fn stream_from_zero() {
    let session = six_events().await;
    let mut stream = session.client.subscribe(0).await.unwrap();
    let (_, first, last) = hello(stream.next().await.unwrap());
    assert_eq!((first, last), (1, 6));
    for want in 1..=6 {
        assert_eq!(seq(stream.next().await.unwrap()), want);
    }
}

#[tokio::test]
async fn stream_from_the_next_number() {
    let session = six_events().await;
    let mut stream = session.client.subscribe(7).await.unwrap();
    let (_, first, last) = hello(stream.next().await.unwrap());
    assert_eq!((first, last), (1, 6));
    session
        .client
        .send_text("alpha/aria", "next")
        .await
        .unwrap();
    assert_eq!(
        seq(wait_until(BOUND, "event 7", stream.next()).await.unwrap()),
        7
    );
}

#[tokio::test]
async fn stream_past_the_end() {
    let session = six_events().await;
    let mut stream = session.client.subscribe(8).await.unwrap();
    let (instance, first, last) = hello(stream.next().await.unwrap());
    assert_ne!(instance, "");
    assert_eq!((first, last), (1, 6));
    assert_eq!(stream.next().await.unwrap_err().code_name(), "out_of_range");
}

// The ids and the streams of the events.

fn ids_of(events: &[mu_proto::Event]) -> std::collections::BTreeSet<String> {
    events.iter().map(|event| event.id.clone()).collect()
}

#[tokio::test]
async fn ids_in_one_stream() {
    let mut session = Session::with_worlds(&["alpha/aria"]).await;
    for text in ["one", "two", "three"] {
        session.client.send_text("alpha/aria", text).await.unwrap();
    }
    session.line("alpha/aria", "You say, \"three\"").await;
    let seen = session.seen();
    assert!(seen.iter().all(|event| event.id.len() == 26), "{seen:?}");
    assert_eq!(ids_of(seen).len(), seen.len(), "{seen:?}");
}

#[tokio::test]
async fn ids_after_a_restart() {
    let dir = support::ConfigDir::empty();
    let first = on_config(&dir).await;
    let before = ids_of(first.seen());
    let first_journal = journal_id(&first).await;
    drop(first);
    let mut second = on_config(&dir).await;
    assert_ne!(journal_id(&second).await, first_journal);
    second.client.send_text("alpha/aria", "hi").await.unwrap();
    second.line("alpha/aria", "You say, \"hi\"").await;
    let after = ids_of(second.seen());
    assert!(
        !before.is_empty() && before.is_disjoint(&after),
        "{before:?} {after:?}"
    );
}

#[tokio::test]
async fn no_event_without_a_stream() {
    let mut session = Session::with_worlds(&["alpha/aria"]).await;
    session.client.send_text("alpha/aria", "hi").await.unwrap();
    session.line("alpha/aria", "You say, \"hi\"").await;
    session
        .client
        .send_text("alpha/aria", "@drop")
        .await
        .unwrap();
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    let seen = session.seen();
    assert!(
        seen.iter().all(|event| !event.streams.is_empty()),
        "{seen:?}"
    );
}

// The line rules on the events of a server.

#[tokio::test]
async fn a_bad_global_rule_stops_a_server_of_fake_worlds() {
    let dir = support::ConfigDir::empty().file(
        "global.toml",
        &rule("bad", "pattern = \"^x\"\nstream = \"notices\""),
    );
    let builder = ServerBuilder::new()
        .arg("--config")
        .arg(dir.path())
        .fake_worlds(&["alpha/aria"]);
    let socket = builder.dir().join("s.sock");
    let output = builder.output().await;
    let text = stderr(&output);
    assert_eq!(
        (
            output.status.code(),
            text.contains("global.toml") && text.contains("bad"),
            socket.exists()
        ),
        (Some(1), true, false),
        "{text}\n{}",
        support::ended(&output)
    );
}

/// A server with `global.toml` of `global` and the fake world `alpha/aria`, after its greeting.
/// The directory lives as long as the session.
async fn with_global(global: &str) -> (Session, support::ConfigDir) {
    let dir = support::ConfigDir::empty().file("global.toml", global);
    (on_config(&dir).await, dir)
}

/// A server with a memory journal on the configuration `dir`, with the fake world `alpha/aria`,
/// after its greeting.
async fn on_config(dir: &support::ConfigDir) -> Session {
    let builder = ServerBuilder::new()
        .arg("--config")
        .arg(dir.path())
        .arg("--journal-kind")
        .arg("memory")
        .fake_worlds(&["alpha/aria"]);
    let mut session = Session::start(builder).await;
    session.welcome("alpha/aria").await;
    session
}

fn streams_of(event: &mu_proto::Event) -> Vec<&str> {
    event.streams.iter().map(String::as_str).collect()
}

fn script_errors(session: &Session) -> Vec<&mu_proto::Event> {
    session
        .seen()
        .iter()
        .filter(|event| event.kind == EventKind::EVENT_KIND_SCRIPT_ERROR)
        .collect()
}

#[tokio::test]
async fn the_line_that_the_player_sends() {
    let (mut session, _dir) = with_global(&rule(
        "chan",
        "pattern = '\\[Public\\]'\nstream = \"public\"",
    ))
    .await;
    session
        .client
        .send_text("alpha/aria", "[Public] hi")
        .await
        .unwrap();
    let line = session.line("alpha/aria", "You say, \"[Public] hi\"").await;
    let input = session
        .until("the player event", |event| {
            event.kind == EventKind::EVENT_KIND_INPUT && event.text == "[Public] hi"
        })
        .await;
    assert_eq!(
        (streams_of(&input), streams_of(&line)),
        (vec!["main"], vec!["public"])
    );
}

#[tokio::test]
async fn two_bad_names() {
    let (mut session, _dir) = with_global(&rule(
        "chan",
        "pattern = '^You say, \"\\[([^\\]]+)\\] '\nstream = \"chan-$1\"",
    ))
    .await;
    session
        .client
        .send_text("alpha/aria", "[Role.Play] one")
        .await
        .unwrap();
    session
        .client
        .send_text("alpha/aria", "[Role.Play] two")
        .await
        .unwrap();
    let one = session
        .line("alpha/aria", "You say, \"[Role.Play] one\"")
        .await;
    let two = session
        .line("alpha/aria", "You say, \"[Role.Play] two\"")
        .await;
    let errors = script_errors(&session);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].world == "alpha/aria"
            && errors[0].text.contains("chan")
            && errors[0].text.contains("chan-role.play")
            && errors[0].seq < one.seq,
        "{errors:?}"
    );
    assert_eq!(
        (streams_of(&one), streams_of(&two)),
        (vec!["main"], vec!["main"])
    );
}

/// The streams of the line of `WHO` before a drop, and of the line of `hi` after the next
/// connect, with `rules` in the global file.
async fn streams_around_a_drop(rules: &str) -> (Vec<String>, Vec<String>) {
    let (mut session, _dir) = with_global(rules).await;
    session.client.send_text("alpha/aria", "WHO").await.unwrap();
    let who = session.line("alpha/aria", "You say, \"WHO\"").await;
    session
        .client
        .send_text("alpha/aria", "@drop")
        .await
        .unwrap();
    let gone = session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, who.seq)
        .await;
    session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    session
        .until("the greeting after the connect", |event| {
            event.seq > gone.seq && event.text == support::process::greeting("alpha/aria")
        })
        .await;
    session.client.send_text("alpha/aria", "hi").await.unwrap();
    let hi = session.line("alpha/aria", "You say, \"hi\"").await;
    let owned = |names: Vec<&str>| names.into_iter().map(str::to_owned).collect();
    (owned(streams_of(&who)), owned(streams_of(&hi)))
}

/// The rule `name`, which captures from the line of `WHO` to the stream `name`.
fn capture_rule(name: &str) -> String {
    rule(
        name,
        &format!("pattern = '^You say, \"WHO'\nuntil = '^End'\nstream = \"{name}\""),
    )
}

#[tokio::test]
async fn a_drop_during_a_capture() {
    let (who, hi) = streams_around_a_drop(&capture_rule("who")).await;
    assert_eq!((who, hi), (vec!["who".to_owned()], vec!["main".to_owned()]));
}

#[tokio::test]
async fn a_drop_during_two_captures() {
    let rules = capture_rule("who") + &capture_rule("log");
    let (who, hi) = streams_around_a_drop(&rules).await;
    assert_eq!(
        (who, hi),
        (
            vec!["who".to_owned(), "log".to_owned()],
            vec!["main".to_owned()]
        )
    );
}

#[tokio::test]
async fn a_pattern_that_backtracks_too_much() {
    let global = format!(
        "{}{}",
        rule(
            "slow",
            "pattern = '^You say, \"(a|aa)+\\1b'\nstream = \"slow\""
        ),
        rule("all", "pattern = '^You say, \"a'\nstream = \"rest\"")
    );
    let (mut session, _dir) = with_global(&global).await;
    let text = "a".repeat(40);
    session.client.send_text("alpha/aria", &text).await.unwrap();
    let line = session
        .line("alpha/aria", &format!("You say, \"{text}\""))
        .await;
    let errors = script_errors(&session);
    assert_eq!(streams_of(&line), ["rest"]);
    // A busy machine can also make the match slow, which adds the error of a slow rule.
    assert!(
        errors.first().is_some_and(|error| {
            error.text.contains("slow") && error.text.contains("backtrack limit")
        }),
        "{errors:?}"
    );
}

#[tokio::test]
async fn a_fake_world_with_a_rule() {
    let (mut session, _dir) = with_global(&rule(
        "chan",
        "pattern = '^You say, \"\\['\nstream = \"chat\"",
    ))
    .await;
    session
        .client
        .send_text("alpha/aria", "[Public] hi")
        .await
        .unwrap();
    let line = session.line("alpha/aria", "You say, \"[Public] hi\"").await;
    assert_eq!(streams_of(&line), ["chat"]);
}

#[tokio::test]
async fn a_fake_world_with_no_rules() {
    let (mut session, _dir) = with_global("").await;
    session
        .client
        .send_text("alpha/aria", "[Public] hi")
        .await
        .unwrap();
    let line = session.line("alpha/aria", "You say, \"[Public] hi\"").await;
    assert_eq!(streams_of(&line), ["main"]);
}

/// Reads `stream` from its start to the game line `text`, and gives every event it read.
async fn read_to(stream: &mut mu_client::EventStream, text: &str) -> Vec<mu_proto::Event> {
    let messages = futures::stream::unfold(stream, |stream| async move {
        let message = stream.next().await.unwrap()?;
        Some((message, stream))
    });
    let events = futures::StreamExt::filter_map(messages, |message| {
        std::future::ready(match message.message {
            Some(Message::Event(event)) => Some(*event),
            _ => None,
        })
    });
    let mut read = Vec::new();
    read_until(
        std::pin::pin!(events),
        text,
        |event| event.kind == EventKind::EVENT_KIND_LINE && event.text == text,
        &mut read,
    )
    .await;
    read
}

#[tokio::test]
async fn a_live_event_and_a_replay() {
    let (mut session, _dir) = with_global(&rule(
        "chan",
        "pattern = '^You say, \"\\[Public\\]'\nstream = [\"public\", \"main\"]",
    ))
    .await;
    session
        .client
        .send_text("alpha/aria", "[Public] hi")
        .await
        .unwrap();
    let said = "You say, \"[Public] hi\"";
    let live = session.line("alpha/aria", said).await;
    let live_welcome = session.welcome("alpha/aria").await;
    let other = session.server.client();
    let mut stream = other.subscribe(1).await.unwrap();
    let replay = read_to(&mut stream, said).await;
    let find = |text: &str| {
        replay
            .iter()
            .find(|event| event.kind == EventKind::EVENT_KIND_LINE && event.text == text)
            .unwrap()
            .clone()
    };
    let replayed = find(said);
    let replayed_welcome = find(&support::process::greeting("alpha/aria"));
    assert_eq!(
        (
            (streams_of(&live), streams_of(&replayed)),
            live.id == replayed.id,
            (streams_of(&live_welcome), streams_of(&replayed_welcome)),
        ),
        (
            (vec!["public", "main"], vec!["public", "main"]),
            true,
            (vec!["main"], vec!["main"]),
        )
    );
}

// The journal file of the server.

/// A server in `dir` with the fake world `alpha/aria`, with no journal variable set.
fn in_dir(dir: &Arc<TempDir>) -> ServerBuilder {
    ServerBuilder::new()
        .in_dir(dir)
        .env("MU_JOURNAL_KIND", None::<&str>)
        .fake_worlds(&["alpha/aria"])
}

/// A server in `dir` with the journal file `name` of `dir`.
fn on_file(dir: &Arc<TempDir>, name: &str) -> ServerBuilder {
    in_dir(dir).journal_file(&dir.path().join(name))
}

/// A new private directory for the servers of one test.
fn shared_dir() -> Arc<TempDir> {
    Arc::new(private_tempdir())
}

/// Stops `server` with SIGTERM and waits for its exit.
async fn stop(mut server: ServerProcess) {
    server.signal(Signal::TERM);
    server.wait_exit().await;
}

/// The `Hello` of a stream of `server` from `from_seq`, and, for a `from_seq` past the end, the
/// error that ends the stream right after it.
async fn hello_of(server: &ServerProcess, from_seq: u64) -> (Hello, Option<String>) {
    let mut stream = server.client().subscribe(from_seq).await.unwrap();
    let hello = match stream
        .next()
        .await
        .unwrap()
        .and_then(|message| message.message)
    {
        Some(Message::Hello(hello)) => *hello,
        other => panic!("not a Hello: {other:?}"),
    };
    let ended = if from_seq > hello.last_seq + 1 {
        Some(stream.next().await.unwrap_err().code_name().to_owned())
    } else {
        None
    };
    (hello, ended)
}

/// Exits with the status 2 and writes the usage error of the journal.
fn usage_error(output: &std::process::Output) {
    assert_eq!(
        output.status.code(),
        Some(2),
        "{}\n{}",
        stderr(output),
        support::ended(output)
    );
    assert!(stderr(output).contains("a journal file needs the journal kind db"));
}

#[tokio::test]
async fn the_default_file() {
    let dir = shared_dir();
    let data = dir.path().join("data");
    let _server = in_dir(&dir).env("XDG_DATA_HOME", Some(&data)).start().await;
    assert!(data.join("mu/journal.db").is_file());
}

#[tokio::test]
async fn the_default_file_with_no_data_directory() {
    let dir = shared_dir();
    let home = dir.path().join("home");
    let _server = in_dir(&dir)
        .env("XDG_DATA_HOME", Some(""))
        .env("HOME", Some(&home))
        .start()
        .await;
    assert!(home.join(".local/share/mu/journal.db").is_file());
}

#[tokio::test]
async fn the_flag_names_the_file() {
    let dir = shared_dir();
    let other = dir.path().join("other.db");
    let _server = on_file(&dir, "j.db")
        .env("MU_JOURNAL_FILE", Some(&other))
        .start()
        .await;
    assert!(dir.path().join("j.db").is_file());
    assert!(!other.exists());
}

#[tokio::test]
async fn a_memory_journal_writes_no_file() {
    let dir = shared_dir();
    let data = dir.path().join("data");
    let builder = in_dir(&dir)
        .arg("--journal-kind")
        .arg("memory")
        .env("XDG_DATA_HOME", Some(&data));
    let mut session = Session::start(builder).await;
    session.welcome("alpha/aria").await;
    session.client.send_text("alpha/aria", "hi").await.unwrap();
    session
        .until("the player event hi", |event| {
            event.source == Source::SOURCE_PLAYER && event.text == "hi"
        })
        .await;
    assert!(!data.join("mu/journal.db").exists());
}

#[tokio::test]
async fn a_journal_file_with_a_memory_journal() {
    let builder = ServerBuilder::new();
    let file = builder.dir().join("j.db");
    let output = builder
        .arg("--journal-kind")
        .arg("memory")
        .arg("--journal-file")
        .arg(&file)
        .output()
        .await;
    usage_error(&output);
    assert!(!file.exists());
}

#[tokio::test]
async fn a_journal_file_variable_with_a_memory_journal() {
    let builder = ServerBuilder::new();
    let file = builder.dir().join("j.db");
    let output = builder
        .arg("--journal-kind")
        .arg("memory")
        .env("MU_JOURNAL_FILE", Some(&file))
        .output()
        .await;
    usage_error(&output);
    assert!(!file.exists());
}

#[tokio::test]
async fn events_outlive_a_restart() {
    let dir = shared_dir();
    let mut first = Session::start(on_file(&dir, "j.db")).await;
    first.welcome("alpha/aria").await;
    first
        .client
        .send_text("alpha/aria", "before")
        .await
        .unwrap();
    first.line("alpha/aria", "You say, \"before\"").await;
    let before = first
        .until("the player event before", |event| {
            event.source == Source::SOURCE_PLAYER && event.text == "before"
        })
        .await;
    stop(first.server).await;
    // The stop records the disconnect, so the file holds more than the stream read.
    let last: i64 = Connection::open(dir.path().join("j.db"))
        .unwrap()
        .query_row("SELECT max(seq) FROM events", [], |row| row.get(0))
        .unwrap();
    let last = u64::try_from(last).unwrap();

    let mut second = Session::start(on_file(&dir, "j.db")).await;
    let kept = second
        .until("the player event before", |event| {
            event.source == Source::SOURCE_PLAYER && event.text == "before"
        })
        .await;
    assert_eq!(kept, before);
    let next = second
        .until("the first new event", |event| event.seq > last)
        .await;
    assert_eq!(next.seq, last + 1);
    assert_eq!(next.kind, EventKind::EVENT_KIND_CONNECTED);
}

#[tokio::test]
async fn the_journal_id_of_a_file_outlives_a_restart() {
    let dir = shared_dir();
    let first = on_file(&dir, "j.db").start().await;
    let (before, _) = hello_of(&first, 1).await;
    stop(first).await;
    let second = on_file(&dir, "j.db").start().await;
    let (after, _) = hello_of(&second, 1).await;
    assert_eq!(after.journal_id.len(), 26, "{}", after.journal_id);
    assert_eq!(after.journal_id, before.journal_id);
    assert_ne!(after.instance_id, before.instance_id);
}

#[tokio::test]
async fn a_new_file_has_a_new_journal_id() {
    let dir = shared_dir();
    let first = on_file(&dir, "a.db").start().await;
    let (before, _) = hello_of(&first, 1).await;
    stop(first).await;
    let second = on_file(&dir, "b.db").start().await;
    let (after, _) = hello_of(&second, 1).await;
    assert_ne!(after.journal_id, before.journal_id);
}

#[tokio::test]
async fn a_memory_journal_has_a_new_journal_id_at_each_start() {
    let dir = shared_dir();
    let first = in_dir(&dir)
        .arg("--journal-kind")
        .arg("memory")
        .start()
        .await;
    let (before, _) = hello_of(&first, 1).await;
    stop(first).await;
    let second = in_dir(&dir)
        .arg("--journal-kind")
        .arg("memory")
        .start()
        .await;
    let (after, _) = hello_of(&second, 1).await;
    assert_eq!(after.journal_id.len(), 26, "{}", after.journal_id);
    assert_ne!(after.journal_id, before.journal_id);
}

#[tokio::test]
async fn the_journal_id_in_the_first_message() {
    let dir = shared_dir();
    let server = on_file(&dir, "j.db").start().await;
    let (from_one, ended) = hello_of(&server, 1).await;
    assert_eq!(from_one.journal_id.len(), 26, "{}", from_one.journal_id);
    assert_ne!(from_one.instance_id, "");
    assert_eq!(ended, None);
    let (past_end, ended) = hello_of(&server, 99).await;
    assert_eq!(past_end.journal_id, from_one.journal_id);
    assert_eq!(ended.as_deref(), Some("out_of_range"));
}

// The hash chain, the origin and the refusals of a journal file.

/// The events of [`five_events`] in the file: the five events and the disconnect of the stop.
const RECORDED: i64 = 6;

/// Records the events 1 to 5 of `alpha/aria` in `<dir>/j.db`, the last one the game's line
/// `You say, "before"`, and stops the server, which records the disconnect as event 6.
async fn five_events(dir: &Arc<TempDir>) -> PathBuf {
    let mut session = Session::start(on_file(dir, "j.db")).await;
    session.welcome("alpha/aria").await;
    session
        .client
        .send_text("alpha/aria", "before")
        .await
        .unwrap();
    session.line("alpha/aria", "You say, \"before\"").await;
    assert_eq!(session.seen().last().map(|event| event.seq), Some(5));
    stop(session.server).await;
    dir.path().join("j.db")
}

/// The 16 bytes of the journal id that the file at `path` stores.
fn journal_id_bytes(path: &Path) -> [u8; 16] {
    let text: String = Connection::open(path)
        .unwrap()
        .query_row(
            "SELECT value FROM meta WHERE key = 'journal_id'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    Ulid::from_string(&text).unwrap().to_bytes()
}

/// `value` as 8 bytes, big-endian.
fn be(value: i64) -> [u8; 8] {
    value.to_be_bytes()
}

/// The length of `value` as 8 bytes, big-endian, then `value`.
fn with_length(value: &[u8]) -> Vec<u8> {
    let mut out = be(i64::try_from(value.len()).unwrap()).to_vec();
    out.extend_from_slice(value);
    out
}

/// The encoding of the event in `row` of a file of the format 5, by the byte layout of the decision page
/// `docs/src/content/docs/decisions/journal-storage.md`.
fn encode(row: &rusqlite::Row<'_>) -> Vec<u8> {
    let column = |name: &str| -> rusqlite::types::Value { row.get(name).unwrap() };
    let integer = |name: &str| match column(name) {
        rusqlite::types::Value::Integer(value) => value,
        other => panic!("{name} is {other:?}"),
    };
    let blob = |name: &str| match column(name) {
        rusqlite::types::Value::Blob(value) => value,
        other => panic!("{name} is {other:?}"),
    };
    let text = |name: &str| match column(name) {
        rusqlite::types::Value::Text(value) => value,
        other => panic!("{name} is {other:?}"),
    };
    let mut out = be(integer("seq")).to_vec();
    out.extend(blob("id"));
    out.extend(blob("origin_journal"));
    out.extend(be(integer("origin_seq")));
    // The 16 bytes of the id of the world, with no length before them.
    out.extend(blob("world_key"));
    for name in ["kind", "source", "text"] {
        out.extend(with_length(text(name).as_bytes()));
    }
    out.extend(be(integer("time_ns")));
    out.extend(be(integer("depth")));
    // A row with no metadata holds NULL, and the count is then 0.
    let metadata: BTreeMap<String, String> = match column("metadata") {
        rusqlite::types::Value::Null => BTreeMap::new(),
        rusqlite::types::Value::Text(table) => serde_json::from_str(&table).unwrap(),
        other => panic!("metadata is {other:?}"),
    };
    out.extend(be(i64::try_from(metadata.len()).unwrap()));
    for (key, value) in metadata {
        out.extend(with_length(key.as_bytes()));
        out.extend(with_length(value.as_bytes()));
    }
    out
}

/// Computes the hash of each event of the journal file at `path` from the journal id, the id of
/// its world and its fields, and compares it with the hash that the file holds. It gives the
/// count of the events.
fn checked_chain(path: &Path) -> i64 {
    let mut genesis = b"mu-journal-v3\0".to_vec();
    genesis.extend(journal_id_bytes(path));
    let mut previous = Sha3_512::digest(&genesis).to_vec();
    let conn = Connection::open(path).unwrap();
    let mut statement = conn.prepare("SELECT * FROM events ORDER BY seq").unwrap();
    let mut rows = statement.query([]).unwrap();
    let mut count = 0;
    while let Some(row) = rows.next().unwrap() {
        let mut message = previous.clone();
        message.extend(encode(row));
        let computed = Sha3_512::digest(&message).to_vec();
        let stored: Vec<u8> = row.get("hash").unwrap();
        count += 1;
        assert_eq!(stored, computed, "event {count}");
        previous = stored;
    }
    count
}

#[tokio::test]
async fn a_test_recomputes_the_chain() {
    let dir = shared_dir();
    let path = five_events(&dir).await;
    assert_eq!(checked_chain(&path), RECORDED);
}

// An event holds metadata

#[tokio::test]
async fn a_line_of_the_game_has_no_metadata() {
    let dir = shared_dir();
    let config = support::ConfigDir::empty().file(
        "global.toml",
        "[rules.chan]\npattern = '^You say'\nstream = \"chat\"\n",
    );
    let server = on_file(&dir, "j.db").arg("--config").arg(config.path());
    let mut session = Session::start(server).await;
    session.client.send_text("alpha/aria", "hi").await.unwrap();
    let said = session.line("alpha/aria", "You say, \"hi\"").await;
    assert_eq!(said.streams, ["chat"]);
    stop(session.server).await;

    let conn = Connection::open(dir.path().join("j.db")).unwrap();
    let mut statement = conn.prepare("SELECT * FROM events WHERE seq = ?1").unwrap();
    let names: Vec<String> = statement
        .column_names()
        .into_iter()
        .map(str::to_owned)
        .collect();
    let row: BTreeMap<String, rusqlite::types::Value> = statement
        .query_row([i64::try_from(said.seq).unwrap()], |row| {
            names
                .iter()
                .map(|name| Ok((name.clone(), row.get(name.as_str())?)))
                .collect()
        })
        .unwrap();
    assert_eq!(row["metadata"], rusqlite::types::Value::Null);
    assert_eq!(
        row["text"],
        rusqlite::types::Value::Text("You say, \"hi\"".to_owned())
    );
    let holds_the_stream = row.iter().filter(
        |(_, value)| matches!(value, rusqlite::types::Value::Text(text) if text.contains("chat")),
    );
    assert_eq!(holds_the_stream.count(), 0, "{row:?}");
}

// Each world of the journal has an id

/// The id and the name of each world in the journal file at `path`, in the order of the names.
/// The column `key` holds the id.
fn world_ids(path: &Path) -> Vec<(Vec<u8>, String)> {
    let conn = Connection::open(path).unwrap();
    let mut statement = conn
        .prepare("SELECT key, name FROM worlds ORDER BY name")
        .unwrap();
    statement
        .query_map([], |row| Ok((row.get("key")?, row.get("name")?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

/// The field `id` of `alpha/aria` in `ListWorlds` of `server`.
async fn listed_id(server: &ServerProcess) -> String {
    let worlds = server.client().list_worlds().await.unwrap();
    let aria = worlds.iter().find(|world| world.name == "alpha/aria");
    aria.expect("the world alpha/aria").id.clone()
}

#[tokio::test]
async fn a_loaded_world_with_no_event() {
    let dir = shared_dir();
    let path = dir.path().join("j.db");
    // A configured world with no `autoconnect` records nothing at the start.
    let config = support::ConfigDir::base();
    let server = ServerBuilder::new()
        .in_dir(&dir)
        .journal_file(&path)
        .arg("--config")
        .arg(config.path())
        .start()
        .await;
    let id = listed_id(&server).await;
    stop(server).await;

    let keys = world_ids(&path);
    let [(key, name)] = keys.as_slice() else {
        panic!("not one world: {keys:?}");
    };
    assert_eq!((key.len(), name.as_str()), (16, "alpha/aria"));
    assert_eq!(
        Ulid::from_bytes(key.as_slice().try_into().unwrap()).to_string(),
        id
    );
    let conn = Connection::open(&path).unwrap();
    let events: i64 = conn
        .query_row("SELECT count(*) FROM events", [], |row| row.get(0))
        .unwrap();
    let format: i64 = conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    assert_eq!((events, format), (0, 5));
}

/// The id of the world of the event `seq` in the journal file at `path`.
fn key_of_event(path: &Path, seq: i64) -> Vec<u8> {
    Connection::open(path)
        .unwrap()
        .query_row(
            "SELECT world_key FROM events WHERE seq = ?1",
            [seq],
            |row| row.get(0),
        )
        .unwrap()
}

#[tokio::test]
async fn the_ids_of_two_worlds() {
    let dir = shared_dir();
    let path = dir.path().join("j.db");
    let mut session = Session::start(
        ServerBuilder::new()
            .in_dir(&dir)
            .journal_file(&path)
            .fake_worlds(TWO_WORLDS),
    )
    .await;
    for world in TWO_WORLDS {
        session.welcome(world).await;
    }
    let seen = session.seen().to_vec();
    stop(session.server).await;
    let keys = world_ids(&path);
    let names: Vec<&str> = keys.iter().map(|(_, name)| name.as_str()).collect();
    assert_eq!(names, ["alpha/aria", "beta/bryn"]);
    assert_eq!((keys[0].0.len(), keys[1].0.len()), (16, 16));
    assert_ne!(keys[0].0, keys[1].0);
    for event in seen {
        let key = &keys[usize::from(event.world == "beta/bryn")].0;
        assert_eq!(
            &key_of_event(&path, i64::try_from(event.seq).unwrap()),
            key,
            "event {} of {}",
            event.seq,
            event.world
        );
    }
}

#[tokio::test]
async fn an_id_outlives_a_restart() {
    let dir = shared_dir();
    let path = five_events(&dir).await;
    // The stop of the first server recorded the disconnect as event 6.
    let mut session = Session::start(on_file(&dir, "j.db")).await;
    let again = session
        .until("the second greeting", |event| {
            event.seq > RECORDED.cast_unsigned() && event.text == "Welcome, aria."
        })
        .await;
    stop(session.server).await;
    assert_eq!(
        key_of_event(&path, i64::try_from(again.seq).unwrap()),
        key_of_event(&path, 1)
    );
    assert_eq!(world_ids(&path).len(), 1);
}

#[tokio::test]
async fn the_origin_of_a_recorded_event() {
    let dir = shared_dir();
    let path = five_events(&dir).await;
    let id = journal_id_bytes(&path).to_vec();
    let conn = Connection::open(&path).unwrap();
    let mut statement = conn
        .prepare("SELECT seq, origin_journal, origin_seq FROM events ORDER BY seq")
        .unwrap();
    let origins: Vec<(i64, Vec<u8>, i64)> = statement
        .query_map([], |row| {
            Ok((
                row.get("seq")?,
                row.get("origin_journal")?,
                row.get("origin_seq")?,
            ))
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(i64::try_from(origins.len()).unwrap(), RECORDED);
    for (seq, journal, origin_seq) in origins {
        assert_eq!((journal, origin_seq), (id.clone(), seq), "event {seq}");
    }
}

/// Runs a server on the journal file `path` to its exit, and checks that it exits with 1,
/// that stderr names `path`, and that the file keeps its bytes. It returns stderr.
async fn refused(dir: &Arc<TempDir>, path: &Path) -> String {
    let before = fs::read(path).ok();
    let output = ServerBuilder::new()
        .in_dir(dir)
        .journal_file(path)
        .output()
        .await;
    let text = stderr(&output);
    assert_eq!(
        output.status.code(),
        Some(1),
        "{text}\n{}",
        support::ended(&output)
    );
    assert!(text.contains(&path.display().to_string()), "{text}");
    assert_eq!(fs::read(path).ok(), before);
    text
}

#[tokio::test]
async fn a_changed_event_stops_the_start() {
    let dir = shared_dir();
    let path = five_events(&dir).await;
    Connection::open(&path)
        .unwrap()
        .execute("UPDATE events SET text = 'changed' WHERE seq = 3", [])
        .unwrap();
    let text = refused(&dir, &path).await;
    assert!(text.contains("event 3"), "{text}");
    assert!(!text.contains("event 4"), "{text}");
}

#[tokio::test]
async fn a_deleted_last_event_stops_the_start() {
    let dir = shared_dir();
    let path = five_events(&dir).await;
    Connection::open(&path)
        .unwrap()
        .execute("DELETE FROM events WHERE seq = ?1", [RECORDED])
        .unwrap();
    let text = refused(&dir, &path).await;
    assert!(text.contains(&format!("event {RECORDED}")), "{text}");
}

#[tokio::test]
async fn a_file_that_is_not_a_journal() {
    let dir = shared_dir();
    let path = dir.path().join("j.db");
    fs::write(&path, "not a journal").unwrap();
    refused(&dir, &path).await;
    assert_eq!(fs::read_to_string(&path).unwrap(), "not a journal");
}

#[tokio::test]
async fn a_wal_with_no_journal() {
    let dir = shared_dir();
    let path = dir.path().join("j.db");
    let wal = dir.path().join("j.db-wal");
    fs::write(&wal, "pages").unwrap();
    let text = refused(&dir, &path).await;
    assert!(text.contains(&wal.display().to_string()), "{text}");
    assert!(!path.exists());
    assert_eq!(fs::read_to_string(&wal).unwrap(), "pages");
}

#[tokio::test]
async fn a_linked_journal_file() {
    let dir = shared_dir();
    let target = dir.path().join("real.db");
    let path = dir.path().join("j.db");
    std::os::unix::fs::symlink(&target, &path).unwrap();
    let text = refused(&dir, &path).await;
    assert!(text.contains("symbolic link"), "{text}");
    assert!(!target.exists());
}

#[tokio::test]
async fn a_directory_at_the_path_of_the_file() {
    let dir = shared_dir();
    let path = dir.path().join("j.db");
    fs::create_dir(&path).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    let text = refused(&dir, &path).await;
    assert!(text.contains("not a file"), "{text}");
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o755
    );
}

#[tokio::test]
async fn a_shared_directory_above_the_file() {
    let dir = shared_dir();
    let shared = dir.path().join("shared");
    fs::create_dir(&shared).unwrap();
    fs::set_permissions(&shared, fs::Permissions::from_mode(0o777)).unwrap();
    let output = ServerBuilder::new()
        .in_dir(&dir)
        .journal_file(&shared.join("mu").join("j.db"))
        .output()
        .await;
    let text = stderr(&output);
    assert_eq!(
        output.status.code(),
        Some(1),
        "{text}\n{}",
        support::ended(&output)
    );
    assert!(text.contains(&shared.display().to_string()), "{text}");
    assert!(!shared.join("mu").exists());
}

#[tokio::test]
async fn the_check_of_a_restart_reads_the_file() {
    let dir = shared_dir();
    let path = dir.path().join("j.db");
    fs::write(&path, "not a journal").unwrap();
    let output = ServerBuilder::new()
        .in_dir(&dir)
        .journal_file(&path)
        .arg("--check")
        .output()
        .await;
    let text = stderr(&output);
    assert_eq!(
        output.status.code(),
        Some(1),
        "{text}\n{}",
        support::ended(&output)
    );
    assert!(text.contains(&path.display().to_string()), "{text}");
    assert_eq!(fs::read_to_string(&path).unwrap(), "not a journal");
}

/// A copy of the journal fixture `name` as `<dir>/j.db`.
fn fixture(dir: &TempDir, name: &str) -> PathBuf {
    let path = dir.path().join("j.db");
    support::write_journal_fixture(name, &path);
    path
}

// The file `journal-format-4.db.hex` of `tests/fixtures` is old data. The last build that gives
// a world its id at the first event of the world made it: `mu server --journal-file <file>` with
// the fake world `alpha/aria` ran until the greeting, and then stopped. The file holds the
// connect, the login, the greeting and the disconnect of `alpha/aria`. `xxd -p -c 32` wrote the
// text form.

#[tokio::test]
async fn a_journal_file_of_an_older_build() {
    let dir = shared_dir();
    let path = fixture(&dir, "journal-format-4.db");
    let keys = world_ids(&path);
    let [(key, name)] = keys.as_slice() else {
        panic!("not one world: {keys:?}");
    };
    assert_eq!(name, "alpha/aria");
    let id = Ulid::from_bytes(key.as_slice().try_into().unwrap()).to_string();
    let old_events: i64 = Connection::open(&path)
        .unwrap()
        .query_row("SELECT count(*) FROM events", [], |row| row.get(0))
        .unwrap();

    let mut session = Session::start(on_file(&dir, "j.db")).await;
    assert_eq!(listed_id(&session.server).await, id);
    let old = u64::try_from(old_events).unwrap();
    session
        .until("the greeting of this build", |event| {
            event.seq > old && event.text == "Welcome, aria."
        })
        .await;
    stop(session.server).await;
    assert_eq!(world_ids(&path), keys);
    assert!(checked_chain(&path) > old_events);
}

#[tokio::test]
async fn an_older_format_passes_the_check() {
    let dir = shared_dir();
    let path = fixture(&dir, "journal-format-1.db");
    let before = fs::read(&path).unwrap();
    let output = ServerBuilder::new()
        .in_dir(&dir)
        .journal_file(&path)
        .arg("--check")
        .output()
        .await;
    support::succeeded(&output);
    assert_eq!(fs::read(&path).unwrap(), before);
    assert!(!dir.path().join("j.db.format-1").exists());
}

#[tokio::test]
async fn the_format_2_passes_the_check() {
    let dir = shared_dir();
    let path = fixture(&dir, "journal-format-2.db");
    let before = fs::read(&path).unwrap();
    let output = ServerBuilder::new()
        .in_dir(&dir)
        .journal_file(&path)
        .arg("--check")
        .output()
        .await;
    support::succeeded(&output);
    assert_eq!(fs::read(&path).unwrap(), before);
    assert!(!dir.path().join("j.db.format-2").exists());
}

#[tokio::test]
async fn the_format_3_passes_the_check() {
    let dir = shared_dir();
    let path = fixture(&dir, "journal-format-3.db");
    let before = fs::read(&path).unwrap();
    let output = ServerBuilder::new()
        .in_dir(&dir)
        .journal_file(&path)
        .arg("--check")
        .output()
        .await;
    support::succeeded(&output);
    assert_eq!(fs::read(&path).unwrap(), before);
    assert!(!dir.path().join("j.db.format-3").exists());
}

#[tokio::test]
async fn the_format_4_passes_the_check() {
    let dir = shared_dir();
    let path = fixture(&dir, "journal-format-4.db");
    let before = fs::read(&path).unwrap();
    let output = ServerBuilder::new()
        .in_dir(&dir)
        .journal_file(&path)
        .arg("--check")
        .output()
        .await;
    support::succeeded(&output);
    assert_eq!(fs::read(&path).unwrap(), before);
    assert!(!dir.path().join("j.db.format-4").exists());
}

#[tokio::test]
async fn a_later_format_fails_the_check() {
    let dir = shared_dir();
    let path = five_events(&dir).await;
    Connection::open(&path)
        .unwrap()
        .pragma_update(None, "user_version", 6)
        .unwrap();
    let before = fs::read(&path).unwrap();
    let output = ServerBuilder::new()
        .in_dir(&dir)
        .journal_file(&path)
        .arg("--check")
        .output()
        .await;
    let text = stderr(&output);
    assert_eq!(
        output.status.code(),
        Some(1),
        "{text}\n{}",
        support::ended(&output)
    );
    assert!(
        text.contains(&path.display().to_string()) && text.contains("format 6"),
        "{text}"
    );
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[tokio::test]
async fn a_missing_directory_passes_the_check() {
    let dir = shared_dir();
    let mu = dir.path().join("mu");
    let output = ServerBuilder::new()
        .in_dir(&dir)
        .journal_file(&mu.join("j.db"))
        .arg("--check")
        .output()
        .await;
    support::succeeded(&output);
    assert!(!mu.exists());
}

#[tokio::test]
async fn a_directory_that_cannot_be_made() {
    let dir = shared_dir();
    let file = dir.path().join("f");
    fs::write(&file, "").unwrap();
    let output = ServerBuilder::new()
        .in_dir(&dir)
        .journal_file(&file.join("j.db"))
        .output()
        .await;
    let text = stderr(&output);
    assert_eq!(
        output.status.code(),
        Some(1),
        "{text}\n{}",
        support::ended(&output)
    );
    assert!(text.contains(&file.display().to_string()), "{text}");
}

#[tokio::test]
async fn two_servers_on_one_file() {
    let dir = shared_dir();
    let path = dir.path().join("j.db");
    let first = on_file(&dir, "j.db").start().await;
    let output = ServerBuilder::new()
        .in_dir(&dir)
        .socket_flag(Some(dir.path().join("b.sock")))
        .journal_file(&path)
        .output()
        .await;
    let text = stderr(&output);
    assert_eq!(
        output.status.code(),
        Some(1),
        "{text}\n{}",
        support::ended(&output)
    );
    assert!(text.contains(&path.display().to_string()), "{text}");
    assert!(text.contains("another server uses the journal"), "{text}");
    first.client().server_status().await.unwrap();
}

/// The mode bits of the file or directory at `path`.
fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

#[tokio::test]
async fn a_new_file_and_its_directory() {
    let dir = shared_dir();
    let state = dir.path().join("state");
    let mut session = Session::start(in_dir(&dir).journal_file(&state.join("j.db"))).await;
    session.welcome("alpha/aria").await;
    assert_eq!(mode(&state), 0o700);
    assert_eq!(mode(&state.join("j.db")), 0o600);
    assert_eq!(mode(&state.join("j.db-wal")), 0o600);
    assert!(!state.join("j.db-shm").exists());
}

#[tokio::test]
async fn an_existing_file_becomes_private() {
    let dir = shared_dir();
    let path = five_events(&dir).await;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
    let _server = on_file(&dir, "j.db").start().await;
    assert_eq!(mode(&path), 0o600);
}

#[tokio::test]
async fn an_open_directory() {
    let dir = shared_dir();
    let open = dir.path().join("open");
    fs::create_dir(&open).unwrap();
    fs::set_permissions(&open, fs::Permissions::from_mode(0o755)).unwrap();
    let output = ServerBuilder::new()
        .in_dir(&dir)
        .journal_file(&open.join("j.db"))
        .output()
        .await;
    let text = stderr(&output);
    assert_eq!(
        output.status.code(),
        Some(1),
        "{text}\n{}",
        support::ended(&output)
    );
    assert!(text.contains(&open.display().to_string()), "{text}");
    assert!(!open.join("j.db").exists());
}

#[tokio::test]
async fn the_file_never_holds_the_password() {
    let dir = shared_dir();
    let state = dir.path().join("state");
    let mut session = Session::start(in_dir(&dir).journal_file(&state.join("j.db"))).await;
    session.welcome("alpha/aria").await;
    session
        .client
        .send_text("alpha/aria", &format!("my pw is {PW}"))
        .await
        .unwrap();
    session
        .line("alpha/aria", "You say, \"my pw is ****\"")
        .await;
    for name in ["j.db", "j.db-wal"] {
        let bytes = fs::read(state.join(name)).unwrap();
        assert!(
            !bytes
                .windows(PW.len())
                .any(|window| window == PW.as_bytes()),
            "{name} holds the password"
        );
    }
}

#[tokio::test]
async fn ids_after_a_restart_with_a_journal_file() {
    let dir = shared_dir();
    let mut session = Session::start(on_file(&dir, "j.db")).await;
    session.welcome("alpha/aria").await;
    session
        .client
        .send_text("alpha/aria", "before")
        .await
        .unwrap();
    session.line("alpha/aria", "You say, \"before\"").await;
    let before: Vec<(u64, String)> = session
        .seen()
        .iter()
        .map(|event| (event.seq, event.id.clone()))
        .collect();
    assert_eq!(before.len(), 5);

    restart(session.server.socket()).await;
    session.server.up("alpha/aria").await;
    session
        .client
        .send_text("alpha/aria", "after")
        .await
        .unwrap();
    let mut fresh = Session::on(session.server);
    fresh.line("alpha/aria", "You say, \"after\"").await;
    let kept: Vec<(u64, String)> = fresh
        .seen()
        .iter()
        .take(5)
        .map(|event| (event.seq, event.id.clone()))
        .collect();
    assert_eq!(kept, before);
    let old = ids_of(&fresh.seen()[..5]);
    let new = ids_of(&fresh.seen()[5..]);
    assert!(old.is_disjoint(&new), "{old:?} {new:?}");
    assert_eq!(new.len(), fresh.seen().len() - 5);
}

#[tokio::test]
async fn a_second_server_on_a_socket_with_a_journal_file() {
    let dir = shared_dir();
    let first = on_file(&dir, "j.db").start().await;
    let output = ServerBuilder::new()
        .in_dir(&dir)
        .journal_file(&dir.path().join("j.db"))
        .output()
        .await;
    let text = stderr(&output);
    assert_eq!(
        output.status.code(),
        Some(1),
        "{text}\n{}",
        support::ended(&output)
    );
    assert!(
        text.contains(&first.socket().display().to_string()),
        "{text}"
    );
    assert!(text.contains("already"), "{text}");
    first.client().server_status().await.unwrap();
}

#[tokio::test]
async fn the_default_file_with_no_home() {
    let output = ServerBuilder::new()
        .env("MU_JOURNAL_KIND", None::<&str>)
        .env("XDG_DATA_HOME", None::<&str>)
        .env("HOME", None::<&str>)
        .output()
        .await;
    let text = stderr(&output);
    assert_eq!(
        output.status.code(),
        Some(1),
        "{text}\n{}",
        support::ended(&output)
    );
    assert!(text.contains("give --journal-file"), "{text}");
}

// The names of players, which the journal does not store.

/// The text of the game of [`paged`].
const PAGE: &str = "Bob pages: hi";

/// A game on TCP that sends [`PAGE`] at each connect, and a configuration whose world
/// `alpha/aria` connects to it at the start.
async fn paged() -> (mu_fake_server::Listening, support::ConfigDir) {
    let script = mu_fake_server::Script::new().send(format!("{PAGE}\r\n"));
    let listening = mu_fake_server::ScriptedGame::new(script)
        .listen()
        .await
        .unwrap();
    let conf = support::ConfigDir::tcp_world(listening.addr().port(), "autoconnect = true\n");
    (listening, conf)
}

#[tokio::test]
async fn names_after_a_restart() {
    let dir = shared_dir();
    let (_listening, conf) = paged().await;
    let builder = || {
        ServerBuilder::new()
            .in_dir(&dir)
            .env("MU_JOURNAL_KIND", None::<&str>)
            .journal_file(&dir.path().join("j.db"))
            .arg("--config")
            .arg(conf.path())
    };
    let mut first = Session::start(builder()).await;
    let before = first.line("alpha/aria", PAGE).await;
    stop(first.server).await;
    let after = Session::start(builder())
        .await
        .line("alpha/aria", PAGE)
        .await;
    assert_eq!(
        (after.seq, after.player_names),
        (before.seq, vec!["Bob".to_owned()])
    );
}

#[tokio::test]
async fn no_names_of_a_removed_world() {
    let (_listening, conf) = paged().await;
    let mut session = Session::start(ServerBuilder::new().arg("--config").arg(conf.path())).await;
    let before = session.line("alpha/aria", PAGE).await;
    session
        .client
        .disconnect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    let url = support::process::server_url(session.server.socket());
    let output = support::mu_async(&["world", "remove", "alpha/aria", "--server", &url], &[]).await;
    support::succeeded(&output);
    assert_eq!(session.client.list_worlds().await.unwrap(), []);
    let after = Session::on(session.server).line("alpha/aria", PAGE).await;
    assert_eq!(
        (before.player_names, after.player_names),
        (vec!["Bob".to_owned()], vec![])
    );
}
