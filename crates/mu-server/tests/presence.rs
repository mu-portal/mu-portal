//! The presence of the devices on a real server: its calls, its file, and what a restart, a
//! rename and a restore do to it.

mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use connectrpc::ErrorCode;
use connectrpc::client::{ClientConfig, Http2Connection, SharedHttp2Connection};
use mu_config::DeviceName;
use mu_config::stream::Streams;
use mu_core::world::DirSnapshot;
use mu_core::{EventKind, FileJournal, Journal, MemoryJournal, NewEvent, Source};
use mu_identity::endpoint::Sockets;
use mu_identity::key::PrivateKey;
use mu_identity::relays::Relays;
use mu_proto as proto;
use mu_server::devices::Devices;
use mu_server::devices::store::{Device, DeviceFile, NewDevice};
use mu_server::{Control, HostBuilder, Identity, Scope, UnixSocket};
use proto::__buffa::oneof::report_presence_request::Current;
use proto::{PresenceRecord, ReportPresenceRequest, WatchPresenceResponse};
use tempfile::TempDir;
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

use support::{
    Log, NO_WORLD, OpenSurface, Reader, Reporter, backup_of, bounded, holds, named, position,
    position_by_id,
};

const ARIA: &str = "alpha/aria";
const ANN: &str = "alpha/ann";

/// Records `count` lines of `alpha/aria`.
fn record(journal: &dyn Journal, count: usize) {
    for _ in 0..count {
        let line = NewEvent {
            world: ARIA.parse().unwrap(),
            kind: EventKind::Line,
            source: Source::Game,
            text: "a line".to_owned(),
            depth: 0,
            metadata: mu_core::Metadata::default(),
            streams: Streams::main(),
            ways: mu_config::Ways::NONE,
        };
        journal.append(&line).unwrap();
    }
}

/// The directory of a server with the worlds `alpha/aria` and `alpha/bryn`, which never connect by
/// themselves.
struct Home(TempDir);

impl Home {
    fn new() -> Self {
        let mode = fs::Permissions::from_mode(0o700);
        let dir = tempfile::Builder::new().permissions(mode).tempdir();
        let home = Self(dir.unwrap());
        home.game(9);
        home.write("config/characters/alpha/aria.toml", "autoconnect = false\n");
        home.write("config/characters/alpha/bryn.toml", "autoconnect = false\n");
        home
    }

    fn path(&self, path: &str) -> PathBuf {
        self.0.path().join(path)
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.path(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    /// Gives the game of the worlds the port `port` of this machine.
    fn game(&self, port: u16) {
        let game = format!("extends = \"tinymux\"\nhost = \"127.0.0.1\"\nport = {port}\n");
        self.write("config/games/alpha.toml", &game);
    }

    /// The file of the presence.
    fn file(&self) -> PathBuf {
        self.path("journal.db.presence")
    }

    /// The file of the devices.
    fn devices(&self) -> PathBuf {
        self.path("journal.db.devices")
    }

    /// Opens a journal in a file.
    fn journal(&self) -> FileJournal {
        FileJournal::open(&self.path("journal.db")).unwrap()
    }

    /// The parts of a server on `journal`.
    fn host(&self, journal: Arc<dyn Journal>) -> HostBuilder {
        builder(self.0.path(), journal)
    }

    /// Starts a server on `journal`.
    fn start(&self, journal: Arc<dyn Journal>) -> Server {
        Server::start(self.0.path(), self.host(journal))
    }
}

/// The parts of a server on `journal` with its files in `dir`.
fn builder(dir: &Path, journal: Arc<dyn Journal>) -> HostBuilder {
    let config = dir.join("config");
    let devices = Some(dir.join("journal.db.devices"));
    HostBuilder::new(Some(&config), DirSnapshot::take(&config).unwrap())
        .journal(journal)
        .presence_file(Some(dir.join("journal.db.presence")))
        .devices(devices_of(devices, "desk"))
}

/// The devices of a machine with the host name `host_name`, with their file at `path`.
fn devices_of(path: Option<PathBuf>, host_name: &str) -> Devices {
    let relays = Some(Relays::Named(Vec::new()));
    Devices::new(path, relays, Sockets::Loopback, host_name)
}

/// A server that runs until the test stops or drops it.
struct Server {
    socket: PathBuf,
    stop: Option<oneshot::Sender<()>>,
    task: JoinHandle<()>,
}

impl Drop for Server {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl Server {
    /// Starts the server of `host` with its socket in `dir`.
    fn start(dir: &Path, host: HostBuilder) -> Self {
        let socket = dir.join("s.sock");
        let served = UnixSocket::bind(&socket).unwrap();
        let host = host.open().unwrap();
        let identity = Identity {
            version: "test".to_owned(),
            binary_size: 0,
            binary_modified_ns: 0,
        };
        let control = Control::new(identity, Box::new(|| Box::pin(async { Ok(()) })));
        let (stop, stopped) = oneshot::channel::<()>();
        let task = tokio::spawn(async move {
            let stopped = async move {
                let _ = stopped.await;
            };
            host.serve(served, control, stopped).await.unwrap();
        });
        Self {
            socket,
            stop: Some(stop),
            task,
        }
    }

    /// Stops the server as a signal does, and waits for its end.
    async fn stop(mut self) {
        self.stop.take().unwrap().send(()).unwrap();
        bounded("the end of the server", &mut self.task)
            .await
            .unwrap();
    }

    /// A client of one service, which `client` makes.
    fn client<C>(&self, client: impl FnOnce(SharedHttp2Connection, ClientConfig) -> C) -> C {
        let authority = axum::http::Uri::from_static("http://localhost");
        let connection = Http2Connection::lazy_unix(&self.socket, authority.clone()).shared(16);
        client(connection, ClientConfig::new(authority))
    }

    /// Renames the world `old` to `new`.
    async fn rename(&self, old: &str, new: &str) -> Result<(), ErrorCode> {
        let request = proto::RenameWorldRequest {
            world_id: self.id_of(old).await,
            new_world: new.to_owned(),
            ..Default::default()
        };
        let worlds = self.client(proto::WorldServiceClient::new);
        let answer = bounded("the rename", worlds.rename_world(request)).await;
        answer.map(drop).map_err(|error| error.code)
    }

    /// Runs the surface `default` of the host, and opens a call of `ReportPresence` that sends
    /// `first`.
    async fn report(&self, first: ReportPresenceRequest) -> Reporter {
        self.report_as("default", first).await
    }

    /// Runs the surface `surface` of the host, and opens a call of `ReportPresence` that sends
    /// `first`.
    async fn report_as(&self, surface: &str, first: ReportPresenceRequest) -> Reporter {
        let surfaces = self.client(proto::SurfaceServiceClient::new);
        let surface = OpenSurface::open(&surfaces, surface).await;
        Reporter::open(self.client(proto::PlayServiceClient::new), surface, first)
    }

    async fn watch(&self) -> Reader {
        Reader::open(&self.client(proto::ViewServiceClient::new)).await
    }

    /// The field `id` of the world `world` in `ListWorlds`.
    async fn id_of(&self, world: &str) -> String {
        support::id_of(&self.client(proto::ViewServiceClient::new), world).await
    }

    /// The state now.
    async fn state(&self) -> State {
        self.until(|_| true).await
    }

    /// The state after the first message of a new reader that `is_there` takes.
    async fn until(&self, is_there: impl Fn(&WatchPresenceResponse) -> bool) -> State {
        let mut reader = self.watch().await;
        let mut state = State::default();
        let waits = async {
            loop {
                let message = reader.next().await;
                let is_there = is_there(&message);
                state.take(message);
                if is_there {
                    return;
                }
            }
        };
        bounded("the state", waits).await;
        state
    }
}

/// What a reader knows after its messages.
#[derive(Default)]
struct State {
    /// The records in the order of the names.
    records: Vec<PresenceRecord>,
    positions: std::collections::BTreeMap<(String, String), u64>,
    /// The id of the world of each position, by the name of the world.
    ids: std::collections::BTreeMap<String, String>,
}

impl State {
    /// The record of `name`.
    fn record(&self, name: &str) -> Option<&PresenceRecord> {
        self.records.iter().find(|record| record.name == name)
    }

    /// Each position of the person as `<world> <stream> <number>`.
    fn positions(&self) -> Vec<String> {
        let positions = self.positions.iter();
        positions
            .map(|((world, stream), seq)| format!("{world} {stream} {seq}"))
            .collect()
    }

    fn take(&mut self, message: WatchPresenceResponse) {
        if message.whole {
            self.positions.clear();
        }
        self.records = message.records;
        for position in message.positions {
            self.ids.insert(position.world.clone(), position.world_id);
            let key = (position.world, position.stream);
            self.positions.insert(key, position.seq);
        }
    }
}

/// A report on `journal` with the positions of `alpha/aria`. The current
/// world is `alpha/aria`. The report names the world by the id that `journal` holds for it now.
fn a_report(journal: &dyn Journal, positions: &[(&str, u64)]) -> ReportPresenceRequest {
    let aria = journal
        .world_id(&ARIA.parse().unwrap())
        .unwrap()
        .to_string();
    ReportPresenceRequest {
        journal_id: journal.journal_id().to_string(),
        positions: positions
            .iter()
            .map(|(stream, seq)| position_by_id(&aria, stream, *seq))
            .collect(),
        current: Some(Current::CurrentWorldId(aria)),
        ..Default::default()
    }
}

/// A value of a report that says that the client has no current world.
fn no_current_world() -> Current {
    proto::NoCurrentWorld::default().into()
}

fn memory(events: usize) -> Arc<MemoryJournal> {
    let journal = Arc::new(MemoryJournal::new(16).unwrap());
    record(journal.as_ref(), events);
    journal
}

#[tokio::test]
async fn a_client_attaches_and_leaves() {
    let (home, journal) = (Home::new(), memory(0));
    let server = home.start(journal.clone());
    let mut reader = server.watch().await;
    assert_eq!(reader.next().await.records, []);
    let desk = server.report(a_report(journal.as_ref(), &[])).await;
    reader.until(|message| holds(message, "desk", true)).await;
    assert_eq!(desk.leave().await, Ok(()));
    reader.until(|message| holds(message, "desk", false)).await;
}

#[tokio::test]
async fn a_client_that_breaks_its_connection_leaves() {
    let (home, journal) = (Home::new(), memory(0));
    let server = home.start(journal.clone());
    let desk = server.report(a_report(journal.as_ref(), &[])).await;
    server.until(|message| holds(message, "desk", true)).await;
    desk.call.abort();
    server.until(|message| holds(message, "desk", false)).await;
}

#[tokio::test]
async fn a_client_that_only_reads() {
    let home = Home::new();
    let server = home.start(memory(0));
    let mut reader = server.watch().await;
    reader.next().await;
    let view = server.client(proto::ViewServiceClient::new);
    view.list_worlds(proto::ListWorldsRequest::default())
        .await
        .unwrap();
    assert_eq!(server.state().await.records, []);
}

#[tokio::test]
async fn a_change_reaches_a_reader() {
    let (home, journal) = (Home::new(), memory(50));
    let server = home.start(journal.clone());
    let mut reader = server.watch().await;
    let first = reader.next().await;
    assert!(first.whole);
    assert_eq!(first.journal_id, journal.journal_id().to_string());
    let _desk = server
        .report(a_report(journal.as_ref(), &[("main", 10)]))
        .await;
    let message = reader.first(|message| holds(message, "desk", true)).await;
    assert!(!message.whole);
    assert_eq!(named(&message), [position(ARIA, "main", 10)]);
}

#[tokio::test]
async fn a_slow_reader_gets_the_last_state() {
    let (home, journal) = (Home::new(), memory(1000));
    let server = home.start(journal.clone());
    let mut reader = server.watch().await;
    let desk = server.report(a_report(journal.as_ref(), &[])).await;
    for seq in 1..=1000 {
        desk.send(a_report(journal.as_ref(), &[("main", seq)]));
    }
    let last = position(ARIA, "main", 1000);
    server.until(|message| named(message).contains(&last)).await;
    let read = reader.until(|message| named(message).contains(&last)).await;
    assert!(read < 100, "{read} messages for 1000 reports");
}

#[tokio::test]
async fn a_reader_learns_that_a_record_went() {
    let (home, journal, laptop) = home_with_laptop().await;
    let server = home.start(journal);
    let mut reader = server.watch().await;
    assert!(holds(&reader.next().await, "laptop", false));
    revoke(&server, &laptop).await;
    assert!(!holds(&reader.next().await, "laptop", false));
}

#[tokio::test]
async fn the_server_stops_with_an_open_report() {
    let (home, journal) = (Home::new(), memory(0));
    let server = home.start(journal.clone());
    let desk = server.report(a_report(journal.as_ref(), &[])).await;
    server.until(|message| holds(message, "desk", true)).await;
    // `mu server stop` waits for 5 seconds.
    tokio::time::timeout(Duration::from_secs(5), server.stop())
        .await
        .expect("the server ends with an open report");
    assert_eq!(
        bounded("the end of the call", desk.call).await.unwrap(),
        Ok(())
    );
}

/// Reports `positions` from the host on a server with `journal`, and ends the call.
async fn reported(server: &Server, journal: &dyn Journal, positions: &[(&str, u64)]) {
    let desk = server.report(a_report(journal, positions)).await;
    desk.leave().await.unwrap();
}

#[tokio::test]
async fn the_presence_after_a_restart() {
    let (home, journal) = (Home::new(), memory(50));
    let server = home.start(journal.clone());
    reported(&server, journal.as_ref(), &[("main", 10)]).await;
    server.stop().await;
    let mode = fs::metadata(home.file()).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);

    let server = home.start(journal);
    let state = server.state().await;
    assert_eq!(state.positions(), ["alpha/aria main 10"]);
    let desk = state.record("desk").unwrap();
    assert_eq!(desk.current_world.as_deref(), Some(ARIA));
    assert!(!desk.attached);
}

/// The directory of the server that `the_presence_after_a_kill` starts as a child.
const CHILD: &str = "MU_TEST_PRESENCE_CHILD";

/// Runs itself again as a child that serves, so the signal ends a real process.
#[tokio::test]
async fn the_presence_after_a_kill() {
    if let Some(dir) = std::env::var_os(CHILD) {
        let dir = PathBuf::from(dir);
        let journal = FileJournal::open(&dir.join("journal.db")).unwrap();
        let mut server = Server::start(&dir, builder(&dir, Arc::new(journal)));
        (&mut server.task).await.unwrap();
        return;
    }
    let home = Home::new();
    let journal = home.journal();
    record(&journal, 50);
    let report = a_report(&journal, &[("main", 10)]);
    drop(journal);
    let mut child = tokio::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "the_presence_after_a_kill", "--nocapture"])
        .env(CHILD, home.0.path())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let socket = home.path("s.sock");
    let is_up = async {
        while tokio::net::UnixStream::connect(&socket).await.is_err() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    bounded("the server of the child", is_up).await;
    // The server is a child, so this one only holds the path of its socket.
    let server = Server {
        socket,
        stop: None,
        task: tokio::spawn(async {}),
    };
    let desk = server.report(report).await;
    let position = position(ARIA, "main", 10);
    server
        .until(|message| named(message).contains(&position))
        .await;
    let stored = async {
        while stored(&home, "SELECT seq FROM positions WHERE kind = 'person'") != Some(10) {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(2), stored)
        .await
        .expect("the file holds the position");
    child.kill().await.unwrap();
    drop(desk);

    let server = home.start(Arc::new(home.journal()));
    assert_eq!(server.state().await.positions(), ["alpha/aria main 10"]);
}

/// The number that `query` gives for the presence file, or none if it has no row or no file.
fn stored(home: &Home, query: &str) -> Option<i64> {
    let flags = rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE;
    let conn = rusqlite::Connection::open_with_flags(home.file(), flags).ok()?;
    conn.query_row(query, [], |row| row.get(0)).ok()
}

#[tokio::test]
async fn no_client_makes_no_file() {
    let home = Home::new();
    let server = home.start(memory(0));
    assert_eq!(server.state().await.records, []);
    server.stop().await;
    assert!(!home.file().exists());
}

#[tokio::test]
async fn a_memory_journal_makes_no_file() {
    let (home, journal) = (Home::new(), memory(50));
    let host = home.host(journal.clone()).presence_file(None);
    let host = host.devices(devices_of(None, "desk"));
    let server = Server::start(home.0.path(), host);
    let _desk = server
        .report(a_report(journal.as_ref(), &[("main", 10)]))
        .await;
    server.until(|message| holds(message, "desk", true)).await;
    server.stop().await;
    let mut names: Vec<_> = fs::read_dir(home.0.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.retain(|name| name.starts_with("journal"));
    assert_eq!(names, [""; 0]);
}

/// Starts a server with the presence file of `home`, which it cannot use. The server keeps the
/// bytes of the file, writes one warning, and takes a report. Gives the text of the log.
async fn keeps_the_file(home: &Home) -> String {
    let log = Log::default();
    let _guard = log.capture();
    let bytes = fs::read(home.file()).unwrap();
    let journal = memory(50);
    let server = home.start(journal.clone());
    let _desk = server
        .report(a_report(journal.as_ref(), &[("main", 10)]))
        .await;
    server.until(|message| holds(message, "desk", true)).await;
    server.stop().await;
    assert_eq!(fs::read(home.file()).unwrap(), bytes);
    let path = home.file().display().to_string();
    let warnings = log
        .text()
        .lines()
        .filter(|line| line.contains("WARN") && line.contains(&path))
        .count();
    assert_eq!(warnings, 1, "{}", log.text());
    log.text()
}

/// Stores `bytes` as the presence file of `home` with the mode `mode`.
fn put(home: &Home, bytes: &[u8], mode: u32) {
    fs::write(home.file(), bytes).unwrap();
    fs::set_permissions(home.file(), fs::Permissions::from_mode(mode)).unwrap();
}

/// A file that a build with the format 1 wrote.
const FORMAT_1: &[u8] = include_bytes!("data/presence-format-1.db");

#[tokio::test]
async fn a_damaged_presence_file_keeps_its_bytes() {
    let home = Home::new();
    put(&home, b"not a database", 0o600);
    keeps_the_file(&home).await;
}

#[tokio::test]
async fn a_presence_file_of_a_later_format() {
    let home = Home::new();
    put(&home, FORMAT_1, 0o600);
    let conn = rusqlite::Connection::open(home.file()).unwrap();
    conn.pragma_update(None, "user_version", 99).unwrap();
    conn.close().unwrap();
    keeps_the_file(&home).await;
}

#[tokio::test]
async fn a_file_of_another_kind() {
    let home = Home::new();
    drop(DeviceFile::open_or_create(&home.file()).unwrap());
    keeps_the_file(&home).await;
}

#[tokio::test]
async fn a_presence_file_that_others_can_read() {
    let home = Home::new();
    put(&home, FORMAT_1, 0o644);
    keeps_the_file(&home).await;
}

/// Stores the file of the format 1 as the presence file of `home`, for the journal `journal`.
/// `change` then runs each of its statements on the file, with the column names of the format 1.
fn put_format_1(home: &Home, journal: &dyn Journal, change: &[&str]) {
    put(home, FORMAT_1, 0o600);
    let conn = rusqlite::Connection::open(home.file()).unwrap();
    // The positions count only for the journal of the file.
    let id = journal.journal_id().to_string();
    conn.execute("UPDATE journal SET journal_id = ?1", [id])
        .unwrap();
    for statement in change {
        conn.execute(statement, []).unwrap();
    }
    conn.close().unwrap();
}

/// A record of the presence file, in the format 4.
#[derive(Debug, PartialEq, Eq)]
struct RecordRow {
    kind: String,
    key: String,
    last_used_ms: i64,
    current_world_id: Option<String>,
}

/// The record of a surface in the presence file.
#[derive(Debug, PartialEq, Eq)]
struct SurfaceRow {
    device_id: String,
    surface_id: String,
    last_used_ms: i64,
    current_world_id: Option<String>,
}

/// A position of the presence file, in the format 4.
#[derive(Debug, PartialEq, Eq)]
struct PositionRow {
    kind: String,
    key: String,
    world_id: String,
    stream: String,
    seq: i64,
}

/// What a presence file of the format 4 holds.
#[derive(Debug, PartialEq, Eq)]
struct Rows {
    format: i64,
    records: Vec<RecordRow>,
    surfaces: Vec<SurfaceRow>,
    positions: Vec<PositionRow>,
    /// Each text of each table, to look for a text that no column of this build holds.
    texts: Vec<String>,
}

/// Reads the presence file of `home`.
fn rows(home: &Home) -> Rows {
    let conn = rusqlite::Connection::open(home.file()).unwrap();
    let format = conn
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    let query = "SELECT kind, key, last_used_ms, current_world_id FROM records ORDER BY kind, key";
    let mut statement = conn.prepare(query).unwrap();
    let records = statement.query_map([], |row| {
        Ok(RecordRow {
            kind: row.get("kind")?,
            key: row.get("key")?,
            last_used_ms: row.get("last_used_ms")?,
            current_world_id: row.get("current_world_id")?,
        })
    });
    let records = records.unwrap().map(Result::unwrap).collect();
    let query = "SELECT device_id, surface_id, last_used_ms, current_world_id FROM surfaces
                 ORDER BY device_id, surface_id";
    let mut statement = conn.prepare(query).unwrap();
    let surfaces = statement.query_map([], |row| {
        Ok(SurfaceRow {
            device_id: row.get("device_id")?,
            surface_id: row.get("surface_id")?,
            last_used_ms: row.get("last_used_ms")?,
            current_world_id: row.get("current_world_id")?,
        })
    });
    let surfaces = surfaces.unwrap().map(Result::unwrap).collect();
    let query = "SELECT kind, key, world_id, stream, seq FROM positions
                 ORDER BY kind, key, world_id, stream";
    let mut statement = conn.prepare(query).unwrap();
    let positions = statement.query_map([], |row| {
        Ok(PositionRow {
            kind: row.get("kind")?,
            key: row.get("key")?,
            world_id: row.get("world_id")?,
            stream: row.get("stream")?,
            seq: row.get("seq")?,
        })
    });
    let positions = positions.unwrap().map(Result::unwrap).collect();
    // The subject is each cell of each table, with whatever name its column has.
    let mut texts = Vec::new();
    for table in ["journal", "records", "surfaces", "positions"] {
        let mut statement = conn.prepare(&format!("SELECT * FROM {table}")).unwrap();
        let cells = statement.column_count();
        let mut rows = statement.query([]).unwrap();
        while let Some(row) = rows.next().unwrap() {
            for cell in 0..cells {
                if let rusqlite::types::ValueRef::Text(text) = row.get_ref(cell).unwrap() {
                    texts.push(String::from_utf8(text.to_vec()).unwrap());
                }
            }
        }
    }
    Rows {
        format,
        records,
        surfaces,
        positions,
        texts,
    }
}

/// The path of the copy of the presence file of `home` in the format 1.
fn copy_of(home: &Home) -> PathBuf {
    home.path("journal.db.presence.format-1")
}

/// The name of each record of a client on the host in the file of the format 1 at `path`.
fn hosts_of_format_1(path: &Path) -> Vec<String> {
    let conn = rusqlite::Connection::open(path).unwrap();
    let query = "SELECT key FROM records WHERE kind = 'host' ORDER BY key";
    let mut statement = conn.prepare(query).unwrap();
    let names = statement.query_map([], |row| row.get("key")).unwrap();
    names.map(Result::unwrap).collect()
}

/// A journal file of `home` with `count` events of `alpha/aria`.
fn file_journal(home: &Home, count: usize) -> Arc<FileJournal> {
    let journal = Arc::new(home.journal());
    record(journal.as_ref(), count);
    journal
}

#[tokio::test]
async fn the_rows_of_a_report() {
    let home = Home::new();
    let journal = file_journal(&home, 20);
    let server = home.start(journal.clone());
    let id = server.id_of(ARIA).await;
    reported(&server, journal.as_ref(), &[("main", 10)]).await;
    server.stop().await;
    let rows = rows(&home);
    assert_eq!(rows.format, 4);
    let worlds: Vec<_> = rows
        .records
        .iter()
        .map(|row| &row.current_world_id)
        .collect();
    assert_eq!(worlds, [&Some(id.clone())]);
    let surfaces = rows.surfaces.iter();
    let worlds: Vec<_> = surfaces.map(|row| &row.current_world_id).collect();
    assert_eq!(worlds, [&Some(id.clone())]);
    let worlds: Vec<_> = rows.positions.iter().map(|row| &row.world_id).collect();
    // One position of the device, and one of the person.
    assert_eq!(worlds, [&id, &id]);
    assert_eq!(id.len(), 26);
    let names: Vec<_> = rows
        .texts
        .iter()
        .filter(|text| text.contains(ARIA))
        .collect();
    assert_eq!(names, [""; 0]);
}

#[tokio::test]
async fn format_1_keeps_a_position_with_a_known_name() {
    let home = Home::new();
    let journal = file_journal(&home, 20);
    put_format_1(&home, journal.as_ref(), &[]);
    let server = home.start(journal);
    let state = server.state().await;
    assert_eq!(
        state.positions(),
        ["alpha/aria chat 20", "alpha/aria main 10"]
    );
    assert_eq!(state.records, []);
    assert_eq!(stored(&home, "PRAGMA user_version"), Some(4));
}

/// A file that a build with the format 2 wrote.
const FORMAT_2: &[u8] = include_bytes!("data/presence-format-2.db");

#[tokio::test]
async fn a_presence_file_of_format_2_keeps_the_positions_of_the_person() {
    let home = Home::new();
    let journal = file_journal(&home, 20);
    put(&home, FORMAT_2, 0o600);
    // The positions count only for the journal of the file and for the ids of its worlds.
    let conn = rusqlite::Connection::open(home.file()).unwrap();
    let id = journal.journal_id().to_string();
    conn.execute("UPDATE journal SET journal_id = ?1", [id])
        .unwrap();
    let aria = journal.world_id(&ARIA.parse().unwrap()).unwrap();
    conn.execute("UPDATE positions SET world_id = ?1", [aria.to_string()])
        .unwrap();
    conn.close().unwrap();
    let server = home.start(journal);
    let state = server.state().await;
    assert_eq!(
        state.positions(),
        ["alpha/aria chat 20", "alpha/aria main 10"]
    );
    assert_eq!(state.records, []);
    server.stop().await;

    let rows = rows(&home);
    assert_eq!((rows.format, rows.records), (4, vec![]));
    let kinds: Vec<_> = rows.positions.iter().map(|row| row.kind.as_str()).collect();
    assert_eq!(kinds, ["person", "person"]);
    let hash = "07".repeat(32);
    let old: Vec<_> = rows
        .texts
        .iter()
        .filter(|text| *text == "desk" || **text == hash)
        .collect();
    assert_eq!(old, [""; 0]);
    let copy = home.path("journal.db.presence.format-2");
    let mode = fs::metadata(copy).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
}

/// A file that a build with the format 3 wrote.
const FORMAT_3: &[u8] = include_bytes!("data/presence-format-3.db");

#[tokio::test]
async fn a_presence_file_of_format_3_keeps_its_records() {
    const DESK: &str = "01MB70GRA45JB0C1BK6KY188RM";
    let home = Home::new();
    let journal = file_journal(&home, 20);
    put(&home, FORMAT_3, 0o600);
    // The values count only for the journal of the file and for the ids of its worlds.
    let conn = rusqlite::Connection::open(home.file()).unwrap();
    let id = journal.journal_id().to_string();
    conn.execute("UPDATE journal SET journal_id = ?1", [id])
        .unwrap();
    let aria = journal.world_id(&ARIA.parse().unwrap()).unwrap();
    let aria = aria.to_string();
    conn.execute("UPDATE positions SET world_id = ?1", [&aria])
        .unwrap();
    conn.execute("UPDATE records SET current_world_id = ?1", [&aria])
        .unwrap();
    conn.close().unwrap();
    // This device file holds the device of the record.
    fs::write(home.devices(), include_bytes!("data/devices-format-2.db")).unwrap();
    fs::set_permissions(home.devices(), fs::Permissions::from_mode(0o600)).unwrap();

    let server = home.start(journal);
    let state = server.state().await;
    assert_eq!(state.positions(), ["alpha/aria main 10"]);
    let desk = state.record("desk").unwrap();
    assert_eq!(
        (desk.id.as_str(), desk.last_used_ms),
        (DESK, Some(1_798_752_985_412))
    );
    assert_eq!(desk.current_world.as_deref(), Some(ARIA));
    assert_eq!(desk.surfaces, []);
    server.stop().await;
    assert_eq!(rows(&home).format, 4);
    let copy = home.path("journal.db.presence.format-3");
    let mode = fs::metadata(copy).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
}

#[tokio::test]
async fn format_1_drops_a_position_with_an_unknown_name() {
    let home = Home::new();
    let journal = file_journal(&home, 20);
    let rows = [
        "DELETE FROM positions",
        "INSERT INTO positions (kind, key, world, stream, seq)
         VALUES ('person', '', 'gamma/gone', 'main', 5)",
    ];
    put_format_1(&home, journal.as_ref(), &rows);
    let server = home.start(journal);
    assert_eq!(server.state().await.positions(), [""; 0]);
}

#[tokio::test]
async fn a_removed_world_that_the_journal_holds() {
    const BRYN: &str = "alpha/bryn";
    let home = Home::new();
    let journal = Arc::new(home.journal());
    for _ in 0..5 {
        let line = NewEvent {
            world: BRYN.parse().unwrap(),
            kind: EventKind::Line,
            source: Source::Game,
            text: "a line".to_owned(),
            depth: 0,
            metadata: mu_core::Metadata::default(),
            streams: Streams::main(),
            ways: mu_config::Ways::NONE,
        };
        journal.append(&line).unwrap();
    }
    let rows = [
        "DELETE FROM positions",
        "INSERT INTO positions (kind, key, world, stream, seq)
         VALUES ('person', '', 'alpha/bryn', 'main', 5)",
    ];
    put_format_1(&home, journal.as_ref(), &rows);
    fs::remove_file(home.path("config/characters/alpha/bryn.toml")).unwrap();
    let server = home.start(journal);
    let request = proto::AddWorldRequest {
        world: BRYN.to_owned(),
        ..Default::default()
    };
    let worlds = server.client(proto::WorldServiceClient::new);
    bounded("the add", worlds.add_world(request)).await.unwrap();
    let id = server.id_of(BRYN).await;
    let state = server.state().await;
    assert_eq!(state.positions(), ["alpha/bryn main 5"]);
    assert_eq!(state.ids.get(BRYN), Some(&id));
}

#[tokio::test]
async fn the_copy_of_the_format_1() {
    let home = Home::new();
    let journal = file_journal(&home, 20);
    let attic = "INSERT INTO records (kind, key, last_used_ms, current_world)
                 VALUES ('host', 'attic', 1798034000000, NULL)";
    put_format_1(&home, journal.as_ref(), &[attic]);
    let server = home.start(journal);
    server.state().await;
    let copy = copy_of(&home);
    let mode = fs::metadata(&copy).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    let conn = rusqlite::Connection::open(&copy).unwrap();
    let format: i64 = conn
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(format, 1);
    assert_eq!(hosts_of_format_1(&copy), ["attic", "desk"]);
    assert_eq!(stored(&home, "PRAGMA user_version"), Some(4));
}

/// Puts a copy of the presence file in the format 1 at `path`, with the record of `attic` in the
/// place of `desk`.
fn put_older_copy(home: &Home, journal: &dyn Journal, path: &Path) {
    let attic = "UPDATE records SET key = 'attic' WHERE key = 'desk'";
    put_format_1(home, journal, &[attic]);
    fs::rename(home.file(), path).unwrap();
}

/// The name of each file of the presence in `home`, in order.
fn presence_names(home: &Home) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(home.0.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.contains(".presence"))
        .collect();
    names.sort();
    names
}

#[tokio::test]
async fn a_copy_from_an_earlier_start() {
    let home = Home::new();
    let journal = file_journal(&home, 20);
    put_older_copy(&home, journal.as_ref(), &copy_of(&home));
    let before = fs::read(copy_of(&home)).unwrap();
    put_format_1(&home, journal.as_ref(), &[]);
    let server = home.start(journal);
    server.state().await;
    assert_eq!(fs::read(copy_of(&home)).unwrap(), before);
    let new = home.path("journal.db.presence.format-1.2");
    assert_eq!(hosts_of_format_1(&new), ["desk"]);
    let mode = fs::metadata(&new).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    assert_eq!(stored(&home, "PRAGMA user_version"), Some(4));
}

#[tokio::test]
async fn two_copies_from_earlier_starts() {
    let home = Home::new();
    let journal = file_journal(&home, 20);
    let older = [copy_of(&home), home.path("journal.db.presence.format-1.2")];
    for path in &older {
        put_older_copy(&home, journal.as_ref(), path);
    }
    let before = older.each_ref().map(|path| fs::read(path).unwrap());
    put_format_1(&home, journal.as_ref(), &[]);
    let server = home.start(journal);
    server.state().await;
    assert_eq!(older.map(|path| fs::read(path).unwrap()), before);
    let new = home.path("journal.db.presence.format-1.3");
    assert_eq!(hosts_of_format_1(&new), ["desk"]);
}

#[tokio::test]
async fn a_copy_with_the_same_data() {
    let home = Home::new();
    let journal = file_journal(&home, 20);
    for _ in 0..2 {
        put_format_1(&home, journal.as_ref(), &[]);
        let server = home.start(journal.clone());
        server.state().await;
        server.stop().await;
    }
    assert_eq!(
        presence_names(&home),
        ["journal.db.presence", "journal.db.presence.format-1"]
    );
    assert_eq!(stored(&home, "PRAGMA user_version"), Some(4));
}

#[tokio::test]
async fn another_thing_at_the_path_of_the_copy() {
    let home = Home::new();
    let journal = file_journal(&home, 20);
    put_format_1(&home, journal.as_ref(), &[]);
    fs::create_dir(copy_of(&home)).unwrap();
    let server = home.start(journal);
    server.state().await;
    assert!(copy_of(&home).is_dir());
    let new = home.path("journal.db.presence.format-1.2");
    assert_eq!(hosts_of_format_1(&new), ["desk"]);
    assert_eq!(stored(&home, "PRAGMA user_version"), Some(4));
}

#[tokio::test]
async fn a_path_that_the_server_cannot_write() {
    let home = Home::new();
    put(&home, FORMAT_1, 0o600);
    fs::create_dir(home.path("journal.db.presence.format-1.part")).unwrap();
    let log = keeps_the_file(&home).await;
    let copy = copy_of(&home).display().to_string();
    let warnings: Vec<_> = log.lines().filter(|line| line.contains("WARN")).collect();
    assert!(
        matches!(warnings[..], [warning] if warning.contains(&copy)),
        "{log}"
    );
}

/// Makes `path` a copy that the server cannot read.
fn put_unreadable_copy(home: &Home, journal: &dyn Journal, path: &Path) {
    put_older_copy(home, journal, path);
    fs::set_permissions(path, fs::Permissions::from_mode(0o000)).unwrap();
}

/// A home whose presence file has a record of the host `desk` and of the paired device `laptop`,
/// with no copy. Each current world is `alpha/aria`.
async fn home_with_laptop() -> (Home, Arc<FileJournal>, Device) {
    home_with_laptop_after(20).await
}

/// The home of [`home_with_laptop`] with `events` events in its journal.
async fn home_with_laptop_after(events: usize) -> (Home, Arc<FileJournal>, Device) {
    let home = Home::new();
    let journal = file_journal(&home, events);
    let laptop = put_laptop(&home);
    let server = home.start(journal.clone());
    reported(&server, journal.as_ref(), &[("main", 10)]).await;
    server.stop().await;
    let conn = rusqlite::Connection::open(home.file()).unwrap();
    let laptop_too = "INSERT INTO records (kind, key, last_used_ms, current_world_id)
                      SELECT kind, ?1, last_used_ms, current_world_id FROM records";
    let count = conn.execute(laptop_too, [laptop.id.to_string()]);
    assert_eq!(count.unwrap(), 1);
    (home, journal, laptop)
}

/// The count of the records of `device` in the presence file.
fn records_of(home: &Home, device: &Device) -> Option<i64> {
    let query = format!("SELECT count(*) FROM records WHERE key = '{}'", device.id);
    stored(home, &query)
}

/// Runs `put` on the home, and keeps its presence file.
fn beside(home: &Home, put: impl FnOnce()) {
    let kept = home.path("kept.db");
    fs::rename(home.file(), &kept).unwrap();
    put();
    fs::rename(&kept, home.file()).unwrap();
}

#[tokio::test]
async fn a_revoke_deletes_the_copies() {
    let (home, journal, laptop) = home_with_laptop().await;
    beside(&home, || {
        for name in ["format-1", "format-1.2"] {
            let path = home.path(&format!("journal.db.presence.{name}"));
            put_format_1(&home, journal.as_ref(), &[]);
            fs::rename(home.file(), path).unwrap();
        }
    });
    home.write("journal.db.presence.format-1.part", "a part of a copy");
    let server = home.start(journal);
    revoke(&server, &laptop).await;
    server.stop().await;
    assert_eq!(presence_names(&home), ["journal.db.presence"]);
    assert_eq!(records_of(&home, &laptop), Some(0));
}

/// Pairs a device with the name `laptop` in the device file of `home`.
fn put_laptop(home: &Home) -> Device {
    let device = NewDevice {
        name: DeviceName::new("laptop").unwrap(),
        key: PrivateKey::generate().unwrap().public().clone(),
        scope: Scope::Play,
        paired_ms: 1,
    };
    let devices = DeviceFile::open_or_create(&home.devices()).unwrap();
    devices.put(&device).unwrap()
}

/// Revokes the device `device` on `server`.
async fn revoke(server: &Server, device: &Device) {
    let request = proto::RevokeDeviceRequest {
        id: device.id.to_string(),
        ..Default::default()
    };
    let host = server.client(proto::DeviceServiceClient::new);
    bounded("the revoke", host.revoke_device(request))
        .await
        .unwrap();
}

#[tokio::test]
async fn a_revoke_deletes_one_copy_of_the_presence() {
    let (home, journal, laptop) = home_with_laptop().await;
    beside(&home, || {
        put_older_copy(&home, journal.as_ref(), &copy_of(&home));
    });
    let server = home.start(journal);
    assert!(server.state().await.record("laptop").is_some());
    revoke(&server, &laptop).await;
    server.stop().await;
    assert_eq!(presence_names(&home), ["journal.db.presence"]);
}

#[tokio::test]
async fn a_revoke_that_fails_can_run_again() {
    let (home, journal, laptop) = home_with_laptop().await;
    beside(&home, || {
        put_older_copy(&home, journal.as_ref(), &copy_of(&home));
    });
    let server = home.start(journal);
    let file = rusqlite::Connection::open(home.devices()).unwrap();
    file.execute_batch(
        "CREATE TRIGGER no_removal BEFORE DELETE ON devices
         BEGIN SELECT RAISE(ABORT, 'no removal'); END",
    )
    .unwrap();
    let request = proto::RevokeDeviceRequest {
        id: laptop.id.to_string(),
        ..Default::default()
    };
    let host = server.client(proto::DeviceServiceClient::new);
    let failed = bounded("the revoke", host.revoke_device(request)).await;
    assert!(failed.is_err());
    // The copy goes before the device, so no revoked device is in a copy.
    assert!(!copy_of(&home).exists());
    file.execute_batch("DROP TRIGGER no_removal").unwrap();
    revoke(&server, &laptop).await;
    server.stop().await;
}

#[tokio::test]
async fn a_start_that_removes_a_record_keeps_the_copies() {
    let (home, journal, laptop) = home_with_laptop().await;
    beside(&home, || {
        put_older_copy(&home, journal.as_ref(), &copy_of(&home));
    });
    let devices = DeviceFile::open_or_create(&home.devices()).unwrap();
    devices.remove(&laptop.key.hash()).unwrap();
    let before = fs::read(copy_of(&home)).unwrap();
    let server = home.start(journal);
    server.stop().await;
    assert_eq!(records_of(&home, &laptop), Some(0));
    assert_eq!(fs::read(copy_of(&home)).unwrap(), before);
}

#[tokio::test]
async fn a_revoke_with_no_record_deletes_the_copies() {
    let home = Home::new();
    let journal = file_journal(&home, 20);
    let laptop = put_laptop(&home);
    put_format_1(&home, journal.as_ref(), &[]);
    let server = home.start(journal);
    assert_eq!(server.state().await.records, []);
    assert!(copy_of(&home).exists());
    revoke(&server, &laptop).await;
    server.stop().await;
    assert_eq!(presence_names(&home), ["journal.db.presence"]);
}

#[tokio::test]
async fn a_file_that_is_no_copy_stays() {
    let (home, journal, laptop) = home_with_laptop().await;
    let other = home.path("journal.db.presence.format-1.old");
    beside(&home, || put_older_copy(&home, journal.as_ref(), &other));
    home.write("journal.db.presence.format-1", "a text");
    fs::create_dir(home.path("journal.db.presence.format-1.2")).unwrap();
    let before = presence_names(&home);
    assert_eq!(before.len(), 4);
    let server = home.start(journal);
    revoke(&server, &laptop).await;
    server.stop().await;
    assert_eq!(presence_names(&home), before);
    assert_eq!(records_of(&home, &laptop), Some(0));
}

#[tokio::test]
async fn a_copy_that_the_server_cannot_delete() {
    let log = Log::default();
    let _guard = log.capture();
    let (home, journal, laptop) = home_with_laptop().await;
    let copy = copy_of(&home);
    beside(&home, || {
        put_unreadable_copy(&home, journal.as_ref(), &copy);
    });
    let server = home.start(journal);
    revoke(&server, &laptop).await;
    server.stop().await;
    assert_eq!(records_of(&home, &laptop), Some(0));
    let (log, copy) = (log.text(), copy.display().to_string());
    let warnings: Vec<_> = log.lines().filter(|line| line.contains("WARN")).collect();
    assert!(
        matches!(warnings[..], [warning] if warning.contains(&copy)),
        "{log}"
    );
}

#[tokio::test]
async fn the_next_write_deletes_the_copy() {
    let log = Log::default();
    let _guard = log.capture();
    let (home, journal, laptop) = home_with_laptop().await;
    let copy = copy_of(&home);
    beside(&home, || {
        put_unreadable_copy(&home, journal.as_ref(), &copy);
    });
    let server = home.start(journal.clone());
    revoke(&server, &laptop).await;
    log.wait(COPY_STAYS).await;
    assert!(copy.exists());
    fs::set_permissions(&copy, fs::Permissions::from_mode(0o600)).unwrap();
    reported(&server, journal.as_ref(), &[("main", 10)]).await;
    server.stop().await;
    assert_eq!(presence_names(&home), ["journal.db.presence"]);
}

/// A part of the warning about a copy that stays, and of the one about a write that failed.
const COPY_STAYS: &str = "journal.db.presence.format-1:";
const NO_WRITE: &str = "cannot keep the presence";

/// Makes each write of a record into the presence file fail, or work again.
fn fail_writes(home: &Home, fail: bool) {
    let conn = rusqlite::Connection::open(home.file()).unwrap();
    let change = if fail {
        "CREATE TRIGGER no_write BEFORE INSERT ON records
         BEGIN SELECT RAISE(ABORT, 'no write'); END"
    } else {
        "DROP TRIGGER no_write"
    };
    conn.execute_batch(change).unwrap();
}

#[tokio::test]
async fn a_failed_write_after_a_copy_that_stays() {
    let log = Log::default();
    let _guard = log.capture();
    let (home, journal, laptop) = home_with_laptop().await;
    beside(&home, || {
        put_unreadable_copy(&home, journal.as_ref(), &copy_of(&home));
    });
    let server = home.start(journal.clone());
    revoke(&server, &laptop).await;
    log.wait(COPY_STAYS).await;
    fail_writes(&home, true);
    reported(&server, journal.as_ref(), &[("main", 10)]).await;
    server.stop().await;
    assert_eq!(log.text().matches(NO_WRITE).count(), 1, "{}", log.text());
}

#[tokio::test]
async fn a_copy_that_stays_after_a_failed_write() {
    let log = Log::default();
    let _guard = log.capture();
    let (home, journal, laptop) = home_with_laptop().await;
    beside(&home, || {
        put_unreadable_copy(&home, journal.as_ref(), &copy_of(&home));
    });
    let server = home.start(journal.clone());
    fail_writes(&home, true);
    reported(&server, journal.as_ref(), &[("main", 10)]).await;
    log.wait(NO_WRITE).await;
    fail_writes(&home, false);
    revoke(&server, &laptop).await;
    server.stop().await;
    assert_eq!(records_of(&home, &laptop), Some(0));
    assert_eq!(log.text().matches(COPY_STAYS).count(), 1, "{}", log.text());
}

#[tokio::test]
async fn a_revoke_with_a_presence_file_that_the_server_cannot_use() {
    let log = Log::default();
    let _guard = log.capture();
    let home = Home::new();
    let journal = file_journal(&home, 20);
    let laptop = put_laptop(&home);
    put_older_copy(&home, journal.as_ref(), &copy_of(&home));
    put(&home, b"not a database", 0o600);
    let before = fs::read(copy_of(&home)).unwrap();
    let server = home.start(journal);
    revoke(&server, &laptop).await;
    server.stop().await;
    assert_eq!(fs::read(copy_of(&home)).unwrap(), before);
    let path = home.file().display().to_string();
    let log = log.text();
    let warnings = log
        .lines()
        .filter(|line| line.contains(&path) && line.contains("can still hold the device"))
        .count();
    assert_eq!(warnings, 1, "{log}");
}

#[tokio::test]
async fn a_write_with_no_removed_record_keeps_the_copies() {
    let home = Home::new();
    let journal = file_journal(&home, 20);
    put_format_1(&home, journal.as_ref(), &[]);
    let server = home.start(journal.clone());
    server.state().await;
    let before = fs::read(copy_of(&home)).unwrap();
    reported(&server, journal.as_ref(), &[("main", 15)]).await;
    server.stop().await;
    let query = "SELECT seq FROM positions WHERE kind = 'person' AND stream = 'main'";
    assert_eq!(stored(&home, query), Some(15));
    assert_eq!(fs::read(copy_of(&home)).unwrap(), before);
}

#[tokio::test]
async fn a_file_of_the_current_format() {
    let home = Home::new();
    let journal = file_journal(&home, 20);
    let server = home.start(journal.clone());
    reported(&server, journal.as_ref(), &[("main", 10)]).await;
    server.stop().await;
    assert_eq!(stored(&home, "PRAGMA user_version"), Some(4));

    let server = home.start(journal);
    assert!(server.state().await.record("desk").is_some());
    server.stop().await;
    assert_eq!(presence_names(&home), ["journal.db.presence"]);
}

#[tokio::test]
async fn the_id_of_the_current_world_of_a_device() {
    let (home, journal) = (Home::new(), memory(50));
    let server = home.start(journal.clone());
    let id = server.id_of(ARIA).await;
    let mut reader = server.watch().await;
    let report = ReportPresenceRequest {
        journal_id: journal.journal_id().to_string(),
        current: Some(Current::CurrentWorldId(id.clone())),
        positions: vec![position_by_id(&id, "main", 10)],
        ..Default::default()
    };
    let _desk = server.report(report).await;
    let mut message = reader.next().await;
    while message.positions.is_empty() {
        message = reader.next().await;
    }
    let desk = message.records.iter().find(|record| record.name == "desk");
    let desk = desk.unwrap();
    assert_eq!(
        (desk.current_world.as_deref(), &desk.current_world_id),
        (Some(ARIA), &id)
    );
    let seen = proto::ReadPosition {
        world_id: id.clone(),
        ..position(ARIA, "main", 10)
    };
    assert_eq!(message.positions, [seen]);

    let host = server.client(proto::DeviceServiceClient::new);
    let list = host.list_devices(proto::ListDevicesRequest::default());
    let list = bounded("the list of the devices", list).await.unwrap();
    let devices = list.into_owned().devices;
    let worlds: Vec<_> = devices
        .iter()
        .map(|device| (device.current_world.as_deref(), &device.current_world_id))
        .collect();
    assert_eq!(worlds, [(Some(ARIA), &id)]);
}

#[tokio::test]
async fn a_record_with_no_current_world() {
    let (home, journal) = (Home::new(), memory(0));
    let server = home.start(journal.clone());
    let report = ReportPresenceRequest {
        current: Some(no_current_world()),
        ..a_report(journal.as_ref(), &[])
    };
    let _desk = server.report(report).await;
    let state = server.until(|message| holds(message, "desk", true)).await;
    let desk = state.record("desk").unwrap();
    assert_eq!(
        (
            desk.current_world.as_deref(),
            desk.current_world_id.as_str()
        ),
        (None, "")
    );
}

/// The message of the refusal of a request that breaks `rule` of the schema.
fn unfit(rule: &str) -> String {
    format!(
        "the request does not fit this server ({rule}). The client and the server can be different builds of mu."
    )
}

#[tokio::test]
async fn a_report_with_no_current_world() {
    let (home, journal) = (Home::new(), memory(0));
    let server = home.start(journal.clone());
    let id = server.id_of(ARIA).await;
    let mut reader = server.watch().await;
    let desk = server.report(a_report(journal.as_ref(), &[])).await;
    let current = Some((ARIA.to_owned(), id));
    reader
        .until(|message| current_of(message, "desk") == current)
        .await;
    desk.send(ReportPresenceRequest {
        current: Some(no_current_world()),
        ..a_report(journal.as_ref(), &[])
    });
    let message = reader.next().await;
    assert_eq!(
        current_of(&message, "desk"),
        Some((String::new(), String::new()))
    );
    // The call is still open: the client is attached, and the call ends with no error.
    assert!(holds(&message, "desk", true));
    assert_eq!(desk.leave().await, Ok(()));
}

#[tokio::test]
async fn a_call_stays_open_after_a_position_of_an_unlisted_world() {
    let (home, journal) = (Home::new(), memory(50));
    let server = home.start(journal.clone());
    let mut reader = server.watch().await;
    let mut report = a_report(journal.as_ref(), &[("main", 10)]);
    report.positions.push(position_by_id(NO_WORLD, "main", 10));
    let desk = server.report(report).await;
    let message = loop {
        let message = reader.next().await;
        if !message.positions.is_empty() {
            break message;
        }
    };
    assert_eq!(named(&message), [position(ARIA, "main", 10)]);
    // The call is still open: the client is attached, and the call ends with no error.
    assert!(holds(&message, "desk", true));
    assert_eq!(desk.leave().await, Ok(()));
}

#[tokio::test]
async fn a_call_stays_open_after_an_unlisted_current_world() {
    let (home, journal) = (Home::new(), memory(0));
    let server = home.start(journal.clone());
    let id = server.id_of(ARIA).await;
    let mut reader = server.watch().await;
    let desk = server.report(a_report(journal.as_ref(), &[])).await;
    let current = Some((ARIA.to_owned(), id));
    reader
        .until(|message| current_of(message, "desk") == current)
        .await;
    desk.send(ReportPresenceRequest {
        current: Some(Current::CurrentWorldId(NO_WORLD.to_owned())),
        ..a_report(journal.as_ref(), &[])
    });
    let message = reader.next().await;
    assert_eq!(
        current_of(&message, "desk"),
        Some((String::new(), String::new()))
    );
    // The call is still open: the client is attached, and the call ends with no error.
    assert!(holds(&message, "desk", true));
    assert_eq!(desk.leave().await, Ok(()));
}

#[tokio::test]
async fn a_report_that_says_nothing_about_its_current_world() {
    let (home, journal) = (Home::new(), memory(0));
    let server = home.start(journal.clone());
    let id = server.id_of(ARIA).await;
    let mut reader = server.watch().await;
    let desk = server.report(a_report(journal.as_ref(), &[])).await;
    let current = Some((ARIA.to_owned(), id));
    reader
        .until(|message| current_of(message, "desk") == current)
        .await;
    desk.send(ReportPresenceRequest {
        current: None,
        ..a_report(journal.as_ref(), &[])
    });
    let refusal = bounded("the refusal", desk.call).await.unwrap();
    assert_eq!(
        refusal,
        Err((ErrorCode::InvalidArgument, unfit("current: required")))
    );
    let message = reader.next().await;
    assert!(holds(&message, "desk", false));
    assert_eq!(current_of(&message, "desk"), current);
}

#[tokio::test]
async fn a_report_with_no_surface() {
    let (home, journal) = (Home::new(), memory(50));
    let server = home.start(journal.clone());
    reported(&server, journal.as_ref(), &[]).await;
    let bryn = server.id_of("alpha/bryn").await;
    let report = ReportPresenceRequest {
        current: Some(Current::CurrentWorldId(bryn)),
        ..a_report(journal.as_ref(), &[("main", 10)])
    };
    let play = server.client(proto::PlayServiceClient::new);
    let refusal = bounded("the refusal", Reporter::for_surface(play, "", report).call).await;
    assert_eq!(
        refusal.unwrap(),
        Err((ErrorCode::InvalidArgument, unfit("surface_id: required")))
    );
    let state = server.state().await;
    assert_eq!(state.positions(), [""; 0]);
    let world = &state.record("desk").unwrap().current_world;
    assert_eq!(world.as_deref(), Some(ARIA));
}

#[tokio::test]
async fn a_surface_with_no_record_is_in_the_presence() {
    let (home, journal) = (Home::new(), Arc::new(MemoryJournal::new(16).unwrap()));
    let server = home.start(journal.clone());
    reported(&server, journal.as_ref(), &[]).await;
    server.stop().await;
    fs::remove_file(home.file()).unwrap();
    let state = home.start(journal).state().await;
    let desk = state.record("desk").unwrap();
    assert_eq!((desk.attached, desk.last_used_ms), (false, None));
    let surfaces: Vec<_> = desk.surfaces.iter().map(of_surface).collect();
    assert_eq!(surfaces, [("default", false, "")]);
    assert_eq!(desk.surfaces[0].last_used_ms, None);
}

#[tokio::test]
async fn a_position_with_no_id() {
    let (home, journal) = (Home::new(), memory(50));
    let server = home.start(journal.clone());
    let report = ReportPresenceRequest {
        positions: vec![position(ARIA, "main", 10)],
        ..a_report(journal.as_ref(), &[])
    };
    let refusal = bounded("the refusal", server.report(report).await.call).await;
    assert_eq!(
        refusal.unwrap(),
        Err((
            ErrorCode::InvalidArgument,
            unfit("positions[0].world_id: required")
        ))
    );
    let state = server.state().await;
    assert_eq!(state.positions(), [""; 0]);
    assert!(!state.record("desk").unwrap().attached);
}

#[tokio::test]
async fn a_current_world_that_another_journal_does_not_hold() {
    let (home, journal) = (Home::new(), memory(20));
    let server = home.start(journal.clone());
    reported(&server, journal.as_ref(), &[("main", 10)]).await;
    let used = server.state().await.record("desk").unwrap().last_used_ms;
    server.stop().await;

    // The new journal gives the world of the same name another id.
    let journal = memory(20);
    let server = home.start(journal.clone());
    let id = server.id_of(ARIA).await;
    let state = server.state().await;
    let desk = state.record("desk").unwrap();
    assert_eq!(
        (desk.current_world.as_deref(), desk.last_used_ms),
        (None, used)
    );
    assert_eq!(desk.current_world_id, "");
    // The file holds no id of the old journal: an answer hides such an id, and the file does not.
    server.stop().await;
    let rows = rows(&home);
    assert_eq!(current_worlds(&rows), [None, None]);
    assert_eq!(rows.positions, []);

    let server = home.start(journal.clone());
    let _desk = server.report(a_report(journal.as_ref(), &[])).await;
    let state = server.until(|message| holds(message, "desk", true)).await;
    let desk = state.record("desk").unwrap();
    assert_eq!(
        (desk.current_world.as_deref(), &desk.current_world_id),
        (Some(ARIA), &id)
    );
}

#[tokio::test]
async fn a_rename_that_takes_the_name_of_a_removed_world() {
    const BRYN: &str = "alpha/bryn";
    let (home, journal) = (Home::new(), memory(0));
    let server = home.start(journal.clone());
    let bryn = server.id_of(BRYN).await;
    let report = ReportPresenceRequest {
        current: Some(Current::CurrentWorldId(bryn.clone())),
        ..a_report(journal.as_ref(), &[])
    };
    server.report(report).await.leave().await.unwrap();
    let state = server.state().await;
    let world = &state.record("desk").unwrap().current_world;
    assert_eq!(world.as_deref(), Some(BRYN));
    let request = proto::RemoveWorldRequest {
        world_id: bryn,
        ..Default::default()
    };
    let worlds = server.client(proto::WorldServiceClient::new);
    bounded("the remove", worlds.remove_world(request))
        .await
        .unwrap();
    server.rename(ARIA, BRYN).await.unwrap();
    let state = server.state().await;
    let desk = state.record("desk").unwrap();
    assert_eq!(
        (
            desk.current_world.as_deref(),
            desk.current_world_id.as_str()
        ),
        (None, "")
    );
    server.until(is_free("default")).await;
    let surfaces = server.client(proto::SurfaceServiceClient::new);
    let surface = OpenSurface::open(&surfaces, "default").await;
    assert_eq!(surface.opened.last_world_id, "");
}

#[tokio::test]
async fn the_file_at_a_rename() {
    let home = Home::new();
    let journal = file_journal(&home, 20);
    let server = home.start(journal.clone());
    reported(&server, journal.as_ref(), &[("main", 10)]).await;
    // The stop writes each row, so the file holds the report here.
    server.stop().await;
    let before = rows(&home);
    assert_eq!((before.records.len(), before.positions.len()), (1, 2));

    let server = home.start(journal);
    server.rename(ARIA, ANN).await.unwrap();
    let state = server.state().await;
    assert_eq!(state.positions(), ["alpha/ann main 10"]);
    server.stop().await;
    assert_eq!(rows(&home), before);
}

#[tokio::test]
async fn another_journal_at_the_same_path() {
    let (home, journal) = (Home::new(), memory(50));
    let server = home.start(journal.clone());
    reported(&server, journal.as_ref(), &[("main", 10)]).await;
    server.stop().await;
    let state = home.start(memory(50)).state().await;
    assert_eq!(state.positions(), [""; 0]);
    assert!(state.record("desk").is_some());
}

#[tokio::test]
async fn an_old_copy_of_the_journal() {
    let home = Home::new();
    let journal = home.journal();
    record(&journal, 60);
    drop(journal);
    fs::copy(home.path("journal.db"), home.path("copy.db")).unwrap();
    let journal = Arc::new(home.journal());
    record(journal.as_ref(), 40);
    let server = home.start(journal.clone());
    let positions = [("main", 60), ("chat", 61), ("pages", 100)];
    reported(&server, journal.as_ref(), &positions).await;
    assert_eq!(server.state().await.positions().len(), 3);
    server.stop().await;

    let game = TcpListener::bind("127.0.0.1:0").await.unwrap();
    home.game(game.local_addr().unwrap().port());
    home.write("config/characters/alpha/aria.toml", "autoconnect = true\n");
    let journal = Arc::new(FileJournal::open(&home.path("copy.db")).unwrap());
    let server = home.start(journal.clone());
    let _connection = bounded("the connect to the game", game.accept()).await;
    let recorded = async {
        while journal.last().0 <= 60 {
            tokio::task::yield_now().await;
        }
    };
    bounded("a new event", recorded).await;
    assert_eq!(server.state().await.positions(), ["alpha/aria main 60"]);
}

#[tokio::test]
async fn a_restore_clears_the_positions() {
    let home = Home::new();
    let journal = Arc::new(home.journal());
    let host = home.host(journal.clone()).wait_for_restore(true);
    let server = Server::start(home.0.path(), host);
    let desk = server.report(a_report(journal.as_ref(), &[])).await;
    let mut reader = server.watch().await;
    reader.until(|message| holds(message, "desk", true)).await;
    let (requests, id) = backup_of(60);
    let host = server.client(proto::ServerServiceClient::new);
    let restore = host.restore_journal(connectrpc::stream_iter(requests));
    bounded("the restore", restore).await.unwrap();
    let message = reader.next().await;
    assert!(message.whole);
    assert_eq!(message.journal_id, id);
    assert!(holds(&message, "desk", true));
    assert_eq!(message.positions, []);

    desk.send(ReportPresenceRequest {
        journal_id: id,
        ..a_report(journal.as_ref(), &[("main", 10)])
    });
    let message = reader.next().await;
    assert_eq!(named(&message), [position(ARIA, "main", 10)]);
}

/// The current world of the record of `device` in `message`, and the id of that world. Both
/// are empty for a record with no current world.
fn current_of(message: &WatchPresenceResponse, device: &str) -> Option<(String, String)> {
    let record = message
        .records
        .iter()
        .find(|record| record.name == device)?;
    let world = record.current_world.clone().unwrap_or_default();
    Some((world, record.current_world_id.clone()))
}

/// The name of `surface`, whether a client runs it, and its current world or an empty text.
fn of_surface(surface: &proto::Surface) -> (&str, bool, &str) {
    let world = surface.current_world.as_deref().unwrap_or_default();
    (&surface.name, surface.attached, world)
}

/// Whether a message says that no client runs the surface `name` of `desk`.
fn is_free(name: &str) -> impl Fn(&WatchPresenceResponse) -> bool {
    move |message| {
        let mut desk = message
            .records
            .iter()
            .filter(|record| record.name == "desk");
        desk.any(|record| {
            let mut surfaces = record.surfaces.iter();
            surfaces.any(|surface| surface.name == name && !surface.attached)
        })
    }
}

/// The current world of each record of the file, and then of each record of a surface.
fn current_worlds(rows: &Rows) -> Vec<Option<&str>> {
    let devices = rows.records.iter().map(|row| &row.current_world_id);
    let surfaces = rows.surfaces.iter().map(|row| &row.current_world_id);
    devices.chain(surfaces).map(Option::as_deref).collect()
}

/// A server that waits for a restore, with a journal file and the world `alpha/aria`.
fn waiting(home: &Home) -> (Server, Arc<FileJournal>) {
    let journal = Arc::new(home.journal());
    let host = home.host(journal.clone()).wait_for_restore(true);
    (Server::start(home.0.path(), host), journal)
}

/// Restores a backup that holds `alpha/aria` with another id, and gives its journal id.
async fn restore_another(server: &Server) -> String {
    let (requests, id) = backup_of(60);
    let host = server.client(proto::ServerServiceClient::new);
    let restore = host.restore_journal(connectrpc::stream_iter(requests));
    bounded("the restore", restore).await.unwrap();
    id
}

#[tokio::test]
async fn a_current_world_after_a_restore() {
    // `laptop` left before the restore.
    let (home, journal, laptop) = home_with_laptop_after(0).await;
    let host = home.host(journal.clone()).wait_for_restore(true);
    let server = Server::start(home.0.path(), host);
    let old = server.id_of(ARIA).await;
    let mut reader = server.watch().await;
    let reported = Some((ARIA.to_owned(), old.clone()));
    let none = Some((String::new(), String::new()));
    let desk = server.report(a_report(journal.as_ref(), &[])).await;
    reader
        .until(|message| holds(message, "desk", true) && current_of(message, "desk") == reported)
        .await;

    let id = restore_another(&server).await;
    let message = reader.next().await;
    assert!(message.whole);
    assert!(holds(&message, "desk", true));
    for device in ["laptop", "desk"] {
        assert_eq!(current_of(&message, device), none, "{device}");
    }
    let new = server.id_of(ARIA).await;
    assert_ne!(new, old);

    desk.send(ReportPresenceRequest {
        journal_id: id,
        ..a_report(journal.as_ref(), &[])
    });
    let message = reader.next().await;
    assert_eq!(
        current_of(&message, "desk"),
        Some((ARIA.to_owned(), new.clone()))
    );
    // The file holds no id of before the restore: an answer hides such an id, and the file does
    // not.
    server.stop().await;
    let rows = rows(&home);
    let worlds: Vec<_> = rows
        .records
        .iter()
        .map(|row| {
            let is_laptop = row.key == laptop.id.to_string();
            (is_laptop, row.current_world_id.as_deref())
        })
        .collect();
    assert_eq!(worlds.len(), 2);
    assert!(worlds.contains(&(true, None)), "{worlds:?}");
    assert!(worlds.contains(&(false, Some(new.as_str()))), "{worlds:?}");
}

#[tokio::test]
async fn two_clients_of_a_device_after_a_restore() {
    let home = Home::new();
    let (server, journal) = waiting(&home);
    let old = server.id_of(ARIA).await;
    let reported = Some((ARIA.to_owned(), old));
    let none = Some((String::new(), String::new()));
    let mut reader = server.watch().await;
    let first = server.report(a_report(journal.as_ref(), &[])).await;
    reader
        .until(|message| current_of(message, "desk") == reported)
        .await;
    // The record follows each report of the second client, so the server holds both clients
    // before the restore.
    let none_yet = ReportPresenceRequest {
        current: Some(no_current_world()),
        ..a_report(journal.as_ref(), &[])
    };
    let second = server.report_as("chat", none_yet).await;
    reader
        .until(|message| current_of(message, "desk") == none)
        .await;
    second.send(a_report(journal.as_ref(), &[]));
    reader
        .until(|message| current_of(message, "desk") == reported)
        .await;

    restore_another(&server).await;
    first.leave().await.unwrap();
    let state = server.until(is_free("default")).await;
    let desk = state.record("desk").unwrap();
    assert_eq!(
        (
            desk.current_world.as_deref(),
            desk.current_world_id.as_str()
        ),
        (None, "")
    );
    assert!(desk.attached);
    let surfaces: Vec<_> = desk.surfaces.iter().map(of_surface).collect();
    assert_eq!(surfaces, [("chat", true, ""), ("default", false, "")]);
    // The second client leaves at the stop, and the file then holds what that client held.
    server.stop().await;
    assert_eq!(current_worlds(&rows(&home)), [None, None, None]);
    drop(second);
}

#[tokio::test]
async fn a_device_file_that_does_not_open_keeps_the_records() {
    let (home, journal, laptop) = home_with_laptop().await;
    let open_to = |mode| fs::set_permissions(home.devices(), fs::Permissions::from_mode(mode));
    open_to(0o644).unwrap();
    let server = home.start(journal.clone());
    server.state().await;
    server.stop().await;
    assert_eq!(records_of(&home, &laptop), Some(1));

    // The record goes when the file opens and does not hold the device.
    open_to(0o600).unwrap();
    let devices = DeviceFile::open_or_create(&home.devices()).unwrap();
    devices.remove(&laptop.key.hash()).unwrap();
    let server = home.start(journal);
    server.state().await;
    server.stop().await;
    assert_eq!(records_of(&home, &laptop), Some(0));
}

#[tokio::test]
async fn a_renamed_world_keeps_its_positions() {
    let (home, journal) = (Home::new(), memory(50));
    let server = home.start(journal.clone());
    let desk = server
        .report(a_report(journal.as_ref(), &[("main", 10)]))
        .await;
    let mut reader = server.watch().await;
    let first = position(ARIA, "main", 10);
    reader
        .until(|message| named(message).contains(&first))
        .await;
    server.rename(ARIA, "alpha/bryn").await.unwrap_err();
    let state = server.state().await;
    assert_eq!(state.positions(), ["alpha/aria main 10"]);
    let world = &state.record("desk").unwrap().current_world;
    assert_eq!(world.as_deref(), Some(ARIA));

    server.rename(ARIA, ANN).await.unwrap();
    let message = reader.next().await;
    assert!(message.whole);
    assert_eq!(named(&message), [position(ANN, "main", 10)]);
    drop(desk);
}

#[tokio::test]
async fn a_renamed_world_is_still_the_current_one() {
    let (home, journal, _) = home_with_laptop().await;
    let server = home.start(journal.clone());
    let _desk = server.report(a_report(journal.as_ref(), &[])).await;
    server.until(|message| holds(message, "desk", true)).await;
    server.rename(ARIA, ANN).await.unwrap();
    let state = server.state().await;
    let worlds: Vec<_> = state
        .records
        .iter()
        .map(|record| (record.name.as_str(), record.current_world.as_deref()))
        .collect();
    assert_eq!(worlds, [("desk", Some(ANN)), ("laptop", Some(ANN))]);
}

#[tokio::test]
async fn a_rename_whose_caller_leaves() {
    let (home, journal) = (Home::new(), memory(50));
    let server = home.start(journal.clone());
    reported(&server, journal.as_ref(), &[("main", 10)]).await;
    let request = proto::RenameWorldRequest {
        world_id: server.id_of(ARIA).await,
        new_world: ANN.to_owned(),
        ..Default::default()
    };
    let worlds = server.client(proto::WorldServiceClient::new);
    let rename = tokio::spawn(async move { worlds.rename_world(request).await.map(drop) });
    let renamed = home.path("config/characters/alpha/ann.toml");
    let begins = async {
        while !renamed.exists() {
            tokio::task::yield_now().await;
        }
    };
    bounded("the start of the rename", begins).await;
    rename.abort();
    let moved = position(ANN, "main", 10);
    server
        .until(|message| named(message).contains(&moved))
        .await;
}

#[tokio::test]
async fn the_metrics_of_the_presence() {
    let log = Log::default();
    let _guard = log.capture();
    let (home, journal) = (Home::new(), memory(50));
    let server = home.start(journal.clone());
    let first = server.report(a_report(journal.as_ref(), &[])).await;
    let second = a_report(journal.as_ref(), &[]);
    let second = server.report_as("chat", second).await;
    first.send(a_report(journal.as_ref(), &[("main", 10)]));
    second.send(a_report(journal.as_ref(), &[("main", 20)]));
    let reports = "monotonic_counter.mu.presence.reports=1";
    log.wait_for(4, reports).await;
    assert_eq!(log.last("gauge.mu.presence.attached="), "2");
    first.leave().await.unwrap();
    assert_eq!(log.last("gauge.mu.presence.attached="), "1");
    assert_eq!(log.count(reports), 4);
}

#[tokio::test]
async fn a_report_leaves_no_trace_in_the_log() {
    let log = Log::default();
    let guard = log.capture_from(tracing::Level::DEBUG);
    // The log names the count of the lines, so it is another number than the position.
    let (home, journal) = (Home::new(), memory(4800));
    let host = home.host(journal.clone());
    let host = host.devices(devices_of(Some(home.devices()), "quiet-otter"));
    let server = Server::start(home.0.path(), host);
    let first = a_report(journal.as_ref(), &[]);
    let otter = server.report_as("amber-den", first).await;
    let surface = otter.surface_id.clone();
    otter.send(a_report(journal.as_ref(), &[("main", 4711)]));
    let is_there = |message: &WatchPresenceResponse| !message.positions.is_empty();
    let state = server.until(is_there).await;
    assert_eq!(state.positions(), ["alpha/aria main 4711"]);
    otter.leave().await.unwrap();
    server.stop().await;
    drop(guard);
    assert_ne!(log.count("mu.presence.reports"), 0);
    let text = log.text();
    for name in ["quiet-otter", "amber-den", &surface] {
        assert!(!text.contains(name), "{name}: {text}");
    }
    // The time of a line can hold these digits as a part of a longer number.
    let mut words = text.split(|c: char| !c.is_ascii_alphanumeric());
    assert!(!words.any(|word| word == "4711"), "{text}");
}
