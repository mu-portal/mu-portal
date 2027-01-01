//! The parts that more than one test file of the server needs.

#![allow(dead_code, reason = "each test binary uses a part of this module")]

use std::io;
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use connectrpc::client::{ClientConfig, Http2Connection, SharedHttp2Connection};
use connectrpc::{ConnectError, ErrorCode};
use mu_core::{EventKind, FileJournal, Journal as _, NewEvent, Seq, Source, Ulid};
use mu_proto as proto;
use mu_server::{Control, Ending, HostBuilder, Identity, UnixSocket};
use proto::__buffa::oneof::open_surface_response::Message as SurfaceMessage;
use tempfile::TempDir;
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;

/// How long a test waits for a step of the server.
const BOUND: Duration = Duration::from_secs(30);

/// Runs `step`, and fails the test with `what` if it takes too long.
pub async fn bounded<T>(what: &str, step: impl Future<Output = T>) -> T {
    let answer = tokio::time::timeout(BOUND, step).await;
    answer.unwrap_or_else(|_| panic!("waited too long: {what}"))
}

/// The log of the server on the thread of the test.
#[derive(Clone, Default)]
pub struct Log(Arc<Mutex<Vec<u8>>>);

impl io::Write for Log {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        io::Write::write(&mut *self.0.lock().unwrap(), bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Log {
    /// Takes each line of this thread from the level `info` until the drop of the guard.
    pub fn capture(&self) -> tracing::subscriber::DefaultGuard {
        self.capture_from(tracing::Level::INFO)
    }

    /// Takes each line of this thread from `level` until the drop of the guard.
    pub fn capture_from(&self, level: tracing::Level) -> tracing::subscriber::DefaultGuard {
        let writer = self.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_writer(move || writer.clone())
            .with_max_level(level)
            .with_ansi(false)
            .finish();
        tracing::subscriber::set_default(subscriber)
    }

    pub fn text(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }

    /// Waits for a line that holds `part`.
    pub async fn wait(&self, part: &str) {
        self.wait_for(1, part).await;
    }

    /// Waits for `count` lines that hold `part`.
    pub async fn wait_for(&self, count: usize, part: &str) {
        let line = async {
            while self.count(part) < count {
                tokio::task::yield_now().await;
            }
        };
        bounded(part, line).await;
    }

    /// The number of the lines that hold `part`.
    pub fn count(&self, part: &str) -> usize {
        self.text()
            .lines()
            .filter(|line| line.contains(part))
            .count()
    }

    /// The word after the last `part`.
    pub fn last(&self, part: &str) -> String {
        let text = self.text();
        let (_, end) = text.rsplit_once(part).unwrap();
        end.split_whitespace().next().unwrap().to_owned()
    }
}

/// The messages of a restore of a backup of a new journal file with `count` events, and the
/// journal id of the backup.
pub fn backup_of(count: u64) -> (Vec<proto::RestoreJournalRequest>, String) {
    use proto::__buffa::oneof::restore_journal_request::Part;
    let dir = tempfile::tempdir().unwrap();
    let journal = FileJournal::open(&dir.path().join("j.db")).unwrap();
    for n in 1..=count {
        journal
            .append(&NewEvent {
                world: "alpha/aria".parse().unwrap(),
                kind: EventKind::Line,
                source: Source::Game,
                text: n.to_string(),
                depth: 0,
                metadata: mu_core::Metadata::default(),
                streams: mu_config::stream::Streams::main(),
                ways: mu_config::Ways::NONE,
            })
            .unwrap();
    }
    let head = journal.head().unwrap();
    let header = proto::JournalHeader {
        journal_id: head.journal_id.to_string(),
        created_ms: head.created_ms,
        anchor_seq: head.anchor_seq.0,
        anchor_hash: head.anchor_hash.to_vec(),
        last_seq: head.last_seq.0,
        last_hash: head.last_hash.to_vec(),
        version: 3,
        ..Default::default()
    };
    let mut requests = vec![proto::RestoreJournalRequest {
        part: Some(Part::from(header)),
        line: 1,
        ..Default::default()
    }];
    for (line, row) in (2..).zip(journal.stored(Seq(1), 1000).unwrap()) {
        let event = proto::StoredEvent {
            seq: row.event.seq.0,
            id: row.event.id.to_string(),
            origin_journal: row.origin_journal.to_string(),
            origin_seq: row.origin_seq.0,
            world: row.event.world.to_string(),
            kind: row.event.kind.name().to_owned(),
            source: row.event.source.name().to_owned(),
            text: row.event.text.clone(),
            time_ns: mu_core::journal::file::time_ns(row.event.time),
            depth: u32::from(row.event.depth),
            hash: row.hash.to_vec(),
            world_id: row.world_id.unwrap().to_bytes().to_vec(),
            ..Default::default()
        };
        requests.push(proto::RestoreJournalRequest {
            part: Some(Part::Event(Box::new(event))),
            line,
            ..Default::default()
        });
    }
    (requests, head.journal_id.to_string())
}

/// A surface that a client runs. A drop ends the call.
pub struct OpenSurface {
    stream: connectrpc::client::ServerStream<Body, proto::OpenSurfaceResponseView<'static>>,
    pub opened: proto::SurfaceOpened,
}

impl OpenSurface {
    /// Runs the surface `name` as a new client on the connection of `surfaces`.
    pub async fn open(
        surfaces: &proto::SurfaceServiceClient<SharedHttp2Connection>,
        name: &str,
    ) -> Self {
        let (stream, first) = first_of(surfaces, &a_surface(name)).await.unwrap();
        let Some(SurfaceMessage::Opened(opened)) = first else {
            panic!("the surface {name} is not open: {first:?}");
        };
        Self {
            stream,
            opened: *opened,
        }
    }

    /// The next message, or none at the end of the call.
    pub async fn next(&mut self) -> Option<SurfaceMessage> {
        let message = bounded("a message of the surface", self.stream.message()).await;
        message.ok()??.to_owned_message().message
    }
}

/// A request of a new client for the surface `name`.
pub fn a_surface(name: &str) -> proto::OpenSurfaceRequest {
    proto::OpenSurfaceRequest {
        name: name.to_owned(),
        client_id: Ulid::generate().to_string(),
        ..Default::default()
    }
}

/// The stream that `request` opens with its first message, or the code and the text of the
/// refusal.
pub async fn first_of(
    surfaces: &proto::SurfaceServiceClient<SharedHttp2Connection>,
    request: &proto::OpenSurfaceRequest,
) -> Result<
    (
        connectrpc::client::ServerStream<Body, proto::OpenSurfaceResponseView<'static>>,
        Option<SurfaceMessage>,
    ),
    (ErrorCode, String),
> {
    let refusal = |error: ConnectError| (error.code, error.message.unwrap_or_default());
    let call = surfaces.open_surface(request.clone());
    let mut stream = bounded("the surface", call).await.map_err(refusal)?;
    let first = bounded("the first message of the surface", stream.message()).await;
    let first = first.map_err(refusal)?;
    let first = first.and_then(|first| first.to_owned_message().message);
    Ok((stream, first))
}

/// One open call of `ReportPresence`, and the surface that its client runs.
pub struct Reporter {
    pub reports: mpsc::UnboundedSender<proto::ReportPresenceRequest>,
    pub call: JoinHandle<Result<(), (ErrorCode, String)>>,
    pub surface_id: String,
    pub surface: Option<OpenSurface>,
}

impl Reporter {
    /// Runs `surface`, opens the call on the connection of `play`, and sends `first`.
    pub fn open(
        play: proto::PlayServiceClient<SharedHttp2Connection>,
        surface: OpenSurface,
        first: proto::ReportPresenceRequest,
    ) -> Self {
        let surface_id = surface.opened.id.clone();
        Self {
            surface: Some(surface),
            ..Self::for_surface(play, &surface_id, first)
        }
    }

    /// Opens the call on the connection of `play` with no open surface, and sends `first` for the
    /// surface with the id `surface_id`.
    pub fn for_surface(
        play: proto::PlayServiceClient<SharedHttp2Connection>,
        surface_id: &str,
        first: proto::ReportPresenceRequest,
    ) -> Self {
        let (reports, requests) = mpsc::unbounded_channel();
        let requests = futures::stream::unfold(requests, |mut requests| async {
            requests.recv().await.map(|request| (request, requests))
        });
        let call = tokio::spawn(async move {
            let answer = play.report_presence(requests).await;
            answer
                .map(drop)
                .map_err(|error| (error.code, error.message.unwrap_or_default()))
        });
        let reporter = Reporter {
            reports,
            call,
            surface_id: surface_id.to_owned(),
            surface: None,
        };
        reporter.send(first);
        reporter
    }

    /// Sends `report` for the surface of the client.
    pub fn send(&self, report: proto::ReportPresenceRequest) {
        let report = proto::ReportPresenceRequest {
            surface_id: self.surface_id.clone(),
            ..report
        };
        self.reports.send(report).unwrap();
    }

    /// Ends the stream of the reports, and gives the end of the call.
    pub async fn leave(self) -> Result<(), (ErrorCode, String)> {
        drop(self.reports);
        bounded("the end of the call", self.call).await.unwrap()
    }
}

type Body = <SharedHttp2Connection as connectrpc::client::ClientTransport>::ResponseBody;

/// An open stream of `WatchPresence`.
pub struct Reader(
    connectrpc::client::ServerStream<Body, proto::WatchPresenceResponseView<'static>>,
);

impl Reader {
    /// Opens the stream on the connection of `view`.
    pub async fn open(view: &proto::ViewServiceClient<SharedHttp2Connection>) -> Self {
        let stream = view.watch_presence(proto::WatchPresenceRequest::default());
        Self(bounded("the watch", stream).await.unwrap())
    }

    pub async fn next(&mut self) -> proto::WatchPresenceResponse {
        let message = bounded("a message of the watch", self.0.message()).await;
        message.unwrap().unwrap().to_owned_message()
    }

    /// Reads up to the first message that `is_there` takes, and gives how many it read.
    pub async fn until(
        &mut self,
        is_there: impl Fn(&proto::WatchPresenceResponse) -> bool,
    ) -> usize {
        self.read_to(is_there).await.0
    }

    /// The first message that `is_there` takes.
    pub async fn first(
        &mut self,
        is_there: impl Fn(&proto::WatchPresenceResponse) -> bool,
    ) -> proto::WatchPresenceResponse {
        self.read_to(is_there).await.1
    }

    async fn read_to(
        &mut self,
        is_there: impl Fn(&proto::WatchPresenceResponse) -> bool,
    ) -> (usize, proto::WatchPresenceResponse) {
        for count in 1.. {
            let message = self.next().await;
            if is_there(&message) {
                return (count, message);
            }
        }
        unreachable!("the loop has no end")
    }
}

/// An id that no world of a test has.
pub const NO_WORLD: &str = "01JG3ZK0A1B2C3D4E5F6G7H8J9";

/// The field `id` of the world `world` in `ListWorlds` of `view`.
pub async fn id_of(view: &proto::ViewServiceClient<SharedHttp2Connection>, world: &str) -> String {
    let list = view.list_worlds(proto::ListWorldsRequest::default());
    let list = bounded("the list of the worlds", list).await.unwrap();
    let mut worlds = list.into_owned().worlds.into_iter();
    let listed = worlds.find(|listed| listed.name == world);
    listed.unwrap_or_else(|| panic!("the world {world}")).id
}

/// The position `seq` of `stream` of the world with the id `world_id`, as a report holds it.
pub fn position_by_id(world_id: &str, stream: &str, seq: u64) -> proto::ReadPosition {
    proto::ReadPosition {
        world_id: world_id.to_owned(),
        stream: stream.to_owned(),
        seq,
        ..Default::default()
    }
}

/// The position `seq` of `stream` of `world`, with no id of the world.
pub fn position(world: &str, stream: &str, seq: u64) -> proto::ReadPosition {
    proto::ReadPosition {
        world: world.to_owned(),
        stream: stream.to_owned(),
        seq,
        ..Default::default()
    }
}

/// Each position of `message` with no id of its world, so that a test compares the names.
pub fn named(message: &proto::WatchPresenceResponse) -> Vec<proto::ReadPosition> {
    let positions = message.positions.iter();
    positions
        .map(|each| position(&each.world, &each.stream, each.seq))
        .collect()
}

/// Whether `message` holds a record of `name` that is attached or not, as `is_attached` says.
pub fn holds(message: &proto::WatchPresenceResponse, name: &str, is_attached: bool) -> bool {
    let mut records = message.records.iter();
    records.any(|record| record.name == name && record.attached == is_attached)
}

/// A journal that cannot store the id of a name that it does not know, while it is told to.
pub struct NoId {
    journal: Arc<dyn mu_core::Journal>,
    fails: std::sync::atomic::AtomicBool,
}

impl NoId {
    /// A journal in memory with no event, which cannot store an id if `fails` is set.
    pub fn new(fails: bool) -> Arc<Self> {
        Self::over(Arc::new(mu_core::MemoryJournal::new(64).unwrap()), fails)
    }

    /// The journal `journal`, which cannot store an id if `fails` is set.
    pub fn over(journal: Arc<dyn mu_core::Journal>, fails: bool) -> Arc<Self> {
        Arc::new(Self {
            journal,
            fails: std::sync::atomic::AtomicBool::new(fails),
        })
    }

    /// No id of a new name can be stored from now on.
    pub fn fail(&self) {
        self.fails.store(true, std::sync::atomic::Ordering::SeqCst);
    }

    /// Each question for an id works from now on.
    pub fn heal(&self) {
        self.fails.store(false, std::sync::atomic::Ordering::SeqCst);
    }
}

impl mu_core::Journal for NoId {
    fn append(&self, event: &NewEvent) -> Result<mu_core::Event, mu_core::JournalError> {
        self.journal.append(event)
    }

    fn read(&self, from: Seq, limit: usize) -> Result<mu_core::Page, mu_core::JournalError> {
        self.journal.read(from, limit)
    }

    fn read_world(
        &self,
        world: &mu_core::WorldName,
        from: Seq,
        limit: usize,
    ) -> Result<Vec<mu_core::Event>, mu_core::JournalError> {
        self.journal.read_world(world, from, limit)
    }

    fn search(
        &self,
        request: &mu_core::SearchRequest,
    ) -> Result<mu_core::SearchPage, mu_core::JournalError> {
        self.journal.search(request)
    }

    fn rename_world(
        &self,
        old: &mu_core::WorldName,
        new: &mu_core::WorldName,
    ) -> Result<(), mu_core::JournalError> {
        self.journal.rename_world(old, new)
    }

    fn world_id(&self, world: &mu_core::WorldName) -> Result<mu_core::Ulid, mu_core::JournalError> {
        let fails = self.fails.load(std::sync::atomic::Ordering::SeqCst);
        if fails && !self.journal.worlds()?.values().any(|known| known == world) {
            return Err(mu_core::JournalError::Failed(Box::new(io::Error::other(
                "the disk is full",
            ))));
        }
        self.journal.world_id(world)
    }

    fn worlds(
        &self,
    ) -> Result<std::collections::BTreeMap<mu_core::Ulid, mu_core::WorldName>, mu_core::JournalError>
    {
        self.journal.worlds()
    }

    fn open(&self, from: Seq, limit: usize) -> Result<mu_core::Opened, mu_core::JournalError> {
        self.journal.open(from, limit)
    }

    fn set_streams(
        &self,
        world: &mu_core::WorldName,
        change: &mu_core::StreamsChange,
    ) -> Result<(), mu_core::JournalError> {
        self.journal.set_streams(world, change)
    }

    fn stream_rules(
        &self,
        world: &mu_core::WorldName,
    ) -> Result<Option<mu_core::Fingerprint>, mu_core::JournalError> {
        self.journal.stream_rules(world)
    }

    fn stream_versions(&self) -> &mu_core::StreamVersions {
        self.journal.stream_versions()
    }

    fn last(&self) -> Seq {
        self.journal.last()
    }

    fn head(&self) -> Result<mu_core::Head, mu_core::RestoreError> {
        self.journal.head()
    }

    fn restore(
        &self,
        head: &mu_core::Head,
        chain: mu_core::Chain,
    ) -> Result<Box<dyn mu_core::Restore + '_>, mu_core::RestoreError> {
        self.journal.restore(head, chain)
    }

    fn journal_id(&self) -> mu_core::Ulid {
        self.journal.journal_id()
    }
}

/// A host that serves. A test ends it with [`Serving::stop`] or [`Serving::ended`], which join
/// the serve task, so an error of `serve` or a panic of the serve task fails the test.
pub struct Serving {
    _dir: TempDir,
    socket: PathBuf,
    stop: Option<oneshot::Sender<()>>,
    task: Option<JoinHandle<Ending>>,
}

impl Serving {
    /// Opens the host of `builder` and serves it on a socket in a private directory.
    pub fn start(builder: HostBuilder) -> Self {
        let host = builder.open().unwrap();
        let dir = tempfile::Builder::new()
            .permissions(std::fs::Permissions::from_mode(0o700))
            .tempdir()
            .unwrap();
        let socket = dir.path().join("s.sock");
        let identity = Identity {
            version: "test".to_owned(),
            binary_size: 0,
            binary_modified_ns: 0,
        };
        let control = Control::new(identity, Box::new(|| Box::pin(async { Ok(()) })));
        let (stop, stopped) = oneshot::channel::<()>();
        let served = UnixSocket::bind(&socket).unwrap();
        let task = tokio::spawn(async move {
            host.serve(served, control, async move {
                let _ = stopped.await;
            })
            .await
            .unwrap()
        });
        Self {
            _dir: dir,
            socket,
            stop: Some(stop),
            task: Some(task),
        }
    }

    /// Asks the host to stop, and waits for its end.
    pub async fn stop(mut self) {
        // A host that ended by itself takes no stop, so the send fails.
        let sent = self.stop.take().unwrap().send(());
        assert_eq!((self.ended().await, sent), (Ending::Exit, Ok(())));
    }

    /// Waits for the end of the host.
    pub async fn ended(mut self) -> Ending {
        bounded("the host ends", self.task.take().unwrap())
            .await
            .expect("the host serves with no error")
    }

    /// A client of one service of the host, which `client` makes.
    pub fn client<C>(&self, client: impl FnOnce(SharedHttp2Connection, ClientConfig) -> C) -> C {
        let authority = axum::http::Uri::from_static("http://localhost");
        let connection = Http2Connection::lazy_unix(&self.socket, authority.clone()).shared(16);
        client(connection, ClientConfig::new(authority))
    }

    /// The field `id` of the world `world` in `ListWorlds`.
    pub async fn id_of(&self, world: &str) -> String {
        id_of(&self.client(proto::ViewServiceClient::new), world).await
    }
}

impl Drop for Serving {
    fn drop(&mut self) {
        if let Some(task) = self.task.take() {
            task.abort();
            assert!(
                std::thread::panicking(),
                "the test ends the host with Serving::stop or Serving::ended"
            );
        }
    }
}
