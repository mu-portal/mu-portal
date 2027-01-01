//! The drafts of `mu client` on the built binary: each test has a data directory of its own, and
//! its clients share it.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use mu_proto::WorldState;
use rusqlite::{Connection, OpenFlags};
use support::presence::wait_free;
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
        self.client_of(server, world, "default").await
    }

    /// Starts a client of the surface `surface`, whose first current world is `world`. No other client
    /// runs the surface then.
    async fn client_of(&self, server: &ServerProcess, world: &str, surface: &str) -> PtyClient {
        wait_free(&server.client(), surface).await;
        let args = ["--surface", surface].map(OsStr::new);
        let client = PtyClient::start_args(
            server.socket(),
            server.dir().path(),
            Answers::Default,
            &args,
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
        self.loaded_client_of(session, "default").await
    }

    /// As [`Self::loaded_client`], for the surface `surface`.
    async fn loaded_client_of(&self, session: &Session, surface: &str) -> PtyClient {
        let client = self.client_of(&session.server, "alpha/aria", surface).await;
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

/// Quits with Ctrl+C and Enter, and waits for the end of the client with the status 0.
async fn quit(mut client: PtyClient) {
    client.quit().await;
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
    client.send(b"one\x03");
    client.wait_question().await;
    client.send(b"\r");
    client.ends_well().await;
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
    client.send(b"one\x03");
    client.wait_question().await;
    client.send(b"\r");
    client.ends_well().await;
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
    let mut second = data.loaded_client_of(&session, "other").await;
    second.send(b"two");
    data.wait_texts(&["one", "two"]).await;
    editor_shows(&second, &["two"]).await;
    quit(first).await;
    quit(second).await;
    // The newest draft comes first, and the next client gets the other one.
    let next = data.loaded_client(&session).await;
    editor_shows(&next, &["two"]).await;
    let last = data.loaded_client_of(&session, "other").await;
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

/// The start of the line on stderr that a quit writes for a draft that is not saved.
const NOT_SAVED: &str = "mu client: warning: the drafts are not saved: ";

/// Quits with Ctrl+C and Enter. The question tells that an unsaved draft is lost if `is_lost`.
async fn quit_with_a_draft(client: &mut PtyClient, is_lost: bool) {
    const LOST: &str = "unsaved drafts are lost";
    client.send(b"\x03");
    client.wait_question().await;
    if is_lost {
        // A save can still run when the question opens, and the row shows after it failed.
        wait_text(client, LOST).await;
    }
    let rows = client.rows();
    let tells = rows.iter().any(|row| row.contains(LOST));
    assert_eq!(tells, is_lost, "{rows:#?}");
    client.send(b"\r");
    client.ends_well().await;
}

#[tokio::test]
async fn a_quit_with_a_file_that_is_no_database() {
    let session = Session::with_worlds(TWO_WORLDS).await;
    for (text, is_named) in [("one", true), ("", false)] {
        let data = Data::new();
        make_private_dir(data.file().parent().unwrap());
        make_private_file(&data.file(), "not a database");
        let mut client = data.loaded_client(&session).await;
        wait_text(&client, "the drafts are not saved").await;
        client.send(text.as_bytes());
        editor_shows(&client, &[text]).await;
        quit_with_a_draft(&mut client, is_named).await;
        let output = String::from_utf8_lossy(&client.output()).into_owned();
        assert_eq!(output.contains(NOT_SAVED), is_named, "{text:?}: {output:?}");
    }
}

/// A client that finds no place for the file of the drafts.
fn client_with_no_data(session: &Session) -> PtyClient {
    PtyClient::start_args(
        session.server.socket(),
        session.server.dir().path(),
        Answers::Default,
        &[],
        &[("XDG_DATA_HOME", None), ("HOME", None)],
    )
}

#[tokio::test]
async fn a_quit_command_with_no_data_directory() {
    let session = Session::with_worlds(TWO_WORLDS).await;
    let mut client = client_with_no_data(&session);
    client.wait_greeting().await;
    client.send(b"/client-quit\r");
    client.ends_well().await;
}

#[tokio::test]
async fn a_quit_with_no_data_directory() {
    let session = Session::with_worlds(TWO_WORLDS).await;
    for (text, is_named) in [("one", true), ("", false)] {
        wait_free(&session.server.client(), "default").await;
        let mut client = client_with_no_data(&session);
        client.wait_greeting().await;
        client.send(text.as_bytes());
        editor_shows(&client, &[text]).await;
        quit_with_a_draft(&mut client, is_named).await;
        let output = String::from_utf8_lossy(&client.output()).into_owned();
        let line = format!("{NOT_SAVED}this client has no file for the drafts");
        assert_eq!(output.contains(&line), is_named, "{text:?}: {output:?}");
        assert_eq!(output.contains(NOT_SAVED), is_named, "{text:?}: {output:?}");
    }
}

/// Waits until the screen shows `text` in one row.
async fn wait_text(client: &PtyClient, text: &str) {
    client
        .wait_rows(text, |rows| rows.iter().any(|row| row.contains(text)))
        .await;
}

/// Leaves the free draft `two` in the editor of `beta/bryn`.
async fn leave_two(data: &Data, session: &Session) {
    // A surface starts in its last world, and the clients of the tests start in the first one.
    let mut client = data.loaded_client_of(session, "left").await;
    client.send(b"/world-switch beta/bryn\r");
    client
        .wait_top("the world of Bryn", |top| top.contains("[beta/bryn]"))
        .await;
    client.send(b"two");
    data.wait_texts(&["two"]).await;
    quit(client).await;
}

/// Opens the list of the drafts through the list of the commands, so a text in the editor stays.
/// Then it goes on to the drafts of all worlds, and waits for the row of `two`.
async fn open_list(client: &mut PtyClient) {
    // Ctrl+Shift+P.
    client.send(b"\x1b[112;6u");
    wait_text(client, "╭Commands").await;
    client.send(b"draft-list\r");
    // The argument of the entry, whose last value is `*`.
    wait_text(client, "│ *  ").await;
    client.send(b"\r");
    wait_text(client, "Drafts: alpha/aria").await;
    // Ctrl+W, after the list has its drafts.
    wait_text(client, "more in other worlds").await;
    client.send(b"\x17");
    wait_text(client, "Drafts: all worlds").await;
    client
        .wait_rows("the draft two", |rows| {
            rows.iter()
                .any(|row| row.contains("beta/bryn") && row.contains("two"))
        })
        .await;
}

#[tokio::test]
async fn two_clients_pull_one_draft() {
    let session = Session::with_worlds(TWO_WORLDS).await;
    let data = Data::new();
    leave_two(&data, &session).await;
    let mut first = data.loaded_client(&session).await;
    let mut second = data.loaded_client_of(&session, "other").await;
    open_list(&mut first).await;
    open_list(&mut second).await;
    first.send(b"\r");
    editor_shows(&first, &["two"]).await;
    second.send(b"\r");
    wait_text(&second, "another client uses this draft").await;
    // The list loaded again. The draft belongs to the editor of the first client now.
    second
        .wait_rows("the draft in use", |rows| {
            rows.iter()
                .any(|row| row.contains("alpha/aria") && row.contains("in use"))
        })
        .await;
    editor_shows(&second, &[""]).await;
}

#[tokio::test]
async fn a_pull_and_then_a_restart() {
    let session = Session::with_worlds(TWO_WORLDS).await;
    let data = Data::new();
    leave_two(&data, &session).await;
    let mut client = data.loaded_client(&session).await;
    client.send(b"one");
    editor_shows(&client, &["one"]).await;
    open_list(&mut client).await;
    client.send(b"\r");
    editor_shows(&client, &["two"]).await;
    quit(client).await;
    assert_eq!(data.texts(), ["one", "two"]);
    let client = data.loaded_client(&session).await;
    editor_shows(&client, &["two"]).await;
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
    client.quit().await;
    let output = String::from_utf8_lossy(&client.output()).into_owned();
    let warning = format!("{NOT_SAVED}the last save did not end");
    assert!(output.trim_end().ends_with(&warning), "{output:?}");
    holder.execute_batch("ROLLBACK").unwrap();
    assert_eq!(data.texts(), ["one"]);
}
