//! `RemoteTransport` against a server of the test, over real iroh endpoints on this machine and
//! with no relay.

use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt as _;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use futures::future::BoxFuture;
use iroh::endpoint::{Connection, RecvStream, SendStream};
use iroh::{Endpoint, SecretKey};
use mu_client::transport::contract::{Guard, Peer, Setup};
use mu_client::{ApiStream, ApiTransport, NotAccepted, OpenError, api_transport_contract};
use mu_config::DeviceName;
use mu_identity::endpoint::{self, Close, Sockets};
use mu_identity::key::PrivateKey;
use mu_identity::message::{self, Hello};
use mu_identity::relays::{Reach, RelayChoice, Relays};
use mu_identity::tls::{self, ServerStream, api_config};
use mu_remote::store::{JoinedServer, PairingFile};
use mu_remote::transport::RemoteTransport;
use tempfile::TempDir;
use tokio::io::{AsyncReadExt as _, Join};
use tokio::sync::mpsc;

/// How long an open waits for a server that runs.
const LONG: Duration = Duration::from_secs(30);

/// How long an open waits for a server that does not run.
const SHORT: Duration = Duration::from_secs(1);

type Stream = ServerStream<Join<RecvStream, SendStream>>;

/// What the server of a test does with a connection.
#[derive(Clone)]
enum Answer {
    /// Accepts the device and says this.
    Hello(Reach),
    /// Refuses the key of the device in the TLS, and closes nothing.
    Alert,
    /// Closes the connection after the TLS.
    Close(Close),
}

/// A server of the test, and the pairing file of a device that joined it.
struct Desk {
    dir: TempDir,
    endpoint: Endpoint,
    joined: JoinedServer,
    /// The count of the connections.
    connections: Arc<AtomicUsize>,
    streams: mpsc::UnboundedReceiver<(Stream, Connection)>,
}

impl Desk {
    /// Starts a server that gives each connection the answer that `answer` makes of its reach.
    async fn start(answer: impl FnOnce(Reach) -> Answer) -> Self {
        let relays = Relays::Named(Vec::new());
        let iroh_key = SecretKey::generate();
        let endpoint = endpoint::serve(&iroh_key, &relays, None, Sockets::Loopback)
            .await
            .unwrap();
        endpoint::reachable(&endpoint, &relays).await;
        let reach = endpoint::reach(&endpoint, &relays);
        let answer = answer(reach.clone());
        let key = PrivateKey::generate().unwrap();
        let joined = JoinedServer {
            name: DeviceName::new("desk").unwrap(),
            key: key.public().hash(),
            reach,
        };
        let connections = Arc::new(AtomicUsize::new(0));
        let (sender, streams) = mpsc::unbounded_channel();
        let (server, count) = (endpoint.clone(), Arc::clone(&connections));
        tokio::spawn(async move {
            while let Some(incoming) = server.accept().await {
                count.fetch_add(1, Ordering::SeqCst);
                let connection = incoming.await.unwrap();
                let opened = serve(&connection, &key, answer.clone()).await;
                if let Ok(Some(stream)) = opened {
                    let _ = sender.send((stream, connection));
                } else {
                    connection.closed().await;
                }
            }
        });
        Self {
            dir: tempfile::tempdir().unwrap(),
            endpoint,
            joined,
            connections,
            streams,
        }
    }

    fn file(&self) -> PairingFile {
        PairingFile::open_or_create(&self.dir.path().join("mu/pairing.db")).unwrap()
    }

    /// The transport of the device that joined the server.
    fn transport(&self, wait: Duration) -> RemoteTransport {
        let file = self.file();
        file.put(&self.joined).unwrap();
        RemoteTransport::new(&file, self.joined.clone(), wait).unwrap()
    }
}

async fn serve(
    connection: &Connection,
    key: &PrivateKey,
    answer: Answer,
) -> io::Result<Option<Stream>> {
    let (send, receive) = connection.accept_bi().await?;
    let knows = !matches!(answer, Answer::Alert);
    let config = Arc::new(api_config(key, move |_| Ok(knows)).unwrap());
    let accepted = tls::accept(tokio::io::join(receive, send), config, || None).await?;
    let mut stream = accepted.stream;
    match answer {
        Answer::Hello(reach) => message::write(&mut stream, &Hello { reach }).await?,
        Answer::Alert => {}
        Answer::Close(reason) => {
            reason.close(connection);
            return Ok(None);
        }
    }
    Ok(Some(stream))
}

impl Peer for Desk {
    fn accept(&mut self) -> BoxFuture<'_, Box<dyn ApiStream>> {
        Box::pin(async {
            let (stream, _) = self.streams.recv().await.unwrap();
            Box::new(stream) as Box<dyn ApiStream>
        })
    }
}

struct Iroh;

impl Setup for Iroh {
    fn start(&self) -> BoxFuture<'static, (Box<dyn ApiTransport>, Box<dyn Peer>)> {
        Box::pin(async {
            let desk = Desk::start(Answer::Hello).await;
            let transport = Box::new(desk.transport(LONG)) as Box<dyn ApiTransport>;
            (transport, Box::new(desk) as Box<dyn Peer>)
        })
    }

    fn unreachable(&self) -> BoxFuture<'static, (Box<dyn ApiTransport>, Guard)> {
        Box::pin(async {
            let desk = Desk::start(Answer::Hello).await;
            desk.endpoint.close().await;
            let transport = Box::new(desk.transport(SHORT)) as Box<dyn ApiTransport>;
            (transport, Box::new(desk) as Guard)
        })
    }
}

api_transport_contract!(Iroh);

const REFUSED: &str =
    "the server desk does not accept this device: run mu pair on its host, and then mu join here";

/// The text of an open that the server refuses.
async fn refused(transport: &RemoteTransport) -> String {
    match transport.open().await {
        Err(OpenError::NotAccepted(NotAccepted(text))) => text,
        Err(error) => panic!("another error: {error}"),
        Ok(_) => panic!("the server accepted the device"),
    }
}

#[tokio::test]
async fn a_refusal_is_a_refused_open() {
    let desk = Desk::start(|_| Answer::Alert).await;
    assert_eq!(refused(&desk.transport(LONG)).await, REFUSED);
}

#[tokio::test]
async fn another_server_key_is_a_refused_open() {
    let mut desk = Desk::start(Answer::Hello).await;
    desk.joined.key = PrivateKey::generate().unwrap().public().hash();
    assert_eq!(
        refused(&desk.transport(LONG)).await,
        "the key of the server is not the key of desk: run mu pair on its host, and then mu join \
         here"
    );
}

#[tokio::test]
async fn a_close_as_not_accepted_is_a_refused_open() {
    let desk = Desk::start(|_| Answer::Close(Close::NotAccepted)).await;
    assert_eq!(refused(&desk.transport(LONG)).await, REFUSED);

    let mut desk = Desk::start(Answer::Hello).await;
    let transport = desk.transport(LONG);
    let mut stream = transport.open().await.unwrap();
    let (_far, connection) = desk.streams.recv().await.unwrap();
    Close::NotAccepted.close(&connection);
    stream.read_u8().await.unwrap_err();
    assert_eq!(refused(&transport).await, REFUSED);
    assert_eq!(desk.connections.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_device_that_paired_again_opens_again() {
    let mut desk = Desk::start(Answer::Hello).await;
    let transport = desk.transport(LONG);
    let mut stream = transport.open().await.unwrap();
    let (_far, connection) = desk.streams.recv().await.unwrap();
    Close::PairedAgain.close(&connection);
    stream.read_u8().await.unwrap_err();
    transport.open().await.unwrap();
}

#[tokio::test]
async fn a_server_that_cannot_read_its_devices_is_tried_again() {
    let desk = Desk::start(|_| Answer::Close(Close::Unsure)).await;
    let transport = desk.transport(LONG);
    for tries in 1..=2 {
        let Err(error) = transport.open().await else {
            panic!("the server accepted the device");
        };
        assert!(!matches!(error, OpenError::NotAccepted(_)), "{error}");
        let text = error.to_string();
        assert!(text.contains("cannot read its devices"), "{text}");
        assert_eq!(desk.connections.load(Ordering::SeqCst), tries);
    }
}

#[tokio::test]
async fn a_pairing_file_that_takes_no_new_address() {
    let mut desk = Desk::start(Answer::Hello).await;
    // The hello does not hold this address, so the device learns a new way. Nothing listens at the
    // discard port of this machine.
    let old = "127.0.0.1:9".parse().unwrap();
    desk.joined.reach.addresses.push(old);
    let transport = desk.transport(LONG);
    let path = desk.dir.path().join("mu/pairing.db");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
    let _stream = transport.open().await.unwrap();
    let error = transport.unstored().unwrap();
    assert!(error.contains("pairing.db"), "{error}");
    assert_eq!(transport.unstored(), None);
}

#[tokio::test]
async fn the_hello_changes_the_pairing_file() {
    let relays = ["https://a.example.org", "https://b.example.org"];
    let relays: Vec<_> = relays.iter().map(|url| url.parse().unwrap()).collect();
    let mut said = None;
    let desk = Desk::start(|reach| {
        let reach = Reach {
            choice: RelayChoice::Named,
            relays,
            ..reach
        };
        said = Some(reach.clone());
        Answer::Hello(reach)
    })
    .await;
    let transport = desk.transport(LONG);
    let _stream = transport.open().await.unwrap();
    let servers = desk.file().servers().unwrap();
    assert_eq!(servers.len(), 1);
    assert_eq!(servers.first().map(|server| &server.reach), said.as_ref());
}
