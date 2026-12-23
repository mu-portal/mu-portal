//! The scenarios of the presence on the built binary: several screens of one person.

use futures::StreamExt as _;
use mu_client::PortalClient;

use support::process::{
    Answers, BOUND, PtyClient, ServerBuilder, Session, TWO_WORLDS, greeting, wait_until,
};
use support::{BARE, ConfigDir, layout_file, rule};

mod support;

use support::SendText as _;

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
    type_in(&mut desk, "draft").await;
    (session, desk, laptop)
}

/// Waits until the top row of `client` is `tabs`.
async fn wait_tabs(client: &PtyClient, tabs: &str) {
    let what = format!("top row {tabs}");
    client.wait_top(&what, |top| top.trim_end() == tabs).await;
}

/// Waits until a row of `client` holds `text`.
async fn wait_text(client: &PtyClient, text: &str) {
    client
        .wait_rows(text, |rows| rows.iter().any(|row| row.contains(text)))
        .await;
}

/// Types `text` into the editor of `client`, and waits until it shows. So the client read each
/// byte that came before it.
async fn type_in(client: &mut PtyClient, text: &str) {
    client.send(text.as_bytes());
    wait_text(client, text).await;
}

/// The number of the line `text` that the game of `world` gives now.
async fn game_says(session: &mut Session, world: &str, text: &str) -> u64 {
    let client = session.server.client();
    client.send_text(world, text).await.unwrap();
    let line = format!("You say, \"{text}\"");
    session.line(world, &line).await.seq
}

/// The read position of the person in `stream` of `alpha/aria`, or 0 with none.
async fn position(client: &PortalClient, stream: &str) -> u64 {
    let mut answers = Box::pin(client.presence());
    let answer = wait_until(BOUND, "the presence", answers.next()).await;
    let positions = answer.expect("a first answer").positions;
    positions
        .iter()
        .find(|position| position.world == "alpha/aria" && position.stream == stream)
        .map_or(0, |position| position.seq)
}

/// Waits until the person saw the event `seq` of `stream` of `alpha/aria`.
async fn wait_position(client: &PortalClient, stream: &str, seq: u64) {
    wait_until(BOUND, format_args!("position {seq} of {stream}"), async {
        while position(client, stream).await < seq {
            tokio::task::yield_now().await;
        }
    })
    .await;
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
    assert!(position(&server, "main").await < seq);
    desk.send(ALT_LEFT);
    wait_current(&server, "desk", "alpha/aria").await;
    assert!(position(&server, "main").await < seq);
    desk.send(FOCUS_IN);
    wait_tabs(&laptop, "alpha/aria [beta/bryn]").await;
}

#[tokio::test]
async fn a_terminal_that_reports_nothing() {
    let (mut session, _desk, laptop) = two_screens(&ConfigDir::empty()).await;
    let seq = game_says(&mut session, "alpha/aria", "hello").await;
    wait_position(&session.server.client(), "main", seq).await;
    // The laptop has the line of alpha/aria when it shows the next one.
    game_says(&mut session, "beta/bryn", "next").await;
    wait_text(&laptop, "You say, \"next\"").await;
    wait_tabs(&laptop, "alpha/aria [beta/bryn]").await;
}

/// A configuration that sends each line `You say, "[...` to the stream `chat`, with the layout
/// `lines` on the device `desk`.
fn with_chat(lines: &[&str]) -> ConfigDir {
    let chat = rule("chan", "pattern = '^You say, \"\\['\nstream = \"chat\"");
    ConfigDir::empty()
        .file("global.toml", &chat)
        .file("clients/layouts/two.toml", &layout_file(lines))
        .file("clients/devices/desk.toml", "layout = \"two\"\n")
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
    let seq = game_says(&mut session, "alpha/aria", "hello").await;
    // The pane of chat shows this line, so the client has the line of main too.
    let chat = game_says(&mut session, "alpha/aria", "[ooc] hi").await;
    let server = session.server.client();
    wait_position(&server, "chat", chat).await;
    assert!(position(&server, "main").await < seq);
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
    let seq = game_says(&mut session, "alpha/aria", "hello").await;
    let server = session.server.client();
    wait_position(&server, "main", seq).await;
    assert!(position(&server, "chat").await < chat);
    wait_tabs(&laptop, "alpha/aria* [beta/bryn]").await;
    // The draft goes first, because the editor takes the command.
    desk.send(b"\x15/pane-next\r");
    wait_text(&desk, "[ooc] hi").await;
    wait_tabs(&laptop, "alpha/aria [beta/bryn]").await;
}
