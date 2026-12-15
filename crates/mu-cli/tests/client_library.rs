//! The client library `mu-client` against a running server: the transport of the caller, the
//! time limit, the sends and the telemetry of the client.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use futures::future::BoxFuture;
use mu_client::{ApiStream, ApiTransport, OpenError, PortalClient};

use support::process::ServerBuilder;

mod support;

/// A transport of the test: it opens the Unix socket of a server and counts its opens.
struct Counted {
    socket: PathBuf,
    opens: Arc<AtomicUsize>,
}

impl ApiTransport for Counted {
    fn open(&self) -> BoxFuture<'static, Result<Box<dyn ApiStream>, OpenError>> {
        self.opens.fetch_add(1, Ordering::SeqCst);
        let socket = self.socket.clone();
        Box::pin(async move {
            let stream = tokio::net::UnixStream::connect(&socket)
                .await
                .map_err(|error| OpenError::new("the test socket", error))?;
            Ok(Box::new(stream) as Box<dyn ApiStream>)
        })
    }
}

#[tokio::test]
async fn a_client_over_a_transport_of_the_caller() {
    let server = ServerBuilder::new()
        .fake_worlds(&["alpha/aria"])
        .start()
        .await;
    let opens = Arc::new(AtomicUsize::new(0));
    let client = PortalClient::over(Counted {
        socket: server.socket().to_owned(),
        opens: Arc::clone(&opens),
    });
    let worlds = client.list_worlds().await.unwrap();
    let ids: Vec<&str> = worlds.iter().map(|world| world.id.as_str()).collect();
    assert_eq!((ids, opens.load(Ordering::SeqCst)), (vec!["alpha/aria"], 1));
}
