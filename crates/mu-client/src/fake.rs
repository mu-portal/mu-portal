//! A server in the process of a test, which the client reaches over bytes in memory. It has the
//! calls that a test of the driver of a core needs, and refuses each other call as unimplemented.
//! It checks no request against the rules of the schema.

use std::sync::{Arc, Mutex, PoisonError};

use connectrpc::{
    ConnectError, ConnectRpcService, ErrorCode, RequestContext, Response, Router, ServiceResult,
    ServiceStream, client_streaming_handler_fn, handler_fn, streaming_handler_fn,
};
use futures::future::BoxFuture;
use futures::{Stream, StreamExt as _};
use hyper_util::rt::{TokioExecutor, TokioIo};
use hyper_util::server::conn::auto;
use hyper_util::service::TowerToHyperService;
use mu_proto as proto;
use tokio::sync::mpsc;

use crate::{ApiStream, ApiTransport, OpenError};

/// The bytes that one direction of a connection holds.
const BUFFER: usize = 64 * 1024;

/// What a [`FakeServer`] says and hears.
pub struct Talk {
    /// The messages of the first `Subscribe`, which stays open while the sender lives.
    pub events: mpsc::UnboundedReceiver<proto::SubscribeResponse>,
    /// The messages of the first `WatchPresence`, which stays open while the sender lives.
    pub presence: mpsc::UnboundedReceiver<proto::WatchPresenceResponse>,
    /// The name of the code that ends each call of `ReportPresence` after its first report, in the
    /// order of the calls. A call after the last one stays open.
    pub report_ends: Vec<&'static str>,
    /// Each report that came.
    pub reports: mpsc::UnboundedSender<proto::ReportPresenceRequest>,
    /// Each request of `Send`, `Connect`, `SearchLines` and `SaveLayout` that came. The server
    /// answers each one with an empty message.
    pub asked: mpsc::UnboundedSender<Asked>,
}

/// A request of a call with one answer that a [`FakeServer`] took. A test reads the id of the
/// world in it.
#[derive(Clone, Debug, PartialEq)]
pub enum Asked {
    /// A request of `Send`.
    Send(proto::SendRequest),
    /// A request of `Connect`.
    Connect(proto::ConnectRequest),
    /// A request of `SearchLines`.
    SearchLines(proto::SearchLinesRequest),
    /// A request of `SaveLayout`.
    SaveLayout(proto::SaveLayoutRequest),
}

/// A server that plays one [`Talk`]. It is the transport to itself.
pub struct FakeServer(ConnectRpcService<Router>);

impl FakeServer {
    /// A server that plays `talk`.
    #[must_use]
    pub fn new(talk: Talk) -> Self {
        let Talk {
            events,
            presence,
            report_ends,
            reports,
            asked,
        } = talk;
        let ends = Arc::new(Mutex::new(report_ends.into_iter()));
        let report =
            move |_: RequestContext, mut requests: ServiceStream<proto::ReportPresenceRequest>| {
                let end = locked(&ends).next();
                let reports = reports.clone();
                async move {
                    while let Some(report) = requests.next().await {
                        // A test that reads no report drops the receiver.
                        let _ = reports.send(report?);
                        if let Some(end) = end {
                            let code = end.parse().unwrap_or(ErrorCode::Unknown);
                            return Err(ConnectError::new(code, "the end of the test server"));
                        }
                    }
                    Response::ok(proto::ReportPresenceResponse::default())
                }
            };
        let (view, play) = (
            proto::VIEW_SERVICE_SUBSCRIBE_SPEC.service(),
            proto::PLAY_SERVICE_REPORT_PRESENCE_SPEC.service(),
        );
        let router = Router::new()
            .route_server_stream(
                view,
                proto::VIEW_SERVICE_SUBSCRIBE_SPEC.method(),
                streaming_handler_fn(once::<proto::SubscribeRequest, _>(events)),
            )
            .route_server_stream(
                view,
                proto::VIEW_SERVICE_WATCH_PRESENCE_SPEC.method(),
                streaming_handler_fn(once::<proto::WatchPresenceRequest, _>(presence)),
            )
            .route_client_stream(
                play,
                proto::PLAY_SERVICE_REPORT_PRESENCE_SPEC.method(),
                client_streaming_handler_fn(report),
            )
            .route(
                play,
                proto::PLAY_SERVICE_SEND_SPEC.method(),
                handler_fn(taken::<_, proto::SendResponse>(asked.clone(), Asked::Send)),
            )
            .route(
                play,
                proto::PLAY_SERVICE_CONNECT_SPEC.method(),
                handler_fn(taken::<_, proto::ConnectResponse>(
                    asked.clone(),
                    Asked::Connect,
                )),
            )
            .route(
                view,
                proto::VIEW_SERVICE_SEARCH_LINES_SPEC.method(),
                handler_fn(taken::<_, proto::SearchLinesResponse>(
                    asked.clone(),
                    Asked::SearchLines,
                )),
            )
            .route(
                proto::LAYOUT_SERVICE_SAVE_LAYOUT_SPEC.service(),
                proto::LAYOUT_SERVICE_SAVE_LAYOUT_SPEC.method(),
                handler_fn(taken::<_, proto::SaveLayoutResponse>(
                    asked,
                    Asked::SaveLayout,
                )),
            );
        Self(ConnectRpcService::new(router))
    }
}

/// The value in `mutex`. A test that panics with the lock changes nothing about the value.
fn locked<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The handler of a call with one answer: it gives each request to `asked` as `kind` says, and
/// answers with an empty message.
fn taken<Req, Res: Default>(
    asked: mpsc::UnboundedSender<Asked>,
    kind: fn(Req) -> Asked,
) -> impl Fn(RequestContext, Req) -> std::future::Ready<ServiceResult<Res>> {
    move |_, request| {
        // A test that reads no request drops the receiver.
        let _ = asked.send(kind(request));
        std::future::ready(Response::ok(Res::default()))
    }
}

/// The messages of `receiver` for the first call, and an open stream with no message for each
/// later one.
fn once<Req, Res: Send + 'static>(
    receiver: mpsc::UnboundedReceiver<Res>,
) -> impl Fn(RequestContext, Req) -> std::future::Ready<connectrpc::ServiceResult<ServiceStream<Res>>>
{
    let receiver = Mutex::new(Some(receiver));
    move |_, _| {
        let messages = locked(&receiver).take().map_or_else(
            || futures::stream::pending().boxed(),
            |receiver| messages(receiver).map(Ok).boxed(),
        );
        std::future::ready(Response::ok(messages))
    }
}

fn messages<T: Send>(receiver: mpsc::UnboundedReceiver<T>) -> impl Stream<Item = T> + Send {
    futures::stream::unfold(receiver, |mut receiver| async {
        receiver.recv().await.map(|message| (message, receiver))
    })
}

impl ApiTransport for FakeServer {
    fn name(&self) -> &'static str {
        "fake"
    }

    fn open(&self) -> BoxFuture<'static, Result<Box<dyn ApiStream>, OpenError>> {
        let (ours, theirs) = tokio::io::duplex(BUFFER);
        let service = TowerToHyperService::new(self.0.clone());
        tokio::spawn(async move {
            // The connection ends with an error when the client drops it.
            let _ = auto::Builder::new(TokioExecutor::new())
                .serve_connection(TokioIo::new(ours), service)
                .await;
        });
        Box::pin(std::future::ready(Ok(
            Box::new(theirs) as Box<dyn ApiStream>
        )))
    }
}
