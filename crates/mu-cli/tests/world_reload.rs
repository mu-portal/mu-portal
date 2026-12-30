//! A reload that changes the worlds of a running server, on the binary.

use std::fs;
use std::path::Path;
use std::process::Output;

use mu_fake_server::{Listening, RefusedPort, Script, ScriptedGame};
use mu_proto::{EventKind, WorldState};
use support::process::{
    BOUND, PW, ServerBuilder, ServerProcess, Session, named, server_url, wait_until,
};
use support::{
    ConfigDir, OP_TOKEN, applied_line, connected, fake_op, game, game_file, game_gets, mu_async,
    op_table, reload, reload_lines, stderr, stdout,
};

mod support;

use support::SendText as _;

fn serving(dir: &ConfigDir) -> ServerBuilder {
    ServerBuilder::new().arg("--config").arg(dir.path())
}

/// Each world of the server with its state, in the order of the names.
async fn states(server: &ServerProcess) -> Vec<(String, WorldState)> {
    server
        .client()
        .list_worlds()
        .await
        .unwrap()
        .into_iter()
        .map(|world| {
            let state = world.state.as_known().expect("a state");
            (world.name, state)
        })
        .collect()
}

/// The state of `world`, which the server lists.
async fn state_of(server: &ServerProcess, world: &str) -> WorldState {
    let listed = states(server).await;
    let found = listed.into_iter().find(|(name, _)| name == world);
    found.expect("a listed world").1
}

fn down(world: &str) -> (String, WorldState) {
    (world.to_owned(), WorldState::WORLD_STATE_DISCONNECTED)
}

fn remove(dir: &ConfigDir, path: &str) {
    fs::remove_file(dir.path().join(path)).unwrap();
}

#[tokio::test]
async fn a_new_world_connects_or_waits() {
    let (game, listening) = game().await;
    let dir = ConfigDir::base();
    let server = serving(&dir).start().await;
    let dir = dir
        .file(
            "games/beta.toml",
            &game_file("127.0.0.1", listening.addr().port(), ""),
        )
        .file("characters/beta/ben.toml", "")
        .file("characters/beta/bryn.toml", "autoconnect = true\n");
    reload(server.socket()).await;
    connected(&game, 1).await;
    let waits = states(&server)
        .await
        .into_iter()
        .find(|(name, _)| name == "beta/ben");
    assert_eq!((waits, game.connects()), (Some(down("beta/ben")), 1));
    drop(dir);
}

#[tokio::test]
async fn a_new_world_that_cannot_connect_is_told() {
    let (game, listening) = game().await;
    let dir = ConfigDir::base();
    let server = serving(&dir).env("BRYN_PW", None::<&str>).start().await;
    let dir = dir
        .file(
            "games/beta.toml",
            &game_file("127.0.0.1", listening.addr().port(), ""),
        )
        .file(
            "characters/beta/bryn.toml",
            "autoconnect = true\n[login]\nname = \"Bryn\"\nsecret = \"env:BRYN_PW\"\n",
        );
    let output = reload(server.socket()).await;
    support::succeeded(&output);
    assert!(
        stdout(&output).contains("beta/bryn: added"),
        "{}",
        support::ended(&output)
    );
    let error = stderr(&output);
    assert!(
        error
            .lines()
            .any(|line| line.contains("beta/bryn") && line.contains("env:BRYN_PW"))
            && !error.contains("the server tries again"),
        "{error}"
    );
    assert_eq!(
        (state_of(&server, "beta/bryn").await, game.connects()),
        (WorldState::WORLD_STATE_DISCONNECTED, 0)
    );
    drop(dir);
}

/// The settings of a world whose next attempt comes 10 minutes after a failed read, so its state
/// stays the same during a test.
const LATE_ATTEMPT: &str = "[reconnect]\ninitial = 600\nmax = 600\n";

/// A `server.toml` whose fake `op` in `bin` fails each read with `network is unreachable`.
fn unreachable_store(bin: &Path) -> String {
    let op = fake_op(
        bin,
        r#"{"mode": "fail", "stderr": "network is unreachable\n"}"#,
    );
    op_table(&op, OP_TOKEN)
}

/// Asserts that stderr of a reload holds a line that names `world` and the failed store, and
/// promises more attempts.
fn promises_attempts(output: &Output, world: &str) {
    let error = stderr(output);
    assert!(
        error.lines().any(|line| line.contains(world)
            && line.contains("network is unreachable")
            && line.ends_with(", and the server tries again")),
        "{error}"
    );
}

#[tokio::test]
async fn a_new_world_whose_store_fails_is_told() {
    let bin = tempfile::tempdir().unwrap();
    let dir = ConfigDir::base().file("server.toml", &unreachable_store(bin.path()));
    let server = serving(&dir).env("OP_TOKEN", Some("tok")).start().await;
    let login = "[login]\nname = \"Bryn\"\nsecret = \"op://MUSH/bryn/password\"\n";
    let dir = dir.file("games/beta.toml", support::BASE_GAME).file(
        "characters/beta/bryn.toml",
        &format!("autoconnect = true\n{login}{LATE_ATTEMPT}"),
    );
    let output = reload(server.socket()).await;
    support::succeeded(&output);
    assert!(
        stdout(&output).contains("beta/bryn: added"),
        "{}",
        support::ended(&output)
    );
    promises_attempts(&output, "beta/bryn");
    assert_eq!(
        state_of(&server, "beta/bryn").await,
        WorldState::WORLD_STATE_RECONNECTING
    );
    drop(dir);
}

#[tokio::test]
async fn autoconnect_turned_on_with_a_store_that_fails() {
    let bin = tempfile::tempdir().unwrap();
    let login = "[login]\nname = \"Aria\"\nsecret = \"op://MUSH/aria/password\"\n";
    let character = format!("{login}{LATE_ATTEMPT}");
    let dir = ConfigDir::base()
        .file("server.toml", &unreachable_store(bin.path()))
        .file("characters/alpha/aria.toml", &character);
    let server = serving(&dir).env("OP_TOKEN", Some("tok")).start().await;
    assert_eq!(states(&server).await, [down("alpha/aria")]);
    let dir = dir.file(
        "characters/alpha/aria.toml",
        &format!("autoconnect = true\n{character}"),
    );
    let output = reload(server.socket()).await;
    support::succeeded(&output);
    promises_attempts(&output, "alpha/aria");
    assert_eq!(
        state_of(&server, "alpha/aria").await,
        WorldState::WORLD_STATE_RECONNECTING
    );
    drop(dir);
}

#[tokio::test]
async fn autoconnect_turned_on_connects() {
    let (game, listening) = game().await;
    let dir = ConfigDir::tcp_world(listening.addr().port(), "");
    let server = serving(&dir).start().await;
    let dir = dir.file("characters/alpha/aria.toml", "autoconnect = true\n");
    reload(server.socket()).await;
    connected(&game, 1).await;
    drop(dir);
}

#[tokio::test]
async fn a_hand_disconnect_stays_down() {
    let (game, listening) = game().await;
    let dir = ConfigDir::tcp_world(listening.addr().port(), "autoconnect = true\n");
    let server = serving(&dir).start().await;
    connected(&game, 1).await;
    server
        .client()
        .disconnect(&named(&server.client(), "alpha/aria").await)
        .await
        .unwrap();
    let dir = dir.file(
        "characters/alpha/aria.toml",
        "autoconnect = true\ncolumns = 72\n",
    );
    reload(server.socket()).await;
    // A reload asks for each of its connects before it answers.
    assert_eq!(
        (states(&server).await, game.connects()),
        (vec![down("alpha/aria")], 1)
    );
    drop(dir);
}

#[tokio::test]
async fn a_restart_record_gives_no_change() {
    let (game, listening) = game().await;
    let dir = ConfigDir::tcp_world(listening.addr().port(), "autoconnect = true\n");
    let server = serving(&dir)
        .env(mu_cli::restart::RESTART_ENV, Some("alpha/aria=down\n"))
        .start()
        .await;
    reload(server.socket()).await;
    assert_eq!(
        (states(&server).await, game.connects()),
        (vec![down("alpha/aria")], 0)
    );
}

#[tokio::test]
async fn a_write_applies_no_world() {
    let dir = ConfigDir::base();
    let server = serving(&dir).start().await;
    let dir = dir.file("characters/alpha/ann.toml", "");
    let url = server_url(server.socket());
    let used = mu_async(
        &[
            "layout", "use", "default", "--device", "laptop", "--server", &url,
        ],
        &[],
    )
    .await;
    assert_eq!(
        (used.status.code(), states(&server).await),
        (Some(0), vec![down("alpha/aria")]),
        "{}",
        support::ended(&used)
    );
    drop(dir);
}

#[tokio::test]
async fn a_fake_world_stays() {
    let dir = ConfigDir::empty().file("games/alpha.toml", support::BASE_GAME);
    let server = serving(&dir)
        .fake_world("alpha/aria", "ARIA_PW", PW)
        .start()
        .await;
    let dir = dir.file("characters/alpha/aria.toml", "");
    let first = reload(server.socket()).await;
    let second = reload(server.socket()).await;
    let names = |output: &std::process::Output| {
        (output.status.code(), stderr(output).contains("alpha/aria"))
    };
    let worlds: Vec<String> = states(&server)
        .await
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(
        (names(&first), names(&second), worlds),
        (
            (Some(1), true),
            (Some(1), true),
            vec!["alpha/aria".to_owned()]
        )
    );
    drop(dir);
}

#[tokio::test]
async fn a_bad_character_file_keeps_its_connection() {
    let (game, listening) = game().await;
    let dir = ConfigDir::tcp_world(listening.addr().port(), "");
    let server = serving(&dir).start().await;
    let dir = dir.file("characters/alpha/aria.toml", "port = 0\n");
    let reloaded = reload(server.socket()).await;
    assert_eq!(
        reloaded.status.code(),
        Some(1),
        "{}",
        support::ended(&reloaded)
    );
    server
        .client()
        .connect(&named(&server.client(), "alpha/aria").await)
        .await
        .unwrap();
    connected(&game, 1).await;
    drop(dir);
}

#[tokio::test]
async fn the_watch_tells_each_change_of_the_list() {
    let (_game, listening) = game().await;
    let port = listening.addr().port();
    let dir = ConfigDir::tcp_world(port, "autoconnect = true\n");
    let mut session = Session::start(serving(&dir)).await;
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
    let socket = session.server.socket().to_path_buf();
    let mut watch = session.client.watch_config().await.unwrap();
    let mut changes = async || {
        wait_until(BOUND, "message of the watch", watch.next())
            .await
            .unwrap()
            .expect("an open watch")
            .list_changes
    };
    let start = changes().await;

    let dir = dir
        .file("games/beta.toml", &game_file("127.0.0.1", port, ""))
        .file("characters/beta/bryn.toml", "");
    reload(&socket).await;
    let added = changes().await;

    // A connected world leaves only when it disconnects.
    remove(&dir, "characters/alpha/aria.toml");
    reload(&socket).await;
    session
        .client
        .disconnect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    let left = changes().await;

    let dir = dir.file("characters/beta/bryn.toml", "line_break = \"%n\"\n");
    reload(&socket).await;
    let line_break = changes().await;

    assert!(
        start < added && added < left && left < line_break,
        "{start} {added} {left} {line_break}"
    );
    drop(dir);
}

/// The prefix of a quote that `ListWorlds` gives for `alpha/aria`.
async fn prefix(server: &ServerProcess) -> String {
    let worlds = server.client().list_worlds().await.unwrap();
    let world = worlds.iter().find(|world| world.name == "alpha/aria");
    let quote = world.expect("a world").quote.as_option();
    quote.expect("the quote values").prefix.clone()
}

/// The table `quote` of a game file with the prefix `prefix`.
fn quote_prefix(prefix: &str) -> String {
    format!("[quote]\nprefix = \"{prefix}\"\n")
}

#[tokio::test]
async fn new_values_after_a_reload() {
    let game = |prefix| game_file("127.0.0.1", 4201, &quote_prefix(prefix));
    let dir = ConfigDir::tcp_world(4201, "").file("games/alpha.toml", &game("say "));
    let server = serving(&dir).start().await;
    let before = prefix(&server).await;
    // The reload answers before the session of the world publishes its new values. That publish
    // is a change of the list.
    let mut watch = server.client().watch_config().await.unwrap();
    let mut changes = async || {
        wait_until(BOUND, "message of the watch", watch.next())
            .await
            .unwrap()
            .expect("an open watch")
            .list_changes
    };
    let start = changes().await;
    let dir = dir.file("games/alpha.toml", &game("pose "));
    reload(server.socket()).await;
    while changes().await == start {}
    assert_eq!(
        (before.as_str(), prefix(&server).await.as_str()),
        ("say ", "pose ")
    );
    drop(dir);
}

#[tokio::test]
async fn a_client_learns_the_new_header() {
    let game = |header| {
        let quote = format!("[quote]\nheader = \"{header}\"\n");
        game_file("127.0.0.1", 4201, &quote)
    };
    let dir = ConfigDir::tcp_world(4201, "").file("games/alpha.toml", &game("replay starts"));
    let server = serving(&dir).start().await;
    let header = async || {
        let worlds = server.client().list_worlds().await.unwrap();
        let world = worlds.into_iter().find(|world| world.name == "alpha/aria");
        let quote = world.expect("a world").quote.into_option();
        quote.expect("the quote values").header
    };
    let before = header().await;
    let mut watch = server.client().watch_config().await.unwrap();
    let mut changes = async || {
        wait_until(BOUND, "message of the watch", watch.next())
            .await
            .unwrap()
            .expect("an open watch")
            .list_changes
    };
    let start = changes().await;
    let dir = dir.file("games/alpha.toml", &game("scene starts"));
    reload(server.socket()).await;
    while changes().await == start {}
    assert_eq!(
        (before.as_str(), header().await.as_str()),
        ("replay starts", "scene starts")
    );
    drop(dir);
}

#[tokio::test]
async fn a_client_learns_the_new_prefix() {
    let (game, listening) = game().await;
    let port = listening.addr().port();
    let file = |prefix| game_file("127.0.0.1", port, &quote_prefix(prefix));
    let dir =
        ConfigDir::tcp_world(port, "autoconnect = true\n").file("games/alpha.toml", &file("say "));
    let mut session = Session::start(serving(&dir)).await;
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
    let mut watch = session.client.watch_config().await.unwrap();
    let mut changes = async || {
        wait_until(BOUND, "message of the watch", watch.next())
            .await
            .unwrap()
            .expect("an open watch")
            .list_changes
    };
    let start = changes().await;

    let dir = dir.file("games/alpha.toml", &file("pose "));
    reload(session.server.socket()).await;
    let after = changes().await;

    assert!(start < after, "{start} {after}");
    assert_eq!(prefix(&session.server).await, "pose ");
    assert_eq!(
        states(&session.server).await,
        [("alpha/aria".to_owned(), CONNECTED)]
    );
    assert_eq!(game.connects(), 1);
    drop(dir);
}

#[tokio::test]
async fn each_kind_of_change_prints_once() {
    let dir = ConfigDir::base().file("characters/alpha/ann.toml", "");
    let server = serving(&dir).start().await;
    let dir = dir
        .file("characters/alpha/aria.toml", "columns = 72\n")
        .file("characters/alpha/amy.toml", "");
    remove(&dir, "characters/alpha/ann.toml");
    let first = reload_lines(server.socket()).await;
    let second = reload_lines(server.socket()).await;
    assert_eq!(
        (first, second),
        (
            vec![
                "alpha/amy: added".to_owned(),
                "alpha/ann: removed".to_owned(),
                "alpha/aria: changed, applied".to_owned(),
            ],
            Vec::<String>::new()
        )
    );
}

/// The lines of a reload after `change`, for `alpha/aria` with the character file `character`,
/// once it reached `state`.
async fn lines_after(
    state: WorldState,
    character: &str,
    change: impl FnOnce(ConfigDir, u16) -> ConfigDir,
) -> Vec<String> {
    let (_game, listening) = game().await;
    // Nothing listens on a refused port, so the world waits to reconnect. The next attempt is far
    // away, so the world still waits when the reload reads its state.
    let waits = state == WorldState::WORLD_STATE_RECONNECTING;
    let slow = if waits {
        "[reconnect]\ninitial = 600\nmax = 600\n"
    } else {
        ""
    };
    let refused = waits.then(|| RefusedPort::new().unwrap());
    let port = refused
        .as_ref()
        .map_or_else(|| listening.addr().port(), RefusedPort::port);
    let dir = ConfigDir::tcp_world(port, &format!("{character}{slow}"));
    let server = serving(&dir).start().await;
    let reached = async {
        while states(&server).await[0].1 != state {
            tokio::task::yield_now().await;
        }
    };
    wait_until(BOUND, "the state of the world", reached).await;
    let dir = change(dir, port);
    let lines = reload_lines(server.socket()).await;
    drop((listening, refused, dir));
    lines
}

/// The game file of a game on `host` and the port after `port`.
fn moved(dir: ConfigDir, host: &str, port: u16, more: &str) -> ConfigDir {
    let port = port.wrapping_add(1);
    dir.file("games/alpha.toml", &game_file(host, port, more))
}

const CONNECTED: WorldState = WorldState::WORLD_STATE_CONNECTED;

#[tokio::test]
async fn a_connected_world_with_a_new_host_and_port() {
    let lines = lines_after(CONNECTED, ON, |dir, port| moved(dir, "localhost", port, "")).await;
    assert_eq!(
        lines,
        ["alpha/aria: changed, host and port apply at the next connect"]
    );
}

#[tokio::test]
async fn a_connected_world_with_a_new_port_and_a_new_line_break() {
    let lines = lines_after(CONNECTED, ON, |dir, port| {
        moved(dir, "127.0.0.1", port, "line_break = \"%n\"\n")
    })
    .await;
    assert_eq!(
        lines,
        ["alpha/aria: changed, applied, port applies at the next connect"]
    );
}

#[tokio::test]
async fn each_field_that_can_wait() {
    let lines = lines_after(CONNECTED, ON, |dir, port| {
        moved(dir, "localhost", port, "[tls]\nenabled = true\n").file(
            "characters/alpha/aria.toml",
            "autoconnect = true\n[login]\nname = \"Ann\"\nsecret = \"env:MU_TEST_PW\"\n",
        )
    })
    .await;
    // The type has a script that sees the login name.
    assert_eq!(
        lines,
        [
            applied_line(WORLD).as_str(),
            "alpha/aria: changed, host, port, tls and login apply at the next connect"
        ]
    );
}

#[tokio::test]
async fn a_disconnected_world_with_a_new_port() {
    let state = WorldState::WORLD_STATE_DISCONNECTED;
    let lines = lines_after(state, "", |dir, port| moved(dir, "127.0.0.1", port, "")).await;
    assert_eq!(lines, ["alpha/aria: changed, applied"]);
}

#[tokio::test]
async fn a_world_that_waits_to_reconnect_with_a_new_port() {
    let state = WorldState::WORLD_STATE_RECONNECTING;
    let lines = lines_after(state, ON, |dir, port| moved(dir, "127.0.0.1", port, "")).await;
    assert_eq!(lines, ["alpha/aria: changed, applied"]);
}

#[tokio::test]
async fn a_connecting_world_with_a_new_port() {
    // The fake game speaks no TLS and says nothing, so the handshake of the connect stays open.
    let state = WorldState::WORLD_STATE_CONNECTING;
    let character = "autoconnect = true\n[tls]\nenabled = true\n";
    let lines = lines_after(state, character, |dir, port| {
        moved(dir, "127.0.0.1", port, "")
    })
    .await;
    assert_eq!(
        lines,
        ["alpha/aria: changed, port applies at the next connect"]
    );
}

#[tokio::test]
async fn a_connected_removal_prints_that_it_stays() {
    let (_game, listening) = game().await;
    // Nothing listens on a refused port, so that world waits to reconnect.
    let closed = RefusedPort::new().unwrap();
    let dir = ConfigDir::tcp_world(listening.addr().port(), "autoconnect = true\n")
        .file(
            "games/beta.toml",
            &game_file("127.0.0.1", closed.port(), ""),
        )
        .file("characters/beta/bryn.toml", "autoconnect = true\n");
    let mut session = Session::start(serving(&dir)).await;
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
    session
        .kind("beta/bryn", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    remove(&dir, "characters/alpha/aria.toml");
    remove(&dir, "characters/beta/bryn.toml");
    assert_eq!(
        reload_lines(session.server.socket()).await,
        [
            "alpha/aria: removed, stays until it disconnects",
            "beta/bryn: removed",
        ]
    );
}

#[tokio::test]
async fn a_comment_is_no_change() {
    let dir = ConfigDir::base();
    let server = serving(&dir).start().await;
    let dir = dir.file("characters/alpha/aria.toml", "# a note\n");
    assert_eq!(reload_lines(server.socket()).await, Vec::<String>::new());
    drop(dir);
}

#[tokio::test]
async fn a_moved_value_is_no_change() {
    let dir = ConfigDir::base().file("characters/alpha/aria.toml", "columns = 72\n");
    let server = serving(&dir).start().await;
    let dir = dir
        .file(
            "games/alpha.toml",
            &format!("{}columns = 72\n", support::BASE_GAME),
        )
        .file("characters/alpha/aria.toml", "");
    assert_eq!(reload_lines(server.socket()).await, Vec::<String>::new());
    drop(dir);
}

/// The revision of the configuration of a client, and whether a notice names the bad port of
/// `alpha/aria`.
async fn noticed(server: &ServerProcess) -> (String, bool) {
    let reply = server
        .client()
        .client_config("tui", "linux", "laptop")
        .await
        .unwrap();
    let names = reply.notices.iter().any(|notice| {
        notice.text.contains("characters/alpha/aria.toml") && notice.text.contains("port")
    });
    (reply.revision, names)
}

#[tokio::test]
async fn a_later_client_gets_the_world_notice() {
    let dir = ConfigDir::base();
    let server = serving(&dir).start().await;
    let dir = dir.file("characters/alpha/aria.toml", "port = 0\n");
    reload(server.socket()).await;
    let after_reload = noticed(&server).await.1;
    // A write reads the directory again, and keeps the notices of the worlds.
    server
        .client()
        .use_layout("laptop", "default", None)
        .await
        .unwrap();
    assert_eq!((after_reload, noticed(&server).await.1), (true, true));
    drop(dir);
}

/// A count of list changes names a list only with the instance that counted it, so the watch
/// names the instance that the status reports.
#[tokio::test]
async fn the_watch_names_the_instance_of_the_server() {
    let dir = ConfigDir::base();
    let server = serving(&dir).start().await;
    let mut watch = server.client().watch_config().await.unwrap();
    let first = wait_until(BOUND, "message of the watch", watch.next())
        .await
        .unwrap()
        .expect("an open watch");
    let status = server.client().server_status().await.unwrap();
    assert_eq!(first.instance_id, status.instance_id);
    assert_ne!(first.instance_id, "");
}

#[tokio::test]
async fn an_attached_client_gets_the_world_notice() {
    let dir = ConfigDir::base();
    let server = serving(&dir).start().await;
    let mut watch = server.client().watch_config().await.unwrap();
    let mut hash = async || {
        wait_until(BOUND, "message of the watch", watch.next())
            .await
            .unwrap()
            .expect("an open watch")
            .store_hash
    };
    let start = (hash().await, noticed(&server).await);

    let dir = dir.file("characters/alpha/aria.toml", "port = 0\n");
    reload(server.socket()).await;
    let bad = (hash().await, noticed(&server).await);

    let dir = dir.file("characters/alpha/aria.toml", "");
    reload(server.socket()).await;
    let good = (hash().await, noticed(&server).await);

    assert!(
        bad.0 != start.0
            && bad.1.0 != start.1.0
            && bad.1.1
            && good.0 != bad.0
            && good.1.0 != bad.1.0
            && !good.1.1,
        "{start:?} {bad:?} {good:?}"
    );
    drop(dir);
}

#[tokio::test]
async fn a_world_write_leaves_the_other_worlds() {
    let dir = ConfigDir::base();
    let server = serving(&dir).start().await;
    remove(&dir, "characters/alpha/aria.toml");
    let url = server_url(server.socket());
    let added = mu_async(
        &[
            "world",
            "add",
            "beta/bryn",
            "--host",
            "b.example.org",
            "--port",
            "4000",
            "--type",
            "tinymux",
            "--server",
            &url,
        ],
        &[],
    )
    .await;
    assert_eq!(
        (added.status.code(), states(&server).await),
        (Some(0), vec![down("alpha/aria"), down("beta/bryn")]),
        "{}",
        support::ended(&added)
    );
}

const WORLD: &str = "alpha/aria";

/// A script that adds `text` to the end of each line of input.
fn adds(text: &str) -> String {
    format!("mu.on_input(function(line) return line .. '{text}' end)")
}

/// A script that adds the count of its calls to the end of each line of input.
const COUNTS: &str = "local count = 0
mu.on_input(function(line) count = count + 1 return line .. count end)";

/// A script with a syntax error on its line 2.
const BAD: &str = "local x = 1\nmu.on_input(function(line";

const A: &str = "scripts/global/a.lua";

const ON: &str = "autoconnect = true\n";

/// A connected `alpha/aria` on a fake game, with `scripts/global/a.lua` of `script`.
async fn connected_with(script: &str) -> (ScriptedGame, Listening, ConfigDir, ServerProcess) {
    let (game, listening) = game().await;
    let dir = ConfigDir::tcp_world(listening.addr().port(), ON).file(A, script);
    let server = serving(&dir).start().await;
    server.up(WORLD).await;
    (game, listening, dir, server)
}

/// Disconnects `alpha/aria` and connects it again, to the connection `count` of `game`.
async fn reconnect(server: &ServerProcess, game: &ScriptedGame, count: usize) {
    server
        .client()
        .disconnect(&named(&server.client(), WORLD).await)
        .await
        .unwrap();
    server
        .client()
        .connect(&named(&server.client(), WORLD).await)
        .await
        .unwrap();
    connected(game, count).await;
    server.up(WORLD).await;
}

/// The texts of the script errors of `alpha/aria` in `events`.
fn script_errors(events: &[mu_proto::Event]) -> Vec<&str> {
    events
        .iter()
        .filter(|event| event.world == WORLD && event.kind == EventKind::EVENT_KIND_SCRIPT_ERROR)
        .map(|event| event.text.as_str())
        .collect()
}

/// The texts of the script errors of `alpha/aria` up to its event with the text `text`.
async fn script_errors_until(server: ServerProcess, text: &str) -> Vec<String> {
    let mut session = Session::on(server);
    session
        .until(text, |event| event.world == WORLD && event.text == text)
        .await;
    let errors = script_errors(session.seen()).into_iter();
    errors.map(str::to_owned).collect()
}

#[tokio::test]
async fn a_changed_script_with_no_reconnect() {
    let (game, _listening, dir, server) = connected_with(&adds("!")).await;
    let dir = dir.file(A, &adds("?"));
    reload(server.socket()).await;
    assert_eq!(game_gets(&server.client(), &game, WORLD, "hi").await, "hi?");
    assert_eq!(game.connects(), 1);
    drop(dir);
}

#[tokio::test]
async fn a_new_script_and_a_removed_script() {
    let (game, _listening, dir, server) = connected_with(&adds("!")).await;
    remove(&dir, A);
    let dir = dir.file("scripts/global/b.lua", &adds("?"));
    reload(server.socket()).await;
    assert_eq!(game_gets(&server.client(), &game, WORLD, "hi").await, "hi?");
    drop(dir);
}

#[tokio::test]
async fn a_reload_with_no_change_of_a_script_keeps_the_state() {
    let (game, _listening, dir, server) = connected_with(COUNTS).await;
    assert_eq!(game_gets(&server.client(), &game, WORLD, "x").await, "x1");
    let dir = dir.file("characters/alpha/aria.toml", &format!("{ON}# a comment\n"));
    reload(server.socket()).await;
    assert_eq!(game_gets(&server.client(), &game, WORLD, "x").await, "x2");
    drop(dir);
}

#[tokio::test]
async fn a_changed_script_starts_with_a_new_state() {
    let (game, _listening, dir, server) = connected_with(COUNTS).await;
    assert_eq!(game_gets(&server.client(), &game, WORLD, "x").await, "x1");
    let dir = dir.file(A, &format!("-- a comment\n{COUNTS}"));
    reload(server.socket()).await;
    assert_eq!(game_gets(&server.client(), &game, WORLD, "x").await, "x1");
    drop(dir);
}

#[tokio::test]
async fn a_world_that_is_not_connected() {
    let (game, listening) = game().await;
    let dir = ConfigDir::tcp_world(listening.addr().port(), "").file(A, &adds("!"));
    let server = serving(&dir).start().await;
    let dir = dir.file(A, &adds("?"));
    reload(server.socket()).await;
    server
        .client()
        .connect(&named(&server.client(), WORLD).await)
        .await
        .unwrap();
    server.up(WORLD).await;
    assert_eq!(game_gets(&server.client(), &game, WORLD, "hi").await, "hi?");
    drop(dir);
}

/// The character file of a connected `alpha/aria` with a changed field.
fn changed_field() -> String {
    format!("{ON}columns = 72\n")
}

#[tokio::test]
async fn a_changed_script_beside_a_changed_field_after_a_reconnect() {
    let (game, _listening, dir, server) = connected_with(&adds("!")).await;
    let dir = dir
        .file(A, &adds("?"))
        .file("characters/alpha/aria.toml", &changed_field());
    reload(server.socket()).await;
    reconnect(&server, &game, 2).await;
    assert_eq!(game_gets(&server.client(), &game, WORLD, "hi").await, "hi?");
    drop(dir);
}

#[tokio::test]
async fn a_syntax_error_in_a_changed_script() {
    let (game, _listening, dir, server) = connected_with(&adds("!")).await;
    let dir = dir.file(A, BAD);
    reload(server.socket()).await;
    assert_eq!(game_gets(&server.client(), &game, WORLD, "hi").await, "hi!");
    let errors = script_errors_until(server, "hi!").await;
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].starts_with("scripts/global/a.lua:2: "),
        "{errors:?}"
    );
    drop(dir);
}

#[tokio::test]
async fn a_good_change_beside_a_bad_one() {
    let (game, _listening, dir, server) = connected_with(&adds("!")).await;
    let dir = dir.file("scripts/global/b.lua", &adds("."));
    reload(server.socket()).await;
    let dir = dir.file(A, &adds("?")).file("scripts/global/b.lua", BAD);
    reload(server.socket()).await;
    assert_eq!(
        game_gets(&server.client(), &game, WORLD, "hi").await,
        "hi!."
    );
    drop(dir);
}

#[tokio::test]
async fn the_script_loads_again_after_a_fix() {
    let (game, _listening, dir, server) = connected_with(&adds("!")).await;
    let dir = dir.file(A, BAD);
    reload(server.socket()).await;
    let dir = dir.file(A, &adds("?"));
    reload(server.socket()).await;
    assert_eq!(game_gets(&server.client(), &game, WORLD, "hi").await, "hi?");
    drop(dir);
}

#[tokio::test]
async fn a_bad_script_beside_a_changed_field_after_a_reconnect() {
    let (game, _listening, dir, server) = connected_with(&adds("!")).await;
    let dir = dir
        .file(A, BAD)
        .file("characters/alpha/aria.toml", &changed_field());
    reload(server.socket()).await;
    reconnect(&server, &game, 2).await;
    assert_eq!(game_gets(&server.client(), &game, WORLD, "hi").await, "hi!");
    drop(dir);
}

#[tokio::test]
async fn a_new_port_beside_a_changed_script() {
    let (game_a, _listening, dir, server) = connected_with(&adds("!")).await;
    let (game_b, listening_b) = game().await;
    let dir = dir
        .file(
            "games/alpha.toml",
            &game_file("127.0.0.1", listening_b.addr().port(), ""),
        )
        .file(A, &adds("?"));
    reload(server.socket()).await;
    assert_eq!(
        game_gets(&server.client(), &game_a, WORLD, "hi").await,
        "hi?"
    );
    assert_eq!(game_b.connects(), 0);
    drop(dir);
}

#[tokio::test]
async fn a_changed_script() {
    let dir = ConfigDir::base().file(A, &adds("!"));
    let server = serving(&dir).start().await;
    let dir = dir.file(A, &adds("?"));
    assert_eq!(
        reload_lines(server.socket()).await,
        [applied_line(WORLD).as_str()]
    );
    drop(dir);
}

#[tokio::test]
async fn a_script_and_a_field() {
    let dir = ConfigDir::base().file(A, &adds("!"));
    let server = serving(&dir).start().await;
    let dir = dir
        .file(A, &adds("?"))
        .file("characters/alpha/aria.toml", "columns = 72\n");
    let changed = "alpha/aria: changed, applied";
    assert_eq!(
        reload_lines(server.socket()).await,
        [applied_line(WORLD).as_str(), changed]
    );
    drop(dir);
}

#[tokio::test]
async fn a_changed_script_that_logs_at_its_load() {
    let (game, _listening, dir, server) = connected_with(&adds("!")).await;
    let logs = format!("print('loaded')\nmu.log.warn('new')\n{}", adds("?"));
    let dir = dir.file(A, &logs);
    assert_eq!(
        reload_lines(server.socket()).await,
        [applied_line(WORLD).as_str()]
    );
    assert_eq!(game_gets(&server.client(), &game, WORLD, "hi").await, "hi?");
    assert_eq!(script_errors_until(server, "script a: new").await.len(), 1);
    drop(dir);
}

#[tokio::test]
async fn a_bad_script_after_a_script_with_no_function() {
    let dir = ConfigDir::base().file("scripts/global/b.lua", &adds("!"));
    let server = serving(&dir).start().await;
    let dir = dir.file(A, "local x = 1").file("scripts/global/b.lua", BAD);
    let reply = server.client().reload_config().await.unwrap();
    let paths: Vec<&str> = reply.notices.iter().map(|n| n.path.as_str()).collect();
    assert_eq!(paths, ["scripts/global/b.lua"]);
    drop(dir);
}

#[tokio::test]
async fn an_add_with_a_changed_script_after_a_hand_delete() {
    let (game, _listening, dir, server) = connected_with(&adds("!")).await;
    fs::remove_file(dir.path().join("characters/alpha/aria.toml")).unwrap();
    let dir = dir.file(A, &adds("?"));
    let url = server_url(server.socket());
    let output = mu_async(&["world", "add", WORLD, "--server", url.as_str()], &[]).await;
    support::succeeded(&output);
    assert_eq!(game_gets(&server.client(), &game, WORLD, "hi").await, "hi?");
    drop(dir);
}

#[tokio::test]
async fn a_world_back_with_a_changed_script_after_a_remove() {
    let script = "scripts/characters/alpha/aria/a.lua";
    let dir = ConfigDir::base().file(script, &adds("!"));
    let server = serving(&dir).start().await;
    let character = fs::read_to_string(dir.path().join("characters/alpha/aria.toml")).unwrap();
    server
        .client()
        .remove_world(&named(&server.client(), WORLD).await)
        .await
        .unwrap();
    let dir = dir
        .file("characters/alpha/aria.toml", &character)
        .file(script, BAD);
    let (status, lines, errors) = reloaded(&server).await;
    assert_eq!((status, lines.as_str()), (Some(1), "alpha/aria: added\n"));
    assert_eq!(errors.len(), 1, "{errors:?}");
    drop(dir);
}

/// The status, the stdout and the lines of the stderr of a reload on `server`.
async fn reloaded(server: &ServerProcess) -> (Option<i32>, String, Vec<String>) {
    let output = reload(server.socket()).await;
    let errors = stderr(&output).lines().map(str::to_owned).collect();
    (output.status.code(), stdout(&output), errors)
}

#[tokio::test]
async fn a_syntax_error_in_a_script() {
    let script = "scripts/characters/alpha/aria/a.lua";
    let dir = ConfigDir::base().file(script, &adds("!"));
    let server = serving(&dir).start().await;
    let dir = dir
        .file(script, BAD)
        .file("games/beta.toml", support::BASE_GAME)
        .file("characters/beta/bryn.toml", "");
    let (status, lines, errors) = reloaded(&server).await;
    assert_eq!((status, lines.as_str()), (Some(1), "beta/bryn: added\n"));
    assert_eq!(errors.len(), 1, "{errors:?}");
    let named = format!("alpha/aria: {script}:2: ");
    assert!(errors[0].contains(&named), "{errors:?}");
    drop(dir);
}

#[tokio::test]
async fn a_new_world_with_a_script_that_does_not_load() {
    let script = "scripts/characters/alpha/amy/a.lua";
    let dir = ConfigDir::base();
    let server = serving(&dir).start().await;
    let dir = dir.file("characters/alpha/amy.toml", "").file(script, BAD);
    let (status, lines, errors) = reloaded(&server).await;
    assert_eq!((status, lines.as_str()), (Some(1), "alpha/amy: added\n"));
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].contains(&format!("alpha/amy: {script}:2: ")),
        "{errors:?}"
    );
    drop(dir);
}

/// A server of `dir` with the fake world `alpha/aria`, after the greeting of the world.
async fn fake_session(dir: &ConfigDir) -> Session {
    let builder = serving(dir).fake_world(WORLD, "ARIA_PW", PW);
    let mut session = Session::start(builder).await;
    session.welcome(WORLD).await;
    session
}

#[tokio::test]
async fn a_syntax_error_beside_a_good_script() {
    let dir = ConfigDir::empty()
        .file("scripts/global/bad.lua", "mu.on_input(function(line")
        .file("scripts/global/good.lua", &adds("!"));
    let mut session = fake_session(&dir).await;
    session.client.send_text(WORLD, "hi").await.unwrap();
    session.line(WORLD, "You say, \"hi!\"").await;
    let errors = script_errors(session.seen());
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].starts_with("scripts/global/bad.lua:1: "),
        "{errors:?}"
    );
}

#[tokio::test]
async fn a_fake_world_with_a_script() {
    let dir = ConfigDir::empty().file(A, &adds("!"));
    let mut session = fake_session(&dir).await;
    session.client.send_text(WORLD, "hi").await.unwrap();
    session.line(WORLD, "You say, \"hi!\"").await;
}

/// The echo events of the source system with the text of a swap, of `world`, in `events`.
fn system_lines<'a>(events: &'a [mu_proto::Event], world: &str) -> Vec<&'a mu_proto::Event> {
    events
        .iter()
        .filter(|event| {
            event.world == world
                && event.kind == EventKind::EVENT_KIND_ECHO
                && event.source == mu_proto::Source::SOURCE_SYSTEM
                && event.text == "scripts changed, applied"
        })
        .collect()
}

/// Every event of the server up to the event of `world` with the text `text`.
async fn events_until(server: ServerProcess, world: &str, text: &str) -> Vec<mu_proto::Event> {
    let mut session = Session::on(server);
    session
        .until(text, |event| event.world == world && event.text == text)
        .await;
    session.seen().to_vec()
}

#[tokio::test]
async fn a_reload_that_swaps_the_scripts_records_a_system_line() {
    let (game, _listening, dir, server) = connected_with(&adds("!")).await;
    let dir = dir.file(A, &adds("?"));
    reload(server.socket()).await;
    assert_eq!(game_gets(&server.client(), &game, WORLD, "hi").await, "hi?");
    let events = events_until(server, WORLD, "hi?").await;
    assert_eq!(system_lines(&events, WORLD).len(), 1, "{events:?}");
    drop(dir);
}

#[tokio::test]
async fn a_reload_with_no_change_of_a_script_records_no_system_line() {
    let (game, _listening, dir, server) = connected_with(&adds("!")).await;
    let dir = dir.file("characters/alpha/aria.toml", &format!("{ON}# a comment\n"));
    reload(server.socket()).await;
    assert_eq!(game_gets(&server.client(), &game, WORLD, "hi").await, "hi!");
    let events = events_until(server, WORLD, "hi!").await;
    assert_eq!(system_lines(&events, WORLD).len(), 0, "{events:?}");
    drop(dir);
}

#[tokio::test]
async fn a_reload_that_adds_a_world_records_no_system_line() {
    let (_game, _listening, dir, server) = connected_with(&adds("!")).await;
    let (_game_b, listening_b) = game().await;
    let dir = dir
        .file(
            "games/beta.toml",
            &game_file("127.0.0.1", listening_b.addr().port(), ""),
        )
        .file("characters/beta/ben.toml", ON);
    reload(server.socket()).await;
    server.up("beta/ben").await;
    server.client().send_text("beta/ben", "hi").await.unwrap();
    let events = events_until(server, "beta/ben", "hi!").await;
    assert_eq!(system_lines(&events, "beta/ben").len(), 0, "{events:?}");
    drop(dir);
}

/// The name commands of `alpha/aria`.
async fn name_commands(server: &ServerProcess) -> Vec<String> {
    server.client().list_worlds().await.unwrap()[0]
        .name_commands
        .clone()
}

#[tokio::test]
async fn the_name_commands_of_an_open_session() {
    let (_game, listening) = game().await;
    let dir = ConfigDir::tcp_world(
        listening.addr().port(),
        "autoconnect = true\n[names]\ncommands = [\"page\"]\n",
    );
    let server = serving(&dir).start().await;
    server.up(WORLD).await;
    let mut watch = server.client().watch_config().await.unwrap();
    let mut changes = async || {
        wait_until(BOUND, "message of the watch", watch.next())
            .await
            .unwrap()
            .expect("an open watch")
            .list_changes
    };
    let start = changes().await;
    let dir = dir.file(
        "characters/alpha/aria.toml",
        "autoconnect = true\n[names]\ncommands = [\"tell\"]\n",
    );
    reload(server.socket()).await;
    let mut last = start;
    while last == start {
        last = changes().await;
    }
    assert_eq!(name_commands(&server).await, ["tell"]);
    drop(dir);
}

#[tokio::test]
async fn a_new_pattern_reads_old_events() {
    let game = ScriptedGame::new(Script::new().send(b"Bob beeps you.\r\n"));
    let listening = game.listen().await.unwrap();
    let dir = ConfigDir::tcp_world(listening.addr().port(), "autoconnect = true\n");
    let mut session = Session::start(serving(&dir)).await;
    let before = session.line("alpha/aria", "Bob beeps you.").await;
    let dir = dir.file(
        "characters/alpha/aria.toml",
        "autoconnect = true\n[names]\npatterns = ['^(\\w+) beeps you']\n",
    );
    reload(session.server.socket()).await;
    reconnect(&session.server, &game, 2).await;
    let after = Session::on(session.server)
        .line("alpha/aria", "Bob beeps you.")
        .await;
    assert_eq!(
        (
            before.seq == after.seq,
            before.player_names,
            after.player_names
        ),
        (true, vec![], vec!["Bob".to_owned()])
    );
    drop(dir);
}
