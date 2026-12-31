//! The client verbs on a joined server: a device with its own data directory reaches the server
//! over iroh, with no relay.

use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};

use mu_server::devices::store::DeviceFile;
use rustix::process::Signal;

use support::pairing::{
    Device, client_on, config_in, device_file, host, on, on_host_dir, paired_with,
};
use support::presence::{game_says, wait_position, wait_tabs, wait_text};
use support::process::{
    BOUND, PtyClient, ServerBuilder, ServerProcess, Session, TWO_WORLDS, lists_no_world, restart,
    wait_until,
};
use support::{ConfigDir, fails_naming, game_file, stderr, stdout};

mod support;

/// A server of [`with_files`] that does not run yet.
fn files_host() -> ServerBuilder {
    let builder = host();
    let game = game_file("127.0.0.1", 1, "");
    config_in(builder.dir())
        .file("games/alpha.toml", &game)
        .file("characters/alpha/aria.toml", "autoconnect = false\n");
    builder
}

/// A server with the world `alpha/aria` of its files, on an address where nothing listens, and a
/// device that paired with `args`.
async fn with_files(args: &[&str]) -> (ServerProcess, Device) {
    let server = files_host().start().await;
    let device = Device::new();
    paired_with(&server, &device, "laptop", args).await;
    (server, device)
}

/// A server with the fake world `alpha/aria`, and a device that paired with `args`.
async fn with_fake_world(args: &[&str]) -> (ServerProcess, Device) {
    let server = host().fake_worlds(&["alpha/aria"]).start().await;
    let device = Device::new();
    paired_with(&server, &device, "laptop", args).await;
    (server, device)
}

/// Waits until a row of `client` holds `text`.
async fn shows(client: &PtyClient, text: &str) {
    client
        .wait_rows(text, |rows| rows.iter().any(|row| row.contains(text)))
        .await;
}

/// Asserts that no file is in the runtime directory of `device`.
#[track_caller]
fn made_no_file(device: &Device) {
    let files = fs::read_dir(device.run.path()).unwrap();
    assert_eq!(files.count(), 0);
}

#[track_caller]
fn ok(output: &std::process::Output) {
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}\n{}",
        stderr(output),
        support::ended(output)
    );
}

#[tokio::test]
async fn a_client_on_a_joined_server() {
    let (_server, device) = with_fake_world(&[]).await;
    let mut client = client_on(&device).await;
    client.send(b"hello\r");
    shows(&client, "You say, \"hello\"").await;
    made_no_file(&device);
}

#[tokio::test]
async fn each_client_verb_reaches_a_joined_server() {
    let (_server, device) = with_files(&["--scope", "owner"]).await;
    let backup = device.data.path().join("backup.jsonl");
    for verb in [
        &["layout", "list"][..],
        &["config", "reload"],
        &["secret", "list"],
        &["journal", "backup", backup.to_str().unwrap()],
        &["world", "remove", "alpha/aria"],
    ] {
        ok(&device.mu(verb).await);
    }
    assert!(backup.exists());
    made_no_file(&device);
}

#[tokio::test]
async fn the_default_scope_cannot_remove_a_world() {
    let (_server, device) = with_files(&[]).await;
    ok(&device.mu(&["config", "reload"]).await);
    let output = device.mu(&["world", "remove", "alpha/aria"]).await;
    let text = "this needs the scope owner, and this client has the scope play";
    fails_naming(&output, &[text]);
}

#[tokio::test]
async fn the_scope_owner_can_remove_a_world() {
    let (server, device) = with_files(&["--scope", "owner"]).await;
    let output = device.mu(&["world", "remove", "alpha/aria"]).await;
    ok(&output);
    assert_eq!(stdout(&output), "alpha/aria: removed\n");
    lists_no_world(server.socket()).await;
}

#[tokio::test]
async fn a_joined_server_that_does_not_run() {
    let device = Device::joined(&["desk"]);
    let url = "mu://desk?connect_wait=1";
    let output = device.mu(&["config", "show", "--server", url]).await;
    fails_naming(&output, &["mu://desk", "1 s"]);
    made_no_file(&device);
}

#[tokio::test]
async fn a_verb_of_a_revoked_device() {
    let (server, device) = with_files(&[]).await;
    // A second device keeps iroh running, so the server itself refuses the first one.
    paired_with(&server, &Device::new(), "tablet", &[]).await;
    ok(&on(&server, &["device", "revoke", "laptop", "--yes"]).await);
    let output = device.mu(&["config", "reload"]).await;
    let text = "the server desk does not accept this device";
    fails_naming(&output, &["mu://desk", text, "mu pair", "mu join"]);
}

#[tokio::test]
async fn a_stop_of_a_joined_server() {
    let (_server, device) = with_files(&["--scope", "owner"]).await;
    let output = device
        .mu(&["server", "stop", "--server", "mu://desk"])
        .await;
    fails_naming(&output, &["mu://desk", "only on the host"]);
    ok(&device.mu(&["config", "reload"]).await);
}

#[tokio::test]
async fn a_running_client_of_a_revoked_device() {
    let (server, device) = with_fake_world(&[]).await;
    paired_with(&server, &Device::new(), "tablet", &[]).await;
    let client = client_on(&device).await;
    ok(&on(&server, &["device", "revoke", "laptop", "--yes"]).await);
    shows(&client, "does not accept this device").await;
}

#[tokio::test]
async fn an_import_into_a_joined_server() {
    // The server reads its files through a link. The directory that it names to a client then
    // holds other files, as on another machine.
    let builder = files_host();
    let dir = builder.dir().to_owned();
    let (conf, named, moved) = (dir.join("conf"), dir.join("named"), dir.join("moved"));
    fs::rename(&conf, &named).unwrap();
    symlink(&named, &conf).unwrap();
    let server = builder.start().await;
    fs::rename(&named, &moved).unwrap();
    fs::remove_file(&conf).unwrap();
    symlink(&moved, &conf).unwrap();
    ConfigDir::at(&dir, "named").file("characters/alpha/cora.toml", "");
    config_in(&dir).file("characters/alpha/borin.toml", "");

    let device = Device::new();
    paired_with(&server, &device, "laptop", &["--scope", "owner"]).await;
    let file = device.data.path().join("Config.txt");
    let text = "Version=329\nConnections\n{\nShortcuts\n{\n\"alpha\"\n{\nHost=\"127.0.0.1:1\"\n\
                Characters\n{\nAria\n{\n}\nBorin\n{\n}\nCora\n{\n}\n}\n}\n}\n}\n";
    fs::write(&file, text).unwrap();
    let output = device
        .mu(&["world", "import", "beipmu", file.to_str().unwrap()])
        .await;
    ok(&output);
    let shown = stdout(&output);
    assert!(shown.contains("alpha/aria: exists, not changed"), "{shown}");
    assert!(
        shown.contains("alpha/borin: exists, not changed"),
        "{shown}"
    );
    assert!(shown.contains("alpha/cora: added"), "{shown}");
    assert!(moved.join("characters/alpha/cora.toml").exists());
}

#[tokio::test]
async fn a_client_that_runs_during_a_new_pairing() {
    let (server, device) = with_fake_world(&["--scope", "read"]).await;
    let mut client = client_on(&device).await;
    paired_with(&server, &device, "laptop", &["--scope", "play"]).await;
    // The new pairing ends the old connection, and a text goes out only on the new one.
    client
        .wait_rows("the new connection", |rows| {
            rows.iter()
                .any(|row| row.contains("the client lost the server"))
                && !rows.first().unwrap().contains("disconnected")
        })
        .await;
    client.send(b"hello\r");
    shows(&client, "You say, \"hello\"").await;
}

/// Ends `server`, and starts another run in its directory after `change`.
async fn next_run(mut server: ServerProcess, change: impl FnOnce(&ServerProcess)) -> ServerProcess {
    server.signal(Signal::TERM);
    server.wait_exit().await;
    change(&server);
    let builder = ServerBuilder::new().in_dir(server.dir());
    on_host_dir(builder, support::pairing::NO_RELAYS)
        .start()
        .await
}

#[tokio::test]
async fn another_server_at_the_address() {
    let (server, device) = with_files(&[]).await;
    let _server = next_run(server, |server| {
        let other = server.dir().path().join("other.devices");
        drop(DeviceFile::open_or_create(&other).unwrap());
        let conn = rusqlite::Connection::open(device_file(server)).unwrap();
        conn.execute("ATTACH ?1 AS other", [other.to_str().unwrap()])
            .unwrap();
        let change = "UPDATE main.server SET private_key = (SELECT private_key FROM other.server)";
        assert_eq!(conn.execute(change, []).unwrap(), 1);
    })
    .await;
    let output = device.mu(&["config", "reload"]).await;
    fails_naming(&output, &["the key of the server is not the key of desk"]);
}

/// A device file of the format 1.
const DEVICES_1: &[u8] = include_bytes!("../../mu-server/tests/data/devices-format-1.db");

#[tokio::test]
async fn a_device_of_an_older_build_needs_no_new_pairing() {
    let (server, device) = with_files(&[]).await;
    let server = next_run(server, |server| {
        // The file of an older build with the keys of this server and of `laptop`.
        let now = device_file(server);
        let old = server.dir().path().join("old.devices");
        fs::write(&old, DEVICES_1).unwrap();
        fs::set_permissions(&old, fs::Permissions::from_mode(0o600)).unwrap();
        let conn = rusqlite::Connection::open(&old).unwrap();
        conn.execute("ATTACH ?1 AS now", [now.to_str().unwrap()])
            .unwrap();
        for change in [
            "UPDATE main.server SET (kind, private_key, iroh_key, port) = \
             (SELECT kind, private_key, iroh_key, port FROM now.server)",
            "UPDATE main.devices SET (kind, key_hash, public_key) = \
             (SELECT kind, key_hash, public_key FROM now.devices WHERE name = 'laptop') \
             WHERE name = 'laptop'",
        ] {
            assert_eq!(conn.execute(change, []).unwrap(), 1);
        }
        drop(conn);
        fs::rename(old, now).unwrap();
    })
    .await;
    support::succeeded(&device.mu(&["config", "show"]).await);
    let entries = support::pairing::entries(&server).await;
    assert!(entries.iter().any(|entry| entry["name"] == "laptop"));
}

#[tokio::test]
async fn a_restart_with_no_relay() {
    let (server, device) = with_files(&[]).await;
    let client = device.client();
    client.list_worlds().await.unwrap();
    restart(server.socket()).await;
    wait_until(BOUND, "an answer after the restart", async {
        while client.list_worlds().await.is_err() {}
    })
    .await;
    ok(&device.mu(&["config", "show"]).await);
}

/// A server with two worlds, a client on its socket and a client on a device that paired with
/// `args`. Both have the current world `alpha/aria`, and show the mark of `beta/bryn`.
async fn two_marks(args: &[&str]) -> (Session, PtyClient, PtyClient, Device) {
    let server = host().fake_worlds(TWO_WORLDS).start().await;
    let device = Device::new();
    paired_with(&server, &device, "laptop", args).await;
    let on_host = PtyClient::start(server.socket(), server.dir().path());
    let paired = client_on(&device).await;
    for client in [&on_host, &paired] {
        wait_tabs(client, "[alpha/aria] beta/bryn*").await;
    }
    (Session::on(server), on_host, paired, device)
}

const ALT_RIGHT: &[u8] = b"\x1b[1;3C";

#[tokio::test]
async fn a_paired_client_clears_the_mark_on_the_host() {
    let (_session, on_host, mut paired, _device) = two_marks(&[]).await;
    paired.send(ALT_RIGHT);
    wait_tabs(&on_host, "[alpha/aria] beta/bryn").await;
}

#[tokio::test]
async fn a_client_with_the_scope_read_clears_nothing() {
    let (mut session, on_host, mut paired, _device) = two_marks(&["--scope", "read"]).await;
    paired.send(ALT_RIGHT);
    wait_tabs(&paired, "alpha/aria [beta/bryn]").await;
    // A client reports at most one time each second. So the second report of the client on the
    // host comes after each report that the paired client could make of its change.
    let server = session.server.client();
    for text in ["one", "two", "three"] {
        let seq = game_says(&mut session, "alpha/aria", text).await;
        wait_position(&server, "alpha/aria", "main", seq).await;
    }
    wait_text(&on_host, "You say, \"three\"").await;
    wait_tabs(&on_host, "[alpha/aria] beta/bryn*").await;
    let devices = server.list_devices().await.unwrap();
    let laptop = devices.iter().find(|device| device.name == "laptop");
    assert!(!laptop.unwrap().attached);
}
