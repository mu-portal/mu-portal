//! The notifications of the line rules on the built binary.

use std::path::Path;

use mu_fake_server::{Script, ScriptedGame};
use mu_proto::{Event, Way};

use support::pairing::{config_in, desk};
use support::presence::game_says;
use support::process::{Answers, PtyClient, Relay, ServerBuilder, Session, TWO_WORLDS, read_to};
use support::{ConfigDir, SendText as _, reload, rule, succeeded};

mod support;

const ARIA: &str = "alpha/aria";

/// The line of the game after the player says `Hi Aria`.
const HI: &str = "You say, \"Hi Aria\"";

/// The global rule `me`, which matches [`HI`], with the other fields `fields`.
fn me(fields: &str) -> String {
    rule("me", &format!("pattern = 'Hi Aria'\n{fields}"))
}

/// A server with `global` as `global.toml`.
fn with_global(global: &str) -> ServerBuilder {
    let builder = desk().fake_worlds(TWO_WORLDS);
    config_in(builder.dir()).file("global.toml", global);
    builder
}

/// The start of each OSC 99, and of each OSC 9.
const OSC_99: &[u8] = b"\x1b]99;";
const OSC_9: &[u8] = b"\x1b]9;";

/// The places of `needle` in `bytes`.
fn places(bytes: &[u8], needle: &[u8]) -> Vec<usize> {
    let windows = bytes.windows(needle.len()).enumerate();
    windows
        .filter_map(|(at, window)| (window == needle).then_some(at))
        .collect()
}

/// A client on `socket` that shows `alpha/aria`, and whose window has no focus. Its editor holds
/// only the `x` that this function types, so it read the loss of the focus, and no answer of the
/// terminal is in the editor.
async fn away(session: &Session, socket: &Path, answers: Answers) -> PtyClient {
    let mut client = PtyClient::start_with(socket, session.server.dir().path(), answers);
    client.wait_greeting().await;
    client.send(b"\x1b[Ox");
    client
        .wait_rows("only x in the editor", |rows| {
            rows.iter().any(|row| row.trim() == "x")
        })
        .await;
    client
}

/// The output of a client in a terminal with `answers`, up to the end of the notification of
/// [`HI`] in the way `desktop`, which is `sequence`.
async fn output_to(answers: Answers, sequence: &[u8]) -> Vec<u8> {
    let mut session = Session::start(with_global(&me("notify = 'desktop'"))).await;
    session.welcome(ARIA).await;
    let client = away(&session, session.server.socket(), answers).await;
    game_says(&mut session, ARIA, "Hi Aria").await;
    client.wait_output("the notification", sequence).await;
    client.output()
}

#[tokio::test]
async fn a_terminal_with_osc_99() {
    let title = b"\x1b]99;i=mu1:d=0:e=1:p=title;YWxwaGEvYXJpYQ==\x1b\\";
    let body = b"\x1b]99;i=mu1:d=1:e=1:p=body;WW91IHNheSwgIkhpIEFyaWEi\x1b\\";
    let output = output_to(Answers::Osc99, &[title.as_slice(), body].concat()).await;
    assert_eq!(places(&output, OSC_9), [] as [usize; 0]);
}

#[tokio::test]
async fn a_terminal_with_no_osc_99() {
    let sequence = b"\x1b]9;alpha/aria: You say, \"Hi Aria\"\x1b\\";
    let output = output_to(Answers::Default, sequence).await;
    let query = places(&output, b"\x1b]99;i=mu:p=?;\x1b\\");
    assert_eq!(places(&output, OSC_99), query);
    assert_eq!(query.len(), 1);
}

/// The event of [`HI`] on a new stream of `session` from the first event.
async fn later_read(session: &Session) -> Event {
    let mut stream = session.server.client().subscribe(1).await.unwrap();
    let events = read_to(&mut stream, HI).await;
    events.last().expect("the line").clone()
}

#[tokio::test]
async fn a_new_line_and_a_later_read() {
    let builder = with_global(&me("notify = ['bell', 'desktop']"));
    let mut session = Session::start(builder).await;
    session.welcome(ARIA).await;
    game_says(&mut session, ARIA, "Hi Aria").await;
    let live = session.line(ARIA, HI).await;
    assert_eq!(live.ways, [Way::WAY_BELL, Way::WAY_DESKTOP]);
    assert_eq!(later_read(&session).await.ways, [] as [Way; 0]);
}

#[tokio::test]
async fn a_rule_that_comes_after_the_line() {
    let game = ScriptedGame::new(Script::new().send(format!("{HI}\r\n")).silent());
    let listening = game.listen().await.unwrap();
    // A reload gives no new rules to a fake world.
    let config = ConfigDir::tcp_world(listening.addr().port(), "autoconnect = true\n");
    let builder = ServerBuilder::new().arg("--config").arg(config.path());
    let mut session = Session::start(builder).await;
    session.line(ARIA, HI).await;
    let _config = config.file("global.toml", &me("notify = 'bell'\nstream = 'me'"));
    succeeded(&reload(session.server.socket()).await);
    let again = session
        .until("the line in the stream me", |event| {
            event.text == HI && event.streams == ["me"]
        })
        .await;
    assert_eq!(again.ways, [] as [Way; 0]);
}

#[tokio::test]
async fn a_line_during_a_lost_connection() {
    let server = with_global(&me("notify = ['bell', 'desktop']"))
        .start()
        .await;
    let relay = Relay::before(&server);
    let socket = relay.socket().to_owned();
    let mut session = Session::through(server, &socket);
    session.welcome(ARIA).await;
    let screen = away(&session, &socket, Answers::Default).await;
    relay.hold();
    assert!(relay.cut() >= 2, "the two connections to cut");
    let client = session.server.client();
    client.send_text(ARIA, "Hi Aria").await.unwrap();
    later_read(&session).await;
    relay.release();
    assert_eq!(session.line(ARIA, HI).await.ways, [] as [Way; 0]);
    screen
        .wait_rows("the line of the lost connection", |rows| {
            rows.iter().any(|row| row.trim() == HI)
        })
        .await;
    game_says(&mut session, ARIA, "Hi Aria again").await;
    let sequence = b"\x07\x1b]9;alpha/aria: You say, \"Hi Aria again\"\x1b\\";
    screen
        .wait_output("the notification of the second line", sequence)
        .await;
    assert_eq!(places(&screen.output(), b"\x07").len(), 1);
}
