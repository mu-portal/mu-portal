//! The transport of a joined server: one iroh connection for each stream, with the TLS of `mu`
//! inside it.

use std::collections::BTreeSet;
use std::fmt;
use std::io;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll, ready};
use std::time::Duration;

use futures::future::BoxFuture;
use iroh::endpoint::{Connection, RecvStream, SendStream};
use iroh::{Endpoint, RelayUrl};
use mu_client::{ApiStream, ApiTransport, NotAccepted, OpenError};
use mu_config::DeviceName;
use mu_identity::endpoint::{self, ALPN, Close, Sockets, StartError};
use mu_identity::key::KeyHash;
use mu_identity::message::{self, Hello};
use mu_identity::relays::Reach;
use mu_identity::tls::{self, DeviceStream, Mismatch, Protocol};
use rustls::ClientConfig;
use tokio::io::{AsyncRead, AsyncWrite, Join, ReadBuf};

use crate::store::{JoinedServer, PairingFile};

/// Reaches one joined server. A clone shares the iroh endpoint.
#[derive(Clone)]
pub struct RemoteTransport(Arc<Shared>);

impl fmt::Debug for RemoteTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RemoteTransport")
            .field("name", &self.0.name)
            .finish_non_exhaustive()
    }
}

struct Shared {
    name: DeviceName,
    key: KeyHash,
    config: Arc<ClientConfig>,
    file: PathBuf,
    wait: Duration,
    reach: Mutex<Reach>,
    dialer: tokio::sync::Mutex<Option<Dialer>>,
    /// Whether the server closed a connection because it does not accept the device any more.
    revoked: Arc<AtomicBool>,
    /// Why the pairing file does not hold the newest `reach`.
    unstored: Mutex<Option<String>>,
}

/// A running iroh endpoint, and the relays and the sockets that it uses.
struct Dialer {
    endpoint: Endpoint,
    relays: BTreeSet<RelayUrl>,
    sockets: Sockets,
}

/// Why an open failed.
enum Problem {
    Mismatch(Mismatch),
    /// iroh does not start on this device.
    Start(StartError),
    /// The server cannot read its devices now.
    Unsure,
    Io(io::Error),
}

impl From<io::Error> for Problem {
    fn from(error: io::Error) -> Self {
        Mismatch::of(&error).map_or(Self::Io(error), Self::Mismatch)
    }
}

impl RemoteTransport {
    /// The transport to `server` with the key of `file`. An open fails after `wait` with no
    /// answer. The first open starts iroh.
    ///
    /// # Errors
    ///
    /// A [`rustls::Error`] if the library has no TLS 1.3.
    pub fn new(
        file: &PairingFile,
        server: JoinedServer,
        wait: Duration,
    ) -> Result<Self, rustls::Error> {
        let config = tls::client_config(file.key(), Protocol::Api, server.key)?;
        Ok(Self(Arc::new(Shared {
            name: server.name,
            key: server.key,
            config: Arc::new(config),
            file: file.path().to_owned(),
            wait,
            reach: Mutex::new(server.reach),
            dialer: tokio::sync::Mutex::default(),
            revoked: Arc::default(),
            unstored: Mutex::default(),
        })))
    }

    /// Why the pairing file does not hold the way to the server that this transport learned, or
    /// none. It gives each reason once.
    #[must_use]
    pub fn unstored(&self) -> Option<String> {
        let unstored = &self.0.unstored;
        unstored
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
    }

    /// Ends each connection and stops iroh, so that the server knows at once that the device is
    /// gone. A later open starts iroh again.
    pub async fn close(&self) {
        let dialer = self.0.dialer.lock().await.take();
        if let Some(dialer) = dialer {
            dialer.endpoint.close().await;
        }
    }
}

impl ApiTransport for RemoteTransport {
    fn name(&self) -> &'static str {
        "iroh"
    }

    fn open(&self) -> BoxFuture<'static, Result<Box<dyn ApiStream>, OpenError>> {
        let shared = Arc::clone(&self.0);
        Box::pin(async move {
            let stream = shared.open().await?;
            Ok(Box::new(stream) as Box<dyn ApiStream>)
        })
    }
}

impl Shared {
    async fn open(&self) -> Result<RemoteStream, OpenError> {
        if self.revoked.load(Ordering::SeqCst) {
            return Err(self.not_accepted(Mismatch::OwnKey).into());
        }
        let opened = tokio::time::timeout(self.wait, self.connect()).await;
        let error = match opened {
            Ok(Ok((stream, reach))) => {
                // Outside the wait, because another process can hold the lock of the file.
                self.learn(reach).await;
                return Ok(stream);
            }
            Ok(Err(Problem::Mismatch(mismatch))) => {
                return Err(self.not_accepted(mismatch).into());
            }
            Ok(Err(Problem::Start(error))) => {
                return Err(OpenError::new(
                    "this device cannot use iroh",
                    io::Error::other(error),
                ));
            }
            Ok(Err(Problem::Unsure)) => {
                let context = format!("the server {} cannot read its devices now", self.name);
                let error = io::Error::other("its log gives the reason");
                return Err(OpenError::new(context, error));
            }
            Ok(Err(Problem::Io(error))) => error,
            Err(_) => {
                let text = format!("no answer within {} s", self.wait.as_secs_f64());
                io::Error::new(io::ErrorKind::TimedOut, text)
            }
        };
        let context = format!(
            "the server {} does not run, or it has no paired device",
            self.name
        );
        Err(OpenError::new(context, error))
    }

    /// A stream to the server, and the ways to reach it from its hello.
    async fn connect(&self) -> Result<(RemoteStream, Reach), Problem> {
        let reach = self.reach().clone();
        let endpoint = self.endpoint(&reach).await.map_err(Problem::Start)?;
        // The error of iroh can hold an address, so it stays out of the text.
        let connection = endpoint
            .connect(reach.address(), ALPN)
            .await
            .map_err(|_| io::Error::new(io::ErrorKind::NotConnected, "iroh got no connection"))?;
        let (send, receive) = connection.open_bi().await.map_err(io::Error::from)?;
        let stopped = send.stopped();
        let greeted = async {
            let stream = tokio::io::join(receive, send);
            let mut stream = tls::connect(stream, Arc::clone(&self.config)).await?;
            let hello: Hello = message::read(&mut stream).await?;
            Ok((stream, hello))
        };
        let (stream, hello) =
            greeted
                .await
                .map_err(|error: io::Error| match Close::of(&connection) {
                    Some(Close::NotAccepted) => Problem::Mismatch(Mismatch::OwnKey),
                    Some(Close::Unsure) => Problem::Unsure,
                    _ => error.into(),
                })?;
        let stream = RemoteStream {
            stream,
            received: Box::pin(async move {
                let _ = stopped.await;
            }),
            connection,
            revoked: Arc::clone(&self.revoked),
        };
        Ok((stream, hello.reach))
    }

    /// The endpoint for `reach`. It starts one if none runs with the relays and the sockets of
    /// `reach`.
    async fn endpoint(&self, reach: &Reach) -> Result<Endpoint, StartError> {
        let (relays, sockets) = (reach.tried_relays(), reach.sockets());
        let mut dialer = self.dialer.lock().await;
        if let Some(running) = dialer
            .as_ref()
            .filter(|running| running.relays == relays && running.sockets == sockets)
        {
            return Ok(running.endpoint.clone());
        }
        if let Some(old) = dialer.take() {
            old.endpoint.close().await;
        }
        let endpoint = endpoint::dial(reach).await?;
        *dialer = Some(Dialer {
            endpoint: endpoint.clone(),
            relays,
            sockets,
        });
        Ok(endpoint)
    }

    /// Takes the ways to reach the server from its hello. The endpoint leaves each relay that the
    /// server does not use any more. The next open uses a new relay.
    async fn learn(&self, reach: Reach) {
        if *self.reach() == reach {
            return;
        }
        let relays = reach.tried_relays();
        if let Some(dialer) = self.dialer.lock().await.as_mut() {
            for relay in dialer.relays.difference(&relays) {
                dialer.endpoint.remove_relay(relay).await;
            }
            dialer.relays.retain(|relay| relays.contains(relay));
        }
        *self.reach() = reach.clone();
        let (path, key) = (self.file.clone(), self.key);
        let stored = tokio::task::spawn_blocking(move || {
            PairingFile::open(&path)?.map_or(Ok(()), |file| file.set_reach(&key, &reach))
        });
        let unstored = match stored.await {
            Ok(stored) => stored.err().map(|error| error.to_string()),
            Err(error) => Some(error.to_string()),
        };
        *self.unstored.lock().unwrap_or_else(PoisonError::into_inner) = unstored;
    }

    fn reach(&self) -> MutexGuard<'_, Reach> {
        self.reach.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn not_accepted(&self, mismatch: Mismatch) -> NotAccepted {
        let name = &self.name;
        let problem = match mismatch {
            Mismatch::OwnKey => format!("the server {name} does not accept this device"),
            Mismatch::OtherKey => format!("the key of the server is not the key of {name}"),
        };
        NotAccepted(format!(
            "{problem}: run mu pair on its host, and then mu join here"
        ))
    }
}

/// One stream to the server, with its connection.
struct RemoteStream {
    stream: DeviceStream<Join<RecvStream, SendStream>>,
    /// Ends when the server has each byte of a stream that this side ended.
    received: Pin<Box<dyn Future<Output = ()> + Send>>,
    connection: Connection,
    revoked: Arc<AtomicBool>,
}

impl RemoteStream {
    /// Notes the reason of the server before the client sees the end of the stream.
    fn note<T>(&self, step: Poll<io::Result<T>>) -> Poll<io::Result<T>> {
        if matches!(step, Poll::Ready(Err(_)))
            && Close::of(&self.connection) == Some(Close::NotAccepted)
        {
            self.revoked.store(true, Ordering::SeqCst);
        }
        step
    }
}

impl AsyncRead for RemoteStream {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let step = Pin::new(&mut self.stream).poll_read(cx, buffer);
        self.note(step)
    }
}

impl AsyncWrite for RemoteStream {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        let step = Pin::new(&mut self.stream).poll_write(cx, bytes);
        self.note(step)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let step = Pin::new(&mut self.stream).poll_flush(cx);
        self.note(step)
    }

    /// Ends the stream. The drop of the connection discards bytes on their way, so this waits
    /// until the server has them.
    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let step = Pin::new(&mut self.stream).poll_shutdown(cx);
        ready!(self.note(step))?;
        self.received.as_mut().poll(cx).map(Ok)
    }
}

#[cfg(test)]
mod tests {
    use mu_identity::key::PrivateKey;
    use mu_identity::relays::RelayChoice;

    use super::*;

    #[tokio::test]
    async fn a_relay_that_the_server_left_is_not_used() {
        let dir = tempfile::tempdir().unwrap();
        let file = PairingFile::open_or_create(&dir.path().join("mu/pairing.db")).unwrap();
        // Nothing listens at the discard port of this machine.
        let relay: RelayUrl = "https://127.0.0.1:9".parse().unwrap();
        let old = Reach {
            endpoint: iroh::SecretKey::generate().public(),
            choice: RelayChoice::Named,
            relays: vec![relay.clone()],
            addresses: Vec::new(),
        };
        let server = JoinedServer {
            name: DeviceName::new("desk").unwrap(),
            key: PrivateKey::generate().unwrap().public().hash(),
            reach: old.clone(),
        };
        let transport = RemoteTransport::new(&file, server, Duration::from_secs(5)).unwrap();
        let endpoint = transport.0.endpoint(&old).await.unwrap();
        let new = Reach {
            choice: RelayChoice::Off,
            relays: Vec::new(),
            ..old
        };
        transport.0.learn(new.clone()).await;
        assert!(endpoint.remove_relay(&relay).await.is_none());
        let same = transport.0.endpoint(&new).await.unwrap();
        assert_eq!(same.id(), endpoint.id());
        transport.close().await;
        assert!(endpoint.is_closed());
    }

    #[tokio::test]
    async fn a_server_that_gets_an_address_of_the_network() {
        let dir = tempfile::tempdir().unwrap();
        let file = PairingFile::open_or_create(&dir.path().join("mu/pairing.db")).unwrap();
        let local = Reach {
            endpoint: iroh::SecretKey::generate().public(),
            choice: RelayChoice::Named,
            relays: Vec::new(),
            addresses: vec!["127.0.0.1:9".parse().unwrap()],
        };
        let server = JoinedServer {
            name: DeviceName::new("desk").unwrap(),
            key: PrivateKey::generate().unwrap().public().hash(),
            reach: local.clone(),
        };
        let transport = RemoteTransport::new(&file, server, Duration::from_secs(5)).unwrap();
        let first = transport.0.endpoint(&local).await.unwrap();
        let mut wide = local;
        wide.addresses.push("192.0.2.1:9".parse().unwrap());
        let second = transport.0.endpoint(&wide).await.unwrap();
        assert!(first.is_closed());
        let sockets = second.bound_sockets();
        assert!(
            sockets.iter().any(|socket| socket.ip().is_unspecified()),
            "{sockets:?}"
        );
        transport.close().await;
    }
}
