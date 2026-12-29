//! The drafts of `mu client` on the built binary: each test has a data directory of its own, and
//! its clients share it.

use std::fs;
use std::path::{Path, PathBuf};

use mu_proto::WorldState;
use rusqlite::{Connection, OpenFlags};
use support::process::{
    Answers, BOUND, PtyClient, ServerBuilder, ServerProcess, Session, TWO_WORLDS, private_tempdir,
    server_url, wait_until,
};
use support::{ConfigDir, mu_async, stderr};
use tempfile::TempDir;

mod support;

/// The rows below the editor in the layout `default`: a rule and the statusline.
const BELOW_THE_EDITOR: usize = 2;

/// A data directory for the clients of one test.
struct Data(TempDir);

impl Data {
    fn new() -> Self {
        Self(private_tempdir())
    }

    fn file(&self) -> PathBuf {
        self.0.path().join("mu").join("drafts.db")
    }

    /// Starts a client on `server`, and waits until it shows `world` as the current world.
    async fn client(&self, server: &ServerProcess, world: &str) -> PtyClient {
        let client = PtyClient::start_args(
            server.socket(),
            server.dir().path(),
            Answers::Default,
            &[],
            &[("XDG_DATA_HOME", Some(self.0.path().as_os_str()))],
        );
        let current = format!("[{world}]");
        client
            .wait_top("the current world", |top| top.contains(&current))
            .await;
        client
    }

    /// Starts a client on `session`, whose worlds sent their greeting. A client drops each key
    /// during the load of the journal, so this waits until the load gave the greeting.
    async fn loaded_client(&self, session: &Session) -> PtyClient {
        let client = self.client(&session.server, "alpha/aria").await;
        client.wait_greeting().await;
        client
    }

    /// The text of each draft in the file, or none before the client made the file.
    fn texts(&self) -> Vec<String> {
        let flags = OpenFlags::SQLITE_OPEN_READ_ONLY;
        let Ok(conn) = Connection::open_with_flags(self.file(), flags) else {
            return Vec::new();
        };
        let Ok(mut statement) = conn.prepare("SELECT text FROM drafts ORDER BY text") else {
            return Vec::new();
        };
        let rows = statement.query_map([], |row| row.get("text")).unwrap();
        rows.filter_map(Result::ok).collect()
    }

    async fn wait_texts(&self, texts: &[&str]) {
        wait_until(BOUND, format_args!("the drafts {texts:?}"), async {
            while self.texts() != texts {
                tokio::task::yield_now().await;
            }
        })
        .await;
    }
}

/// Waits until the last rows of the editor are `lines`.
async fn editor_shows(client: &PtyClient, lines: &[&str]) {
    let what = format!("the editor with {lines:?}");
    client
        .wait_rows(&what, |rows| {
            let end = rows.len() - BELOW_THE_EDITOR;
            let shown = rows[end - lines.len()..end].iter();
            shown.map(|row| row.trim_end()).eq(lines.iter().copied())
        })
        .await;
}

/// Presses Ctrl+C two times, and waits for the end of the client with the status 0.
async fn quit(mut client: PtyClient) {
    client.send(b"\x03\x03");
    let status = client.exit_within(BOUND).await.expect("the client exits");
    assert!(status.success(), "{status:?}");
}

#[tokio::test]
async fn a_draft_of_two_lines_survives_a_quit() {
    let session = Session::with_worlds(TWO_WORLDS).await;
    let data = Data::new();
    let mut client = data.loaded_client(&session).await;
    client.send(b"one\ntwo");
    editor_shows(&client, &["one", "two"]).await;
    quit(client).await;
    let mut client = data.loaded_client(&session).await;
    editor_shows(&client, &["one", "two"]).await;
    client.send(b"x");
    editor_shows(&client, &["one", "twox"]).await;
}

#[tokio::test]
async fn a_quit_at_once_after_a_key() {
    let session = Session::with_worlds(TWO_WORLDS).await;
    let data = Data::new();
    let mut client = data.loaded_client(&session).await;
    client.send(b"one\x03\x03");
    let status = client.exit_within(BOUND).await.expect("the client exits");
    assert!(status.success(), "{status:?}");
    assert_eq!(data.texts(), ["one"]);
    let client = data.loaded_client(&session).await;
    editor_shows(&client, &["one"]).await;
}

#[tokio::test]
async fn a_draft_survives_a_kill() {
    let session = Session::with_worlds(TWO_WORLDS).await;
    let data = Data::new();
    let mut client = data.loaded_client(&session).await;
    client.send(b"one");
    data.wait_texts(&["one"]).await;
    client.kill();
    let status = client.exit_within(BOUND).await.expect("the client exits");
    assert!(!status.success(), "{status:?}");
    let client = data.loaded_client(&session).await;
    editor_shows(&client, &["one"]).await;
}

#[tokio::test]
async fn a_sent_draft_does_not_come_back() {
    let session = Session::with_worlds(TWO_WORLDS).await;
    let data = Data::new();
    let mut client = data.loaded_client(&session).await;
    client.send(b"one");
    data.wait_texts(&["one"]).await;
    client.send(b"\r");
    data.wait_texts(&[]).await;
    quit(client).await;
    assert_eq!(data.texts(), [""; 0]);
}

/// A server with the worlds of `config`, none of which is connected.
async fn idle_server(config: &ConfigDir) -> Session {
    let session = Session::start(ServerBuilder::new().arg("--config").arg(config.path())).await;
    let worlds = session.client.list_worlds().await.unwrap();
    let down = WorldState::WORLD_STATE_DISCONNECTED;
    assert!(worlds.iter().all(|world| world.state == down), "{worlds:?}");
    session
}

#[tokio::test]
async fn a_draft_follows_a_renamed_world() {
    // No client connects the world, so nothing listens on its port.
    let config = ConfigDir::tcp_world(1, "autoconnect = false\n");
    let session = idle_server(&config).await;
    let data = Data::new();
    let mut client = data.client(&session.server, "alpha/aria").await;
    client.send(b"one\x03\x03");
    let status = client.exit_within(BOUND).await.expect("the client exits");
    assert!(status.success(), "{status:?}");
    let url = server_url(session.server.socket());
    let verb = [
        "world",
        "rename",
        "alpha/aria",
        "alpha/anna",
        "--server",
        &url,
    ];
    let output = mu_async(&verb, &[]).await;
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let client = data.client(&session.server, "alpha/anna").await;
    editor_shows(&client, &["one"]).await;
}

#[tokio::test]
async fn a_second_client_has_its_own_drafts() {
    let session = Session::with_worlds(TWO_WORLDS).await;
    let data = Data::new();
    let mut first = data.loaded_client(&session).await;
    first.send(b"one");
    data.wait_texts(&["one"]).await;
    let mut second = data.loaded_client(&session).await;
    second.send(b"two");
    data.wait_texts(&["one", "two"]).await;
    editor_shows(&second, &["two"]).await;
    quit(first).await;
    quit(second).await;
    // The newest draft comes first, and the next client gets the other one.
    let next = data.loaded_client(&session).await;
    editor_shows(&next, &["two"]).await;
    let last = data.loaded_client(&session).await;
    editor_shows(&last, &["one"]).await;
}

#[tokio::test]
async fn a_file_that_is_no_database() {
    let session = Session::with_worlds(TWO_WORLDS).await;
    let data = Data::new();
    make_private_dir(data.file().parent().unwrap());
    make_private_file(&data.file(), "not a database");
    let mut client = data.loaded_client(&session).await;
    client
        .wait_rows("the warning", |rows| {
            rows.concat().contains("the drafts are not saved")
        })
        .await;
    client.send(b"one");
    editor_shows(&client, &["one"]).await;
    quit(client).await;
    assert_eq!(fs::read_to_string(data.file()).unwrap(), "not a database");
}

fn make_private_dir(path: &Path) {
    use std::os::unix::fs::DirBuilderExt as _;
    fs::DirBuilder::new().mode(0o700).create(path).unwrap();
}

fn make_private_file(path: &Path, text: &str) {
    use std::os::unix::fs::PermissionsExt as _;
    fs::write(path, text).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
}

#[tokio::test]
async fn a_quit_while_the_file_takes_no_write() {
    let session = Session::with_worlds(TWO_WORLDS).await;
    let data = Data::new();
    let mut client = data.loaded_client(&session).await;
    client.send(b"one");
    data.wait_texts(&["one"]).await;
    let holder = Connection::open(data.file()).unwrap();
    holder.execute_batch("BEGIN EXCLUSIVE").unwrap();
    client.send(b"x");
    editor_shows(&client, &["onex"]).await;
    client.send(b"\x03\x03");
    let status = client.exit_within(BOUND).await.expect("the client exits");
    assert!(status.success(), "{status:?}");
    let output = String::from_utf8_lossy(&client.output()).into_owned();
    let warning = "mu client: warning: the drafts are not saved: the last save did not end";
    assert!(output.trim_end().ends_with(warning), "{output:?}");
    holder.execute_batch("ROLLBACK").unwrap();
    assert_eq!(data.texts(), ["one"]);
}
