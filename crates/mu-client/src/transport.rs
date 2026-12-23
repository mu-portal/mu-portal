//! The transport: how a client reaches a server. A transport opens a stream of bytes, and the
//! client runs HTTP/2 over it.

use std::path::PathBuf;

use futures::future::BoxFuture;
use thiserror::Error;
use tokio::io::{AsyncRead, AsyncWrite};

#[cfg(any(test, feature = "contract"))]
pub mod contract;

/// A stream of bytes to a server, in both directions.
pub trait ApiStream: AsyncRead + AsyncWrite + Send + Unpin {}

impl<T: AsyncRead + AsyncWrite + Send + Unpin> ApiStream for T {}

/// A way to reach one server. Each open gives a new stream of bytes to that server.
pub trait ApiTransport: Send + Sync + 'static {
    /// The name of the kind of the transport, such as `unix`. The span of an open holds it.
    fn name(&self) -> &'static str;

    /// Opens one stream to the server.
    fn open(&self) -> BoxFuture<'static, Result<Box<dyn ApiStream>, OpenError>>;
}

/// A failed open.
#[derive(Debug, Error)]
pub enum OpenError {
    /// The transport did not reach the server. A later open can succeed.
    #[error("{context}: {source}")]
    Failed {
        /// What failed, such as `unix socket connect to <path> failed`.
        context: String,
        /// The error of the system.
        source: std::io::Error,
    },
    /// The server does not accept this client, so the client opens nothing more.
    #[error(transparent)]
    NotAccepted(#[from] NotAccepted),
}

impl OpenError {
    /// An open that failed with `source`. `context` says what failed, such as
    /// `unix socket connect to <path> failed`.
    #[must_use]
    pub fn new(context: impl Into<String>, source: std::io::Error) -> Self {
        Self::Failed {
            context: context.into(),
            source,
        }
    }
}

/// The server does not accept this client, or it is another server. The text is a full sentence
/// that says what the user can do.
#[derive(Clone, Debug, Error, PartialEq, Eq)]
#[error("{0}")]
pub struct NotAccepted(pub String);

/// The transport over the Unix socket file of a server.
#[derive(Clone, Debug)]
pub struct UnixTransport {
    path: PathBuf,
}

impl UnixTransport {
    /// A transport to the socket file at `path`.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }
}

impl ApiTransport for UnixTransport {
    fn name(&self) -> &'static str {
        "unix"
    }

    fn open(&self) -> BoxFuture<'static, Result<Box<dyn ApiStream>, OpenError>> {
        let path = self.path.clone();
        Box::pin(async move {
            match tokio::net::UnixStream::connect(&path).await {
                Ok(stream) => Ok(Box::new(stream) as Box<dyn ApiStream>),
                Err(error) => Err(OpenError::new(
                    format!("unix socket connect to {} failed", path.display()),
                    error,
                )),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use futures::future::BoxFuture;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use tokio::net::UnixListener;

    use super::contract::{Guard, Peer, Setup};
    use super::*;

    /// A socket path in the temporary directory that no other test uses.
    fn socket_path() -> PathBuf {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("mu-client-{}-{number}.sock", std::process::id()))
    }

    /// A listener that removes its socket file when it drops.
    struct Listener {
        listener: UnixListener,
        path: PathBuf,
    }

    impl Drop for Listener {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.path);
        }
    }

    impl Peer for Listener {
        fn accept(&mut self) -> BoxFuture<'_, Box<dyn ApiStream>> {
            Box::pin(async move {
                let (stream, _) = self.listener.accept().await.unwrap();
                Box::new(stream) as Box<dyn ApiStream>
            })
        }
    }

    struct Unix;

    impl Setup for Unix {
        fn start(&self) -> BoxFuture<'static, (Box<dyn ApiTransport>, Box<dyn Peer>)> {
            Box::pin(async {
                let path = socket_path();
                let listener = UnixListener::bind(&path).unwrap();
                let transport = Box::new(UnixTransport::new(&path)) as Box<dyn ApiTransport>;
                let peer = Box::new(Listener { listener, path }) as Box<dyn Peer>;
                (transport, peer)
            })
        }

        fn unreachable(&self) -> BoxFuture<'static, (Box<dyn ApiTransport>, Guard)> {
            Box::pin(async {
                let transport =
                    Box::new(UnixTransport::new(socket_path())) as Box<dyn ApiTransport>;
                (transport, Box::new(()) as Guard)
            })
        }
    }

    crate::api_transport_contract!(Unix);

    #[tokio::test]
    async fn a_socket_path_with_no_file_fails() {
        let path = socket_path();
        let Err(error) = UnixTransport::new(&path).open().await else {
            panic!("the open of a path with no file succeeded");
        };
        let OpenError::Failed { context, source } = error else {
            panic!("{error}");
        };
        assert_eq!(
            (context, source.kind()),
            (
                format!("unix socket connect to {} failed", path.display()),
                std::io::ErrorKind::NotFound
            )
        );
    }
}
