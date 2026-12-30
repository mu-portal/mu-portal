//! `mu world add` and `mu world remove` on the binary, with a real server.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};
use std::sync::Arc;

use connectrpc::ErrorCode;
use mu_core::Secret;
use mu_core::world::DirSnapshot;
use mu_fake_server::{Script, ScriptedGame};
use mu_proto::{EventKind, WorldState};
use mu_server::HostBuilder;
use mu_server::secrets::keychain::{Keychain, KeychainError, MemoryKeychain, NewItem};
use mu_server::secrets::{OnePasswordSettings, SecretRouter, StoreKind};
use support::process::{
    BOUND, PW, PtyClient, PtyVerb, Raw, Reaper, ServerBuilder, ServerProcess, Session, named,
    private_tempdir, refusal, server_url, wait_until,
};
use support::{
    ConfigDir, InTest, game_file, mu_async, mu_command, mu_with, reload, stderr, stdout,
};

mod support;

use support::SendText as _;

/// The game flags of a new game on `mux.example.org:4201` of the type `tinymux`.
const NEW_GAME: &[&str] = &[
    "--host",
    "mux.example.org",
    "--port",
    "4201",
    "--type",
    "tinymux",
];

fn serving(dir: &Path) -> ServerBuilder {
    ServerBuilder::new().arg("--config").arg(dir)
}

/// Runs `mu world <args> --server <socket of server>`.
async fn world(server: &ServerProcess, args: &[&str]) -> Output {
    let url = server_url(server.socket());
    let mut all = vec!["world"];
    all.extend(args);
    all.extend(["--server", url.as_str()]);
    mu_async(&all, &[]).await
}

/// Runs `mu world add <world>` with `flags` on the server.
async fn add(server: &ServerProcess, name: &str, flags: &[&str]) -> Output {
    let mut args = vec!["add", name];
    args.extend(flags);
    world(server, &args).await
}

/// The names of the worlds of the server, in order.
async fn names(server: &ServerProcess) -> Vec<String> {
    server
        .client()
        .list_worlds()
        .await
        .unwrap()
        .into_iter()
        .map(|world| world.name)
        .collect()
}

fn read(dir: &Path, path: &str) -> String {
    fs::read_to_string(dir.join(path)).unwrap()
}

fn exists(dir: &Path, path: &str) -> bool {
    fs::symlink_metadata(dir.join(path)).is_ok()
}

/// `mu world show <world>` on the files of `dir`, with no server.
fn show(dir: &Path, name: &str) -> String {
    let output = mu_with(
        &["world", "show", name, "--config", dir.to_str().unwrap()],
        &[],
    );
    support::succeeded(&output);
    stdout(&output)
}

/// Asserts that `output` exited with `code` and that stderr names each of `names`.
fn exits_naming(output: &Output, code: i32, names: &[&str]) {
    let error = stderr(output);
    assert_eq!(
        output.status.code(),
        Some(code),
        "stderr: {error}\n{}",
        support::ended(output)
    );
    for name in names {
        assert!(error.contains(name), "stderr names {name}: {error}");
    }
}

fn ok(output: &Output) {
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}\n{}",
        stderr(output),
        support::ended(output)
    );
}

/// Sets the mode of `path` to 0500, and fails the test if that mode does not keep a write out, as
/// for root.
fn read_only(path: &Path) {
    fs::set_permissions(path, fs::Permissions::from_mode(0o500)).unwrap();
    let probe = path.join("probe");
    let refused = fs::write(&probe, "").is_err();
    let _ = fs::remove_file(probe);
    assert!(
        refused,
        "the mode 0500 does not keep this user out: run the tests as a user that is not root"
    );
}

#[tokio::test]
async fn a_world_on_a_new_game() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let output = add(
        &server,
        "alpha/aria",
        &[
            "--host",
            "mux.example.org",
            "--port",
            "4201",
            "--tls",
            "--type",
            "tinymux",
            "--login-name",
            "Aria",
            "--secret",
            "env:ARIA_PW",
        ],
    )
    .await;
    ok(&output);
    assert_eq!(
        stdout(&output),
        "games/alpha.toml\ncharacters/alpha/aria.toml\nalpha/aria: added\n"
    );
    let shown = show(dir.path(), "alpha/aria");
    for line in [
        "host = \"mux.example.org\" # games/alpha.toml",
        "port = 4201 # games/alpha.toml",
        "enabled = true # games/alpha.toml",
        "name = \"Aria\" # characters/alpha/aria.toml",
        "secret = \"env:ARIA_PW\" # characters/alpha/aria.toml",
    ] {
        assert!(shown.contains(line), "{line} in {shown}");
    }
    assert!(read(dir.path(), "games/alpha.toml").contains("extends = \"tinymux\""));
}

#[tokio::test]
async fn a_world_with_no_login() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    ok(&add(&server, "alpha/aria", NEW_GAME).await);
    assert!(!show(dir.path(), "alpha/aria").contains("[login]"));
}

#[tokio::test]
async fn a_new_game_with_tls_off() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let mut flags = NEW_GAME.to_vec();
    flags.push("--tls=false");
    ok(&add(&server, "alpha/aria", &flags).await);
    assert!(
        read(dir.path(), "games/alpha.toml").contains("[tls]\nenabled = false"),
        "{}",
        read(dir.path(), "games/alpha.toml")
    );
}

#[tokio::test]
async fn an_add_after_a_hand_delete() {
    // The deleted file holds a login and the add writes none, so the values differ. The world is
    // not connected, so the add reports `added`.
    let dir = ConfigDir::base().file(
        "characters/alpha/aria.toml",
        "[login]\nname = \"Aria\"\nsecret = \"env:ARIA_PW\"\n",
    );
    let server = serving(dir.path()).start().await;
    fs::remove_file(dir.path().join("characters/alpha/aria.toml")).unwrap();
    let output = add(&server, "alpha/aria", &[]).await;
    ok(&output);
    assert_eq!(
        stdout(&output),
        "characters/alpha/aria.toml\nalpha/aria: added\n"
    );
}

#[tokio::test]
async fn the_new_world_joins_the_list() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let flags = [
        "--host",
        "b.example.org",
        "--port",
        "4000",
        "--type",
        "tinymux",
    ];
    ok(&add(&server, "beta/bryn", &flags).await);
    let worlds = server.client().list_worlds().await.unwrap();
    let states: Vec<(String, Option<WorldState>)> = worlds
        .into_iter()
        .map(|world| (world.name, world.state.as_known()))
        .collect();
    assert_eq!(
        states,
        [
            (
                "alpha/aria".to_owned(),
                Some(WorldState::WORLD_STATE_DISCONNECTED)
            ),
            (
                "beta/bryn".to_owned(),
                Some(WorldState::WORLD_STATE_DISCONNECTED)
            ),
        ]
    );
}

#[tokio::test]
async fn a_second_character_on_a_game() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let output = add(&server, "alpha/ann", &[]).await;
    ok(&output);
    assert_eq!(
        (
            stdout(&output),
            read(dir.path(), "games/alpha.toml"),
            names(&server).await
        ),
        (
            "characters/alpha/ann.toml\nalpha/ann: added\n".to_owned(),
            support::BASE_GAME.to_owned(),
            vec!["alpha/ann".to_owned(), "alpha/aria".to_owned()]
        )
    );
}

#[tokio::test]
async fn a_game_flag_with_the_same_value() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let flags = ["--host", "mux.example.org", "--port", "4201"];
    ok(&add(&server, "alpha/ann", &flags).await);
    assert_eq!(read(dir.path(), "games/alpha.toml"), support::BASE_GAME);
}

#[tokio::test]
async fn a_game_flag_with_another_value() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let output = add(&server, "alpha/ann", &["--port", "4202"]).await;
    exits_naming(&output, 1, &["games/alpha.toml", "port"]);
    assert!(!exists(dir.path(), "characters/alpha/ann.toml"));
}

#[tokio::test]
async fn a_type_flag_with_another_value() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let output = add(&server, "alpha/ann", &["--type", "evennia"]).await;
    exits_naming(&output, 1, &["games/alpha.toml", "extends"]);
    assert!(!exists(dir.path(), "characters/alpha/ann.toml"));
}

#[tokio::test]
async fn a_flag_that_equals_a_value_from_a_type() {
    let game = "extends = \"secure\"\nhost = \"mux.example.org\"\nport = 4201\n";
    let dir = ConfigDir::empty()
        .file("types/secure.toml", "extends = \"tinymux\"\n")
        .file("global.toml", "[tls]\nenabled = true\n")
        .file("games/alpha.toml", game)
        .file("characters/alpha/aria.toml", "");
    let server = serving(dir.path()).start().await;
    ok(&add(&server, "alpha/ann", &["--tls"]).await);
    assert_eq!(read(dir.path(), "games/alpha.toml"), game);
}

#[tokio::test]
async fn a_bad_port_writes_nothing() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let flags = [
        "--host",
        "mux.example.org",
        "--port",
        "0",
        "--type",
        "tinymux",
    ];
    let output = add(&server, "alpha/aria", &flags).await;
    exits_naming(&output, 1, &["games/alpha.toml", "port"]);
    assert!(!exists(dir.path(), "games") && !exists(dir.path(), "characters"));
}

#[tokio::test]
async fn a_new_game_with_no_type_writes_nothing() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let flags = ["--host", "mux.example.org", "--port", "4201"];
    let output = add(&server, "alpha/aria", &flags).await;
    exits_naming(&output, 1, &["--type", "tinymux"]);
    assert!(!exists(dir.path(), "games"));
}

#[tokio::test]
async fn a_refused_add_makes_no_directory() {
    let root = tempfile::tempdir().unwrap();
    let conf = root.path().join("conf");
    let server = serving(&conf).start().await;
    let flags = [
        "--host",
        "mux.example.org",
        "--port",
        "0",
        "--type",
        "tinymux",
    ];
    let output = add(&server, "alpha/aria", &flags).await;
    exits_naming(&output, 1, &[]);
    assert!(!conf.exists());
}

#[tokio::test]
async fn a_line_break_in_the_login_name() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let mut flags = NEW_GAME.to_vec();
    flags.extend(["--login-name", "Aria\nconnect x", "--secret", "env:ARIA_PW"]);
    let output = add(&server, "alpha/aria", &flags).await;
    exits_naming(&output, 1, &["characters/alpha/aria.toml", "login.name"]);
    assert!(!exists(dir.path(), "games/alpha.toml"));
}

#[tokio::test]
async fn a_new_game_with_no_host_writes_nothing() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let flags = ["--port", "4201", "--type", "tinymux"];
    let output = add(&server, "alpha/aria", &flags).await;
    exits_naming(&output, 1, &["alpha/aria", "host"]);
    assert!(!exists(dir.path(), "games/alpha.toml"));
}

#[tokio::test]
async fn an_unknown_type_writes_nothing() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let flags = [
        "--host",
        "mux.example.org",
        "--port",
        "4201",
        "--type",
        "nope",
    ];
    let output = add(&server, "alpha/aria", &flags).await;
    exits_naming(&output, 1, &["nope"]);
    assert!(!exists(dir.path(), "games/alpha.toml"));
}

#[tokio::test]
async fn a_bad_global_file_writes_nothing() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let dir = dir.file("global.toml", "columns = \"wide\"\n");
    let output = add(&server, "alpha/aria", NEW_GAME).await;
    exits_naming(&output, 1, &["global.toml", "columns"]);
    assert!(!exists(dir.path(), "games/alpha.toml"));
}

#[tokio::test]
async fn a_bad_name_is_a_usage_error() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    for name in ["Alpha/aria", "alpha"] {
        let output = add(&server, name, NEW_GAME).await;
        exits_naming(&output, 2, &[name]);
    }
    assert!(!exists(dir.path(), "games") && !exists(dir.path(), "characters"));
}

#[tokio::test]
async fn a_character_file_that_exists_is_refused() {
    let dir = ConfigDir::base().file("characters/alpha/aria.toml", "columns = 72\n");
    let server = serving(dir.path()).start().await;
    let output = add(&server, "alpha/aria", &[]).await;
    exits_naming(&output, 1, &["alpha/aria"]);
    assert_eq!(
        read(dir.path(), "characters/alpha/aria.toml"),
        "columns = 72\n"
    );
}

#[tokio::test]
async fn a_character_file_in_another_case_is_refused() {
    let dir = ConfigDir::empty().file("games/alpha.toml", support::BASE_GAME);
    let server = serving(dir.path()).start().await;
    // The hand edit comes after the start, which refuses the name `Aria`.
    let dir = dir.file("characters/alpha/Aria.toml", "columns = 72\n");
    if !exists(dir.path(), "characters/alpha/aria.toml") {
        // This file system tells case apart, so the two names are two files and the check does
        // not apply.
        return;
    }
    let output = add(&server, "alpha/aria", &[]).await;
    exits_naming(&output, 1, &["characters/alpha/aria.toml"]);
    assert_eq!(
        read(dir.path(), "characters/alpha/Aria.toml"),
        "columns = 72\n"
    );
}

#[tokio::test]
async fn an_add_of_a_fake_world_is_refused() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path())
        .fake_world("alpha/aria", "PW", PW)
        .start()
        .await;
    let output = add(&server, "alpha/aria", NEW_GAME).await;
    exits_naming(&output, 1, &["alpha/aria"]);
    assert!(!exists(dir.path(), "games/alpha.toml"));
}

#[tokio::test]
async fn a_password_as_the_secret_is_not_printed() {
    let mut flags = NEW_GAME.to_vec();
    flags.extend(["--login-name", "Aria", "--secret", "hunter2"]);
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let output = add(&server, "alpha/aria", &flags).await;
    exits_naming(&output, 2, &["--secret", "Usage: mu world add"]);
    assert!(!stderr(&output).contains("hunter2") && !stdout(&output).contains("hunter2"));
}

#[tokio::test]
async fn a_password_with_two_hyphens_is_not_printed() {
    let mut flags = NEW_GAME.to_vec();
    flags.extend(["--login-name", "Aria", "--secret", "--hunter2"]);
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let output = add(&server, "alpha/aria", &flags).await;
    exits_naming(&output, 2, &["--secret", "Usage: mu world add"]);
    assert!(!stderr(&output).contains("hunter2") && !stdout(&output).contains("hunter2"));
}

#[tokio::test]
async fn a_secret_with_no_name_is_a_usage_error() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let mut flags = NEW_GAME.to_vec();
    flags.extend(["--secret", "env:ARIA_PW"]);
    let output = add(&server, "alpha/aria", &flags).await;
    exits_naming(&output, 2, &["--login-name"]);
}

#[tokio::test]
async fn the_secret_is_not_read() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path())
        .env("MU_TEST_UNSET_PW", None::<&str>)
        .start()
        .await;
    let mut flags = NEW_GAME.to_vec();
    flags.extend(["--login-name", "Aria", "--secret", "env:MU_TEST_UNSET_PW"]);
    ok(&add(&server, "alpha/aria", &flags).await);
}

#[tokio::test]
async fn a_character_directory_that_refuses_the_write() {
    let dir = ConfigDir::empty();
    fs::create_dir_all(dir.path().join("characters/alpha")).unwrap();
    let locked = dir.path().join("characters/alpha");
    read_only(&locked);
    let server = serving(dir.path()).start().await;
    let output = add(&server, "alpha/aria", NEW_GAME).await;
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    exits_naming(&output, 1, &["characters/alpha/aria.toml"]);
    assert!(!exists(dir.path(), "games/alpha.toml"));
}

#[tokio::test]
async fn remove_a_disconnected_world() {
    let dir = ConfigDir::base().file("characters/alpha/ann.toml", "");
    let server = serving(dir.path()).start().await;
    let output = world(&server, &["remove", "alpha/aria"]).await;
    ok(&output);
    assert_eq!(
        (
            stdout(&output),
            exists(dir.path(), "characters/alpha/aria.toml"),
            exists(dir.path(), "games/alpha.toml"),
            names(&server).await
        ),
        (
            "alpha/aria: removed\n".to_owned(),
            false,
            true,
            vec!["alpha/ann".to_owned()]
        )
    );
}

#[tokio::test]
async fn remove_a_connected_world() {
    let game = ScriptedGame::new(Script::new().wait_for("bye").close());
    let listening = game.listen().await.unwrap();
    let dir = ConfigDir::tcp_world(listening.addr().port(), "autoconnect = true\n");
    let mut session = Session::start(serving(dir.path())).await;
    let connected = session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
    let output = world(&session.server, &["remove", "alpha/aria"]).await;
    ok(&output);
    assert_eq!(
        stdout(&output),
        "alpha/aria: removed, stays until it disconnects\n"
    );
    session.client.send_text("alpha/aria", "bye").await.unwrap();
    session
        .kind(
            "alpha/aria",
            EventKind::EVENT_KIND_DISCONNECTED,
            connected.seq,
        )
        .await;
    wait_until(BOUND, "the removal of alpha/aria", async {
        while !names(&session.server).await.is_empty() {
            tokio::task::yield_now().await;
        }
    })
    .await;
    session.no_connect_after("alpha/aria", connected.seq).await;
    assert_eq!(game.connects(), 1);
}

#[tokio::test]
async fn remove_the_last_character_of_a_game() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    ok(&world(&server, &["remove", "alpha/aria"]).await);
    assert_eq!(read(dir.path(), "games/alpha.toml"), support::BASE_GAME);
}

#[tokio::test]
async fn remove_a_linked_character_file() {
    let root = tempfile::tempdir().unwrap();
    let shared = root.path().join("shared/aria.toml");
    fs::create_dir_all(shared.parent().unwrap()).unwrap();
    fs::write(&shared, "columns = 72\n").unwrap();
    let dir = ConfigDir::at(root.path(), "conf").file("games/alpha.toml", support::BASE_GAME);
    fs::create_dir_all(dir.path().join("characters/alpha")).unwrap();
    std::os::unix::fs::symlink(&shared, dir.path().join("characters/alpha/aria.toml")).unwrap();
    let server = serving(dir.path()).start().await;
    ok(&world(&server, &["remove", "alpha/aria"]).await);
    assert_eq!(
        (
            exists(dir.path(), "characters/alpha/aria.toml"),
            fs::read_to_string(&shared).unwrap()
        ),
        (false, "columns = 72\n".to_owned())
    );
}

/// Whether `mu world list` reads the files of `dir` with no error.
fn lists(dir: &Path) -> bool {
    let output = mu_with(&["world", "list", "--config", dir.to_str().unwrap()], &[]);
    output.status.success()
}

#[tokio::test]
async fn remove_a_world_with_scripts() {
    let scripts = "scripts/characters/alpha/aria";
    let dir = ConfigDir::base()
        .file(&format!("{scripts}/a.lua"), "")
        .file("scripts/characters/alpha/ann/a.lua", "")
        .file("characters/alpha/ann.toml", "");
    let server = serving(dir.path()).start().await;
    ok(&world(&server, &["remove", "alpha/aria"]).await);
    assert_eq!(
        (
            exists(dir.path(), scripts),
            exists(dir.path(), "scripts/characters/alpha/ann/a.lua"),
            lists(dir.path())
        ),
        (false, true, true)
    );
}

#[tokio::test]
async fn remove_a_linked_scripts_directory() {
    let root = tempfile::tempdir().unwrap();
    let shared = root.path().join("shared/aria/a.lua");
    fs::create_dir_all(shared.parent().unwrap()).unwrap();
    fs::write(&shared, "").unwrap();
    let dir = ConfigDir::at(root.path(), "conf")
        .file("games/alpha.toml", support::BASE_GAME)
        .file("characters/alpha/aria.toml", "");
    let scripts = dir.path().join("scripts/characters/alpha");
    fs::create_dir_all(&scripts).unwrap();
    std::os::unix::fs::symlink(shared.parent().unwrap(), scripts.join("aria")).unwrap();
    let server = serving(dir.path()).start().await;
    ok(&world(&server, &["remove", "alpha/aria"]).await);
    assert_eq!(
        (
            exists(dir.path(), "scripts/characters/alpha/aria"),
            shared.exists()
        ),
        (false, true)
    );
}

#[tokio::test]
async fn remove_an_unknown_world() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let output = world(&server, &["remove", "alpha/nobody"]).await;
    exits_naming(
        &output,
        1,
        &["alpha/nobody: the server lists no world of this name"],
    );
}

#[tokio::test]
async fn remove_a_fake_world() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path())
        .fake_world("alpha/aria", "PW", PW)
        .start()
        .await;
    let output = world(&server, &["remove", "alpha/aria"]).await;
    exits_naming(&output, 1, &["alpha/aria"]);
    assert_eq!(names(&server).await, ["alpha/aria"]);
}

/// Writes the good files of `beta/bryn` by hand.
fn by_hand(dir: ConfigDir) -> ConfigDir {
    dir.file(
        "games/beta.toml",
        "extends = \"tinymux\"\nhost = \"b.example.org\"\nport = 4000\n",
    )
    .file("characters/beta/bryn.toml", "")
}

#[tokio::test]
async fn another_new_file_waits_for_the_reload() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let dir = by_hand(dir);
    let flags = [
        "--host",
        "g.example.org",
        "--port",
        "4000",
        "--type",
        "tinymux",
    ];
    ok(&add(&server, "gamma/gil", &flags).await);
    assert_eq!(names(&server).await, ["alpha/aria", "gamma/gil"]);
    ok(&reload(server.socket()).await);
    assert_eq!(
        names(&server).await,
        ["alpha/aria", "beta/bryn", "gamma/gil"]
    );
    drop(dir);
}

#[tokio::test]
async fn a_remove_leaves_the_other_new_files() {
    let dir = ConfigDir::base().file("characters/alpha/ann.toml", "");
    let server = serving(dir.path()).start().await;
    let dir = by_hand(dir);
    ok(&world(&server, &["remove", "alpha/aria"]).await);
    assert_eq!(names(&server).await, ["alpha/ann"]);
    ok(&reload(server.socket()).await);
    assert_eq!(names(&server).await, ["alpha/ann", "beta/bryn"]);
    drop(dir);
}

#[tokio::test]
async fn no_server_listens() {
    let root = private_tempdir();
    let conf = root.path().join("conf");
    fs::create_dir_all(&conf).unwrap();
    let run = root.path().join("run");
    let socket = run.join("s.sock");
    let _reaper = Reaper(run.join("server.log"));
    let url = server_url(&socket);
    let mut args = vec!["world", "add", "alpha/aria", "--server", url.as_str()];
    args.extend(NEW_GAME);
    let output = mu_async(&args, &[("MU_CONFIG", Some(conf.to_str().unwrap()))]).await;
    ok(&output);
    assert!(exists(&conf, "characters/alpha/aria.toml"));
    let listed: Vec<String> = mu_client::PortalClient::unix(&socket)
        .list_worlds()
        .await
        .unwrap()
        .into_iter()
        .map(|world| world.name)
        .collect();
    assert_eq!(listed, ["alpha/aria"]);
}

#[tokio::test]
async fn a_missing_directory_is_made() {
    let root = tempfile::tempdir().unwrap();
    let conf = root.path().join("conf");
    let server = serving(&conf).start().await;
    ok(&add(&server, "alpha/aria", NEW_GAME).await);
    assert!(exists(&conf, "characters/alpha/aria.toml"));
}

#[tokio::test]
async fn no_directory_is_refused() {
    let server = ServerBuilder::new()
        .env("MU_CONFIG", None::<&str>)
        .env("XDG_CONFIG_HOME", None::<&str>)
        .env("HOME", Some(""))
        .start()
        .await;
    let output = add(&server, "alpha/aria", NEW_GAME).await;
    exits_naming(&output, 1, &["no configuration directory"]);
}

#[tokio::test]
async fn an_open_socket_directory_is_refused() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let socket_dir = server.socket().parent().unwrap().to_owned();
    fs::set_permissions(&socket_dir, fs::Permissions::from_mode(0o755)).unwrap();
    let output = world(&server, &["remove", "alpha/aria"]).await;
    fs::set_permissions(&socket_dir, fs::Permissions::from_mode(0o700)).unwrap();
    exits_naming(&output, 1, &[socket_dir.to_str().unwrap(), "755"]);
    assert_eq!(stdout(&output), "characters/alpha/bryn.toml\n");
    assert!(exists(dir.path(), "characters/alpha/aria.toml"));
}

#[tokio::test]
async fn a_client_sees_a_new_world() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let client = PtyClient::start(server.socket(), server.dir().path());
    client
        .wait_top("alpha/aria", |top| top.contains("alpha/aria"))
        .await;
    let flags = [
        "--host",
        "b.example.org",
        "--port",
        "4000",
        "--type",
        "tinymux",
    ];
    ok(&add(&server, "beta/bryn", &flags).await);
    client
        .wait_top("beta/bryn", |top| top.contains("beta/bryn"))
        .await;
}

#[tokio::test]
async fn a_client_loses_a_removed_world() {
    let dir = by_hand(ConfigDir::base());
    let server = serving(dir.path()).start().await;
    let client = PtyClient::start(server.socket(), server.dir().path());
    client
        .wait_top("both worlds", |top| {
            top.contains("alpha/aria") && top.contains("beta/bryn")
        })
        .await;
    ok(&world(&server, &["remove", "beta/bryn"]).await);
    client
        .wait_top("alpha/aria alone", |top| {
            top.contains("alpha/aria") && !top.contains("beta/bryn")
        })
        .await;
}

#[tokio::test]
async fn remove_a_world_before_its_reload() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let dir = by_hand(dir);
    let output = world(&server, &["remove", "beta/bryn"]).await;
    exits_naming(
        &output,
        1,
        &["beta/bryn: the server lists no world of this name"],
    );
    assert!(exists(dir.path(), "characters/beta/bryn.toml"));
}

// A mu verb finds the id for a typed name

#[tokio::test]
async fn a_character_file_that_the_server_does_not_list() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let dir = dir.file("characters/alpha/bad.toml", "port = 0\n");
    reload(server.socket()).await;
    let output = world(&server, &["remove", "alpha/bad"]).await;
    exits_naming(
        &output,
        1,
        &["alpha/bad: the server lists no world of this name"],
    );
    assert!(exists(dir.path(), "characters/alpha/bad.toml"));
}

#[tokio::test]
async fn a_password_for_a_name_that_the_server_does_not_list() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let url = server_url(server.socket());
    let args = ["world", "password-set", "alpha/nobody", "--server", &url];
    // On a terminal, the verb asks for a password with a prompt.
    let mut verb = PtyVerb::start(&args);
    let code = verb.exit_code().await;
    let shown = String::from_utf8_lossy(&verb.output()).into_owned();
    assert_eq!(code, 1, "{shown}");
    assert!(
        shown.contains("alpha/nobody: the server lists no world of this name"),
        "{shown}"
    );
    assert!(!shown.contains("password for"), "{shown}");
}

#[tokio::test]
async fn an_id_in_the_place_of_a_name() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let id = server.named("alpha/aria").await.id().to_string();
    let output = world(&server, &["remove", &id]).await;
    let text = format!("\"{id}\" is not a world name of the form <game>/<character>");
    exits_naming(&output, 2, &[&text]);
    assert_eq!(names(&server).await, ["alpha/aria"]);
}

#[tokio::test]
async fn remove_a_world_while_the_global_file_is_bad() {
    let dir = ConfigDir::base().file("characters/alpha/ann.toml", "");
    let server = serving(dir.path()).start().await;
    let dir = dir.file("global.toml", "columns = \"wide\"\n");
    let output = world(&server, &["remove", "alpha/aria"]).await;
    ok(&output);
    assert_eq!(
        (
            stdout(&output),
            exists(dir.path(), "characters/alpha/aria.toml"),
            names(&server).await
        ),
        (
            "alpha/aria: removed\n".to_owned(),
            false,
            vec!["alpha/ann".to_owned()]
        )
    );
}

#[tokio::test]
async fn a_file_where_a_directory_goes() {
    let dir = ConfigDir::empty().file("characters/alpha", "");
    let server = serving(dir.path()).start().await;
    let output = add(&server, "alpha/aria", NEW_GAME).await;
    exits_naming(&output, 1, &["characters/alpha"]);
    assert!(!exists(dir.path(), "games"));
}

#[tokio::test]
async fn an_add_over_a_connected_world_after_a_hand_delete() {
    let game = ScriptedGame::new(Script::new().wait_for("bye").close());
    let listening = game.listen().await.unwrap();
    let dir = ConfigDir::tcp_world(listening.addr().port(), "autoconnect = true\n");
    let mut session = Session::start(serving(dir.path())).await;
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
    fs::remove_file(dir.path().join("characters/alpha/aria.toml")).unwrap();
    let output = add(&session.server, "alpha/aria", &[]).await;
    ok(&output);
    assert_eq!(
        stdout(&output),
        "characters/alpha/aria.toml\nalpha/aria: changed, applied\n"
    );
}

#[tokio::test]
async fn an_add_over_a_waiting_world_with_a_new_port() {
    // Nothing listens on the port, and the next attempt is far away, so the world waits.
    let more = "autoconnect = true\n[reconnect]\ninitial = 600\nmax = 600\n";
    let dir = ConfigDir::empty()
        .file("games/alpha.toml", &game_file("127.0.0.1", 1, more))
        .file("characters/alpha/aria.toml", "");
    let server = serving(dir.path()).start().await;
    let waiting = async {
        while server.client().list_worlds().await.unwrap()[0].state
            != WorldState::WORLD_STATE_RECONNECTING
        {
            tokio::task::yield_now().await;
        }
    };
    wait_until(BOUND, "the wait to reconnect", waiting).await;
    fs::remove_file(dir.path().join("characters/alpha/aria.toml")).unwrap();
    let dir = dir.file("games/alpha.toml", &game_file("127.0.0.1", 2, more));
    let output = add(&server, "alpha/aria", &[]).await;
    ok(&output);
    assert_eq!(
        stdout(&output),
        "characters/alpha/aria.toml\nalpha/aria: changed, applied\n"
    );
    drop(dir);
}

#[tokio::test]
async fn remove_a_world_after_a_hand_delete() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    fs::remove_file(dir.path().join("characters/alpha/aria.toml")).unwrap();
    let output = world(&server, &["remove", "alpha/aria"]).await;
    ok(&output);
    assert_eq!(
        (stdout(&output), names(&server).await),
        ("alpha/aria: removed\n".to_owned(), Vec::<String>::new())
    );
}

#[tokio::test]
async fn a_remove_that_cannot_read_the_directory_again() {
    let dir = ConfigDir::base().file("characters/alpha/ann.toml", "");
    let server = serving(dir.path()).start().await;
    // Mode 0300 lets the server reach the character file, but not list the directory.
    let hidden = dir.path().to_path_buf();
    fs::set_permissions(&hidden, fs::Permissions::from_mode(0o300)).unwrap();
    let unlisted = fs::read_dir(&hidden).is_err();
    let output = world(&server, &["remove", "alpha/aria"]).await;
    fs::set_permissions(&hidden, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(unlisted, "mode 0300 keeps no listing out, as for root");
    exits_naming(
        &output,
        1,
        &["could not read the configuration directory again"],
    );
    assert_eq!(stdout(&output), "alpha/aria: removed\n");
}

/// A Keychain that takes the list permission from `dir` when it stores, which an add does
/// between its checks and its write. So the write of the add works, and the read after it fails.
struct Unlisting {
    dir: PathBuf,
    items: MemoryKeychain,
}

impl Keychain for Unlisting {
    fn get(&self, service: &str, account: &str) -> Result<Secret, KeychainError> {
        self.items.get(service, account)
    }

    fn set(&self, service: &str, account: &str, item: &NewItem<'_>) -> Result<(), KeychainError> {
        fs::set_permissions(&self.dir, fs::Permissions::from_mode(0o300)).unwrap();
        self.items.set(service, account, item)
    }

    fn delete(&self, service: &str, account: &str) -> Result<(), KeychainError> {
        self.items.delete(service, account)
    }

    fn names(&self, service: &str) -> Result<Vec<String>, KeychainError> {
        self.items.names(service)
    }
}

#[tokio::test]
async fn an_add_that_cannot_read_the_directory_again() {
    let dir = ConfigDir::base();
    let keychain = Arc::new(Unlisting {
        dir: dir.path().to_path_buf(),
        items: MemoryKeychain::default(),
    });
    let secrets = SecretRouter::new(Some(keychain), OnePasswordSettings::default())
        .unwrap()
        .with_store(Some(StoreKind::Keychain));
    let snapshot = DirSnapshot::take(dir.path()).unwrap();
    let server =
        InTest::start(HostBuilder::new(Some(dir.path()), snapshot).secrets(Arc::new(secrets)));
    let output = world_stdin(
        server.socket(),
        &["add", "alpha/bryn", "--login-name", "Bryn"],
        "s3cret-pw\n",
    )
    .await;
    let unlisted = fs::read_dir(dir.path()).is_err();
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o755)).unwrap();
    assert!(
        unlisted,
        "mode 0300 keeps no listing out, as for root: {output:?}"
    );
    exits_naming(
        &output,
        1,
        &[
            "the files hold the world, but the server could not read the configuration directory again",
        ],
    );
    assert_eq!(stdout(&output), "characters/alpha/bryn.toml\n");
    assert!(exists(dir.path(), "characters/alpha/bryn.toml"));
}

#[tokio::test]
async fn an_add_after_a_remove_of_a_connected_world() {
    let game = ScriptedGame::new(Script::new().wait_for("bye").close());
    let listening = game.listen().await.unwrap();
    let dir = ConfigDir::tcp_world(listening.addr().port(), "autoconnect = true\n");
    let mut session = Session::start(serving(dir.path())).await;
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
    ok(&world(&session.server, &["remove", "alpha/aria"]).await);
    let output = add(&session.server, "alpha/aria", &[]).await;
    ok(&output);
    assert_eq!(
        stdout(&output),
        "characters/alpha/aria.toml\nalpha/aria: changed, applied\n"
    );
}

#[tokio::test]
async fn a_refusal_names_only_its_own_world() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    // Bad files written by hand after the start. The error of aria names `alpha/a` as a part.
    fs::create_dir_all(dir.path().join("characters/alpha")).unwrap();
    fs::create_dir_all(dir.path().join("types")).unwrap();
    fs::write(dir.path().join("characters/alpha/aria.toml"), "port = 0\n").unwrap();
    fs::write(dir.path().join("types/broken.toml"), "port = 0\n").unwrap();
    let output = add(&server, "alpha/a", &["--port", "4201", "--type", "tinymux"]).await;
    exits_naming(&output, 1, &["alpha/a", "host"]);
    assert!(!stderr(&output).contains("aria"), "{}", stderr(&output));
    let flags = ["--host", "mux.example.org", "--type", "broken"];
    let output = add(&server, "alpha/a", &flags).await;
    exits_naming(&output, 1, &["types/broken.toml: port"]);
}

#[tokio::test]
async fn remove_a_directory_at_the_character_path() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let path = dir.path().join("characters/alpha/aria.toml");
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    let output = world(&server, &["remove", "alpha/aria"]).await;
    exits_naming(
        &output,
        1,
        &["characters/alpha/aria.toml is a directory, not a character file"],
    );
    assert!(!stderr(&output).contains("no configured world"));
    assert!(path.is_dir());
}

#[tokio::test]
async fn the_api_refuses_a_bad_id() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let request = mu_proto::RemoveWorldRequest {
        world_id: "Alpha/Aria".to_owned(),
        ..Default::default()
    };
    let raw = Raw::on(server.socket());
    let (code, message) = refusal(raw.world.remove_world(request).await);
    assert_eq!(code, ErrorCode::InvalidArgument);
    assert!(message.contains("world_id"), "{message}");
}

#[tokio::test]
async fn a_world_verb_takes_the_server_variable() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let url = server_url(server.socket());
    let args = ["world", "remove", "alpha/aria"];
    let output = mu_async(&args, &[("MU_SERVER", Some(url.as_str()))]).await;
    ok(&output);
    assert_eq!(stdout(&output), "alpha/aria: removed\n");
}

#[tokio::test]
async fn an_add_with_the_same_values_after_a_remove_of_a_connected_world() {
    let game = ScriptedGame::new(Script::new().wait_for("bye").close());
    let listening = game.listen().await.unwrap();
    let dir = ConfigDir::tcp_world(listening.addr().port(), "");
    let mut session = Session::start(serving(dir.path())).await;
    session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
    ok(&world(&session.server, &["remove", "alpha/aria"]).await);
    let output = add(&session.server, "alpha/aria", &[]).await;
    ok(&output);
    assert_eq!(
        stdout(&output),
        "characters/alpha/aria.toml\nalpha/aria: added\n"
    );
}

#[tokio::test]
async fn an_add_with_the_same_values_after_a_reload_of_a_connected_world() {
    let game = ScriptedGame::new(Script::new().wait_for("bye").close());
    let listening = game.listen().await.unwrap();
    let dir = ConfigDir::tcp_world(listening.addr().port(), "");
    let mut session = Session::start(serving(dir.path())).await;
    session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
    fs::remove_file(dir.path().join("characters/alpha/aria.toml")).unwrap();
    ok(&reload(session.server.socket()).await);
    let output = add(&session.server, "alpha/aria", &[]).await;
    ok(&output);
    assert_eq!(
        stdout(&output),
        "characters/alpha/aria.toml\nalpha/aria: added\n"
    );
}

#[tokio::test]
async fn a_remove_after_a_hand_recreate_of_a_leaving_world() {
    let game = ScriptedGame::new(Script::new().wait_for("bye").close());
    let listening = game.listen().await.unwrap();
    let dir = ConfigDir::tcp_world(listening.addr().port(), "");
    let mut session = Session::start(serving(dir.path())).await;
    session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
    let file = dir.path().join("characters/alpha/aria.toml");
    let text = fs::read_to_string(&file).unwrap();
    ok(&world(&session.server, &["remove", "alpha/aria"]).await);
    fs::write(&file, text).unwrap();
    let output = world(&session.server, &["remove", "alpha/aria"]).await;
    ok(&output);
    assert_eq!(
        stdout(&output),
        "alpha/aria: removed, stays until it disconnects\n"
    );
}

#[tokio::test]
async fn a_refusal_names_the_type_file_of_an_existing_game() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    // Bad files written by hand after the start. The error of aria names `alpha/a` as a part.
    for (path, text) in [
        (
            "games/alpha.toml",
            "extends = \"broken\"\nhost = \"mux.example.org\"\n",
        ),
        ("types/broken.toml", "port = 0\n"),
        ("characters/alpha/aria.toml", "port = 0\n"),
    ] {
        let path = dir.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let output = add(&server, "alpha/a", &[]).await;
    exits_naming(&output, 1, &["types/broken.toml: port"]);
    assert!(!stderr(&output).contains("aria"), "{}", stderr(&output));
    assert!(!dir.path().join("characters/alpha/a.toml").exists());
}

/// The flags of an add of `alpha/aria` on a new game, with the login name `Aria` and no
/// `--secret`.
fn aria_login() -> Vec<&'static str> {
    let mut flags = NEW_GAME.to_vec();
    flags.extend(["--login-name", "Aria"]);
    flags
}

/// Runs `mu world <args> --server <socket>` with stdin of exactly `input`.
async fn world_stdin(socket: &Path, args: &[&str], input: &str) -> Output {
    use tokio::io::AsyncWriteExt as _;

    let url = server_url(socket);
    let mut all = vec!["world"];
    all.extend(args);
    all.extend(["--server", url.as_str()]);
    let mut command = tokio::process::Command::from(mu_command(&all, &[]));
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(input.as_bytes()).await.unwrap();
    drop(stdin);
    child.wait_with_output().await.unwrap()
}

/// Runs `mu world add <world>` with `flags` on the server, with stdin of exactly `input`.
async fn add_stdin(server: &ServerProcess, name: &str, flags: &[&str], input: &str) -> Output {
    let mut args = vec!["add", name];
    args.extend(flags);
    world_stdin(server.socket(), &args, input).await
}

/// Asserts that the server of `session` reads `reference` as `value`. A new world
/// `<game>/aria` with that secret logs in to a fake game, which answers only the login line
/// that holds the value.
async fn reads(session: &mut Session, game: &str, reference: &str, value: &str) {
    let login = format!("connect Aria {value}\r\n");
    let fake = ScriptedGame::new(Script::new().wait_for(&login).send("welcome\r\n"));
    let listening = fake.listen().await.unwrap();
    let port = listening.addr().port().to_string();
    let name = format!("{game}/aria");
    let flags = [
        "--host",
        "127.0.0.1",
        "--port",
        &port,
        "--tls=false",
        "--type",
        "tinymux",
        "--login-name",
        "Aria",
        "--secret",
        reference,
    ];
    ok(&add(&session.server, &name, &flags).await);
    session
        .client
        .connect(&named(&session.client, &name).await)
        .await
        .unwrap();
    session.line(&name, "welcome").await;
}

/// Asserts that the server cannot read `reference`.
async fn reads_nothing(server: &ServerProcess, reference: &str) {
    let error = server.client().check_secret(reference).await.unwrap_err();
    assert!(error.message().contains(reference), "{}", error.message());
}

#[tokio::test]
async fn a_1password_reference() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let mut flags = aria_login();
    flags.extend(["--secret", "op://MUSH/aria/password"]);
    ok(&add(&server, "alpha/aria", &flags).await);
    let character = read(dir.path(), "characters/alpha/aria.toml");
    assert!(
        character.contains("secret = \"op://MUSH/aria/password\""),
        "{character}"
    );
}

#[tokio::test]
async fn a_secret_of_the_server_is_refused() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let mut flags = aria_login();
    flags.extend(["--secret", "keychain:mu-server/op-service-account"]);
    let output = add(&server, "alpha/aria", &flags).await;
    assert_ne!(output.status.code(), Some(0));
    assert!(stderr(&output).contains("mu-server"), "{}", stderr(&output));
    assert!(!exists(dir.path(), "characters/alpha/aria.toml"));
}

#[tokio::test]
async fn a_password_on_stdin() {
    let dir = ConfigDir::empty();
    let mut session = Session::start(serving(dir.path())).await;
    ok(&add_stdin(&session.server, "alpha/aria", &aria_login(), "s3cret-pw\n").await);
    let character = read(dir.path(), "characters/alpha/aria.toml");
    assert!(
        character.contains("secret = \"keychain:mu/alpha/aria\""),
        "{character}"
    );
    reads(
        &mut session,
        "reader",
        "keychain:mu/alpha/aria",
        "s3cret-pw",
    )
    .await;
}

/// Starts `mu world add alpha/aria` with a login and no `--secret` in a pseudo-terminal.
fn add_on_a_terminal(server: &ServerProcess) -> PtyVerb {
    let url = server_url(server.socket());
    let mut args = vec!["world", "add", "alpha/aria"];
    args.extend(aria_login());
    args.extend(["--server", url.as_str()]);
    PtyVerb::start(&args)
}

#[tokio::test]
async fn two_answers_on_a_terminal() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let mut verb = add_on_a_terminal(&server);
    verb.answer("password for alpha/aria: ", "s3cret-pw").await;
    verb.answer("password again: ", "s3cret-pw").await;
    verb.wait_text("alpha/aria: added").await;
    assert_eq!(verb.exit_code().await, 0);
    let shown = String::from_utf8_lossy(&verb.output()).into_owned();
    assert!(!shown.contains("s3cret-pw"), "{shown}");
    assert!(read(dir.path(), "characters/alpha/aria.toml").contains("keychain:mu/alpha/aria"));
}

#[tokio::test]
async fn two_answers_that_differ() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let mut verb = add_on_a_terminal(&server);
    verb.answer("password for alpha/aria: ", "s3cret-pw").await;
    verb.answer("password again: ", "s3cret-px").await;
    assert_eq!(verb.exit_code().await, 1);
    assert!(!exists(dir.path(), "characters/alpha/aria.toml"));
}

#[tokio::test]
async fn two_empty_answers() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let mut verb = add_on_a_terminal(&server);
    verb.answer("password for alpha/aria: ", "").await;
    verb.answer("password again: ", "").await;
    assert_eq!(verb.exit_code().await, 1);
    let output = String::from_utf8_lossy(&verb.output()).into_owned();
    assert!(output.contains("no password was typed"), "{output}");
    assert!(!output.contains("stdin"), "{output}");
    assert!(!exists(dir.path(), "characters/alpha/aria.toml"));
}

#[tokio::test]
async fn empty_stdin() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let output = add_stdin(&server, "alpha/aria", &aria_login(), "").await;
    exits_naming(&output, 2, &["--secret"]);
    assert!(!exists(dir.path(), "characters/alpha/aria.toml"));
}

// macOS always has the Keychain, so only a server on another system can have no store. A verb
// that asked would wait for the terminal and not exit.
#[cfg(not(target_os = "macos"))]
#[tokio::test]
async fn a_server_with_no_store() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path())
        .env("MU_KEYCHAIN", None::<&str>)
        .start()
        .await;
    let mut verb = add_on_a_terminal(&server);
    assert_eq!(verb.exit_code().await, 1);
    verb.wait_text("[secrets].store").await;
    let shown = String::from_utf8_lossy(&verb.output()).into_owned();
    assert!(shown.contains("--secret"), "{shown}");
    assert!(!shown.contains("password for"), "{shown}");
    assert!(!exists(dir.path(), "characters/alpha/aria.toml"));
}

#[tokio::test]
async fn a_world_that_does_not_resolve_stores_nothing() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let flags = [
        "--host",
        "mux.example.org",
        "--port",
        "4201",
        "--login-name",
        "Aria",
    ];
    let output = add_stdin(&server, "alpha/aria", &flags, "s3cret-pw\n").await;
    exits_naming(&output, 1, &["--type"]);
    reads_nothing(&server, "keychain:mu/alpha/aria").await;
}

#[tokio::test]
async fn a_refused_write_keeps_no_password() {
    let dir = ConfigDir::empty();
    fs::create_dir_all(dir.path().join("characters/alpha")).unwrap();
    let locked = dir.path().join("characters/alpha");
    read_only(&locked);
    let server = serving(dir.path()).start().await;
    let output = add_stdin(&server, "alpha/aria", &aria_login(), "s3cret-pw\n").await;
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    exits_naming(&output, 1, &["characters/alpha/aria.toml"]);
    reads_nothing(&server, "keychain:mu/alpha/aria").await;
}

#[tokio::test]
async fn replace_an_item() {
    let dir = ConfigDir::empty();
    let mut session = Session::start(serving(dir.path())).await;
    ok(&add_stdin(&session.server, "alpha/aria", &aria_login(), "old-pw\n").await);
    // A hand delete of the character file keeps the item of the world.
    fs::remove_file(dir.path().join("characters/alpha/aria.toml")).unwrap();
    ok(&reload(session.server.socket()).await);
    ok(&add_stdin(&session.server, "alpha/aria", &aria_login(), "new-pw\n").await);
    reads(&mut session, "reader", "keychain:mu/alpha/aria", "new-pw").await;
}

#[tokio::test]
async fn a_world_of_the_game_server() {
    let bin = tempfile::tempdir().unwrap();
    let op = bin.path().join("op");
    std::os::unix::fs::symlink(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../mu-server/tests/support/fake_op.py"
        ),
        &op,
    )
    .unwrap();
    fs::write(
        bin.path().join("op-state.json"),
        r#"{"values": {"op://MUSH/aria/password": "pw"}}"#,
    )
    .unwrap();
    let dir = ConfigDir::empty().file(
        "server.toml",
        &format!(
            "[secrets.onepassword]\nprogram = {:?}\n",
            op.to_str().unwrap()
        ),
    );
    let mut session = Session::start(serving(dir.path())).await;
    let client = session.server.client();
    client
        .set_server_secret("op-service-account", "t0ken".to_owned())
        .await
        .unwrap();
    let mut flags = NEW_GAME.to_vec();
    flags.extend(["--login-name", "Aria"]);
    let output = add_stdin(
        &session.server,
        "server/op-service-account",
        &flags,
        "s3cret-pw\n",
    )
    .await;
    ok(&output);
    // The token of the server is still the one that op gets.
    client
        .check_secret("op://MUSH/aria/password")
        .await
        .unwrap();
    let runs = fs::read_to_string(bin.path().join("op-runs.jsonl")).unwrap();
    let run: serde_json::Value = serde_json::from_str(runs.lines().last().unwrap()).unwrap();
    assert_eq!(run["env"]["OP_SERVICE_ACCOUNT_TOKEN"], "t0ken");
    reads(
        &mut session,
        "other",
        "keychain:mu/server/op-service-account",
        "s3cret-pw",
    )
    .await;
}

#[tokio::test]
async fn a_new_password() {
    let dir = ConfigDir::empty();
    let mut session = Session::start(serving(dir.path())).await;
    ok(&add_stdin(&session.server, "alpha/aria", &aria_login(), "old-pw\n").await);
    let output = world_stdin(
        session.server.socket(),
        &["password-set", "alpha/aria"],
        "new-pw\n",
    )
    .await;
    ok(&output);
    assert_eq!(stdout(&output), "alpha/aria: password changed\n");
    reads(&mut session, "reader", "keychain:mu/alpha/aria", "new-pw").await;
}

/// Runs `mu world password-set alpha/aria` with a new password on stdin, on a server of a base
/// directory whose character file is `character`.
async fn password_of(character: &str) -> Output {
    let dir = ConfigDir::base().file("characters/alpha/aria.toml", character);
    let server = serving(dir.path()).start().await;
    world_stdin(server.socket(), &["password-set", "alpha/aria"], "new-pw\n").await
}

#[tokio::test]
async fn a_password_in_a_variable() {
    let output = password_of("[login]\nname = \"Aria\"\nsecret = \"env:ARIA_PW\"\n").await;
    exits_naming(&output, 1, &["env:ARIA_PW"]);
}

#[tokio::test]
async fn a_world_with_no_login_gets_no_password() {
    let output = password_of("").await;
    exits_naming(&output, 1, &["alpha/aria", "no login"]);
}

#[tokio::test]
async fn a_keychain_item_of_another_world() {
    let output =
        password_of("[login]\nname = \"Aria\"\nsecret = \"keychain:mu/alpha/ann\"\n").await;
    exits_naming(&output, 1, &["keychain:mu/alpha/ann"]);
}

#[tokio::test]
async fn a_1password_item_with_no_service_account() {
    let output =
        password_of("[login]\nname = \"Aria\"\nsecret = \"op://MUSH/aria/password\"\n").await;
    exits_naming(
        &output,
        1,
        &[
            "op://MUSH/aria/password",
            "keychain:mu-server/op-service-account",
        ],
    );
}

#[tokio::test]
async fn remove_a_world_with_a_stored_password() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    ok(&add_stdin(&server, "alpha/aria", &aria_login(), "s3cret-pw\n").await);
    ok(&world(&server, &["remove", "alpha/aria"]).await);
    reads_nothing(&server, "keychain:mu/alpha/aria").await;
}

#[tokio::test]
async fn keep_a_1password_item_of_the_user() {
    let bin = tempfile::tempdir().unwrap();
    let op = bin.path().join("op");
    std::os::unix::fs::symlink(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../mu-server/tests/support/fake_op.py"
        ),
        &op,
    )
    .unwrap();
    let item = r#"{"items": {"aria": {"id": "aria", "title": "aria", "tags": [],
        "vault": {"id": "v1", "name": "MUSH"},
        "fields": [{"label": "password", "value": "s3cret-pw"}]}}}"#;
    fs::write(bin.path().join("op-state.json"), item).unwrap();
    let dir = ConfigDir::base()
        .file(
            "characters/alpha/aria.toml",
            "[login]\nname = \"Aria\"\nsecret = \"op://MUSH/aria/password\"\n",
        )
        .file(
            "server.toml",
            &format!(
                "[secrets.onepassword]\nservice_account_token = \"env:OP_TOKEN\"\nprogram = {:?}\n",
                op.to_str().unwrap()
            ),
        );
    let server = serving(dir.path())
        .env("OP_TOKEN", Some("tok"))
        .start()
        .await;
    ok(&world(&server, &["remove", "alpha/aria"]).await);
    let runs = fs::read_to_string(bin.path().join("op-runs.jsonl")).unwrap();
    assert!(
        runs.contains(
            r#""args": ["item", "get", "--vault", "MUSH", "--format", "json", "--", "aria"]"#
        ),
        "{runs}"
    );
    assert!(!runs.contains(r#""delete""#), "{runs}");
}
