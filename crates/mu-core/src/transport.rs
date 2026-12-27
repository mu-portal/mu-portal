//! Transports: the byte stream of a world.

use std::fmt;
use std::io;

use futures::future::BoxFuture;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpStream;

use crate::tls::host_port;
use crate::world_name::WorldName;

/// The byte stream of one connection to a game.
pub trait ByteStream: AsyncRead + AsyncWrite + Send + Unpin + 'static {}

impl<T: AsyncRead + AsyncWrite + Send + Unpin + 'static> ByteStream for T {}

/// Opens a byte stream for a world.
pub trait Transport: Send + Sync + 'static {
    /// Connects to the game of `world`. A failed connect that a reconnect cannot fix, such as a
    /// refused certificate, has a [`Refused`] as the direct inner error of the `io::Error`. The
    /// session then does not connect again by itself.
    fn connect(&self, world: &WorldName) -> BoxFuture<'static, io::Result<Box<dyn ByteStream>>>;
}

/// A failed connect that fails the same way each time, such as a refused certificate or a host
/// that TLS cannot name. A reconnect cannot fix it, so it starts no reconnect wait. The text
/// names the `host:port` and the cause.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused(pub String);

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Refused {}

/// The TCP connection to the game at `host` and `port`. Each connect resolves the host again.
#[derive(Clone, Debug)]
pub struct TcpTransport {
    host: String,
    port: u16,
}

impl TcpTransport {
    /// A transport to `host` and `port`.
    #[must_use]
    pub fn new(host: impl Into<String>, port: u16) -> Self {
        Self {
            host: host.into(),
            port,
        }
    }
}

impl Transport for TcpTransport {
    fn connect(&self, _world: &WorldName) -> BoxFuture<'static, io::Result<Box<dyn ByteStream>>> {
        let host = self.host.clone();
        let port = self.port;
        Box::pin(async move { Ok(Box::new(open_tcp(&host, port).await?) as Box<dyn ByteStream>) })
    }
}

/// The TCP connection to `host` and `port`. One future resolves the name and connects, so the
/// timeout of a connect covers both.
pub(crate) async fn open_tcp(host: &str, port: u16) -> io::Result<TcpStream> {
    let stream = TcpStream::connect((host, port)).await.map_err(|error| {
        io::Error::new(error.kind(), format!("{}: {error}", host_port(host, port)))
    })?;
    // A MU sends short lines. Without the option the connection still works, only slower.
    if let Err(error) = stream.set_nodelay(true) {
        tracing::warn!(%error, "{}: TCP_NODELAY is not set", host_port(host, port));
    }
    Ok(stream)
}
