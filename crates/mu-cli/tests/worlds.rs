//! The scenarios of the world-sessions capability, run on the built binary.

use std::time::{SystemTime, UNIX_EPOCH};

use mu_fake_server::{Script, ScriptedGame};
use mu_proto::__buffa::oneof::get_secret_store_request::Scope as StoreScope;
use mu_proto::{EventKind, Source, WorldState};

use connectrpc::ErrorCode;
use support::process::{PW, Raw, ServerBuilder, Session, TWO_WORLDS, named, refusal, unlisted};
use support::{BASE_GAME, ConfigDir, mu, send_to, stderr, stdout};

mod support;

use support::SendText as _;

fn last(session: &Session) -> u64 {
    session.seen().last().map_or(0, |event| event.seq)
}

/// Sends `mark` to `world` and checks that its input event comes right after `after`, so the
/// server recorded no event in between.
async fn no_event_since(session: &mut Session, world: &str, after: u64) {
    let seq = session
        .client
        .send_text(world, "mark")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(seq, after + 1, "an event came between {after} and the mark");
}

#[tokio::test]
async fn bad_world_id_is_refused() {
    let output = ServerBuilder::new()
        .fake_world("Alpha_1", "PW", PW)
        .output()
        .await;
    assert_eq!(output.status.code(), Some(2), "{}", support::ended(&output));
    assert!(stderr(&output).contains("Alpha_1"));
}

#[tokio::test]
async fn fake_world_answers() {
    let mut session = Session::with_worlds(&["alpha/aria"]).await;
    let welcome = session.welcome("alpha/aria").await;
    assert_eq!(welcome.source, Source::SOURCE_GAME);
    session
        .client
        .send_text("alpha/aria", "hello")
        .await
        .unwrap();
    let answer = session.line("alpha/aria", "You say, \"hello\"").await;
    assert_eq!(answer.source, Source::SOURCE_GAME);
    assert!(answer.seq > welcome.seq);
}

#[tokio::test]
async fn fake_world_gets_a_joined_line() {
    let mut session = Session::with_worlds(&["alpha/aria"]).await;
    session
        .client
        .send_text("alpha/aria", "one\ntwo")
        .await
        .unwrap();
    session.line("alpha/aria", "You say, \"one%rtwo\"").await;
}

#[test]
fn fake_world_flag_is_hidden() {
    let output = mu(&["server", "--help"]);
    support::succeeded(&output);
    assert!(!stdout(&output).contains("fake-world"));
}

#[tokio::test]
async fn missing_password_variable() {
    let output = ServerBuilder::new()
        .arg("--fake-world")
        .arg("alpha/aria=env:ALPHA_PW")
        .env("ALPHA_PW", None::<&str>)
        .output()
        .await;
    assert_eq!(output.status.code(), Some(1), "{}", support::ended(&output));
    assert!(stderr(&output).contains("ALPHA_PW"));
}

#[tokio::test]
async fn two_worlds_connect() {
    let mut session = Session::start(ServerBuilder::new().fake_worlds(TWO_WORLDS)).await;
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
    session
        .kind("beta/bryn", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
    let worlds = session.client.list_worlds().await.unwrap();
    let states: Vec<(String, bool)> = worlds
        .iter()
        .map(|world| {
            (
                world.name.clone(),
                world.state == WorldState::WORLD_STATE_CONNECTED,
            )
        })
        .collect();
    assert_eq!(
        states,
        [
            ("alpha/aria".to_owned(), true),
            ("beta/bryn".to_owned(), true)
        ]
    );
}

#[tokio::test]
async fn two_characters_on_one_game() {
    let mut session = Session::with_worlds(&["alpha/aria", "alpha/ash"]).await;
    session.client.send_text("alpha/aria", "one").await.unwrap();
    session.line("alpha/aria", "You say, \"one\"").await;
    session.client.send_text("alpha/ash", "two").await.unwrap();
    session.line("alpha/ash", "You say, \"two\"").await;
    let ash = session
        .seen()
        .iter()
        .filter(|event| event.world == "alpha/ash");
    assert!(ash.clone().count() > 0);
    assert!(ash.into_iter().all(|event| !event.text.contains("one")));
}

#[tokio::test]
async fn send_to_unknown_world() {
    let mut session = Session::with_worlds(&["alpha/aria"]).await;
    let after = last(&session);
    let nobody = unlisted("nowhere/nobody");
    let error = send_to(&session.client, &nobody, "hello").await;
    assert_eq!(error.unwrap_err().code_name(), "not_found");
    no_event_since(&mut session, "alpha/aria", after).await;
}

// A request names a world that exists by its id

/// A send of `text` to the world with the id `world_id`, as a raw request.
fn send_of(world_id: &str, text: &str) -> mu_proto::SendRequest {
    mu_proto::SendRequest {
        world_id: world_id.to_owned(),
        text: text.to_owned(),
        ..Default::default()
    }
}

#[tokio::test]
async fn a_send_by_the_id() {
    let mut session = Session::with_worlds(&["alpha/aria", "alpha/ash"]).await;
    let id = id_of(&session.client, "alpha/aria").await;
    let raw = Raw::on(session.server.socket());
    raw.play.send(send_of(&id, "one")).await.unwrap();
    session.line("alpha/aria", "You say, \"one\"").await;
    // The answer to `two` comes after each event that the send of `one` gave.
    session.client.send_text("alpha/ash", "two").await.unwrap();
    session.line("alpha/ash", "You say, \"two\"").await;
    let ash = session
        .seen()
        .iter()
        .filter(|event| event.world == "alpha/ash");
    assert!(ash.into_iter().all(|event| !event.text.contains("one")));
}

#[tokio::test]
async fn an_id_in_lower_case() {
    let mut session = Session::with_worlds(&["alpha/aria"]).await;
    let id = id_of(&session.client, "alpha/aria").await.to_lowercase();
    let raw = Raw::on(session.server.socket());
    raw.play.send(send_of(&id, "one")).await.unwrap();
    session.line("alpha/aria", "You say, \"one\"").await;
}

// The server refuses a request that breaks a rule of the schema

#[tokio::test]
async fn a_request_with_no_id() {
    let mut session = Session::with_worlds(&["alpha/aria"]).await;
    let after = last(&session);
    let raw = Raw::on(session.server.socket());
    let (code, message) = refusal(raw.play.send(send_of("", "one")).await);
    assert_eq!(code, ErrorCode::InvalidArgument);
    assert!(
        message.contains("world_id") && message.contains("different builds"),
        "{message}"
    );
    no_event_since(&mut session, "alpha/aria", after).await;
}

#[tokio::test]
async fn a_name_in_the_place_of_an_id() {
    let session = Session::with_worlds(&["alpha/aria"]).await;
    let raw = Raw::on(session.server.socket());
    let (code, message) = refusal(raw.play.send(send_of("alpha/aria", "one")).await);
    assert_eq!(code, ErrorCode::InvalidArgument);
    assert!(
        message.contains("world_id") && !message.contains("alpha/aria"),
        "{message}"
    );
}

#[tokio::test]
async fn each_call_with_a_required_id() {
    let mut session = Session::with_worlds(&["alpha/aria"]).await;
    let after = last(&session);
    let raw = Raw::on(session.server.socket());
    let refusals = [
        (
            "Send",
            refusal(raw.play.send(mu_proto::SendRequest::default()).await),
        ),
        (
            "RecordTyped",
            refusal(
                raw.play
                    .record_typed(mu_proto::RecordTypedRequest::default())
                    .await,
            ),
        ),
        (
            "Connect",
            refusal(raw.play.connect(mu_proto::ConnectRequest::default()).await),
        ),
        (
            "Disconnect",
            refusal(
                raw.play
                    .disconnect(mu_proto::DisconnectRequest::default())
                    .await,
            ),
        ),
        (
            "RefreshPlayerNames",
            refusal(
                raw.play
                    .refresh_player_names(mu_proto::RefreshPlayerNamesRequest::default())
                    .await,
            ),
        ),
        (
            "RemoveWorld",
            refusal(
                raw.world
                    .remove_world(mu_proto::RemoveWorldRequest::default())
                    .await,
            ),
        ),
        (
            "RenameWorld",
            refusal(
                raw.world
                    .rename_world(mu_proto::RenameWorldRequest::default())
                    .await,
            ),
        ),
        (
            "SetWorldPassword",
            refusal(
                raw.secret
                    .set_world_password(mu_proto::SetWorldPasswordRequest::default())
                    .await,
            ),
        ),
    ];
    // Only the check of the rules names the rule `required`. A handler that reads the field
    // first names another rule for an empty id.
    let other: Vec<_> = refusals
        .iter()
        .filter(|(_, (code, message))| {
            *code != ErrorCode::InvalidArgument
                || !message.contains("world_id: required")
                || !message.contains("different builds")
        })
        .collect();
    assert!(other.is_empty(), "{other:?}");
    no_event_since(&mut session, "alpha/aria", after).await;
}

#[tokio::test]
async fn a_read_of_the_secret_store_with_no_choice() {
    let server = ServerBuilder::new().start().await;
    let raw = Raw::on(server.socket());
    let (code, message) = refusal(
        raw.secret
            .get_secret_store(mu_proto::GetSecretStoreRequest::default())
            .await,
    );
    assert_eq!(code, ErrorCode::InvalidArgument);
    assert!(message.contains("scope"), "{message}");
    // Only the check of the rules refuses this text. The crate `ulid` reads it as an id, so a
    // handler that reads the field first answers `not_found`.
    let no_ulid = StoreScope::WorldId("81JG3ZK0A1B2C3D4E5F6G7H8J9".to_owned());
    let (code, message) = refusal(
        raw.secret
            .get_secret_store(mu_proto::GetSecretStoreRequest {
                scope: Some(no_ulid),
                ..Default::default()
            })
            .await,
    );
    assert_eq!(code, ErrorCode::InvalidArgument);
    assert!(message.contains("string.ulid"), "{message}");
}

#[tokio::test]
async fn a_read_of_the_general_store() {
    let conf = ConfigDir::base();
    let server = configured(&conf).start().await;
    let store = server.client().get_secret_store(None).await.unwrap();
    assert_eq!(
        (store.store.as_deref(), store.reason),
        (Some("keychain"), None)
    );
}

#[tokio::test]
async fn a_password_stays_out_of_the_message() {
    let server = ServerBuilder::new().start().await;
    let raw = Raw::on(server.socket());
    let request = mu_proto::SetWorldPasswordRequest {
        password: PW.to_owned(),
        ..Default::default()
    };
    let (code, message) = refusal(raw.secret.set_world_password(request).await);
    assert_eq!(code, ErrorCode::InvalidArgument);
    assert!(!message.contains(PW), "{message}");
}

// A call for an id that the server does not list fails with not_found

#[tokio::test]
async fn an_id_that_the_journal_does_not_know() {
    let session = Session::with_worlds(&["alpha/aria"]).await;
    let error = session.client.connect(&unlisted("zeta/zed")).await;
    let error = error.unwrap_err();
    assert_eq!(
        (error.code_name(), error.message()),
        ("not_found", "unknown world \"01JG3ZK0A1B2C3D4E5F6G7H8J9\"")
    );
}

#[tokio::test]
async fn a_call_with_the_id_of_a_removed_world() {
    let conf = ConfigDir::base();
    let dir = std::sync::Arc::new(support::process::private_tempdir());
    let server = on_journal(&conf, &dir).start().await;
    let client = server.client();
    client.add_world(add_of("alpha/bryn")).await.unwrap();
    let bryn = named(&client, "alpha/bryn").await;
    client.remove_world(&bryn).await.unwrap();
    let error = client.connect(&bryn).await.unwrap_err();
    assert_eq!(
        (error.code_name(), error.message()),
        ("not_found", "unknown world \"alpha/bryn\"")
    );
}

#[tokio::test]
async fn a_remove_and_a_rename_of_an_id_that_the_server_does_not_list() {
    let conf = ConfigDir::base();
    let server = configured(&conf).start().await;
    let client = server.client();
    let nobody = unlisted("zeta/zed");
    let remove = client.remove_world(&nobody).await.unwrap_err();
    let rename = client.rename_world(&nobody, "alpha/bryn").await;
    let rename = rename.unwrap_err();
    let worlds = client.list_worlds().await.unwrap();
    let names: Vec<&str> = worlds.iter().map(|world| world.name.as_str()).collect();
    assert_eq!(
        (remove.code_name(), rename.code_name(), names),
        ("not_found", "not_found", vec!["alpha/aria"])
    );
}

/// The message of the server for an id that it does not list can hold that id. The text of a verb
/// for this refusal names the world as the person typed it.
#[tokio::test]
async fn the_text_of_a_verb_for_an_id_that_the_server_does_not_list() {
    let conf = ConfigDir::base();
    let server = configured(&conf).start().await;
    let refused = server.client().remove_world(&unlisted("zeta/zed")).await;
    assert_eq!(
        mu_cli::reached::failure_for("zeta/zed", &refused.unwrap_err()),
        "zeta/zed: the server no longer lists this world"
    );
}

#[tokio::test]
async fn a_password_for_an_id_that_the_server_does_not_list() {
    let conf = ConfigDir::base();
    let server = configured(&conf).start().await;
    let client = server.client();
    let nobody = unlisted("zeta/zed");
    let set = client.set_world_password(&nobody, PW.to_owned()).await;
    let read = client.get_secret_store(Some(&nobody)).await;
    assert_eq!(
        (set.unwrap_err().code_name(), read.unwrap_err().code_name()),
        ("not_found", "not_found")
    );
}

#[tokio::test]
async fn send_to_disconnected_world() {
    let mut session = Session::with_worlds(&["alpha/aria"]).await;
    session
        .client
        .disconnect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    let gone = session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    let error = session
        .client
        .send_text("alpha/aria", "hello")
        .await
        .unwrap_err();
    assert_eq!(error.code_name(), "failed_precondition");
    session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    let back = session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, gone.seq)
        .await;
    assert_eq!(
        back.seq,
        gone.seq + 1,
        "an event came between the disconnect and the connect"
    );
}

async fn line_break_is_refused(text: &str) {
    let mut session = Session::with_worlds(&["alpha/aria"]).await;
    let after = last(&session);
    let error = session
        .client
        .send_text("alpha/aria", text)
        .await
        .unwrap_err();
    assert_eq!(error.code_name(), "invalid_argument");
    no_event_since(&mut session, "alpha/aria", after).await;
    let echo = session.line("alpha/aria", "You say, \"mark\"").await;
    let lines: Vec<&str> = session
        .seen()
        .iter()
        .filter(|event| event.seq > after && event.seq <= echo.seq)
        .map(|event| event.text.as_str())
        .collect();
    assert_eq!(
        lines,
        ["mark", "You say, \"mark\""],
        "the game got only the mark"
    );
}

#[tokio::test]
async fn send_with_cr_is_refused() {
    line_break_is_refused("one\rtwo").await;
}

#[tokio::test]
async fn empty_send_reaches_game() {
    let mut session = Session::with_worlds(&["alpha/aria"]).await;
    let seq = session
        .client
        .send_text("alpha/aria", "")
        .await
        .unwrap()
        .unwrap();
    let input = session
        .until("the empty input", |event| event.seq == seq)
        .await;
    assert_eq!(
        (input.kind, input.source, input.text.as_str()),
        (
            EventKind::EVENT_KIND_INPUT.into(),
            Source::SOURCE_PLAYER.into(),
            ""
        )
    );
    session.line("alpha/aria", "You say, \"\"").await;
}

#[tokio::test]
async fn one_world_drops() {
    let mut session = Session::with_worlds(TWO_WORLDS).await;
    session
        .client
        .disconnect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    session
        .client
        .send_text("beta/bryn", "still here")
        .await
        .unwrap();
    session.line("beta/bryn", "You say, \"still here\"").await;
}

#[tokio::test]
async fn world_connects_again() {
    let mut session = Session::with_worlds(&["alpha/aria"]).await;
    session
        .client
        .disconnect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    let gone = session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, gone.seq)
        .await;
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_LOGIN, gone.seq)
        .await;
    let worlds = session.client.list_worlds().await.unwrap();
    assert_eq!(worlds[0].state, WorldState::WORLD_STATE_CONNECTED);
}

#[tokio::test]
async fn configured_world_waits() {
    let conf = ConfigDir::base();
    let builder = ServerBuilder::new()
        .fake_world("beta/bryn", "PW", PW)
        .arg("--config")
        .arg(conf.path());
    let mut session = Session::start(builder).await;
    session
        .kind("beta/bryn", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
    let worlds = session.client.list_worlds().await.unwrap();
    let states: Vec<(&str, bool, bool)> = worlds
        .iter()
        .map(|world| {
            (
                world.name.as_str(),
                world.state == WorldState::WORLD_STATE_DISCONNECTED,
                world.state == WorldState::WORLD_STATE_CONNECTED,
            )
        })
        .collect();
    assert_eq!(
        states,
        [("alpha/aria", true, false), ("beta/bryn", false, true)]
    );
}

#[tokio::test]
async fn bad_configuration_stops_the_start() {
    let conf = ConfigDir::base().file("games/alpha.toml", &BASE_GAME.replace("4201", "70000"));
    let builder = ServerBuilder::new().arg("--config").arg(conf.path());
    let socket = builder.dir().join("s.sock");
    let output = builder.output().await;
    assert_eq!(output.status.code(), Some(1), "{}", support::ended(&output));
    assert!(stderr(&output).contains("games/alpha.toml"));
    assert!(!socket.exists());
}

#[tokio::test]
async fn fake_world_with_a_configured_id() {
    let conf = ConfigDir::base();
    let output = ServerBuilder::new()
        .fake_world("alpha/aria", "PW", PW)
        .arg("--config")
        .arg(conf.path())
        .output()
        .await;
    assert_eq!(output.status.code(), Some(1), "{}", support::ended(&output));
    assert!(stderr(&output).contains("alpha/aria"));
}

#[tokio::test]
async fn server_does_not_read_a_configured_secret() {
    let conf = ConfigDir::base().file(
        "characters/alpha/aria.toml",
        "[login]\nname = \"Aria\"\nsecret = \"env:ARIA_PW\"\n",
    );
    let builder = ServerBuilder::new()
        .arg("--config")
        .arg(conf.path())
        .env("ARIA_PW", None::<&str>);
    let session = Session::start(builder).await;
    let worlds = session.client.list_worlds().await.unwrap();
    assert_eq!(worlds.len(), 1);
}

#[tokio::test]
async fn autoconnect_world_with_a_missing_secret() {
    let game = ScriptedGame::new(Script::new());
    let listening = game.listen().await.unwrap();
    let conf = ConfigDir::tcp_world(
        listening.addr().port(),
        "autoconnect = true\n[login]\nname = \"Aria\"\nsecret = \"env:ARIA_PW\"\n",
    );
    let builder = ServerBuilder::new()
        .arg("--config")
        .arg(conf.path())
        .env("ARIA_PW", None::<&str>);
    let session = Session::start(builder).await;
    let worlds = session.client.list_worlds().await.unwrap();
    let states: Vec<(&str, bool)> = worlds
        .iter()
        .map(|world| {
            let down = world.state == WorldState::WORLD_STATE_DISCONNECTED;
            (world.name.as_str(), down)
        })
        .collect();
    assert_eq!(states, [("alpha/aria", true)]);
    assert_eq!(game.connects(), 0);
}

#[tokio::test]
async fn autoconnect_world_connects_at_start() {
    let game = ScriptedGame::new(Script::new());
    let listening = game.listen().await.unwrap();
    let conf = ConfigDir::tcp_world(listening.addr().port(), "autoconnect = true\n");
    let mut session = Session::start(ServerBuilder::new().arg("--config").arg(conf.path())).await;
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
    support::connected(&game, 1).await;
    assert_eq!(game.connects(), 1);
}

#[tokio::test]
async fn configured_world_connects_on_request() {
    let game = ScriptedGame::new(Script::new());
    let listening = game.listen().await.unwrap();
    let conf = ConfigDir::tcp_world(listening.addr().port(), "");
    let mut session = Session::start(ServerBuilder::new().arg("--config").arg(conf.path())).await;
    session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
}

#[tokio::test]
async fn failed_autoconnect_does_not_stop_start() {
    // The secret variable is not set, so the connect at the start fails.
    let conf = ConfigDir::base().file(
        "characters/alpha/aria.toml",
        "autoconnect = true\n[login]\nname = \"Aria\"\nsecret = \"env:ARIA_PW\"\n",
    );
    let builder = ServerBuilder::new()
        .fake_world("beta/bryn", "PW", PW)
        .arg("--config")
        .arg(conf.path())
        .env("ARIA_PW", None::<&str>);
    let mut session = Session::start(builder).await;
    session
        .kind("beta/bryn", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
    let worlds = session.client.list_worlds().await.unwrap();
    let states: Vec<(&str, bool, bool)> = worlds
        .iter()
        .map(|world| {
            (
                world.name.as_str(),
                world.state == WorldState::WORLD_STATE_DISCONNECTED,
                world.state == WorldState::WORLD_STATE_CONNECTED,
            )
        })
        .collect();
    assert_eq!(
        states,
        [("alpha/aria", true, false), ("beta/bryn", false, true)]
    );
}

#[tokio::test]
async fn fake_world_does_not_reconnect() {
    let mut session = Session::with_worlds(&["alpha/aria"]).await;
    session
        .client
        .send_text("alpha/aria", "@drop")
        .await
        .unwrap();
    let gone = session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    let worlds = session.client.list_worlds().await.unwrap();
    assert_eq!(worlds[0].state, WorldState::WORLD_STATE_DISCONNECTED);
    session.no_connect_after("alpha/aria", gone.seq).await;
}

fn now_ms() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    i64::try_from(since.as_millis()).unwrap()
}

#[tokio::test]
async fn list_worlds_shows_reconnecting() {
    let game = ScriptedGame::new(Script::new().close());
    let listening = game.listen().await.unwrap();
    // A long first wait, so the call comes before the next attempt.
    let conf = ConfigDir::tcp_world(
        listening.addr().port(),
        "[reconnect]\ninitial = 30\nmax = 60\n",
    );
    let mut session = Session::start(ServerBuilder::new().arg("--config").arg(conf.path())).await;
    session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    let called = now_ms();
    let worlds = session.client.list_worlds().await.unwrap();
    assert!(
        worlds[0].state == WorldState::WORLD_STATE_RECONNECTING,
        "{:?}",
        worlds[0]
    );
    let next = worlds[0].next_attempt_ms.unwrap();
    assert!(next > called, "{next} is not after {called}");
}

#[tokio::test]
async fn list_worlds_shows_the_line_break() {
    // A type with no `extends` sets no line break.
    let conf = ConfigDir::tcp_world(4201, "")
        .file("types/plain.toml", "")
        .file(
            "games/alpha.toml",
            "extends = \"plain\"\nhost = \"127.0.0.1\"\nport = 4201\n",
        );
    let session = Session::start(
        ServerBuilder::new()
            .arg("--config")
            .arg(conf.path())
            .fake_worlds(&["beta/bryn"]),
    )
    .await;
    let worlds = session.client.list_worlds().await.unwrap();
    let line_breaks: Vec<(&str, Option<&str>)> = worlds
        .iter()
        .map(|world| (world.name.as_str(), world.line_break.as_deref()))
        .collect();
    assert_eq!(
        line_breaks,
        [("alpha/aria", None), ("beta/bryn", Some("%r"))]
    );
}

#[tokio::test]
async fn list_worlds_shows_the_name_commands() {
    // The type `plain` is empty and extends no type, so it gives no name command.
    let conf = ConfigDir::tcp_world(4201, "")
        .file("types/plain.toml", "")
        .file(
            "games/alpha.toml",
            "extends = \"plain\"\nhost = \"127.0.0.1\"\nport = 4201\n",
        );
    let session = Session::start(
        ServerBuilder::new()
            .arg("--config")
            .arg(conf.path())
            .fake_worlds(&["beta/bryn"]),
    )
    .await;
    let worlds = session.client.list_worlds().await.unwrap();
    let commands: Vec<(&str, Vec<&str>)> = worlds
        .iter()
        .map(|world| {
            let commands = world.name_commands.iter().map(String::as_str).collect();
            (world.name.as_str(), commands)
        })
        .collect();
    assert_eq!(
        commands,
        [
            ("alpha/aria", vec![]),
            ("beta/bryn", vec!["p", "page", "w", "whisper"])
        ]
    );
}

/// The prefix, the count of the escape entries, `max_bytes` and `wait_ms` that `ListWorlds` of
/// the server of `builder` gives for the world `name`, and its escape of `%`.
async fn quote_of(
    builder: ServerBuilder,
    name: &str,
) -> ((String, usize, u32, u32), Option<String>) {
    let server = builder.start().await;
    let worlds = server.client().list_worlds().await.unwrap();
    let world = worlds
        .iter()
        .find(|world| world.name == name)
        .expect("a world");
    let quote = world.quote.as_option().expect("the quote values");
    (
        (
            quote.prefix.clone(),
            quote.escape.len(),
            quote.max_bytes,
            quote.wait_ms,
        ),
        quote.escape.get("%").cloned(),
    )
}

/// The header and the footer of a quote that `ListWorlds` of the server of `builder` gives for the
/// world `name`.
async fn ends_of(builder: ServerBuilder, name: &str) -> (String, String) {
    let server = builder.start().await;
    let worlds = server.client().list_worlds().await.unwrap();
    let world = worlds
        .iter()
        .find(|world| world.name == name)
        .expect("a world");
    let quote = world.quote.as_option().expect("the quote values");
    (quote.header.clone(), quote.footer.clone())
}

fn configured(conf: &ConfigDir) -> ServerBuilder {
    ServerBuilder::new().arg("--config").arg(conf.path())
}

#[tokio::test]
async fn a_world_of_the_type_tinymux() {
    let conf = ConfigDir::tcp_world(4201, "[quote]\nwait_ms = 500\n");
    let (values, percent) = quote_of(configured(&conf), "alpha/aria").await;
    assert_eq!(
        (values, percent.as_deref()),
        (("@emit ".to_owned(), 12, 3000, 500), Some("\\%"))
    );
}

#[tokio::test]
async fn a_world_with_no_quote_table() {
    let conf = ConfigDir::empty()
        .file("types/plain.toml", "")
        .file(
            "games/beta.toml",
            "extends = \"plain\"\nhost = \"127.0.0.1\"\nport = 4201\n",
        )
        .file("characters/beta/bryn.toml", "");
    let (values, _) = quote_of(configured(&conf), "beta/bryn").await;
    assert_eq!(values, (String::new(), 0, 0, 1000));
    let ends = ends_of(configured(&conf), "beta/bryn").await;
    assert_eq!(ends, (String::new(), String::new()));
}

#[tokio::test]
async fn a_world_with_a_header_and_a_footer() {
    let conf = ConfigDir::tcp_world(4201, "").file(
        "games/alpha.toml",
        "extends = \"tinymux\"\nhost = \"127.0.0.1\"\nport = 4201\n\
         [quote]\nheader = \"replay starts\"\nfooter = \"replay ends\"\n",
    );
    let ends = ends_of(configured(&conf), "alpha/aria").await;
    assert_eq!(ends, ("replay starts".to_owned(), "replay ends".to_owned()));
}

#[tokio::test]
async fn a_world_with_no_header_and_no_footer() {
    let conf = ConfigDir::tcp_world(4201, "");
    let ends = ends_of(configured(&conf), "alpha/aria").await;
    assert_eq!(ends, (String::new(), String::new()));
}

#[tokio::test]
async fn a_wait_of_zero() {
    let conf = ConfigDir::empty().file("global.toml", "[quote]\nwait_ms = 0\n");
    let builder = configured(&conf).fake_worlds(&["alpha/aria"]);
    let (values, _) = quote_of(builder, "alpha/aria").await;
    assert_eq!(values, (String::new(), 0, 0, 0));
}

#[tokio::test]
async fn the_global_layer_sets_a_prefix() {
    let conf = ConfigDir::empty().file(
        "global.toml",
        "[quote]\nprefix = \"@emit \"\nmax_bytes = 100\n",
    );
    let builder = configured(&conf).fake_worlds(&["alpha/aria"]);
    let (values, _) = quote_of(builder, "alpha/aria").await;
    assert_eq!(values, ("@emit ".to_owned(), 0, 100, 1000));
}

#[tokio::test]
async fn no_configuration_directory() {
    let builder = ServerBuilder::new().fake_worlds(&["alpha/aria"]);
    let (values, _) = quote_of(builder, "alpha/aria").await;
    assert_eq!(values, (String::new(), 0, 0, 1000));
}

#[tokio::test]
async fn the_fake_world_sends_a_given_line() {
    let mut session = Session::with_worlds(&["alpha/aria"]).await;
    let welcome = session.welcome("alpha/aria").await;
    let client = session.client.clone();
    client
        .send_text("alpha/aria", "@line Bob pages: hi")
        .await
        .unwrap();
    let next = session
        .kind("alpha/aria", EventKind::EVENT_KIND_LINE, welcome.seq)
        .await;
    assert_eq!(next.text, "Bob pages: hi");
}

// The names of players in the events.

/// The game line `text` of the fake world `alpha/aria` after the player sends `line`.
async fn answer(line: &str, text: &str) -> mu_proto::Event {
    let mut session = Session::with_worlds(&["alpha/aria"]).await;
    session.client.send_text("alpha/aria", line).await.unwrap();
    session.line("alpha/aria", text).await
}

/// The names in the event of each line of `lines`, which the player sends to a fake world.
async fn typed_names(lines: &[&str]) -> Vec<Vec<String>> {
    let mut session = Session::with_worlds(&["alpha/aria"]).await;
    let mut names = Vec::new();
    for line in lines {
        session.client.send_text("alpha/aria", line).await.unwrap();
        let event = session
            .until(&format!("the player event {line:?}"), |event| {
                event.kind == EventKind::EVENT_KIND_INPUT && event.text == *line
            })
            .await;
        names.push(event.player_names);
    }
    names
}

/// A session with the world `alpha/<character>`, whose file holds `fields`, and its game on TCP that
/// sends `bytes` at the connect. Gives the configuration and the listener too.
async fn playing(
    bytes: &[u8],
    character: &str,
    fields: &str,
) -> (Session, ConfigDir, mu_fake_server::Listening) {
    let game = ScriptedGame::new(Script::new().send(bytes));
    let listening = game.listen().await.unwrap();
    let conf = ConfigDir::tcp_world(listening.addr().port(), "").file(
        &format!("characters/alpha/{character}.toml"),
        &format!("autoconnect = true\n{fields}"),
    );
    let builder = ServerBuilder::new()
        .arg("--config")
        .arg(conf.path())
        .env("ALPHA_PW", Some(PW));
    (Session::start(builder).await, conf, listening)
}

#[tokio::test]
async fn the_sender_of_a_page() {
    let page = answer("@line Bob pages: hi", "Bob pages: hi").await;
    assert_eq!(
        (page.player_names, page.streams),
        (vec!["Bob".to_owned()], vec!["main".to_owned()])
    );
}

#[tokio::test]
async fn a_line_that_only_quotes_a_page() {
    let said = answer("Bob pages: hi", "You say, \"Bob pages: hi\"").await;
    assert_eq!(said.player_names, Vec::<String>::new());
}

#[tokio::test]
async fn a_colored_page() {
    let (mut session, _conf, _listening) =
        playing(b"\x1b[1mBob\x1b[0m pages: hi\r\n", "aria", "").await;
    let page = session
        .kind("alpha/aria", EventKind::EVENT_KIND_LINE, 0)
        .await;
    assert!(page.text.contains("\x1b[1m"), "{:?}", page.text);
    assert_eq!(page.player_names, ["Bob"]);
}

#[tokio::test]
async fn the_names_of_a_typed_list() {
    assert_eq!(
        typed_names(&[
            "page Bob  Ann=hi",
            "P Jo Ann, Bob=hi",
            "w \"Jo Ann\" Bob=a=b"
        ])
        .await,
        [["Bob", "Ann"], ["Jo Ann", "Bob"], ["Jo Ann", "Bob"]]
    );
}

#[tokio::test]
async fn a_typed_line_with_no_list() {
    let lines = [
        "page hello there",
        "look Bob=x",
        "pages Bob=x",
        "page =hi",
        "page/noeval Bob=hi",
    ];
    assert_eq!(
        typed_names(&lines).await,
        [const { Vec::<String>::new() }; 5]
    );
}

#[tokio::test]
async fn the_login_name_is_no_name() {
    // A login line can need double quotes around a name with a space.
    for login in ["Jo Ann", "\\\"Jo Ann\\\""] {
        let (mut session, _conf, _listening) = playing(
            b"Jo Ann pages: a\r\nBob pages: b\r\n",
            "jo-ann",
            &format!("[login]\nname = \"{login}\"\nsecret = \"env:ALPHA_PW\"\n"),
        )
        .await;
        let own = session.line("alpha/jo-ann", "Jo Ann pages: a").await;
        let other = session.line("alpha/jo-ann", "Bob pages: b").await;
        assert_eq!(
            (own.player_names, other.player_names),
            (vec![], vec!["Bob".to_owned()]),
            "{login}"
        );
    }
}

#[tokio::test]
async fn the_character_of_the_world_name_is_no_name() {
    // The world logs in by hand, so it has no login name.
    let (mut session, _conf, _listening) =
        playing(b"Aria pages: a\r\nBob pages: b\r\n", "aria", "").await;
    let own = session.line("alpha/aria", "Aria pages: a").await;
    let other = session.line("alpha/aria", "Bob pages: b").await;
    assert_eq!(
        (own.player_names, other.player_names),
        (vec![], vec!["Bob".to_owned()])
    );
}

#[tokio::test]
async fn the_warning_of_a_slow_name_pattern() {
    let line = "a".repeat(40);
    let (mut session, _conf, _listening) = playing(
        format!("{line}\r\n{line}\r\nlast\r\n").as_bytes(),
        "aria",
        "[names]\npatterns = ['^(a|aa)+\\1b']\n",
    )
    .await;
    session.line("alpha/aria", "last").await;
    let named = |text: &str| text.contains("names.patterns[0]");
    let warning = session.server.wait_stderr(named).await.unwrap();
    let count = session
        .server
        .stderr()
        .iter()
        .filter(|text| named(text))
        .count();
    assert_eq!(
        (
            count,
            warning.contains("alpha/aria"),
            warning.contains(&line)
        ),
        (1, true, false),
        "{warning}"
    );
}

// The other persons of a page in the events.

/// The game lines `lines` of a configured world `alpha/aria` of the type `tinymux`, whose game
/// sends them at the connect.
async fn page_lines(lines: &[&str]) -> Vec<mu_proto::Event> {
    let bytes = lines.join("\r\n") + "\r\n";
    let (mut session, _conf, _listening) = playing(bytes.as_bytes(), "aria", "").await;
    let mut events = Vec::new();
    for line in lines {
        events.push(session.line("alpha/aria", line).await);
    }
    events
}

#[tokio::test]
async fn page_names_in_both_directions() {
    let events = page_lines(&["Bob pages: hi", "You paged Bob with 'hello'"]).await;
    assert_eq!(
        (
            events[0].page_names.clone(),
            events[1].page_names.clone(),
            events[1].player_names.clone()
        ),
        (vec!["Bob".to_owned()], vec!["Bob".to_owned()], vec![])
    );
}

#[tokio::test]
async fn page_names_of_a_page_to_several() {
    let events = page_lines(&["To (Aria, Jo Ann), Bob pages: hi"]).await;
    assert_eq!(events[0].page_names, ["Jo Ann", "Bob"]);
}

#[tokio::test]
async fn a_line_that_is_no_page_has_no_page_names() {
    let events = page_lines(&["Bob whispers “hi”", "Bob says, “Carol pages: hi”"]).await;
    let names: Vec<&[String]> = events
        .iter()
        .map(|event| event.page_names.as_slice())
        .collect();
    assert_eq!(names, [&[] as &[String], &[]]);
}

#[tokio::test]
async fn a_typed_page_has_no_page_names() {
    // The typed text matches a page pattern of tinymux, so only the kind of the event keeps the
    // names out.
    let text = "Bob pages: hi";
    let mut session = Session::with_worlds(&["alpha/aria"]).await;
    session.client.send_text("alpha/aria", text).await.unwrap();
    let event = session
        .until("the player event", |event| {
            event.kind == EventKind::EVENT_KIND_INPUT && event.text == text
        })
        .await;
    assert_eq!(event.page_names, Vec::<String>::new());
}

#[tokio::test]
async fn page_names_after_a_restart() {
    let line = "You paged Bob with 'hi'";
    let game = ScriptedGame::new(Script::new().send(format!("{line}\r\n").as_bytes()));
    let listening = game.listen().await.unwrap();
    let conf = ConfigDir::tcp_world(listening.addr().port(), "autoconnect = true\n");
    let dir = support::process::private_tempdir();
    let builder = || {
        ServerBuilder::new()
            .arg("--config")
            .arg(conf.path())
            .env("ALPHA_PW", Some(PW))
            .journal_in(dir.path())
    };
    let mut first = Session::start(builder()).await;
    let seq = first.line("alpha/aria", line).await.seq;
    let mut server = first.server;
    server.signal(rustix::process::Signal::TERM);
    server.wait_exit().await;

    let mut second = Session::start(builder()).await;
    let kept = second
        .until("the kept page", |event| event.seq == seq)
        .await;
    assert_eq!(
        (kept.text, kept.page_names, kept.player_names),
        (line.to_owned(), vec!["Bob".to_owned()], vec![])
    );
}

#[tokio::test]
async fn a_new_page_pattern_reads_old_events() {
    let (mut session, conf, _listening) = playing(b"Bob waves\r\n", "aria", "").await;
    let old = session.line("alpha/aria", "Bob waves").await;
    assert_eq!(old.page_names, Vec::<String>::new());
    std::fs::write(
        conf.path().join("characters/alpha/aria.toml"),
        "autoconnect = true\n[names]\npages = ['^(Bob) waves']\n",
    )
    .unwrap();
    let url = support::process::server_url(session.server.socket());
    let output = support::mu_async(&["config", "reload", "--server", &url], &[]).await;
    support::succeeded(&output);
    // The reload answers before the session of the world takes the new patterns.
    session
        .until("the new settings", |event| {
            event.world == "alpha/aria" && event.text == mu_core::SETTINGS_APPLIED
        })
        .await;

    let mut again = Session::on(session.server);
    let first = again
        .until("the old line", |event| event.seq == old.seq)
        .await;
    assert_eq!(first.page_names, ["Bob"]);
}

// The id of a world.

/// The field `id` of `world` in `ListWorlds` of `client`.
async fn id_of(client: &mu_client::PortalClient, world: &str) -> String {
    let worlds = client.list_worlds().await.unwrap();
    let listed = worlds.iter().find(|listed| listed.name == world);
    listed
        .unwrap_or_else(|| panic!("no world {world} in {worlds:?}"))
        .id
        .clone()
}

/// Whether `id` is the text of a ULID: 26 characters of the Crockford alphabet in upper case.
fn is_id(id: &str) -> bool {
    id.len() == 26
        && id
            .bytes()
            .all(|byte| b"0123456789ABCDEFGHJKMNPQRSTVWXYZ".contains(&byte))
}

/// A server with the configuration `conf` and the journal file `j.db` of `dir`.
fn on_journal(conf: &ConfigDir, dir: &std::sync::Arc<tempfile::TempDir>) -> ServerBuilder {
    configured(conf).in_dir(dir).journal_in(dir.path())
}

/// The request of an add of `world`, a character of a game that the files hold.
fn add_of(world: &str) -> mu_proto::AddWorldRequest {
    mu_proto::AddWorldRequest {
        world: world.to_owned(),
        ..Default::default()
    }
}

#[tokio::test]
async fn a_world_with_no_event_has_an_id() {
    let conf = ConfigDir::base();
    let dir = std::sync::Arc::new(support::process::private_tempdir());
    let server = on_journal(&conf, &dir).start().await;
    let client = server.client();
    let id = id_of(&client, "alpha/aria").await;
    assert!(is_id(&id), "{id:?}");
    // The world has no event: the first event of the journal is this one.
    assert_eq!(
        client
            .record_typed(&named(&client, "alpha/aria").await, "x", None)
            .await
            .unwrap(),
        1
    );
}

#[tokio::test]
async fn two_worlds_have_two_ids() {
    let server = ServerBuilder::new().fake_worlds(TWO_WORLDS).start().await;
    let client = server.client();
    let aria = id_of(&client, "alpha/aria").await;
    let bryn = id_of(&client, "beta/bryn").await;
    assert!(is_id(&aria) && is_id(&bryn), "{aria:?} {bryn:?}");
    assert_ne!(aria, bryn);
}

#[tokio::test]
async fn the_id_outlives_a_restart() {
    let conf = ConfigDir::base();
    let dir = std::sync::Arc::new(support::process::private_tempdir());
    let mut first = on_journal(&conf, &dir).start().await;
    let id = id_of(&first.client(), "alpha/aria").await;
    assert!(is_id(&id), "{id:?}");
    first.signal(rustix::process::Signal::TERM);
    first.wait_exit().await;

    let second = on_journal(&conf, &dir).start().await;
    assert_eq!(id_of(&second.client(), "alpha/aria").await, id);
}

#[tokio::test]
async fn a_world_that_is_removed_and_added_again() {
    let conf = ConfigDir::base();
    let dir = std::sync::Arc::new(support::process::private_tempdir());
    let mut session = Session::start(on_journal(&conf, &dir)).await;
    let client = session.client.clone();
    client.add_world(add_of("alpha/bryn")).await.unwrap();
    let id = id_of(&client, "alpha/bryn").await;
    assert!(is_id(&id), "{id:?}");
    let seq = client
        .record_typed(&named(&client, "alpha/bryn").await, "one", None)
        .await
        .unwrap();

    client
        .remove_world(&named(&client, "alpha/bryn").await)
        .await
        .unwrap();
    let worlds = client.list_worlds().await.unwrap();
    assert!(worlds.iter().all(|world| world.name != "alpha/bryn"));
    client.add_world(add_of("alpha/bryn")).await.unwrap();
    assert_eq!(id_of(&client, "alpha/bryn").await, id);
    let event = session
        .until("the event of the removed world", |event| event.seq == seq)
        .await;
    assert_eq!(
        (event.world.as_str(), event.text.as_str(), &event.world_id),
        ("alpha/bryn", "one", &id)
    );
}

#[tokio::test]
async fn the_id_of_an_event() {
    let mut session = Session::with_worlds(&["alpha/aria"]).await;
    let client = session.client.clone();
    client.send_text("alpha/aria", "@line one").await.unwrap();
    let event = session.line("alpha/aria", "one").await;
    let id = id_of(&client, "alpha/aria").await;
    assert!(is_id(&id), "{id:?}");
    assert_eq!((event.world.as_str(), &event.world_id), ("alpha/aria", &id));
}

#[tokio::test]
async fn the_id_of_an_added_world() {
    let conf = ConfigDir::empty().file("games/alpha.toml", BASE_GAME);
    let server = configured(&conf).start().await;
    let client = server.client();
    assert_eq!(client.list_worlds().await.unwrap(), []);
    let added = client.add_world(add_of("alpha/aria")).await.unwrap();
    let change = added.world.as_option().expect("the change of the add");
    let id = id_of(&client, "alpha/aria").await;
    assert!(is_id(&id), "{id:?}");
    assert_eq!(
        (change.world.as_str(), &change.world_id),
        ("alpha/aria", &id)
    );
}

#[tokio::test]
async fn the_id_of_a_removed_world() {
    let conf = ConfigDir::base();
    let dir = std::sync::Arc::new(support::process::private_tempdir());
    let session = Session::start(on_journal(&conf, &dir)).await;
    let client = session.client.clone();
    client.add_world(add_of("alpha/bryn")).await.unwrap();
    let id = id_of(&client, "alpha/bryn").await;
    assert!(is_id(&id), "{id:?}");
    let seq = client
        .record_typed(&named(&client, "alpha/bryn").await, "one", None)
        .await
        .unwrap();

    let removed = client
        .remove_world(&named(&client, "alpha/bryn").await)
        .await
        .unwrap();
    let change = removed
        .world
        .as_option()
        .expect("the change of the removal");
    assert_eq!(
        (change.world.as_str(), &change.world_id),
        ("alpha/bryn", &id)
    );
    let worlds = client.list_worlds().await.unwrap();
    assert!(worlds.iter().all(|world| world.name != "alpha/bryn"));
    // A reader that starts after the removal.
    let mut reader = Session::on(session.server);
    let event = reader
        .until("the event of the removed world", |event| event.seq == seq)
        .await;
    assert_eq!(
        (event.world.as_str(), event.text.as_str(), &event.world_id),
        ("alpha/bryn", "one", &id)
    );
}

#[tokio::test]
async fn the_id_of_a_world_that_a_reload_removes() {
    let conf = ConfigDir::base();
    let server = configured(&conf).start().await;
    let client = server.client();
    let id = id_of(&client, "alpha/aria").await;
    assert!(is_id(&id), "{id:?}");
    std::fs::remove_file(conf.path().join("characters/alpha/aria.toml")).unwrap();

    let reply = client.reload_config().await.unwrap();
    let changes: Vec<(&str, &str, mu_proto::WorldChangeKind)> = reply
        .worlds
        .iter()
        .map(|change| {
            let kind = change.kind.as_known().expect("a known kind");
            (change.world.as_str(), change.world_id.as_str(), kind)
        })
        .collect();
    let removed = mu_proto::WorldChangeKind::WORLD_CHANGE_KIND_REMOVED;
    assert_eq!(changes, [("alpha/aria", id.as_str(), removed)]);
}

#[tokio::test]
async fn a_world_of_a_server_with_no_journal_file() {
    let builder = ServerBuilder::new()
        .env("MU_JOURNAL_KIND", Some("memory"))
        .fake_worlds(&["alpha/aria"]);
    let mut session = Session::start(builder).await;
    session.welcome("alpha/aria").await;
    let client = session.client.clone();
    client.send_text("alpha/aria", "@line one").await.unwrap();
    let event = session.line("alpha/aria", "one").await;
    let id = id_of(&client, "alpha/aria").await;
    assert!(is_id(&id), "{id:?}");
    assert_eq!(event.world_id, id);
}

/// One entry of `mu world list --json`. The parse fails for an entry with another key, and for
/// one with a missing key.
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Listed {
    name: String,
    id: String,
    state: String,
}

/// Runs `mu world list --json` on the server of `socket`.
async fn list_as_json(socket: &std::path::Path) -> std::process::Output {
    let url = support::process::server_url(socket);
    support::mu_async(&["world", "list", "--json", "--server", &url], &[]).await
}

/// The entries that `mu world list --json` prints for `server`.
async fn listed(server: &support::process::ServerProcess) -> Vec<Listed> {
    let output = list_as_json(server.socket()).await;
    support::succeeded(&output);
    let text = stdout(&output);
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("{error}: {text}"))
}

#[tokio::test]
async fn the_list_as_json() {
    let server = ServerBuilder::new()
        .fake_worlds(&["beta/bryn", "alpha/aria"])
        .start()
        .await;
    let client = server.client();
    for world in TWO_WORLDS {
        server.up(world).await;
        client
            .disconnect(&named(&client, world).await)
            .await
            .unwrap();
    }
    let all_down = async {
        let is_down = |world: &mu_proto::World| world.state == WorldState::WORLD_STATE_DISCONNECTED;
        while !client.list_worlds().await.unwrap().iter().all(is_down) {
            tokio::task::yield_now().await;
        }
    };
    support::process::wait_until(support::process::BOUND, "two disconnected worlds", all_down)
        .await;

    let entries = listed(&server).await;
    let shown: Vec<_> = entries
        .iter()
        .map(|entry| (entry.name.as_str(), entry.state.as_str()))
        .collect();
    assert_eq!(
        shown,
        [
            ("alpha/aria", "disconnected"),
            ("beta/bryn", "disconnected")
        ]
    );
    for entry in &entries {
        assert!(is_id(&entry.id), "{entry:?}");
        assert_eq!(entry.id, id_of(&client, &entry.name).await);
    }
}

#[tokio::test]
async fn the_state_of_a_connected_world() {
    let server = ServerBuilder::new()
        .fake_worlds(&["alpha/aria"])
        .start()
        .await;
    server.up("alpha/aria").await;
    let entries = listed(&server).await;
    let shown: Vec<_> = entries
        .iter()
        .map(|entry| (entry.name.as_str(), entry.state.as_str()))
        .collect();
    assert_eq!(shown, [("alpha/aria", "connected")]);
}

#[tokio::test]
async fn the_list_as_json_with_no_server() {
    let dir = support::process::private_tempdir();
    let output = list_as_json(&dir.path().join("s.sock")).await;
    assert_eq!(output.status.code(), Some(1), "{}", support::ended(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(stderr(&output).lines().count(), 1, "{}", stderr(&output));
}

#[tokio::test]
async fn the_list_with_no_flag() {
    let conf = ConfigDir::base();
    // A socket that listens shows each call of the verb.
    let dir = support::process::private_tempdir();
    let socket = dir.path().join("s.sock");
    let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = support::process::server_url(&socket);
    let args = ["world", "list", "--config", conf.path().to_str().unwrap()];
    let output = support::mu_async(&[&args[..], &["--server", &url]].concat(), &[]).await;
    support::succeeded(&output);
    assert_eq!(stdout(&output), "alpha/aria\n");
    let call = listener.accept().map(drop).map_err(|error| error.kind());
    assert_eq!(call, Err(std::io::ErrorKind::WouldBlock));
}

#[tokio::test]
async fn the_id_of_the_world_in_a_script_of_the_server() {
    let game = ScriptedGame::new(Script::new().send("go\r\n"));
    let listening = game.listen().await.unwrap();
    let conf = ConfigDir::tcp_world(listening.addr().port(), "autoconnect = true\n")
        .file("scripts/global/a.lua", support::ID_SCRIPT);
    let snapshot = mu_core::world::DirSnapshot::take(conf.path()).unwrap();
    let host = mu_server::HostBuilder::new(Some(conf.path()), snapshot)
        .handler(std::sync::Arc::new(support::Go));
    let server = support::InTest::start(host);

    let lines = support::lines_at(&game, 1).await;
    let id = id_of(&server.client(), "alpha/aria").await;
    assert!(is_id(&id), "{id:?}");
    assert_eq!(lines, [id]);
}
