//! The steps from a new connection to a stream that the API serves. They are the same for each
//! transport with the TLS of `mu`.

use std::future::pending;
use std::io;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;

use axum::extract::connect_info::Connected;
use axum::serve::{IncomingStream, Listener};
use mu_identity::endpoint::Close;
use mu_identity::message::{self, FromDevice, Hello};
use mu_identity::tls::{self, Accepted, Protocol, ServerStream};
use rustls::{CertificateError, ServerConfig};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::sync::{Semaphore, mpsc};
use tokio_util::sync::{CancellationToken, WaitForCancellationFutureOwned};

use super::pairing::Pairings;
use super::registry::{Closer, Registered, Registry};
use crate::access::Caller;

/// The most handshakes at once.
pub(crate) const HANDSHAKES_MAX: usize = 32;

/// How long a handshake can take, up to the first message.
pub(crate) const HANDSHAKE_MAX: Duration = Duration::from_secs(10);

/// The stream of a registered device. It fails after a revoke, and its drop frees the place of
/// the connection.
pub(crate) struct DeviceStream<S> {
    stream: ServerStream<S>,
    stopped: Pin<Box<WaitForCancellationFutureOwned>>,
    _registered: Registered,
}

impl<S> DeviceStream<S> {
    fn new(stream: ServerStream<S>, registered: Registered) -> Self {
        Self {
            stream,
            stopped: Box::pin(registered.stop.clone().cancelled_owned()),
            _registered: registered,
        }
    }

    /// The error of a stream that must end, or none.
    fn check(&mut self, cx: &mut Context<'_>) -> io::Result<()> {
        match self.stopped.as_mut().poll(cx) {
            Poll::Ready(()) => Err(io::ErrorKind::ConnectionAborted.into()),
            Poll::Pending => Ok(()),
        }
    }
}

impl<S: AsyncRead + AsyncWrite + Unpin> AsyncRead for DeviceStream<S> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        self.check(cx)?;
        Pin::new(&mut self.stream).poll_read(cx, buf)
    }
}

impl<S: AsyncRead + AsyncWrite + Unpin> AsyncWrite for DeviceStream<S> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        self.check(cx)?;
        Pin::new(&mut self.stream).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.check(cx)?;
        Pin::new(&mut self.stream).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_shutdown(cx)
    }
}

/// The listener of the API for the devices. [`Door::admit`] fills it.
pub(crate) struct DeviceListener<S> {
    pub(crate) ready: mpsc::Receiver<(DeviceStream<S>, Caller)>,
}

impl<S: AsyncRead + AsyncWrite + Unpin + Send + 'static> Listener for DeviceListener<S> {
    type Io = DeviceStream<S>;
    type Addr = Caller;

    async fn accept(&mut self) -> (Self::Io, Caller) {
        match self.ready.recv().await {
            Some(ready) => ready,
            None => pending().await,
        }
    }

    fn local_addr(&self) -> io::Result<Caller> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

impl<S> Connected<IncomingStream<'_, DeviceListener<S>>> for Caller
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    fn connect_info(stream: IncomingStream<'_, DeviceListener<S>>) -> Self {
        stream.remote_addr().clone()
    }
}

/// How a handshake ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// The server knows the device, or the device brought the token of the pairing.
    Accepted,
    /// The server does not take the device.
    Refused,
    /// The connection failed with no decision of the server.
    Failed,
    /// The handshake took too long.
    Timeout,
}

/// What a connection needs to become a stream of the API or a pairing.
pub(crate) struct Door<S> {
    pub(crate) registry: Arc<Registry>,
    pub(crate) pairings: Arc<Pairings>,
    pub(crate) api: Arc<ServerConfig>,
    pub(crate) pairing: Arc<ServerConfig>,
    pub(crate) handshakes: Arc<Semaphore>,
    /// Ends each open handshake, but no pairing.
    pub(crate) closing: CancellationToken,
    pub(crate) hello: Box<dyn Fn() -> Hello + Send + Sync>,
    pub(crate) ready: mpsc::Sender<(DeviceStream<S>, Caller)>,
}

/// A connection after its handshake.
enum Admitted<S> {
    Api(DeviceStream<S>, Caller),
    Pairing(Accepted<S>, FromDevice),
}

impl<S: AsyncRead + AsyncWrite + Unpin + Send + 'static> Door<S> {
    /// Takes one connection from its first byte to the API or through its pairing. `opening`
    /// gives the one stream of the connection and its closer. A drop of `opening` refuses the
    /// connection.
    pub(crate) async fn admit(
        &self,
        opening: impl Future<Output = io::Result<(S, Closer)>> + Send,
    ) -> Outcome {
        let Ok(permit) = self.handshakes.try_acquire() else {
            return Outcome::Refused;
        };
        let handshake = tokio::time::timeout(HANDSHAKE_MAX, self.handshake(opening));
        let admitted = tokio::select! {
            admitted = handshake => admitted,
            () = self.closing.cancelled() => return Outcome::Failed,
        };
        drop(permit);
        match admitted {
            Err(_) => Outcome::Timeout,
            Ok(Err(outcome)) => outcome,
            Ok(Ok(Admitted::Api(stream, caller))) => {
                // The receiver is gone only at the end of the server.
                let _ = self.ready.send((stream, caller)).await;
                Outcome::Accepted
            }
            Ok(Ok(Admitted::Pairing(accepted, first))) => self.pairings.run(accepted, first).await,
        }
    }

    async fn handshake(
        &self,
        opening: impl Future<Output = io::Result<(S, Closer)>> + Send,
    ) -> Result<Admitted<S>, Outcome> {
        let (stream, close) = opening.await.map_err(|_| Outcome::Failed)?;
        let pairing = || self.pairings.is_open().then(|| Arc::clone(&self.pairing));
        let mut accepted = match tls::accept(stream, Arc::clone(&self.api), pairing).await {
            Ok(accepted) => accepted,
            Err(error) if is_unknown_key(&error) => {
                close(Close::NotAccepted);
                return Err(Outcome::Refused);
            }
            Err(_) => return Err(Outcome::Failed),
        };
        if accepted.protocol == Protocol::Pairing {
            let first = message::read(&mut accepted.stream)
                .await
                .map_err(|_| Outcome::Failed)?;
            return Ok(Admitted::Pairing(accepted, first));
        }
        let registered = match self.registry.register(&accepted.peer.hash(), close) {
            Ok(registered) => registered,
            Err(close) => {
                close(Close::NotAccepted);
                return Err(Outcome::Refused);
            }
        };
        message::write(&mut accepted.stream, &(self.hello)())
            .await
            .map_err(|_| Outcome::Failed)?;
        let device = &registered.device;
        let caller = Caller::device_over_iroh(device.name.clone(), device.scope);
        Ok(Admitted::Api(
            DeviceStream::new(accepted.stream, registered),
            caller,
        ))
    }
}

/// Whether the server refused the key of the other side.
fn is_unknown_key(error: &io::Error) -> bool {
    let error = error
        .get_ref()
        .and_then(|error| error.downcast_ref::<rustls::Error>());
    matches!(
        error,
        Some(rustls::Error::InvalidCertificate(
            CertificateError::ApplicationVerificationFailure
        ))
    )
}

#[cfg(test)]
mod tests {
    use mu_identity::key::PrivateKey;
    use mu_identity::token::Token;
    use tokio::io::AsyncReadExt as _;
    use tokio::time::Instant;

    use super::*;
    use crate::access::Scope;
    use crate::devices::test_door::TestDoor;

    #[tokio::test(start_paused = true)]
    async fn a_silent_connection_ends_after_ten_seconds() {
        let test = TestDoor::new();
        let mut knock = test.knock();
        let start = Instant::now();
        assert_eq!(knock.stream.read(&mut [0; 1]).await.unwrap(), 0);
        assert_eq!(start.elapsed(), HANDSHAKE_MAX);
        assert_eq!(knock.task.await.unwrap(), Outcome::Timeout);
    }

    #[tokio::test(start_paused = true)]
    async fn a_silent_connection_does_not_hold_up_the_end() {
        let test = TestDoor::new();
        let knock = test.knock();
        while test.door.handshakes.available_permits() == HANDSHAKES_MAX {
            tokio::task::yield_now().await;
        }
        let start = Instant::now();
        test.door.closing.cancel();
        assert_eq!(knock.task.await.unwrap(), Outcome::Failed);
        assert_eq!(start.elapsed(), Duration::ZERO);
    }

    #[tokio::test(start_paused = true)]
    async fn a_pairing_connection_with_no_token_ends() {
        let test = TestDoor::new();
        let token = Token::generate().unwrap();
        let _opened = test.pairings.open(Scope::Play, token).unwrap();
        let start = Instant::now();
        let key = PrivateKey::generate().unwrap();
        let (_stream, _, task) = test.connect(&key, Protocol::Pairing).await.unwrap();
        assert_eq!(task.await.unwrap(), Outcome::Timeout);
        assert_eq!(start.elapsed(), HANDSHAKE_MAX);
    }

    #[tokio::test(start_paused = true)]
    async fn the_33rd_handshake_is_closed() {
        let test = TestDoor::new();
        let knocks: Vec<_> = (0..HANDSHAKES_MAX).map(|_| test.knock()).collect();
        while test.door.handshakes.available_permits() > 0 {
            tokio::task::yield_now().await;
        }
        let mut last = test.knock();
        assert_eq!(last.stream.read(&mut [0; 1]).await.unwrap(), 0);
        assert_eq!(last.task.await.unwrap(), Outcome::Refused);
        assert!(knocks.iter().all(|knock| !knock.task.is_finished()));
    }

    #[tokio::test]
    async fn an_unknown_key_learns_that_it_is_not_accepted() {
        let test = TestDoor::new();
        let key = PrivateKey::generate().unwrap();
        let (_stream, closes, task) = test.connect(&key, Protocol::Api).await.unwrap();
        assert_eq!(task.await.unwrap(), Outcome::Refused);
        assert_eq!(closes.seen(), [Close::NotAccepted]);
    }

    #[tokio::test]
    async fn the_stream_of_a_revoked_device_fails() {
        let mut test = TestDoor::new();
        let (key, _) = test.paired("laptop", Scope::Play);
        let (_near, _, _) = test.connect(&key, Protocol::Api).await.unwrap();
        let (mut stream, caller) = test.ready.recv().await.unwrap();
        assert_eq!((caller.device(), caller.scope()), (Some("laptop"), "play"));
        let read = tokio::spawn(async move { stream.read_u8().await });
        assert!(test.registry.revoke("laptop").await.unwrap());
        let error = read.await.unwrap().unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::ConnectionAborted);
    }
}
