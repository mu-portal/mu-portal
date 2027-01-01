//! The scenarios of the capabilities line-search and text-match, run on the built binary.
//!
//! A game here is a fake game on TCP that sends its script at each connect and answers
//! nothing. So a test knows each line of the journal: the fake world of `--fake-world` answers
//! each sent line with a line that holds the same words.

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::UNIX_EPOCH;

use connectrpc::ErrorCode;
use mu_client::{ClientError, Refusal};
use mu_config::stream::Streams;
use mu_core::{
    EventKind as Kind, FileJournal, Journal as _, NewEvent, SETTINGS_APPLIED, Source as From,
};
use mu_fake_server::{Listening, Script, ScriptedGame};
use mu_proto::__buffa::oneof::search_lines_request::{Scope, Start};
use mu_proto::__buffa::oneof::subscribe_response::Message;
use mu_proto::{Event, EventKind, LineKind, SearchLinesRequest, SearchLinesResponse, Source};
use rustix::process::Signal;
use support::process::{
    PW, Raw, ServerBuilder, ServerProcess, Session, named, private_tempdir, refusal, server_url,
    unlisted,
};
use support::{ConfigDir, game_file, mu_async, reload, write_journal_fixture};
use tempfile::TempDir;

mod support;

use support::SendText as _;

const ARIA: &str = "alpha/aria";
const BRYN: &str = "beta/bryn";
const DRAGON: &str = "The dragon enters the cave.";

/// The games of `alpha/aria` and `beta/bryn`, and the configuration directory that names
/// them. No world connects at the start of a server.
struct Games {
    config: ConfigDir,
    /// The listener of `alpha/aria`, then the one of `beta/bryn`.
    listening: [Listening; 2],
}

impl Games {
    /// Games that send these scripts at each connect.
    async fn new(aria: Script, bryn: Script) -> Self {
        let aria = ScriptedGame::new(aria).listen().await.unwrap();
        let bryn = ScriptedGame::new(bryn).listen().await.unwrap();
        let game = |listening: &Listening| game_file("127.0.0.1", listening.addr().port(), "");
        let config = ConfigDir::empty()
            .file("games/alpha.toml", &game(&aria))
            .file("characters/alpha/aria.toml", "charset = \"utf-8\"\n")
            .file("games/beta.toml", &game(&bryn))
            .file("characters/beta/bryn.toml", "");
        Self {
            config,
            listening: [aria, bryn],
        }
    }

    /// Games whose `alpha/aria` sends each of `lines` as one line.
    async fn of_aria(lines: &[&str]) -> Self {
        Self::new(said(lines), Script::new()).await
    }

    /// A server of these worlds with a journal in memory.
    fn server(&self) -> ServerBuilder {
        ServerBuilder::new().arg("--config").arg(self.config.path())
    }

    /// A server of these worlds in `dir`, with the journal file `j.db` of `dir`.
    fn server_on(&self, dir: &Arc<TempDir>) -> ServerBuilder {
        self.server().in_dir(dir).journal_in(dir.path())
    }

    /// A running server with a journal in memory whose `alpha/aria` got the line `last`.
    async fn with_aria(&self, last: &str) -> Session {
        let mut session = Session::start(self.server()).await;
        connect(&mut session, ARIA, last).await;
        session
    }

    /// A running server with a journal file whose `alpha/aria` got the line `last`.
    async fn with_aria_on_a_file(&self, last: &str) -> Session {
        let mut session = Session::start(self.server_on(&dir())).await;
        connect(&mut session, ARIA, last).await;
        session
    }
}

/// A new private directory for the servers and the files of one test.
fn dir() -> Arc<TempDir> {
    Arc::new(private_tempdir())
}

/// A script that sends each text as one line.
fn said(lines: &[&str]) -> Script {
    lines.iter().fold(Script::new(), |script, line| {
        script.send(format!("{line}\r\n"))
    })
}

/// The lines `<word> 1` to `<word> <count>`.
fn numbered(word: &str, count: usize) -> Vec<String> {
    (1..=count).map(|n| format!("{word} {n}")).collect()
}

/// Connects `world`, and waits until the journal holds the line `last` of its game.
async fn connect(session: &mut Session, world: &str, last: &str) -> Event {
    session
        .client
        .connect(&named(&session.client, world).await)
        .await
        .unwrap();
    session.line(world, last).await
}

/// Connects `world`, whose game sends no line.
async fn connect_silent(session: &mut Session, world: &str) {
    session
        .client
        .connect(&named(&session.client, world).await)
        .await
        .unwrap();
    session
        .kind(world, EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
}

/// Stops the server and waits for its exit.
async fn stop(mut server: ServerProcess) {
    server.signal(Signal::TERM);
    server.wait_exit().await;
}

/// A request for the lines that match `query`, of both kinds, from the newest one. The search
/// names its scope.
fn lines_of(query: &str) -> SearchLinesRequest {
    SearchLinesRequest {
        query: query.to_owned(),
        ..Default::default()
    }
}

/// The answer of a search of the listed world `world`, or of each world with no name.
async fn search(
    server: &ServerProcess,
    world: Option<&str>,
    request: SearchLinesRequest,
) -> SearchLinesResponse {
    let client = server.client();
    let world = match world {
        Some(name) => Some(named(&client, name).await),
        None => None,
    };
    let reply = client.search_lines(world.as_ref(), request);
    reply.await.unwrap()
}

/// The code and the message of a refused search of the listed world `world`, or of each world
/// with no name.
async fn refused(
    server: &ServerProcess,
    world: Option<&str>,
    request: SearchLinesRequest,
) -> (Refusal, String) {
    let client = server.client();
    let world = match world {
        Some(name) => Some(named(&client, name).await),
        None => None,
    };
    match client.search_lines(world.as_ref(), request).await {
        Err(ClientError::Refused { refusal, message }) => (refusal, message),
        other => panic!("not a refusal: {other:?}"),
    }
}

/// The text of each line of `reply`, in its order.
fn texts(reply: &SearchLinesResponse) -> Vec<&str> {
    reply
        .events
        .iter()
        .map(|event| event.text.as_str())
        .collect()
}

/// A line of the game for `world`, as the journal takes it.
fn game_line(world: &str, text: &str) -> NewEvent {
    NewEvent {
        world: world.parse().unwrap(),
        kind: Kind::Line,
        source: From::Game,
        text: text.to_owned(),
        depth: 0,
        metadata: mu_core::Metadata::default(),
        streams: Streams::main(),
        ways: mu_config::Ways::NONE,
    }
}

/// Writes `count` lines of the game for `alpha/aria` to a new journal file, none with `zz`.
/// Gives the number and the time in milliseconds of each line.
fn file_of_lines(path: &Path, count: usize) -> Vec<(u64, i64)> {
    let journal = FileJournal::open(path).unwrap();
    (1..=count)
        .map(|n| {
            let event = journal
                .append(&game_line(ARIA, &format!("line {n}")))
                .unwrap();
            let since = event.time.duration_since(UNIX_EPOCH).unwrap();
            (event.seq.0, i64::try_from(since.as_millis()).unwrap())
        })
        .collect()
}

/// The journal id of the first message of a new stream.
async fn journal_id(server: &ServerProcess) -> String {
    let mut stream = server.client().subscribe(1).await.unwrap();
    match stream.next().await.unwrap().and_then(|m| m.message) {
        Some(Message::Hello(hello)) => hello.journal_id,
        other => panic!("not a Hello: {other:?}"),
    }
}

// SearchLines gives the lines that match

#[tokio::test]
async fn a_line_of_an_earlier_run_of_the_server() {
    let games = Games::of_aria(&[DRAGON]).await;
    let dir = dir();
    let mut session = Session::start(games.server_on(&dir)).await;
    connect(&mut session, ARIA, DRAGON).await;
    stop(session.server).await;
    let mut session = Session::start(games.server_on(&dir)).await;
    let streamed = session.line(ARIA, DRAGON).await;
    let reply = search(&session.server, Some(ARIA), lines_of("drag cav")).await;
    assert_eq!(
        (streamed.kind, streamed.source),
        (
            EventKind::EVENT_KIND_LINE.into(),
            Source::SOURCE_GAME.into()
        )
    );
    assert_eq!(reply.events, [streamed]);
}

#[tokio::test]
async fn the_line_keeps_its_colors() {
    let games = Games::of_aria(&["a \x1b[31mred\x1b[0m dragon"]).await;
    let mut session = Session::start(games.server()).await;
    session
        .client
        .connect(&named(&session.client, ARIA).await)
        .await
        .unwrap();
    session
        .until("the line with the colors", |event| {
            event.text.ends_with("dragon")
        })
        .await;
    let reply = search(&session.server, Some(ARIA), lines_of("dragon")).await;
    assert_eq!(texts(&reply), ["a \x1b[31mred\x1b[0m dragon"]);
}

#[tokio::test]
async fn the_reply_names_the_journal() {
    let session = Session::with_worlds(&[ARIA]).await;
    let reply = search(&session.server, Some(ARIA), lines_of("")).await;
    assert_eq!(reply.journal_id, journal_id(&session.server).await);
}

// The match reads the text as the screen shows it

#[tokio::test]
async fn a_color_in_the_middle_of_a_word() {
    let games = Games::of_aria(&["a dra\x1b[31mgon"]).await;
    let mut session = Session::start(games.server()).await;
    session
        .client
        .connect(&named(&session.client, ARIA).await)
        .await
        .unwrap();
    session
        .until("the line with the color", |event| {
            event.text.ends_with("gon")
        })
        .await;
    let reply = search(&session.server, Some(ARIA), lines_of("dragon")).await;
    assert_eq!(texts(&reply), ["a dra\x1b[31mgon"]);
}

#[tokio::test]
async fn the_digits_of_a_color_code() {
    let games = Games::of_aria(&["\x1b[31ma dragon"]).await;
    let mut session = Session::start(games.server()).await;
    session
        .client
        .connect(&named(&session.client, ARIA).await)
        .await
        .unwrap();
    session
        .until("the line with the color", |event| {
            event.text.ends_with("a dragon")
        })
        .await;
    let reply = search(&session.server, Some(ARIA), lines_of("31m")).await;
    assert_eq!(texts(&reply), [""; 0]);
}

// A line is a line of the game or a sent line

/// A server whose game of `alpha/aria` sent `Bob waves.`, and whose client then sent each of
/// `sent`.
async fn bob_waves(sent: &[&str]) -> (Games, Session) {
    let games = Games::of_aria(&["Bob waves."]).await;
    let session = games.with_aria("Bob waves.").await;
    for text in sent {
        session.client.send_text(ARIA, text).await.unwrap();
    }
    (games, session)
}

#[tokio::test]
async fn two_kinds_named() {
    let (_games, session) = bob_waves(&["wave bob"]).await;
    let request = SearchLinesRequest {
        kinds: vec![
            LineKind::LINE_KIND_GAME.into(),
            LineKind::LINE_KIND_SENT.into(),
        ],
        ..lines_of("bob")
    };
    let reply = search(&session.server, Some(ARIA), request).await;
    assert_eq!(texts(&reply), ["wave bob", "Bob waves."]);
}

#[tokio::test]
async fn an_unspecified_kind() {
    let session = Session::with_worlds(&[ARIA]).await;
    let request = SearchLinesRequest {
        kinds: vec![LineKind::LINE_KIND_UNSPECIFIED.into()],
        ..lines_of("")
    };
    let (refusal, _) = refused(&session.server, Some(ARIA), request).await;
    assert_eq!(refusal, Refusal::InvalidArgument);
}

#[tokio::test]
async fn an_unknown_kind() {
    let session = Session::with_worlds(&[ARIA]).await;
    let request = SearchLinesRequest {
        kinds: vec![7.into()],
        ..lines_of("")
    };
    let (refusal, _) = refused(&session.server, Some(ARIA), request).await;
    assert_eq!(refusal, Refusal::InvalidArgument);
}

#[tokio::test]
async fn a_sent_line() {
    let games = Games::new(Script::new(), Script::new()).await;
    let mut session = Session::start(games.server()).await;
    connect_silent(&mut session, ARIA).await;
    session
        .client
        .send_text(ARIA, "say marker-11")
        .await
        .unwrap();
    let reply = search(&session.server, Some(ARIA), lines_of("marker-11")).await;
    let lines: Vec<_> = reply
        .events
        .iter()
        .map(|event| (event.kind, event.source, event.text.as_str()))
        .collect();
    assert_eq!(
        lines,
        [(
            EventKind::EVENT_KIND_INPUT.into(),
            Source::SOURCE_PLAYER.into(),
            "say marker-11"
        )]
    );
}

/// A server of the fake world `alpha/aria` whose client sent `/me waves` and recorded the typed
/// text `//me waves`.
async fn sent_and_typed() -> Session {
    let session = Session::with_worlds(&[ARIA]).await;
    session.client.send_text(ARIA, "/me waves").await.unwrap();
    session
        .client
        .record_typed(&named(&session.client, ARIA).await, "//me waves", None)
        .await
        .unwrap();
    session
}

#[tokio::test]
async fn only_the_typed_texts() {
    let session = sent_and_typed().await;
    let request = SearchLinesRequest {
        kinds: vec![LineKind::LINE_KIND_TYPED.into()],
        ..lines_of("")
    };
    let reply = search(&session.server, Some(ARIA), request).await;
    let lines: Vec<_> = reply
        .events
        .iter()
        .map(|event| (event.kind, event.source, event.text.as_str()))
        .collect();
    assert_eq!(
        lines,
        [(
            EventKind::EVENT_KIND_TYPED.into(),
            Source::SOURCE_PLAYER.into(),
            "//me waves"
        )]
    );
}

#[tokio::test]
async fn a_query_finds_a_typed_text() {
    let session = sent_and_typed().await;
    let request = SearchLinesRequest {
        kinds: vec![LineKind::LINE_KIND_TYPED.into()],
        ..lines_of("waves")
    };
    let reply = search(&session.server, Some(ARIA), request).await;
    assert_eq!(texts(&reply), ["//me waves"]);
}

#[tokio::test]
async fn ic_lines_with_the_typed_kind() {
    let session = Session::with_worlds(&[ARIA]).await;
    let request = SearchLinesRequest {
        kinds: vec![LineKind::LINE_KIND_TYPED.into()],
        ..ic_lines_of("")
    };
    let (refusal, _) = refused(&session.server, Some(ARIA), request).await;
    assert_eq!(refusal, Refusal::InvalidArgument);
}

#[tokio::test]
async fn no_kind_gives_no_typed_text() {
    let session = Session::with_worlds(&[ARIA]).await;
    session
        .client
        .record_typed(&named(&session.client, ARIA).await, "look", None)
        .await
        .unwrap();
    let reply = search(&session.server, Some(ARIA), lines_of("look")).await;
    assert_eq!(texts(&reply), [""; 0]);
}

#[tokio::test]
async fn only_the_lines_of_the_game() {
    let (_games, session) = bob_waves(&["wave bob"]).await;
    let request = SearchLinesRequest {
        kinds: vec![LineKind::LINE_KIND_GAME.into()],
        ..lines_of("bob")
    };
    let reply = search(&session.server, Some(ARIA), request).await;
    assert_eq!(texts(&reply), ["Bob waves."]);
}

#[tokio::test]
async fn only_the_sent_lines_from_the_newest_one() {
    let (_games, session) = bob_waves(&["one", "two"]).await;
    let request = SearchLinesRequest {
        kinds: vec![LineKind::LINE_KIND_SENT.into()],
        ..lines_of("")
    };
    let reply = search(&session.server, Some(ARIA), request).await;
    assert_eq!(texts(&reply), ["two", "one"]);
}

#[tokio::test]
async fn a_prompt_is_no_line() {
    let games = Games::new(Script::new().send("HP 20>"), Script::new()).await;
    let mut session = Session::start(games.server()).await;
    session
        .client
        .connect(&named(&session.client, ARIA).await)
        .await
        .unwrap();
    let prompt = session.kind(ARIA, EventKind::EVENT_KIND_PROMPT, 0).await;
    assert_eq!(prompt.text, "HP 20>");
    let reply = search(&session.server, Some(ARIA), lines_of("HP 20")).await;
    assert_eq!(texts(&reply), [""; 0]);
}

#[tokio::test]
async fn the_login_line_is_no_line() {
    let builder = ServerBuilder::new().fake_world(ARIA, "ALPHA_PW", PW);
    let mut session = Session::start(builder).await;
    session.welcome(ARIA).await;
    session.kind(ARIA, EventKind::EVENT_KIND_LOGIN, 0).await;
    let reply = search(&session.server, Some(ARIA), lines_of("")).await;
    assert_eq!(
        kinds_and_texts(&reply),
        [(EventKind::EVENT_KIND_LINE, "Welcome, aria.")]
    );
}

// A search reads one world or each world

/// A server whose `alpha/aria` got `a dragon`, and whose `beta/bryn` then got `two dragons`.
async fn two_worlds() -> (Games, Session) {
    let games = Games::new(said(&["a dragon"]), said(&["two dragons"])).await;
    let mut session = games.with_aria("a dragon").await;
    connect(&mut session, BRYN, "two dragons").await;
    (games, session)
}

#[tokio::test]
async fn one_world() {
    let (_games, session) = two_worlds().await;
    let reply = search(&session.server, Some(ARIA), lines_of("dragon")).await;
    assert_eq!(texts(&reply), ["a dragon"]);
}

#[tokio::test]
async fn each_world() {
    let (_games, session) = two_worlds().await;
    let reply = search(&session.server, None, lines_of("dragon")).await;
    let lines: Vec<_> = reply
        .events
        .iter()
        .map(|event| (event.text.as_str(), event.world.as_str()))
        .collect();
    assert_eq!(lines, [("two dragons", BRYN), ("a dragon", ARIA)]);
}

#[tokio::test]
async fn an_unknown_world() {
    let session = Session::with_worlds(&[ARIA]).await;
    let zed = unlisted("zeta/zed");
    match session.client.search_lines(Some(&zed), lines_of("")).await {
        Err(ClientError::Refused { refusal, .. }) => assert_eq!(refusal, Refusal::NotFound),
        other => panic!("not a refusal: {other:?}"),
    }
}

#[tokio::test]
async fn a_request_with_no_scope() {
    let games = Games::of_aria(&["a dragon"]).await;
    let session = games.with_aria("a dragon").await;
    let raw = Raw::on(session.server.socket());
    let (code, message) = refusal(raw.view.search_lines(lines_of("dragon")).await);
    assert_eq!(code, ErrorCode::InvalidArgument);
    assert!(message.contains("scope"), "{message}");
    // Only the check of the rules refuses this text. The crate `ulid` reads it as an id, so a
    // handler that reads the field first answers `not_found`.
    let no_ulid = SearchLinesRequest {
        scope: Some(Scope::WorldId("81JG3ZK0A1B2C3D4E5F6G7H8J9".to_owned())),
        ..lines_of("dragon")
    };
    let (code, message) = refusal(raw.view.search_lines(no_ulid).await);
    assert_eq!(code, ErrorCode::InvalidArgument);
    assert!(message.contains("string.ulid"), "{message}");
}

// A request names where the read starts

#[tokio::test]
async fn the_newest_line_first() {
    let lines = numbered("dragon", 3);
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    let games = Games::of_aria(&lines).await;
    let session = games.with_aria("dragon 3").await;
    let reply = search(&session.server, Some(ARIA), lines_of("dragon")).await;
    assert_eq!(
        (texts(&reply), reply.next),
        (vec!["dragon 3", "dragon 2", "dragon 1"], 0)
    );
}

#[tokio::test]
async fn the_lines_after_a_line() {
    let games = Games::of_aria(&["one", "two", "three", "four"]).await;
    let mut session = games.with_aria("four").await;
    let two = session.line(ARIA, "two").await;
    let request = SearchLinesRequest {
        start: Some(Start::After(two.seq)),
        ..lines_of("")
    };
    let reply = search(&session.server, Some(ARIA), request).await;
    assert_eq!(texts(&reply), ["three", "four"]);
}

// The lines come in pages

/// A server whose `alpha/aria` got the lines `dragon 1` to `dragon <count>`.
async fn dragons(count: usize) -> (Games, Session) {
    let lines = numbered("dragon", count);
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    let games = Games::of_aria(&lines).await;
    let session = games.with_aria(lines.last().unwrap()).await;
    (games, session)
}

/// The lines `dragon <newest>` down to `dragon <oldest>`.
fn dragons_down(newest: usize, oldest: usize) -> Vec<String> {
    (oldest..=newest)
        .rev()
        .map(|n| format!("dragon {n}"))
        .collect()
}

/// The next page of the same search, toward older lines.
fn before(next: u64, request: SearchLinesRequest) -> SearchLinesRequest {
    SearchLinesRequest {
        start: Some(Start::Before(next)),
        ..request
    }
}

#[tokio::test]
async fn two_pages() {
    let (_games, session) = dragons(150).await;
    let first = search(&session.server, Some(ARIA), lines_of("dragon")).await;
    let second = search(
        &session.server,
        Some(ARIA),
        before(first.next, lines_of("dragon")),
    )
    .await;
    assert_eq!(texts(&first), dragons_down(150, 51));
    assert_eq!(first.next, first.events.last().unwrap().seq);
    assert_eq!(
        (texts(&second), second.next),
        (texts_of(&dragons_down(50, 1)), 0)
    );
}

fn texts_of(lines: &[String]) -> Vec<&str> {
    lines.iter().map(String::as_str).collect()
}

#[tokio::test]
async fn a_limit_above_200() {
    let session = Session::with_worlds(&[ARIA]).await;
    let request = SearchLinesRequest {
        limit: 201,
        ..lines_of("")
    };
    let (refusal, _) = refused(&session.server, Some(ARIA), request).await;
    assert_eq!(refusal, Refusal::InvalidArgument);
}

#[tokio::test]
async fn a_limit_of_200() {
    let (_games, session) = dragons(250).await;
    let request = SearchLinesRequest {
        limit: 200,
        ..lines_of("dragon")
    };
    let reply = search(&session.server, Some(ARIA), request).await;
    assert_eq!(texts(&reply), dragons_down(250, 51));
    assert_eq!(reply.next, reply.events.last().unwrap().seq);
}

#[tokio::test]
async fn as_many_lines_as_the_limit() {
    let (_games, session) = dragons(100).await;
    let first = search(&session.server, Some(ARIA), lines_of("dragon")).await;
    let second = search(
        &session.server,
        Some(ARIA),
        before(first.next, lines_of("dragon")),
    )
    .await;
    assert_eq!(texts(&first), dragons_down(100, 1));
    assert_eq!(first.next, first.events.last().unwrap().seq);
    assert_eq!((texts(&second), second.next), (vec![], 0));
}

// A call examines a limited count of lines

/// Two calls for `zz` on a server whose journal file holds `count` lines with no `zz`: the
/// first from the newest line, the second from the `next` of the first. Also gives the number
/// and the time of each line.
async fn two_calls_on(count: usize) -> (SearchLinesResponse, SearchLinesResponse, Vec<(u64, i64)>) {
    let games = Games::of_aria(&[]).await;
    let dir = dir();
    let lines = file_of_lines(&dir.path().join("j.db"), count);
    let server = games.server_on(&dir).start().await;
    let first = search(&server, Some(ARIA), lines_of("zz")).await;
    let second = search(&server, Some(ARIA), before(first.next, lines_of("zz"))).await;
    (first, second, lines)
}

#[tokio::test]
async fn a_long_read_stops_and_goes_on() {
    let (first, second, lines) = two_calls_on(20_001).await;
    let (seq, time_ms) = lines[1];
    assert_eq!(
        (texts(&first), first.next, first.reached_time_ms),
        (vec![], seq, time_ms)
    );
    assert_eq!((texts(&second), second.next), (vec![], 0));
}

#[tokio::test]
async fn a_journal_with_as_many_lines_as_the_count() {
    let (first, second, lines) = two_calls_on(20_000).await;
    assert_eq!((texts(&first), first.next), (vec![], lines[0].0));
    assert_eq!((texts(&second), second.next), (vec![], 0));
}

// A query has a limit

#[tokio::test]
async fn a_query_of_1025_bytes() {
    let session = Session::with_worlds(&[ARIA]).await;
    let request = lines_of(&"a".repeat(1025));
    let (refusal, message) = refused(&session.server, Some(ARIA), request).await;
    assert_eq!(refusal, Refusal::InvalidArgument);
    assert!(message.contains("1024"), "{message}");
}

#[tokio::test]
async fn a_query_of_1024_bytes() {
    let line = "a".repeat(1024);
    let games = Games::of_aria(&[&line]).await;
    let session = games.with_aria(&line).await;
    let reply = search(&session.server, Some(ARIA), lines_of(&line)).await;
    assert_eq!(texts(&reply), [line]);
}

// A search finds each line of the journal

#[tokio::test]
async fn a_journal_in_memory() {
    let games = Games::of_aria(&[DRAGON]).await;
    let session = games.with_aria(DRAGON).await;
    let reply = search(&session.server, Some(ARIA), lines_of("drag cav")).await;
    assert_eq!(texts(&reply), [DRAGON]);
}

#[tokio::test]
async fn a_short_word_in_a_journal_file() {
    let games = Games::of_aria(&["The ox sleeps.", "The cow sleeps."]).await;
    let session = games.with_aria_on_a_file("The cow sleeps.").await;
    let reply = search(&session.server, Some(ARIA), lines_of("ox")).await;
    assert_eq!(texts(&reply), ["The ox sleeps."]);
}

/// What two searches give on a server that starts on a copy of the journal fixture `name`: one
/// for `welc ari` and one for `look`.
async fn on_the_fixture(name: &str) -> (SearchLinesResponse, SearchLinesResponse) {
    let games = Games::of_aria(&[]).await;
    let dir = dir();
    write_journal_fixture(name, &dir.path().join("j.db"));
    let server = games.server_on(&dir).start().await;
    let welcome = search(&server, Some(ARIA), lines_of("welc ari")).await;
    let look = search(&server, Some(ARIA), lines_of("look")).await;
    (welcome, look)
}

/// The kind and the text of each line of `reply`.
fn kinds_and_texts(reply: &SearchLinesResponse) -> Vec<(EventKind, &str)> {
    reply
        .events
        .iter()
        .map(|event| (event.kind.as_known().unwrap(), event.text.as_str()))
        .collect()
}

#[tokio::test]
async fn a_line_of_a_file_of_the_format_2() {
    let (welcome, look) = on_the_fixture("journal-format-2.db").await;
    assert_eq!(
        (kinds_and_texts(&welcome), kinds_and_texts(&look)),
        (
            vec![(EventKind::EVENT_KIND_LINE, "Welcome, aria.")],
            vec![(EventKind::EVENT_KIND_INPUT, "look")]
        )
    );
}

#[tokio::test]
async fn a_line_of_a_file_of_the_format_1() {
    let (welcome, look) = on_the_fixture("journal-format-1.db").await;
    assert_eq!(
        (kinds_and_texts(&welcome), kinds_and_texts(&look)),
        (
            vec![(EventKind::EVENT_KIND_LINE, "Welcome, aria.")],
            vec![(EventKind::EVENT_KIND_INPUT, "look")]
        )
    );
}

#[tokio::test]
async fn a_line_of_a_restored_journal() {
    let games = Games::of_aria(&[DRAGON]).await;
    // A backup needs a journal file.
    let session = games.with_aria_on_a_file(DRAGON).await;
    let dir = dir();
    let file = dir.path().join("backup.jsonl");
    let url = server_url(session.server.socket());
    let output = mu_async(
        &[
            "journal",
            "backup",
            file.to_str().unwrap(),
            "--server",
            &url,
        ],
        &[],
    )
    .await;
    support::succeeded(&output);
    stop(session.server).await;

    let waiting = games
        .server_on(&dir)
        .arg("--wait-for-restore")
        .start()
        .await;
    let url = server_url(waiting.socket());
    let output = mu_async(
        &[
            "journal",
            "restore",
            file.to_str().unwrap(),
            "--server",
            &url,
        ],
        &[],
    )
    .await;
    support::succeeded(&output);
    stop(waiting).await;

    let server = games.server_on(&dir).start().await;
    let reply = search(&server, Some(ARIA), lines_of("drag cav")).await;
    assert_eq!(texts(&reply), [DRAGON]);
}

#[tokio::test]
async fn a_line_after_a_restart() {
    // The game sends its second line after the client sent `more`.
    let script = said(&["The ox sleeps."])
        .wait_for("more")
        .send("An oxcart passes.\r\n");
    let games = Games::new(script, Script::new()).await;
    let dir = dir();
    let mut session = Session::start(games.server_on(&dir)).await;
    let first = connect(&mut session, ARIA, "The ox sleeps.").await;
    stop(session.server).await;

    let mut session = Session::start(games.server_on(&dir)).await;
    session
        .client
        .connect(&named(&session.client, ARIA).await)
        .await
        .unwrap();
    // The server takes a line only for a connected world.
    let connected = EventKind::EVENT_KIND_CONNECTED;
    session.kind(ARIA, connected, first.seq).await;
    session.client.send_text(ARIA, "more").await.unwrap();
    session.line(ARIA, "An oxcart passes.").await;
    let reply = search(&session.server, Some(ARIA), lines_of("oxc")).await;
    assert_eq!(texts(&reply), ["An oxcart passes."]);
}

// The scenarios of the capability text-match that call `SearchLines`. Each server keeps its
// journal in a file, so each query with a word of 3 characters reads through the index.

/// What each of `queries` gives, the newest line first, on a server with a journal file whose
/// `alpha/aria` got `lines`.
async fn found(lines: &[&str], queries: &[&str]) -> Vec<Vec<String>> {
    let games = Games::of_aria(lines).await;
    let session = games.with_aria_on_a_file(lines.last().unwrap()).await;
    let mut replies = Vec::new();
    for query in queries {
        let reply = search(&session.server, Some(ARIA), lines_of(query)).await;
        replies.push(reply.events.into_iter().map(|event| event.text).collect());
    }
    replies
}

// A text that holds each word in order matches

#[tokio::test]
async fn the_words_in_the_order_of_the_search_text() {
    let lines = [DRAGON, "In the cave sleeps a dragon."];
    assert_eq!(found(&lines, &["drag cav"]).await, [[DRAGON]]);
}

#[tokio::test]
async fn a_word_is_one_piece() {
    let lines = ["a dark rage", "a dragon"];
    assert_eq!(found(&lines, &["drag"]).await, [["a dragon"]]);
}

#[tokio::test]
async fn a_piece_in_the_middle_of_a_word() {
    assert_eq!(found(&["a kabob"], &["bob"]).await, [["a kabob"]]);
}

#[tokio::test]
async fn two_pieces_share_no_character() {
    let lines = ["nana", "nanana"];
    assert_eq!(found(&lines, &["nan ana"]).await, [["nanana"]]);
}

#[tokio::test]
async fn the_same_word_two_times() {
    let lines = ["the cat", "the cat and the dog"];
    assert_eq!(found(&lines, &["the the"]).await, [["the cat and the dog"]]);
}

#[tokio::test]
async fn spaces_around_the_words() {
    let lines = ["page bob", "look"];
    assert_eq!(found(&lines, &["  page   bob "]).await, [["page bob"]]);
}

#[tokio::test]
async fn a_search_text_with_no_word() {
    let lines = ["page bob", "look"];
    assert_eq!(found(&lines, &[" "]).await, [["look", "page bob"]]);
}

// An uppercase letter makes the match read case

#[tokio::test]
async fn no_uppercase_letter() {
    let lines = ["wave Bob", "wave bob"];
    assert_eq!(found(&lines, &["bob"]).await, [["wave bob", "wave Bob"]]);
}

#[tokio::test]
async fn an_uppercase_letter() {
    let lines = ["wave Bob", "wave bob"];
    assert_eq!(found(&lines, &["Bob"]).await, [["wave Bob"]]);
}

#[tokio::test]
async fn an_uppercase_letter_in_one_word() {
    let lines = ["Bob waves", "Bob Waves"];
    assert_eq!(found(&lines, &["Bob waves"]).await, [["Bob waves"]]);
}

#[tokio::test]
async fn a_capital_letter_with_an_accent() {
    assert_eq!(found(&["page Šarka"], &["šarka"]).await, [["page Šarka"]]);
}

// Each character stands for itself

#[tokio::test]
async fn an_accent_in_a_text() {
    let lines = ["one café", "one cafe"];
    assert_eq!(found(&lines, &["cafe"]).await, [["one cafe"]]);
}

#[tokio::test]
async fn an_accent_as_a_character_of_its_own() {
    let line = "cafe\u{301}";
    let replies = found(&[line], &["cafe", ""]).await;
    assert_eq!(replies, [vec![], vec![line]]);
}

#[tokio::test]
async fn a_percent_sign_and_an_underscore() {
    let lines = ["100% sure", "100 sure", "a_b", "axb"];
    assert_eq!(
        found(&lines, &["100%", "a_b"]).await,
        [["100% sure"], ["a_b"]]
    );
}

#[tokio::test]
async fn quotes_a_star_and_an_exclamation_mark() {
    let lines = ["Bob says \"now\"", "bob's hat", "a*b", "page bob"];
    let replies = found(&lines, &["\"now\"", "b's", "a*b", "!bob"]).await;
    assert_eq!(
        replies,
        [
            vec!["Bob says \"now\""],
            vec!["bob's hat"],
            vec!["a*b"],
            vec![]
        ]
    );
}

// A request can ask for only the IC lines

/// A request for the IC lines that match `query`, from the newest one.
fn ic_lines_of(query: &str) -> SearchLinesRequest {
    SearchLinesRequest {
        ic: true,
        ..lines_of(query)
    }
}

/// The line of a `global.toml` for a game that sends its lines with its connect. So the lines are
/// no text of a login.
const NO_LOGIN_TIME: &str = "ic.login_ms = 0\n";

/// Writes [`NO_LOGIN_TIME`] and `global` as the `global.toml` of `games`.
fn write_global(games: &Games, global: &str) {
    let text = format!("{NO_LOGIN_TIME}{global}");
    fs::write(games.config.path().join("global.toml"), text).unwrap();
}

/// Adds `more` to the file of the game `alpha`, and waits until the session of `alpha/aria` has
/// the new settings.
async fn change_alpha(games: &Games, session: &mut Session, more: &str) {
    let port = games.listening[0].addr().port();
    let game = game_file("127.0.0.1", port, more);
    fs::write(games.config.path().join("games/alpha.toml"), game).unwrap();
    reload(session.server.socket()).await;
    // The reload answers before the session of the world has the new settings.
    let applied = |event: &Event| event.world == ARIA && event.text == SETTINGS_APPLIED;
    session.until("the new settings", applied).await;
}

/// A running server with [`NO_LOGIN_TIME`] and `global` in its `global.toml`, whose game of
/// `alpha/aria` sent each of `lines`.
async fn with_global(global: &str, lines: &[&str]) -> (Games, Session) {
    let games = Games::of_aria(lines).await;
    write_global(&games, global);
    let session = games.with_aria(lines.last().expect("a line")).await;
    (games, session)
}

/// The text of each IC line of `alpha/aria`, from the newest one, on a server with `global` in
/// its `global.toml` whose game of `alpha/aria` sent each of `lines`.
async fn ic_lines(global: &str, lines: &[&str]) -> Vec<String> {
    let (_games, session) = with_global(global, lines).await;
    let reply = search(&session.server, Some(ARIA), ic_lines_of("")).await;
    texts(&reply).into_iter().map(str::to_owned).collect()
}

/// A `global.toml` with the list `exclude` of the table `quote`.
fn excluding(exclude: &str) -> String {
    format!("[quote]\nexclude = {exclude}\n")
}

/// A `global.toml` in which only the rule `pages` reads a page of Bob, and gives it the stream
/// `pages` alone.
const PAGES_RULE: &str = "[disable]\nrules = [\"mux-page\"]\n\n\
    [rules.pages]\npattern = '^Bob pages'\nstream = \"pages\"\n";

/// A server with [`PAGES_RULE`] whose game sent a page and a pose of Bob, and whose client then
/// sent `wave bob`.
async fn a_page_and_a_pose() -> (Games, Session) {
    let (games, session) = with_global(PAGES_RULE, &["Bob pages: hi", "Bob waves."]).await;
    session.client.send_text(ARIA, "wave bob").await.unwrap();
    (games, session)
}

#[tokio::test]
async fn a_line_with_another_stream() {
    let (_games, session) = a_page_and_a_pose().await;
    let reply = search(&session.server, Some(ARIA), ic_lines_of("")).await;
    assert_eq!(texts(&reply), ["Bob waves."]);
}

#[tokio::test]
async fn a_rule_that_takes_a_line_out_of_the_ic_lines() {
    let rule = "[rules.beep]\npattern = 'beeps you'\nstream = 'pages'\n";
    let (games, session) = with_global("", &["Bob beeps you.", "Bob waves."]).await;
    let before = search(&session.server, Some(ARIA), ic_lines_of("")).await;
    write_global(&games, rule);
    support::succeeded(&reload(session.server.socket()).await);
    let after = search(&session.server, Some(ARIA), ic_lines_of("")).await;
    assert_eq!(
        (texts(&before), texts(&after)),
        (vec!["Bob waves.", "Bob beeps you."], vec!["Bob waves."])
    );
}

#[tokio::test]
async fn a_line_with_the_stream_main_and_another_stream() {
    let global = "[rules.both]\npattern = '^Bob says'\nstream = [\"main\", \"talk\"]\n";
    assert_eq!(ic_lines(global, &["Bob says hi"]).await, [""; 0]);
}

#[tokio::test]
async fn a_request_with_no_field() {
    let (_games, session) = a_page_and_a_pose().await;
    let reply = search(&session.server, Some(ARIA), lines_of("")).await;
    assert_eq!(texts(&reply), ["wave bob", "Bob waves.", "Bob pages: hi"]);
}

#[tokio::test]
async fn the_query_still_applies() {
    let (_games, session) = with_global("", &["Bob waves.", "Cat sits."]).await;
    let reply = search(&session.server, Some(ARIA), ic_lines_of("cat")).await;
    assert_eq!(texts(&reply), ["Cat sits."]);
}

// The exclude patterns of a world drop its lines

#[tokio::test]
async fn a_pattern_drops_a_line() {
    let global = excluding("['^<OOC>', '^Cat']");
    let lines = ["<OOC> Bob says hi", "Cat sits.", "Bob waves."];
    assert_eq!(ic_lines(&global, &lines).await, ["Bob waves."]);
}

#[tokio::test]
async fn a_line_with_a_color() {
    let lines = ["\x1b[31m<OOC> hi"];
    assert_eq!(ic_lines(&excluding("['^<OOC>']"), &lines).await, [""; 0]);
}

#[tokio::test]
async fn a_pattern_that_comes_after_the_line() {
    let (games, mut session) = with_global("", &["<OOC> hi"]).await;
    let before = search(&session.server, Some(ARIA), ic_lines_of("")).await;
    change_alpha(&games, &mut session, &excluding("['^<OOC>']")).await;
    let after = search(&session.server, Some(ARIA), ic_lines_of("")).await;
    assert_eq!((texts(&before), texts(&after)), (vec!["<OOC> hi"], vec![]));
}

#[tokio::test]
async fn each_world_has_its_own_patterns() {
    let games = Games::new(said(&["<OOC> hi"]), said(&["<OOC> hi"])).await;
    write_global(&games, "");
    let port = games.listening[0].addr().port();
    let game = game_file("127.0.0.1", port, &excluding("['^<OOC>']"));
    fs::write(games.config.path().join("games/alpha.toml"), game).unwrap();
    let mut session = games.with_aria("<OOC> hi").await;
    connect(&mut session, BRYN, "<OOC> hi").await;
    let reply = search(&session.server, None, ic_lines_of("")).await;
    let lines: Vec<_> = reply
        .events
        .iter()
        .map(|event| (event.text.as_str(), event.world.as_str()))
        .collect();
    assert_eq!(lines, [("<OOC> hi", BRYN)]);
}

#[tokio::test]
async fn a_world_that_the_configuration_no_longer_has() {
    let games = Games::of_aria(&[]).await;
    write_global(&games, &excluding("['^<OOC>']"));
    let dir = dir();
    let journal = FileJournal::open(&dir.path().join("j.db")).unwrap();
    journal.append(&game_line("gamma/gil", "<OOC> hi")).unwrap();
    drop(journal);
    let server = games.server_on(&dir).start().await;
    let reply = search(&server, None, ic_lines_of("")).await;
    assert_eq!(texts(&reply), ["<OOC> hi"]);
}

#[tokio::test]
async fn a_pattern_sees_only_the_first_kib() {
    let global = format!("match_kib = 8\n{}", excluding("['END$']"));
    let long = format!("{}END", "a".repeat(9000));
    assert_eq!(ic_lines(&global, &[&long, "the END"]).await, [long]);
}

// A pattern that fails counts as no match

#[tokio::test]
async fn a_pattern_that_backtracks_too_much() {
    let global = excluding(r"['^(a|aa)+\1b', '^zzz']");
    let letters = "a".repeat(40);
    assert_eq!(ic_lines(&global, &[&letters, "zzz"]).await, [letters]);
}

#[tokio::test]
async fn a_rule_that_backtracks_too_much() {
    let global = "[rules.slow]\npattern = '^(a|aa)+\\1b'\nic = false\n\n\
        [rules.zed]\npattern = '^zzz'\nic = false\n";
    let letters = "a".repeat(40);
    assert_eq!(ic_lines(global, &[&letters, "zzz"]).await, [letters]);
}

// The first rule with ic that matches decides

/// The rule `ooc` of a game, which says that the OOC talk is not IC.
const OOC_RULE: &str = "[rules.ooc]\npattern = '^<OOC>'\nic = false\n\n";

/// The text of each IC line of `alpha/aria`, whose game has [`OOC_RULE`] and sent each of `lines`,
/// and whose character has the file `character`.
async fn ic_lines_with_ooc(character: &str, lines: &[&str]) -> Vec<String> {
    let games = Games::of_aria(lines).await;
    write_global(&games, "");
    let config = games.config.path();
    let port = games.listening[0].addr().port();
    let game = game_file("127.0.0.1", port, OOC_RULE);
    fs::write(config.join("games/alpha.toml"), game).unwrap();
    fs::write(config.join("characters/alpha/aria.toml"), character).unwrap();
    let session = games.with_aria(lines.last().expect("a line")).await;
    let reply = search(&session.server, Some(ARIA), ic_lines_of("")).await;
    texts(&reply).into_iter().map(str::to_owned).collect()
}

#[tokio::test]
async fn a_rule_that_comes_after_the_line() {
    let (games, mut session) = with_global("", &["-----", "Bob waves."]).await;
    let before = search(&session.server, Some(ARIA), ic_lines_of("")).await;
    let rule = "[rules.sep]\npattern = '^-----$'\nic = false\n\n";
    change_alpha(&games, &mut session, rule).await;
    let after = search(&session.server, Some(ARIA), ic_lines_of("")).await;
    assert_eq!(
        (texts(&before), texts(&after)),
        (vec!["Bob waves.", "-----"], vec!["Bob waves."])
    );
}

#[tokio::test]
async fn a_rule_of_the_character_before_a_rule_of_the_game() {
    let dice = "[rules.dice]\npattern = '^<OOC> Bob rolls'\nic = true\n";
    let lines = ["<OOC> Bob rolls 7", "<OOC> Bob says hi"];
    assert_eq!(ic_lines_with_ooc(dice, &lines).await, ["<OOC> Bob rolls 7"]);
}

#[tokio::test]
async fn a_stop_before_a_rule_with_ic() {
    let keep = "[rules.keep]\npattern = '^<OOC> Bob'\nstop = true\n";
    let lines = ["<OOC> Bob says hi", "<OOC> Cat says hi"];
    assert_eq!(ic_lines_with_ooc(keep, &lines).await, ["<OOC> Bob says hi"]);
}

#[tokio::test]
async fn a_true_value_and_an_exclude_pattern() {
    let global = excluding("['^<OOC>']") + "\n[rules.keep]\npattern = '^<OOC>'\nic = true\n";
    assert_eq!(ic_lines(&global, &["<OOC> hi"]).await, [""; 0]);
}

// The answer to a command is not IC

#[tokio::test]
async fn a_scene_command_that_comes_after_the_line() {
    let script = Script::new()
        .send("Bob waves.\r\n")
        .wait_for("+spose nods.")
        .send("Aria nods.\r\n");
    let games = Games::new(script, Script::new()).await;
    // The longest time, so that a slow machine does not end it.
    write_global(&games, "ic.answer_ms = 10000\n");
    let mut session = games.with_aria("Bob waves.").await;
    session
        .client
        .send_text(ARIA, "+spose nods.")
        .await
        .unwrap();
    session.line(ARIA, "Aria nods.").await;
    let before = search(&session.server, Some(ARIA), ic_lines_of("")).await;
    change_alpha(&games, &mut session, "ic.commands = [\"+spose\"]\n").await;
    let after = search(&session.server, Some(ARIA), ic_lines_of("")).await;
    assert_eq!(
        (texts(&before), texts(&after)),
        (vec!["Bob waves."], vec!["Aria nods.", "Bob waves."])
    );
}

// The default rules of a type

/// The text of each IC line of a world of each of `types`, whose journal holds `lines` of its game.
/// `more` is in each game file. The oldest line is the first one.
async fn ic_lines_of_types(types: &[&str], more: &str, lines: &[&str]) -> Vec<Vec<String>> {
    let mut config = ConfigDir::empty().file("global.toml", NO_LOGIN_TIME);
    let dir = dir();
    let journal = FileJournal::open(&dir.path().join("j.db")).unwrap();
    for type_ in types {
        let game =
            format!("extends = \"{type_}\"\nhost = \"mux.example.org\"\nport = 4201\n{more}");
        config = config
            .file(&format!("games/{type_}.toml"), &game)
            .file(&format!("characters/{type_}/aria.toml"), "");
        for line in lines {
            let line = game_line(&format!("{type_}/aria"), line);
            journal.append(&line).unwrap();
        }
    }
    drop(journal);
    let server = ServerBuilder::new().arg("--config").arg(config.path());
    let server = server.in_dir(&dir).journal_in(dir.path()).start().await;
    let mut found = Vec::new();
    for type_ in types {
        let world = format!("{type_}/aria");
        let reply = search(&server, Some(&world), ic_lines_of("")).await;
        found.push(texts(&reply).into_iter().rev().map(str::to_owned).collect());
    }
    found
}

#[tokio::test]
async fn the_connect_notices_of_each_server() {
    let lines = [
        "Bob has connected.",
        "Bob has reconnected.",
        "Bob has disconnected.",
        "Bob has partially disconnected.",
        "Bob has partially HIDDEN-disconnected.",
        "Bob has connected here.",
        "Bob has disconnected here.",
        "Bob has entered the game.",
        "Bob has left the game.",
        "Bob has left the game (idle).",
    ];
    let types = ["tinymux", "pennmush", "rhostmush", "evennia", "aresmush"];
    let found = ic_lines_of_types(&types, "", &lines).await;
    let without = |notices: &[usize]| -> Vec<&str> {
        let kept = lines.iter().enumerate();
        kept.filter(|(place, _)| !notices.contains(place))
            .map(|(_, line)| *line)
            .collect()
    };
    assert_eq!(
        found,
        [
            without(&[0, 1, 2, 3]),
            without(&[0, 1, 2, 3, 4]),
            without(&[0, 1, 2, 3]),
            without(&[7, 8, 9]),
            without(&[0, 2, 5, 6]),
        ]
    );
}

#[tokio::test]
async fn a_pose_with_the_words_of_a_notice() {
    let lines = [
        "Bob has connected. He waves.",
        "Bob says, \"Cat has connected.\"",
    ];
    assert_eq!(ic_lines_of_types(&["tinymux"], "", &lines).await, [lines]);
}

#[tokio::test]
async fn the_edges_of_the_name_of_a_notice() {
    let (longest, too_long) = ("é".repeat(64), "é".repeat(65));
    let notice = |name: &str| format!("{name} has connected.");
    let mut lines = vec![notice("B"), notice(&longest), notice(""), notice(&too_long)];
    lines.extend([",", ":", "=", "\"", "“", "”", "[", "]"].map(|mark| notice(&format!("B{mark}"))));
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    let found = ic_lines_of_types(&["tinymux"], "", &lines).await;
    assert_eq!(found, [lines[2..].to_vec()]);
}

#[tokio::test]
async fn a_world_that_keeps_the_connect_notices() {
    let lines = ["Bob has connected."];
    let keep = "disable.rules = [\"mux-connect\"]\n";
    assert_eq!(ic_lines_of_types(&["tinymux"], keep, &lines).await, [lines]);
}

#[tokio::test]
async fn the_marks_of_a_room() {
    let lines = [
        "<OOC> Bob says, \"brb\"",
        "<FS3> Bob rolls Stealth: Success",
        "<FS3Combat> Bob attacks Cat",
        "<FS3> Bob has connected.",
        "<FS3Combat> Bob has disconnected.",
        "Bob waves.",
    ];
    let found = ic_lines_of_types(&["aresmush"], "", &lines).await;
    assert_eq!(found, [lines[1..].to_vec()]);
}

// A request for IC lines names no sent line

#[tokio::test]
async fn the_kinds_with_the_field() {
    let session = Session::with_worlds(&[ARIA]).await;
    let (game, sent, typed) = (
        LineKind::LINE_KIND_GAME,
        LineKind::LINE_KIND_SENT,
        LineKind::LINE_KIND_TYPED,
    );
    let mut results = Vec::new();
    for kinds in [
        vec![],
        vec![game],
        vec![sent],
        vec![game, sent],
        vec![typed],
        vec![game, typed],
    ] {
        let request = SearchLinesRequest {
            kinds: kinds.into_iter().map(Into::into).collect(),
            ..ic_lines_of("")
        };
        let aria = session.named(ARIA).await;
        let result = session.client.search_lines(Some(&aria), request).await;
        results.push(match result {
            Ok(_) => None,
            Err(ClientError::Refused { refusal, .. }) => Some(refusal),
            Err(other) => panic!("not a refusal: {other:?}"),
        });
    }
    let refused = Some(Refusal::InvalidArgument);
    assert_eq!(results, [None, None, refused, refused, refused, refused]);
}

// The limits of a call count the lines that a pattern drops

#[tokio::test]
async fn a_search_through_dropped_lines() {
    let games = Games::of_aria(&[]).await;
    write_global(&games, &excluding("['^x']"));
    let dir = dir();
    let journal = FileJournal::open(&dir.path().join("j.db")).unwrap();
    journal.append(&game_line(ARIA, "Bob waves.")).unwrap();
    for n in 1..=20_001 {
        journal.append(&game_line(ARIA, &format!("x {n}"))).unwrap();
    }
    drop(journal);
    let server = games.server_on(&dir).start().await;
    let first = search(&server, Some(ARIA), ic_lines_of("")).await;
    let second = search(&server, Some(ARIA), before(first.next, ic_lines_of(""))).await;
    assert_eq!(
        (texts(&first), first.next != 0, texts(&second)),
        (vec![], true, vec!["Bob waves."])
    );
}
