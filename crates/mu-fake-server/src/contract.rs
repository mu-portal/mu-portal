//! The contract of [`Transport`]: the behavior that every implementation must have.
//!
//! An implementation runs the contract with [`transport_contract!`](crate::transport_contract),
//! which takes a [`Setup`]. The contract needs the feature `contract` of this crate, and the
//! crate that runs it needs `tokio` with the features `macros` and `rt`.
#![expect(
    clippy::missing_panics_doc,
    reason = "each function of the contract panics when its transport breaks the contract"
)]

use std::any::Any;

use futures::future::BoxFuture;
use mu_core::transport::{Refused, Transport};
use mu_core::world_name::WorldName;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

use crate::Script;

/// What keeps a game of a [`Setup`] alive, such as its listener.
pub type Guard = Box<dyn Any + Send>;

/// The games of one implementation of [`Transport`].
pub trait Setup: Sync {
    /// Starts a game that runs `script`, and gives a transport to it. The guard keeps the game
    /// reachable, for example its listener. A test keeps the guard until it ends.
    fn start(&self, script: Script) -> BoxFuture<'static, (Box<dyn Transport>, Guard)>;

    /// A transport whose connect fails in a way that a reconnect can fix, such as no game at its
    /// address. The guard keeps the failure, for example a port that nothing else can take.
    fn unreachable(&self) -> BoxFuture<'static, (Box<dyn Transport>, Guard)>;
}

/// Runs the contract of [`Transport`] on the games of `$setup`, a value of a type that
/// implements [`Setup`].
#[macro_export]
macro_rules! transport_contract {
    ($setup:expr) => {
        $crate::transport_contract!(
            @each $setup,
            carries_bytes_both_ways,
            close_reads_as_end,
            drop_reads_as_end,
            failed_connect_is_not_refused
        );
    };
    (@each $setup:expr, $($name:ident),+) => {
        $(
            #[tokio::test]
            async fn $name() {
                $crate::contract::$name(&$setup).await;
            }
        )+
    };
}

fn world() -> WorldName {
    "alpha/aria".parse().unwrap()
}

/// The transport reads what the game sends, and the game reads what the transport writes.
pub async fn carries_bytes_both_ways(setup: &dyn Setup) {
    let script = Script::new().send(b"hello").wait_for(b"ping").send(b"pong");
    let (transport, _guard) = setup.start(script).await;
    let mut stream = transport.connect(&world()).await.unwrap();
    let mut hello = [0; 5];
    stream.read_exact(&mut hello).await.unwrap();
    stream.write_all(b"ping").await.unwrap();
    stream.flush().await.unwrap();
    let mut pong = [0; 4];
    stream.read_exact(&mut pong).await.unwrap();
    assert_eq!((&hello, &pong), (b"hello", b"pong"));
}

/// After the game closes the connection, a read gives the end of the stream.
pub async fn close_reads_as_end(setup: &dyn Setup) {
    let (transport, _guard) = setup.start(Script::new().send(b"hello").close()).await;
    let mut stream = transport.connect(&world()).await.unwrap();
    let mut bytes = Vec::new();
    let read = stream.read_to_end(&mut bytes).await.map_err(|e| e.kind());
    assert_eq!((read, bytes), (Ok(5), b"hello".to_vec()));
}

/// After the game drops the connection with no shutdown, a read gives the end of the stream,
/// and so does each later read. Over TLS the game sends no `close_notify`.
pub async fn drop_reads_as_end(setup: &dyn Setup) {
    let script = Script::new().send(b"hello").drop_connection();
    let (transport, _guard) = setup.start(script).await;
    let mut stream = transport.connect(&world()).await.unwrap();
    let mut bytes = Vec::new();
    let first = stream.read_to_end(&mut bytes).await.map_err(|e| e.kind());
    let mut more = [0; 1];
    let second = stream.read(&mut more).await.map_err(|e| e.kind());
    assert_eq!((first, second, bytes), (Ok(5), Ok(0), b"hello".to_vec()));
}

/// A connect to no game fails, and a reconnect can fix it, so its error is not [`Refused`].
pub async fn failed_connect_is_not_refused(setup: &dyn Setup) {
    let (transport, _guard) = setup.unreachable().await;
    let Err(error) = transport.connect(&world()).await else {
        panic!("the connect to no game succeeded");
    };
    assert!(
        !matches!(error.get_ref(), Some(inner) if inner.is::<Refused>()),
        "{error}"
    );
}
