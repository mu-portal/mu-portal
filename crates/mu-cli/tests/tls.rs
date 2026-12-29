//! The scenarios of the world-tls capability that run on the built binary, with a scripted fake
//! game over TLS. The server trusts the roots of the system, which trust no test certificate, so
//! a world connects to a test game only with the pin of its certificate.

use std::time::Duration;

use mu_core::tls::Fingerprint;
use mu_fake_server::certificates::{GameTls, Signed, params, self_signed, valid_between};
use mu_fake_server::{Listening, Script, ScriptedGame};
use mu_proto::{EventKind, WorldState};
use rustls::crypto::aws_lc_rs::kx_group;
use rustls::{NamedGroup, version};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpListener;

use support::ConfigDir;
use support::process::{ServerBuilder, Session, named};

mod support;

use support::SendText as _;

/// Serves `script` over TLS with `tls`.
async fn serve(tls: GameTls, script: Script) -> (ScriptedGame, Listening) {
    let game = ScriptedGame::new(script);
    let listening = game.listen_tls(tls.config()).await.unwrap();
    (game, listening)
}

/// A self-signed certificate for `127.0.0.1`.
fn for_localhost() -> Signed {
    self_signed(params(&["127.0.0.1"], None))
}

/// The pin of `signed`.
fn pin_of(signed: &Signed) -> String {
    Fingerprint::of(&signed.der).to_string()
}

/// A configuration directory with the world `alpha/aria` on `host` and `port` with TLS on, the
/// pin `pin` in the game file, and `character` as its character file.
fn tls_world(host: &str, port: u16, pin: Option<&str>, character: &str) -> ConfigDir {
    let pin = pin.map_or_default(|pin| format!("pin = \"{pin}\"\n"));
    let game = format!(
        "extends = \"tinymux\"\nhost = \"{host}\"\nport = {port}\n\n[tls]\nenabled = true\n{pin}"
    );
    ConfigDir::empty()
        .file("games/alpha.toml", &game)
        .file("characters/alpha/aria.toml", character)
}

/// A server on `conf`.
fn server(conf: &ConfigDir) -> ServerBuilder {
    ServerBuilder::new().arg("--config").arg(conf.path())
}

/// Connects `world` and reads to its connect event.
async fn connected(session: &mut Session, world: &str) -> mu_proto::Event {
    session
        .client
        .connect(&named(&session.client, world).await)
        .await
        .unwrap();
    session
        .kind(world, EventKind::EVENT_KIND_CONNECTED, 0)
        .await
}

/// Connects `alpha/aria` and reads to its disconnect event.
async fn refused(session: &mut Session) -> String {
    session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await
        .text
}

/// Checks that `ListWorlds` gives `alpha/aria` in `state`.
async fn assert_state(session: &Session, state: WorldState) {
    let worlds = session.client.list_worlds().await.unwrap();
    let aria = worlds
        .into_iter()
        .find(|entry| entry.name == "alpha/aria")
        .unwrap();
    assert!(aria.state == state, "{:?}", aria.state);
}

#[tokio::test]
async fn tls_world_connects() {
    let script = Script::new()
        .wait_for("hello\r\n")
        .send("You say, \"hello\"\r\n");
    let signed = for_localhost();
    let (_game, listening) = serve(GameTls::new(&signed), script).await;
    let conf = tls_world(
        "127.0.0.1",
        listening.addr().port(),
        Some(&pin_of(&signed)),
        "",
    );
    let mut session = Session::start(server(&conf)).await;
    connected(&mut session, "alpha/aria").await;
    session
        .client
        .send_text("alpha/aria", "hello")
        .await
        .unwrap();
    session.line("alpha/aria", "You say, \"hello\"").await;
}

#[tokio::test]
async fn a_game_that_drops_the_connection() {
    let script = Script::new().send("hello\r\n").drop_connection();
    let signed = for_localhost();
    let (_game, listening) = serve(GameTls::new(&signed), script).await;
    let conf = tls_world(
        "127.0.0.1",
        listening.addr().port(),
        Some(&pin_of(&signed)),
        "[reconnect]\nmode = \"off\"\n",
    );
    let mut session = Session::start(server(&conf)).await;
    connected(&mut session, "alpha/aria").await;
    session.line("alpha/aria", "hello").await;
    let end = session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    assert_eq!(end.text, "the game closed the connection");
}

/// Listens on `127.0.0.1` and gives each connection to `serve`.
async fn raw_game<F, R>(serve: F) -> u16
where
    F: Fn(tokio::net::TcpStream) -> R + Send + 'static,
    R: Future<Output = ()> + Send + 'static,
{
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            tokio::spawn(serve(stream));
        }
    });
    port
}

/// A world on `port` with a reconnect that waits 30 seconds, and the disconnect text of its
/// first connect.
async fn failed_connect(port: u16) -> (Session, String) {
    let conf = tls_world(
        "127.0.0.1",
        port,
        None,
        "[reconnect]\nmode = \"backoff\"\ninitial = 30\n",
    );
    let mut session = Session::start(server(&conf)).await;
    let text = refused(&mut session).await;
    (session, text)
}

#[tokio::test]
async fn handshake_that_does_not_end() {
    let port = raw_game(|stream| async move {
        let _held = stream;
        std::future::pending::<()>().await;
    })
    .await;
    let (session, text) = failed_connect(port).await;
    // The connect timeout of the engine ends the handshake, so the text names its bound.
    assert_eq!(text, "the connect failed: it timed out after 10 seconds");
    assert_state(&session, WorldState::WORLD_STATE_RECONNECTING).await;
}

/// A fatal TLS alert `protocol_version` in a record of TLS 1.1.
const PROTOCOL_VERSION_ALERT: [u8; 7] = [0x15, 0x03, 0x02, 0x00, 0x02, 0x02, 0x46];

#[tokio::test]
async fn game_with_only_tls_1_1() {
    let port = raw_game(|mut stream| async move {
        let mut hello = [0; 5];
        if stream.read_exact(&mut hello).await.is_ok() {
            let _ = stream.write_all(&PROTOCOL_VERSION_ALERT).await;
        }
    })
    .await;
    let (session, text) = failed_connect(port).await;
    assert!(text.starts_with("the connect failed:"), "{text}");
    assert_state(&session, WorldState::WORLD_STATE_RECONNECTING).await;
}

/// Connects `alpha/aria` on `host`, with the pin of `signed`, to a game that shows `signed`
/// with `tls`, and gives what the game read in its handshakes.
async fn handshakes(host: &str, signed: &Signed, tls: GameTls) -> Vec<mu_fake_server::Handshake> {
    let (game, listening) = serve(tls, Script::new()).await;
    let conf = tls_world(host, listening.addr().port(), Some(&pin_of(signed)), "");
    let mut session = Session::start(server(&conf)).await;
    connected(&mut session, "alpha/aria").await;
    game.wait_for_handshakes(1).await;
    game.handshakes()
}

#[tokio::test]
async fn dns_name_is_sent() {
    let signed = self_signed(params(&["localhost"], None));
    let names: Vec<_> = handshakes("localhost", &signed, GameTls::new(&signed))
        .await
        .into_iter()
        .map(|handshake| handshake.server_name)
        .collect();
    assert_eq!(names, [Some("localhost".to_owned())]);
}

#[tokio::test]
async fn ip_address_sends_no_name() {
    let signed = for_localhost();
    let names: Vec<_> = handshakes("127.0.0.1", &signed, GameTls::new(&signed))
        .await
        .into_iter()
        .map(|handshake| handshake.server_name)
        .collect();
    assert_eq!(names, [None]);
}

#[tokio::test]
async fn prefers_x25519mlkem768() {
    let signed = for_localhost();
    let tls = GameTls::new(&signed)
        .versions(&[&version::TLS13])
        .groups(vec![kx_group::X25519MLKEM768, kx_group::X25519]);
    let groups: Vec<_> = handshakes("127.0.0.1", &signed, tls)
        .await
        .into_iter()
        .map(|handshake| handshake.group)
        .collect();
    assert_eq!(groups, [Some(NamedGroup::X25519MLKEM768)]);
}

#[tokio::test]
async fn falls_back_to_x25519() {
    let signed = for_localhost();
    let tls = GameTls::new(&signed)
        .versions(&[&version::TLS13])
        .groups(vec![kx_group::X25519]);
    let groups: Vec<_> = handshakes("127.0.0.1", &signed, tls)
        .await
        .into_iter()
        .map(|handshake| handshake.group)
        .collect();
    assert_eq!(groups, [Some(NamedGroup::X25519)]);
}

/// Connects `alpha/aria` on `host`, with `pin`, to a game that shows `signed`, and gives the
/// disconnect text.
async fn refused_on(host: &str, signed: &Signed, pin: Option<&str>) -> String {
    let (_game, listening) = serve(GameTls::new(signed), Script::new()).await;
    let conf = tls_world(host, listening.addr().port(), pin, "");
    let mut session = Session::start(server(&conf)).await;
    let text = refused(&mut session).await;
    assert!(text.starts_with("the connect failed:"), "{text}");
    text
}

/// The text of a refusal of `signed` for a world on `127.0.0.1` with no pin, and its port.
async fn refused_with_no_pin(signed: &Signed) -> (String, u16) {
    let (_game, listening) = serve(GameTls::new(signed), Script::new()).await;
    let port = listening.addr().port();
    let conf = tls_world("127.0.0.1", port, None, "");
    let mut session = Session::start(server(&conf)).await;
    let text = refused(&mut session).await;
    assert_state(&session, WorldState::WORLD_STATE_DISCONNECTED).await;
    (text, port)
}

#[tokio::test]
async fn self_signed_with_no_pin_shows_the_line() {
    let signed = for_localhost();
    let (text, port) = refused_with_no_pin(&signed).await;
    let line = format!("pin = \"{}\"", pin_of(&signed));
    assert!(
        text.starts_with(&format!("the connect failed: 127.0.0.1:{port}:")) && text.contains(&line),
        "{text}"
    );
}

/// The output of `openssl x509 -fingerprint -sha256` for a fixture certificate.
const OPENSSL: &str = include_str!("../../mu-core/tests/fixtures/tls/game.fingerprint");

#[tokio::test]
async fn the_line_has_the_form_of_openssl() {
    let signed = for_localhost();
    let (text, _) = refused_with_no_pin(&signed).await;
    let (_, rest) = text.split_once("pin = \"").unwrap();
    let (pin, _) = rest.split_once('"').unwrap();
    let (_, openssl) = OPENSSL.trim().split_once('=').unwrap();
    // Each `:` of openssl is a `:` of the pin, and each digit of openssl is an upper-case hex digit.
    let form = |text: &str| -> String {
        text.chars()
            .map(|c| match c {
                ':' => ':',
                '0'..='9' | 'A'..='F' => 'X',
                _ => '?',
            })
            .collect()
    };
    assert_eq!((form(pin), pin), (form(openssl), pin_of(&signed).as_str()));
}

#[tokio::test]
async fn expired_self_signed_with_a_pin() {
    let mut params = params(&["127.0.0.1"], None);
    valid_between(&mut params, -30, -1);
    let signed = self_signed(params);
    let (_game, listening) = serve(GameTls::new(&signed), Script::new()).await;
    let conf = tls_world(
        "127.0.0.1",
        listening.addr().port(),
        Some(&pin_of(&signed)),
        "",
    );
    let mut session = Session::start(server(&conf)).await;
    connected(&mut session, "alpha/aria").await;
}

#[tokio::test]
async fn pin_in_lower_case() {
    let signed = for_localhost();
    let (_game, listening) = serve(GameTls::new(&signed), Script::new()).await;
    let character = format!(
        "[tls]\npin = \"{}\"\n",
        pin_of(&signed).to_ascii_lowercase()
    );
    let conf = tls_world("127.0.0.1", listening.addr().port(), None, &character);
    let mut session = Session::start(server(&conf)).await;
    connected(&mut session, "alpha/aria").await;
}

#[tokio::test]
async fn pin_in_the_game_file() {
    let signed = for_localhost();
    let (_game, listening) = serve(GameTls::new(&signed), Script::new()).await;
    let conf = tls_world(
        "127.0.0.1",
        listening.addr().port(),
        Some(&pin_of(&signed)),
        "",
    )
    .file("characters/alpha/ash.toml", "");
    let mut session = Session::start(server(&conf)).await;
    connected(&mut session, "alpha/aria").await;
    connected(&mut session, "alpha/ash").await;
}

#[tokio::test]
async fn changed_certificate_is_refused() {
    let (old, new) = (for_localhost(), for_localhost());
    let text = refused_on("127.0.0.1", &new, Some(&pin_of(&old))).await;
    assert!(
        text.contains(&pin_of(&old)) && text.contains(&pin_of(&new)),
        "{text}"
    );
}

#[tokio::test]
async fn certificate_for_another_name() {
    let signed = self_signed(params(&["other.example.org"], None));
    let text = refused_on("127.0.0.1", &signed, Some(&pin_of(&signed))).await;
    assert!(text.contains("other.example.org"), "{text}");
}

#[tokio::test]
async fn another_name_with_no_pin_shows_no_line() {
    let signed = self_signed(params(&["other.example.org"], None));
    let text = refused_on("127.0.0.1", &signed, None).await;
    assert!(
        text.contains("other.example.org") && !text.contains("pin = "),
        "{text}"
    );
}

#[tokio::test]
async fn common_name_hidden_by_san() {
    let signed = self_signed(params(&["other.example.org"], Some("localhost")));
    refused_on("localhost", &signed, Some(&pin_of(&signed))).await;
}

#[tokio::test]
async fn common_name_for_another_host() {
    let signed = self_signed(params(&[], Some("other.example.org")));
    refused_on("localhost", &signed, Some(&pin_of(&signed))).await;
}

#[tokio::test]
async fn common_name_with_a_final_dot() {
    let signed = self_signed(params(&[], Some("localhost.")));
    let (_game, listening) = serve(GameTls::new(&signed), Script::new()).await;
    let conf = tls_world(
        "localhost",
        listening.addr().port(),
        Some(&pin_of(&signed)),
        "",
    );
    let mut session = Session::start(server(&conf)).await;
    connected(&mut session, "alpha/aria").await;
}

#[tokio::test]
async fn unreadable_common_name_is_named() {
    let mut params = params(&[], None);
    let name = rcgen::string::BmpString::try_from("localhost").unwrap();
    params
        .distinguished_name
        .push(rcgen::DnType::CommonName, rcgen::DnValue::BmpString(name));
    let signed = self_signed(params);
    let text = refused_on("localhost", &signed, Some(&pin_of(&signed))).await;
    assert!(
        text.contains("a common name that the server cannot read"),
        "{text}"
    );
}

#[tokio::test]
async fn common_name_only() {
    for common_name in ["localhost", "LOCALHOST"] {
        let signed = self_signed(params(&[], Some(common_name)));
        let (_game, listening) = serve(GameTls::new(&signed), Script::new()).await;
        let conf = tls_world(
            "localhost",
            listening.addr().port(),
            Some(&pin_of(&signed)),
            "",
        );
        let mut session = Session::start(server(&conf)).await;
        connected(&mut session, "alpha/aria").await;
    }
}

#[tokio::test]
async fn refused_certificate_does_not_reconnect() {
    let signed = self_signed(params(&["other.example.org"], None));
    let (game, listening) = serve(GameTls::new(&signed), Script::new()).await;
    let conf = tls_world(
        "127.0.0.1",
        listening.addr().port(),
        Some(&pin_of(&signed)),
        "[reconnect]\nmode = \"backoff\"\ninitial = 1\n",
    );
    let mut session = Session::start(server(&conf)).await;
    refused(&mut session).await;
    let first = session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    assert_state(&session, WorldState::WORLD_STATE_DISCONNECTED).await;
    let again = session.kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, first.seq);
    // `reconnect.initial` plus one second.
    let found = tokio::time::timeout(Duration::from_secs(2), again).await;
    assert!(found.is_err(), "{:?}", found.ok());
    assert_eq!(game.accepted(), 1);
}

#[tokio::test]
async fn bad_host_does_not_reconnect() {
    let conf = tls_world(
        "bad host",
        4201,
        None,
        "[reconnect]\nmode = \"backoff\"\ninitial = 1\n",
    );
    let mut session = Session::start(server(&conf)).await;
    session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    let first = session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    assert!(
        first.text.starts_with("the connect failed: bad host:")
            && first.text.contains("not a valid server name"),
        "{}",
        first.text
    );
    assert_state(&session, WorldState::WORLD_STATE_DISCONNECTED).await;
    let again = session.kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, first.seq);
    // `reconnect.initial` plus one second.
    let found = tokio::time::timeout(Duration::from_secs(2), again).await;
    assert!(found.is_err(), "{:?}", found.ok());
}
