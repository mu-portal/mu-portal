//! The client library `mu-client` against a running server: the transport of the caller, the
//! time limit, the sends and the telemetry of the client.

use std::future::{IntoFuture as _, ready};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use connectrpc::{ConnectError, RequestContext, Response, Router, streaming_handler_fn};
use futures::future::BoxFuture;
use futures::{StreamExt as _, stream};
use mu_cli::telemetry::Providers;
use mu_client::{
    ApiStream, ApiTransport, ClientError, ClientEvent, LostCause, OpenError, PortalClient, Refusal,
    SendAnswer, Sends, UnixTransport,
};
use mu_model::{Changed, NewLines, SendMode, Sent, WorldStatus};
use mu_proto::{Hello, SubscribeRequest, SubscribeResponse, VIEW_SERVICE_SERVICE_NAME};
use opentelemetry::KeyValue;
use opentelemetry::trace::{SpanKind, Status};
use opentelemetry_sdk::metrics::InMemoryMetricExporter;
use opentelemetry_sdk::metrics::data::{
    AggregatedMetrics, HistogramDataPoint, MetricData, ResourceMetrics, ScopeMetrics, SumDataPoint,
};
use opentelemetry_sdk::trace::{InMemorySpanExporter, SpanData};
use rustix::process::Signal;
use tokio::net::UnixListener;
use tokio::runtime::Builder;
use tokio::task::JoinHandle;
use tracing::Dispatch;
use tracing_subscriber::layer::SubscriberExt as _;

use mu_client::{SaveFrom, SettingsOf};
use mu_fake_server::{Script, ScriptedGame};
use support::process::{
    BOUND, Relay, ServerBuilder, ServerProcess, private_tempdir, unlisted, wait_until,
};
use support::{ConfigDir, driven, reload, rule, succeeded};

mod support;

/// A transport of the test: it opens the Unix socket of a server and counts its opens.
struct Counted {
    socket: PathBuf,
    opens: Arc<AtomicUsize>,
}

impl ApiTransport for Counted {
    fn name(&self) -> &'static str {
        "counted"
    }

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

/// A server like [`server`] with a configuration directory of its own, for a call that writes a
/// file of the configuration.
async fn server_with_config() -> ServerProcess {
    let builder = ServerBuilder::new().fake_worlds(&["alpha/aria"]);
    let config = builder.dir().join("config");
    std::fs::create_dir(&config).unwrap();
    builder.env("MU_CONFIG", Some(config)).start().await
}

/// A relay in front of `server` that forwards no byte.
fn stalled_relay(server: &ServerProcess) -> Relay {
    let relay = Relay::before(server);
    relay.stall();
    relay
}

// The client library finds a listed world by its name

#[tokio::test]
async fn a_listed_name() {
    let server = server().await;
    let client = server.client();
    let found = client.world_named("alpha/aria").await.unwrap();
    let listed = client.list_worlds().await.unwrap();
    assert_eq!(
        found.map(|world| (world.id().to_string(), world.name().to_owned())),
        Some((listed[0].id.clone(), "alpha/aria".to_owned()))
    );
}

#[tokio::test]
async fn a_name_with_another_case() {
    let server = server().await;
    let found = server.client().world_named("alpha/Aria").await;
    assert_eq!(found, Ok(None));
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
    let send = Sends::new()
        .add(&unlisted("alpha/aria"), ["one".to_owned()])
        .unwrap();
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
    let names: Vec<&str> = worlds.iter().map(|world| world.name.as_str()).collect();
    assert_eq!(
        (names, opens.load(Ordering::SeqCst)),
        (vec!["alpha/aria"], 1)
    );
}

/// The lock that runs the tests of the telemetry one at a time. tracing builds the interest of
/// each callsite for the whole process from each subscriber that is alive.
static SERIAL: Mutex<()> = Mutex::new(());

/// The providers of the in-memory exporters under the layers of `mu`, and the exporters.
struct Memory {
    providers: Providers,
    spans: InMemorySpanExporter,
    metrics: InMemoryMetricExporter,
}

impl Memory {
    /// Runs `body` on a runtime of its own, with the layers of the export as the default
    /// subscriber of this thread, and gives the memory with its result.
    fn run<T>(body: impl Future<Output = T>) -> (Self, T) {
        let spans = InMemorySpanExporter::default();
        let metrics = InMemoryMetricExporter::default();
        let memory = Self {
            providers: Providers::with_exporters(Some(spans.clone()), Some(metrics.clone()), "mu"),
            spans,
            metrics,
        };
        let result = {
            let _lock = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
            let dispatch =
                Dispatch::new(tracing_subscriber::registry().with(memory.providers.layers()));
            let _default = tracing::dispatcher::set_default(&dispatch);
            let runtime = Builder::new_current_thread().enable_all().build().unwrap();
            runtime.block_on(body)
        };
        (memory, result)
    }

    /// Each span that ended.
    fn spans(&self) -> Vec<SpanData> {
        self.providers.force_flush().unwrap();
        self.spans.get_finished_spans().unwrap()
    }

    /// The value of the point of the sum `name` whose attributes hold `attribute`, in its last
    /// export.
    fn sum(&self, name: &str, attribute: (&str, &str)) -> Option<u64> {
        self.providers.force_flush().unwrap();
        let wanted = KeyValue::new(attribute.0.to_owned(), attribute.1.to_owned());
        let exports = self.metrics.get_finished_metrics().unwrap();
        let metric = exports
            .iter()
            .flat_map(ResourceMetrics::scope_metrics)
            .flat_map(ScopeMetrics::metrics)
            .filter(|metric| metric.name() == name)
            .last()?;
        let AggregatedMetrics::U64(MetricData::Sum(sum)) = metric.data() else {
            panic!("{name} is not a sum of u64: {:?}", metric.data());
        };
        sum.data_points()
            .find(|point| point.attributes().any(|pair| *pair == wanted))
            .map(SumDataPoint::value)
    }

    /// The count of the values of the histogram `name`, in its last export.
    fn values(&self, name: &str) -> u64 {
        self.providers.force_flush().unwrap();
        let exports = self.metrics.get_finished_metrics().unwrap();
        let metric = exports
            .iter()
            .flat_map(ResourceMetrics::scope_metrics)
            .flat_map(ScopeMetrics::metrics)
            .filter(|metric| metric.name() == name)
            .last()
            .unwrap_or_else(|| panic!("no metric {name}"));
        let AggregatedMetrics::F64(MetricData::Histogram(histogram)) = metric.data() else {
            panic!("{name} is not a histogram of f64: {:?}", metric.data());
        };
        histogram.data_points().map(HistogramDataPoint::count).sum()
    }

    /// The one span named `name`.
    fn span(&self, name: &str) -> SpanData {
        let spans: Vec<SpanData> = self
            .spans()
            .into_iter()
            .filter(|span| span.name == name)
            .collect();
        assert_eq!(spans.len(), 1, "{name}: {spans:?}");
        spans.into_iter().next().unwrap()
    }
}

/// The value of the attribute `key` of `span`, as text.
fn attribute(span: &SpanData, key: &str) -> Option<String> {
    span.attributes
        .iter()
        .find(|pair| pair.key.as_str() == key)
        .map(|pair| pair.value.to_string())
}

/// The status of `span` and its error code, for a failed call.
fn failure_of(span: &SpanData) -> (bool, Option<String>) {
    (
        matches!(span.status, Status::Error { .. }),
        attribute(span, "rpc.connect_rpc.error_code"),
    )
}

#[test]
fn a_report_of_the_presence_makes_no_client_span() {
    let (memory, ()) = Memory::run(async {
        let server = server().await;
        // The client reports, and then leaves, so its call ended.
        support::presence::left(&server.client()).await;
    });
    let names: Vec<String> = memory
        .spans()
        .iter()
        .map(|span| span.name.to_string())
        .collect();
    // The memory holds the spans of this client: the wait listed the devices.
    assert!(
        names.iter().any(|name| name.ends_with("/ListDevices")),
        "{names:?}"
    );
    assert!(
        !names.iter().any(|name| name.contains("ReportPresence")),
        "{names:?}"
    );
}

#[test]
fn a_send_makes_a_client_span() {
    let (memory, (answer, id)) = Memory::run(async {
        let server = server().await;
        server.up("alpha/aria").await;
        let aria = server.named("alpha/aria").await;
        let send = Sends::new().add(&aria, ["one".to_owned()]).unwrap();
        (server.client().send(&send).await, aria.id())
    });
    assert!(matches!(answer, SendAnswer::Taken(_)), "{answer:?}");
    let span = memory.span("mu.v1.PlayService/Send");
    let fields = [
        "mu.world.name",
        "mu.world.id",
        "rpc.system",
        "rpc.service",
        "rpc.method",
    ]
    .map(|key| attribute(&span, key));
    assert_eq!(
        (span.span_kind, fields),
        (
            SpanKind::Client,
            [
                Some("alpha/aria".to_owned()),
                Some(id.to_string()),
                Some("connect_rpc".to_owned()),
                Some("mu.v1.PlayService".to_owned()),
                Some("Send".to_owned())
            ]
        )
    );
}

#[test]
fn a_refused_call_marks_its_span() {
    let (memory, error) = Memory::run(async {
        let server = server().await;
        let connect = server.client().connect(&unlisted("zeta/zed")).await;
        connect.unwrap_err()
    });
    assert_eq!(error.code_name(), "not_found", "{error}");
    let span = memory.span("mu.v1.PlayService/Connect");
    assert_eq!(failure_of(&span), (true, Some("not_found".to_owned())));
}

#[test]
fn a_refused_stream_marks_its_span() {
    let (memory, answer) = Memory::run(async {
        let server = ServerBuilder::new()
            .arg("--journal-kind")
            .arg("memory")
            .start()
            .await;
        let mut backup = server.client().backup_journal().await.unwrap();
        backup.next().await
    });
    assert_eq!(
        answer.unwrap_err().code_name(),
        "failed_precondition",
        "the server has no journal file"
    );
    let span = memory.span("mu.v1.ServerService/BackupJournal");
    assert_eq!(
        failure_of(&span),
        (true, Some("failed_precondition".to_owned()))
    );
}

#[test]
fn a_call_with_no_answer_marks_its_span() {
    let (memory, error) = Memory::run(async {
        let server = server().await;
        let relay = stalled_relay(&server);
        let client = PortalClient::unix(relay.socket()).with_limit(SHORT_LIMIT);
        client.list_worlds().await.unwrap_err()
    });
    assert_eq!(error, ClientError::NoAnswer { limit: SHORT_LIMIT });
    let span = memory.span("mu.v1.ViewService/ListWorlds");
    assert_eq!(
        failure_of(&span),
        (true, Some("deadline_exceeded".to_owned()))
    );
}

#[test]
fn a_span_holds_no_text() {
    let (memory, answer) = Memory::run(async {
        let server = server().await;
        let send = Sends::new()
            .add(&unlisted("zeta/zed"), ["secret words".to_owned()])
            .unwrap();
        server.client().send(&send).await
    });
    let SendAnswer::Refused(error) = answer else {
        panic!("the server took the send: {answer:?}");
    };
    let message = error.message().to_owned();
    assert!(!message.is_empty(), "{error:?}");
    let spans = memory.spans();
    let texts: Vec<String> = spans
        .iter()
        .flat_map(|span| {
            let status = match &span.status {
                Status::Error { description } => description.to_string(),
                _ => String::new(),
            };
            span.attributes
                .iter()
                .map(|pair| pair.value.to_string())
                .chain(span.events.iter().map(|event| format!("{event:?}")))
                .chain([span.name.to_string(), status])
        })
        .collect();
    let leaks: Vec<&String> = texts
        .iter()
        .filter(|text| text.contains("secret words") || text.contains(&message))
        .collect();
    assert_eq!((spans.is_empty(), leaks), (false, Vec::<&String>::new()));
}

#[test]
fn an_open_makes_a_span() {
    let (memory, worlds) = Memory::run(async {
        let server = server().await;
        PortalClient::unix(server.socket())
            .list_worlds()
            .await
            .unwrap()
    });
    assert_eq!(worlds.len(), 1);
    let span = memory.span("transport.open");
    assert_eq!(
        (attribute(&span, "mu.transport"), &span.status),
        (Some("unix".to_owned()), &Status::Unset)
    );
}

#[test]
fn a_failed_open_marks_its_span() {
    let (memory, ()) = Memory::run(async {
        let socket = std::env::temp_dir().join("mu-client-no-socket/missing.sock");
        PortalClient::over(UnixTransport::new(socket))
            .list_worlds()
            .await
            .unwrap_err();
    });
    let span = memory.span("transport.open");
    assert!(matches!(span.status, Status::Error { .. }), "{span:?}");
}

/// Reads `events` to the first item that `check` accepts.
async fn read_to(
    events: &mut (impl futures::Stream<Item = ClientEvent> + Unpin),
    what: &str,
    check: impl Fn(&ClientEvent) -> bool,
) -> ClientEvent {
    wait_until(BOUND, what, async {
        loop {
            let item = events.next().await.expect("the stream has no end");
            if check(&item) {
                return item;
            }
        }
    })
    .await
}

fn reset(item: &ClientEvent) -> bool {
    matches!(item, ClientEvent::Reset { .. })
}

fn lost(item: &ClientEvent) -> bool {
    matches!(item, ClientEvent::Lost(_))
}

#[test]
fn a_lost_stream_is_counted() {
    let (memory, lost_item) = Memory::run(async {
        let server = server().await;
        let relay = Relay::before(&server);
        let mut events = Box::pin(PortalClient::unix(relay.socket()).events(None));
        read_to(&mut events, "the first reset", reset).await;
        assert!(relay.cut() >= 1, "no connection to cut");
        read_to(&mut events, "the loss", lost).await
    });
    assert!(
        matches!(lost_item, ClientEvent::Lost(LostCause::Failed(_))),
        "{lost_item:?}"
    );
    assert_eq!(
        memory.sum("mu.client.stream.losses", ("mu.stream.end", "failed")),
        Some(1)
    );
}

/// Serves `Subscribe` alone on `socket`: the first stream gives a `Hello` and then an error, the
/// next `refusals` calls get an error, and each later stream gives the same `Hello` and stays open.
fn refusing_server(socket: &Path, refusals: usize) -> JoinHandle<std::io::Result<()>> {
    let calls = AtomicUsize::new(0);
    let handler = streaming_handler_fn(move |_: RequestContext, _: SubscribeRequest| {
        let call = calls.fetch_add(1, Ordering::SeqCst);
        let hello = Ok(SubscribeResponse {
            message: Some(
                Hello {
                    journal_id: "01ARZ3NDEKTSV4RRFFQ69G5FAV".to_owned(),
                    ..Default::default()
                }
                .into(),
            ),
            ..Default::default()
        });
        let failure = ConnectError::unavailable("the journal failed");
        ready(match call {
            0 => Response::stream_ok(stream::iter([hello, Err(failure)]).boxed()),
            _ if call <= refusals => Err(failure),
            _ => Response::stream_ok(stream::iter([hello]).chain(stream::pending()).boxed()),
        })
    });
    let router = Router::new().route_server_stream(VIEW_SERVICE_SERVICE_NAME, "Subscribe", handler);
    let listener = UnixListener::bind(socket).unwrap();
    tokio::spawn(axum::serve(listener, router.into_axum_router()).into_future())
}

#[test]
fn a_server_that_refuses_the_stream_reports_one_loss() {
    let (memory, seen) = Memory::run(async {
        let dir = private_tempdir();
        let socket = dir.path().join("s.sock");
        let serving = refusing_server(&socket, 3);
        let mut events = Box::pin(PortalClient::unix(&socket).events(None));
        let mut seen = Vec::new();
        wait_until(BOUND, "the resume", async {
            while !matches!(seen.last(), Some(ClientEvent::Resumed { .. })) {
                seen.push(events.next().await.expect("the stream has no end"));
            }
        })
        .await;
        serving.abort();
        seen
    });
    assert!(
        matches!(
            seen.as_slice(),
            [
                ClientEvent::Reset { .. },
                ClientEvent::Lost(LostCause::Failed(_)),
                ClientEvent::Resumed { .. }
            ]
        ),
        "{seen:?}"
    );
    assert_eq!(
        memory.sum("mu.client.stream.losses", ("mu.stream.end", "failed")),
        Some(1)
    );
}

#[test]
fn a_change_of_the_streams_counts_no_loss() {
    let (memory, ()) = Memory::run(async {
        let game = ScriptedGame::new(Script::new().send("Bob beeps you.\r\n"));
        let listening = game.listen().await.unwrap();
        let config = ConfigDir::tcp_world(listening.addr().port(), "autoconnect = true\n");
        let builder = ServerBuilder::new().arg("--config").arg(config.path());
        let server = builder.start().await;
        let mut events = Box::pin(server.client().events(None));
        let is_beep = |item: &ClientEvent| matches!(item, ClientEvent::Event(event) if event.text == "Bob beeps you.");
        read_to(&mut events, "the line", is_beep).await;
        let beep = rule("beep", "pattern = 'beeps you'\nstream = \"pages\"");
        std::fs::write(config.path().join("global.toml"), beep).unwrap();
        succeeded(&reload(server.socket()).await);
        read_to(&mut events, "the second reset", reset).await;
        read_to(&mut events, "the line again", is_beep).await;
    });
    let losses = |end| memory.sum("mu.client.stream.losses", ("mu.stream.end", end));
    assert_eq!((losses("ended"), losses("failed")), (None, None));
}

#[test]
fn a_clean_end_is_counted() {
    let (memory, lost_item) = Memory::run(async {
        let mut server = server().await;
        let mut events = Box::pin(server.client().events(None));
        read_to(&mut events, "the first reset", reset).await;
        server.signal(Signal::TERM);
        let item = read_to(&mut events, "the loss", lost).await;
        server.wait_exit().await;
        item
    });
    assert_eq!(lost_item, ClientEvent::Lost(LostCause::Ended));
    assert_eq!(
        memory.sum("mu.client.stream.losses", ("mu.stream.end", "ended")),
        Some(1)
    );
}

#[test]
fn a_call_with_no_answer_is_counted() {
    let (memory, error) = Memory::run(async {
        let server = server().await;
        let relay = stalled_relay(&server);
        let client = PortalClient::unix(relay.socket()).with_limit(SHORT_LIMIT);
        client.list_worlds().await.unwrap_err()
    });
    assert_eq!(error, ClientError::NoAnswer { limit: SHORT_LIMIT });
    assert_eq!(
        memory.sum("mu.client.calls.no_answer", ("rpc.method", "ListWorlds")),
        Some(1)
    );
}

#[test]
fn a_change_is_counted() {
    let (memory, changes) = Memory::run(async {
        let server = server().await;
        let relay = stalled_relay(&server);
        let (core, mut changes) = driven(PortalClient::unix(relay.socket()));
        // The warning is a line of the pane and a part of the state.
        let sent = core.send(
            core.snapshot().seen(),
            "/nosuch".to_owned(),
            SendMode::Whole,
        );
        assert_eq!(sent, Sent::Refused);
        wait_until(BOUND, "two changes", async {
            [changes.recv().await, changes.recv().await]
        })
        .await
    });
    let lines = changes.iter().flatten();
    let lines = lines.filter(|change| matches!(change.what, Changed::Lines(_)));
    assert_eq!(lines.count(), 1, "{changes:?}");
    let count = |kind| memory.sum("mu.client.changes", ("mu.change", kind));
    assert_eq!(
        (
            count("lines"),
            count("parts"),
            memory.values("mu.client.listener.duration")
        ),
        (Some(1), Some(1), 2)
    );
}

#[test]
fn no_metric_holds_a_text() {
    let (memory, ()) = Memory::run(async {
        let server = server().await;
        server.up("alpha/aria").await;
        let (core, mut changes) = driven(server.client());
        // A line of the first load of the journal gives no change of its own, so the send waits
        // for the end of that load. Only an event of the journal gives the time of the connect.
        wait_until(BOUND, "the connected world", async {
            loop {
                let now = core.snapshot();
                let world = &now.worlds[0];
                let read = world.state == WorldStatus::Connected && world.connected_ms.is_some();
                if now.load.is_none() && read {
                    return;
                }
                changes.recv().await.expect("a change");
            }
        })
        .await;
        let sent = core.send(
            core.snapshot().seen(),
            "a secret word".to_owned(),
            SendMode::Whole,
        );
        assert_eq!(sent, Sent::Taken);
        let secret = |lines: &NewLines| lines.lines.iter().any(|line| line.text.contains("secret"));
        wait_until(BOUND, "the line", async {
            loop {
                let change = changes.recv().await.expect("a change");
                if matches!(&change.what, Changed::Lines(new) if secret(new)) {
                    return;
                }
            }
        })
        .await;
    });
    assert!(memory.values("mu.client.listener.duration") > 0);
    let metrics = format!("{:?}", memory.metrics.get_finished_metrics().unwrap());
    assert!(metrics.contains("mu.client.changes"), "{metrics}");
    assert!(!metrics.contains("secret"), "{metrics}");
}

#[test]
fn the_metrics_target_of_the_client_is_the_target_of_the_engine() {
    assert_eq!(mu_client::METRICS_TARGET, mu_core::METRICS_TARGET);
}

#[test]
fn an_added_world_marks_its_span() {
    let (memory, ()) = Memory::run(async {
        let server = server_with_config().await;
        let request = mu_proto::AddWorldRequest {
            world: "beta/bryn".to_owned(),
            host: Some("localhost".to_owned()),
            port: Some(4201),
            ..Default::default()
        };
        let _ = server.client().add_world(request).await;
    });
    let span = memory.span("mu.v1.WorldService/AddWorld");
    assert_eq!(
        attribute(&span, "mu.world.name"),
        Some("beta/bryn".to_owned())
    );
}

#[test]
fn a_renamed_world_marks_its_span_with_the_old_name() {
    let (memory, ()) = Memory::run(async {
        let server = server_with_config().await;
        let aria = server.named("alpha/aria").await;
        let _ = server.client().rename_world(&aria, "alpha/bryn").await;
    });
    let span = memory.span("mu.v1.WorldService/RenameWorld");
    assert_eq!(
        attribute(&span, "mu.world.name"),
        Some("alpha/aria".to_owned())
    );
}

#[test]
fn an_edit_of_a_layout_with_a_world_marks_its_span() {
    let (memory, ()) = Memory::run(async {
        let server = server_with_config().await;
        let request = mu_proto::EditLayoutRequest {
            name: "none".to_owned(),
            world: "alpha/aria".to_owned(),
            ..Default::default()
        };
        let _ = server.client().edit_layout(request).await;
    });
    let span = memory.span("mu.v1.LayoutService/EditLayout");
    assert_eq!(
        attribute(&span, "mu.world.name"),
        Some("alpha/aria".to_owned())
    );
}

#[test]
fn an_edit_of_a_layout_with_no_world_has_no_world_in_its_span() {
    let (memory, ()) = Memory::run(async {
        let server = server_with_config().await;
        let request = mu_proto::EditLayoutRequest {
            name: "none".to_owned(),
            ..Default::default()
        };
        let _ = server.client().edit_layout(request).await;
    });
    let span = memory.span("mu.v1.LayoutService/EditLayout");
    assert_eq!(attribute(&span, "mu.world.name"), None);
}

#[test]
fn a_layout_entry_of_a_world_marks_its_span() {
    let (memory, ()) = Memory::run(async {
        let server = server_with_config().await;
        let client = server.client();
        let _ = client
            .use_layout("default", Some("alpha/aria"), SettingsOf::Device)
            .await;
        let _ = client
            .save_layout(
                "mine",
                mu_proto::Plan::default(),
                None,
                Some(SettingsOf::Device),
                Some("alpha/aria"),
                SaveFrom::default(),
            )
            .await;
    });
    let worlds = ["UseLayout", "SaveLayout"].map(|method| {
        attribute(
            &memory.span(&format!("mu.v1.LayoutService/{method}")),
            "mu.world.name",
        )
    });
    assert_eq!(
        worlds,
        [Some("alpha/aria".to_owned()), Some("alpha/aria".to_owned())]
    );
}

#[test]
fn a_layout_entry_of_a_game_has_no_world_in_its_span() {
    let (memory, ()) = Memory::run(async {
        let server = server_with_config().await;
        let _ = server
            .client()
            .use_layout("default", Some("alpha"), SettingsOf::Device)
            .await;
    });
    let span = memory.span("mu.v1.LayoutService/UseLayout");
    assert_eq!(attribute(&span, "mu.world.name"), None);
}

/// A server like [`server_with_config`] whose configuration directory holds the layout file
/// `mine` of `lines`, and the path of that file.
async fn server_with_layout(lines: &[&str]) -> (ServerProcess, PathBuf) {
    let builder = ServerBuilder::new().fake_worlds(&["alpha/aria"]);
    let config = builder.dir().join("config");
    let file = config.join("clients/layouts/mine.toml");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, support::layout_file(lines)).unwrap();
    (builder.env("MU_CONFIG", Some(config)).start().await, file)
}

/// The plan of `main` and an output `comms` to its right.
const COMMS: [&str; 3] = [
    "output",
    "editor below main",
    "output as comms right of main",
];

#[tokio::test]
async fn the_list_in_a_list_of_layouts() {
    let lines = [&COMMS[..], &["[outputs.comms]", "worlds = [\"alpha/*\"]"]].concat();
    let (server, _) = server_with_layout(&lines).await;
    let reply = server.client().list_layouts().await.unwrap();
    let mine = reply
        .layouts
        .iter()
        .find(|layout| layout.name == "mine")
        .expect("the layout mine");
    assert_eq!(mine.plan.outputs["comms"].worlds, ["alpha/*"]);
}

/// Sends to the layout file `mine` a change of the table `comms` with the list `show` of
/// `pages` when `show` is set, and the list of worlds `worlds`, and gives the file after it.
async fn changed_comms(show: bool, worlds: Option<&[&str]>) -> String {
    use mu_proto::__buffa::oneof::edit_layout_request::Change;
    let lines = [
        &COMMS[..],
        &["[outputs.comms]", "show = [\"chan-*\"]", "worlds = [\"*\"]"],
    ]
    .concat();
    let (server, file) = server_with_layout(&lines).await;
    let list = |texts: &[&str]| mu_proto::PatternList {
        patterns: texts.iter().map(ToString::to_string).collect(),
        ..Default::default()
    };
    let change = mu_proto::OutputChange {
        name: "comms".to_owned(),
        show: show.then(|| list(&["pages"])).into(),
        worlds: worlds.map(list).into(),
        ..Default::default()
    };
    let request = mu_proto::EditLayoutRequest {
        name: "mine".to_owned(),
        change: Some(Change::Output(Box::new(change))),
        ..Default::default()
    };
    server.client().edit_layout(request).await.unwrap();
    std::fs::read_to_string(file).unwrap()
}

#[tokio::test]
async fn an_absent_list_in_a_change() {
    let text = changed_comms(true, None).await;
    assert!(
        text.contains("show = [\"pages\"]") && text.contains("worlds = [\"*\"]"),
        "{text}"
    );
}

#[tokio::test]
async fn an_empty_list_in_a_change() {
    let text = changed_comms(false, Some(&[])).await;
    assert!(
        text.contains("show = [\"chan-*\"]") && !text.contains("worlds"),
        "{text}"
    );
}

#[tokio::test]
async fn the_group_in_a_list_of_layouts() {
    let lines = [
        "output",
        "editor below main",
        "output as pages right of main",
        "[outputs.pages]",
        "group = \"player\"",
    ];
    let (server, _) = server_with_layout(&lines).await;
    let reply = server.client().list_layouts().await.unwrap();
    let mine = reply
        .layouts
        .iter()
        .find(|layout| layout.name == "mine")
        .expect("the layout mine");
    assert_eq!(
        mine.plan.outputs["pages"].group,
        mu_proto::OutputGroup::OUTPUT_GROUP_PLAYER
    );
}

/// Sends to the layout file `mine`, whose output `comms` shows `chan-*` in the group `stream`, a
/// change of the table `comms` with the list `show` of `pages` when `show` is set, and the group
/// `group`. Gives the answer of the call, the file before it and the file after it.
async fn changed_group(
    show: bool,
    group: Option<i32>,
) -> (Result<(), ClientError>, String, String) {
    use mu_proto::__buffa::oneof::edit_layout_request::Change;
    let lines = [
        &COMMS[..],
        &[
            "[outputs.comms]",
            "show = [\"chan-*\"]",
            "group = \"stream\"",
        ],
    ]
    .concat();
    let (server, file) = server_with_layout(&lines).await;
    let before = std::fs::read_to_string(&file).unwrap();
    let change = mu_proto::OutputChange {
        name: "comms".to_owned(),
        show: show
            .then(|| mu_proto::PatternList {
                patterns: vec!["pages".to_owned()],
                ..Default::default()
            })
            .into(),
        group: group
            .map(|number| mu_proto::GroupChange {
                group: number.into(),
                ..Default::default()
            })
            .into(),
        ..Default::default()
    };
    let request = mu_proto::EditLayoutRequest {
        name: "mine".to_owned(),
        change: Some(Change::Output(Box::new(change))),
        ..Default::default()
    };
    let answer = server.client().edit_layout(request).await.map(drop);
    (answer, before, std::fs::read_to_string(file).unwrap())
}

#[tokio::test]
async fn an_absent_group_in_a_change() {
    let (answer, _, text) = changed_group(true, None).await;
    answer.unwrap();
    assert!(
        text.contains("show = [\"pages\"]") && text.contains("group = \"stream\""),
        "{text}"
    );
}

#[tokio::test]
async fn a_group_of_none_in_a_change() {
    let (answer, _, text) = changed_group(false, Some(0)).await;
    answer.unwrap();
    assert!(
        text.contains("show = [\"chan-*\"]") && !text.contains("group"),
        "{text}"
    );
}

#[tokio::test]
async fn an_unknown_group_number_in_a_change() {
    let (answer, before, after) = changed_group(false, Some(9)).await;
    assert!(
        matches!(
            answer,
            Err(ClientError::Refused {
                refusal: Refusal::InvalidArgument,
                ..
            })
        ),
        "{answer:?}"
    );
    assert_eq!(after, before);
}

/// The reply form that `ListWorlds` gives for the configured world `alpha/aria` of the type
/// `tinymux`, whose game adds `extra`.
async fn reply_form_of(extra: &str) -> String {
    let dir = support::ConfigDir::empty()
        .file(
            "games/alpha.toml",
            &format!("{}{extra}", support::BASE_GAME),
        )
        .file("characters/alpha/aria.toml", "");
    let server = ServerBuilder::new()
        .arg("--config")
        .arg(dir.path())
        .start()
        .await;
    let worlds = server.client().list_worlds().await.unwrap();
    worlds
        .into_iter()
        .find(|world| world.name == "alpha/aria")
        .expect("the world alpha/aria")
        .reply_form
}

#[tokio::test]
async fn the_page_form_of_a_configured_world() {
    assert_eq!(reply_form_of("").await, "page {names}={text}");
}

#[tokio::test]
async fn a_game_with_no_page_form() {
    assert_eq!(reply_form_of("[names]\nreply = \"\"\n").await, "");
}
