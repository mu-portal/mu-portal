//! `mu secret` on the binary, with a real server, and the 1Password store of the server with a
//! fake `op`.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::{Output, Stdio};

use mu_fake_server::{Script, ScriptedGame};
use mu_proto::{EventKind, WorldState};
use serde_json::Value;
use support::process::{ServerBuilder, ServerProcess, Session, named, server_url};
use support::{ConfigDir, OP_TOKEN, fake_op, mu_command, op_table, stderr, stdout};

mod support;

use support::SendText as _;

/// Runs `mu <args> --server <url of socket>` with stdin of exactly `input`.
async fn mu_on(socket: &Path, args: &[&str], input: &str) -> Output {
    use tokio::io::AsyncWriteExt as _;

    let url = server_url(socket);
    let mut all = args.to_vec();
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

/// Runs `mu secret <args>` on the server, with stdin of exactly `input`.
async fn secret(server: &ServerProcess, args: &[&str], input: &str) -> Output {
    let mut all = vec!["secret"];
    all.extend(args);
    mu_on(server.socket(), &all, input).await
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

/// A server of `dir` with the Keychain in memory.
async fn serving(dir: &Path) -> ServerProcess {
    ServerBuilder::new().arg("--config").arg(dir).start().await
}

/// Each run of the fake `op` of `dir`.
fn op_runs(dir: &Path) -> Vec<Value> {
    fs::read_to_string(dir.join("op-runs.jsonl"))
        .unwrap_or_default()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

/// A configuration directory whose `server.toml` runs `op` with the token in `OP_TOKEN`, and
/// `more` after that.
fn with_op(op: &Path, more: &str) -> ConfigDir {
    ConfigDir::empty().file("server.toml", &op_table(op, &format!("{OP_TOKEN}{more}")))
}

/// The fake `op` of the reference `op://MUSH/aria/password` with the value `s3cret-pw`.
const ARIA_OP: &str = r#"{"values": {"op://MUSH/aria/password": "s3cret-pw"}}"#;

#[tokio::test]
async fn set_the_token_of_1password() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).await;
    let output = secret(&server, &["set", "op-service-account"], "t0ken\n").await;
    ok(&output);
    assert_eq!(stdout(&output), "keychain:mu-server/op-service-account\n");
}

#[tokio::test]
async fn a_bad_name() {
    let output = mu_on(
        Path::new("/nonexistent/s.sock"),
        &["secret", "set", "../tok"],
        "",
    )
    .await;
    exits_naming(&output, 2, &["../tok"]);
}

#[tokio::test]
async fn a_name_at_the_limit() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).await;
    let long = "a".repeat(64);
    ok(&secret(&server, &["set", &long], "t0ken\n").await);
    let longer = "a".repeat(65);
    exits_naming(
        &secret(&server, &["set", &longer], "t0ken\n").await,
        2,
        &[&longer],
    );
    exits_naming(
        &secret(&server, &["set", ""], "t0ken\n").await,
        2,
        &["\"\""],
    );
}

// macOS always has the Keychain, so only a server on another system has none.
#[cfg(not(target_os = "macos"))]
#[tokio::test]
async fn no_keychain() {
    let dir = ConfigDir::empty();
    let server = ServerBuilder::new()
        .arg("--config")
        .arg(dir.path())
        .env("MU_KEYCHAIN", None::<&str>)
        .start()
        .await;
    let output = secret(&server, &["set", "tok"], "t0ken\n").await;
    exits_naming(&output, 1, &["no Keychain"]);
}

#[tokio::test]
async fn list_and_remove() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).await;
    ok(&secret(&server, &["set", "b-tok"], "t0ken\n").await);
    ok(&secret(&server, &["set", "a-tok"], "t0ken\n").await);
    let listed = secret(&server, &["list"], "").await;
    ok(&listed);
    assert_eq!(stdout(&listed), "a-tok\nb-tok\n");
    let removed = secret(&server, &["remove", "a-tok"], "").await;
    ok(&removed);
    assert_eq!(stdout(&removed), "a-tok: removed\n");
    assert_eq!(stdout(&secret(&server, &["list"], "").await), "b-tok\n");
}

#[tokio::test]
async fn a_world_item_is_no_server_secret() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).await;
    ok(&secret(&server, &["set", "b-tok"], "t0ken\n").await);
    let add = [
        "world",
        "add",
        "alpha/aria",
        "--host",
        "mux.example.org",
        "--port",
        "4201",
        "--type",
        "tinymux",
        "--login-name",
        "Aria",
    ];
    ok(&mu_on(server.socket(), &add, "s3cret-pw\n").await);
    assert_eq!(stdout(&secret(&server, &["list"], "").await), "b-tok\n");
}

#[tokio::test]
async fn remove_an_unknown_name() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).await;
    exits_naming(
        &secret(&server, &["remove", "nobody"], "").await,
        1,
        &["nobody"],
    );
}

#[tokio::test]
async fn a_variable_of_the_server() {
    let dir = ConfigDir::empty();
    let server = ServerBuilder::new()
        .arg("--config")
        .arg(dir.path())
        .env("ARIA_PW", Some("s3cret-pw"))
        .start()
        .await;
    let output = secret(&server, &["check", "env:ARIA_PW"], "").await;
    ok(&output);
    assert_eq!(stdout(&output), "env:ARIA_PW: readable\n");
    assert!(!stderr(&output).contains("s3cret-pw"));
}

#[tokio::test]
async fn not_a_reference() {
    let output = mu_on(
        Path::new("/nonexistent/s.sock"),
        &["secret", "check", "hunter2"],
        "",
    )
    .await;
    assert_eq!(output.status.code(), Some(2), "{}", support::ended(&output));
    assert!(!stderr(&output).contains("hunter2") && !stdout(&output).contains("hunter2"));
}

#[tokio::test]
async fn a_shared_socket_directory() {
    let dir = tempfile::tempdir().unwrap();
    let shared = dir.path().join("shared");
    fs::create_dir(&shared).unwrap();
    fs::set_permissions(&shared, fs::Permissions::from_mode(0o770)).unwrap();
    let output = mu_on(&shared.join("s.sock"), &["secret", "list"], "").await;
    exits_naming(&output, 1, &[shared.to_str().unwrap()]);
}

#[tokio::test]
async fn a_password_with_a_line_break() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).await;
    let output = secret(&server, &["set", "tok"], "a\rb\n").await;
    exits_naming(&output, 1, &["line break"]);
    assert_eq!(stdout(&secret(&server, &["list"], "").await), "");
}

#[tokio::test]
async fn four_stars_and_five_stars() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).await;
    exits_naming(
        &secret(&server, &["set", "tok"], "****\n").await,
        1,
        &["mask"],
    );
    ok(&secret(&server, &["set", "tok"], "*****\n").await);
}

#[tokio::test]
async fn a_test_keychain() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).await;
    ok(&secret(&server, &["set", "tok"], "t0ken\n").await);
    let output = secret(&server, &["check", "keychain:mu-server/tok"], "").await;
    ok(&output);
    assert_eq!(stdout(&output), "keychain:mu-server/tok: readable\n");
}

#[tokio::test]
async fn an_error_of_op() {
    let bin = tempfile::tempdir().unwrap();
    let op = fake_op(
        bin.path(),
        r#"{"mode": "fail", "stderr": "item not found\n"}"#,
    );
    let dir = with_op(&op, "");
    let server = ServerBuilder::new()
        .arg("--config")
        .arg(dir.path())
        .env("OP_TOKEN", Some("tok"))
        .start()
        .await;
    let output = secret(&server, &["check", "op://MUSH/aria/password"], "").await;
    exits_naming(&output, 1, &["op://MUSH/aria/password", "item not found"]);
}

#[tokio::test]
async fn an_error_of_op_that_repeats_the_reference() {
    let bin = tempfile::tempdir().unwrap();
    let op = fake_op(
        bin.path(),
        r#"{"mode": "fail", "stderr": "could not read secret 'op://MUSH/aria/password': network is unreachable\n"}"#,
    );
    let dir = with_op(&op, "");
    let server = ServerBuilder::new()
        .arg("--config")
        .arg(dir.path())
        .env("OP_TOKEN", Some("tok"))
        .start()
        .await;
    let output = secret(&server, &["check", "op://MUSH/aria/password"], "").await;
    exits_naming(
        &output,
        1,
        &["could not read secret '…': network is unreachable"],
    );
    let error = stderr(&output);
    assert_eq!(
        error.matches("op://MUSH/aria/password").count(),
        1,
        "{error}"
    );
}

#[tokio::test]
async fn another_op_program() {
    let root = tempfile::tempdir().unwrap();
    let bin = root.path().join("bin");
    fs::create_dir(&bin).unwrap();
    let op = fake_op(&bin, ARIA_OP);
    let dir = with_op(&op, "");
    let server = ServerBuilder::new()
        .arg("--config")
        .arg(dir.path())
        .env("OP_TOKEN", Some("tok"))
        .start()
        .await;
    ok(&secret(&server, &["check", "op://MUSH/aria/password"], "").await);
    assert_eq!(op_runs(&bin).len(), 1);
}

#[tokio::test]
async fn the_environment_of_op() {
    let bin = tempfile::tempdir().unwrap();
    let op = fake_op(bin.path(), ARIA_OP);
    let dir = with_op(&op, "");
    let server = ServerBuilder::new()
        .arg("--config")
        .arg(dir.path())
        .env("OP_TOKEN", Some("tok"))
        .env("OP_SESSION_x", Some("leak"))
        .env("OTHER", Some("leak"))
        .start()
        .await;
    ok(&secret(&server, &["check", "op://MUSH/aria/password"], "").await);
    let runs = op_runs(bin.path());
    let env = runs[0]["env"].as_object().unwrap();
    let mut names: Vec<&str> = env.keys().map(String::as_str).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "HOME",
            "OP_BIOMETRIC_UNLOCK_ENABLED",
            "OP_SERVICE_ACCOUNT_TOKEN",
            "PATH"
        ]
    );
    assert_eq!(env["OP_BIOMETRIC_UNLOCK_ENABLED"], "false");
    assert_eq!(runs[0]["stdin"], "");
}

#[tokio::test]
async fn op_has_no_terminal() {
    let bin = tempfile::tempdir().unwrap();
    let op = fake_op(bin.path(), ARIA_OP);
    let dir = with_op(&op, "");
    let server = ServerBuilder::new()
        .arg("--config")
        .arg(dir.path())
        .env("OP_TOKEN", Some("tok"))
        .start_on_pty()
        .await;
    let output = mu_on(
        server.socket(),
        &["secret", "check", "op://MUSH/aria/password"],
        "",
    )
    .await;
    ok(&output);
    assert_eq!(op_runs(bin.path())[0]["tty"], false);
}

#[tokio::test]
async fn no_token() {
    let bin = tempfile::tempdir().unwrap();
    let op = fake_op(bin.path(), ARIA_OP);
    let dir = ConfigDir::empty().file("server.toml", &op_table(&op, ""));
    let server = serving(dir.path()).await;
    let output = secret(&server, &["check", "op://MUSH/aria/password"], "").await;
    exits_naming(
        &output,
        1,
        &[
            "[secrets.onepassword]",
            "keychain:mu-server/op-service-account",
        ],
    );
    assert_eq!(op_runs(bin.path()), Vec::<Value>::new());
}

#[tokio::test]
async fn the_item_of_a_world() {
    let bin = tempfile::tempdir().unwrap();
    let op = fake_op(bin.path(), r#"{"next_id": "abc123"}"#);
    let dir = with_op(
        &op,
        "vault = \"MUSH\"\n[secrets]\nstore = \"onepassword\"\n",
    );
    let server = ServerBuilder::new()
        .arg("--config")
        .arg(dir.path())
        .env("OP_TOKEN", Some("tok"))
        .start()
        .await;
    let add = [
        "world",
        "add",
        "alpha/aria",
        "--host",
        "mux.example.org",
        "--port",
        "4201",
        "--tls",
        "--type",
        "tinymux",
        "--login-name",
        "Aria",
    ];
    ok(&mu_on(server.socket(), &add, "s3cret-pw\n").await);
    let runs = op_runs(bin.path());
    let create = runs
        .iter()
        .find(|run| run["args"][0] == "item" && run["args"][1] == "create")
        .expect("an op item create");
    let args: Vec<&str> = create["args"]
        .as_array()
        .unwrap()
        .iter()
        .map(|arg| arg.as_str().unwrap())
        .collect();
    assert!(
        args.windows(2).any(|pair| pair == ["--vault", "MUSH"]),
        "{args:?}"
    );
    for run in &runs {
        assert!(!run["args"].to_string().contains("s3cret-pw"), "{run}");
    }
    let template: Value = serde_json::from_str(create["stdin"].as_str().unwrap()).unwrap();
    assert_eq!(template["category"], "LOGIN");
    assert_eq!(template["title"], "mu alpha/aria");
    assert_eq!(template["tags"], serde_json::json!(["mu"]));
    assert_eq!(
        template["urls"][0]["href"],
        "telnets://mux.example.org:4201"
    );
    let field = |label: &str| {
        template["fields"]
            .as_array()
            .unwrap()
            .iter()
            .find(|field| field["label"] == label)
            .unwrap_or_else(|| panic!("the field {label}"))
            .clone()
    };
    assert_eq!(field("username")["value"], "Aria");
    assert_eq!(field("password")["value"], "s3cret-pw");
    assert_eq!(field("world")["value"], "alpha/aria");
    assert_eq!(field("world")["section"]["label"], "mu");
    assert_eq!(field("type")["value"], "tinymux");
    assert_eq!(field("type")["section"]["label"], "mu");
    let character = fs::read_to_string(dir.path().join("characters/alpha/aria.toml")).unwrap();
    assert!(
        character.contains("secret = \"op://MUSH/abc123/password\""),
        "{character}"
    );
}

#[tokio::test]
async fn the_token_is_gone_at_a_reconnect() {
    let script = Script::new()
        .wait_for("connect Aria s3cret-pw\r\n")
        .send("welcome\r\n")
        .wait_for("bye\r\n")
        .close();
    let game = ScriptedGame::new(script);
    let listening = game.listen().await.unwrap();
    let bin = tempfile::tempdir().unwrap();
    let op = fake_op(bin.path(), ARIA_OP);
    // The token is at its default place, which is the Keychain.
    let settings = op_table(&op, "");
    let character = "[login]\nname = \"Aria\"\nsecret = \"op://MUSH/aria/password\"\n";
    let dir =
        ConfigDir::tcp_world(listening.addr().port(), character).file("server.toml", &settings);
    let mut session = Session::on(serving(dir.path()).await);
    ok(&secret(&session.server, &["set", "op-service-account"], "t0ken\n").await);
    session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    session.line("alpha/aria", "welcome").await;
    ok(&secret(&session.server, &["remove", "op-service-account"], "").await);
    session.client.send_text("alpha/aria", "bye").await.unwrap();
    session
        .until("the failed read", |event| {
            event.kind == EventKind::EVENT_KIND_DISCONNECTED
                && event.text.contains("op://MUSH/aria/password")
        })
        .await;
    let worlds = session.client.list_worlds().await.unwrap();
    assert_eq!(
        worlds[0].state.as_known(),
        Some(WorldState::WORLD_STATE_DISCONNECTED)
    );
    assert_eq!(op_runs(bin.path()).len(), 1);
}
