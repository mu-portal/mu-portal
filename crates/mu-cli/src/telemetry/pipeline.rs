//! The pipeline of the export: the exporters, the providers, the layers and the bounded stop.

use std::panic::{self, AssertUnwindSafe};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use mu_core::METRICS_TARGET;
use opentelemetry::trace::TracerProvider as _;
use opentelemetry_otlp::tonic_types::transport::{Certificate, ClientTlsConfig};
use opentelemetry_otlp::{
    ExporterBuildError, MetricExporter, Protocol as OtlpProtocol, SpanExporter as OtlpSpanExporter,
    WithExportConfig, WithHttpConfig, WithTonicConfig,
};
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::error::OTelSdkResult;
use opentelemetry_sdk::metrics::SdkMeterProvider;
use opentelemetry_sdk::metrics::exporter::PushMetricExporter;
use opentelemetry_sdk::trace::{SdkTracerProvider, SpanExporter};
use tokio::sync::oneshot;
use tracing::Subscriber;
use tracing_subscriber::Layer;
use tracing_subscriber::filter::{LevelFilter, Targets, filter_fn};
use tracing_subscriber::layer::SubscriberExt as _;
use tracing_subscriber::registry::LookupSpan;

use super::{Authorities, Export, Protocol, Signal, SignalKind};

/// The longest wait for the export at the stop. It must not exceed the shutdown timeout of the
/// SDK, which is 5 seconds.
pub const STOP_BOUND: Duration = Duration::from_secs(5);

/// The longest wait for one export request.
const EXPORT_TIMEOUT: Duration = Duration::from_secs(10);

/// The crates whose spans and events reach the span layer. A target matches a crate when it is
/// the crate name or starts with the crate name and `::`.
pub const CRATES: [&str; 6] = [
    "mu_core",
    "mu_server",
    "mu_cli",
    "mu_client",
    "mu_identity",
    "mu_remote",
];

/// The starts of the targets of iroh and of the network crates that only iroh uses. A line of
/// one can hold a key or an address of a device.
const IROH_TARGETS: [&str; 5] = ["iroh", "n0_", "netlink_", "netwatch", "noq"];

/// The stop of one provider.
type Stop = Box<dyn FnOnce() -> OTelSdkResult + Send>;

/// The name of the thread of the telemetry runtime.
const RUNTIME_THREAD: &str = "mu-telemetry";

/// An error of the build of the export. The message holds the text of the inner error, so no
/// variant also exposes it as a source.
#[derive(Debug, thiserror::Error)]
pub enum PipelineError {
    /// An exporter cannot be built. For a refused setting, the text names the setting, never its
    /// value. For an internal failure, it holds the text of the exporter.
    #[error("the export: {0}")]
    Exporter(String),
    /// The HTTP client cannot be built, or a certificate is bad. The message holds each
    /// source of the error, because the text of a reqwest build error names no cause.
    #[error("the export: {}", with_sources(.0))]
    Client(reqwest::Error),
    /// The telemetry runtime or its thread cannot start.
    #[error("the export: {0}")]
    Runtime(std::io::Error),
}

impl From<ExporterBuildError> for PipelineError {
    fn from(error: ExporterBuildError) -> Self {
        Self::Exporter(match error {
            // The text is `<setting>: <reason>`, and the reason can quote the endpoint.
            ExporterBuildError::InvalidConfiguration(text) => match text.split_once(':') {
                Some((setting, _)) => format!("an exporter refused the setting `{setting}`"),
                None => "an exporter refused its configuration".to_owned(),
            },
            ExporterBuildError::InternalFailure(text) => {
                format!("an exporter cannot start: {text}")
            }
        })
    }
}

/// `error` and each of its sources, joined with `: `.
fn with_sources(error: &dyn std::error::Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(error) = source {
        text.push_str(": ");
        text.push_str(&error.to_string());
        source = error.source();
    }
    text
}

impl From<reqwest::Error> for PipelineError {
    fn from(error: reqwest::Error) -> Self {
        Self::Client(error)
    }
}

/// How the exporters of one signal reach the collector.
enum Transport {
    /// The blocking HTTP client.
    Http,
    /// tonic, on the telemetry runtime of this handle.
    Grpc(tokio::runtime::Handle),
}

/// How one stop of a provider ended.
#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    /// The provider flushed and stopped.
    Done,
    /// The provider reported this error.
    Failed(String),
    /// The helper thread cannot start, with this error.
    CannotStart(String),
    /// The helper thread ended without a result.
    Panicked,
    /// The bound passed first, with no error, or the provider reported this error at or after
    /// the bound.
    Late(Option<String>),
}

/// The current-thread tokio runtime of the gRPC exporters, on its own thread.
struct TelemetryRuntime {
    handle: tokio::runtime::Handle,
    stop: oneshot::Sender<()>,
    thread: thread::JoinHandle<()>,
}

impl TelemetryRuntime {
    fn start() -> std::io::Result<Self> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        let handle = runtime.handle().clone();
        let (stop, stopped) = oneshot::channel::<()>();
        let thread = thread::Builder::new()
            .name(RUNTIME_THREAD.to_owned())
            .spawn(move || {
                runtime.block_on(async {
                    let _ = stopped.await;
                });
            })?;
        Ok(Self {
            handle,
            stop,
            thread,
        })
    }
}

/// The providers of the export. Without a signal, a provider is absent. A drop stops the export
/// within [`STOP_BOUND`], and [`Providers::shutdown`] stops it within another bound.
pub struct Providers {
    tracer: Option<SdkTracerProvider>,
    meter: Option<SdkMeterProvider>,
    runtime: Option<TelemetryRuntime>,
}

impl Providers {
    /// No export.
    #[must_use]
    pub fn none() -> Self {
        Self {
            tracer: None,
            meter: None,
            runtime: None,
        }
    }

    /// The providers of `spans` and `metrics`, with the resource of `service_name`.
    #[must_use]
    pub fn with_exporters<S, M>(spans: Option<S>, metrics: Option<M>, service_name: &str) -> Self
    where
        S: SpanExporter + 'static,
        M: PushMetricExporter,
    {
        let resource = Resource::builder()
            .with_service_name(service_name.to_owned())
            .build();
        Self {
            tracer: spans.map(|exporter| {
                SdkTracerProvider::builder()
                    .with_batch_exporter(exporter)
                    .with_resource(resource.clone())
                    .build()
            }),
            meter: metrics.map(|exporter| {
                SdkMeterProvider::builder()
                    .with_periodic_exporter(exporter)
                    .with_resource(resource)
                    .build()
            }),
            runtime: None,
        }
    }

    /// The providers of `export`. The HTTP exporters are built here, so the caller must be
    /// outside a tokio runtime. The gRPC exporters are built in the context of the
    /// `mu-telemetry` runtime, which starts with the first gRPC signal, and their tasks run on
    /// its thread.
    ///
    /// # Errors
    ///
    /// A [`PipelineError`] of an exporter, of the HTTP client or of the runtime.
    pub fn start(export: &Export) -> Result<Self, PipelineError> {
        // The SDK writes the settings that it ignores while it builds an exporter, before the
        // subscriber of the server is installed.
        let stderr = tracing_subscriber::registry().with(stderr_layer());
        tracing::subscriber::with_default(stderr, || Self::build(export))
    }

    fn build(export: &Export) -> Result<Self, PipelineError> {
        let mut runtime = None;
        let authorities = export.authorities();
        let spans = export
            .traces()
            .map(|signal| {
                let transport = transport(signal.protocol(), &mut runtime)?;
                span_exporter(signal, authorities, &transport)
            })
            .transpose()?;
        let metrics = export
            .metrics()
            .map(|signal| {
                let transport = transport(signal.protocol(), &mut runtime)?;
                metric_exporter(signal, authorities, &transport)
            })
            .transpose()?;
        let mut providers = Self::with_exporters(spans, metrics, export.service_name());
        providers.runtime = runtime;
        Ok(providers)
    }

    /// Exports the spans and the metrics that the providers hold now. Only [`Providers::shutdown`]
    /// and the drop stop a provider, so each stop has its bound.
    ///
    /// # Errors
    ///
    /// The first error of a flush.
    pub fn force_flush(&self) -> OTelSdkResult {
        if let Some(tracer) = &self.tracer {
            tracer.force_flush()?;
        }
        if let Some(meter) = &self.meter {
            meter.force_flush()?;
        }
        Ok(())
    }

    /// The two OpenTelemetry layers. The span layer takes the targets of [`CRATES`], and the
    /// metrics layer takes only [`mu_core::METRICS_TARGET`].
    #[must_use]
    pub fn layers<S>(&self) -> Option<Vec<Box<dyn Layer<S> + Send + Sync>>>
    where
        S: Subscriber + for<'span> LookupSpan<'span> + Send + Sync,
    {
        // Only the layers that are present: an absent layer in the stack still enables its
        // targets, and `event_stream` then reads the lag with no metrics layer. No layer at all
        // is `None`, because an empty list turns off every callsite, the stderr lines too.
        let mut layers = Vec::new();
        if let Some(provider) = &self.tracer {
            layers.push(
                tracing_opentelemetry::OpenTelemetryLayer::new(provider.tracer("mu"))
                    .with_filter(filter_fn(|metadata| in_crates(metadata.target())))
                    .boxed(),
            );
        }
        if let Some(provider) = &self.meter {
            layers.push(
                tracing_opentelemetry::MetricsLayer::new(provider.clone())
                    .with_filter(filter_fn(|metadata| metadata.target() == METRICS_TARGET))
                    .boxed(),
            );
        }
        (!layers.is_empty()).then_some(layers)
    }

    /// The subscriber of `mu server`: the stderr lines at `WARN`, and the layers of the export.
    #[must_use]
    pub fn subscriber(&self) -> impl Subscriber + Send + Sync + use<> {
        tracing_subscriber::registry()
            .with(stderr_layer())
            .with(self.layers())
    }

    /// Flushes and stops the two providers at the same time, each on its own helper thread, and
    /// waits at most `bound` for the stops that start. A stop that fails before the bound, cannot
    /// start or panics writes a `WARN` line. A stop that is late, or fails at or after the bound,
    /// is late: one `WARN` line names the late signals, and a late stop that failed also writes
    /// its error. Then it sends the stop to the telemetry runtime, and joins its thread only if
    /// no stop still runs.
    pub fn shutdown(mut self, bound: Duration) {
        self.stop(bound);
    }

    fn stop(&mut self, bound: Duration) {
        let tracer = self.tracer.take();
        let meter = self.meter.take();
        // Each helper thread gets a clone, so a thread that cannot start drops no last reference
        // here: the drop of the last reference stops a provider on this thread, with the wait of
        // the SDK and not within `bound`.
        let mut stops: Vec<(SignalKind, Stop)> = Vec::new();
        if let Some(tracer) = tracer.clone() {
            stops.push((SignalKind::Traces, Box::new(move || tracer.shutdown())));
        }
        if let Some(meter) = meter.clone() {
            stops.push((SignalKind::Metrics, Box::new(move || meter.shutdown())));
        }
        let outcomes = stop_all(stops, bound);
        let mut late = Vec::new();
        for (kind, outcome) in &outcomes {
            let signal = kind.name();
            match outcome {
                Outcome::Done => {}
                Outcome::Failed(error) => {
                    tracing::warn!(signal, %error, "the stop of the export failed");
                }
                Outcome::CannotStart(error) => {
                    tracing::warn!(signal, %error, "the stop of the export cannot start");
                }
                Outcome::Panicked => tracing::warn!(signal, "the stop of the export panicked"),
                Outcome::Late(error) => {
                    late.push(signal);
                    if let Some(error) = error {
                        tracing::warn!(signal, %error, "the late stop of the export failed");
                    }
                }
            }
        }
        if !late.is_empty() {
            tracing::warn!(
                signals = %late.join(", "),
                "the export did not finish within {bound:?}; the rest of the telemetry is lost"
            );
        }
        let cannot_start = |kind: SignalKind| {
            outcomes.iter().any(|(signal, outcome)| {
                *signal == kind && matches!(outcome, Outcome::CannotStart(_))
            })
        };
        // A provider whose stop cannot start is never dropped, so its drop cannot block.
        if cannot_start(SignalKind::Traces) {
            std::mem::forget(tracer);
        }
        if cannot_start(SignalKind::Metrics) {
            std::mem::forget(meter);
        }
        if let Some(runtime) = self.runtime.take() {
            let _ = runtime.stop.send(());
            if !any_running(&outcomes) && runtime.thread.join().is_err() {
                tracing::warn!("the thread of the telemetry runtime panicked");
            }
        }
    }
}

impl Drop for Providers {
    fn drop(&mut self) {
        self.stop(STOP_BOUND);
    }
}

/// Whether a helper thread of `outcomes` still runs its stop: a late stop with no result.
fn any_running(outcomes: &[(SignalKind, Outcome)]) -> bool {
    outcomes
        .iter()
        .any(|(_, outcome)| matches!(outcome, Outcome::Late(None)))
}

/// The body of the helper thread that runs `stop`. It sends one outcome when it runs: a stop that
/// panics gives [`Outcome::Panicked`], and a stop that fails at or after `deadline` gives
/// [`Outcome::Late`]. A body that never runs, because its thread cannot start, sends nothing.
fn helper(
    signal: SignalKind,
    stop: Stop,
    deadline: Instant,
    done: mpsc::Sender<(SignalKind, Outcome)>,
) -> impl FnOnce() + Send + 'static {
    move || {
        let outcome = match panic::catch_unwind(AssertUnwindSafe(stop)) {
            Ok(Ok(())) => Outcome::Done,
            Ok(Err(error)) if Instant::now() >= deadline => Outcome::Late(Some(error.to_string())),
            Ok(Err(error)) => Outcome::Failed(error.to_string()),
            Err(_) => Outcome::Panicked,
        };
        let _ = done.send((signal, outcome));
    }
}

/// Runs each stop on its own helper thread, and waits at most `bound` for the stops that start.
fn stop_all(stops: Vec<(SignalKind, Stop)>, bound: Duration) -> Vec<(SignalKind, Outcome)> {
    let deadline = Instant::now() + bound;
    let (done, finished) = mpsc::channel();
    let mut outcomes = Vec::new();
    let mut pending = Vec::new();
    for (signal, stop) in stops {
        let spawned = thread::Builder::new()
            .name(format!("mu-telemetry-stop-{}", signal.name()))
            .spawn(helper(signal, stop, deadline, done.clone()));
        match spawned {
            Ok(_) => pending.push(signal),
            Err(error) => outcomes.push((signal, Outcome::CannotStart(error.to_string()))),
        }
    }
    // Each helper thread holds the only other sender. Each one sends before it ends, so the
    // channel cannot disconnect while a stop is pending.
    drop(done);
    while !pending.is_empty() {
        match finished.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok((signal, outcome)) => {
                pending.retain(|kind| *kind != signal);
                outcomes.push((signal, outcome));
            }
            Err(RecvTimeoutError::Timeout) => {
                outcomes.extend(
                    pending
                        .drain(..)
                        .map(|signal| (signal, Outcome::Late(None))),
                );
            }
            Err(RecvTimeoutError::Disconnected) => {
                outcomes.extend(pending.drain(..).map(|signal| (signal, Outcome::Panicked)));
            }
        }
    }
    outcomes
}

/// The transport of `protocol`. The first gRPC signal starts the telemetry runtime.
fn transport(
    protocol: Protocol,
    runtime: &mut Option<TelemetryRuntime>,
) -> Result<Transport, PipelineError> {
    Ok(match protocol {
        Protocol::HttpProtobuf => Transport::Http,
        Protocol::Grpc => {
            let runtime = match runtime {
                Some(runtime) => runtime,
                None => runtime.insert(TelemetryRuntime::start().map_err(PipelineError::Runtime)?),
            };
            Transport::Grpc(runtime.handle.clone())
        }
    })
}

/// The lines at `WARN` and above, to stderr, with no line of [`IROH_TARGETS`].
fn stderr_layer<S>() -> impl Layer<S> + Send + Sync
where
    S: Subscriber + for<'span> LookupSpan<'span>,
{
    tracing_subscriber::fmt::layer()
        .with_writer(std::io::stderr)
        .with_filter(stderr_filter())
}

fn stderr_filter() -> Targets {
    Targets::new()
        .with_default(LevelFilter::WARN)
        .with_targets(IROH_TARGETS.map(|target| (target, LevelFilter::OFF)))
}

/// Whether `target` is one of [`CRATES`] or a module of one.
fn in_crates(target: &str) -> bool {
    CRATES.iter().any(|name| {
        target
            .strip_prefix(name)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
    })
}

fn http_client(authorities: &Authorities) -> Result<reqwest::blocking::Client, PipelineError> {
    let certificates = authorities
        .certificates()
        .iter()
        .map(|der| reqwest::Certificate::from_der(der))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(reqwest::blocking::Client::builder()
        .timeout(EXPORT_TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .tls_certs_merge(certificates)
        .build()?)
}

fn tls_config(authorities: &Authorities) -> ClientTlsConfig {
    let config = ClientTlsConfig::new().with_native_roots();
    if authorities.pem().is_empty() {
        config
    } else {
        config.ca_certificate(Certificate::from_pem(authorities.pem()))
    }
}

/// `builder` set for gRPC to the endpoint of `signal`, with TLS for `https`.
fn grpc<B: WithExportConfig + WithTonicConfig>(
    builder: B,
    signal: &Signal,
    authorities: &Authorities,
) -> B {
    let builder = builder
        .with_protocol(OtlpProtocol::Grpc)
        .with_timeout(EXPORT_TIMEOUT)
        .with_endpoint(signal.endpoint());
    if signal.is_https() {
        builder.with_tls_config(tls_config(authorities))
    } else {
        builder
    }
}

/// `builder` set for HTTP to the endpoint of `signal`. The timeout in code keeps the timeout
/// variables of OpenTelemetry from setting the retry deadline.
fn http<B: WithExportConfig + WithHttpConfig>(
    builder: B,
    signal: &Signal,
    authorities: &Authorities,
) -> Result<B, PipelineError> {
    Ok(builder
        .with_http_client(http_client(authorities)?)
        .with_protocol(OtlpProtocol::HttpBinary)
        .with_timeout(EXPORT_TIMEOUT)
        .with_endpoint(signal.endpoint()))
}

fn span_exporter(
    signal: &Signal,
    authorities: &Authorities,
    transport: &Transport,
) -> Result<OtlpSpanExporter, PipelineError> {
    let builder = OtlpSpanExporter::builder();
    Ok(match transport {
        Transport::Grpc(runtime) => {
            let _entered = runtime.enter();
            grpc(builder.with_tonic(), signal, authorities).build()?
        }
        Transport::Http => http(builder.with_http(), signal, authorities)?.build()?,
    })
}

fn metric_exporter(
    signal: &Signal,
    authorities: &Authorities,
    transport: &Transport,
) -> Result<MetricExporter, PipelineError> {
    let builder = MetricExporter::builder();
    Ok(match transport {
        Transport::Grpc(runtime) => {
            let _entered = runtime.enter();
            grpc(builder.with_tonic(), signal, authorities).build()?
        }
        Transport::Http => http(builder.with_http(), signal, authorities)?.build()?,
    })
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use opentelemetry_sdk::error::OTelSdkError;

    use super::*;

    /// A bound that no stop in these tests reaches unless the wait is wrong.
    const LONG: Duration = Duration::from_secs(60);

    /// The providers of an export to `127.0.0.1` with the protocols of the two signals.
    fn started(traces: &str, metrics: &str) -> Providers {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let export = super::super::tests::on(
            &[
                (super::super::ENDPOINT, "http://127.0.0.1:4318"),
                (super::super::TRACES_PROTOCOL, traces),
                (super::super::METRICS_PROTOCOL, metrics),
            ],
            None,
        );
        Providers::start(&export).unwrap()
    }

    #[test]
    fn stderr_gets_no_line_of_iroh() {
        let filter = stderr_filter();
        for (target, is_shown) in [
            ("mu_server::devices", true),
            ("hyper_util::client", true),
            ("iroh::socket", false),
            ("iroh_relay::client", false),
            ("noq_proto::connection", false),
            ("netwatch::netmon", false),
            ("netlink_proto::connection", false),
            ("n0_dns_resolver", false),
        ] {
            let shows = filter.would_enable(target, &tracing::Level::ERROR);
            assert_eq!(shows, is_shown, "{target}");
        }
        assert!(!filter.would_enable("mu_server", &tracing::Level::INFO));
    }

    #[test]
    fn http_export_starts_no_runtime() {
        assert!(started("http/protobuf", "http/protobuf").runtime.is_none());
    }

    #[test]
    fn grpc_signal_starts_the_runtime() {
        assert!(started("grpc", "http/protobuf").runtime.is_some());
        assert!(started("http/protobuf", "grpc").runtime.is_some());
        assert!(started("grpc", "grpc").runtime.is_some());
    }

    fn stop(result: OTelSdkResult) -> Stop {
        Box::new(move || result)
    }

    #[test]
    fn done_and_failed_stops_are_reported() {
        let outcomes = stop_all(
            vec![
                (SignalKind::Traces, stop(Ok(()))),
                (
                    SignalKind::Metrics,
                    stop(Err(OTelSdkError::InternalFailure("x".into()))),
                ),
            ],
            LONG,
        );
        assert!(
            outcomes.contains(&(SignalKind::Traces, Outcome::Done)),
            "{outcomes:?}"
        );
        assert!(
            outcomes
                .iter()
                .any(|(signal, outcome)| *signal == SignalKind::Metrics
                    && matches!(outcome, Outcome::Failed(_))),
            "{outcomes:?}"
        );
    }

    #[test]
    fn panicked_stop_is_reported_without_the_bound() {
        let outcomes = stop_all(
            vec![
                (
                    SignalKind::Traces,
                    Box::new(|| panic!("a stop that panics")),
                ),
                (SignalKind::Metrics, stop(Ok(()))),
            ],
            LONG,
        );
        assert!(
            outcomes.contains(&(SignalKind::Traces, Outcome::Panicked)),
            "{outcomes:?}"
        );
        assert!(
            outcomes.contains(&(SignalKind::Metrics, Outcome::Done)),
            "{outcomes:?}"
        );
    }

    #[test]
    fn helper_that_panics_is_panicked() {
        let (done, finished) = mpsc::channel();
        let stop: Stop = Box::new(|| panic!("a stop that panics"));
        helper(SignalKind::Traces, stop, Instant::now() + LONG, done)();
        assert_eq!(
            finished.try_iter().collect::<Vec<_>>(),
            vec![(SignalKind::Traces, Outcome::Panicked)]
        );
    }

    #[test]
    fn helper_sends_one_outcome() {
        let (done, finished) = mpsc::channel();
        helper(
            SignalKind::Metrics,
            Box::new(|| Ok(())),
            Instant::now() + LONG,
            done,
        )();
        assert_eq!(
            finished.try_iter().collect::<Vec<_>>(),
            vec![(SignalKind::Metrics, Outcome::Done)]
        );
    }

    #[test]
    fn helper_that_never_runs_sends_nothing() {
        let (done, finished) = mpsc::channel();
        drop(helper(
            SignalKind::Metrics,
            Box::new(|| Ok(())),
            Instant::now() + LONG,
            done,
        ));
        assert_eq!(finished.try_recv(), Err(mpsc::TryRecvError::Disconnected));
    }

    #[test]
    fn late_stop_is_named() {
        let (open, gate) = mpsc::channel::<()>();
        let outcomes = stop_all(
            vec![(
                SignalKind::Metrics,
                Box::new(move || {
                    let _ = gate.recv();
                    Ok(())
                }),
            )],
            Duration::ZERO,
        );
        drop(open);
        assert_eq!(outcomes, vec![(SignalKind::Metrics, Outcome::Late(None))]);
    }

    #[test]
    fn failure_after_the_bound_is_late_with_its_text() {
        let (done, finished) = mpsc::channel();
        let stop = stop(Err(OTelSdkError::InternalFailure("x".into())));
        helper(SignalKind::Traces, stop, Instant::now(), done)();
        assert_eq!(
            finished.try_iter().collect::<Vec<_>>(),
            vec![(
                SignalKind::Traces,
                Outcome::Late(Some("Operation failed: x".to_owned()))
            )]
        );
    }

    #[test]
    fn stop_that_returned_late_is_not_running() {
        let outcomes = [
            (SignalKind::Traces, Outcome::Late(Some("x".to_owned()))),
            (SignalKind::Metrics, Outcome::Done),
        ];
        assert!(!any_running(&outcomes));
    }

    #[test]
    fn stop_with_no_result_is_running() {
        let outcomes = [
            (SignalKind::Traces, Outcome::Late(None)),
            (SignalKind::Metrics, Outcome::Done),
        ];
        assert!(any_running(&outcomes));
    }

    #[test]
    fn message_holds_each_source() {
        #[derive(Debug, thiserror::Error)]
        #[error("no client")]
        struct Outer(#[source] Inner);
        #[derive(Debug, thiserror::Error)]
        #[error("bad certificate")]
        struct Inner;
        assert_eq!(with_sources(&Outer(Inner)), "no client: bad certificate");
    }

    #[test]
    fn exporter_error_names_the_setting_and_not_the_value() {
        let error = PipelineError::from(ExporterBuildError::InvalidConfiguration(
            "endpoint: invalid endpoint 'http://u:hunter2@h': bad".to_owned(),
        ))
        .to_string();
        assert!(error.contains("`endpoint`"), "{error}");
        assert!(!error.contains("hunter2"), "{error}");
    }
}
