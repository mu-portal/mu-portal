//! The notifications of the line rules on the built binary.

use mu_fake_server::{Script, ScriptedGame};
use mu_proto::{Event, Way};

use support::pairing::{config_in, desk};
use support::presence::game_says;
use support::process::{Relay, ServerBuilder, Session, TWO_WORLDS, read_to};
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
    let server = with_global(&me("notify = 'bell'")).start().await;
    let relay = Relay::before(&server);
    let socket = relay.socket().to_owned();
    let mut session = Session::through(server, &socket);
    session.welcome(ARIA).await;
    relay.hold();
    assert!(relay.cut() >= 1, "no connection to cut");
    let client = session.server.client();
    client.send_text(ARIA, "Hi Aria").await.unwrap();
    later_read(&session).await;
    relay.release();
    assert_eq!(session.line(ARIA, HI).await.ways, [] as [Way; 0]);
}
