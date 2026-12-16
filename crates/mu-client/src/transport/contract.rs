//! The contract of [`ApiTransport`]: the behavior that every implementation must have.
//!
//! An implementation runs the contract with
//! [`api_transport_contract!`](crate::api_transport_contract), which takes a [`Setup`]. The
//! contract needs the feature `contract` of this crate, and the crate that runs it needs `tokio`
//! with the features `macros` and `rt`.
#![expect(
    clippy::missing_panics_doc,
    reason = "each function of the contract panics when its transport breaks the contract"
)]

use std::any::Any;
use std::time::Duration;

use futures::future::BoxFuture;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

use super::{ApiStream, ApiTransport};

/// What keeps the failure of [`Setup::unreachable`], such as a port that nothing else can take.
pub type Guard = Box<dyn Any + Send>;

/// The server side of a transport: it takes each stream that the transport opens.
pub trait Peer: Send {
    /// The next stream that the transport opened.
    fn accept(&mut self) -> BoxFuture<'_, Box<dyn ApiStream>>;
}

/// The transports of one implementation of [`ApiTransport`].
pub trait Setup: Sync {
    /// A transport and the peer that listens for it.
    fn start(&self) -> BoxFuture<'static, (Box<dyn ApiTransport>, Box<dyn Peer>)>;

    /// A transport whose peer does not listen.
    fn unreachable(&self) -> BoxFuture<'static, (Box<dyn ApiTransport>, Guard)>;
}

/// Runs the contract of [`ApiTransport`] on the transports of `$setup`, a value of a type that
/// implements [`Setup`].
#[macro_export]
macro_rules! api_transport_contract {
    ($setup:expr) => {
        $crate::api_transport_contract!(
            @each $setup,
            bytes_arrive_in_order,
            nothing_listens_fails,
            opens_again_after_a_close,
            two_streams_stay_apart
        );
    };
    (@each $setup:expr, $($name:ident),+) => {
        $(
            #[tokio::test]
            async fn $name() {
                $crate::transport::contract::$name(&$setup).await;
            }
        )+
    };
}

/// The longest wait of an open that has no peer.
const OPEN_LIMIT: Duration = Duration::from_secs(5);

/// Writes each chunk that `stream` reads back to it, until the end of the stream.
fn echo(mut stream: Box<dyn ApiStream>) {
    tokio::spawn(async move {
        let mut buffer = [0; 256];
        while let Ok(read @ 1..) = stream.read(&mut buffer).await {
            if stream.write_all(&buffer[..read]).await.is_err() {
                break;
            }
        }
    });
}

/// Writes `bytes` to `stream` and reads as many bytes back.
async fn round_trip(stream: &mut Box<dyn ApiStream>, bytes: &[u8]) -> Vec<u8> {
    stream.write_all(bytes).await.unwrap();
    stream.flush().await.unwrap();
    let mut back = vec![0; bytes.len()];
    stream.read_exact(&mut back).await.unwrap();
    back
}

/// Bytes arrive in the order of the writes, in both directions.
pub async fn bytes_arrive_in_order(setup: &dyn Setup) {
    let (transport, mut peer) = setup.start().await;
    let mut stream = transport.open().await.unwrap();
    echo(peer.accept().await);
    let first = round_trip(&mut stream, b"ping").await;
    let second = round_trip(&mut stream, b"pong-request").await;
    assert_eq!(
        (first.as_slice(), second.as_slice()),
        (&b"ping"[..], &b"pong-request"[..])
    );
}

/// An open with no peer fails with an error, and it does not wait with no end.
pub async fn nothing_listens_fails(setup: &dyn Setup) {
    let (transport, _guard) = setup.unreachable().await;
    let open = tokio::time::timeout(OPEN_LIMIT, transport.open()).await;
    assert!(
        matches!(open, Ok(Err(_))),
        "the open with no peer did not fail within {OPEN_LIMIT:?}"
    );
}

/// An open after a close gives a new stream that carries bytes.
pub async fn opens_again_after_a_close(setup: &dyn Setup) {
    let (transport, mut peer) = setup.start().await;
    let mut first = transport.open().await.unwrap();
    let mut far = peer.accept().await;
    first.shutdown().await.unwrap();
    drop(first);
    let mut rest = Vec::new();
    far.read_to_end(&mut rest).await.unwrap();
    drop(far);
    let mut second = transport.open().await.unwrap();
    echo(peer.accept().await);
    assert_eq!(round_trip(&mut second, b"again").await, b"again");
}

/// Two streams of one transport carry their own bytes.
pub async fn two_streams_stay_apart(setup: &dyn Setup) {
    let (transport, mut peer) = setup.start().await;
    let mut one = transport.open().await.unwrap();
    let mut far_one = peer.accept().await;
    let mut two = transport.open().await.unwrap();
    let mut far_two = peer.accept().await;
    one.write_all(b"a").await.unwrap();
    one.flush().await.unwrap();
    two.write_all(b"b").await.unwrap();
    two.flush().await.unwrap();
    let (mut got_one, mut got_two) = ([0; 1], [0; 1]);
    far_one.read_exact(&mut got_one).await.unwrap();
    far_two.read_exact(&mut got_two).await.unwrap();
    assert_eq!((got_one, got_two), (*b"a", *b"b"));
}
