//! `mu world rename` on the binary, with a real server.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};

use mu_fake_server::{Listening, Script, ScriptedGame};
use mu_proto::__buffa::oneof::subscribe_response::Message;
use mu_proto::{EventKind, WorldState};
use rusqlite::Connection;
use rustix::process::Signal;
use serde_json::{Value, json};
use support::process::{
    BOUND, Reaper, ServerBuilder, ServerProcess, Session, named, private_tempdir, server_url,
    wait_until,
};
use support::{
    BARE, BASE_GAME, ConfigDir, files_under, game, game_file, layout_file, mu_async, mu_command,
    mu_with, reload, stderr, stdout,
};

mod support;

use support::SendText as _;

/// The game flags of a new game on `mux.example.org:4201` of the type `tinymux`, with the login
/// name `Aria`.
const ARIA_LOGIN: &[&str] = &[
    "--host",
    "mux.example.org",
    "--port",
    "4201",
    "--type",
    "tinymux",
    "--login-name",
    "Aria",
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

/// Runs `mu world rename <old> <new>` on the server.
async fn rename(server: &ServerProcess, old: &str, new: &str) -> Output {
    world(server, &["rename", old, new]).await
}

/// Runs `mu world add <world>` with `flags` on the server, with the password `password` on stdin.
async fn add_with_password(server: &ServerProcess, name: &str, flags: &[&str], password: &str) {
    use tokio::io::AsyncWriteExt as _;

    let url = server_url(server.socket());
    let mut all = vec!["world", "add", name];
    all.extend(flags);
    all.extend(["--server", url.as_str()]);
    let mut command = tokio::process::Command::from(mu_command(&all, &[]));
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin
        .write_all(format!("{password}\n").as_bytes())
        .await
        .unwrap();
    drop(stdin);
    ok(&child.wait_with_output().await.unwrap());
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

/// Waits until the server has `world` in `state`.
async fn in_state(server: &ServerProcess, world: &str, state: WorldState) {
    let client = server.client();
    wait_until(BOUND, format_args!("{state:?} of {world}"), async {
        while !client
            .list_worlds()
            .await
            .unwrap()
            .iter()
            .any(|entry| entry.name == world && entry.state == state)
        {
            tokio::task::yield_now().await;
        }
    })
    .await;
}

/// A server of the world `alpha/aria` with `character` on a fake game that reads and says
/// nothing. The world is connected.
async fn connected(character: &str) -> (ServerProcess, ScriptedGame, (Listening, ConfigDir)) {
    let (game, listening) = game().await;
    let dir = ConfigDir::tcp_world(
        listening.addr().port(),
        &format!("autoconnect = true\n{character}"),
    );
    let server = serving(dir.path()).start().await;
    server.up("alpha/aria").await;
    support::connected(&game, 1).await;
    (server, game, (listening, dir))
}

#[tokio::test]
async fn rename_the_character_part() {
    let dir = ConfigDir::base().file("characters/alpha/aria.toml", "autoconnect = false\n");
    let server = serving(dir.path()).start().await;
    let output = rename(&server, "alpha/aria", "alpha/bryn").await;
    ok(&output);
    assert_eq!(stdout(&output), "alpha/aria: renamed to alpha/bryn\n");
    assert_eq!(
        (
            read(dir.path(), "characters/alpha/bryn.toml"),
            exists(dir.path(), "characters/alpha/aria.toml"),
            names(&server).await
        ),
        (
            "autoconnect = false\n".to_owned(),
            false,
            vec!["alpha/bryn".to_owned()]
        )
    );
}

#[tokio::test]
async fn the_id_outlives_a_rename() {
    let dir = ConfigDir::base();
    let builder = serving(dir.path());
    let journal = builder.dir().join("j.db");
    let server = builder.journal_file(&journal).start().await;
    let id_of = |name: &'static str| {
        let client = server.client();
        async move {
            let worlds = client.list_worlds().await.unwrap();
            let listed = worlds.iter().find(|world| world.name == name);
            listed
                .unwrap_or_else(|| panic!("no world {name}"))
                .id
                .clone()
        }
    };
    let id = id_of("alpha/aria").await;
    assert_eq!(id.len(), 26, "{id:?}");
    ok(&rename(&server, "alpha/aria", "alpha/ann").await);
    assert_eq!(names(&server).await, ["alpha/ann"]);
    assert_eq!(id_of("alpha/ann").await, id);
}

#[tokio::test]
async fn a_renamed_world_with_autoconnect_connects() {
    let (server, game, _kept) = connected("").await;
    server
        .client()
        .disconnect(&named(&server.client(), "alpha/aria").await)
        .await
        .unwrap();
    in_state(&server, "alpha/aria", WorldState::WORLD_STATE_DISCONNECTED).await;
    ok(&rename(&server, "alpha/aria", "alpha/bryn").await);
    server.up("alpha/bryn").await;
    support::connected(&game, 2).await;
}

#[tokio::test]
async fn an_open_socket_directory_is_refused() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let socket_dir = server.socket().parent().unwrap().to_owned();
    fs::set_permissions(&socket_dir, fs::Permissions::from_mode(0o755)).unwrap();
    let output = rename(&server, "alpha/aria", "alpha/bryn").await;
    fs::set_permissions(&socket_dir, fs::Permissions::from_mode(0o700)).unwrap();
    exits_naming(&output, 1, &[socket_dir.to_str().unwrap(), "755"]);
    assert_eq!(stdout(&output), "");
    assert!(exists(dir.path(), "characters/alpha/aria.toml"));
}

#[tokio::test]
async fn no_server_listens() {
    let root = private_tempdir();
    let conf = ConfigDir::at(root.path(), "conf")
        .file("games/alpha.toml", BASE_GAME)
        .file("characters/alpha/aria.toml", "autoconnect = false\n");
    let run = root.path().join("run");
    let socket = run.join("s.sock");
    let _reaper = Reaper(run.join("server.log"));
    let url = server_url(&socket);
    let args = [
        "world",
        "rename",
        "alpha/aria",
        "alpha/bryn",
        "--server",
        url.as_str(),
    ];
    let output = mu_async(&args, &[("MU_CONFIG", Some(conf.path().to_str().unwrap()))]).await;
    ok(&output);
    let listed: Vec<String> = mu_client::PortalClient::unix(&socket)
        .list_worlds()
        .await
        .unwrap()
        .into_iter()
        .map(|world| world.name)
        .collect();
    assert_eq!(listed, ["alpha/bryn"]);
}

#[test]
fn a_bad_name_is_a_usage_error() {
    let output = mu_with(&["world", "rename", "alpha/aria", "Alpha/Bryn"], &[]);
    exits_naming(
        &output,
        2,
        &["\"Alpha/Bryn\" is not a world name of the form <game>/<character>"],
    );
}

#[test]
fn the_help_of_the_rename_of_a_world() {
    let output = mu_with(&["world", "rename", "--help"], &[]);
    ok(&output);
    assert!(stdout(&output).contains("The new name of the world"));
}

#[tokio::test]
async fn the_api_refuses_a_bad_id() {
    let dir = ConfigDir::base();
    let session = Session::start(serving(dir.path())).await;
    let error = session
        .client
        .rename_world(&named(&session.client, "alpha/aria").await, "Alpha/Bryn")
        .await
        .unwrap_err();
    assert_eq!(error.code_name(), "invalid_argument", "{error}");
    assert!(error.message().starts_with("\"Alpha/Bryn\": "), "{error}");
}

#[tokio::test]
async fn a_connected_world_is_refused() {
    let (server, game, (_listening, dir)) = connected("").await;
    let output = rename(&server, "alpha/aria", "alpha/bryn").await;
    exits_naming(&output, 1, &["alpha/aria", "disconnect"]);
    assert_eq!(stdout(&output), "");
    let worlds = server.client().list_worlds().await.unwrap();
    assert_eq!(
        (
            exists(dir.path(), "characters/alpha/aria.toml"),
            exists(dir.path(), "characters/alpha/bryn.toml"),
            worlds[0].state,
            game.connects()
        ),
        (true, false, WorldState::WORLD_STATE_CONNECTED.into(), 1)
    );
}

#[tokio::test]
async fn a_world_that_waits_for_its_disconnect_is_refused() {
    let (server, _game, _kept) = connected("").await;
    ok(&world(&server, &["remove", "alpha/aria"]).await);
    let output = rename(&server, "alpha/aria", "alpha/bryn").await;
    exits_naming(&output, 1, &["alpha/aria", "disconnect"]);
}

#[tokio::test]
async fn a_world_that_reconnects_is_refused() {
    // Nothing listens on the port, and the next attempt is far away, so the world waits.
    let more = "autoconnect = true\n[reconnect]\ninitial = 600\nmax = 600\n";
    let dir = ConfigDir::empty()
        .file("games/alpha.toml", &game_file("127.0.0.1", 1, more))
        .file("characters/alpha/aria.toml", "");
    let server = serving(dir.path()).start().await;
    in_state(&server, "alpha/aria", WorldState::WORLD_STATE_RECONNECTING).await;
    let output = rename(&server, "alpha/aria", "alpha/bryn").await;
    exits_naming(&output, 1, &["alpha/aria"]);
    assert_eq!(names(&server).await, ["alpha/aria"]);
}

#[tokio::test]
async fn an_unknown_world_is_refused() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let output = rename(&server, "alpha/nobody", "alpha/bryn").await;
    exits_naming(
        &output,
        1,
        &["alpha/nobody: the server lists no world of this name"],
    );
}

#[tokio::test]
async fn a_rename_of_a_name_that_the_server_does_not_list() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let output = rename(&server, "alpha/nobody", "alpha/bryn").await;
    exits_naming(
        &output,
        1,
        &["alpha/nobody: the server lists no world of this name"],
    );
    assert_eq!(names(&server).await, ["alpha/aria"]);
}

#[tokio::test]
async fn a_rename_by_the_id_and_the_new_name() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let client = server.client();
    let aria = named(&client, "alpha/aria").await;
    client.rename_world(&aria, "alpha/bryn").await.unwrap();
    let listed: Vec<(String, String)> = client
        .list_worlds()
        .await
        .unwrap()
        .into_iter()
        .map(|world| (world.name, world.id))
        .collect();
    assert_eq!(listed, [("alpha/bryn".to_owned(), aria.id().to_string())]);
}

#[tokio::test]
async fn a_fake_world_is_refused() {
    let server = ServerBuilder::new()
        .fake_worlds(&["alpha/aria"])
        .start()
        .await;
    let output = rename(&server, "alpha/aria", "alpha/bryn").await;
    exits_naming(&output, 1, &["alpha/aria"]);
    assert_eq!(names(&server).await, ["alpha/aria"]);
}

/// A directory `conf` under `root` with a link at `path` to `target` under `root`. The target
/// is a directory with the file `a.lua`, or the file `text`. The caller adds the game.
fn linked(root: &Path, path: &str, target: &str, text: Option<&str>) -> ConfigDir {
    let shared = root.join(target);
    if let Some(text) = text {
        fs::create_dir_all(shared.parent().unwrap()).unwrap();
        fs::write(&shared, text).unwrap();
    } else {
        fs::create_dir_all(&shared).unwrap();
        fs::write(shared.join("a.lua"), "").unwrap();
    }
    let dir = ConfigDir::at(root, "conf");
    let link = dir.path().join(path);
    fs::create_dir_all(link.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(&shared, link).unwrap();
    dir
}

#[tokio::test]
async fn a_linked_character_file_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let dir = linked(
        root.path(),
        "characters/alpha/aria.toml",
        "shared/aria.toml",
        Some("columns = 72\n"),
    )
    .file("games/alpha.toml", BASE_GAME);
    let server = serving(dir.path()).start().await;
    let output = rename(&server, "alpha/aria", "alpha/bryn").await;
    exits_naming(&output, 1, &["characters/alpha/aria.toml", "symbolic link"]);
    assert_eq!(
        (
            exists(dir.path(), "characters/alpha/aria.toml"),
            read(root.path(), "shared/aria.toml")
        ),
        (true, "columns = 72\n".to_owned())
    );
}

#[tokio::test]
async fn a_linked_scripts_directory_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let dir = linked(
        root.path(),
        "scripts/characters/alpha/aria",
        "shared/aria",
        None,
    )
    .with_base();
    let server = serving(dir.path()).start().await;
    let output = rename(&server, "alpha/aria", "alpha/bryn").await;
    exits_naming(&output, 1, &["scripts/characters/alpha/aria"]);
    assert!(exists(dir.path(), "characters/alpha/aria.toml"));
}

#[tokio::test]
async fn a_linked_game_file_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let dir = linked(
        root.path(),
        "games/alpha.toml",
        "shared/alpha.toml",
        Some(BASE_GAME),
    )
    .file("characters/alpha/aria.toml", "");
    let server = serving(dir.path()).start().await;
    let output = rename(&server, "alpha/aria", "beta/bryn").await;
    exits_naming(&output, 1, &["games/alpha.toml", "symbolic link"]);
    assert!(!exists(dir.path(), "games/beta.toml"));
}

#[tokio::test]
async fn a_linked_game_scripts_directory_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let dir = linked(root.path(), "scripts/games/alpha", "shared/alpha", None).with_base();
    let server = serving(dir.path()).start().await;
    let output = rename(&server, "alpha/aria", "beta/bryn").await;
    exits_naming(&output, 1, &["scripts/games/alpha", "symbolic link"]);
    assert!(!exists(dir.path(), "games/beta.toml"));
}

#[tokio::test]
async fn the_same_name_is_refused() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let output = rename(&server, "alpha/aria", "alpha/aria").await;
    exits_naming(&output, 1, &["alpha/aria"]);
}

#[tokio::test]
async fn a_world_that_exists_is_refused() {
    let dir = ConfigDir::base()
        .file("characters/alpha/aria.toml", "columns = 72\n")
        .file("characters/alpha/ann.toml", "columns = 100\n");
    let server = serving(dir.path()).start().await;
    let output = rename(&server, "alpha/aria", "alpha/ann").await;
    exits_naming(&output, 1, &["alpha/ann"]);
    assert_eq!(
        (
            read(dir.path(), "characters/alpha/aria.toml"),
            read(dir.path(), "characters/alpha/ann.toml")
        ),
        ("columns = 72\n".to_owned(), "columns = 100\n".to_owned())
    );
}

#[tokio::test]
async fn a_file_that_waits_for_a_reload_is_refused() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let dir = dir.file("characters/alpha/bryn.toml", "columns = 72\n");
    let output = rename(&server, "alpha/aria", "alpha/bryn").await;
    exits_naming(&output, 1, &["characters/alpha/bryn.toml"]);
    assert_eq!(
        read(dir.path(), "characters/alpha/bryn.toml"),
        "columns = 72\n"
    );
}

#[tokio::test]
async fn scripts_at_the_new_path_are_refused() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    fs::create_dir_all(dir.path().join("scripts/characters/alpha/bryn")).unwrap();
    let output = rename(&server, "alpha/aria", "alpha/bryn").await;
    exits_naming(&output, 1, &["scripts/characters/alpha/bryn"]);
    assert!(exists(dir.path(), "characters/alpha/aria.toml"));
}

#[tokio::test]
async fn a_server_that_waits_for_a_restore_refuses() {
    let dir = ConfigDir::base();
    let journal = private_tempdir();
    let server = serving(dir.path())
        .journal_file(&journal.path().join("new.db"))
        .arg("--wait-for-restore")
        .start()
        .await;
    let output = rename(&server, "alpha/aria", "alpha/bryn").await;
    exits_naming(&output, 1, &["waits for a restore"]);
    assert!(exists(dir.path(), "characters/alpha/aria.toml"));
}

/// The character file of a world with the login name `Aria` and the secret `reference`.
fn login_with(reference: &str) -> String {
    format!("[login]\nname = \"Aria\"\nsecret = \"{reference}\"\n")
}

/// The test runs where `MU_KEYCHAIN` alone gives the server a store: macOS always has one.
#[cfg(not(target_os = "macos"))]
#[tokio::test]
async fn a_server_with_no_store_refuses_a_made_item() {
    let dir = ConfigDir::base().file(
        "characters/alpha/aria.toml",
        &login_with("keychain:mu/alpha/aria"),
    );
    let server = serving(dir.path())
        .env("MU_KEYCHAIN", None::<&str>)
        .start()
        .await;
    let output = rename(&server, "alpha/aria", "alpha/bryn").await;
    exits_naming(&output, 1, &["no store for passwords"]);
    assert_eq!(
        (
            exists(dir.path(), "characters/alpha/aria.toml"),
            exists(dir.path(), "characters/alpha/bryn.toml")
        ),
        (true, false)
    );
}

/// Links the fake `op` into `dir` with `state`, and gives its path.
fn fake_op(dir: &Path, state: &str) -> PathBuf {
    let source = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../mu-server/tests/support/fake_op.py"
    );
    let program = dir.join("op");
    std::os::unix::fs::symlink(source, &program).unwrap();
    fs::write(dir.join("op-state.json"), state).unwrap();
    program
}

/// Each run of the fake `op` of `dir`.
fn op_runs(dir: &Path) -> Vec<Value> {
    fs::read_to_string(dir.join("op-runs.jsonl"))
        .unwrap_or_default()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

/// Changes the state of the fake `op` of `dir`.
fn op_state(dir: &Path, change: impl FnOnce(&mut Value)) {
    let path = dir.join("op-state.json");
    let mut state: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    change(&mut state);
    fs::write(path, state.to_string()).unwrap();
}

/// The index of the first run of the fake `op` with the command `item <verb>` that `check`
/// accepts.
fn op_run(runs: &[Value], verb: &str, check: impl Fn(&Value) -> bool) -> Option<usize> {
    runs.iter()
        .position(|run| run["args"][0] == "item" && run["args"][1] == verb && check(run))
}

/// A server with a service account, which stores each password in the vault `MUSH` through the
/// fake `op` of `bin`. The directory gets each file of `files`.
async fn with_op(bin: &Path, state: &str, files: &[(&str, &str)]) -> (ServerProcess, ConfigDir) {
    let op = fake_op(bin, state);
    let server_file = format!(
        "[secrets.onepassword]\nservice_account_token = \"env:OP_TOKEN\"\nprogram = {:?}\n\
         vault = \"MUSH\"\n[secrets]\nstore = \"onepassword\"\n",
        op.to_str().unwrap()
    );
    let dir = files.iter().fold(
        ConfigDir::empty().file("server.toml", &server_file),
        |dir, (path, text)| dir.file(path, text),
    );
    let server = serving(dir.path())
        .env("OP_TOKEN", Some("tok"))
        .start()
        .await;
    (server, dir)
}

/// The files of a client layer that gives `alpha/aria` the layout `bare`.
fn aria_layout() -> [(&'static str, String); 2] {
    [
        ("clients/layouts/bare.toml", layout_file(BARE)),
        (
            "clients/global.toml",
            "[world-layouts]\n\"alpha/aria\" = \"bare\"\n".to_owned(),
        ),
    ]
}

#[tokio::test]
async fn a_password_that_the_server_cannot_read_is_refused() {
    let bin = tempfile::tempdir().unwrap();
    let (server, dir) = with_op(bin.path(), r#"{"next_id": "abc123"}"#, &[]).await;
    add_with_password(&server, "alpha/aria", ARIA_LOGIN, "made-up-pass").await;
    let character = read(dir.path(), "characters/alpha/aria.toml");
    let before = op_runs(bin.path()).len();
    // The server made the item, so the check of the owner passes and the read fails.
    op_state(bin.path(), |state| state["fail_commands"] = json!(["read"]));
    let output = rename(&server, "alpha/aria", "alpha/bryn").await;
    exits_naming(&output, 1, &["op://MUSH/abc123/password"]);
    let runs = op_runs(bin.path());
    let commands: Vec<&str> = runs[before..]
        .iter()
        .map(|run| run["args"][0].as_str().unwrap())
        .collect();
    let reads = commands
        .iter()
        .filter(|command| **command == "read")
        .count();
    assert!(
        reads == 1 && op_run(&runs[before..], "create", |_| true).is_none(),
        "{runs:?}"
    );
    assert_eq!(
        (
            read(dir.path(), "characters/alpha/aria.toml"),
            exists(dir.path(), "characters/alpha/bryn.toml")
        ),
        (character, false)
    );
}

#[tokio::test]
async fn an_item_that_the_server_cannot_check_is_refused() {
    let bin = tempfile::tempdir().unwrap();
    let (server, dir) = with_op(bin.path(), r#"{"next_id": "abc123"}"#, &[]).await;
    add_with_password(&server, "alpha/aria", ARIA_LOGIN, "made-up-pass").await;
    let character = read(dir.path(), "characters/alpha/aria.toml");
    let before = op_runs(bin.path()).len();
    // The server cannot ask whether it made the item, so it does not know whether to move it.
    op_state(bin.path(), |state| {
        state["fail_commands"] = json!(["item get"]);
    });
    let output = rename(&server, "alpha/aria", "alpha/bryn").await;
    exits_naming(&output, 1, &["op://MUSH/abc123/password"]);
    let runs = op_runs(bin.path());
    let commands: Vec<&str> = runs[before..]
        .iter()
        .map(|run| run["args"][0].as_str().unwrap())
        .collect();
    assert!(
        op_run(&runs[before..], "get", |_| true).is_some()
            && !commands.contains(&"read")
            && op_run(&runs[before..], "create", |_| true).is_none(),
        "{runs:?}"
    );
    assert_eq!(
        (
            read(dir.path(), "characters/alpha/aria.toml"),
            exists(dir.path(), "characters/alpha/bryn.toml")
        ),
        (character, false)
    );
}

/// Whether `mu world list` reads the files of `dir` with no error.
fn lists(dir: &Path) -> bool {
    let output = mu_with(&["world", "list", "--config", dir.to_str().unwrap()], &[]);
    output.status.success()
}

#[tokio::test]
async fn rename_a_world_with_scripts() {
    let dir = ConfigDir::base()
        .file("scripts/characters/alpha/aria/a.lua", "-- of aria\n")
        .file("scripts/characters/alpha/ann/a.lua", "")
        .file("characters/alpha/ann.toml", "");
    let server = serving(dir.path()).start().await;
    ok(&rename(&server, "alpha/aria", "alpha/bryn").await);
    assert_eq!(
        (
            read(dir.path(), "scripts/characters/alpha/bryn/a.lua"),
            exists(dir.path(), "scripts/characters/alpha/aria"),
            exists(dir.path(), "scripts/characters/alpha/ann/a.lua"),
        ),
        ("-- of aria\n".to_owned(), false, true)
    );
    let shown = show(dir.path(), "alpha/bryn");
    assert!(shown.contains("a.lua"), "{shown}");
}

#[tokio::test]
async fn rename_into_a_new_game() {
    let dir = ConfigDir::base().file("scripts/games/alpha/g.lua", "-- of alpha\n");
    let server = serving(dir.path()).start().await;
    let output = rename(&server, "alpha/aria", "beta/bryn").await;
    ok(&output);
    assert_eq!(
        stdout(&output),
        "games/beta.toml\nalpha/aria: renamed to beta/bryn\n"
    );
    assert_eq!(
        (
            read(dir.path(), "games/beta.toml"),
            read(dir.path(), "scripts/games/beta/g.lua"),
            read(dir.path(), "scripts/games/alpha/g.lua"),
        ),
        (
            BASE_GAME.to_owned(),
            "-- of alpha\n".to_owned(),
            "-- of alpha\n".to_owned()
        )
    );
    let shown = show(dir.path(), "beta/bryn");
    assert!(
        shown.contains("mux.example.org") && shown.contains("4201"),
        "{shown}"
    );
}

#[tokio::test]
async fn the_old_game_stays() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    ok(&rename(&server, "alpha/aria", "beta/bryn").await);
    assert_eq!(
        (read(dir.path(), "games/alpha.toml"), lists(dir.path())),
        (BASE_GAME.to_owned(), true)
    );
}

/// Runs the rename of `alpha/aria` to `beta/aria` on a server whose game `alpha` is on
/// `a.example.org:4000`, and whose game `beta` has the file `beta`.
async fn into_game(beta: &str) -> (Output, ConfigDir) {
    let alpha = "extends = \"tinymux\"\nhost = \"a.example.org\"\nport = 4000\n";
    from_game_into(alpha, beta).await
}

/// Runs the rename of `alpha/aria` to `beta/aria` on a server whose games have the files
/// `alpha` and `beta`.
async fn from_game_into(alpha: &str, beta: &str) -> (Output, ConfigDir) {
    let dir = ConfigDir::empty()
        .file("games/alpha.toml", alpha)
        .file("games/beta.toml", beta)
        .file("characters/alpha/aria.toml", "");
    let server = serving(dir.path()).start().await;
    (rename(&server, "alpha/aria", "beta/aria").await, dir)
}

/// Asserts that the rename into another game failed with `name` on stderr, and moved no file.
fn kept_out((output, dir): &(Output, ConfigDir), name: &str) {
    exits_naming(output, 1, &[name]);
    assert_eq!(
        (
            exists(dir.path(), "characters/alpha/aria.toml"),
            exists(dir.path(), "characters/beta/aria.toml")
        ),
        (true, false)
    );
}

#[tokio::test]
async fn a_game_with_the_same_host() {
    let beta = "extends = \"tinymux\"\nport = 4000\nhost = \"a.example.org\"\n";
    let (output, dir) = into_game(beta).await;
    ok(&output);
    assert_eq!(stdout(&output), "alpha/aria: renamed to beta/aria\n");
    assert_eq!(read(dir.path(), "games/beta.toml"), beta);
}

#[tokio::test]
async fn a_game_with_another_host_is_refused() {
    let beta = "extends = \"tinymux\"\nhost = \"b.example.org\"\nport = 4000\n";
    kept_out(&into_game(beta).await, "host");
}

#[tokio::test]
async fn a_game_with_another_port_is_refused() {
    let beta = "extends = \"tinymux\"\nhost = \"a.example.org\"\nport = 4001\n";
    kept_out(&into_game(beta).await, "port");
}

#[tokio::test]
async fn a_game_with_another_tls_is_refused() {
    let beta = "extends = \"tinymux\"\nhost = \"a.example.org\"\nport = 4000\n\
                [tls]\nenabled = true\n";
    kept_out(&into_game(beta).await, "tls");
}

#[tokio::test]
async fn a_game_with_another_pin_is_refused() {
    let alpha = "extends = \"tinymux\"\nhost = \"a.example.org\"\nport = 4000\n\
                 [tls]\nenabled = true\n";
    let pin = ["AB"; 32].join(":");
    let beta = format!("{alpha}pin = \"{pin}\"\n");
    kept_out(&from_game_into(alpha, &beta).await, "tls.pin");
}

/// The events of `server` from the first, up to its last at the call.
async fn events(server: &ServerProcess) -> Vec<mu_proto::Event> {
    let mut stream = server.client().subscribe(1).await.unwrap();
    let Some(Message::Hello(hello)) = stream.next().await.unwrap().and_then(|m| m.message) else {
        panic!("no Hello");
    };
    let mut events = Vec::new();
    while events.len() < usize::try_from(hello.last_seq).unwrap() {
        match stream.next().await.unwrap().and_then(|m| m.message) {
            Some(Message::Event(event)) => events.push(*event),
            other => panic!("not an event: {other:?}"),
        }
    }
    events
}

/// The text of each input of `world` in `events`.
fn inputs<'a>(events: &'a [mu_proto::Event], world: &str) -> Vec<&'a str> {
    events
        .iter()
        .filter(|event| event.world == world && event.kind == EventKind::EVENT_KIND_INPUT)
        .map(|event| event.text.as_str())
        .collect()
}

/// Connects `world`, records the input `text`, and disconnects the world. It gives the event
/// of the input.
async fn records(session: &mut Session, world: &str, text: &str) -> mu_proto::Event {
    session
        .client
        .connect(&named(&session.client, world).await)
        .await
        .unwrap();
    session.server.up(world).await;
    session.client.send_text(world, text).await.unwrap();
    let event = session
        .until(&format!("the input {text} of {world}"), |event| {
            event.world == world && event.kind == EventKind::EVENT_KIND_INPUT && event.text == text
        })
        .await;
    session
        .client
        .disconnect(&named(&session.client, world).await)
        .await
        .unwrap();
    in_state(&session.server, world, WorldState::WORLD_STATE_DISCONNECTED).await;
    event
}

/// A fake game, its listener and the directory of the server, which a test keeps.
type Game = (ScriptedGame, Listening, ConfigDir);

/// A session on `builder` with the world `alpha/aria`, and one world `alpha/<name>` for each
/// name of `characters`, on a fake game that reads and says nothing.
async fn on_game(
    builder: impl FnOnce(ServerBuilder) -> ServerBuilder,
    characters: &[&str],
) -> (Session, Game) {
    let (game, listening) = game().await;
    let dir = characters.iter().fold(
        ConfigDir::tcp_world(listening.addr().port(), ""),
        |dir, character| dir.file(&format!("characters/alpha/{character}.toml"), ""),
    );
    let session = Session::start(builder(serving(dir.path()))).await;
    (session, (game, listening, dir))
}

/// A session with the journal file `j.db` of `journal`, after `alpha/aria` recorded the input
/// `before` and the user renamed it to `beta/bryn`. It also gives the event of the input.
async fn renamed_with_history(journal: &Path) -> (Session, mu_proto::Event, Game) {
    let (mut session, kept) = on_game(|server| server.journal_in(journal), &[]).await;
    let before = records(&mut session, "alpha/aria", "before").await;
    ok(&rename(&session.server, "alpha/aria", "beta/bryn").await);
    (session, before, kept)
}

#[tokio::test]
async fn the_history_follows_the_new_id() {
    let journal = private_tempdir();
    let (session, before, _kept) = renamed_with_history(journal.path()).await;
    let events = events(&session.server).await;
    let moved: Vec<_> = events
        .iter()
        .filter(|event| event.text == "before")
        .map(|event| (event.world.as_str(), event.seq, event.id.as_str()))
        .collect();
    assert_eq!(moved, [("beta/bryn", before.seq, before.id.as_str())]);
    assert_eq!(inputs(&events, "alpha/aria"), Vec::<&str>::new());
    assert!(
        events.iter().all(|event| event.world == "beta/bryn"),
        "{events:?}"
    );
}

#[tokio::test]
async fn the_history_outlives_a_restart() {
    let journal = private_tempdir();
    let (session, _before, (_game, _listening, dir)) = renamed_with_history(journal.path()).await;
    let mut server = session.server;
    server.signal(Signal::TERM);
    server.wait_exit().await;
    let server = serving(dir.path()).journal_in(journal.path()).start().await;
    assert_eq!(inputs(&events(&server).await, "beta/bryn"), ["before"]);
}

#[tokio::test]
async fn a_new_world_with_the_old_name_has_no_history() {
    let journal = private_tempdir();
    let (mut session, _before, _kept) = renamed_with_history(journal.path()).await;
    ok(&world(&session.server, &["add", "alpha/aria"]).await);
    records(&mut session, "alpha/aria", "after").await;
    let events = events(&session.server).await;
    assert_eq!(
        (inputs(&events, "alpha/aria"), inputs(&events, "beta/bryn")),
        (vec!["after"], vec!["before"])
    );
}

#[tokio::test]
async fn a_memory_journal_keeps_the_history() {
    let memory = |server: ServerBuilder| server.arg("--journal-kind").arg("memory");
    let (mut session, _kept) = on_game(memory, &[]).await;
    records(&mut session, "alpha/aria", "before").await;
    ok(&rename(&session.server, "alpha/aria", "beta/bryn").await);
    let events = events(&session.server).await;
    assert_eq!(
        (inputs(&events, "beta/bryn"), inputs(&events, "alpha/aria")),
        (vec!["before"], Vec::new())
    );
}

#[tokio::test]
async fn the_history_of_a_removed_world_is_refused() {
    let journal = private_tempdir();
    let (mut session, (_game, _listening, dir)) =
        on_game(|server| server.journal_in(journal.path()), &["bryn"]).await;
    records(&mut session, "alpha/bryn", "earlier").await;
    ok(&world(&session.server, &["remove", "alpha/bryn"]).await);
    let output = rename(&session.server, "alpha/aria", "alpha/bryn").await;
    exits_naming(
        &output,
        1,
        &[
            "alpha/bryn",
            "the journal holds the history of an earlier world with this name, so no world can \
             take the name",
        ],
    );
    assert!(exists(dir.path(), "characters/alpha/aria.toml"));
    assert_eq!(
        inputs(&events(&session.server).await, "alpha/bryn"),
        ["earlier"]
    );
}

#[tokio::test]
async fn the_name_of_a_removed_world_with_no_event() {
    let journal = private_tempdir();
    let (mut session, (_game, _listening, dir)) =
        on_game(|server| server.journal_in(journal.path()), &["bryn"]).await;
    records(&mut session, "alpha/aria", "before").await;
    ok(&world(&session.server, &["remove", "alpha/bryn"]).await);
    let worlds = session.client.list_worlds().await.unwrap();
    let [aria] = worlds.as_slice() else {
        panic!("not one world: {worlds:?}");
    };
    let id = aria.id.clone();
    assert_eq!(id.len(), 26, "{id:?}");

    ok(&rename(&session.server, "alpha/aria", "alpha/bryn").await);
    let output = world(&session.server, &["list", "--json"]).await;
    ok(&output);
    let listed: serde_json::Value = serde_json::from_str(&stdout(&output)).unwrap();
    assert_eq!(
        listed,
        json!([{ "name": "alpha/bryn", "id": id, "state": "disconnected" }])
    );
    assert_eq!(
        inputs(&events(&session.server).await, "alpha/bryn"),
        ["before"]
    );
    assert!(exists(dir.path(), "characters/alpha/bryn.toml"));
}

/// The hash of each event of the journal file `path`, in the order of the events.
fn hashes(path: &Path) -> Vec<Vec<u8>> {
    let conn = Connection::open(path).unwrap();
    let mut statement = conn
        .prepare("SELECT hash FROM events ORDER BY seq")
        .unwrap();
    statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

/// Stops `server` and waits for its end, so that the journal file is closed.
async fn stop(mut server: ServerProcess) {
    server.signal(Signal::TERM);
    server.wait_exit().await;
}

#[tokio::test]
async fn a_rename_changes_no_hash() {
    let journal = private_tempdir();
    let file = journal.path().join("j.db");
    let (mut session, (_game, _listening, dir)) =
        on_game(|server| server.journal_in(journal.path()), &[]).await;
    records(&mut session, "alpha/aria", "before").await;
    stop(session.server).await;
    let before = hashes(&file);
    let server = serving(dir.path()).journal_in(journal.path()).start().await;
    ok(&rename(&server, "alpha/aria", "beta/bryn").await);
    stop(server).await;
    let after = hashes(&file);
    assert!(before.len() >= 3, "{} events", before.len());
    assert_eq!(after[..before.len()], before[..]);
}

/// Asserts that the server of `session` reads the secret of `world`: the world connects, and
/// the fake game of the caller sends `welcome` only after the login line with the password.
async fn logs_in_with(session: &mut Session, world: &str) {
    session
        .client
        .connect(&named(&session.client, world).await)
        .await
        .unwrap();
    session.line(world, "welcome").await;
}

/// Asserts that the server cannot read `reference`.
async fn reads_nothing(server: &ServerProcess, reference: &str) {
    let error = server.client().check_secret(reference).await.unwrap_err();
    assert!(error.message().contains(reference), "{error}");
}

#[tokio::test]
async fn a_keychain_item_moves() {
    let login = "connect Aria made-up-pass\r\n";
    let fake = ScriptedGame::new(Script::new().wait_for(login).send("welcome\r\n"));
    let listening = fake.listen().await.unwrap();
    let port = listening.addr().port().to_string();
    let dir = ConfigDir::empty();
    let mut session = Session::start(serving(dir.path())).await;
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
    ];
    add_with_password(&session.server, "alpha/aria", &flags, "made-up-pass").await;
    ok(&rename(&session.server, "alpha/aria", "beta/bryn").await);
    let character = read(dir.path(), "characters/beta/bryn.toml");
    assert!(
        character.contains("secret = \"keychain:mu/beta/bryn\""),
        "{character}"
    );
    logs_in_with(&mut session, "beta/bryn").await;
    reads_nothing(&session.server, "keychain:mu/alpha/aria").await;
    for file in files_under(dir.path()) {
        let text = fs::read_to_string(&file).unwrap_or_default();
        assert!(!text.contains("made-up-pass"), "{}", file.display());
    }
}

#[tokio::test]
async fn a_onepassword_item_moves() {
    let bin = tempfile::tempdir().unwrap();
    let (server, dir) = with_op(bin.path(), r#"{"next_id": "abc123"}"#, &[]).await;
    add_with_password(&server, "alpha/aria", ARIA_LOGIN, "made-up-pass").await;
    op_state(bin.path(), |state| state["next_id"] = json!("new456"));
    ok(&rename(&server, "alpha/aria", "beta/bryn").await);
    let runs = op_runs(bin.path());
    let create = op_run(&runs, "create", |run| {
        let template: Value = serde_json::from_str(run["stdin"].as_str().unwrap()).unwrap();
        template["title"] == "mu beta/bryn"
    });
    let delete = op_run(&runs, "delete", |run| {
        run["args"]
            .as_array()
            .unwrap()
            .iter()
            .any(|arg| arg == "abc123")
    });
    assert!(
        matches!((create, delete), (Some(create), Some(delete)) if create < delete),
        "{runs:?}"
    );
    let character = read(dir.path(), "characters/beta/bryn.toml");
    assert!(
        character.contains("secret = \"op://MUSH/new456/password\""),
        "{character}"
    );
}

#[tokio::test]
async fn an_env_reference_stays() {
    let character = login_with("env:ARIA_PW");
    let dir = ConfigDir::base().file("characters/alpha/aria.toml", &character);
    let server = serving(dir.path())
        .env("ARIA_PW", None::<&str>)
        .start()
        .await;
    ok(&rename(&server, "alpha/aria", "alpha/bryn").await);
    assert_eq!(read(dir.path(), "characters/alpha/bryn.toml"), character);
}

#[tokio::test]
async fn a_keychain_item_of_the_user_stays() {
    let character = login_with("keychain:games/aria");
    let dir = ConfigDir::base().file("characters/alpha/aria.toml", &character);
    let server = serving(dir.path()).start().await;
    ok(&rename(&server, "alpha/aria", "alpha/bryn").await);
    assert_eq!(read(dir.path(), "characters/alpha/bryn.toml"), character);
    reads_nothing(&server, "keychain:mu/alpha/bryn").await;
}

#[tokio::test]
async fn an_old_item_that_stays_is_a_notice() {
    let bin = tempfile::tempdir().unwrap();
    let (server, _dir) = with_op(bin.path(), r#"{"next_id": "abc123"}"#, &[]).await;
    add_with_password(&server, "alpha/aria", ARIA_LOGIN, "made-up-pass").await;
    op_state(bin.path(), |state| {
        state["next_id"] = json!("new456");
        state["fail_commands"] = json!(["item delete"]);
    });
    let output = rename(&server, "alpha/aria", "alpha/bryn").await;
    exits_naming(&output, 1, &["op://MUSH/abc123/password"]);
    assert_eq!(stdout(&output), "alpha/aria: renamed to alpha/bryn\n");
    assert_eq!(names(&server).await, ["alpha/bryn"]);
}

/// Runs `mu config show` on `server` for the device `laptop`.
async fn config_lines(server: &ServerProcess) -> Vec<String> {
    let url = server_url(server.socket());
    let args = ["config", "show", "--server", &url, "--device", "laptop"];
    let output = mu_async(&args, &[]).await;
    ok(&output);
    stdout(&output).lines().map(str::to_owned).collect()
}

/// A directory with the base world and one layout file for each of `layouts`.
fn with_layouts(layouts: &[&str]) -> ConfigDir {
    layouts.iter().fold(ConfigDir::base(), |dir, name| {
        dir.file(&format!("clients/layouts/{name}.toml"), &layout_file(BARE))
    })
}

#[tokio::test]
async fn a_world_entry_gets_the_new_key() {
    let global = "# the layouts of the worlds\n[world-layouts]\n\"alpha/aria\" = \"bare\"\n\
                  alpha = \"side\"\n";
    let dir = with_layouts(&["bare", "side"]).file("clients/global.toml", global);
    let server = serving(dir.path()).start().await;
    ok(&rename(&server, "alpha/aria", "beta/bryn").await);
    let lines = config_lines(&server).await;
    let has = |line: &str| lines.iter().any(|each| each.starts_with(line));
    assert!(
        has("world-layouts.\"beta/bryn\" = \"bare\"")
            && has("world-layouts.alpha = \"side\"")
            && !lines.iter().any(|line| line.contains("alpha/aria")),
        "{lines:?}"
    );
    assert!(read(dir.path(), "clients/global.toml").contains("# the layouts of the worlds\n"));
}

#[tokio::test]
async fn an_entry_of_each_layer_moves() {
    let dir = with_layouts(&["bare", "side"])
        .file(
            "clients/global.toml",
            "[world-layouts]\n\"alpha/aria\" = \"bare\"\n",
        )
        .file(
            "clients/devices/laptop.toml",
            "[world-layouts]\n\"alpha/aria\" = \"side\"\n",
        );
    let server = serving(dir.path()).start().await;
    ok(&rename(&server, "alpha/aria", "alpha/bryn").await);
    assert_eq!(
        (
            read(dir.path(), "clients/global.toml"),
            read(dir.path(), "clients/devices/laptop.toml")
        ),
        (
            "[world-layouts]\n\"alpha/bryn\" = \"bare\"\n".to_owned(),
            "[world-layouts]\n\"alpha/bryn\" = \"side\"\n".to_owned()
        )
    );
}

#[tokio::test]
async fn the_bindings_and_the_entry_of_a_layer_get_the_new_name() {
    let global = "[world-layouts]\n\"alpha/aria\" = \"bare\"\n\n\
                  [keys]\n# Aria\n\"f8\" = \"world-switch alpha/aria\"\n\
                  \"f6\" = \"pane-tab-send alpha/aria\"\n";
    let laptop = "[keys]\n\"f9\" = \"world-connect alpha/aria\"\n";
    let dir = with_layouts(&["bare"])
        .file("clients/global.toml", global)
        .file("clients/devices/laptop.toml", laptop);
    let server = serving(dir.path()).start().await;
    ok(&rename(&server, "alpha/aria", "alpha/bryn").await);
    assert_eq!(
        (
            read(dir.path(), "clients/global.toml"),
            read(dir.path(), "clients/devices/laptop.toml")
        ),
        (
            global
                .replace("\"alpha/aria\" =", "\"alpha/bryn\" =")
                .replace("world-switch alpha/aria", "world-switch alpha/bryn"),
            laptop.replace("alpha/aria", "alpha/bryn")
        )
    );
}

#[tokio::test]
async fn only_a_binding_of_the_world_gets_the_new_name() {
    let taking = "[keys]\nf5 = \"world-switch alpha/aria\"\nf6 = \"world-connect alpha/aria\"\n\
                  f7 = \"world-disconnect alpha/aria\"\nf8 = \"players-refresh alpha/aria\"\n";
    let staying = "[keys]\nf5 = \"output-set main worlds alpha/aria\"\n\
                   f6 = \"pane-tab-send alpha/aria\"\nf7 = \"world-switch alpha/ariana\"\n";
    for (new, before, after) in [
        (
            "beta/bryn",
            taking,
            taking.replace("alpha/aria", "beta/bryn"),
        ),
        ("alpha/bryn", staying, staying.to_owned()),
    ] {
        let dir = ConfigDir::base().file("clients/global.toml", before);
        let server = serving(dir.path()).start().await;
        ok(&rename(&server, "alpha/aria", new).await);
        assert_eq!(read(dir.path(), "clients/global.toml"), after, "{new}");
    }
}

#[tokio::test]
async fn an_old_entry_of_the_new_name_is_replaced() {
    let dir = with_layouts(&["bare", "side", "wide"])
        .file(
            "clients/global.toml",
            "[world-layouts]\n\"alpha/aria\" = \"bare\"\n\"alpha/bryn\" = \"side\"\n",
        )
        .file(
            "clients/devices/laptop.toml",
            "echo = \"on\"\n[world-layouts]\n\"alpha/bryn\" = \"wide\"\n",
        );
    let server = serving(dir.path()).start().await;
    ok(&rename(&server, "alpha/aria", "alpha/bryn").await);
    let global = read(dir.path(), "clients/global.toml");
    let laptop = read(dir.path(), "clients/devices/laptop.toml");
    assert_eq!(global, "[world-layouts]\n\"alpha/bryn\" = \"bare\"\n");
    assert!(
        !laptop.contains("alpha/bryn") && laptop.contains("echo = \"on\""),
        "{laptop}"
    );
}

#[tokio::test]
async fn a_layer_file_that_is_not_toml_is_refused() {
    let dir = ConfigDir::base().file("clients/global.toml", "[world-layouts");
    let server = serving(dir.path()).start().await;
    let output = rename(&server, "alpha/aria", "alpha/bryn").await;
    exits_naming(&output, 1, &["clients/global.toml"]);
    assert_eq!(
        (
            exists(dir.path(), "characters/alpha/aria.toml"),
            exists(dir.path(), "characters/alpha/bryn.toml")
        ),
        (true, false)
    );
}

/// Runs the rename of `alpha/aria` to `alpha/bryn` on `server` while the directory `clients`
/// of `dir` has the mode 0500.
async fn rename_with_locked_clients(server: &ServerProcess, dir: &Path) -> Output {
    let clients = dir.join("clients");
    read_only(&clients);
    let output = rename(server, "alpha/aria", "alpha/bryn").await;
    fs::set_permissions(&clients, fs::Permissions::from_mode(0o700)).unwrap();
    output
}

#[tokio::test]
async fn a_failed_layer_write_undoes_the_rename() {
    let [layout, global] = aria_layout();
    let dir = ConfigDir::empty()
        .file(layout.0, &layout.1)
        .file(global.0, &global.1);
    let server = serving(dir.path()).start().await;
    add_with_password(&server, "alpha/aria", ARIA_LOGIN, "made-up-pass").await;
    let dir = dir.file("scripts/characters/alpha/aria/a.lua", "-- of aria\n");
    let character = read(dir.path(), "characters/alpha/aria.toml");
    let output = rename_with_locked_clients(&server, dir.path()).await;
    exits_naming(&output, 1, &["clients/global.toml"]);
    assert_eq!(
        (
            read(dir.path(), "characters/alpha/aria.toml"),
            read(dir.path(), "scripts/characters/alpha/aria/a.lua"),
            exists(dir.path(), "characters/alpha/bryn.toml"),
            exists(dir.path(), "scripts/characters/alpha/bryn"),
            names(&server).await
        ),
        (
            character,
            "-- of aria\n".to_owned(),
            false,
            false,
            vec!["alpha/aria".to_owned()]
        )
    );
    server
        .client()
        .check_secret("keychain:mu/alpha/aria")
        .await
        .unwrap();
    reads_nothing(&server, "keychain:mu/alpha/bryn").await;
}

#[tokio::test]
async fn an_undo_that_fails_names_the_leftovers() {
    let bin = tempfile::tempdir().unwrap();
    let [layout, global] = aria_layout();
    let files = [(layout.0, layout.1.as_str()), (global.0, global.1.as_str())];
    let (server, dir) = with_op(bin.path(), r#"{"next_id": "abc123"}"#, &files).await;
    add_with_password(&server, "alpha/aria", ARIA_LOGIN, "made-up-pass").await;
    let character = read(dir.path(), "characters/alpha/aria.toml");
    op_state(bin.path(), |state| {
        state["next_id"] = json!("new456");
        state["fail_commands"] = json!(["item delete"]);
    });
    let output = rename_with_locked_clients(&server, dir.path()).await;
    exits_naming(
        &output,
        1,
        &["clients/global.toml", "op://MUSH/new456/password"],
    );
    assert_eq!(read(dir.path(), "characters/alpha/aria.toml"), character);
}

#[tokio::test]
async fn another_new_file_waits_for_the_reload() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let dir = dir
        .file(
            "games/gamma.toml",
            "extends = \"tinymux\"\nhost = \"g.example.org\"\nport = 4000\n",
        )
        .file("characters/gamma/gil.toml", "");
    ok(&rename(&server, "alpha/aria", "alpha/bryn").await);
    assert_eq!(names(&server).await, ["alpha/bryn"]);
    ok(&reload(server.socket()).await);
    assert_eq!(names(&server).await, ["alpha/bryn", "gamma/gil"]);
    drop(dir);
}

/// The placement lines of a layout with `main` and an output `comms`.
const COMMS: &[&str] = &[
    "output",
    "editor below main",
    "output as comms right of main",
];

/// The text of a layout file with the placement lines `place` and the lines `tables`.
fn layout_with(place: &[&str], tables: &[&str]) -> String {
    layout_file(&[place, tables].concat())
}

/// A layout file whose output `comms` has the list `worlds`, in the form of a TOML array.
fn comms_of(worlds: &str) -> String {
    layout_with(COMMS, &["[outputs.comms]", &format!("worlds = {worlds}")])
}

const TWO: &str = "clients/layouts/two.toml";

/// A directory with the base world and the layout file `two` of `text`.
fn with_two(text: &str) -> ConfigDir {
    ConfigDir::base().file(TWO, text)
}

#[tokio::test]
async fn the_lists_of_a_layout_file_get_the_new_name() {
    let text = layout_file(COMMS)
        + "# alpha/aria and the friends\n[outputs.comms]\n\
           worlds = [\"alpha/aria\", \"beta/*\"]  # both\n";
    let dir = with_two(&text).file("games/gamma.toml", BASE_GAME);
    let server = serving(dir.path()).start().await;
    ok(&rename(&server, "alpha/aria", "gamma/gil").await);
    assert_eq!(
        read(dir.path(), TWO),
        text.replace("[\"alpha/aria\"", "[\"gamma/gil\"")
    );
    let url = server_url(server.socket());
    let output = mu_async(&["layout", "plan-show", "two", "--server", &url], &[]).await;
    ok(&output);
    let shown = stdout(&output);
    assert!(
        shown.contains("worlds = [\"gamma/gil\", \"beta/*\"]"),
        "{shown}"
    );
}

#[tokio::test]
async fn an_upper_case_pattern_gets_the_new_name() {
    let dir = with_two(&comms_of("[\"Alpha/Aria\"]"));
    let server = serving(dir.path()).start().await;
    ok(&rename(&server, "alpha/aria", "alpha/bryn").await);
    assert_eq!(read(dir.path(), TWO), comms_of("[\"alpha/bryn\"]"));
}

#[tokio::test]
async fn a_layout_file_keeps_its_name_and_its_bytes() {
    let path = "clients/layouts/device.alpha.aria.toml";
    let text = comms_of("[\"alpha/ann\"]");
    let dir = ConfigDir::base().file(path, &text);
    let server = serving(dir.path()).start().await;
    ok(&rename(&server, "alpha/aria", "alpha/bryn").await);
    assert_eq!(read(dir.path(), path), text);
}

#[tokio::test]
async fn a_failed_layout_write_undoes_the_rename() {
    let (layout, global) = (
        comms_of("[\"alpha/aria\"]"),
        "[world-layouts]\n\"alpha/aria\" = \"two\"\n\n[keys]\nf8 = \"world-switch alpha/aria\"\n",
    );
    let dir = with_two(&layout).file("clients/global.toml", global);
    let server = serving(dir.path()).start().await;
    let character = read(dir.path(), "characters/alpha/aria.toml");
    let layouts = dir.path().join("clients/layouts");
    read_only(&layouts);
    let output = rename(&server, "alpha/aria", "alpha/bryn").await;
    fs::set_permissions(&layouts, fs::Permissions::from_mode(0o700)).unwrap();
    exits_naming(&output, 1, &[TWO]);
    assert_eq!(
        (
            read(dir.path(), TWO),
            read(dir.path(), "clients/global.toml"),
            read(dir.path(), "characters/alpha/aria.toml"),
            names(&server).await
        ),
        (
            layout,
            global.to_owned(),
            character,
            vec!["alpha/aria".to_owned()]
        )
    );
}

#[tokio::test]
async fn a_linked_layout_file_stays_a_link() {
    let dir = ConfigDir::base().file("clients/layouts/a.toml", &comms_of("[\"alpha/aria\"]"));
    let link = dir.path().join("clients/layouts/b.toml");
    std::os::unix::fs::symlink("a.toml", &link).unwrap();
    let server = serving(dir.path()).start().await;
    ok(&rename(&server, "alpha/aria", "alpha/bryn").await);
    assert_eq!(
        read(dir.path(), "clients/layouts/a.toml"),
        comms_of("[\"alpha/bryn\"]")
    );
    assert_eq!(fs::read_link(link).unwrap(), Path::new("a.toml"));
}

/// Asserts that a rename of `alpha/aria` with the layout file `old` of `text` exits with 1, names
/// that file and each of `texts`, and moves no character file.
async fn refused_for_a_layout(text: &str, texts: &[&str]) {
    let dir = ConfigDir::base().file("clients/layouts/old.toml", text);
    let server = serving(dir.path()).start().await;
    let output = rename(&server, "alpha/aria", "alpha/bryn").await;
    exits_naming(&output, 1, &[&["clients/layouts/old.toml"], texts].concat());
    assert_eq!(
        (
            exists(dir.path(), "characters/alpha/aria.toml"),
            exists(dir.path(), "characters/alpha/bryn.toml")
        ),
        (true, false)
    );
}

#[tokio::test]
async fn a_layout_file_that_does_not_load_refuses_the_rename() {
    refused_for_a_layout("place = [\"banana\"]\n", &["banana"]).await;
}

#[tokio::test]
async fn a_layout_file_in_an_old_form_names_the_migration() {
    let text = layout_with(COMMS, &["[outputs.comms]", "all_worlds = true"]);
    refused_for_a_layout(&text, &["mu migrate --apply"]).await;
}

/// The path of the layout file `game`, whose outputs can lose a world.
const GAME: &str = "clients/layouts/game.toml";

/// Runs the rename of `alpha/aria` to `gamma/gil` with the layout file `game` of `text`. It gives
/// the output, and asserts that the file holds `text` with the new name in each list.
async fn into_gamma(text: &str) -> Output {
    let dir = ConfigDir::base()
        .file("games/gamma.toml", BASE_GAME)
        .file(GAME, text);
    let server = serving(dir.path()).start().await;
    let output = rename(&server, "alpha/aria", "gamma/gil").await;
    assert_eq!(
        read(dir.path(), GAME),
        text.replace("alpha/aria", "gamma/gil")
    );
    output
}

/// Asserts that stderr of `output` is one line about the output `comms` of the layout `game`, with
/// each of `texts`.
fn one_line_of_comms(output: &Output, texts: &[&str]) {
    let error = stderr(output);
    let names = [GAME, "outputs.comms.worlds", "alpha/aria", "gamma/gil"];
    assert!(
        error.lines().count() == 1 && names.iter().chain(texts).all(|text| error.contains(text)),
        "{error}"
    );
}

#[tokio::test]
async fn a_pattern_that_no_longer_matches_gives_a_line() {
    let text = comms_of("[\"alpha/*\"]");
    let output = into_gamma(&text).await;
    ok(&output);
    one_line_of_comms(&output, &["\"alpha/*\""]);
    assert_eq!(stdout(&output), "alpha/aria: renamed to gamma/gil\n");
}

#[tokio::test]
async fn the_reply_of_a_rename_holds_the_line() {
    let dir = ConfigDir::base()
        .file("games/gamma.toml", BASE_GAME)
        .file(GAME, &comms_of("[\"alpha/*\"]"));
    let server = serving(dir.path()).start().await;
    let client = server.client();
    let aria = named(&client, "alpha/aria").await;
    let reply = client.rename_world(&aria, "gamma/gil").await.unwrap();
    let texts: Vec<&str> = reply
        .unmatched
        .iter()
        .map(|each| each.text.as_str())
        .collect();
    assert!(
        matches!(texts[..], [text] if text.contains(GAME) && text.contains("\"alpha/*\"")),
        "{texts:?}"
    );
    assert!(reply.failures.is_empty(), "{:?}", reply.failures);
}

#[tokio::test]
async fn two_patterns_that_matched_give_one_line() {
    let output = into_gamma(&comms_of("[\"alpha/*\", \"*/aria\", \"beta/*\"]")).await;
    ok(&output);
    one_line_of_comms(&output, &["\"alpha/*\" and \"*/aria\""]);
    assert!(!stderr(&output).contains("beta/*"), "{}", stderr(&output));
}

#[tokio::test]
async fn a_failed_last_step_beside_the_line() {
    let bin = tempfile::tempdir().unwrap();
    let text = comms_of("[\"alpha/*\"]");
    let files = [("games/gamma.toml", BASE_GAME), (GAME, text.as_str())];
    let (server, _dir) = with_op(bin.path(), r#"{"next_id": "abc123"}"#, &files).await;
    add_with_password(&server, "alpha/aria", ARIA_LOGIN, "made-up-pass").await;
    op_state(bin.path(), |state| {
        state["next_id"] = json!("new456");
        state["fail_commands"] = json!(["item delete"]);
    });
    let output = rename(&server, "alpha/aria", "gamma/gil").await;
    exits_naming(
        &output,
        1,
        &["outputs.comms.worlds", "op://MUSH/abc123/password"],
    );
}

#[tokio::test]
async fn a_list_that_still_matches_gives_no_line() {
    let text = layout_with(
        &[
            "output",
            "editor below main",
            "output as one right of main",
            "output as two below one",
            "output as three below two",
        ],
        &[
            "[outputs.one]",
            "worlds = [\"alpha/*\", \"alpha/aria\"]",
            "[outputs.two]",
            "worlds = [\"alpha/*\", \"gamma/*\"]",
            "[outputs.three]",
            "worlds = [\"*\"]",
        ],
    );
    let output = into_gamma(&text).await;
    ok(&output);
    assert_eq!(stderr(&output), "");
}

#[tokio::test]
async fn an_output_that_no_line_places_gives_no_line() {
    let text = layout_with(BARE, &["[outputs.comms]", "worlds = [\"alpha/*\"]"]);
    let output = into_gamma(&text).await;
    ok(&output);
    assert_eq!(stderr(&output), "");
}
