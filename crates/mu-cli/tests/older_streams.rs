//! The streams of the lines that the journal holds, after a change of the line rules, on the
//! binary.

use std::process::Output;
use std::sync::Arc;

use mu_client::PortalClient;
use mu_config::stream::{StreamName, Streams};
use mu_core::world::DirSnapshot;
use mu_core::{FileJournal, Journal as _, MemoryJournal, NewEvent, Seq, StreamsChange, WorldName};
use mu_fake_server::{Listening, Script, ScriptedGame};
use mu_proto::__buffa::oneof::subscribe_response::Message;
use mu_proto::{Event, EventKind, Hello};
use mu_server::HostBuilder;
use rustix::process::Signal;
use tempfile::TempDir;

use support::presence::{attach_host, position};
use support::process::{
    BOUND, ServerBuilder, ServerProcess, named, private_tempdir, server_url, wait_until,
};
use support::{ConfigDir, InTest, mu_async, reload, rule, succeeded};

mod support;

use support::SendText as _;

const ARIA: &str = "alpha/aria";
const CHARACTER: &str = "characters/alpha/aria.toml";
const ON: &str = "autoconnect = true\n";
const BEEP: &str = "Bob beeps you.";

/// The global rule `beep` with the action `stream` in `stream`.
fn beep(stream: &str) -> String {
    rule("beep", &format!("pattern = 'beeps you'\nstream = {stream}"))
}

/// A server with a journal file and the world `alpha/aria` on a scripted game.
struct Rig {
    server: ServerProcess,
    config: ConfigDir,
    dir: Arc<TempDir>,
    _listening: Listening,
}

/// The bytes of `lines`, which `\n` separates, as a game sends them.
fn sent(lines: &str) -> String {
    format!("{}\r\n", lines.replace('\n', "\r\n"))
}

fn builder(dir: &Arc<TempDir>, config: &ConfigDir) -> ServerBuilder {
    ServerBuilder::new()
        .in_dir(dir)
        .journal_in(dir.path())
        .arg("--config")
        .arg(config.path())
}

impl Rig {
    /// A connected world whose game says the lines of each of `says` after the world sends `go`
    /// one more time.
    async fn new(says: &[&str], global: &str) -> Self {
        let script = says.iter().fold(Script::new(), |script, lines| {
            script.wait_for(b"go\r\n").send(sent(lines))
        });
        Self::on(script, global).await
    }

    /// A connected world on a game of `script`.
    async fn on(script: Script, global: &str) -> Self {
        let game = ScriptedGame::new(script);
        let listening = game.listen().await.unwrap();
        let config = ConfigDir::tcp_world(listening.addr().port(), ON).file("global.toml", global);
        let dir = Arc::new(private_tempdir());
        let server = builder(&dir, &config).start().await;
        server.up(ARIA).await;
        Self {
            server,
            config,
            dir,
            _listening: listening,
        }
    }

    /// Makes the game say its next lines, and waits until the journal holds `last`, the last one.
    async fn says(&self, last: &str) {
        self.server.client().send_text(ARIA, "go").await.unwrap();
        holds(&self.server, last).await;
    }

    /// Writes `text` to the file at `path` of the configuration.
    fn write(&self, path: &str, text: &str) {
        std::fs::write(self.config.path().join(path), text).unwrap();
    }

    /// Writes `global.toml`, and reloads.
    async fn change(&self, global: &str) {
        self.write("global.toml", global);
        succeeded(&reload(self.server.socket()).await);
    }

    async fn stop(&mut self) {
        self.server.signal(Signal::TERM);
        self.server.wait_exit().await;
    }

    /// Starts the server again on the same files.
    async fn start(&mut self) {
        self.server = builder(&self.dir, &self.config).start().await;
    }

    /// Runs `mu <args>` on the server.
    async fn mu(&self, args: &[&str]) -> Output {
        mu(&self.server, args).await
    }

    /// The streams of the line `text`, with `,` between them.
    async fn streams(&self, text: &str) -> String {
        streams(&self.server, text).await
    }
}

async fn mu(server: &ServerProcess, args: &[&str]) -> Output {
    let url = server_url(server.socket());
    mu_async(&[args, &["--server", &url]].concat(), &[]).await
}

/// An open stream of a server.
struct Reader(mu_client::EventStream);

impl Reader {
    /// Opens a stream from the event `from`, and gives its first message.
    async fn open(client: &PortalClient, from: u64) -> (Self, Hello) {
        let mut reader = Self(client.subscribe(from).await.unwrap());
        match reader.next().await {
            Some(Message::Hello(hello)) => (reader, *hello),
            other => panic!("not a Hello: {other:?}"),
        }
    }

    /// The next message, or none after the end of the stream.
    async fn next(&mut self) -> Option<Message> {
        wait_until(BOUND, "a message of the stream", self.0.next())
            .await
            .unwrap()
            .and_then(|message| message.message)
    }

    async fn event(&mut self) -> Event {
        match self.next().await {
            Some(Message::Event(event)) => *event,
            other => panic!("not an event: {other:?}"),
        }
    }

    /// The version that ends the stream, after any count of events.
    async fn last_version(&mut self) -> String {
        loop {
            match self.next().await {
                Some(Message::Event(_)) => {}
                Some(Message::StreamsChanged(changed)) => {
                    assert_eq!(self.next().await, None, "the end of the stream");
                    return changed.streams_version;
                }
                other => panic!("no version: {other:?}"),
            }
        }
    }
}

/// The version of the streams of `server`.
async fn version(server: &ServerProcess) -> String {
    Reader::open(&server.client(), 1).await.1.streams_version
}

/// The first message of a new stream from `from`, and the events up to the last one at its start.
async fn read(server: &ServerProcess, from: u64) -> (Hello, Vec<Event>) {
    let (mut reader, hello) = Reader::open(&server.client(), from).await;
    let mut events = Vec::new();
    for _ in from..=hello.last_seq {
        events.push(reader.event().await);
    }
    (hello, events)
}

/// Waits until the journal of `server` holds the line `text`.
async fn holds(server: &ServerProcess, text: &str) {
    let mut stream = server.client().subscribe(1).await.unwrap();
    wait_until(BOUND, format_args!("the line {text}"), async {
        while let Some(message) = stream.next().await.unwrap() {
            if matches!(message.message, Some(Message::Event(event)) if event.text == text) {
                return;
            }
        }
        panic!("the stream ended before {text}");
    })
    .await;
}

/// The event with the text `text`.
async fn event(server: &ServerProcess, text: &str) -> Event {
    let events = read(server, 1).await.1;
    let found = events.iter().find(|event| event.text == text);
    found
        .unwrap_or_else(|| panic!("no {text} in {events:?}"))
        .clone()
}

async fn streams(server: &ServerProcess, text: &str) -> String {
    event(server, text).await.streams.join(",")
}

#[tokio::test]
async fn a_new_rule() {
    let rig = Rig::new(&[BEEP], "").await;
    rig.says(BEEP).await;
    assert_eq!(rig.streams(BEEP).await, "main");
    rig.change(&beep("['pages', 'main']")).await;
    assert_eq!(rig.streams(BEEP).await, "pages,main");
}

#[tokio::test]
async fn a_rule_that_went() {
    let rig = Rig::new(&[BEEP], &beep("'pages'")).await;
    rig.says(BEEP).await;
    assert_eq!(rig.streams(BEEP).await, "pages");
    rig.change("").await;
    assert_eq!(rig.streams(BEEP).await, "main");
}

#[tokio::test]
async fn a_change_while_the_server_is_stopped() {
    let mut rig = Rig::new(&[BEEP], "").await;
    rig.says(BEEP).await;
    rig.stop().await;
    rig.write("global.toml", &beep("'pages'"));
    rig.start().await;
    assert_eq!(rig.streams(BEEP).await, "pages");
}

#[tokio::test]
async fn a_world_that_left_the_configuration() {
    let rig = Rig::new(&[BEEP], &beep("'pages'")).await;
    rig.says(BEEP).await;
    succeeded(&rig.mu(&["world", "remove", ARIA]).await);
    assert_eq!(rig.streams(BEEP).await, "main");
}

#[tokio::test]
async fn a_world_that_left_while_the_server_is_stopped() {
    let mut rig = Rig::new(&[BEEP], &beep("'pages'")).await;
    rig.says(BEEP).await;
    rig.stop().await;
    std::fs::remove_file(rig.config.path().join(CHARACTER)).unwrap();
    rig.start().await;
    assert_eq!(rig.streams(BEEP).await, "main");
}

/// Reports that the person read the line [`BEEP`] in `stream`, and gives its number.
async fn reads_beep(rig: &Rig, stream: &str) -> u64 {
    let client = rig.server.client();
    let seq = event(&rig.server, BEEP).await.seq;
    let host = attach_host(&client).await;
    host.sees_in(&client, stream, seq).await;
    seq
}

/// The read position of the person in `stream` of `alpha/aria`, or 0 for none.
async fn position_in(rig: &Rig, stream: &str) -> u64 {
    position(&rig.server.client(), ARIA, stream).await
}

#[tokio::test]
async fn a_change_of_the_rules_while_the_server_is_stopped() {
    let mut rig = Rig::new(&[BEEP], "").await;
    rig.says(BEEP).await;
    let seq = reads_beep(&rig, "main").await;
    assert_eq!(position_in(&rig, "pages").await, 0);
    rig.stop().await;
    assert!(rig.dir.path().join("j.db.presence").is_file());
    rig.write("global.toml", &beep("'pages'"));
    rig.start().await;
    assert_eq!(
        (rig.streams(BEEP).await, position_in(&rig, "pages").await),
        ("pages".to_owned(), seq)
    );
}

#[tokio::test]
async fn a_world_that_left_and_came_back_stays_read() {
    let rig = Rig::new(&[BEEP], &beep("'pages'")).await;
    rig.says(BEEP).await;
    let seq = reads_beep(&rig, "pages").await;
    assert_eq!(position_in(&rig, "main").await, 0);
    succeeded(&rig.mu(&["world", "remove", ARIA]).await);
    assert_eq!(
        (rig.streams(BEEP).await, position_in(&rig, "main").await),
        ("main".to_owned(), seq)
    );
    rig.write(CHARACTER, "");
    succeeded(&reload(rig.server.socket()).await);
    assert_eq!(
        (rig.streams(BEEP).await, position_in(&rig, "pages").await),
        ("pages".to_owned(), seq)
    );
}

#[tokio::test]
async fn a_rename_judges_no_line() {
    const BRYN: &str = "alpha/bryn";
    let rig = Rig::new(&[BEEP], &beep("'pages'")).await;
    rig.says(BEEP).await;
    let client = rig.server.client();
    client
        .disconnect(&named(&client, ARIA).await)
        .await
        .unwrap();
    let before = version(&rig.server).await;
    succeeded(&rig.mu(&["world", "rename", ARIA, BRYN]).await);
    // Each pass over the lines of a world gives a new version.
    assert_eq!(
        (rig.streams(BEEP).await, version(&rig.server).await),
        ("pages".to_owned(), before)
    );
}

#[tokio::test]
async fn a_rule_that_changes_the_streams() {
    let rig = Rig::new(&[BEEP], "").await;
    rig.says(BEEP).await;
    let (mut reader, hello) = Reader::open(&rig.server.client(), 1).await;
    rig.change(&beep("'pages'")).await;
    let new = reader.last_version().await;
    assert_ne!(new, hello.streams_version);
    assert_eq!(version(&rig.server).await, new);
}

#[tokio::test]
async fn a_rule_that_changes_only_a_color() {
    let rig = Rig::new(&["Aria waves.", BEEP], "").await;
    rig.says("Aria waves.").await;
    let (mut reader, hello) = Reader::open(&rig.server.client(), 1).await;
    let color = "[rules.me]\npattern = 'Aria'\nstyle = { fg = 'cyan' }\n";
    rig.change(color).await;
    assert_eq!(version(&rig.server).await, hello.streams_version);
    rig.says(BEEP).await;
    while reader.event().await.text != BEEP {}
}

#[tokio::test]
async fn a_restart_with_the_same_rules() {
    let mut rig = Rig::new(&[BEEP], &beep("'pages'")).await;
    rig.says(BEEP).await;
    let before = version(&rig.server).await;
    rig.stop().await;
    rig.start().await;
    assert_eq!(version(&rig.server).await, before);
}

#[tokio::test]
async fn a_new_version_ends_each_open_stream() {
    let rig = Rig::new(&[BEEP], "").await;
    rig.says(BEEP).await;
    let client = rig.server.client();
    let (mut first, hello) = Reader::open(&client, 1).await;
    let (mut second, _) = Reader::open(&client, hello.last_seq + 1).await;
    rig.change(&beep("'pages'")).await;
    let new = version(&rig.server).await;
    assert_eq!(
        [first.last_version().await, second.last_version().await],
        [new.clone(), new]
    );
}

#[tokio::test]
async fn a_stream_that_opens_during_a_held_change() {
    let journal = Arc::new(MemoryJournal::new(64).unwrap());
    let world: WorldName = ARIA.parse().unwrap();
    let say = |text: &str| {
        let line = NewEvent {
            world: world.clone(),
            kind: mu_core::EventKind::Line,
            source: mu_core::Source::Game,
            text: text.to_owned(),
            depth: 0,
            metadata: mu_core::Metadata::default(),
            streams: Streams::main(),
            ways: mu_config::Ways::NONE,
        };
        journal.append(&line).unwrap().seq
    };
    let seq = say("one");
    let empty = ConfigDir::empty();
    let server = InTest::start(
        HostBuilder::new(None, DirSnapshot::take(empty.path()).unwrap()).journal(journal.clone()),
    );
    let client = server.client();
    let (mut before, _) = Reader::open(&client, 1).await;
    let hold = journal.stream_versions().hold();
    let pages = Streams::new(vec![StreamName::new("pages").unwrap()]).unwrap();
    let change = StreamsChange {
        lines: vec![(seq, pages)],
        rules: None,
    };
    journal.set_streams(&world, &change).unwrap();
    let (mut during, hello) = Reader::open(&client, 1).await;
    drop(hold);
    assert_eq!(before.last_version().await, hello.streams_version);
    say("two");
    let one = during.event().await;
    assert_eq!(
        (one.streams, during.event().await.text),
        (vec!["pages".to_owned()], "two".to_owned())
    );
}

#[tokio::test]
async fn a_world_that_leaves_the_configuration() {
    let rig = Rig::new(&[BEEP], "").await;
    rig.says(BEEP).await;
    std::fs::create_dir(rig.config.path().join("characters/beta")).unwrap();
    rig.write("games/beta.toml", support::BASE_GAME);
    rig.write("characters/beta/bryn.toml", "");
    succeeded(&reload(rig.server.socket()).await);
    let before = version(&rig.server).await;
    succeeded(&rig.mu(&["world", "remove", "beta/bryn"]).await);
    assert_eq!(version(&rig.server).await, before);
    succeeded(&rig.mu(&["world", "remove", ARIA]).await);
    assert_ne!(version(&rig.server).await, before);
}

#[tokio::test]
async fn a_reload_of_two_worlds_gives_one_version() {
    const BRYN: &str = "alpha/bryn";
    let rig = Rig::new(&[BEEP], "").await;
    rig.says(BEEP).await;
    rig.write("characters/alpha/bryn.toml", ON);
    succeeded(&reload(rig.server.socket()).await);
    rig.server.up(BRYN).await;
    let client = rig.server.client();
    let (mut reader, hello) = Reader::open(&client, 1).await;
    client.send_text(BRYN, "go").await.unwrap();
    let is_beep = |event: &Event| event.world == BRYN && event.text == BEEP;
    while !is_beep(&reader.event().await) {}
    rig.change(&beep("'pages'")).await;
    let new = reader.last_version().await;
    assert_ne!(new, hello.streams_version);
    // A version for each world gives another one after the first message.
    assert_eq!(version(&rig.server).await, new);
}

/// A reply to the command `WHO` that the type `tinymux` reads.
const REPLY: [&str; 3] = [
    "Player Name        On For Idle",
    "Ann   01:23   0s",
    "1 Player logged in, 1 record, no maximum.",
];

/// A world whose journal holds the line `before` and then a hidden reply.
async fn a_hidden_reply() -> Rig {
    let answer = format!("before\n{}", REPLY.join("\n"));
    let rig = Rig::on(Script::new().wait_for(b"WHO\r\n").send(sent(&answer)), "").await;
    let client = rig.server.client();
    client
        .refresh_player_names(&named(&client, ARIA).await)
        .await
        .unwrap();
    holds(&rig.server, REPLY[2]).await;
    rig
}

#[tokio::test]
async fn the_metadata_of_a_reply() {
    let mut rig = a_hidden_reply().await;
    rig.stop().await;
    let journal = FileJournal::open(&rig.dir.path().join("j.db")).unwrap();
    let events = journal.read(Seq(1), 100).unwrap().events;
    let lines: Vec<(&str, Vec<(&str, &str)>)> = events
        .iter()
        .filter(|event| event.source == mu_core::Source::Game)
        .map(|event| (event.text.as_str(), event.metadata.iter().collect()))
        .collect();
    let of_reply = |text| (text, vec![("mu.reply", "player_names")]);
    let [first, row, last] = REPLY.map(of_reply);
    assert_eq!(lines, [("before", vec![]), first, row, last]);
}

#[tokio::test]
async fn a_reply_of_a_world_that_left_the_configuration() {
    let rig = a_hidden_reply().await;
    succeeded(&rig.mu(&["world", "remove", ARIA]).await);
    for text in REPLY {
        assert_eq!(rig.streams(text).await, "__player_names", "{text}");
    }
    assert_eq!(rig.streams("before").await, "main");
}

#[tokio::test]
async fn a_rule_that_matches_a_row_of_an_older_reply() {
    let rig = a_hidden_reply().await;
    rig.change(&rule(
        "friend",
        "pattern = 'Ann|before'\nstream = 'friends'",
    ))
    .await;
    assert_eq!(
        (rig.streams(REPLY[1]).await, rig.streams("before").await),
        ("__player_names".to_owned(), "friends".to_owned())
    );
}

/// The rules `who`, which captures from `Player Name` to `End`, and `chan`, as the scenarios have
/// them.
const WHO: &str = "[rules.who]
pattern = '^Player Name'
until = '^End'
stream = 'who'
";
const CHAN: &str = "[rules.chan]
pattern = '^#'
stream = 'chat'
";
const HEAD: &str = "Player Name  Idle";
const ROW: &str = "Aria  3m";

/// The streams of the first line and of the next line of a capture of the rules `before`, with a
/// reload of the rules `after` between the two lines.
async fn capture_over(before: &str, after: &str) -> [String; 2] {
    let rig = Rig::new(&[HEAD, ROW], before).await;
    rig.says(HEAD).await;
    assert_eq!(rig.streams(HEAD).await, "who");
    rig.change(after).await;
    rig.says(ROW).await;
    [rig.streams(HEAD).await, rig.streams(ROW).await]
}

#[tokio::test]
async fn a_change_of_another_rule_during_a_capture() {
    let before = format!("{WHO}{CHAN}");
    let after = before.replace("'chat'", "'talk'");
    assert_eq!(capture_over(&before, &after).await, ["who", "who"]);
}

#[tokio::test]
async fn the_rule_of_the_capture_goes() {
    assert_eq!(capture_over(WHO, "").await, ["main", "main"]);
}

#[tokio::test]
async fn another_setting_during_a_capture() {
    let after = format!("line_break = '%n'\n{WHO}");
    assert_eq!(capture_over(WHO, &after).await, ["who", "who"]);
}

#[tokio::test]
async fn a_new_name_of_the_rule_during_a_capture() {
    let after = WHO.replace("rules.who", "rules.list");
    assert_eq!(capture_over(WHO, &after).await, ["who", "who"]);
}

#[tokio::test]
async fn a_new_color_during_a_capture() {
    let after = format!("{WHO}[rules.tint]\npattern = 'Aria'\nstyle = {{ fg = 'red' }}\n");
    assert_eq!(capture_over(WHO, &after).await, ["who", "who"]);
}

#[tokio::test]
async fn another_match_kib_moves_a_line() {
    let far = format!("{} beeps you", "a".repeat(9 * 1024));
    let rig = Rig::new(&[&far], &beep("'pages'")).await;
    rig.says(&far).await;
    assert_eq!(rig.streams(&far).await, "main");
    rig.change(&format!("match_kib = 16\n{}", beep("'pages'")))
        .await;
    assert_eq!(rig.streams(&far).await, "pages");
}

#[tokio::test]
async fn a_restored_line() {
    let rig = Rig::new(&[BEEP], "").await;
    rig.says(BEEP).await;
    let file = rig.dir.path().join("b.jsonl");
    let file = file.to_str().unwrap();
    succeeded(&rig.mu(&["journal", "backup", file]).await);
    // The world is down, so the restore connects nothing.
    rig.write(CHARACTER, "");
    rig.write("global.toml", &beep("'pages'"));
    let new = Arc::new(private_tempdir());
    let server = builder(&new, &rig.config)
        .arg("--wait-for-restore")
        .start()
        .await;
    succeeded(&mu(&server, &["journal", "restore", file]).await);
    assert_eq!(streams(&server, BEEP).await, "pages");
}

#[tokio::test]
async fn a_stream_from_the_middle_of_a_capture() {
    let list = format!("{HEAD}\n{ROW}\nBob  5m\nEnd");
    let rig = Rig::new(&[&list], WHO).await;
    rig.says("End").await;
    let from = event(&rig.server, "Bob  5m").await.seq;
    let events = read(&rig.server, from).await.1;
    assert_eq!(
        (events[0].text.as_str(), &events[0].streams[..]),
        ("Bob  5m", &["who".to_owned()][..])
    );
}

/// The lines of the log of `server` that warn about a rule on older lines.
fn warnings(server: &ServerProcess) -> Vec<String> {
    server
        .stderr()
        .into_iter()
        .filter(|line| line.contains("WARN") && line.contains("rule"))
        .collect()
}

#[tokio::test]
async fn a_bad_name_in_older_lines() {
    let rig = Rig::new(&["[Role.Play] hi\n[Role.Play] yo"], "").await;
    rig.says("[Role.Play] yo").await;
    let before = read(&rig.server, 1).await.0.last_seq;
    rig.change(&rule(
        "chan",
        "pattern = '^\\[([^\\]]+)\\] '\nstream = 'chan-$1'",
    ))
    .await;
    let new: Vec<(EventKind, String)> = read(&rig.server, before + 1)
        .await
        .1
        .into_iter()
        .map(|event| (event.kind.as_known().expect("a known kind"), event.text))
        .collect();
    let echo = "settings changed, applied".to_owned();
    assert_eq!(new, [(EventKind::EVENT_KIND_ECHO, echo)]);
    let is_warning = |line: &str| line.contains("WARN") && line.contains("rule");
    assert!(rig.server.wait_stderr(is_warning).await.is_some());
    let warnings = warnings(&rig.server);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    let warning = warnings[0].to_lowercase();
    assert!(
        warning.contains(ARIA) && warning.contains("rule chan"),
        "{warning}"
    );
    for text in ["role.play", " hi", " yo"] {
        assert!(!warning.contains(text), "{warning}");
    }
}
