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
use mu_identity::message::{self, FromDevice, FromServer, Hello, Refusal};
use mu_identity::private_file::PrivateFileError;
use mu_identity::tls::{self, Accepted, Protocol, ServerStream};
use rustls::{CertificateError, OtherError, ServerConfig};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::sync::{Semaphore, mpsc};
use tokio::time::Instant;
use tokio_util::sync::{CancellationToken, WaitForCancellationFutureOwned};
use tracing::{Instrument as _, Span};

use super::pairing::{Claim, Pairings, last};
use super::registry::{Closer, Registered, Registry, Unregistered};
use crate::access::Caller;
use crate::warnings::Warnings;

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

impl Outcome {
    /// Records the outcome on the span of the handshake, and counts it. A connection that failed
    /// with no decision counts for nothing.
    fn record(self, span: &Span) {
        let (name, is_counted) = match self {
            Self::Accepted => ("accepted", true),
            Self::Refused => ("refused", true),
            Self::Failed => ("failed", false),
            Self::Timeout => ("timeout", true),
        };
        span.record("mu.handshake.outcome", name);
        if is_counted {
            tracing::event!(
                target: mu_core::METRICS_TARGET,
                tracing::Level::INFO,
                mu.handshake.outcome = name,
                "monotonic_counter.mu.device.handshakes" = 1_u64,
            );
        }
    }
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
    /// The limit of the warnings about refused connections, over each start of the endpoint.
    pub(crate) warnings: Arc<Warnings>,
}

/// A connection after its handshake.
enum Admitted<'a, S> {
    Api(DeviceStream<S>, Caller),
    /// The device brought the token of the open pairing, and asks for this name.
    Pairing(Accepted<S>, Claim<'a>, String),
    /// The device brought no good token, and it gets this answer.
    NoPairing(Accepted<S>, Refusal),
}

impl<S> Admitted<'_, S> {
    const fn outcome(&self) -> Outcome {
        match self {
            Self::Api(..) | Self::Pairing(..) => Outcome::Accepted,
            Self::NoPairing(..) => Outcome::Refused,
        }
    }
}

impl<S: AsyncRead + AsyncWrite + Unpin + Send + 'static> Door<S> {
    /// Takes one connection from its first byte to the API or through its pairing. `opening`
    /// gives the one stream of the connection and its closer. A drop of `opening` refuses the
    /// connection.
    pub(crate) async fn admit(
        &self,
        opening: impl Future<Output = io::Result<(S, Closer)>> + Send,
    ) -> Outcome {
        let ends = Instant::now() + HANDSHAKE_MAX;
        let Ok(permit) = self.handshakes.try_acquire() else {
            let span = handshake_span();
            let outcome = span.in_scope(|| self.refused("too many handshakes run"));
            outcome.record(&span);
            return outcome;
        };
        // A late copy of the first packet of a device comes as a connection that nobody finishes,
        // so a connection that does not open is no handshake.
        let Ok(Ok((stream, close))) = self.in_time(ends, opening).await else {
            return Outcome::Failed;
        };
        let span = handshake_span();
        let handshake = self.in_time(ends, self.handshake(stream, close));
        let admitted = handshake.instrument(span.clone()).await.flatten();
        let outcome = match &admitted {
            Ok(admitted) => admitted.outcome(),
            Err(outcome) => *outcome,
        };
        outcome.record(&span);
        drop((span, permit));
        match admitted {
            Ok(Admitted::Api(stream, caller)) => {
                // The receiver is gone only at the end of the server.
                let _ = self.ready.send((stream, caller)).await;
            }
            Ok(Admitted::Pairing(accepted, claim, name)) => {
                self.pairings.run(accepted, claim, name).await;
            }
            Ok(Admitted::NoPairing(mut accepted, refusal)) => {
                last(&mut accepted.stream, FromServer::Refused(refusal)).await;
            }
            Err(_) => {}
        }
        outcome
    }

    /// The result of `step`, unless its time is up at `ends` or the server stops.
    async fn in_time<T>(
        &self,
        ends: Instant,
        step: impl Future<Output = T> + Send,
    ) -> Result<T, Outcome> {
        tokio::select! {
            result = tokio::time::timeout_at(ends, step) => result.map_err(|_| Outcome::Timeout),
            () = self.closing.cancelled() => Err(Outcome::Failed),
        }
    }

    async fn handshake(&self, stream: S, close: Closer) -> Result<Admitted<'_, S>, Outcome> {
        let pairing = || self.pairings.is_open().then(|| Arc::clone(&self.pairing));
        let mut accepted = match tls::accept(stream, Arc::clone(&self.api), pairing).await {
            Ok(accepted) => accepted,
            Err(error) => {
                return Err(match tls_error(&error) {
                    Some(rustls::Error::InvalidCertificate(
                        CertificateError::ApplicationVerificationFailure,
                    )) => {
                        close(Close::NotAccepted);
                        self.refused(NOT_PAIRED)
                    }
                    Some(rustls::Error::InvalidCertificate(CertificateError::Other(error))) => {
                        close(Close::Unsure);
                        self.refused(&error.to_string())
                    }
                    // The alert is the refusal of the other side.
                    Some(rustls::Error::AlertReceived(_)) | None => Outcome::Failed,
                    Some(_) => self.refused("its TLS does not fit"),
                });
            }
        };
        if accepted.protocol == Protocol::Pairing {
            let first = message::read(&mut accepted.stream)
                .await
                .map_err(|_| Outcome::Failed)?;
            let FromDevice::Join { token, name } = first else {
                return Err(Outcome::Failed);
            };
            return Ok(match self.pairings.claim(&token) {
                Ok(claim) => Admitted::Pairing(accepted, claim, name),
                Err(refusal) => {
                    self.refused("its link is not good, or another device uses it");
                    Admitted::NoPairing(accepted, refusal)
                }
            });
        }
        let registered = match self.registry.register(&accepted.peer.hash(), close) {
            Ok(registered) => registered,
            Err(Unregistered { close, error: None }) => {
                close(Close::NotAccepted);
                return Err(self.refused(NOT_PAIRED));
            }
            Err(Unregistered {
                close,
                error: Some(error),
            }) => {
                close(Close::Unsure);
                return Err(self.refused(&error.to_string()));
            }
        };
        message::write(&mut accepted.stream, &(self.hello)())
            .await
            .map_err(|_| Outcome::Failed)?;
        let device = &registered.device;
        let caller = Caller::device_over_iroh(device.id, registered.name.clone(), device.scope);
        Ok(Admitted::Api(
            DeviceStream::new(accepted.stream, registered),
            caller,
        ))
    }

    /// Writes the warning of a refused connection, within its limit.
    fn refused(&self, reason: &str) -> Outcome {
        self.warnings.refusal(|end| {
            tracing::warn!("the server refused a connection of a device: {reason}{end}");
        });
        Outcome::Refused
    }
}

fn handshake_span() -> Span {
    tracing::info_span!(
        "mu.device.handshake",
        mu.handshake.outcome = tracing::field::Empty
    )
}

/// The reason of a refusal for a key that no paired device has.
const NOT_PAIRED: &str = "it is not paired";

/// The error of the file of the devices, as an error of the TLS.
pub(crate) fn other_error(error: PrivateFileError) -> OtherError {
    OtherError(Arc::new(error))
}

/// The TLS error in `error`, or none for an error of the stream.
fn tls_error(error: &io::Error) -> Option<&rustls::Error> {
    error.get_ref()?.downcast_ref()
}

#[cfg(test)]
mod tests {
    use mu_identity::key::PrivateKey;
    use mu_identity::token::Token;
    use tokio::io::AsyncReadExt as _;

    use super::*;
    use crate::access::Scope;
    use crate::devices::registry::Revoked;
    use crate::devices::test_door::{Closes, TestDoor};
    use crate::test_api::Logs;

    #[tokio::test(start_paused = true)]
    async fn many_refused_handshakes_write_eleven_warnings() {
        let logs = Logs::default();
        let _here = tracing::dispatcher::set_default(&logs.dispatch());
        let test = TestDoor::new();
        let key = PrivateKey::generate().unwrap();
        for (wait, tries, lines) in [(0, 15, 10), (6, 5, 10), (53, 5, 10), (2, 1, 11)] {
            tokio::time::advance(Duration::from_secs(wait)).await;
            for _ in 0..tries {
                let (_stream, _, task) = test.connect(&key, Protocol::Api).await.unwrap();
                assert_eq!(task.await.unwrap(), Outcome::Refused);
            }
            assert_eq!(logs.with("WARN").len(), lines, "{}", logs.text());
        }
        let last = logs.with("WARN").pop().unwrap();
        assert!(last.contains("it is not paired"), "{last}");
        assert!(last.ends_with("no line: 15"), "{last}");
        let spans = logs.with("mu.handshake.outcome=\"refused\"}: ");
        let closed = spans.iter().filter(|span| span.contains("close"));
        assert_eq!(closed.count(), 26, "{}", logs.text());
    }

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
    async fn a_connection_that_never_opens_is_no_handshake() {
        let logs = Logs::default();
        let _here = tracing::dispatcher::set_default(&logs.dispatch());
        let test = TestDoor::new();
        let start = Instant::now();
        assert_eq!(test.door.admit(pending()).await, Outcome::Failed);
        assert_eq!(start.elapsed(), HANDSHAKE_MAX);
        assert_eq!(logs.with("handshake"), [""; 0]);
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
    async fn a_file_that_fails_says_nothing_about_a_key() {
        let test = TestDoor::new();
        let (key, _) = test.paired("laptop", Scope::Play);
        test.damage("laptop");
        let logs = Logs::default();
        let _here = tracing::dispatcher::set_default(&logs.dispatch());
        let (_stream, closes, task) = test.connect(&key, Protocol::Api).await.unwrap();
        assert_eq!(task.await.unwrap(), Outcome::Refused);
        assert_eq!(closes.seen(), [Close::Unsure]);
        assert_eq!(logs.with("j.devices").len(), 1);

        let hash = key.public().hash();
        let refused = test.registry.register(&hash, Closes::default().closer());
        assert!(refused.err().unwrap().error.is_some());
    }

    #[tokio::test]
    async fn the_stream_of_a_revoked_device_fails() {
        let mut test = TestDoor::new();
        let (key, device) = test.paired("laptop", Scope::Play);
        let (_near, _, _) = test.connect(&key, Protocol::Api).await.unwrap();
        let (mut stream, caller) = test.ready.recv().await.unwrap();
        let name = caller.device().map(|name| name.to_string());
        assert_eq!((name.as_deref(), caller.scope()), (Some("laptop"), "play"));
        let read = tokio::spawn(async move { stream.read_u8().await });
        let revoked = test.registry.revoke(device.id, None, || (), || ()).await;
        assert!(matches!(
            revoked.unwrap(),
            Revoked::Gone { copies: Ok(()), .. }
        ));
        let error = read.await.unwrap().unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::ConnectionAborted);
    }
}
