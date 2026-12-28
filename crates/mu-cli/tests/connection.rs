//! The scenarios of the world-connection capability that run on the built binary, with a
//! scripted fake game over TCP.

use mu_core::telnet::{DO, IAC, SB, SE, WILL, opt};
use mu_fake_server::{Listening, Script, ScriptedGame};
use mu_proto::{EventKind, WorldState};

use support::ConfigDir;
use support::process::{BOUND, PW, ServerBuilder, Session, named};

mod support;

use support::SendText as _;

/// Serves `script` over TCP.
async fn serve(script: Script) -> (ScriptedGame, Listening) {
    let game = ScriptedGame::new(script);
    let listening = game.listen().await.unwrap();
    (game, listening)
}

/// Starts a server with the configuration `conf`, the fake world `beta/bryn`, and the
/// environment `env`. Waits for the greeting of `beta/bryn`.
async fn start(conf: &ConfigDir, env: &[(&str, Option<&str>)]) -> Session {
    let mut builder = ServerBuilder::new()
        .fake_world("beta/bryn", "PW", PW)
        .arg("--config")
        .arg(conf.path());
    for (name, value) in env {
        builder = builder.env(*name, *value);
    }
    let mut session = Session::start(builder).await;
    session.welcome("beta/bryn").await;
    session
}

/// Sends `mark` to `beta/bryn` and checks that its input event comes right after the last event
/// seen, so the server recorded no event in between.
async fn no_event_since_start(session: &mut Session) {
    let last = session.seen().last().map_or(0, |event| event.seq);
    let seq = session
        .client
        .send_text("beta/bryn", "mark")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(seq, last + 1, "an event came after {last}");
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

/// Waits until the game read `bytes` on its first connection.
async fn game_got(game: &ScriptedGame, bytes: &[u8]) {
    let got = game.wait_reads(|reads| {
        reads.first().is_some_and(|reads| {
            let all: Vec<u8> = reads.iter().flat_map(|(_, read)| read.clone()).collect();
            all.windows(bytes.len()).any(|window| window == bytes)
        })
    });
    tokio::time::timeout(BOUND, got)
        .await
        .unwrap_or_else(|_| panic!("the game got no {bytes:?}: {:?}", game.written()));
}

#[tokio::test]
async fn world_reaches_its_game() {
    let (_game, listening) = serve(Script::new()).await;
    let conf = ConfigDir::tcp_world(listening.addr().port(), "");
    let mut session = start(&conf, &[]).await;
    session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
    assert_state(&session, WorldState::WORLD_STATE_CONNECTED).await;
}

#[tokio::test]
async fn nothing_listens_on_the_port() {
    let (_game, listening) = serve(Script::new()).await;
    let port = listening.addr().port();
    listening.stop().await;
    let conf = ConfigDir::tcp_world(port, "[reconnect]\nmode = \"off\"\n");
    let mut session = start(&conf, &[]).await;
    session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    let down = session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    assert!(
        down.text
            .starts_with(&format!("the connect failed: 127.0.0.1:{port}: ")),
        "{}",
        down.text
    );
    assert_state(&session, WorldState::WORLD_STATE_DISCONNECTED).await;
}

#[tokio::test]
async fn latin1_game() {
    let cafe = b"caf\xe9\r\n";
    let (game, listening) = serve(Script::new().send(cafe)).await;
    let conf = ConfigDir::tcp_world(listening.addr().port(), "charset = \"iso-8859-1\"\n");
    let mut session = start(&conf, &[]).await;
    session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    session.line("alpha/aria", "café").await;
    session
        .client
        .send_text("alpha/aria", "café")
        .await
        .unwrap();
    game_got(&game, cafe).await;
}

#[tokio::test]
async fn window_size_of_the_world() {
    let (game, listening) = serve(Script::new().send([IAC, DO, opt::NAWS])).await;
    let conf = ConfigDir::tcp_world(listening.addr().port(), "columns = 100\nrows = 30\n");
    let session = start(&conf, &[]).await;
    session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    game_got(&game, &[IAC, WILL, opt::NAWS]).await;
    game_got(&game, &[IAC, SB, opt::NAWS, 0, 100, 0, 30, IAC, SE]).await;
}

/// The character file of `alpha/aria` with the login name `Aria` and the secret `env:ARIA_PW`.
const ARIA_LOGIN: &str = "[login]\nname = \"Aria\"\nsecret = \"env:ARIA_PW\"\n";

#[tokio::test]
async fn missing_secret_variable_at_connect() {
    let (game, listening) = serve(Script::new()).await;
    let conf = ConfigDir::tcp_world(listening.addr().port(), ARIA_LOGIN);
    let mut session = start(&conf, &[("ARIA_PW", None)]).await;
    let error = session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap_err();
    assert_eq!(error.code_name(), "failed_precondition");
    assert!(
        error.message().contains("env:ARIA_PW"),
        "{}",
        error.message()
    );
    no_event_since_start(&mut session).await;
    assert_eq!(game.connects(), 0);
}

/// The fake `op` of the tests of the server, as `dir/op`, with the state `state`.
fn fake_op(dir: &std::path::Path, state: &str) -> std::path::PathBuf {
    let source = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../mu-server/tests/support/fake_op.py"
    );
    let program = dir.join("op");
    std::os::unix::fs::symlink(source, &program).unwrap();
    std::fs::write(dir.join("op-state.json"), state).unwrap();
    program
}

#[tokio::test]
async fn a_missing_1password_field() {
    let (game, listening) = serve(Script::new()).await;
    let bin = tempfile::tempdir().unwrap();
    let op = fake_op(
        bin.path(),
        r#"{"mode": "fail", "stderr": "no field password\n"}"#,
    );
    let server = format!(
        "[secrets.onepassword]\nservice_account_token = \"env:OP_TOKEN\"\nprogram = {:?}\n",
        op.to_str().unwrap()
    );
    let character = "[login]\nname = \"Aria\"\nsecret = \"op://MUSH/aria/password\"\n";
    let conf =
        ConfigDir::tcp_world(listening.addr().port(), character).file("server.toml", &server);
    let mut session = start(&conf, &[("OP_TOKEN", Some("tok"))]).await;
    let error = session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap_err();
    assert_eq!(error.code_name(), "failed_precondition");
    assert!(
        error.message().contains("op://MUSH/aria/password"),
        "{}",
        error.message()
    );
    no_event_since_start(&mut session).await;
    assert_eq!(game.connects(), 0);
    assert!(bin.path().join("op-runs.jsonl").exists(), "the fake op ran");
}

#[tokio::test]
async fn a_read_through_op() {
    let login = format!("connect Aria {PW}\r\n");
    let (_game, listening) = serve(Script::new().wait_for(&login).send("welcome\r\n")).await;
    let bin = tempfile::tempdir().unwrap();
    let op = fake_op(
        bin.path(),
        &format!(
            r#"{{"items": {{"aria": {{"id": "aria", "vault": {{"id": "v1", "name": "MUSH"}},
            "fields": [{{"label": "password", "value": "{PW}"}}]}}}}}}"#
        ),
    );
    let server = format!(
        "[secrets.onepassword]\nservice_account_token = \"env:OP_TOKEN\"\nprogram = {:?}\n",
        op.to_str().unwrap()
    );
    let character = "[login]\nname = \"Aria\"\nsecret = \"op://MUSH/aria/password\"\n";
    let conf =
        ConfigDir::tcp_world(listening.addr().port(), character).file("server.toml", &server);
    let mut session = start(&conf, &[("OP_TOKEN", Some("tok"))]).await;
    session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    // The game sends the line only after it got the login line with the password from op.
    session.line("alpha/aria", "welcome").await;
    let runs = std::fs::read_to_string(bin.path().join("op-runs.jsonl")).unwrap();
    let run: serde_json::Value = serde_json::from_str(runs.lines().next().unwrap()).unwrap();
    assert_eq!(
        run["args"],
        serde_json::json!(["read", "op://MUSH/aria/password"])
    );
    assert_eq!(run["env"]["OP_SERVICE_ACCOUNT_TOKEN"], "tok");
}

#[tokio::test]
async fn a_read_at_the_start_holds_back_no_call() {
    let (_game, listening) = serve(Script::new()).await;
    let bin = tempfile::tempdir().unwrap();
    let op = fake_op(bin.path(), r#"{"mode": "wait"}"#);
    let go = bin.path().join("op.go");
    assert!(
        std::process::Command::new("mkfifo")
            .arg(&go)
            .status()
            .unwrap()
            .success()
    );
    let server = format!(
        "[secrets.onepassword]\nservice_account_token = \"env:OP_TOKEN\"\nprogram = {:?}\n",
        op.to_str().unwrap()
    );
    let character =
        "autoconnect = true\n[login]\nname = \"Aria\"\nsecret = \"op://MUSH/aria/password\"\n";
    let conf =
        ConfigDir::tcp_world(listening.addr().port(), character).file("server.toml", &server);
    // The read of alpha/aria waits on the FIFO, and the fake world and the API still answer.
    let session = start(&conf, &[("OP_TOKEN", Some("tok"))]).await;
    let worlds = session.client.list_worlds().await.unwrap();
    assert_eq!(worlds.len(), 2);
    // The open waits for the fake op, which then ends.
    tokio::task::spawn_blocking(move || std::fs::write(go, ""))
        .await
        .unwrap()
        .unwrap();
}

#[tokio::test]
async fn login_line_hides_the_password() {
    let login = format!("connect Aria {PW}\r\n");
    let (_game, listening) = serve(Script::new().wait_for(&login).send("welcome\r\n")).await;
    let conf = ConfigDir::tcp_world(listening.addr().port(), ARIA_LOGIN);
    let mut session = start(&conf, &[("ARIA_PW", Some(PW))]).await;
    session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    // The game sends the line only after it got the login line with the password.
    session.line("alpha/aria", "welcome").await;
    let leaks: Vec<_> = session
        .seen()
        .iter()
        .filter(|event| event.text.contains(PW))
        .collect();
    assert!(leaks.is_empty(), "{leaks:?}");
}

#[tokio::test]
async fn game_close_reconnects() {
    let (_game, listening) = serve(Script::new().close()).await;
    let conf = ConfigDir::tcp_world(listening.addr().port(), "");
    let mut session = start(&conf, &[]).await;
    session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    let drop = session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    // The world sets its state before it records the drop, and then waits at least 1 second.
    assert_state(&session, WorldState::WORLD_STATE_RECONNECTING).await;
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, drop.seq)
        .await;
}

#[tokio::test]
async fn player_disconnect_does_not_reconnect() {
    let (game, listening) = serve(Script::new()).await;
    let conf = ConfigDir::tcp_world(listening.addr().port(), "");
    let mut session = start(&conf, &[]).await;
    session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
    session
        .client
        .disconnect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    let gone = session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    assert_state(&session, WorldState::WORLD_STATE_DISCONNECTED).await;
    session.no_connect_after("alpha/aria", gone.seq).await;
    assert_eq!(game.connects(), 1);
}

#[tokio::test]
async fn reconnect_off_stays_disconnected() {
    let (_game, listening) = serve(Script::new().close()).await;
    let conf = ConfigDir::tcp_world(listening.addr().port(), "[reconnect]\nmode = \"off\"\n");
    let mut session = start(&conf, &[]).await;
    session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    assert_state(&session, WorldState::WORLD_STATE_DISCONNECTED).await;
}

/// A game that takes the login of `Aria` with [`PW`], and closes the connection after the line
/// `bye`.
fn closes_after_bye() -> Script {
    Script::new()
        .wait_for(format!("connect Aria {PW}\r\n"))
        .send("welcome\r\n")
        .wait_for("bye\r\n")
        .close()
}

#[tokio::test]
async fn an_op_that_fails_at_a_reconnect() {
    let (_game, listening) = serve(closes_after_bye()).await;
    let bin = tempfile::tempdir().unwrap();
    let gives = format!(r#"{{"values": {{"op://MUSH/aria/password": "{PW}"}}}}"#);
    let op = fake_op(bin.path(), &gives);
    // The fake never sees a half-written state.
    let set_state = |state: &str| {
        let new = bin.path().join("op-state.new");
        std::fs::write(&new, state).unwrap();
        std::fs::rename(new, bin.path().join("op-state.json")).unwrap();
    };
    let server = format!(
        "[secrets.onepassword]\nservice_account_token = \"env:OP_TOKEN\"\nprogram = {:?}\n",
        op.to_str().unwrap()
    );
    let character = "[login]\nname = \"Aria\"\nsecret = \"op://MUSH/aria/password\"\n\
                     [reconnect]\nsecret_factor = 1\n";
    let conf =
        ConfigDir::tcp_world(listening.addr().port(), character).file("server.toml", &server);
    let mut session = start(&conf, &[("OP_TOKEN", Some("tok"))]).await;
    session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    session.line("alpha/aria", "welcome").await;
    set_state(r#"{"mode": "fail", "stderr": "item not found\n"}"#);
    session.client.send_text("alpha/aria", "bye").await.unwrap();
    let failed = session
        .until("the failed read", |event| {
            event.world == "alpha/aria"
                && event.kind == EventKind::EVENT_KIND_DISCONNECTED
                && event.text.contains("op://MUSH/aria/password")
        })
        .await;
    assert!(failed.text.contains("item not found"), "{}", failed.text);
    assert_state(&session, WorldState::WORLD_STATE_RECONNECTING).await;
    set_state(&gives);
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, failed.seq)
        .await;
}

#[tokio::test]
async fn quit_does_not_reconnect() {
    let (game, listening) = serve(Script::new().wait_for("QUIT\r\n").close()).await;
    let conf = ConfigDir::tcp_world(listening.addr().port(), "");
    let mut session = start(&conf, &[]).await;
    session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
    session
        .client
        .send_text("alpha/aria", "QUIT")
        .await
        .unwrap();
    let gone = session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    assert_eq!(gone.text, "the game closed the connection");
    assert_state(&session, WorldState::WORLD_STATE_DISCONNECTED).await;
    session.no_connect_after("alpha/aria", gone.seq).await;
    assert_eq!(game.connects(), 1);
}
