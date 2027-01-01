//! The scenarios of the presence on the built binary: several screens of one person.

use std::fs;
use std::sync::Arc;

use mu_client::PortalClient;
use rustix::process::Signal;

use support::pairing::{Device, client_on, config_in, desk, paired_with};
use support::presence::{
    game_says, left, position, wait_free, wait_position, wait_tabs, wait_text,
};
use support::process::{
    BOUND, PtyClient, ServerBuilder, Session, TWO_WORLDS, greeting, private_tempdir, wait_until,
};
use support::{BARE, HOST_FILE, host_device, layout_file, rule};

mod support;

const ALT_RIGHT: &[u8] = b"\x1b[1;3C";
const ALT_LEFT: &[u8] = b"\x1b[1;3D";
const PAGE_UP: &[u8] = b"\x1b[5~";
const PAGE_DOWN: &[u8] = b"\x1b[6~";
const FOCUS_IN: &[u8] = b"\x1b[I";
const FOCUS_OUT: &[u8] = b"\x1b[O";

/// A client on the host of `session`, after the greeting of `alpha/aria`.
async fn host_screen(session: &Session) -> PtyClient {
    let server = &session.server;
    let client = PtyClient::start(server.socket(), server.dir().path());
    wait_text(&client, &greeting("alpha/aria")).await;
    client
}

/// The server of `builder` with two worlds, after the greeting of each world.
async fn with_worlds(builder: ServerBuilder) -> Session {
    let mut session = Session::start(builder.fake_worlds(TWO_WORLDS)).await;
    for world in TWO_WORLDS {
        session.welcome(world).await;
    }
    session
}

/// The server of `builder`, whose host is `desk`, and the paired device `laptop`.
async fn two_devices(builder: ServerBuilder) -> (Session, Device) {
    let session = with_worlds(builder).await;
    let device = Device::new();
    paired_with(&session.server, &device, "laptop", &[]).await;
    (session, device)
}

/// The server of `builder`, whose host is `desk`, with the screen of the host on `alpha/aria` and
/// the screen of the paired device `laptop` on `beta/bryn`. `laptop` shows no mark, and a person
/// used both. If the server has the layout `away`, `laptop` uses it. The last value holds the data
/// directory of `laptop`.
async fn two_screens(builder: ServerBuilder) -> (Session, PtyClient, PtyClient, Device) {
    let away = config_in(builder.dir())
        .path()
        .join("clients/layouts/away.toml");
    let (session, device) = two_devices(builder).await;
    if away.exists() {
        support::succeeded(&device.mu(&["layout", "use", "away"]).await);
    }
    let mut desk = host_screen(&session).await;
    let mut laptop = client_on(&device).await;
    laptop.send(ALT_RIGHT);
    wait_tabs(&laptop, "alpha/aria [beta/bryn]").await;
    // A client reads a key after it told its core which panes the last frame drew.
    for client in [&mut desk, &mut laptop] {
        type_in(client, "draft").await;
    }
    (session, desk, laptop, device)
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
    let (session, device) = two_devices(desk()).await;
    let desk = host_screen(&session).await;
    let mut laptop = client_on(&device).await;
    for client in [&desk, &laptop] {
        wait_tabs(client, "[alpha/aria] beta/bryn*").await;
    }
    laptop.send(ALT_RIGHT);
    wait_tabs(&desk, "[alpha/aria] beta/bryn").await;
}

#[tokio::test]
async fn a_client_that_starts_again() {
    let mut session = with_worlds(ServerBuilder::new().host_device("desk")).await;
    let mut client = host_screen(&session).await;
    wait_tabs(&client, "[alpha/aria] beta/bryn*").await;
    client.send(ALT_RIGHT);
    wait_tabs(&client, "alpha/aria [beta/bryn]").await;
    let server = session.server.client();
    wait_current(&server, "desk", "beta/bryn").await;
    client.send(ALT_LEFT);
    wait_tabs(&client, "[alpha/aria] beta/bryn").await;
    // The position of beta/bryn is on the server with this report at the latest.
    wait_current(&server, "desk", "alpha/aria").await;
    client.quit().await;
    wait_free(&server, "default").await;
    // The journal gives this line after each line of beta/bryn.
    game_says(&mut session, "alpha/aria", "the end").await;
    let client = host_screen(&session).await;
    wait_text(&client, "the end").await;
    wait_tabs(&client, "[alpha/aria] beta/bryn").await;
}

#[tokio::test]
async fn a_window_with_no_focus_leaves_the_mark() {
    let (mut session, mut desk, laptop, _device) = two_screens(desk()).await;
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
    let (mut session, _desk, laptop, _device) = two_screens(desk()).await;
    let seq = game_says(&mut session, "alpha/aria", "hello").await;
    wait_position(&session.server.client(), "alpha/aria", "main", seq).await;
    // The laptop has the line of alpha/aria when it shows the next one.
    game_says(&mut session, "beta/bryn", "next").await;
    wait_text(&laptop, "You say, \"next\"").await;
    wait_tabs(&laptop, "alpha/aria [beta/bryn]").await;
}

/// The layout of the device `laptop` for a server of [`with_chat`]: the world tabs on the top row,
/// and an output of `chat`. A client marks a world only for a line that an output of its own layout
/// shows.
const LAPTOP: &[&str] = &[
    "output",
    "tabs above main",
    "output as chat below main, 30%",
    "editor below chat",
    "[outputs.chat]",
    r#"show = ["chat"]"#,
];

/// A server with the host `desk` that sends each line `You say, "[...` to the stream `chat`, with
/// the layout `lines` on the host, and with the layout [`LAPTOP`] as `away`.
fn with_chat(lines: &[&str]) -> ServerBuilder {
    let chat = rule("chan", "pattern = '^You say, \"\\['\nstream = \"chat\"");
    let builder = desk();
    config_in(builder.dir())
        .file("global.toml", &chat)
        .file("clients/layouts/two.toml", &layout_file(lines))
        .file(HOST_FILE, "layout = \"two\"\n")
        .file("clients/layouts/away.toml", &layout_file(LAPTOP));
    builder
}

#[tokio::test]
async fn a_scrolled_pane_leaves_the_mark() {
    let builder = with_chat(&[
        BARE[0],
        BARE[1],
        "output as chat right of main, 50%",
        "[outputs.chat]",
        r#"show = ["chat"]"#,
    ]);
    let (mut session, mut desk, laptop, _device) = two_screens(builder).await;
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
    let builder = with_chat(&[
        BARE[0],
        "output as chat with main",
        BARE[1],
        "[outputs.chat]",
        r#"show = ["chat"]"#,
    ]);
    let (mut session, mut desk, laptop, _device) = two_screens(builder).await;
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

/// Starts the server of `builder`, lets a client of the host report and leave, and stops the server.
async fn run_with_a_report(builder: ServerBuilder) {
    let mut server = builder.start().await;
    left(&server.client()).await;
    server.signal(Signal::TERM);
    server.wait_exit().await;
}

#[tokio::test]
async fn a_record_outlives_a_restart_of_the_program() {
    let dir = Arc::new(private_tempdir());
    let journal = dir.path().join("j.db");
    host_device(&journal, "desk");
    let builder = || {
        let builder = ServerBuilder::new().in_dir(&dir);
        builder
            .env("MU_JOURNAL_KIND", None::<&str>)
            .journal_file(&journal)
    };
    run_with_a_report(builder()).await;
    assert!(dir.path().join("j.db.presence").is_file());
    let server = builder().start().await;
    let devices = server.client().list_devices().await.unwrap();
    let uses: Vec<_> = devices
        .iter()
        .map(|device| (&*device.name, device.last_used_ms.is_some()))
        .collect();
    assert_eq!(uses, [("desk", true)]);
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
