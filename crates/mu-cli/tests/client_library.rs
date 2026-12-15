//! The client library `mu-client` against a running server: the transport of the caller, the
//! time limit, the sends and the telemetry of the client.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use futures::future::BoxFuture;
use mu_client::{ApiStream, ApiTransport, ClientError, OpenError, PortalClient, SendAnswer, Sends};

use support::process::{Relay, ServerBuilder, ServerProcess};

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

/// The limit of a client through a relay that forwards no byte.
const SHORT_LIMIT: Duration = Duration::from_millis(200);

/// A server with the fake world `alpha/aria`.
async fn server() -> ServerProcess {
    ServerBuilder::new()
        .fake_worlds(&["alpha/aria"])
        .start()
        .await
}

/// A relay in front of `server` that forwards no byte.
fn stalled_relay(server: &ServerProcess) -> Relay {
    let relay = Relay::start(&server.dir().path().join("relay.sock"), server.socket());
    relay.stall();
    relay
}

#[tokio::test]
async fn a_call_through_a_stalled_relay_gets_no_answer() {
    let server = server().await;
    let relay = stalled_relay(&server);
    let client = PortalClient::unix(relay.socket()).with_limit(SHORT_LIMIT);
    let error = client.list_worlds().await.unwrap_err();
    assert_eq!(
        (error.to_string(), error),
        (
            "the server gave no answer in 200 ms".to_owned(),
            ClientError::NoAnswer { limit: SHORT_LIMIT }
        )
    );
}

#[tokio::test]
async fn a_send_through_a_stalled_relay_is_refused() {
    let server = server().await;
    let relay = stalled_relay(&server);
    let client = PortalClient::unix(relay.socket()).with_limit(SHORT_LIMIT);
    let send = Sends::new().add("alpha/aria", ["one".to_owned()]).unwrap();
    assert_eq!(
        client.send(&send).await,
        SendAnswer::Refused(ClientError::NoAnswer { limit: SHORT_LIMIT })
    );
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
