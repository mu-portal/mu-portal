//! The server host uses the parts that its caller gives: the journal, the handlers, the secret
//! store and one recipe for the start, a reload and an add.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use connectrpc::client::{ClientConfig, Http2Connection, SharedHttp2Connection};
use mu_core::world::DirSnapshot;
use mu_core::{Command, EnvSecretStore, Event, EventKind, Handler, Journal, MemoryJournal, Seq};
use mu_proto as proto;
use mu_proto::__buffa::oneof::get_secret_store_request::Scope as StoreScope;
use mu_proto::__buffa::oneof::new_login::Password as LoginPassword;
use mu_server::listener::lock;
use mu_server::secrets::keychain::{Keychain, MemoryKeychain, NewItem};
use mu_server::secrets::{OnePasswordSettings, SecretRouter, StoreKind};
use mu_server::{Control, HostBuilder, Identity, UnixSocket};
use tempfile::TempDir;
use tokio::io::AsyncReadExt as _;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Semaphore, oneshot};
use tokio::task::JoinHandle;

use support::backup_of;

/// How long a test waits for a step of the server.
const BOUND: Duration = Duration::from_secs(15);

/// A game that the test listens for, on a port of 127.0.0.1.
async fn game() -> (TcpListener, u16) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    (listener, port)
}

/// The next connect of the server to `listener`.
async fn accepted(listener: &TcpListener) -> TcpStream {
    tokio::time::timeout(BOUND, listener.accept())
        .await
        .expect("the server connects to the game")
        .unwrap()
        .0
}

fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A configuration directory with the game `alpha` on `port` and the character file of
/// `alpha/aria` with `character`.
fn config(port: u16, character: &str) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "games/alpha.toml",
        &format!("extends = \"tinymux\"\nhost = \"127.0.0.1\"\nport = {port}\n"),
    );
    write(dir.path(), "characters/alpha/aria.toml", character);
    dir
}

/// A builder over `dir`.
fn builder(dir: &Path) -> HostBuilder {
    HostBuilder::new(Some(dir), DirSnapshot::take(dir).unwrap())
}

/// A host that serves, until the test drops it.
struct Serving {
    _dir: TempDir,
    socket: PathBuf,
    stop: Option<oneshot::Sender<()>>,
    task: Option<JoinHandle<mu_server::Ending>>,
}

impl Serving {
    /// Opens the host of `builder` and serves it on a socket in a private directory.
    fn start(builder: HostBuilder) -> Self {
        let host = builder.open().unwrap();
        let dir = tempfile::Builder::new()
            .permissions(std::os::unix::fs::PermissionsExt::from_mode(0o700))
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

    /// A client of one service of the host, which `client` makes.
    fn client<C>(&self, client: impl FnOnce(SharedHttp2Connection, ClientConfig) -> C) -> C {
        let authority = axum::http::Uri::from_static("http://localhost");
        let connection = Http2Connection::lazy_unix(&self.socket, authority.clone()).shared(16);
        client(connection, ClientConfig::new(authority))
    }

    /// The field `id` of the world `world` in `ListWorlds`.
    async fn id_of(&self, world: &str) -> String {
        support::id_of(&self.client(proto::ViewServiceClient::new), world).await
    }
}

impl Drop for Serving {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(task) = self.task.take() {
            task.abort();
        }
    }
}

/// A handler that keeps the sequence number of each `Connected` event that it gets, and writes
/// its name to a shared log for each one.
struct Counter {
    seen: Mutex<Vec<Seq>>,
    name: &'static str,
    log: Arc<Mutex<Vec<&'static str>>>,
}

impl Counter {
    fn new(name: &'static str, log: &Arc<Mutex<Vec<&'static str>>>) -> Self {
        Self {
            seen: Mutex::new(Vec::new()),
            name,
            log: Arc::clone(log),
        }
    }

    fn seen(&self) -> Vec<Seq> {
        self.seen.lock().unwrap().clone()
    }
}

impl Handler for Counter {
    fn on_event(&self, event: &Event) -> Vec<Command> {
        if event.kind == EventKind::Connected {
            self.seen.lock().unwrap().push(event.seq);
            self.log.lock().unwrap().push(self.name);
        }
        Vec::new()
    }
}

/// Waits until `done` is true.
async fn eventually(what: &str, mut done: impl FnMut() -> bool) {
    tokio::time::timeout(BOUND, async {
        while !done() {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("{what}"));
}

/// The sequence numbers of the `Connected` events in `journal`.
fn connects_in(journal: &MemoryJournal) -> Vec<Seq> {
    journal
        .read(Seq(0), 64)
        .unwrap()
        .events
        .into_iter()
        .filter(|event| event.kind == EventKind::Connected)
        .map(|event| event.seq)
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn the_host_records_in_the_given_journal() {
    let (listener, port) = game().await;
    let dir = config(port, "autoconnect = true\n");
    let journal = Arc::new(MemoryJournal::new(64).unwrap());
    let _serving = Serving::start(builder(dir.path()).journal(journal.clone()));
    let _game = accepted(&listener).await;
    eventually("the given journal holds the connect", || {
        connects_in(&journal).len() == 1
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn the_host_runs_each_given_handler() {
    let (listener, port) = game().await;
    let dir = config(port, "autoconnect = true\n");
    let journal = Arc::new(MemoryJournal::new(64).unwrap());
    let log = Arc::new(Mutex::new(Vec::new()));
    let first = Arc::new(Counter::new("first", &log));
    let second = Arc::new(Counter::new("second", &log));
    let _serving = Serving::start(
        builder(dir.path())
            .journal(journal.clone())
            .handler(first.clone())
            .handler(second.clone()),
    );
    let _game = accepted(&listener).await;
    eventually("each handler counts the connect", || {
        !first.seen().is_empty() && !second.seen().is_empty()
    })
    .await;
    let connects = connects_in(&journal);
    let order = log.lock().unwrap().clone();
    assert_eq!(
        (first.seen(), second.seen(), order),
        (connects.clone(), connects, vec!["first", "second"])
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn the_host_reads_the_given_secret_store() {
    let (listener, port) = game().await;
    let dir = config(
        port,
        "autoconnect = true\n[login]\nname = \"Aria\"\nsecret = \"env:MU_HOST_TEST_PW\"\n",
    );
    let secrets = EnvSecretStore::with_lookup(|name: &str| {
        (name == "MU_HOST_TEST_PW").then(|| "given-store-pw".into())
    });
    let router = mu_server::secrets::SecretRouter::env_only().with_env(secrets);
    let _serving = Serving::start(builder(dir.path()).secrets(Arc::new(router)));
    let mut game = accepted(&listener).await;
    // The login comes after a quiet second, so the game reads until it sees the password.
    let mut read = Vec::new();
    tokio::time::timeout(BOUND, async {
        let mut chunk = [0_u8; 256];
        while !String::from_utf8_lossy(&read).contains("given-store-pw") {
            let count = game.read(&mut chunk).await.unwrap();
            assert_ne!(count, 0, "the server closed before the login");
            read.extend_from_slice(&chunk[..count]);
        }
    })
    .await
    .expect("the login line holds the password of the given store");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_recipe_of_the_start_is_the_recipe_of_a_reload() {
    let (listener, port) = game().await;
    let dir = config(port, "");
    let serving = Serving::start(builder(dir.path()));
    write(
        dir.path(),
        "characters/alpha/bryn.toml",
        "autoconnect = true\n",
    );
    serving
        .client(proto::PlayServiceClient::new)
        .reload_config(proto::ReloadConfigRequest::default())
        .await
        .unwrap();
    let _game = accepted(&listener).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn the_recipe_of_the_start_is_the_recipe_of_an_add() {
    let (listener, port) = game().await;
    let dir = config(port, "");
    let serving = Serving::start(builder(dir.path()));
    serving
        .client(proto::WorldServiceClient::new)
        .add_world(proto::AddWorldRequest {
            world: "alpha/bryn".to_owned(),
            ..Default::default()
        })
        .await
        .unwrap();
    let world_id = serving.id_of("alpha/bryn").await;
    serving
        .client(proto::PlayServiceClient::new)
        .connect(proto::ConnectRequest {
            world_id,
            ..Default::default()
        })
        .await
        .unwrap();
    let _game = accepted(&listener).await;
}

#[test]
fn a_fake_name_that_is_configured_stops_the_open() {
    let dir = config(1, "");
    let error = builder(dir.path())
        .fake_names(["alpha/aria".parse().unwrap()])
        .open()
        .err()
        .expect("the clash stops the open");
    assert_eq!(
        error.to_string(),
        "alpha/aria: the name is both a fake world and a configured world"
    );
}

#[test]
fn a_fake_world_needs_its_declared_name() {
    let dir = config(1, "");
    let mut host = builder(dir.path())
        .fake_names(["beta/bryn".parse().unwrap()])
        .open()
        .unwrap();
    let fake = |name: &str| {
        mu_core::ResolvedWorld::with_default_login(name.parse().unwrap(), "env:PW".parse().unwrap())
    };
    let transport = || -> Arc<dyn mu_core::Transport> {
        Arc::new(mu_core::TcpTransport::new("127.0.0.1".to_owned(), 1))
    };
    let results = [
        host.add_world(fake("beta/cato"), None, transport()),
        host.add_world(fake("beta/bryn"), None, transport()),
        host.add_world(fake("beta/bryn"), None, transport()),
    ]
    .map(|result| result.err().map(|error| error.to_string()));
    assert_eq!(
        results,
        [
            Some("beta/cato: the fake world was not given to the builder as the name of a fake world".to_owned()),
            None,
            Some("beta/bryn: the host already has a fake world with this name".to_owned()),
        ]
    );
}

/// The `Hello` of a raw stream from `from_seq`, and, for a `from_seq` past the end, the error
/// that ends the stream.
async fn hello_from(
    serving: &Serving,
    from_seq: u64,
) -> (proto::Hello, Option<connectrpc::ConnectError>) {
    let mut stream = serving
        .client(proto::ViewServiceClient::new)
        .subscribe(proto::SubscribeRequest {
            from_seq,
            ..Default::default()
        })
        .await
        .unwrap();
    let first = stream.message().await.unwrap().unwrap().to_owned_message();
    let Some(proto::__buffa::oneof::subscribe_response::Message::Hello(hello)) = first.message
    else {
        panic!("not a Hello: {first:?}");
    };
    let next = if hello.last_seq < from_seq.saturating_sub(1) {
        stream.message().await.err()
    } else {
        None
    };
    (*hello, next)
}

#[tokio::test(flavor = "multi_thread")]
async fn hello_carries_the_journal_id() {
    let (_listener, port) = game().await;
    let dir = config(port, "");
    let journal = Arc::new(MemoryJournal::new(64).unwrap());
    let id = journal.journal_id().to_string();
    let serving = Serving::start(builder(dir.path()).journal(journal.clone()));
    let (from_one, error) = hello_from(&serving, 1).await;
    assert_eq!(
        (from_one.journal_id.as_str(), error.is_none()),
        (id.as_str(), true)
    );
    let (past_end, error) = hello_from(&serving, 5).await;
    assert_eq!(past_end.journal_id, id);
    assert_eq!(
        error.expect("the stream fails past the end").code,
        connectrpc::ErrorCode::OutOfRange
    );
}

/// A host over `dir` with the Keychain `keychain` in memory as the store of the passwords.
fn with_keychain(dir: &Path, keychain: &Arc<MemoryKeychain>) -> Serving {
    let router = SecretRouter::new(
        Some(Arc::clone(keychain) as Arc<dyn Keychain>),
        OnePasswordSettings::default(),
    )
    .unwrap()
    .with_store(Some(StoreKind::Keychain));
    Serving::start(builder(dir).secrets(Arc::new(router)))
}

/// An add of `alpha/bryn` on a new game `beta` of `extends`, with the login `Bryn` and the
/// password `password`.
fn add_bryn(extends: Option<&str>, password: &str) -> proto::AddWorldRequest {
    proto::AddWorldRequest {
        world: "beta/bryn".to_owned(),
        host: Some("mux.example.org".to_owned()),
        port: Some(4201),
        tls: Some(true),
        extends: extends.map(str::to_owned),
        login: Some(proto::NewLogin {
            name: "Bryn".to_owned(),
            password: Some(LoginPassword::Given(password.to_owned())),
            ..Default::default()
        })
        .into(),
        ..Default::default()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn an_add_stores_its_password_and_a_remove_deletes_it() {
    let dir = config(1, "");
    let keychain = Arc::new(MemoryKeychain::new());
    let serving = with_keychain(dir.path(), &keychain);
    serving
        .client(proto::WorldServiceClient::new)
        .add_world(add_bryn(Some("tinymux"), "s3cret-pw"))
        .await
        .unwrap();
    let character = fs::read_to_string(dir.path().join("characters/beta/bryn.toml")).unwrap();
    assert!(
        character.contains("secret = \"keychain:mu/beta/bryn\""),
        "{character}"
    );
    assert_eq!(
        keychain.get("mu", "beta/bryn").unwrap().expose(),
        "s3cret-pw"
    );
    let bryn = serving.id_of("beta/bryn").await;
    let store = serving
        .client(proto::SecretServiceClient::new)
        .get_secret_store(proto::GetSecretStoreRequest {
            scope: Some(StoreScope::WorldId(bryn.clone())),
            ..Default::default()
        })
        .await
        .unwrap()
        .into_owned();
    assert_eq!(store.store.as_deref(), Some("keychain"));
    serving
        .client(proto::SecretServiceClient::new)
        .set_world_password(proto::SetWorldPasswordRequest {
            world_id: bryn.clone(),
            password: "new-pw".to_owned(),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(keychain.get("mu", "beta/bryn").unwrap().expose(), "new-pw");
    serving
        .client(proto::WorldServiceClient::new)
        .remove_world(proto::RemoveWorldRequest {
            world_id: bryn,
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(keychain.names("mu").unwrap(), Vec::<String>::new());
}

#[tokio::test(flavor = "multi_thread")]
async fn keep_an_item_of_the_user() {
    let dir = config(
        1,
        "[login]\nname = \"Aria\"\nsecret = \"keychain:games/aria\"\n",
    );
    let keychain = Arc::new(MemoryKeychain::new());
    let item = NewItem {
        password: "s3cret-pw",
        label: "games aria",
        comment: "",
    };
    keychain.set("games", "aria", &item).unwrap();
    let serving = with_keychain(dir.path(), &keychain);
    let world_id = serving.id_of("alpha/aria").await;
    serving
        .client(proto::WorldServiceClient::new)
        .remove_world(proto::RemoveWorldRequest {
            world_id,
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(keychain.get("games", "aria").unwrap().expose(), "s3cret-pw");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_refused_add_stores_nothing() {
    let dir = config(1, "");
    let keychain = Arc::new(MemoryKeychain::new());
    let serving = with_keychain(dir.path(), &keychain);
    let error = serving
        .client(proto::WorldServiceClient::new)
        .add_world(add_bryn(None, "s3cret-pw"))
        .await
        .unwrap_err();
    assert_eq!(error.code, connectrpc::ErrorCode::InvalidArgument);
    assert_eq!(keychain.names("mu").unwrap(), Vec::<String>::new());
    assert!(!dir.path().join("characters/beta/bryn.toml").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_server_secret_name_with_a_slash_is_refused() {
    let dir = config(1, "");
    let keychain = Arc::new(MemoryKeychain::new());
    let serving = with_keychain(dir.path(), &keychain);
    let error = serving
        .client(proto::SecretServiceClient::new)
        .set_server_secret(proto::SetServerSecretRequest {
            name: "a/b".to_owned(),
            value: "t0ken".to_owned(),
            ..Default::default()
        })
        .await
        .unwrap_err();
    assert_eq!(error.code, connectrpc::ErrorCode::InvalidArgument);
    assert_eq!(keychain.names("mu-server").unwrap(), Vec::<String>::new());
    assert_eq!(keychain.names("mu").unwrap(), Vec::<String>::new());
}

#[tokio::test(flavor = "multi_thread")]
async fn an_empty_server_secret_through_the_api() {
    let dir = config(1, "");
    let keychain = Arc::new(MemoryKeychain::new());
    let serving = with_keychain(dir.path(), &keychain);
    let error = serving
        .client(proto::SecretServiceClient::new)
        .set_server_secret(proto::SetServerSecretRequest {
            name: "tok".to_owned(),
            ..Default::default()
        })
        .await
        .unwrap_err();
    let message = error.message.unwrap_or_default();
    assert!(message.contains("the password is empty"), "{message}");
    assert_eq!(keychain.names("mu-server").unwrap(), Vec::<String>::new());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_server_with_no_store_names_the_reason() {
    let dir = config(1, "");
    let serving = Serving::start(builder(dir.path()));
    let store = serving
        .client(proto::SecretServiceClient::new)
        .get_secret_store(proto::GetSecretStoreRequest {
            scope: Some(proto::GeneralStore::default().into()),
            ..Default::default()
        })
        .await
        .unwrap()
        .into_owned();
    assert_eq!(store.store, None);
    let reason = store.reason.unwrap_or_default();
    assert!(reason.contains("[secrets].store"), "{reason}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_check_of_a_secret_holds_no_value() {
    let dir = config(1, "");
    let secrets =
        EnvSecretStore::with_lookup(|name: &str| (name == "ARIA_PW").then(|| "s3cret-pw".into()));
    let router = SecretRouter::env_only().with_env(secrets);
    let serving = Serving::start(builder(dir.path()).secrets(Arc::new(router)));
    serving
        .client(proto::SecretServiceClient::new)
        .check_secret(proto::CheckSecretRequest {
            reference: "env:ARIA_PW".to_owned(),
            ..Default::default()
        })
        .await
        .unwrap();
    let missing = serving
        .client(proto::SecretServiceClient::new)
        .check_secret(proto::CheckSecretRequest {
            reference: "env:BEA_PW".to_owned(),
            ..Default::default()
        })
        .await
        .unwrap_err();
    assert_eq!(missing.code, connectrpc::ErrorCode::FailedPrecondition);
    let bad = serving
        .client(proto::SecretServiceClient::new)
        .check_secret(proto::CheckSecretRequest {
            reference: "hunter2".to_owned(),
            ..Default::default()
        })
        .await
        .unwrap_err();
    assert_eq!(bad.code, connectrpc::ErrorCode::InvalidArgument);
    assert!(!bad.message.unwrap_or_default().contains("hunter2"));
}

/// A builder over `dir` with an empty journal file in `journal_dir`, which waits for a restore.
fn waiting(dir: &Path, journal_dir: &Path) -> HostBuilder {
    let journal = mu_core::FileJournal::open(&journal_dir.join("j.db")).unwrap();
    builder(dir)
        .journal(Arc::new(journal))
        .wait_for_restore(true)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_restore_ends_the_streams() {
    let (_listener, port) = game().await;
    let dir = config(port, "");
    let journal_dir = tempfile::tempdir().unwrap();
    let serving = Serving::start(waiting(dir.path(), journal_dir.path()));
    let mut stream = serving
        .client(proto::ViewServiceClient::new)
        .subscribe(proto::SubscribeRequest::default())
        .await
        .unwrap();
    let first = stream.message().await.unwrap().unwrap().to_owned_message();
    assert!(matches!(
        first.message,
        Some(proto::__buffa::oneof::subscribe_response::Message::Hello(_))
    ));
    let (requests, id) = backup_of(3);
    let answer = serving
        .client(proto::ServerServiceClient::new)
        .restore_journal(connectrpc::stream_iter(requests))
        .await
        .unwrap()
        .into_owned();
    assert_eq!(
        (answer.events, answer.journal_id.as_str()),
        (3, id.as_str())
    );
    tokio::time::timeout(BOUND, async {
        while let Ok(Some(_)) = stream.message().await {}
    })
    .await
    .expect("the stream ends");
    let (hello, _) = hello_from(&serving, 1).await;
    assert_eq!((hello.journal_id, hello.last_seq), (id, 3));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_held_server_skips_an_autoconnect_reload() {
    let (listener, port) = game().await;
    let dir = config(port, "");
    let journal_dir = tempfile::tempdir().unwrap();
    let serving = Serving::start(waiting(dir.path(), journal_dir.path()));
    write(
        dir.path(),
        "characters/alpha/aria.toml",
        "autoconnect = true\n",
    );
    serving
        .client(proto::PlayServiceClient::new)
        .reload_config(proto::ReloadConfigRequest::default())
        .await
        .unwrap();
    let worlds = serving
        .client(proto::ViewServiceClient::new)
        .list_worlds(proto::ListWorldsRequest::default())
        .await
        .unwrap()
        .into_owned();
    let states: Vec<_> = worlds
        .worlds
        .iter()
        .map(|world| (world.name.as_str(), world.state))
        .collect();
    assert_eq!(
        states,
        [(
            "alpha/aria",
            proto::WorldState::WORLD_STATE_DISCONNECTED.into()
        )]
    );
    let world_id = serving.id_of("alpha/aria").await;
    let refused = serving
        .client(proto::PlayServiceClient::new)
        .connect(proto::ConnectRequest {
            world_id,
            ..Default::default()
        })
        .await
        .unwrap_err();
    assert_eq!(refused.code, connectrpc::ErrorCode::FailedPrecondition);
    let (requests, _) = backup_of(0);
    serving
        .client(proto::ServerServiceClient::new)
        .restore_journal(connectrpc::stream_iter(requests))
        .await
        .unwrap();
    let _game = accepted(&listener).await;
}

#[tokio::test]
async fn an_id_that_the_journal_cannot_store_keeps_the_worlds() {
    let log = support::Log::default();
    let _capture = log.capture();
    let (_listener, port) = game().await;
    let dir = config(port, "autoconnect = true\n");
    let game = format!("extends = \"tinymux\"\nhost = \"127.0.0.1\"\nport = {port}\n");
    for (name, world) in [("beta", "beta/bryn"), ("gamma", "gamma/gil")] {
        write(dir.path(), &format!("games/{name}.toml"), &game);
        write(dir.path(), &format!("characters/{world}.toml"), "");
    }
    let journal_dir = tempfile::tempdir().unwrap();
    let file = mu_core::FileJournal::open(&journal_dir.path().join("j.db")).unwrap();
    let journal = support::NoId::over(Arc::new(file), false);
    let host = builder(dir.path())
        .journal(journal.clone())
        .wait_for_restore(true);
    let serving = Serving::start(host);
    let old = serving.id_of("alpha/aria").await;
    journal.fail();
    let (requests, id) = backup_of(3);
    let failed = serving
        .client(proto::ServerServiceClient::new)
        .restore_journal(connectrpc::stream_iter(requests))
        .await
        .unwrap_err();
    assert_eq!(failed.code, connectrpc::ErrorCode::Internal);
    let text = "the restored journal is in place, but it cannot store the id of beta/bryn and \
                gamma/gil: the disk is full. Remove the cause, and then start the server again \
                with mu server restart";
    assert_eq!(failed.message.as_deref(), Some(text));
    // The caller of the restore can be gone, so the log says it too.
    assert_eq!(
        log.count(&format!(
            "no world connects after the restore: internal: {text}"
        )),
        1
    );
    // The presence follows the restored journal.
    let mut presence = serving
        .client(proto::ViewServiceClient::new)
        .watch_presence(proto::WatchPresenceRequest::default())
        .await
        .unwrap();
    let state = presence
        .message()
        .await
        .unwrap()
        .unwrap()
        .to_owned_message();
    assert_eq!(state.journal_id, id);
    // The world of the backup has the id of the backup.
    let world_id = serving.id_of("alpha/aria").await;
    let held = mu_core::Journal::world_id(journal.as_ref(), &"alpha/aria".parse().unwrap());
    assert_eq!(world_id, held.unwrap().to_string());
    assert_ne!(world_id, old);
    let refused = serving
        .client(proto::PlayServiceClient::new)
        .connect(proto::ConnectRequest {
            world_id,
            ..Default::default()
        })
        .await
        .unwrap_err();
    assert_eq!(refused.code, connectrpc::ErrorCode::FailedPrecondition);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_restart_while_the_server_waits_has_no_record() {
    let (_listener, port) = game().await;
    let dir = config(port, "autoconnect = true\n");
    let journal_dir = tempfile::tempdir().unwrap();
    let mut serving = Serving::start(waiting(dir.path(), journal_dir.path()));
    serving
        .client(proto::ServerServiceClient::new)
        .restart_server(proto::RestartServerRequest::default())
        .await
        .unwrap();
    let task = serving.task.take().unwrap();
    let ending = tokio::time::timeout(BOUND, task).await.unwrap().unwrap();
    assert_eq!(ending, mu_server::Ending::Restart(Vec::new()));
}

/// A store whose read ends when the test gives a permit to `go`.
struct SlowStore {
    /// Gets a permit at the start of each read.
    started: Arc<Semaphore>,
    go: Arc<Semaphore>,
}

impl mu_core::SecretStore for SlowStore {
    fn get<'a>(
        &'a self,
        _: &'a mu_core::SecretRef,
    ) -> futures::future::BoxFuture<'a, Result<mu_core::Secret, mu_core::SecretError>> {
        self.started.add_permits(1);
        Box::pin(async {
            self.go.acquire().await.unwrap().forget();
            Ok(mu_core::Secret::new("slow-pw".to_owned()))
        })
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_restart_during_the_password_read_of_the_start_records_the_world_up() {
    let (_listener, port) = game().await;
    let dir = config(
        port,
        "autoconnect = true\n[login]\nname = \"Aria\"\nsecret = \"env:MU_HOST_TEST_PW\"\n",
    );
    let started = Arc::new(Semaphore::new(0));
    let go = Arc::new(Semaphore::new(0));
    let router = mu_server::secrets::SecretRouter::env_only().with_env(SlowStore {
        started: Arc::clone(&started),
        go: Arc::clone(&go),
    });
    let mut serving = Serving::start(builder(dir.path()).secrets(Arc::new(router)));
    let read = tokio::time::timeout(BOUND, started.acquire()).await;
    read.expect("the server reads the password")
        .unwrap()
        .forget();
    serving
        .client(proto::ServerServiceClient::new)
        .restart_server(proto::RestartServerRequest::default())
        .await
        .unwrap();
    // The stop waits for the read.
    go.add_permits(1);
    let task = serving.task.take().unwrap();
    let ending = tokio::time::timeout(BOUND, task).await.unwrap().unwrap();
    assert_eq!(
        ending,
        mu_server::Ending::Restart(vec![("alpha/aria".parse().unwrap(), true)])
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_wait_on_a_memory_journal_fails() {
    let (_listener, port) = game().await;
    let dir = config(port, "");
    let journal = Arc::new(MemoryJournal::new(64).unwrap());
    let host = builder(dir.path())
        .journal(journal)
        .wait_for_restore(true)
        .open()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let identity = Identity {
        version: "test".to_owned(),
        binary_size: 0,
        binary_modified_ns: 0,
    };
    let control = Control::new(identity, Box::new(|| Box::pin(async { Ok(()) })));
    let path = socket_dir.path().join("s.sock");
    let socket = UnixSocket::bind(&path).unwrap();
    let error = host.serve(socket, control, async {}).await.unwrap_err();
    assert!(error.to_string().contains("memory"), "{error}");
    assert!(!path.exists());
    assert!(lock(&path).is_ok());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_journal_that_fails_at_the_start() {
    let (_listener, port) = game().await;
    let dir = config(port, "");
    let host = builder(dir.path())
        .journal(support::NoId::new(true))
        .open()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let identity = Identity {
        version: "test".to_owned(),
        binary_size: 0,
        binary_modified_ns: 0,
    };
    let control = Control::new(identity, Box::new(|| Box::pin(async { Ok(()) })));
    let path = socket_dir.path().join("s.sock");
    let socket = UnixSocket::bind(&path).unwrap();
    let error = host.serve(socket, control, async {}).await.unwrap_err();
    let text = error.to_string();
    assert!(
        text.contains("alpha/aria") && text.contains("the disk is full"),
        "{text}"
    );
    assert!(!path.exists());
    assert!(lock(&path).is_ok());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_rename_during_the_wait_is_failed_precondition() {
    let (_listener, port) = game().await;
    let dir = config(port, "");
    let journal_dir = tempfile::tempdir().unwrap();
    let serving = Serving::start(waiting(dir.path(), journal_dir.path()));
    let request = proto::RenameWorldRequest {
        world_id: serving.id_of("alpha/aria").await,
        new_world: "alpha/bryn".to_owned(),
        ..Default::default()
    };
    let error = serving
        .client(proto::WorldServiceClient::new)
        .rename_world(request)
        .await
        .unwrap_err();
    assert_eq!(error.code, connectrpc::ErrorCode::FailedPrecondition);
    assert!(dir.path().join("characters/alpha/aria.toml").exists());
}
