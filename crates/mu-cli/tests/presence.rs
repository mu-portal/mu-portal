//! The scenarios of the presence on the built binary: several screens of one person.

use std::fs;
use std::sync::Arc;

use mu_client::PortalClient;
use rustix::process::Signal;

use support::pairing::{Verb, joined_host, on};
use support::presence::{attach, game_says, left, position, wait_position, wait_tabs, wait_text};
use support::process::{
    Answers, BOUND, PtyClient, ServerBuilder, ServerProcess, Session, TWO_WORLDS, greeting,
    private_tempdir, server_url, wait_until,
};
use support::{BARE, ConfigDir, layout_file, rule, stderr, stdout};

mod support;

const ALT_RIGHT: &[u8] = b"\x1b[1;3C";
const ALT_LEFT: &[u8] = b"\x1b[1;3D";
const PAGE_UP: &[u8] = b"\x1b[5~";
const PAGE_DOWN: &[u8] = b"\x1b[6~";
const FOCUS_IN: &[u8] = b"\x1b[I";
const FOCUS_OUT: &[u8] = b"\x1b[O";

/// A client on the server of `session` with the device name `device`, after the greeting of
/// `alpha/aria`.
async fn screen(session: &Session, device: &str) -> PtyClient {
    let server = &session.server;
    let args = ["--device".as_ref(), device.as_ref()];
    let client = PtyClient::start_args(
        server.socket(),
        server.dir().path(),
        Answers::Default,
        &args,
        &[],
    );
    wait_text(&client, &greeting("alpha/aria")).await;
    client
}

/// A server with two worlds over `config`, after the greeting of each world.
async fn server_over(config: &ConfigDir) -> Session {
    let builder = ServerBuilder::new()
        .fake_worlds(TWO_WORLDS)
        .arg("--config")
        .arg(config.path());
    let mut session = Session::start(builder).await;
    for world in TWO_WORLDS {
        session.welcome(world).await;
    }
    session
}

/// A server over `config` with the screen `desk` on `alpha/aria` and the screen `laptop` on
/// `beta/bryn`. `laptop` shows no mark, and a person used both.
async fn two_screens(config: &ConfigDir) -> (Session, PtyClient, PtyClient) {
    let session = server_over(config).await;
    let mut desk = screen(&session, "desk").await;
    let mut laptop = screen(&session, "laptop").await;
    laptop.send(ALT_RIGHT);
    wait_tabs(&laptop, "alpha/aria [beta/bryn]").await;
    // A client reads a key after it told its core which panes the last frame drew.
    for client in [&mut desk, &mut laptop] {
        type_in(client, "draft").await;
    }
    (session, desk, laptop)
}

/// Types `text` into the editor of `client`, and waits until it shows. So the client read each
/// byte that came before it.
async fn type_in(client: &mut PtyClient, text: &str) {
    client.send(text.as_bytes());
    wait_text(client, text).await;
}

/// Waits until the server has `world` as the current world of `device`. The report with it holds
/// also each read position that the client had then.
async fn wait_current(client: &PortalClient, device: &str, world: &str) {
    wait_until(BOUND, format_args!("{world} on {device}"), async {
        while !client
            .list_devices()
            .await
            .unwrap()
            .iter()
            .any(|record| record.name == device && record.current_world.as_deref() == Some(world))
        {
            tokio::task::yield_now().await;
        }
    })
    .await;
}

#[tokio::test]
async fn a_second_screen_loses_the_mark() {
    let session = Session::with_worlds(TWO_WORLDS).await;
    let desk = screen(&session, "desk").await;
    let mut laptop = screen(&session, "laptop").await;
    for client in [&desk, &laptop] {
        wait_tabs(client, "[alpha/aria] beta/bryn*").await;
    }
    laptop.send(ALT_RIGHT);
    wait_tabs(&desk, "[alpha/aria] beta/bryn").await;
}

#[tokio::test]
async fn a_client_that_starts_again() {
    let mut session = Session::with_worlds(TWO_WORLDS).await;
    let mut client = screen(&session, "desk").await;
    wait_tabs(&client, "[alpha/aria] beta/bryn*").await;
    client.send(ALT_RIGHT);
    wait_tabs(&client, "alpha/aria [beta/bryn]").await;
    let server = session.server.client();
    wait_current(&server, "desk", "beta/bryn").await;
    client.send(ALT_LEFT);
    wait_tabs(&client, "[alpha/aria] beta/bryn").await;
    // The position of beta/bryn is on the server with this report at the latest.
    wait_current(&server, "desk", "alpha/aria").await;
    client.send(b"\x03\x03");
    let exit = client.exit_within(BOUND).await.expect("the client exits");
    assert!(exit.success());
    // The journal gives this line after each line of beta/bryn.
    game_says(&mut session, "alpha/aria", "the end").await;
    let client = screen(&session, "desk").await;
    wait_text(&client, "the end").await;
    wait_tabs(&client, "[alpha/aria] beta/bryn").await;
}

#[tokio::test]
async fn a_window_with_no_focus_leaves_the_mark() {
    let (mut session, mut desk, laptop) = two_screens(&ConfigDir::empty()).await;
    desk.send(FOCUS_OUT);
    type_in(&mut desk, " more").await;
    let seq = game_says(&mut session, "alpha/aria", "hello").await;
    wait_text(&desk, "You say, \"hello\"").await;
    wait_tabs(&laptop, "alpha/aria* [beta/bryn]").await;
    desk.send(ALT_RIGHT);
    let server = session.server.client();
    wait_current(&server, "desk", "beta/bryn").await;
    assert!(position(&server, "alpha/aria", "main").await < seq);
    desk.send(ALT_LEFT);
    wait_current(&server, "desk", "alpha/aria").await;
    assert!(position(&server, "alpha/aria", "main").await < seq);
    desk.send(FOCUS_IN);
    wait_tabs(&laptop, "alpha/aria [beta/bryn]").await;
}

#[tokio::test]
async fn a_terminal_that_reports_nothing() {
    let (mut session, _desk, laptop) = two_screens(&ConfigDir::empty()).await;
    let seq = game_says(&mut session, "alpha/aria", "hello").await;
    wait_position(&session.server.client(), "alpha/aria", "main", seq).await;
    // The laptop has the line of alpha/aria when it shows the next one.
    game_says(&mut session, "beta/bryn", "next").await;
    wait_text(&laptop, "You say, \"next\"").await;
    wait_tabs(&laptop, "alpha/aria [beta/bryn]").await;
}

/// The layout of the device `laptop` beside [`with_chat`]: the world tabs on the top row, and an
/// output of `chat`. A client marks a world only for a line that an output of its own layout shows.
const LAPTOP: &[&str] = &[
    "output",
    "tabs above main",
    "output as chat below main, 30%",
    "editor below chat",
    "[outputs.chat]",
    r#"show = ["chat"]"#,
];

/// A configuration that sends each line `You say, "[...` to the stream `chat`, with the layout
/// `lines` on the device `desk` and [`LAPTOP`] on the device `laptop`.
fn with_chat(lines: &[&str]) -> ConfigDir {
    let chat = rule("chan", "pattern = '^You say, \"\\['\nstream = \"chat\"");
    ConfigDir::empty()
        .file("global.toml", &chat)
        .file("clients/layouts/two.toml", &layout_file(lines))
        .file("clients/devices/desk.toml", "layout = \"two\"\n")
        .file("clients/layouts/away.toml", &layout_file(LAPTOP))
        .file("clients/devices/laptop.toml", "layout = \"away\"\n")
}

#[tokio::test]
async fn a_scrolled_pane_leaves_the_mark() {
    let config = with_chat(&[
        BARE[0],
        BARE[1],
        "output as chat right of main, 50%",
        "[outputs.chat]",
        r#"show = ["chat"]"#,
    ]);
    let (mut session, mut desk, laptop) = two_screens(&config).await;
    for number in 1..=30 {
        game_says(&mut session, "alpha/aria", &format!("line {number}.")).await;
    }
    wait_text(&desk, "\"line 30.\"").await;
    desk.send(PAGE_UP);
    desk.wait_rows("an older page", |rows| {
        !rows.iter().any(|row| row.contains("\"line 30.\""))
    })
    .await;
    // The core has the panes of that frame when the client reads the next key.
    type_in(&mut desk, " more").await;
    let seq = game_says(&mut session, "alpha/aria", "hello").await;
    // The pane of chat shows this line, so the client has the line of main too.
    let chat = game_says(&mut session, "alpha/aria", "[ooc] hi").await;
    let server = session.server.client();
    wait_position(&server, "alpha/aria", "chat", chat).await;
    assert!(position(&server, "alpha/aria", "main").await < seq);
    wait_tabs(&laptop, "alpha/aria* [beta/bryn]").await;
    for _ in 0..2 {
        desk.send(PAGE_DOWN);
    }
    wait_tabs(&laptop, "alpha/aria [beta/bryn]").await;
}

#[tokio::test]
async fn a_pane_behind_another_one() {
    let config = with_chat(&[
        BARE[0],
        "output as chat with main",
        BARE[1],
        "[outputs.chat]",
        r#"show = ["chat"]"#,
    ]);
    let (mut session, mut desk, laptop) = two_screens(&config).await;
    let chat = game_says(&mut session, "alpha/aria", "[ooc] hi").await;
    // Only the line of chat can give this mark, because the game did not send the next line yet.
    wait_tabs(&laptop, "alpha/aria* [beta/bryn]").await;
    let seq = game_says(&mut session, "alpha/aria", "hello").await;
    let server = session.server.client();
    wait_position(&server, "alpha/aria", "main", seq).await;
    assert!(position(&server, "alpha/aria", "chat").await < chat);
    wait_tabs(&laptop, "alpha/aria* [beta/bryn]").await;
    // The draft goes first, because the editor takes the command.
    desk.send(b"\x15/pane-next\r");
    wait_text(&desk, "[ooc] hi").await;
    wait_tabs(&laptop, "alpha/aria [beta/bryn]").await;
}

/// A server, and a client of it, after the clients `devices` on the host left.
async fn server_with(devices: &[&str]) -> (ServerProcess, PortalClient) {
    let server = ServerBuilder::new().start().await;
    let client = server.client();
    for device in devices {
        left(&client, device).await;
    }
    (server, client)
}

/// The names of the records on the server of `client`.
async fn names(client: &PortalClient) -> Vec<String> {
    let devices = client.list_devices().await.unwrap();
    devices.into_iter().map(|device| device.name).collect()
}

/// Starts the server of `builder`, lets the client `desk` report and leave, and stops the server.
async fn run_with_a_report(builder: ServerBuilder) {
    let mut server = builder.start().await;
    left(&server.client(), "desk").await;
    server.signal(Signal::TERM);
    server.wait_exit().await;
}

#[tokio::test]
async fn a_record_outlives_a_restart_of_the_program() {
    let dir = Arc::new(private_tempdir());
    let journal = dir.path().join("j.db");
    let builder = || {
        let builder = ServerBuilder::new().in_dir(&dir);
        builder
            .env("MU_JOURNAL_KIND", None::<&str>)
            .journal_file(&journal)
    };
    run_with_a_report(builder()).await;
    assert!(dir.path().join("j.db.presence").is_file());
    let server = builder().start().await;
    assert_eq!(names(&server.client()).await, ["desk"]);
}

#[tokio::test]
async fn a_program_with_a_memory_journal_writes_no_presence() {
    let dir = Arc::new(private_tempdir());
    let data = dir.path().join("data");
    // The server makes no directory for this file, so without this one a wrong path makes no file.
    let files = data.join("mu");
    fs::create_dir_all(&files).unwrap();
    let builder = ServerBuilder::new().in_dir(&dir);
    let builder = builder
        .arg("--journal-kind")
        .arg("memory")
        .env("XDG_DATA_HOME", Some(&data));
    run_with_a_report(builder).await;
    assert_eq!(fs::read_dir(&files).unwrap().count(), 0);
}

/// Runs `mu device forget <args>` on `server`, asserts the exit status `code`, and gives stdout
/// and stderr.
async fn forget(server: &ServerProcess, args: &[&str], code: i32) -> (String, String) {
    let output = on(server, &[&["device", "forget"], args].concat()).await;
    let texts = (stdout(&output), stderr(&output));
    assert_eq!(
        output.status.code(),
        Some(code),
        "{texts:?}\n{}",
        support::ended(&output)
    );
    texts
}

/// Starts `mu device forget <args>` on `server`.
fn asked(server: &ServerProcess, args: &[&str]) -> Verb {
    let url = server_url(server.socket());
    let start = ["device", "forget", "--server", &url];
    Verb::start(&[&start, args].concat(), &[])
}

#[tokio::test]
async fn forget_with_a_pattern() {
    let (server, client) = server_with(&["desk", "test-1", "test-2"]).await;
    let (out, err) = forget(&server, &["test-*", "--yes"], 0).await;
    assert_eq!(out, "test-1: forgotten\ntest-2: forgotten\n");
    assert_eq!(err, "");
    assert_eq!(names(&client).await, ["desk"]);
}

#[tokio::test]
async fn forget_with_a_question_mark() {
    let (server, client) = server_with(&["test-1", "test-10"]).await;
    let (out, _) = forget(&server, &["test-?", "--yes"], 0).await;
    assert_eq!(out, "test-1: forgotten\n");
    assert_eq!(names(&client).await, ["test-10"]);
}

#[tokio::test]
async fn forget_with_a_bad_pattern() {
    let (server, client) = server_with(&["test-1"]).await;
    let (_, err) = forget(&server, &["test-1", "Test*", "--yes"], 2).await;
    assert!(err.contains("Test*"), "{err}");
    assert_eq!(names(&client).await, ["test-1"]);
}

#[tokio::test]
async fn forget_each_client_of_the_host() {
    let (server, _device) = joined_host(&[]).await;
    let client = server.client();
    left(&client, "test-1").await;
    let _desk = attach(client.clone(), &client, "desk").await;
    let (out, err) = forget(&server, &["--all", "--yes"], 0).await;
    assert_eq!((&*out, &*err), ("test-1: forgotten\n", ""));
    assert_eq!(names(&client).await, ["desk", "laptop"]);
}

#[tokio::test]
async fn forget_needs_a_pattern_or_all() {
    let (server, client) = server_with(&["test-1"]).await;
    forget(&server, &["--yes"], 2).await;
    assert_eq!(names(&client).await, ["test-1"]);
}

#[tokio::test]
async fn forget_takes_no_pattern_with_all() {
    let (server, client) = server_with(&["test-1"]).await;
    forget(&server, &["test-*", "--all", "--yes"], 2).await;
    assert_eq!(names(&client).await, ["test-1"]);
}

#[tokio::test]
async fn a_no_forgets_nothing() {
    let (server, client) = server_with(&["test-1"]).await;
    let mut verb = asked(&server, &["test-1"]);
    verb.err("test-1  last used ").await;
    verb.answer("n").await;
    let text = verb.fails().await;
    assert!(text.contains("Forget this device? [y/N]"), "{text}");
    assert_eq!(names(&client).await, ["test-1"]);
}

#[tokio::test]
async fn the_end_of_stdin_forgets_nothing() {
    let (server, client) = server_with(&["test-1"]).await;
    let mut verb = asked(&server, &["test-1"]);
    verb.end_stdin();
    verb.fails().await;
    assert_eq!(names(&client).await, ["test-1"]);
}

#[tokio::test]
async fn a_yes_forgets_the_matches() {
    let (server, client) = server_with(&["test-1", "test-2"]).await;
    let mut verb = asked(&server, &["test-*"]);
    verb.answer("y").await;
    let (code, text) = verb.exit().await;
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("Forget these 2 devices? [y/N]"), "{text}");
    assert_eq!(names(&client).await, Vec::<String>::new());
}

#[tokio::test]
async fn forget_of_an_attached_client() {
    let (server, client) = server_with(&[]).await;
    let _desk = attach(client.clone(), &client, "desk").await;
    let (out, err) = forget(&server, &["desk", "--yes"], 1).await;
    assert_eq!(out, "");
    assert!(err.contains("desk") && err.contains("attached"), "{err}");
    assert_eq!(names(&client).await, ["desk"]);
}

#[tokio::test]
async fn forget_names_a_paired_device() {
    let (server, _device) = joined_host(&[]).await;
    let (out, err) = forget(&server, &["laptop", "--yes"], 1).await;
    assert_eq!(out, "");
    assert!(err.contains("mu device revoke laptop"), "{err}");
}

#[tokio::test]
async fn forget_of_an_unknown_name() {
    let (server, _client) = server_with(&["desk"]).await;
    let (out, err) = forget(&server, &["attic", "--yes"], 1).await;
    assert_eq!(out, "");
    assert!(err.contains("attic"), "{err}");
}

#[tokio::test]
async fn one_match_goes_and_one_stays() {
    let (server, client) = server_with(&["test-1"]).await;
    let _desk = attach(client.clone(), &client, "desk").await;
    let (out, err) = forget(&server, &["test-*", "desk", "--yes"], 1).await;
    assert_eq!(out, "test-1: forgotten\n");
    assert!(err.contains("desk") && err.contains("attached"), "{err}");
    assert_eq!(names(&client).await, ["desk"]);
}

#[tokio::test]
async fn a_client_attaches_during_the_question() {
    let (server, client) = server_with(&["test-1"]).await;
    let mut verb = asked(&server, &["test-1"]);
    verb.err("test-1  last used ").await;
    let _attached = attach(client.clone(), &client, "test-1").await;
    verb.answer("y").await;
    let text = verb.fails().await;
    assert!(text.contains("test-1: a client is attached"), "{text}");
    assert_eq!(names(&client).await, ["test-1"]);
}
