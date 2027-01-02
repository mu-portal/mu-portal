//! A served API for the tests of this crate, and the log of a test.

use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use axum::extract::connect_info::Connected;
use axum::serve::{IncomingStream, Listener};
use connectrpc::client::{ClientConfig, Http2Connection, SharedHttp2Connection};
use mu_config::stream::Streams;
use mu_core::world::DirSnapshot;
use mu_core::{
    EventKind, ImagesMode, Journal, MemoryJournal, NewEvent, Portal, ResolvedWorld, Source,
    WorldName, WorldSetup,
};
use tempfile::TempDir;
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tracing_subscriber::fmt::format::FmtSpan;

use crate::access::{Caller, Scope};
use crate::images::Images;
use crate::listener::serve_on;
use crate::secrets::SecretRouter;
use crate::service::Shown;
use crate::{Control, Identity, Opened, PortalApi, Store, WorldRecipe};

/// The world of the served API.
pub(crate) fn aria() -> WorldName {
    "alpha/aria".parse().unwrap()
}

/// A line of the game with `text`.
pub(crate) fn line(text: &str) -> NewEvent {
    NewEvent {
        world: aria(),
        kind: EventKind::Line,
        source: Source::Game,
        text: text.to_owned(),
        depth: 0,
        metadata: mu_core::Metadata::default(),
        streams: Streams::main(),
        ways: mu_config::Ways::NONE,
    }
}

/// A Unix socket whose callers have one scope.
struct Scoped {
    listener: UnixListener,
    scope: Scope,
}

impl Listener for Scoped {
    type Io = UnixStream;
    type Addr = Scope;

    async fn accept(&mut self) -> (UnixStream, Scope) {
        let (stream, _) = Listener::accept(&mut self.listener).await;
        (stream, self.scope)
    }

    fn local_addr(&self) -> io::Result<Scope> {
        Ok(self.scope)
    }
}

impl Connected<IncomingStream<'_, Scoped>> for Caller {
    fn connect_info(stream: IncomingStream<'_, Scoped>) -> Self {
        Self::with_scope(*stream.remote_addr())
    }
}

/// The parts of an API on a journal of `alpha/aria`.
pub(crate) struct Parts {
    pub(crate) api: PortalApi,
    journal: Arc<MemoryJournal>,
    control: Arc<Control>,
    stop: watch::Sender<bool>,
}

impl Parts {
    /// An API for a world with the mode `images`, and a journal that keeps the last `limit`
    /// events.
    pub(crate) async fn new(images: ImagesMode, limit: usize) -> Self {
        Self::over(images, limit, |journal| journal).await
    }

    /// As [`Parts::new`], with an API that reads and writes through the journal that `wrap`
    /// makes of the journal of the parts.
    pub(crate) async fn over(
        images: ImagesMode,
        limit: usize,
        wrap: impl FnOnce(Arc<MemoryJournal>) -> Arc<dyn Journal>,
    ) -> Self {
        let journal = Arc::new(MemoryJournal::with_limit(16, limit).unwrap());
        let world = ResolvedWorld {
            images,
            ..ResolvedWorld::with_default_login(aria(), "env:UNUSED".parse().unwrap())
        };
        let portal = Portal::start(
            wrap(Arc::clone(&journal)),
            vec![WorldSetup::without_transport(world)],
            Vec::new(),
        );
        // The server does this before a client reads. A later pass can end the stream of a client.
        assert_eq!(portal.settle_streams().await, []);
        let Opened { store, .. } = Store::open(
            None,
            DirSnapshot::default(),
            Box::new(|_| Ok(())),
            Box::new(|_| {}),
        )
        .unwrap();
        let recipe = WorldRecipe::new(Arc::new(SecretRouter::env_only()));
        let identity = Identity {
            version: "test".to_owned(),
            binary_size: 0,
            binary_modified_ns: 0,
        };
        let control = Arc::new(Control::new(
            identity,
            Box::new(|| Box::pin(async { Ok(()) })),
        ));
        let (stop, stopping) = watch::channel(false);
        let api = PortalApi::new(
            portal,
            "id".to_owned(),
            stopping,
            Arc::new(store),
            Arc::new(recipe),
            Shown {
                config_dir: None,
                journal: "memory".to_owned(),
            },
            Arc::clone(&control),
        );
        Self {
            api,
            journal,
            control,
            stop,
        }
    }
}

/// A served API, until the test drops it.
pub(crate) struct TestApi {
    pub(crate) journal: Arc<MemoryJournal>,
    pub(crate) control: Arc<Control>,
    pub(crate) socket: PathBuf,
    /// The channel that ends each stream and each fetch.
    pub(crate) stop: watch::Sender<bool>,
    _dir: TempDir,
    task: JoinHandle<io::Result<()>>,
}

impl Drop for TestApi {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl TestApi {
    /// Serves the API of `parts` with `images`. Each caller has `scope`, or the listener gives no
    /// caller.
    pub(crate) fn serve(parts: Parts, images: Images, scope: Option<Scope>) -> Self {
        let Parts {
            api,
            journal,
            control,
            stop,
        } = parts;
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("s.sock");
        let listener = UnixListener::bind(&socket).unwrap();
        let router = api.with_images(images).router();
        let task = tokio::spawn(async move {
            match scope {
                Some(scope) => {
                    serve_on(Scoped { listener, scope }, router, std::future::pending()).await
                }
                None => axum::serve(listener, router).await,
            }
        });
        Self {
            journal,
            control,
            socket,
            stop,
            _dir: dir,
            task,
        }
    }

    /// A client of one service of the API, which `client` makes.
    pub(crate) fn client<C>(
        &self,
        client: impl FnOnce(SharedHttp2Connection, ClientConfig) -> C,
    ) -> C {
        let authority = axum::http::Uri::from_static("http://localhost");
        let connection = Http2Connection::lazy_unix(&self.socket, authority.clone()).shared(16);
        client(connection, ClientConfig::new(authority))
    }

    /// Records `event`, and gives its number.
    pub(crate) fn record(&self, event: &NewEvent) -> u64 {
        self.journal.append(event).unwrap().seq.0
    }
}

/// The log lines of a test.
#[derive(Clone, Default)]
pub(crate) struct Logs(Arc<Mutex<Vec<u8>>>);

impl io::Write for Logs {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Logs {
    /// The log of a subscriber that writes a line at the end of each span, with its fields.
    pub(crate) fn dispatch(&self) -> tracing::Dispatch {
        let writer = self.clone();
        tracing::Dispatch::new(
            tracing_subscriber::fmt()
                .with_writer(move || writer.clone())
                .with_ansi(false)
                .without_time()
                .with_span_events(FmtSpan::CLOSE)
                .finish(),
        )
    }

    pub(crate) fn text(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }

    /// The lines with `part`.
    pub(crate) fn with(&self, part: &str) -> Vec<String> {
        let text = self.text();
        let lines = text.lines().filter(|line| line.contains(part));
        lines.map(|line| line.trim().to_owned()).collect()
    }
}
