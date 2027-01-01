//! The devices on other machines, over real iroh endpoints on this machine and with no relay.

mod support;

use std::io;
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};

use connectrpc::client::{ClientConfig, Http2Connection, SharedHttp2Connection};
use connectrpc::{ErrorCode, UnaryResponse};
use futures::future::BoxFuture;
use futures::{StreamExt as _, stream};
use hyper_util::rt::TokioIo;
use iroh::endpoint::{Connection, RecvStream, SendStream};
use iroh::{Endpoint, RelayUrl};
use mu_config::DeviceName;
use mu_core::world::DirSnapshot;
use mu_core::{EventKind, Journal, MemoryJournal, NewEvent, Source};
use mu_identity::code::agree_as_device;
use mu_identity::endpoint::{self, ALPN, Close, Sockets, StartError};
use mu_identity::key::PrivateKey;
use mu_identity::link::Link;
use mu_identity::message::{self, FromDevice, FromServer, Hello};
use mu_identity::relays::{Reach, Relays};
use mu_identity::tls::{self, DeviceStream, Protocol, client_config};
use mu_proto as proto;
use mu_server::devices::store::{DeviceFile, NewDevice};
use mu_server::devices::{Bind, Devices};
use mu_server::secrets::keychain::{Keychain, MemoryKeychain};
use mu_server::secrets::{OnePasswordSettings, SecretRouter, StoreKind};
use mu_server::{Control, HostBuilder, Identity, Scope, UnixSocket};
use proto::__buffa::oneof::new_login::Password as LoginPassword;
use proto::__buffa::oneof::open_pairing_response::Message;
use proto::__buffa::oneof::open_surface_response::Message as SurfaceMessage;
use proto::__buffa::oneof::report_presence_request::Current;
use secrecy::SecretString;
use tempfile::TempDir;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _, Join};
use tokio::sync::{Notify, mpsc, oneshot, watch};
use tokio::task::JoinHandle;

use support::{
    Log, NO_WORLD, OpenSurface, Reader, Reporter, a_surface, bounded, first_of, holds, named,
    position, position_by_id,
};

type IrohStream = DeviceStream<Join<RecvStream, SendStream>>;

/// A server before its start, in directories of the test.
struct Setup {
    dir: TempDir,
    /// The host name of the machine.
    host_name: &'static str,
    relays: Relays,
    journal: Arc<MemoryJournal>,
    keychain: Arc<MemoryKeychain>,
    /// The states of the relay that the server sees in place of the real ones.
    relay_states: Option<mpsc::UnboundedReceiver<Option<RelayUrl>>>,
}

impl Setup {
    fn new() -> Self {
        let mode = std::os::unix::fs::PermissionsExt::from_mode(0o700);
        let dir = tempfile::Builder::new().permissions(mode).tempdir();
        Self {
            dir: dir.unwrap(),
            host_name: "desk",
            relays: Relays::Named(Vec::new()),
            journal: Arc::new(MemoryJournal::new(16).unwrap()),
            keychain: Arc::new(MemoryKeychain::new()),
            relay_states: None,
        }
    }

    fn file(&self) -> PathBuf {
        self.dir.path().join("journal.db.devices")
    }

    /// Stores a device with a new key.
    fn paired(&self, name: &str, scope: Scope) -> PrivateKey {
        let key = PrivateKey::generate().unwrap();
        let device = NewDevice {
            name: DeviceName::new(name).unwrap(),
            key: key.public().clone(),
            scope,
            paired_ms: 1,
        };
        let file = DeviceFile::open_or_create(&self.file()).unwrap();
        file.put(&device).unwrap();
        key
    }

    /// Changes the scope of each stored device, also to a text that no build knows.
    fn set_scope(&self, scope: &str) {
        let conn = rusqlite::Connection::open(self.file()).unwrap();
        conn.execute("UPDATE devices SET scope = ?1", [scope])
            .unwrap();
    }

    /// Starts the server. `gate` runs before each start of iroh.
    fn start_with(
        mut self,
        gate: impl Fn() -> BoxFuture<'static, Result<(), StartError>> + Send + Sync + 'static,
    ) -> Server {
        let (sender, endpoint) = watch::channel(None);
        let starts = Arc::new(AtomicUsize::new(0));
        let count = Arc::clone(&starts);
        let bind: Bind = Box::new(move |key, relays, port| {
            count.fetch_add(1, Ordering::SeqCst);
            let (open, sender) = (gate(), sender.clone());
            Box::pin(async move {
                open.await?;
                let endpoint = endpoint::serve(&key, &relays, port, Sockets::Loopback).await?;
                sender.send_replace(Some(endpoint.clone()));
                Ok(endpoint)
            })
        });
        let config = self.dir.path().join("config");
        std::fs::create_dir_all(&config).unwrap();
        let mut devices = Devices::new(
            Some(self.file()),
            Some(self.relays.clone()),
            Sockets::Loopback,
            self.host_name,
        )
        .with_bind(bind);
        if let Some(states) = self.relay_states.take() {
            let states = Mutex::new(Some(states));
            devices = devices.with_relay_states(Box::new(move |_| {
                let states = states.lock().unwrap().take().unwrap();
                stream::unfold(states, |mut states| async {
                    states.recv().await.map(|state| (state, states))
                })
                .boxed()
            }));
        }
        let keychain = Arc::clone(&self.keychain) as Arc<dyn Keychain>;
        let router = SecretRouter::new(Some(keychain), OnePasswordSettings::default())
            .unwrap()
            .with_store(Some(StoreKind::Keychain));
        let host = HostBuilder::new(Some(&config), DirSnapshot::take(&config).unwrap())
            .journal(Arc::clone(&self.journal) as Arc<dyn Journal>)
            .devices(devices)
            .secrets(Arc::new(router))
            .open()
            .unwrap();
        let socket = self.dir.path().join("s.sock");
        let served = UnixSocket::bind(&socket).unwrap();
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
        Server {
            setup: self,
            socket,
            endpoint,
            starts,
            stop: Some(stop),
            task,
        }
    }

    fn start(self) -> Server {
        self.start_with(|| Box::pin(async { Ok(()) }))
    }
}

/// A server that runs until the test drops it.
struct Server {
    setup: Setup,
    socket: PathBuf,
    /// The newest endpoint of the server.
    endpoint: watch::Receiver<Option<Endpoint>>,
    starts: Arc<AtomicUsize>,
    stop: Option<oneshot::Sender<()>>,
    task: JoinHandle<()>,
}

impl Drop for Server {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl Server {
    /// A client of one service over the Unix socket.
    fn host<C>(&self, client: impl FnOnce(SharedHttp2Connection, ClientConfig) -> C) -> C {
        let authority = axum::http::Uri::from_static("http://localhost");
        let connection = Http2Connection::lazy_unix(&self.socket, authority.clone()).shared(16);
        client(connection, ClientConfig::new(authority))
    }

    async fn the_socket_answers(&self) {
        let client = self.host(proto::ViewServiceClient::new);
        let call = client.list_worlds(proto::ListWorldsRequest::default());
        bounded("ListWorlds on the Unix socket", call)
            .await
            .unwrap();
    }

    /// The state of iroh, and the counts of the paired and the connected devices.
    async fn status(&self) -> (proto::IrohState, u32, u32) {
        let client = self.host(proto::ViewServiceClient::new);
        let status = client.get_server_status(proto::GetServerStatusRequest::default());
        let status = bounded("the status", status).await.unwrap().into_owned();
        let state = status.iroh.as_known().unwrap();
        (state, status.paired_devices, status.connected_devices)
    }

    /// The entries of `ListDevices` on the host.
    async fn list(&self) -> Vec<proto::Device> {
        let host = self.host(proto::DeviceServiceClient::new);
        let list = host.list_devices(proto::ListDevicesRequest::default());
        let list = bounded("the list of the devices", list).await;
        list.unwrap().into_owned().devices
    }

    /// The name of each device, and whether it is the host.
    async fn names(&self) -> Vec<(String, bool)> {
        let list = self.list().await.into_iter();
        list.map(|device| (device.name, device.on_host)).collect()
    }

    /// The path of the settings of the device `name`.
    async fn settings(&self, name: &str) -> PathBuf {
        let list = self.list().await;
        let device = list.iter().find(|device| device.name == name).unwrap();
        let config = self.setup.dir.path().join("config");
        config.join(format!("clients/devices/{}.toml", device.id))
    }

    async fn running(&self) -> Endpoint {
        let mut endpoint = self.endpoint.clone();
        let running = endpoint.wait_for(Option::is_some);
        bounded("the start of iroh", running)
            .await
            .unwrap()
            .clone()
            .unwrap()
    }

    async fn reach(&self) -> Reach {
        endpoint::reach(&self.running().await, &self.setup.relays)
    }

    /// Opens the connection of the device with `key` for `protocol`.
    async fn dial(&self, key: &PrivateKey, protocol: Protocol) -> Dialed {
        let server = DeviceFile::open(&self.setup.file()).unwrap().unwrap();
        let config = client_config(key, protocol, server.keys().key.public().hash()).unwrap();
        let reach = self.reach().await;
        let endpoint = endpoint::dial(&reach).await.unwrap();
        let connection = endpoint.connect(reach.address(), ALPN);
        let connection = bounded("the connection", connection).await.unwrap();
        let (send, receive) = connection.open_bi().await.unwrap();
        let stream = tokio::io::join(receive, send);
        let stream = bounded("the TLS", tls::connect(stream, Arc::new(config))).await;
        Dialed {
            endpoint,
            connection,
            stream,
        }
    }

    /// Connects the paired device with `key`.
    async fn connect(&self, key: &PrivateKey) -> Paired {
        let dialed = self.dial(key, Protocol::Api).await;
        let mut stream = dialed.stream.unwrap();
        let hello = bounded("the hello", message::read(&mut stream)).await;
        let authority = axum::http::Uri::from_static("http://localhost");
        let connector = Once(Some(stream));
        let http = Http2Connection::lazy_with_connector(connector, authority);
        Paired {
            _endpoint: dialed.endpoint,
            connection: dialed.connection,
            hello: hello.unwrap(),
            http: http.shared(16),
        }
    }

    /// Records a line with `text` in the journal of the server.
    fn record(&self, text: &str) {
        let line = NewEvent {
            world: "alpha/aria".parse().unwrap(),
            kind: EventKind::Line,
            source: Source::Game,
            text: text.to_owned(),
            depth: 0,
            metadata: mu_core::Metadata::default(),
            streams: mu_config::stream::Streams::main(),
            ways: mu_config::Ways::NONE,
        };
        self.setup.journal.append(&line).unwrap();
    }

    /// Opens a pairing over the Unix socket, and gives its link and its messages.
    async fn pair(&self) -> (Link, PairingStream) {
        self.pair_as(None).await
    }

    /// Opens a pairing, which gives the host the name `name` first.
    async fn pair_as(&self, name: Option<&str>) -> (Link, PairingStream) {
        let client = self.host(proto::PairingServiceClient::new);
        let request = proto::OpenPairingRequest {
            scope: proto::DeviceScope::Play.into(),
            server_name: name.map(str::to_owned),
            ..Default::default()
        };
        let stream = bounded("the pairing", client.open_pairing(request)).await;
        let mut stream = PairingStream(stream.unwrap());
        let Message::Link(link) = stream.next().await else {
            panic!("the first message is no link");
        };
        let link = Link::parse(&SecretString::from(link.link.clone())).unwrap();
        (link, stream)
    }
}

type Body = <SharedHttp2Connection as connectrpc::client::ClientTransport>::ResponseBody;

type EventStream = connectrpc::client::ServerStream<Body, proto::SubscribeResponseView<'static>>;

/// The messages of one pairing.
struct PairingStream(
    connectrpc::client::ServerStream<Body, proto::OpenPairingResponseView<'static>>,
);

impl PairingStream {
    async fn next(&mut self) -> Message {
        let message = bounded("a message of the pairing", self.0.message()).await;
        let message = message.unwrap().unwrap().to_owned_message();
        message.message.unwrap()
    }
}

/// The device side of a connection after its handshake.
struct Dialed {
    endpoint: Endpoint,
    connection: Connection,
    stream: io::Result<IrohStream>,
}

/// A connected device.
struct Paired {
    _endpoint: Endpoint,
    connection: Connection,
    hello: Hello,
    http: SharedHttp2Connection,
}

impl Paired {
    fn client<C>(&self, client: impl FnOnce(SharedHttp2Connection, ClientConfig) -> C) -> C {
        let authority = axum::http::Uri::from_static("http://localhost");
        client(self.http.clone(), ClientConfig::new(authority))
    }

    /// The stream of the events after its hello.
    async fn events(&self) -> EventStream {
        let view = self.client(proto::ViewServiceClient::new);
        let stream = view.subscribe(proto::SubscribeRequest::default());
        let mut stream = bounded("the stream", stream).await.unwrap();
        let hello = bounded("the hello of the stream", stream.message()).await;
        hello.unwrap().unwrap();
        stream
    }
}

/// The connector of one stream that is open already.
struct Once(Option<IrohStream>);

impl tower_service::Service<axum::http::Uri> for Once {
    type Response = TokioIo<IrohStream>;
    type Error = io::Error;
    type Future = std::future::Ready<io::Result<Self::Response>>;

    fn poll_ready(&mut self, _: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, _: axum::http::Uri) -> Self::Future {
        let stream = self.0.take().map(TokioIo::new);
        std::future::ready(stream.ok_or_else(|| io::ErrorKind::NotConnected.into()))
    }
}

/// The reason of the server for the end of `connection`.
async fn closed(connection: &Connection) -> Option<Close> {
    bounded("the end of the connection", connection.closed()).await;
    Close::of(connection)
}

/// A send to a world that no server of a test lists.
fn a_send() -> proto::SendRequest {
    proto::SendRequest {
        world_id: NO_WORLD.to_owned(),
        text: "look".to_owned(),
        ..Default::default()
    }
}

#[tokio::test]
async fn an_unpaired_device_reaches_no_call() {
    let setup = Setup::new();
    setup.paired("laptop", Scope::Play);
    let server = setup.start();
    let stranger = PrivateKey::generate().unwrap();
    let dialed = server.dial(&stranger, Protocol::Api).await;
    assert_eq!(closed(&dialed.connection).await, Some(Close::NotAccepted));
    if let Ok(mut stream) = dialed.stream {
        message::read::<Hello, _>(&mut stream).await.unwrap_err();
    }
    assert_eq!(server.status().await, (proto::IrohState::On, 1, 0));
    server.the_socket_answers().await;
}

#[tokio::test]
async fn a_revoke_ends_an_open_stream() {
    let setup = Setup::new();
    let laptop = setup.paired("laptop", Scope::Play);
    let tablet = setup.paired("tablet", Scope::Play);
    let server = setup.start();
    let device = server.connect(&laptop).await;
    let mut stream = device.events().await;
    let other = server.connect(&tablet).await;
    let mut going = other.events().await;
    assert_eq!(server.status().await, (proto::IrohState::On, 2, 2));

    revoke_laptop(&server).await;
    server.record("after the revoke");
    let end = bounded("the end of the stream", stream.message()).await;
    assert!(!matches!(end, Ok(Some(_))));
    let event = bounded("the event of the tablet", going.message()).await;
    let event = event.unwrap().unwrap().to_owned_message().message.unwrap();
    let proto::__buffa::oneof::subscribe_response::Message::Event(event) = event else {
        panic!("the tablet got no event");
    };
    assert_eq!(event.text, "after the revoke");
    assert_eq!(closed(&device.connection).await, Some(Close::NotAccepted));
    let again = server.dial(&laptop, Protocol::Api).await;
    assert_eq!(closed(&again.connection).await, Some(Close::NotAccepted));
    server.the_socket_answers().await;
}

#[tokio::test]
async fn iroh_runs_only_for_a_device_or_a_pairing() {
    let server = Setup::new().start();
    server.the_socket_answers().await;
    assert_eq!(server.status().await, (proto::IrohState::Idle, 0, 0));
    assert_eq!(server.starts.load(Ordering::SeqCst), 0);
    assert!(!server.setup.file().exists());

    let (_, stream) = server.pair().await;
    assert_eq!(server.status().await, (proto::IrohState::On, 0, 0));
    let endpoint = server.running().await;
    drop(stream);
    bounded("the end of iroh", endpoint.closed()).await;
    assert_eq!(server.status().await, (proto::IrohState::Idle, 0, 0));
    assert_eq!(server.starts.load(Ordering::SeqCst), 1);
    server.the_socket_answers().await;

    let setup = Setup::new();
    setup.paired("laptop", Scope::Play);
    let server = setup.start();
    server.running().await;
    server.the_socket_answers().await;
}

#[tokio::test]
async fn two_devices_have_two_scopes() {
    let setup = Setup::new();
    let reader = setup.paired("reader", Scope::Read);
    let player = setup.paired("player", Scope::Play);
    let server = setup.start();
    let (reader, player) = tokio::join!(server.connect(&reader), server.connect(&player));
    for device in [&reader, &player] {
        let view = device.client(proto::ViewServiceClient::new);
        let worlds = view.list_worlds(proto::ListWorldsRequest::default());
        bounded("ListWorlds of a device", worlds).await.unwrap();
    }
    let send = |device: &Paired| {
        let play = device.client(proto::PlayServiceClient::new);
        async move { play.send(a_send()).await.unwrap_err() }
    };
    let refused = bounded("the refusal", send(&reader)).await;
    assert_eq!(refused.code, ErrorCode::PermissionDenied);
    assert_eq!(
        refused.message.as_deref(),
        Some("this needs the scope play, and this client has the scope read")
    );
    // The server has no world, so the call of the player gets past the check of its scope.
    let unknown = bounded("the answer", send(&player)).await;
    assert_eq!(unknown.code, ErrorCode::NotFound);
    server.the_socket_answers().await;
}

/// An add of `world` on a new game of `extends`, with the login `Aria` if it has a `password`.
fn add(world: &str, extends: &str, password: Option<LoginPassword>) -> proto::AddWorldRequest {
    let login = password.map(|password| proto::NewLogin {
        name: "Aria".to_owned(),
        password: Some(password),
        ..Default::default()
    });
    proto::AddWorldRequest {
        world: world.to_owned(),
        host: Some("mush.example.org".to_owned()),
        port: Some(4201),
        extends: Some(extends.to_owned()),
        login: login.into(),
        ..Default::default()
    }
}

#[tokio::test]
async fn a_secret_reference_comes_only_from_the_host() {
    let setup = Setup::new();
    let laptop = setup.paired("laptop", Scope::Owner);
    let server = setup.start();
    let device = server.connect(&laptop).await;
    let view = device.client(proto::WorldServiceClient::new);
    let reference = |text: &str| Some(LoginPassword::Secret(text.to_owned()));
    let files = server.setup.dir.path().join("config/characters");
    for secret in ["env:HOME", "keychain:a/b", "op://a/b/c", "no reference"] {
        let call = view.add_world(add("alpha/aria", "tinymux", reference(secret)));
        let error = bounded("the refusal", call).await.unwrap_err();
        assert_eq!(error.code, ErrorCode::PermissionDenied, "{secret}");
        let text = error.message.unwrap();
        assert!(text.contains("only on the host"), "{text}");
        assert!(!text.contains(secret), "{text}");
        assert!(!files.exists());
    }
    let typed = Some(LoginPassword::Given("s3cret-pw".to_owned()));
    let call = view.add_world(add("alpha/aria", "tinymux", typed));
    bounded("the add with a password", call).await.unwrap();
    let stored = server.setup.keychain.get("mu", "alpha/aria").unwrap();
    assert_eq!(stored.expose(), "s3cret-pw");
    let host = server.host(proto::WorldServiceClient::new);
    let call = host.add_world(add("alpha/bryn", "tinymux", reference("env:HOME")));
    bounded("the add on the host", call).await.unwrap();
    assert!(files.join("alpha/bryn.toml").exists());
}

#[tokio::test]
async fn a_new_game_of_a_device_inherits_no_secret() {
    let setup = Setup::new();
    let laptop = setup.paired("laptop", Scope::Owner);
    let server = setup.start();
    let config = server.setup.dir.path().join("config");
    std::fs::create_dir(config.join("types")).unwrap();
    let login = "extends = \"tinymux\"\n[login]\nname = \"Aria\"\nsecret = \"env:HOME\"\n";
    std::fs::write(config.join("types/shared.toml"), login).unwrap();
    let device = server.connect(&laptop).await;
    let view = device.client(proto::WorldServiceClient::new);
    let left = config.join("characters/beta");
    std::fs::create_dir_all(&left).unwrap();
    let login = "[login]\nname = \"Bryn\"\nsecret = \"env:HOME\"\n";
    std::fs::write(left.join("bryn.toml"), login).unwrap();
    let typed = || Some(LoginPassword::Given("s3cret-pw".to_owned()));
    // A typed password does not help: a later world of the game could have no login of its own.
    let adds = [
        add("alpha/aria", "shared", None),
        add("alpha/aria", "shared", typed()),
        // The game has no file, but the character file of another world.
        add("beta/aria", "tinymux", None),
    ];
    for add in adds {
        let call = view.add_world(add);
        let error = bounded("the refusal", call).await.unwrap_err();
        assert_eq!(error.code, ErrorCode::PermissionDenied);
        let text = error.message.unwrap();
        assert!(text.contains("only on the host"), "{text}");
        assert!(!text.contains("env:HOME"), "{text}");
        assert!(!config.join("games").exists());
    }
    assert_eq!(server.setup.keychain.names("mu").unwrap(), [""; 0]);
    let call = view.add_world(add("gamma/aria", "tinymux", None));
    let added = bounded("the add of a game of the device", call).await;
    let world_id = added.unwrap().into_owned().world.world_id.clone();
    let rename = |new: &str| proto::RenameWorldRequest {
        world_id: world_id.clone(),
        new_world: new.to_owned(),
        ..Default::default()
    };
    let call = view.rename_world(rename("beta/aria"));
    let error = bounded("the refused rename", call).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::PermissionDenied);
    assert!(!config.join("games/beta.toml").exists());
    let call = view.rename_world(rename("delta/aria"));
    bounded("the rename to a free game", call).await.unwrap();
    let host = server.host(proto::WorldServiceClient::new);
    let call = host.add_world(add("alpha/aria", "shared", None));
    bounded("the add on the host", call).await.unwrap();
    // The game file of the host names the address now.
    let call = view.add_world(add("alpha/bryn", "shared", None));
    bounded("the add to a game of the host", call)
        .await
        .unwrap();
}

#[tokio::test]
async fn a_silent_connection_delays_nobody() {
    let setup = Setup::new();
    let laptop = setup.paired("laptop", Scope::Play);
    let server = setup.start();
    let reach = server.reach().await;
    let silent = endpoint::dial(&reach).await.unwrap();
    let connection = silent.connect(reach.address(), ALPN);
    let connection = bounded("the silent connection", connection).await.unwrap();
    let (mut send, _receive) = connection.open_bi().await.unwrap();
    // The server sees a stream only after its first byte. This one starts a TLS record.
    send.write_all(&[22]).await.unwrap();

    let device = server.connect(&laptop).await;
    let view = device.client(proto::ViewServiceClient::new);
    let worlds = view.list_worlds(proto::ListWorldsRequest::default());
    bounded("ListWorlds of the device", worlds).await.unwrap();
    assert_eq!(connection.close_reason(), None);
    server.the_socket_answers().await;
}

#[tokio::test]
async fn a_failed_bind_is_tried_again() {
    let log = Log::default();
    let _guard = log.capture();
    let setup = Setup::new();
    let laptop = setup.paired("laptop", Scope::Play);
    let (tries, second) = (AtomicUsize::new(0), Arc::new(Notify::new()));
    let open = Arc::clone(&second);
    let server = setup.start_with(move || {
        let is_first = tries.fetch_add(1, Ordering::SeqCst) == 0;
        let open = Arc::clone(&open);
        Box::pin(async move {
            if is_first {
                return Err(StartError);
            }
            open.notified().await;
            Ok(())
        })
    });
    let failed = async {
        while server.status().await.0 != proto::IrohState::Failed {
            tokio::task::yield_now().await;
        }
    };
    bounded("the failed start", failed).await;
    server.the_socket_answers().await;
    assert_eq!(log.count("iroh does not start"), 1);
    second.notify_one();
    server.connect(&laptop).await;
    assert_eq!(server.starts.load(Ordering::SeqCst), 2);
    assert_eq!(log.count("iroh does not start"), 1);
    server.the_socket_answers().await;
}

#[tokio::test]
async fn a_lost_relay_does_not_stop_the_server() {
    let log = Log::default();
    let _guard = log.capture();
    let mut setup = Setup::new();
    setup.paired("laptop", Scope::Play);
    let (states, receiver) = mpsc::unbounded_channel();
    setup.relay_states = Some(receiver);
    let server = setup.start();
    let relay: RelayUrl = "https://relay.example.org".parse().unwrap();
    for (warnings, changes) in [(1, 1), (2, 3)] {
        states.send(Some(relay.clone())).unwrap();
        for _ in 0..changes {
            states.send(None).unwrap();
        }
        log.wait_for(warnings, relay.as_str()).await;
        server.the_socket_answers().await;
    }
    assert_eq!(log.count(relay.as_str()), 2);
}

const NO_FILE: &str = "the server cannot use the file of its devices";

#[tokio::test]
async fn a_bad_row_at_the_start_is_looked_at_again() {
    let log = Log::default();
    let _guard = log.capture();
    let setup = Setup::new();
    let laptop = setup.paired("laptop", Scope::Play);
    setup.set_scope("x");
    let server = setup.start();
    log.wait(NO_FILE).await;
    assert_eq!(server.status().await, (proto::IrohState::Failed, 0, 0));
    assert_eq!(server.starts.load(Ordering::SeqCst), 0);
    assert_eq!(log.count("journal.db.devices"), 1);
    server.the_socket_answers().await;

    server.setup.set_scope("play");
    server.connect(&laptop).await;
    assert_eq!(log.count(NO_FILE), 1);
    assert_eq!(server.status().await, (proto::IrohState::On, 1, 1));
}

#[tokio::test]
async fn a_file_that_fails_keeps_the_connections() {
    let log = Log::default();
    let _guard = log.capture();
    let setup = Setup::new();
    let laptop = setup.paired("laptop", Scope::Play);
    let server = setup.start();
    let device = server.connect(&laptop).await;
    server.setup.set_scope("x");
    let host = server.host(proto::DeviceServiceClient::new);
    let list = host.list_devices(proto::ListDevicesRequest::default());
    let error = bounded("the list", list).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::FailedPrecondition);
    log.wait(NO_FILE).await;

    let view = device.client(proto::ViewServiceClient::new);
    let worlds = view.list_worlds(proto::ListWorldsRequest::default());
    bounded("ListWorlds of the device", worlds).await.unwrap();
    assert_eq!(device.connection.close_reason(), None);
}

#[tokio::test]
async fn a_stop_ends_the_wait_for_a_relay() {
    let mut setup = Setup::new();
    // Nothing listens at the discard port of this machine.
    setup.relays = Relays::Named(vec!["https://127.0.0.1:9".parse().unwrap()]);
    let mut server = setup.start();
    let client = server.host(proto::PairingServiceClient::new);
    let request = proto::OpenPairingRequest {
        scope: proto::DeviceScope::Play.into(),
        server_name: Some("desk".to_owned()),
        ..Default::default()
    };
    let stop = server.stop.take().unwrap();
    let stopping = async {
        server.running().await;
        stop.send(()).unwrap();
    };
    let call = bounded("the refusal", client.open_pairing(request));
    let (answer, ()) = tokio::join!(call, stopping);
    let error = match answer {
        Ok(mut stream) => stream.message().await.map(drop).unwrap_err(),
        Err(error) => error,
    };
    assert_eq!(error.code, ErrorCode::Unavailable);
    assert_eq!(error.message.as_deref(), Some("the server stops"));
}

#[tokio::test]
async fn the_hello_holds_the_relays_of_the_server() {
    let mut setup = Setup::new();
    let relays = ["https://127.0.0.1:1/", "https://127.0.0.1:2/"];
    let relays = relays.map(|relay| relay.parse().unwrap()).to_vec();
    setup.relays = Relays::Named(relays.clone());
    let laptop = setup.paired("laptop", Scope::Play);
    let server = setup.start();
    let device = server.connect(&laptop).await;
    assert_eq!(device.hello.reach.relays, relays);
    assert_eq!(device.hello.reach.endpoint, server.running().await.id());
    server.the_socket_answers().await;
}

/// Sends the start of an HTTP/2 connection, and gives the bytes of the answer.
async fn http2_answer(stream: &mut IrohStream) -> Vec<u8> {
    let start = b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n\0\0\0\x04\0\0\0\0\0";
    let _ = stream.write_all(start).await;
    let _ = stream.flush().await;
    let mut answer = Vec::new();
    let _ = bounded("the end of the stream", stream.read_to_end(&mut answer)).await;
    answer
}

#[tokio::test]
async fn a_call_over_a_pairing_connection() {
    let server = Setup::new().start();
    let (_, _pairing) = server.pair().await;
    let key = PrivateKey::generate().unwrap();
    let dialed = server.dial(&key, Protocol::Pairing).await;
    let mut stream = dialed.stream.unwrap();
    assert_eq!(http2_answer(&mut stream).await, b"");
    server.the_socket_answers().await;
}

#[tokio::test]
async fn an_accepted_server_name_is_in_each_later_link() {
    let server = Setup::new().start();
    let (link, pairing) = server.pair_as(Some("brave-otter")).await;
    assert_eq!(link.name.as_str(), "brave-otter");
    let endpoint = server.running().await;
    drop(pairing);
    bounded("the end of iroh", endpoint.closed()).await;
    let (link, _pairing) = server.pair_as(None).await;
    assert_eq!(link.name.as_str(), "brave-otter");
}

#[tokio::test]
async fn a_pairing_that_does_not_open_leaves_the_name_of_the_host() {
    let server = Setup::new().start_with(|| Box::pin(async { Err(StartError) }));
    use_layout(&server).await;
    let client = server.host(proto::PairingServiceClient::new);
    let request = proto::OpenPairingRequest {
        scope: proto::DeviceScope::Play.into(),
        server_name: Some("brave-otter".to_owned()),
        ..Default::default()
    };
    let mut stream = bounded("the pairing", client.open_pairing(request))
        .await
        .unwrap();
    bounded("the failure", stream.message()).await.unwrap_err();
    assert_eq!(server.names().await, devices_of(&[("desk", true)]));
}

#[tokio::test]
async fn a_host_name_that_is_no_device_name_needs_a_name() {
    let setup = Setup {
        host_name: "my desk!",
        ..Setup::new()
    };
    let server = setup.start();
    let client = server.host(proto::PairingServiceClient::new);
    let request = proto::OpenPairingRequest {
        scope: proto::DeviceScope::Play.into(),
        ..Default::default()
    };
    let mut stream = bounded("the pairing", client.open_pairing(request))
        .await
        .unwrap();
    let error = bounded("the refusal", stream.message()).await.err();
    assert_eq!(
        error.map(|error| error.code),
        Some(ErrorCode::InvalidArgument)
    );
    let (_link, pairing) = server.pair_as(Some("brave-otter")).await;
    drop(pairing);
}

/// Pairs the device with `key` as `name` up to the end of `pairing`, and gives its connection.
async fn pair_as(
    server: &Server,
    link: Link,
    pairing: &mut PairingStream,
    key: &PrivateKey,
    name: &str,
) -> Dialed {
    let mut stream = server.dial(key, Protocol::Pairing).await;
    let device = stream.stream.as_mut().unwrap();
    let join = FromDevice::Join {
        token: link.token,
        name: name.to_owned(),
    };
    message::write(device, &join).await.unwrap();
    let Ok(FromServer::Commit { hash }) = bounded("the hash", message::read(device)).await else {
        panic!("the server did not take the name");
    };
    let code = agree_as_device(device, hash).await.unwrap();
    let Message::Question(question) = pairing.next().await else {
        panic!("the server asked no question");
    };
    assert_eq!(question.code, code.to_string());
    let answer = proto::AnswerPairingRequest {
        id: question.id.clone(),
        accept: true,
        ..Default::default()
    };
    let host = server.host(proto::PairingServiceClient::new);
    host.answer_pairing(answer).await.unwrap();
    let last = bounded("the yes", message::read::<FromServer, _>(device)).await;
    assert_eq!(last.unwrap(), FromServer::Paired);
    let Message::End(end) = pairing.next().await else {
        panic!("the pairing did not end");
    };
    assert_eq!(end.outcome.as_known(), Some(proto::PairingOutcome::Paired));
    stream
}

#[tokio::test]
async fn a_call_after_the_yes() {
    let server = Setup::new().start();
    let (link, mut pairing) = server.pair().await;
    let key = PrivateKey::generate().unwrap();
    let mut stream = pair_as(&server, link, &mut pairing, &key, "laptop").await;
    let device = stream.stream.as_mut().unwrap();

    assert_eq!(http2_answer(device).await, b"");
    server.connect(&key).await;
    server.the_socket_answers().await;
}

#[tokio::test]
async fn no_open_pairing_refuses_the_handshake() {
    let log = Log::default();
    let _guard = log.capture();
    let setup = Setup::new();
    let laptop = setup.paired("laptop", Scope::Play);
    let server = setup.start();
    let dialed = server.dial(&laptop, Protocol::Pairing).await;
    assert!(dialed.stream.is_err());
    log.wait("its TLS does not fit").await;
    server.the_socket_answers().await;
}

#[tokio::test]
async fn a_stop_ends_the_stream_of_a_device() {
    let setup = Setup::new();
    let laptop = setup.paired("laptop", Scope::Play);
    let mut server = setup.start();
    let device = server.connect(&laptop).await;
    let _stream = device.events().await;
    server.stop.take().unwrap().send(()).unwrap();
    bounded("the end of the server", &mut server.task)
        .await
        .unwrap();
    assert_eq!(closed(&device.connection).await, Some(Close::Done));
}

#[tokio::test]
async fn the_metrics_of_the_devices() {
    let log = Log::default();
    let _here = log.capture();
    let setup = Setup::new();
    let laptop = setup.paired("laptop", Scope::Play);
    let server = setup.start();
    let device = server.connect(&laptop).await;
    let stranger = PrivateKey::generate().unwrap();
    let dialed = server.dial(&stranger, Protocol::Api).await;
    assert_eq!(closed(&dialed.connection).await, Some(Close::NotAccepted));
    server.the_socket_answers().await;

    assert_eq!(log.last("mu.devices.connected="), "1");
    for outcome in ["accepted", "refused"] {
        let count =
            format!("mu.handshake.outcome=\"{outcome}\" monotonic_counter.mu.device.handshakes=1");
        assert_eq!(log.count(&count), 1, "{outcome}");
    }

    device.connection.close(0_u8.into(), b"");
    let gone = async {
        while server.status().await.2 > 0 {
            tokio::task::yield_now().await;
        }
    };
    bounded("the end of the device", gone).await;
    assert_eq!(log.last("mu.devices.connected="), "0");
}

#[tokio::test]
async fn the_metric_of_a_refused_pairing() {
    let log = Log::default();
    let _here = log.capture();
    let server = Setup::new().start();
    let (link, mut messages) = server.pair().await;
    let key = PrivateKey::generate().unwrap();
    let dialed = server.dial(&key, Protocol::Pairing).await;
    let mut stream = dialed.stream.unwrap();
    let join = FromDevice::Join {
        token: link.token.clone(),
        name: "laptop".to_owned(),
    };
    message::write(&mut stream, &join).await.unwrap();
    let FromServer::Commit { hash } = message::read(&mut stream).await.unwrap() else {
        panic!("the server did not take the name");
    };
    agree_as_device(&mut stream, hash).await.unwrap();
    let Message::Question(question) = messages.next().await else {
        panic!("the server asked no question");
    };
    let answer = proto::AnswerPairingRequest {
        id: question.id,
        accept: false,
        ..Default::default()
    };
    let host = server.host(proto::PairingServiceClient::new);
    host.answer_pairing(answer).await.unwrap();
    assert!(matches!(messages.next().await, Message::End(_)));
    let count = "mu.pairing.outcome=\"refused\" monotonic_counter.mu.pairings=1";
    assert_eq!(log.count(count), 1);
    assert_eq!(log.count("monotonic_counter.mu.pairings"), 1);
}

/// Adds the world `alpha/aria` to the configuration of `setup`.
fn with_world(setup: &Setup) {
    let config = setup.dir.path().join("config");
    std::fs::create_dir_all(config.join("games")).unwrap();
    std::fs::create_dir_all(config.join("characters/alpha")).unwrap();
    let game = "extends = \"tinymux\"\nhost = \"127.0.0.1\"\nport = 9\n";
    std::fs::write(config.join("games/alpha.toml"), game).unwrap();
    let world = config.join("characters/alpha/aria.toml");
    std::fs::write(world, "autoconnect = false\n").unwrap();
}

/// An id that no surface of a test has.
const NO_SURFACE: &str = "01JG3ZK0A1B2C3D4E5F6G7H8JZ";

/// A report with the position 10 of the stream `main` of `alpha/aria`.
fn a_report(server: &Server) -> proto::ReportPresenceRequest {
    let journal = &server.setup.journal;
    let aria = journal.world_id(&"alpha/aria".parse().unwrap()).unwrap();
    let aria = aria.to_string();
    proto::ReportPresenceRequest {
        journal_id: journal.journal_id().to_string(),
        positions: vec![position_by_id(&aria, "main", 10)],
        current: Some(Current::CurrentWorldId(aria)),
        ..Default::default()
    }
}

impl Server {
    /// Reads the presence over the Unix socket.
    async fn watch(&self) -> Reader {
        Reader::open(&self.host(proto::ViewServiceClient::new)).await
    }

    /// Runs the surface `name` of the host, and reports.
    async fn report_as(&self, name: &str, report: proto::ReportPresenceRequest) -> Reporter {
        let surface = OpenSurface::open(&self.host(proto::SurfaceServiceClient::new), name).await;
        Reporter::open(self.host(proto::PlayServiceClient::new), surface, report)
    }

    /// Reports as a client on the host.
    async fn report(&self) -> Reporter {
        self.report_as("default", a_report(self)).await
    }
}

impl Paired {
    /// Reports over iroh.
    async fn report(&self, server: &Server) -> Reporter {
        let surfaces = self.client(proto::SurfaceServiceClient::new);
        let surface = OpenSurface::open(&surfaces, "default").await;
        let play = self.client(proto::PlayServiceClient::new);
        Reporter::open(play, surface, a_report(server))
    }
}

/// A server with the world `alpha/aria`, 50 events and the paired device `laptop`.
fn with_laptop(scope: Scope) -> (Server, PrivateKey) {
    let setup = Setup::new();
    with_world(&setup);
    let laptop = setup.paired("laptop", scope);
    let server = setup.start();
    for _ in 0..50 {
        server.record("a line");
    }
    (server, laptop)
}

#[tokio::test]
async fn the_host_and_a_paired_device_have_two_records() {
    let (server, laptop) = with_laptop(Scope::Play);
    let device = server.connect(&laptop).await;
    let _paired = device.report(&server).await;
    let _host = server.report().await;
    let mut reader = server.watch().await;
    let both = |message: &_| {
        ["desk", "laptop"]
            .iter()
            .all(|name| holds(message, name, true))
    };
    reader.until(both).await;
    let records = server.watch().await.next().await.records;
    let shown: Vec<_> = records
        .iter()
        .map(|record| (record.name.as_str(), record.paired, record.attached))
        .collect();
    assert_eq!(shown, [("desk", false, true), ("laptop", true, true)]);
    let ids: Vec<_> = server
        .list()
        .await
        .into_iter()
        .map(|each| each.id)
        .collect();
    assert_eq!(ids, [records[0].id.as_str(), &records[1].id]);
}

#[tokio::test]
async fn a_new_name_of_the_same_key() {
    let (server, laptop) = with_laptop(Scope::Play);
    let device = server.connect(&laptop).await;
    let client = device.report(&server).await;
    let mut reader = server.watch().await;
    reader.until(|message| holds(message, "laptop", true)).await;
    client.leave().await.unwrap();
    let before = server.watch().await.next().await.records;
    let (link, mut pairing) = server.pair().await;
    pair_as(&server, link, &mut pairing, &laptop, "tablet").await;
    let records = server.watch().await.next().await.records;
    let shown: Vec<_> = records
        .iter()
        .map(|record| (record.name.as_str(), record.current_world.as_deref()))
        .collect();
    assert_eq!(shown, [("tablet", Some("alpha/aria"))]);
    assert_eq!(records[0].id, before[0].id);
}

#[tokio::test]
async fn a_new_name_reaches_an_open_reader() {
    let (server, laptop) = with_laptop(Scope::Play);
    let device = server.connect(&laptop).await;
    let client = device.report(&server).await;
    let mut reader = server.watch().await;
    reader.until(|message| holds(message, "laptop", true)).await;
    client.leave().await.unwrap();
    reader
        .until(|message| holds(message, "laptop", false))
        .await;
    let (link, mut pairing) = server.pair().await;
    pair_as(&server, link, &mut pairing, &laptop, "tablet").await;
    reader
        .until(|message| holds(message, "tablet", false))
        .await;
}

#[tokio::test]
async fn a_device_with_the_scope_read_reports_nothing() {
    let (server, laptop) = with_laptop(Scope::Read);
    let _desk = server.report().await;
    let mut host = server.watch().await;
    host.until(|message| holds(message, "desk", true)).await;
    let device = server.connect(&laptop).await;
    let mut reader = Reader::open(&device.client(proto::ViewServiceClient::new)).await;
    let first = reader.next().await;
    assert!(holds(&first, "desk", true));
    assert_eq!(named(&first), [position("alpha/aria", "main", 10)]);
    let play = device.client(proto::PlayServiceClient::new);
    let report = Reporter::for_surface(play, NO_SURFACE, a_report(&server));
    let refused = bounded("the refusal", report.call).await;
    let (code, _) = refused.unwrap().unwrap_err();
    assert_eq!(code, ErrorCode::PermissionDenied);
    let message = server.watch().await.next().await;
    assert_eq!(named(&message), [position("alpha/aria", "main", 10)]);
    assert_eq!(message.records.len(), 1);
}

/// The first message for a new client that asks for the surface `name` of the host.
async fn host_opens(server: &Server, name: &str) -> SurfaceMessage {
    let surfaces = server.host(proto::SurfaceServiceClient::new);
    let (_, first) = first_of(&surfaces, &a_surface(name)).await.unwrap();
    first.expect("a first message")
}

/// The surfaces of the host in `message`, each with whether a client runs it.
fn surfaces_of_desk(message: &proto::WatchPresenceResponse) -> Vec<(&str, bool)> {
    let desk = message.records.iter().find(|record| record.name == "desk");
    let surfaces = desk.map_or(&[][..], |desk| &desk.surfaces).iter();
    surfaces
        .map(|surface| (surface.name.as_str(), surface.attached))
        .collect()
}

#[tokio::test]
async fn a_new_surface_and_a_surface_in_use() {
    let server = Setup::new().start();
    let surfaces = server.host(proto::SurfaceServiceClient::new);
    let first = OpenSurface::open(&surfaces, "chat").await;
    assert_eq!(first.opened.id.len(), 26);
    assert_eq!(
        (
            first.opened.name.as_str(),
            first.opened.created,
            first.opened.last_world_id.as_str()
        ),
        ("chat", true, "")
    );
    assert_eq!(server.names().await, devices_of(&[("desk", true)]));
    let SurfaceMessage::InUse(in_use) = host_opens(&server, "chat").await else {
        panic!("two clients run one surface");
    };
    assert_eq!(in_use.name, "chat");
}

/// Copies the bytes of one connection at `at` to the socket `to`. A drop of the task breaks the
/// connection with no end of a stream.
fn relay(at: &std::path::Path, to: PathBuf) -> JoinHandle<()> {
    let listener = tokio::net::UnixListener::bind(at).unwrap();
    tokio::spawn(async move {
        let (mut near, _) = listener.accept().await.unwrap();
        let mut far = tokio::net::UnixStream::connect(to).await.unwrap();
        let _ = tokio::io::copy_bidirectional(&mut near, &mut far).await;
    })
}

#[tokio::test]
async fn a_broken_connection_frees_its_surface() {
    let server = Setup::new().start();
    let path = server.setup.dir.path().join("relay.sock");
    let relay = relay(&path, server.socket.clone());
    let authority = axum::http::Uri::from_static("http://localhost");
    let connection = Http2Connection::lazy_unix(&path, authority.clone()).shared(16);
    let surfaces = proto::SurfaceServiceClient::new(connection, ClientConfig::new(authority));
    let first = OpenSurface::open(&surfaces, "chat").await;
    let mut reader = server.watch().await;
    let runs = |is_attached| {
        move |message: &proto::WatchPresenceResponse| {
            surfaces_of_desk(message) == [("chat", is_attached)]
        }
    };
    reader.until(runs(true)).await;
    relay.abort();
    reader.until(runs(false)).await;
    let SurfaceMessage::Opened(next) = host_opens(&server, "chat").await else {
        panic!("the surface is not free");
    };
    assert_eq!((next.id, next.created), (first.opened.id.clone(), false));
}

#[tokio::test]
async fn an_open_with_a_bad_client_id() {
    let server = Setup::new().start();
    let surfaces = server.host(proto::SurfaceServiceClient::new);
    let good = a_surface("chat");
    let bad = [
        proto::OpenSurfaceRequest {
            client_id: String::new(),
            ..good.clone()
        },
        proto::OpenSurfaceRequest {
            client_id: "a client".to_owned(),
            ..good
        },
    ];
    for request in bad {
        let refused = first_of(&surfaces, &request).await.err();
        let code = refused.map(|(code, _)| code);
        assert_eq!(code, Some(ErrorCode::InvalidArgument), "{request:?}");
    }
    assert_eq!(server.names().await, devices_of(&[]));
}

#[tokio::test]
async fn an_open_with_a_bad_name_or_id_makes_no_surface() {
    let server = Setup::new().start();
    let surfaces = server.host(proto::SurfaceServiceClient::new);
    let good = a_surface("chat");
    let bad = [
        proto::OpenSurfaceRequest {
            id: "an id".to_owned(),
            ..good.clone()
        },
        proto::OpenSurfaceRequest {
            name: "My Chat".to_owned(),
            ..good.clone()
        },
        proto::OpenSurfaceRequest {
            name: "My Chat".to_owned(),
            id: mu_core::Ulid::generate().to_string(),
            ..good
        },
    ];
    for request in bad {
        let refused = first_of(&surfaces, &request).await.err();
        let code = refused.map(|(code, _)| code);
        assert_eq!(code, Some(ErrorCode::InvalidArgument), "{request:?}");
    }
    assert_eq!(server.names().await, devices_of(&[]));
}

#[tokio::test]
async fn an_open_with_a_known_id_needs_no_name() {
    let server = Setup::new().start();
    let surfaces = server.host(proto::SurfaceServiceClient::new);
    let chat = OpenSurface::open(&surfaces, "chat").await.opened.id;
    let other = mu_core::Ulid::generate().to_string();
    let open = async |id: &str| {
        let request = proto::OpenSurfaceRequest {
            id: id.to_owned(),
            ..a_surface("")
        };
        first_of(&surfaces, &request).await.map(|(_, first)| first)
    };
    let Ok(Some(SurfaceMessage::Opened(opened))) = open(&chat).await else {
        panic!("the surface of the id is not open");
    };
    assert_eq!((opened.id, opened.name.as_str()), (chat, "chat"));
    // No surface has the id, so the name counts.
    let refused = open(&other).await.err().map(|(code, _)| code);
    assert_eq!(refused, Some(ErrorCode::InvalidArgument));
}

#[tokio::test]
async fn a_new_name_reaches_the_client_of_the_surface() {
    let server = Setup::new().start();
    let surfaces = server.host(proto::SurfaceServiceClient::new);
    let mut chat = OpenSurface::open(&surfaces, "chat").await;
    let _main = OpenSurface::open(&surfaces, "main").await;
    let list = surfaces.list_surfaces(proto::ListSurfacesRequest::default());
    let list = bounded("the list", list).await.unwrap().into_owned();
    assert_eq!(list.device, "desk");
    let listed = &list.surfaces[0];
    assert_eq!(
        (&listed.name, &listed.id),
        (&"chat".to_owned(), &chat.opened.id)
    );
    let rename = |name: &str| {
        let request = proto::RenameSurfaceRequest {
            device_id: listed.device_id.clone(),
            id: listed.id.clone(),
            new_name: name.to_owned(),
            ..Default::default()
        };
        let surfaces = surfaces.clone();
        async move {
            let answer = bounded("the rename", surfaces.rename_surface(request)).await;
            answer.map(drop).map_err(|error| error.code)
        }
    };
    assert_eq!(rename("My Chat").await, Err(ErrorCode::InvalidArgument));
    assert_eq!(rename("main").await, Err(ErrorCode::AlreadyExists));
    assert_eq!(rename("side").await, Ok(()));
    // The refused names came first, and the client gets only the good one.
    let Some(SurfaceMessage::Renamed(renamed)) = chat.next().await else {
        panic!("the client gets no new name");
    };
    assert_eq!(renamed.name, "side");
}

#[tokio::test]
async fn a_report_with_a_surface_of_another_device() {
    let (server, laptop) = with_laptop(Scope::Play);
    let surfaces = server.host(proto::SurfaceServiceClient::new);
    let chat = OpenSurface::open(&surfaces, "chat").await;
    let device = server.connect(&laptop).await;
    let play = device.client(proto::PlayServiceClient::new);
    let report = Reporter::for_surface(play, &chat.opened.id, a_report(&server));
    let refused = bounded("the refusal", report.call).await;
    let (code, text) = refused.unwrap().unwrap_err();
    assert_eq!(code, ErrorCode::NotFound);
    assert!(text.contains(&chat.opened.id), "{text}");
    let message = server.watch().await.next().await;
    assert_eq!(named(&message), []);
    assert!(!holds(&message, "laptop", true));
    assert_eq!(surfaces_of_desk(&message), [("chat", true)]);
    assert_eq!(message.records[0].surfaces[0].current_world, None);
}

#[tokio::test]
async fn a_layout_call_with_a_surface_of_another_device() {
    let (server, laptop) = with_laptop(Scope::Play);
    let surfaces = server.host(proto::SurfaceServiceClient::new);
    let chat = OpenSurface::open(&surfaces, "chat").await;
    let device = server.connect(&laptop).await;
    let request = proto::UseLayoutRequest {
        name: "default".to_owned(),
        surface_id: chat.opened.id.clone(),
        ..Default::default()
    };
    let layouts = device.client(proto::LayoutServiceClient::new);
    let refused = bounded("the layout", layouts.use_layout(request.clone())).await;
    assert_eq!(refused.map(drop).unwrap_err().code, ErrorCode::NotFound);
    let config = server.setup.dir.path().join("config");
    assert!(!config.join("clients").exists());
    // The device that has the surface can choose its layout.
    let layouts = server.host(proto::LayoutServiceClient::new);
    bounded("the layout", layouts.use_layout(request))
        .await
        .unwrap();
    let list = surfaces.list_surfaces(proto::ListSurfacesRequest::default());
    let list = bounded("the list", list).await.unwrap().into_owned();
    let desk = &list.surfaces[0].device_id;
    let file = config.join(format!("clients/surfaces/{desk}/{}.toml", chat.opened.id));
    let text = std::fs::read_to_string(file).unwrap();
    assert_eq!(text, "layout = \"default\"\n");
}

#[tokio::test]
async fn the_settings_of_a_surface_over_the_api() {
    let server = Setup::new().start();
    let surfaces = server.host(proto::SurfaceServiceClient::new);
    let chat = OpenSurface::open(&surfaces, "chat").await;
    let list = surfaces.list_surfaces(proto::ListSurfacesRequest::default());
    let list = bounded("the list", list).await.unwrap().into_owned();
    let (device_id, id) = (list.surfaces[0].device_id.clone(), chat.opened.id.clone());
    let read = || async {
        let request = proto::GetSurfaceSettingsRequest {
            device_id: device_id.clone(),
            id: id.clone(),
            ..Default::default()
        };
        let read = bounded("the settings", surfaces.get_surface_settings(request)).await;
        read.map(UnaryResponse::into_owned)
            .map_err(|error| error.code)
    };
    assert_eq!(read().await.unwrap().text, None);
    let text = "echo = \"hide\"\n";
    let save = proto::SaveSurfaceSettingsRequest {
        device_id: device_id.clone(),
        id: id.clone(),
        text: text.to_owned(),
        ..Default::default()
    };
    bounded("the save", surfaces.save_surface_settings(save))
        .await
        .unwrap();
    assert_eq!(read().await.unwrap().text.as_deref(), Some(text));
    let view = server.host(proto::ViewServiceClient::new);
    let config = proto::GetClientConfigRequest {
        kind: "tui".to_owned(),
        os: "linux".to_owned(),
        surface_id: id.clone(),
        ..Default::default()
    };
    let shown = bounded("the configuration", view.get_client_config(config.clone())).await;
    let shown = shown.unwrap().into_owned();
    assert_eq!(
        (shown.surface_name.as_str(), shown.echo.as_str()),
        ("chat", "hide")
    );
    let with_both = proto::GetClientConfigRequest {
        device: "desk".to_owned(),
        ..config.clone()
    };
    let refused = bounded("the refusal", view.get_client_config(with_both)).await;
    let code = refused.map(drop).unwrap_err().code;
    assert_eq!(code, ErrorCode::InvalidArgument);

    let remove = || {
        let request = proto::RemoveSurfaceRequest {
            device_id: device_id.clone(),
            id: id.clone(),
            ..Default::default()
        };
        async {
            let answer = bounded("the remove", surfaces.remove_surface(request)).await;
            answer
                .map(drop)
                .map_err(|error| (error.code, error.message.unwrap_or_default()))
        }
    };
    let in_use = "the surface chat is in use, so it stays".to_owned();
    assert_eq!(remove().await, Err((ErrorCode::FailedPrecondition, in_use)));
    let mut reader = server.watch().await;
    drop(chat);
    reader
        .until(|message| surfaces_of_desk(message) == [("chat", false)])
        .await;
    assert_eq!(remove().await, Ok(()));
    assert_eq!(read().await.unwrap_err(), ErrorCode::NotFound);
    let clients = server.setup.dir.path().join("config/clients/surfaces");
    assert_eq!(std::fs::read_dir(clients).unwrap().count(), 0);
    // A surface that is gone has the settings of its device.
    let shown = bounded("the configuration", view.get_client_config(config)).await;
    let shown = shown.unwrap().into_owned();
    assert_eq!(
        (shown.surface_name.as_str(), shown.echo.as_str()),
        ("", "dim")
    );
}

#[tokio::test]
async fn a_save_with_a_surface_and_no_device() {
    let server = Setup::new().start();
    let surfaces = server.host(proto::SurfaceServiceClient::new);
    let chat = OpenSurface::open(&surfaces, "chat").await;
    let layouts = server.host(proto::LayoutServiceClient::new);
    let request = proto::SaveLayoutRequest {
        name: "mine".to_owned(),
        surface_id: chat.opened.id.clone(),
        ..Default::default()
    };
    let refused = bounded("the refusal", layouts.save_layout(request)).await;
    let error = refused.map(drop).unwrap_err();
    assert_eq!(error.code, ErrorCode::InvalidArgument);
    let text = error.message.unwrap_or_default();
    assert!(text.contains("surface_id"), "{text}");
}

/// Stores the device `laptop` with `key` and its old id again, so a record that a revoke left has a
/// name.
fn pair_again(server: &Server, key: &PrivateKey, id: &str) {
    let device = NewDevice {
        name: DeviceName::new("laptop").unwrap(),
        key: key.public().clone(),
        scope: Scope::Play,
        paired_ms: 2,
    };
    let path = server.setup.file();
    let file = DeviceFile::open(&path).unwrap().unwrap();
    file.put(&device).unwrap();
    let conn = rusqlite::Connection::open(path).unwrap();
    conn.execute("UPDATE devices SET id = ?1", [id]).unwrap();
}

/// Revokes the device `laptop` of `server`.
async fn revoke_laptop(server: &Server) {
    let list = server.list().await;
    let laptop = list.iter().find(|device| device.name == "laptop").unwrap();
    let request = proto::RevokeDeviceRequest {
        id: laptop.id.clone(),
        ..Default::default()
    };
    let host = server.host(proto::DeviceServiceClient::new);
    bounded("the revoke", host.revoke_device(request))
        .await
        .unwrap();
}

#[tokio::test]
async fn a_revoke_removes_the_record() {
    let (server, laptop) = with_laptop(Scope::Play);
    let device = server.connect(&laptop).await;
    let client = device.report(&server).await;
    let mut reader = server.watch().await;
    reader.until(|message| holds(message, "laptop", true)).await;
    let id = server.list().await[0].id.clone();
    // The reports go on until the connection ends.
    let report = a_report(&server);
    let first = proto::ReportPresenceRequest {
        positions: Vec::new(),
        ..report.clone()
    };
    let play = device.client(proto::PlayServiceClient::new);
    let surface = client.surface_id.clone();
    let report = proto::ReportPresenceRequest {
        surface_id: surface.clone(),
        ..report
    };
    let reports = tokio::spawn(async move {
        while client.reports.send(report.clone()).is_ok() {
            drop(Reporter::for_surface(play.clone(), &surface, first.clone()));
            tokio::task::yield_now().await;
        }
    });
    revoke_laptop(&server).await;
    assert_eq!(closed(&device.connection).await, Some(Close::NotAccepted));
    bounded("the end of the reports", reports).await.unwrap();

    pair_again(&server, &laptop, &id);
    let message = server.watch().await.next().await;
    assert_eq!(message.records, []);
    assert_eq!(named(&message), [position("alpha/aria", "main", 10)]);
}

/// The names of `list` as [`Server::names`] gives them.
fn devices_of(list: &[(&str, bool)]) -> Vec<(String, bool)> {
    let list = list.iter();
    list.map(|(name, is_host)| ((*name).to_owned(), *is_host))
        .collect()
}

#[tokio::test]
async fn the_first_client_makes_the_device_file() {
    let setup = Setup::new();
    with_world(&setup);
    let server = setup.start();
    server.the_socket_answers().await;
    assert!(!server.setup.file().exists());
    let _client = server.report().await;
    let mut reader = server.watch().await;
    reader.until(|message| holds(message, "desk", true)).await;
    let mode = std::fs::metadata(server.setup.file())
        .unwrap()
        .permissions();
    assert_eq!(mode.mode() & 0o777, 0o600);
    // The host alone needs no iroh.
    assert_eq!(server.starts.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn two_clients_on_the_host_are_one_device() {
    let setup = Setup::new();
    with_world(&setup);
    let server = setup.start();
    for _ in 0..50 {
        server.record("a line");
    }
    let mut reader = server.watch().await;
    let first = server.report().await;
    reader.until(|message| holds(message, "desk", true)).await;
    // The position 20 shows that the server has the report of the second client.
    let mut report = a_report(&server);
    report.positions[0].seq = 20;
    let _second = server.report_as("chat", report).await;
    let read = [position("alpha/aria", "main", 20)];
    reader.until(|message| named(message) == read).await;
    first.leave().await.unwrap();
    assert_eq!(server.names().await, devices_of(&[("desk", true)]));
    assert!(server.list().await[0].attached);
}

/// Chooses the layout `default` on the host, which becomes a device.
async fn use_layout(server: &Server) {
    let layouts = server.host(proto::LayoutServiceClient::new);
    let request = proto::UseLayoutRequest {
        name: "default".to_owned(),
        ..Default::default()
    };
    bounded("the layout", layouts.use_layout(request))
        .await
        .unwrap();
}

#[tokio::test]
async fn a_layout_makes_the_host_a_device() {
    let server = Setup::new().start();
    use_layout(&server).await;
    assert_eq!(server.names().await, devices_of(&[("desk", true)]));
    let text = std::fs::read_to_string(server.settings("desk").await).unwrap();
    assert_eq!(text, "layout = \"default\"\n");
}

#[tokio::test]
async fn another_verb_makes_no_device() {
    let setup = Setup::new();
    setup.paired("laptop", Scope::Play);
    let server = setup.start();
    server.the_socket_answers().await;
    assert_eq!(server.names().await, devices_of(&[("laptop", false)]));
}

#[tokio::test]
async fn the_first_name_of_the_host() {
    let mut setup = Setup::new();
    setup.host_name = "Desk";
    with_world(&setup);
    let server = setup.start();
    let _client = server.report().await;
    let mut reader = server.watch().await;
    reader.until(|message| holds(message, "desk", true)).await;
    assert_eq!(server.names().await, devices_of(&[("desk", true)]));
}

#[tokio::test]
async fn the_host_gets_the_next_free_name() {
    let setup = Setup::new();
    with_world(&setup);
    setup.paired("desk", Scope::Play);
    let server = setup.start();
    let _client = server.report().await;
    let mut reader = server.watch().await;
    reader.until(|message| holds(message, "desk-2", true)).await;
    let expected = devices_of(&[("desk", false), ("desk-2", true)]);
    assert_eq!(server.names().await, expected);
}

#[tokio::test]
async fn a_pairing_after_a_revoke_gives_a_new_id() {
    let setup = Setup::new();
    let laptop = setup.paired("laptop", Scope::Play);
    let server = setup.start();
    let before = server.list().await[0].id.clone();
    revoke_laptop(&server).await;
    let (link, mut pairing) = server.pair().await;
    pair_as(&server, link, &mut pairing, &laptop, "laptop").await;
    let list = server.list().await;
    let laptop = list.iter().find(|device| device.name == "laptop").unwrap();
    assert_ne!(laptop.id, before);
}

#[tokio::test]
async fn one_field_over_the_api() {
    let setup = Setup::new();
    setup.paired("laptop", Scope::Play);
    let server = setup.start();
    let devices = server.host(proto::DeviceServiceClient::new);
    let surfaces = server.host(proto::SurfaceServiceClient::new);
    let chat = OpenSurface::open(&surfaces, "chat").await;
    let list = surfaces.list_surfaces(proto::ListSurfacesRequest::default());
    let list = bounded("the list", list).await.unwrap().into_owned();
    let (desk, chat) = (list.surfaces[0].device_id.clone(), chat.opened.id.clone());
    let of_device = |id: &str, path: &str, value: Option<&str>| {
        let call = devices.set_device_field(proto::SetDeviceFieldRequest {
            id: id.to_owned(),
            path: path.to_owned(),
            value: value.map(ToOwned::to_owned),
            ..Default::default()
        });
        async {
            bounded("the field", call)
                .await
                .map(UnaryResponse::into_owned)
        }
    };
    let of_surface = |id: &str, path: &str, value: Option<&str>| {
        let call = surfaces.set_surface_field(proto::SetSurfaceFieldRequest {
            device_id: desk.clone(),
            id: id.to_owned(),
            path: path.to_owned(),
            value: value.map(ToOwned::to_owned),
            ..Default::default()
        });
        async {
            bounded("the field", call)
                .await
                .map(UnaryResponse::into_owned)
        }
    };
    assert!(
        of_surface(&chat, "echo", Some("show"))
            .await
            .unwrap()
            .changed
    );
    let saved = of_device(&desk, "echo", Some("hide")).await.unwrap();
    assert!(saved.changed && saved.kept_by == ["chat"], "{saved:?}");
    assert!(
        !of_device(&desk, "echo", Some("hide"))
            .await
            .unwrap()
            .changed
    );
    assert!(of_surface(&chat, "echo", None).await.unwrap().changed);

    for (path, value) in [("color", "red"), ("echo", "loud")] {
        let refusals = [
            of_device(&desk, path, Some(value)).await.map(drop),
            of_surface(&chat, path, Some(value)).await.map(drop),
        ];
        for refusal in refusals {
            let error = refusal.unwrap_err();
            assert_eq!(error.code, ErrorCode::InvalidArgument);
            let message = error.message.unwrap_or_default();
            assert!(message.contains(path), "{message}");
        }
    }
    let unknown = "01JG3ZK0A1B2C3D4E5F6G7H8JZ";
    let refusals = [
        of_device(unknown, "echo", None).await.map(drop),
        of_surface(unknown, "echo", None).await.map(drop),
    ];
    for refusal in refusals {
        assert_eq!(refusal.unwrap_err().code, ErrorCode::NotFound);
    }
}

#[tokio::test]
async fn a_call_with_no_id_of_a_device() {
    let server = Setup::new().start();
    let host = server.host(proto::DeviceServiceClient::new);
    let refusals = [
        host.rename_device(proto::RenameDeviceRequest::default())
            .await
            .map(drop),
        host.get_device_settings(proto::GetDeviceSettingsRequest::default())
            .await
            .map(drop),
        host.save_device_settings(proto::SaveDeviceSettingsRequest::default())
            .await
            .map(drop),
        host.set_device_field(proto::SetDeviceFieldRequest::default())
            .await
            .map(drop),
        host.revoke_device(proto::RevokeDeviceRequest::default())
            .await
            .map(drop),
    ];
    for refusal in refusals {
        let error = refusal.unwrap_err();
        assert_eq!(error.code, ErrorCode::InvalidArgument);
        let message = error.message.unwrap_or_default();
        assert!(
            message.contains("id: required") && message.contains("different builds"),
            "{message}"
        );
    }
}

#[tokio::test]
async fn the_host_opens_a_pairing() {
    let server = Setup::new().start();
    let (link, _pairing) = server.pair().await;
    assert_eq!(link.name.as_str(), "desk");
}

/// The configuration that `view` gives for the device `name`, or for its own with an empty name.
async fn config_of(
    view: &proto::ViewServiceClient<SharedHttp2Connection>,
    name: &str,
) -> Result<proto::GetClientConfigResponse, connectrpc::ConnectError> {
    let request = proto::GetClientConfigRequest {
        kind: "tui".to_owned(),
        os: "linux".to_owned(),
        device: name.to_owned(),
        ..Default::default()
    };
    let answer = bounded("the configuration", view.get_client_config(request)).await;
    answer.map(connectrpc::client::UnaryResponse::into_owned)
}

#[tokio::test]
async fn each_client_gets_the_settings_of_its_device() {
    let (server, laptop) = with_laptop(Scope::Play);
    let settings = server.settings("laptop").await;
    std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
    std::fs::write(settings, "echo = \"hide\"\n").unwrap();
    let play = server.host(proto::PlayServiceClient::new);
    let reload = play.reload_config(proto::ReloadConfigRequest::default());
    bounded("the reload", reload).await.unwrap();
    let device = server.connect(&laptop).await;
    let (host, laptop) = (
        server.host(proto::ViewServiceClient::new),
        device.client(proto::ViewServiceClient::new),
    );
    let shown = |config: proto::GetClientConfigResponse| (config.device_name, config.echo);
    let expected = |name: &str, echo: &str| (name.to_owned(), echo.to_owned());
    let own = config_of(&laptop, "").await.unwrap();
    assert_eq!(shown(own), expected("laptop", "hide"));
    let own = config_of(&host, "").await.unwrap();
    assert_eq!(shown(own), expected("desk", "dim"));
    let other = config_of(&host, "laptop").await.unwrap();
    assert_eq!(shown(other), expected("desk", "hide"));

    let unknown = config_of(&host, "attic").await.unwrap();
    assert_eq!(unknown.echo, "dim");
    assert_eq!(unknown.notices.len(), 1);
    assert!(unknown.notices[0].text.contains("attic"));
    let bad = config_of(&host, "My Laptop").await.unwrap_err();
    assert_eq!(bad.code, ErrorCode::InvalidArgument);
    assert!(bad.message.unwrap().contains("My Laptop"));
}
