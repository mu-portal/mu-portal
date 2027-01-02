//! The scenarios of the telemetry capability, run on the built binary.

use std::process::{Command, ExitStatus, Output};

use connectrpc::ErrorCode;
use mu_client::{ClientError, ConfigScope, Refusal};
use mu_fake_server::{Script, ScriptedGame};
use mu_proto::__buffa::oneof::new_login::Password as LoginPassword;
use mu_proto::{EventKind, LineKind, SearchLinesRequest};
use opentelemetry_proto::tonic::common::v1::KeyValue;
use opentelemetry_proto::tonic::common::v1::any_value::Value;
use opentelemetry_proto::tonic::metrics::v1::metric::Data;
use opentelemetry_proto::tonic::metrics::v1::number_data_point::Value as Number;
use opentelemetry_proto::tonic::metrics::v1::{Metric, NumberDataPoint};
use opentelemetry_proto::tonic::resource::v1::Resource;
use opentelemetry_proto::tonic::trace::v1::Span;
use opentelemetry_proto::tonic::trace::v1::status::StatusCode;
use rustix::process::Signal;

use collector::{Collector, METRICS_EXPORT, Mode, TRACE_EXPORT};
use support::pairing::{Device, NO_RELAYS, host_with, paired_with};
use support::presence::{attach_host, attach_surface};
use support::process::{
    BOUND, PW, Raw, SERVING, ServerBuilder, ServerProcess, Session, UNLISTED_ID, named, refusal,
    unlisted, wait_until,
};
use support::{BASE_GAME, ConfigDir, fails_naming, stderr};

mod support;

use support::SendText as _;

#[path = "support/collector.rs"]
mod collector;

// The variables of the export.
const ENDPOINT: &str = "OTEL_EXPORTER_OTLP_ENDPOINT";
const TRACES_ENDPOINT: &str = "OTEL_EXPORTER_OTLP_TRACES_ENDPOINT";
const METRICS_ENDPOINT: &str = "OTEL_EXPORTER_OTLP_METRICS_ENDPOINT";
const PROTOCOL: &str = "OTEL_EXPORTER_OTLP_PROTOCOL";
const METRICS_PROTOCOL: &str = "OTEL_EXPORTER_OTLP_METRICS_PROTOCOL";
const CERTIFICATE: &str = "OTEL_EXPORTER_OTLP_CERTIFICATE";
const SDK_DISABLED: &str = "OTEL_SDK_DISABLED";
const SERVICE_NAME: &str = "OTEL_SERVICE_NAME";

/// The text of the line that a stop past the bound writes.
const LATE_STOP: &str = "did not finish within";

/// The text of the line that a failed stop writes.
const FAILED_STOP: &str = "the stop of the export failed";

/// A server with the fake world `alpha/aria`, and its configuration directory.
struct Setup {
    builder: ServerBuilder,
    config: ConfigDir,
}

impl Setup {
    /// A server whose `server.toml` holds `[telemetry]` with `lines`. No lines means no file.
    fn new(lines: &[String]) -> Self {
        Self::with_password_variable(lines, "PW_0")
    }

    /// A server like [`Setup::new`], whose fake world `alpha/aria` reads [`PW`] from `variable`.
    fn with_password_variable(lines: &[String], variable: &str) -> Self {
        let config = if lines.is_empty() {
            ConfigDir::empty()
        } else {
            ConfigDir::empty().file(
                "server.toml",
                &format!("[telemetry]\n{}\n", lines.join("\n")),
            )
        };
        let builder = ServerBuilder::new()
            .env("MU_CONFIG", Some(config.path()))
            .fake_world("alpha/aria", variable, PW);
        Self { builder, config }
    }

    /// A server whose `server.toml` names `url`.
    fn endpoint(url: &str) -> Self {
        Self::new(&[format!("endpoint = \"{url}\"")])
    }

    fn env(mut self, name: &str, value: &str) -> Self {
        self.builder = self.builder.env(name, Some(value));
        self
    }

    /// Writes `text` to the file at `path` in the configuration directory.
    fn file(mut self, path: &str, text: &str) -> Self {
        self.config = self.config.file(path, text);
        self
    }

    /// Starts the server, sends one line to `alpha/aria`, and stops it with SIGTERM.
    async fn one_send(self) -> Run {
        self.run(&["hello"]).await
    }

    /// Starts the server and waits until `alpha/aria` takes a line. The greeting alone does not
    /// prove that, because a journal file can hold the greeting of an earlier server.
    async fn start(self) -> Session {
        self.start_with_config().await.0
    }

    /// Starts the server as [`Setup::start`] does, and gives the configuration directory too.
    /// A test whose server writes to that directory keeps it until the server stopped.
    async fn start_with_config(self) -> (Session, ConfigDir) {
        let mut session = Session::start(self.builder).await;
        session.welcome("alpha/aria").await;
        session.server.up("alpha/aria").await;
        (session, self.config)
    }

    /// Starts the server, sends each of `lines` to `alpha/aria`, and stops it with SIGTERM.
    async fn run(self, lines: &[&str]) -> Run {
        let session = self.start().await;
        for line in lines {
            session.client.send_text("alpha/aria", line).await.unwrap();
        }
        stop(session.server).await
    }

    /// Runs the server to its exit, for a server that refuses to start.
    async fn output(self) -> Output {
        let _config = self.config;
        self.builder.output().await
    }
}

/// The end of a server: its exit status and its stderr.
struct Run {
    status: ExitStatus,
    stderr: Vec<String>,
}

async fn stop(mut server: support::process::ServerProcess) -> Run {
    server.signal(Signal::TERM);
    let status = server.wait_exit().await;
    server.wait_stderr(|_| false).await;
    Run {
        status,
        stderr: server.stderr(),
    }
}

/// Each span that `collector` got.
fn spans(collector: &Collector) -> Vec<Span> {
    collector
        .traces()
        .into_iter()
        .flat_map(|request| request.resource_spans)
        .flat_map(|spans| spans.scope_spans)
        .flat_map(|scope| scope.spans)
        .collect()
}

/// The spans named `name` that `collector` got.
fn spans_named(collector: &Collector, name: &str) -> Vec<Span> {
    spans(collector)
        .into_iter()
        .filter(|span| span.name == name)
        .collect()
}

/// The one span named `name` that `collector` got.
#[track_caller]
fn one_span(collector: &Collector, name: &str) -> Span {
    let mut found = spans_named(collector, name);
    let names: Vec<_> = spans(collector).into_iter().map(|span| span.name).collect();
    assert_eq!(found.len(), 1, "spans named {name}: {names:?}");
    found.remove(0)
}

/// The text form of the attribute `key` of `span`.
fn attribute(span: &Span, key: &str) -> Option<String> {
    attribute_of(&span.attributes, key)
}

/// The text form of the attribute `key` in `attributes`.
fn attribute_of(attributes: &[KeyValue], key: &str) -> Option<String> {
    let value = attributes
        .iter()
        .find(|attribute| attribute.key == key)?
        .value
        .as_ref()?
        .value
        .as_ref()?;
    Some(match value {
        Value::StringValue(text) => text.clone(),
        Value::IntValue(number) => number.to_string(),
        Value::BoolValue(flag) => flag.to_string(),
        other => format!("{other:?}"),
    })
}

/// The metric `name` of the last export that holds it.
fn last_metric(collector: &Collector, name: &str) -> Option<Metric> {
    collector
        .metrics()
        .into_iter()
        .flat_map(|request| request.resource_metrics)
        .flat_map(|metrics| metrics.scope_metrics)
        .flat_map(|scope| scope.metrics)
        .rfind(|metric| metric.name == name)
}

/// The last value of `mu.world.state` for `alpha/aria` in the state `name`.
fn world_state(collector: &Collector, name: &str) -> Option<f64> {
    last_value(
        collector,
        "mu.world.state",
        &[
            ("mu.world.name", "alpha/aria"),
            ("mu.world.state.name", name),
        ],
    )
}

/// The value of the point of the sum or gauge `name`, in its last export, whose attributes
/// hold each pair of `attributes`.
fn last_value(collector: &Collector, name: &str, attributes: &[(&str, &str)]) -> Option<f64> {
    let points: Vec<NumberDataPoint> = match last_metric(collector, name)?.data? {
        Data::Sum(sum) => sum.data_points,
        Data::Gauge(gauge) => gauge.data_points,
        other => panic!("{name} is not a sum or a gauge: {other:?}"),
    };
    let point = points.into_iter().find(|point| {
        attributes
            .iter()
            .all(|(key, value)| attribute_of(&point.attributes, key).as_deref() == Some(value))
    })?;
    #[expect(clippy::cast_precision_loss, reason = "the counts of a test are small")]
    match point.value? {
        Number::AsInt(value) => Some(value as f64),
        Number::AsDouble(value) => Some(value),
    }
}

/// The value of `service.name` in `resource`.
fn service_name(resource: Option<&Resource>) -> Option<String> {
    resource?
        .attributes
        .iter()
        .find(|attribute| attribute.key == "service.name")
        .and_then(
            |attribute| match attribute.value.as_ref()?.value.as_ref()? {
                Value::StringValue(name) => Some(name.clone()),
                _ => None,
            },
        )
}

/// The service names of each export that `collector` got.
fn service_names(collector: &Collector) -> Vec<Option<String>> {
    let traces = collector.traces().into_iter().flat_map(|request| {
        request
            .resource_spans
            .into_iter()
            .map(|spans| service_name(spans.resource.as_ref()))
    });
    let metrics = collector.metrics().into_iter().flat_map(|request| {
        request
            .resource_metrics
            .into_iter()
            .map(|metrics| service_name(metrics.resource.as_ref()))
    });
    traces.chain(metrics).collect()
}

/// A server with `server.toml` set to `text`, run to its exit.
async fn refused_with_file(text: &str) -> Output {
    let config = ConfigDir::empty().file("server.toml", text);
    ServerBuilder::new()
        .env("MU_CONFIG", Some(config.path()))
        .output()
        .await
}

/// Set in the child test process of `helper_removes_the_otel_variables`.
const PROBE: &str = "MU_TEST_OTEL_PROBE";

/// Runs itself again as a child with the variable set, so the test sets no variable in its own
/// process. The child starts a process with the test environment, and checks that the process
/// does not see the variable.
#[test]
fn helper_removes_the_otel_variables() {
    if std::env::var_os(PROBE).is_some() {
        let mut command = Command::new("env");
        support::apply_test_env(&mut command);
        let output = command.output().expect("env runs");
        let seen = support::stdout(&output);
        assert!(output.status.success());
        assert!(!seen.contains("OTEL_EXPORTER_OTLP_COMPRESSION"), "{seen}");
        return;
    }
    let output = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "helper_removes_the_otel_variables",
            "--nocapture",
        ])
        .env(PROBE, "1")
        .env("OTEL_EXPORTER_OTLP_COMPRESSION", "gzip")
        .output()
        .expect("the test binary runs");
    assert!(output.status.success(), "{}", support::stdout(&output));
    assert!(support::stdout(&output).contains("1 passed"));
}

#[tokio::test]
async fn unknown_field_in_server_toml() {
    let output = refused_with_file("[telemetry]\nendpont = \"http://127.0.0.1:4318\"\n").await;
    fails_naming(&output, &["server.toml", "telemetry.endpont"]);
}

#[tokio::test]
async fn unknown_table_in_server_toml() {
    let output = refused_with_file("[logging]\nlevel = \"debug\"\n").await;
    fails_naming(&output, &["server.toml", "logging"]);
}

#[tokio::test]
async fn value_of_the_wrong_type() {
    let output = refused_with_file("[telemetry]\nendpoint = 4318\n").await;
    fails_naming(&output, &["server.toml", "telemetry.endpoint"]);
}

#[tokio::test]
async fn endpoint_that_is_not_a_url() {
    let output = refused_with_file("[telemetry]\nendpoint = \"not a url\"\n").await;
    fails_naming(&output, &["server.toml", "telemetry.endpoint"]);
}

#[tokio::test]
async fn endpoint_with_a_query() {
    let output =
        refused_with_file("[telemetry]\nendpoint = \"http://127.0.0.1:4318?tenant=a\"\n").await;
    fails_naming(&output, &["server.toml", "telemetry.endpoint"]);
}

#[tokio::test]
async fn endpoint_with_a_password() {
    let output =
        refused_with_file("[telemetry]\nendpoint = \"https://u:hunter2@127.0.0.1:4318\"\n").await;
    fails_naming(&output, &["server.toml", "telemetry.endpoint"]);
    assert!(!support::stderr(&output).contains("hunter2"));
}

#[tokio::test]
async fn grpc_endpoint_with_a_path() {
    let output = refused_with_file(
        "[telemetry]\nendpoint = \"http://127.0.0.1:4317/otel\"\nprotocol = \"grpc\"\n",
    )
    .await;
    fails_naming(&output, &["server.toml", "telemetry.endpoint"]);
}

#[cfg(unix)]
#[tokio::test]
async fn variable_that_is_not_utf8() {
    use std::os::unix::ffi::OsStringExt as _;

    let output = ServerBuilder::new()
        .env("MU_CONFIG", Some(support::empty_config_dir()))
        .env(ENDPOINT, Some(std::ffi::OsString::from_vec(vec![0xff])))
        .output()
        .await;
    fails_naming(&output, &[ENDPOINT, "UTF-8"]);
}

#[tokio::test]
async fn endpoint_with_another_scheme() {
    let output =
        refused_with_file("[telemetry]\nendpoint = \"ftp://collector.example:4318\"\n").await;
    fails_naming(&output, &["server.toml", "telemetry.endpoint", "ftp"]);
}

/// The lines of `stderr` without the warning of the Keychain in memory, which the tests use.
fn without_the_test_keychain(stderr: &[String]) -> Vec<&String> {
    stderr
        .iter()
        .filter(|line| !line.contains("MU_KEYCHAIN=memory"))
        .collect()
}

#[tokio::test]
async fn server_without_endpoint_writes_only_the_serving_line() {
    let run = Setup::new(&[]).one_send().await;
    assert!(run.status.success(), "{}: {:?}", run.status, run.stderr);
    let lines = without_the_test_keychain(&run.stderr);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with(SERVING), "{lines:?}");
}

#[tokio::test]
async fn traces_and_metrics_reach_the_collector() {
    let collector = Collector::start(Mode::Http).await;
    let run = Setup::endpoint(&collector.url()).one_send().await;
    assert!(run.status.success(), "{}: {:?}", run.status, run.stderr);
    for path in ["/v1/traces", "/v1/metrics"] {
        let requests: Vec<_> = collector
            .requests()
            .into_iter()
            .filter(|request| request.path == path)
            .collect();
        assert!(!requests.is_empty(), "{path}: {:?}", collector.paths());
        for request in requests {
            assert_eq!(request.method, "POST");
            assert_eq!(request.content_type, "application/x-protobuf");
        }
    }
    assert!(
        !run.stderr.iter().any(|line| line.contains(LATE_STOP)),
        "{:?}",
        run.stderr
    );
}

#[tokio::test]
async fn redirect_is_not_followed() {
    let collector = Collector::start(Mode::Http).await;
    Setup::new(&[])
        .env(
            TRACES_ENDPOINT,
            &format!("{}{}/traces", collector.url(), collector::REDIRECT),
        )
        .one_send()
        .await;
    let paths = collector.paths();
    assert!(
        paths
            .iter()
            .any(|path| path.starts_with(collector::REDIRECT)),
        "{paths:?}"
    );
    assert!(
        !paths.iter().any(|path| path == collector::ELSEWHERE),
        "{paths:?}"
    );
}

#[tokio::test]
async fn base_url_with_a_trailing_slash() {
    let collector = Collector::start(Mode::Http).await;
    Setup::endpoint(&format!("{}/", collector.url()))
        .one_send()
        .await;
    assert!(collector.got("/v1/traces"), "{:?}", collector.paths());
    assert!(collector.got("/v1/metrics"), "{:?}", collector.paths());
}

#[tokio::test]
async fn log_lines_stay() {
    let collector = Collector::start(Mode::Http).await;
    let run = Setup::endpoint(&collector.url()).run(&[]).await;
    assert!(
        run.stderr.iter().any(|line| line.starts_with(SERVING)),
        "{:?}",
        run.stderr
    );
}

#[tokio::test]
async fn variable_wins_over_the_file() {
    let a = Collector::start(Mode::Http).await;
    let b = Collector::start(Mode::Http).await;
    Setup::endpoint(&a.url())
        .env(ENDPOINT, &b.url())
        .one_send()
        .await;
    assert!(
        b.got("/v1/traces") && b.got("/v1/metrics"),
        "{:?}",
        b.paths()
    );
    assert!(a.requests().is_empty(), "{:?}", a.paths());
}

#[tokio::test]
async fn endpoint_of_the_traces() {
    let collector = Collector::start(Mode::Http).await;
    Setup::new(&[])
        .env(
            TRACES_ENDPOINT,
            &format!("{}/custom/traces", collector.url()),
        )
        .one_send()
        .await;
    assert!(collector.got("/custom/traces"), "{:?}", collector.paths());
    assert!(!collector.got("/v1/metrics"), "{:?}", collector.paths());
}

#[tokio::test]
async fn endpoint_of_the_metrics() {
    let collector = Collector::start(Mode::Http).await;
    Setup::new(&[])
        .env(
            METRICS_ENDPOINT,
            &format!("{}/custom/metrics", collector.url()),
        )
        .one_send()
        .await;
    assert!(collector.got("/custom/metrics"), "{:?}", collector.paths());
    assert!(!collector.got("/v1/traces"), "{:?}", collector.paths());
}

#[tokio::test]
async fn empty_variable_counts_as_unset() {
    let collector = Collector::start(Mode::Http).await;
    Setup::endpoint(&collector.url())
        .env(ENDPOINT, "")
        .one_send()
        .await;
    assert!(collector.got("/v1/traces"), "{:?}", collector.paths());
}

#[tokio::test]
async fn bad_variable_is_refused() {
    let output = Setup::new(&[])
        .env(ENDPOINT, "ftp://collector.example:4318")
        .output()
        .await;
    fails_naming(&output, &[ENDPOINT, "ftp"]);
}

#[tokio::test]
async fn bad_variable_of_one_signal_is_refused() {
    for name in [TRACES_ENDPOINT, METRICS_ENDPOINT] {
        for value in ["ftp://collector.example:4318/v1/x", "not a url"] {
            let output = Setup::new(&[]).env(name, value).output().await;
            fails_naming(&output, &[name]);
        }
    }
}

#[tokio::test]
async fn sdk_disabled_turns_the_export_off() {
    let collector = Collector::start(Mode::Http).await;
    let run = Setup::endpoint(&collector.url())
        .env(SDK_DISABLED, "TRUE")
        .one_send()
        .await;
    assert!(run.status.success(), "{}: {:?}", run.status, run.stderr);
    assert!(collector.requests().is_empty(), "{:?}", collector.paths());
}

#[tokio::test]
async fn sdk_disabled_with_another_value_is_named() {
    let collector = Collector::start(Mode::Http).await;
    let run = Setup::endpoint(&collector.url())
        .env(SDK_DISABLED, "1")
        .one_send()
        .await;
    assert!(
        run.stderr.iter().any(|line| line.contains(SDK_DISABLED)),
        "{:#?}",
        run.stderr
    );
    assert!(!collector.requests().is_empty());
}

#[tokio::test]
async fn sdk_disabled_with_another_value_and_no_endpoint_writes_only_the_serving_line() {
    let run = Setup::new(&[]).env(SDK_DISABLED, "1").one_send().await;
    assert!(run.status.success(), "{}: {:?}", run.status, run.stderr);
    let lines = without_the_test_keychain(&run.stderr);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with(SERVING), "{lines:?}");
}

#[tokio::test]
async fn sdk_disabled_with_a_bad_variable() {
    let run = Setup::new(&[])
        .env(SDK_DISABLED, "true")
        .env(ENDPOINT, "ftp://collector.example:4318")
        .run(&[])
        .await;
    assert!(run.status.success(), "{}: {:?}", run.status, run.stderr);
}

#[tokio::test]
async fn sdk_disabled_with_an_unknown_field() {
    let output = Setup::new(&["endpont = \"http://127.0.0.1:4318\"".to_owned()])
        .env(SDK_DISABLED, "true")
        .output()
        .await;
    fails_naming(&output, &["server.toml", "telemetry.endpont"]);
}

/// Runs a server with `OTEL_SERVICE_NAME` set to `variable`, or not set, and asserts that each
/// export names `expected`.
async fn exports_service_name(variable: Option<&str>, expected: &str) {
    let collector = Collector::start(Mode::Http).await;
    let mut setup = Setup::endpoint(&collector.url());
    if let Some(value) = variable {
        setup = setup.env(SERVICE_NAME, value);
    }
    setup.run(&[]).await;
    let names = service_names(&collector);
    assert_ne!(names, Vec::<Option<String>>::new());
    assert!(
        names.iter().all(|name| name.as_deref() == Some(expected)),
        "{names:?}"
    );
}

#[tokio::test]
async fn default_service_name() {
    exports_service_name(None, "mu").await;
}

#[tokio::test]
async fn empty_service_name() {
    exports_service_name(Some(""), "mu").await;
}

#[tokio::test]
async fn service_name_from_the_variable() {
    exports_service_name(Some("mu-desk"), "mu-desk").await;
}

#[tokio::test]
async fn grpc_from_the_file() {
    let collector = Collector::start(Mode::Grpc).await;
    Setup::new(&[
        format!("endpoint = \"{}\"", collector.url()),
        "protocol = \"grpc\"".to_owned(),
    ])
    .one_send()
    .await;
    assert!(collector.got(TRACE_EXPORT), "{:?}", collector.paths());
    assert!(collector.got(METRICS_EXPORT), "{:?}", collector.paths());
}

#[tokio::test]
async fn variable_wins_over_the_protocol_of_the_file() {
    let collector = Collector::start(Mode::Grpc).await;
    Setup::new(&[
        format!("endpoint = \"{}\"", collector.url()),
        "protocol = \"http/protobuf\"".to_owned(),
    ])
    .env(PROTOCOL, "grpc")
    .one_send()
    .await;
    assert!(collector.got(TRACE_EXPORT), "{:?}", collector.paths());
}

#[tokio::test]
async fn protocol_of_one_signal() {
    let http = Collector::start(Mode::Http).await;
    let grpc = Collector::start(Mode::Grpc).await;
    Setup::new(&[])
        .env(TRACES_ENDPOINT, &format!("{}/custom/traces", http.url()))
        .env(METRICS_ENDPOINT, &grpc.url())
        .env(METRICS_PROTOCOL, "grpc")
        .one_send()
        .await;
    assert!(http.got("/custom/traces"), "{:?}", http.paths());
    assert_ne!(http.traces(), Vec::new());
    assert!(grpc.got(METRICS_EXPORT), "{:?}", grpc.paths());
}

#[tokio::test]
async fn http_json_is_refused() {
    let collector = Collector::start(Mode::Http).await;
    let output = Setup::endpoint(&collector.url())
        .env(PROTOCOL, "http/json")
        .output()
        .await;
    fails_naming(&output, &[PROTOCOL]);
    assert!(
        !support::stderr(&output).contains("http/json"),
        "{}",
        support::stderr(&output)
    );
}

#[tokio::test]
async fn unknown_protocol_in_the_file() {
    let output = Setup::new(&[
        "endpoint = \"http://127.0.0.1:4318\"".to_owned(),
        "protocol = \"thrift\"".to_owned(),
    ])
    .output()
    .await;
    fails_naming(&output, &["server.toml", "telemetry.protocol"]);
}

#[tokio::test]
async fn unknown_protocol_with_the_export_off() {
    let run = Setup::new(&[]).env(PROTOCOL, "http/json").run(&[]).await;
    assert!(run.status.success(), "{}: {:?}", run.status, run.stderr);
}

#[tokio::test]
async fn relative_certificate_path() {
    let collector = Collector::start(Mode::Https).await;
    let authority = std::fs::read_to_string(collector.authority()).unwrap();
    Setup::new(&[
        format!("endpoint = \"{}\"", collector.url()),
        "certificate = \"certs/ca.pem\"".to_owned(),
    ])
    .file("certs/ca.pem", &authority)
    .one_send()
    .await;
    assert!(collector.got("/v1/traces"), "{:?}", collector.paths());
}

#[tokio::test]
async fn https_with_a_certificate_file() {
    let collector = Collector::start(Mode::Https).await;
    Setup::new(&[
        format!("endpoint = \"{}\"", collector.url()),
        format!("certificate = \"{}\"", collector.authority().display()),
    ])
    .one_send()
    .await;
    assert!(collector.got("/v1/traces"), "{:?}", collector.paths());
    assert!(collector.got("/v1/metrics"), "{:?}", collector.paths());
}

#[tokio::test]
async fn grpc_with_tls() {
    let collector = Collector::start(Mode::GrpcTls).await;
    Setup::new(&[
        format!("endpoint = \"{}\"", collector.url()),
        "protocol = \"grpc\"".to_owned(),
    ])
    .env(CERTIFICATE, collector.authority().to_str().unwrap())
    .one_send()
    .await;
    assert!(collector.got(TRACE_EXPORT), "{:?}", collector.paths());
}

#[tokio::test]
async fn grpc_with_tls_and_an_upper_case_scheme() {
    let collector = Collector::start(Mode::GrpcTls).await;
    let url = collector.url().replacen("https", "HTTPS", 1);
    Setup::new(&[
        format!("endpoint = \"{url}\""),
        "protocol = \"grpc\"".to_owned(),
    ])
    .env(CERTIFICATE, collector.authority().to_str().unwrap())
    .one_send()
    .await;
    assert!(collector.got(TRACE_EXPORT), "{:?}", collector.paths());
}

#[tokio::test]
async fn silent_traces_collector_does_not_stop_the_metrics() {
    let silent = Collector::start(Mode::Silent).await;
    let collector = Collector::start(Mode::Http).await;
    Setup::new(&[])
        .env(TRACES_ENDPOINT, &format!("{}/v1/traces", silent.url()))
        .env(METRICS_ENDPOINT, &format!("{}/v1/metrics", collector.url()))
        .one_send()
        .await;
    assert!(collector.got("/v1/metrics"), "{:?}", collector.paths());
}

#[tokio::test]
async fn collector_that_the_server_does_not_trust() {
    let collector = Collector::start(Mode::Https).await;
    let run = Setup::endpoint(&collector.url()).one_send().await;
    assert!(run.status.success(), "{}: {:?}", run.status, run.stderr);
    assert!(collector.requests().is_empty(), "{:?}", collector.paths());
    // The server tried to export: the send that it makes at the stop fails.
    assert!(
        run.stderr
            .iter()
            .any(|line| line.contains("WARN") && line.contains(FAILED_STOP)),
        "{:#?}",
        run.stderr
    );
}

#[tokio::test]
async fn collector_on_a_closed_port() {
    let refused = mu_fake_server::RefusedPort::new().unwrap();
    let port = refused.port();
    let run = Setup::endpoint(&format!("http://127.0.0.1:{port}"))
        .one_send()
        .await;
    assert!(run.status.success(), "{}: {:?}", run.status, run.stderr);
    assert!(
        run.stderr
            .iter()
            .any(|line| line.contains("WARN") && line.contains(FAILED_STOP)),
        "{:#?}",
        run.stderr
    );
    assert!(
        !run.stderr.iter().any(|line| line.contains(LATE_STOP)),
        "{:#?}",
        run.stderr
    );
}

#[tokio::test]
async fn missing_certificate_file() {
    let output = Setup::new(&[
        "endpoint = \"http://127.0.0.1:4318\"".to_owned(),
        "certificate = \"/nonexistent/ca.pem\"".to_owned(),
    ])
    .output()
    .await;
    fails_naming(
        &output,
        &[
            "server.toml",
            "telemetry.certificate",
            "/nonexistent/ca.pem",
        ],
    );
}

#[tokio::test]
async fn file_with_no_certificate() {
    let collector = Collector::start(Mode::Http).await;
    let bad = collector.dir().join("bad.pem");
    std::fs::write(&bad, "no certificate here\n").unwrap();
    let output = Setup::endpoint(&collector.url())
        .env(CERTIFICATE, bad.to_str().unwrap())
        .output()
        .await;
    fails_naming(&output, &[CERTIFICATE]);
}

#[tokio::test]
async fn setting_that_the_sdk_ignores_is_written_to_stderr() {
    let collector = Collector::start(Mode::Http).await;
    let variable = "OTEL_EXPORTER_OTLP_METRICS_TEMPORALITY_PREFERENCE";
    let run = Setup::endpoint(&collector.url())
        .env(variable, "deltaa")
        .one_send()
        .await;
    assert!(
        run.stderr.iter().any(|line| line.contains(variable)),
        "{:#?}",
        run.stderr
    );
}

#[tokio::test]
async fn configuration_directory_that_is_a_file() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("not-a-directory");
    std::fs::write(&file, "").unwrap();
    let output = ServerBuilder::new()
        .env("MU_CONFIG", Some(&file))
        .fake_worlds(&["alpha/aria"])
        .output()
        .await;
    fails_naming(&output, &[file.to_str().unwrap()]);
}

#[tokio::test]
async fn certificate_that_does_not_parse() {
    for protocol in ["http/protobuf", "grpc"] {
        let dir = tempfile::tempdir().unwrap();
        let bad = dir.path().join("bad.pem");
        std::fs::write(
            &bad,
            "-----BEGIN CERTIFICATE-----\nAAECAwQF\n-----END CERTIFICATE-----\n",
        )
        .unwrap();
        let output = Setup::endpoint("https://127.0.0.1:4318")
            .env(PROTOCOL, protocol)
            .env(CERTIFICATE, bad.to_str().unwrap())
            .output()
            .await;
        fails_naming(&output, &[CERTIFICATE, bad.to_str().unwrap()]);
    }
}

/// A server that exports to `collector`, with the journal file `path`.
fn on_journal(collector: &Collector, path: &std::path::Path) -> Setup {
    let mut setup = Setup::endpoint(&collector.url());
    setup.builder = setup.builder.journal_file(path);
    setup
}

/// The span of the move of the journal fixture `name` by a server that exports to a collector.
async fn span_of_the_move(name: &str) -> Span {
    let collector = Collector::start(Mode::Http).await;
    let dir = support::process::private_tempdir();
    let path = dir.path().join("j.db");
    support::write_journal_fixture(name, &path);
    let run = on_journal(&collector, &path).one_send().await;
    assert!(run.status.success(), "{}: {:?}", run.status, run.stderr);
    one_span(&collector, "journal.migration")
}

/// The formats that the span of a migration carries, each as a number and not as its text.
fn formats(span: &Span) -> (Option<Value>, Option<Value>) {
    let number = |key: &str| {
        span.attributes
            .iter()
            .find(|attribute| attribute.key == key)
            .and_then(|attribute| attribute.value.as_ref()?.value.clone())
    };
    (
        number("mu.journal.format.from"),
        number("mu.journal.format.to"),
    )
}

#[tokio::test]
async fn span_of_a_migration() {
    let span = span_of_the_move("journal-format-1.db").await;
    assert_eq!(
        formats(&span),
        (Some(Value::IntValue(1)), Some(Value::IntValue(5)))
    );
    // The span names no path and no text of an event, in its attributes and in its events.
    let shown = format!("{:?} {:?}", span.attributes, span.events);
    assert!(
        !shown.contains("j.db") && !shown.contains("Welcome"),
        "{shown}"
    );
}

#[tokio::test]
async fn the_span_of_a_move_from_the_format_2() {
    let span = span_of_the_move("journal-format-2.db").await;
    assert_eq!(
        formats(&span),
        (Some(Value::IntValue(2)), Some(Value::IntValue(5)))
    );
}

#[tokio::test]
async fn the_span_of_a_move_from_the_format_3() {
    let span = span_of_the_move("journal-format-3.db").await;
    assert_eq!(
        formats(&span),
        (Some(Value::IntValue(3)), Some(Value::IntValue(5)))
    );
}

#[tokio::test]
async fn the_span_of_a_move_from_the_format_4() {
    let span = span_of_the_move("journal-format-4.db").await;
    assert_eq!(
        formats(&span),
        (Some(Value::IntValue(4)), Some(Value::IntValue(5)))
    );
}

#[tokio::test]
async fn span_of_a_migration_that_fails() {
    let collector = Collector::start(Mode::Http).await;
    let dir = support::process::private_tempdir();
    let path = dir.path().join("j.db");
    support::write_journal_fixture("journal-format-1.db", &path);
    std::fs::write(dir.path().join("j.db.format-1"), "keep").unwrap();
    let output = on_journal(&collector, &path).output().await;
    assert_eq!(
        output.status.code(),
        Some(1),
        "{}",
        support::stderr(&output)
    );
    let span = one_span(&collector, "journal.migration");
    let status = span.status.as_ref().expect("the span has a status");
    assert_eq!(status.code, StatusCode::Error as i32);
}

#[tokio::test]
async fn no_migration_span_for_a_current_file() {
    let collector = Collector::start(Mode::Http).await;
    let dir = support::process::private_tempdir();
    let path = dir.path().join("j.db");
    let first = on_journal(&collector, &path).one_send().await;
    assert!(
        first.status.success(),
        "{}: {:?}",
        first.status,
        first.stderr
    );
    let second = on_journal(&collector, &path).one_send().await;
    assert!(
        second.status.success(),
        "{}: {:?}",
        second.status,
        second.stderr
    );
    // The collector got the spans of both servers, so a migration span would be there.
    assert_eq!(spans_named(&collector, "mu.v1.PlayService/Send").len(), 2);
    assert_eq!(spans_named(&collector, "journal.migration").len(), 0);
}

#[tokio::test]
async fn span_of_a_send() {
    let collector = Collector::start(Mode::Http).await;
    Setup::endpoint(&collector.url()).one_send().await;
    let span = one_span(&collector, "mu.v1.PlayService/Send");
    assert_eq!(
        attribute(&span, "mu.world.name").as_deref(),
        Some("alpha/aria")
    );
    assert_eq!(
        attribute(&span, "rpc.system").as_deref(),
        Some("connect_rpc")
    );
    assert_eq!(
        attribute(&span, "rpc.service").as_deref(),
        Some("mu.v1.PlayService")
    );
    assert_eq!(attribute(&span, "rpc.method").as_deref(), Some("Send"));
    assert_eq!(attribute(&span, "mu.listener").as_deref(), Some("unix"));
    assert_eq!(attribute(&span, "mu.scope").as_deref(), Some("owner"));
    assert_eq!(attribute(&span, "mu.device"), None);
}

#[tokio::test]
async fn get_client_config_has_a_span() {
    let collector = Collector::start(Mode::Http).await;
    let session = Setup::endpoint(&collector.url()).start().await;
    session
        .client
        .client_config("tui", "linux", ConfigScope::Own)
        .await
        .unwrap();
    session
        .client
        .client_config("gui", "linux", ConfigScope::Own)
        .await
        .unwrap_err();
    stop(session.server).await;
    let spans = spans_named(&collector, "mu.v1.ViewService/GetClientConfig");
    let failed: Vec<_> = spans.iter().filter(|span| is_error(span)).collect();
    assert_eq!((spans.len(), failed.len()), (2, 1), "{spans:?}");
    assert_eq!(
        attribute(failed[0], "rpc.connect_rpc.error_code").as_deref(),
        Some("invalid_argument")
    );
}

#[tokio::test]
async fn span_of_a_subscribe() {
    let collector = Collector::start(Mode::Http).await;
    let mut session = Setup::endpoint(&collector.url()).start().await;
    session
        .client
        .send_text("alpha/aria", "hello")
        .await
        .unwrap();
    session.line("alpha/aria", "You say, \"hello\"").await;
    stop(session.server).await;
    let subscribe = one_span(&collector, "mu.v1.ViewService/Subscribe");
    let send = one_span(&collector, "mu.v1.PlayService/Send");
    assert!(
        subscribe.end_time_unix_nano <= send.start_time_unix_nano,
        "Subscribe ends at {}, Send starts at {}",
        subscribe.end_time_unix_nano,
        send.start_time_unix_nano
    );
    assert_eq!(
        attribute(&subscribe, "mu.listener").as_deref(),
        Some("unix")
    );
    assert_eq!(attribute(&subscribe, "mu.scope").as_deref(), Some("owner"));
    assert_eq!(attribute(&subscribe, "mu.device"), None);
}

#[tokio::test]
async fn span_of_a_failed_call() {
    let collector = Collector::start(Mode::Http).await;
    let session = Setup::endpoint(&collector.url()).start().await;
    let connect = session.client.connect(&unlisted("zeta/zed")).await;
    connect.unwrap_err();
    stop(session.server).await;
    let span = one_span(&collector, "mu.v1.PlayService/Connect");
    let status = span.status.as_ref().expect("the span has a status");
    assert_eq!(status.code, StatusCode::Error as i32);
    assert_eq!(
        attribute(&span, "rpc.connect_rpc.error_code").as_deref(),
        Some("not_found")
    );
}

/// The id of `alpha/aria` in `ListWorlds` of the server of `session`.
async fn id_of_aria(session: &Session) -> String {
    let worlds = session.client.list_worlds().await.unwrap();
    let [aria] = worlds.as_slice() else {
        panic!("not one world: {worlds:?}");
    };
    assert_eq!((aria.name.as_str(), aria.id.len()), ("alpha/aria", 26));
    aria.id.clone()
}

#[tokio::test]
async fn the_id_on_the_span_of_a_send() {
    let collector = Collector::start(Mode::Http).await;
    let session = Setup::endpoint(&collector.url()).start().await;
    let id = id_of_aria(&session).await;
    session.client.send_text("alpha/aria", "one").await.unwrap();
    stop(session.server).await;
    let span = one_span(&collector, "mu.v1.PlayService/Send");
    assert_eq!(attribute(&span, "mu.world.id"), Some(id));
    assert_eq!(attribute(&span, "mu.world"), None);
}

#[tokio::test]
async fn the_id_on_the_span_of_a_command_and_of_a_connection() {
    let collector = Collector::start(Mode::Http).await;
    let mut session = Setup::endpoint(&collector.url()).start().await;
    let id = id_of_aria(&session).await;
    session.client.send_text("alpha/aria", "one").await.unwrap();
    session
        .client
        .disconnect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    stop(session.server).await;
    let commands = spans_named(&collector, "command");
    let sends = commands
        .iter()
        .filter(|command| attribute(command, "mu.command").as_deref() == Some("send"));
    assert_eq!(sends.count(), 1, "{commands:?}");
    for command in &commands {
        assert_eq!(
            attribute(command, "mu.world.id").as_ref(),
            Some(&id),
            "{command:?}"
        );
    }
    let connection = one_span(&collector, "world.connection");
    assert_eq!(attribute(&connection, "mu.world.id"), Some(id));
}

#[tokio::test]
async fn the_id_on_the_span_of_an_add() {
    let collector = Collector::start(Mode::Http).await;
    // The add writes the files of the world, so the directory stays until the server stopped.
    let (session, _config) = Setup::endpoint(&collector.url()).start_with_config().await;
    // No game listens: the world is added and not connected.
    let add = mu_proto::AddWorldRequest {
        world: "beta/bryn".to_owned(),
        host: Some("localhost".to_owned()),
        port: Some(4201),
        extends: Some("pennmush".to_owned()),
        ..Default::default()
    };
    session.client.add_world(add).await.unwrap();
    let worlds = session.client.list_worlds().await.unwrap();
    let bryn = worlds.iter().find(|world| world.name == "beta/bryn");
    let id = bryn.expect("the added world").id.clone();
    stop(session.server).await;
    let span = one_span(&collector, "mu.v1.WorldService/AddWorld");
    assert_eq!(
        attribute(&span, "mu.world.name").as_deref(),
        Some("beta/bryn")
    );
    assert_eq!(attribute(&span, "mu.world.id"), Some(id));
    // The handler marks the name at its start and the id at its end, and each key is there one
    // time.
    for key in ["mu.world.name", "mu.world.id"] {
        let found = span.attributes.iter().filter(|kept| kept.key == key);
        assert_eq!(found.count(), 1, "{key}: {span:?}");
    }
}

#[tokio::test]
async fn the_id_on_a_metric_of_the_journal() {
    let collector = Collector::start(Mode::Http).await;
    let session = Setup::endpoint(&collector.url()).start().await;
    let id = id_of_aria(&session).await;
    for line in ["one", "two"] {
        session.client.send_text("alpha/aria", line).await.unwrap();
    }
    stop(session.server).await;
    let inputs = last_value(
        &collector,
        "mu.journal.events",
        &[
            ("mu.world.name", "alpha/aria"),
            ("mu.world.id", &id),
            ("mu.event.kind", "input"),
        ],
    );
    assert_eq!(inputs, Some(2.0));
}

#[tokio::test]
async fn a_call_for_an_unknown_world() {
    let collector = Collector::start(Mode::Http).await;
    let session = Setup::endpoint(&collector.url()).start().await;
    let connect = session.client.connect(&unlisted("zeta/zed")).await;
    connect.unwrap_err();
    stop(session.server).await;
    let span = one_span(&collector, "mu.v1.PlayService/Connect");
    assert_eq!(
        (
            attribute(&span, "mu.world.id").as_deref(),
            attribute(&span, "mu.world.name")
        ),
        (Some(UNLISTED_ID), None)
    );
}

// The span of a call carries the id of its request

/// A server that serves `config` and exports to `collector`. A test whose server writes to that
/// directory keeps it until the server stopped.
async fn serving(collector: &Collector, config: ConfigDir) -> (ServerProcess, ConfigDir) {
    let table = format!("[telemetry]\nendpoint = \"{}\"\n", collector.url());
    let config = config.file("server.toml", &table);
    let builder = ServerBuilder::new().env("MU_CONFIG", Some(config.path()));
    (builder.start().await, config)
}

/// The request of an add of `world`, a character of a game that the files hold.
fn add_of(world: &str) -> mu_proto::AddWorldRequest {
    mu_proto::AddWorldRequest {
        world: world.to_owned(),
        ..Default::default()
    }
}

#[tokio::test]
async fn the_id_on_the_span_of_a_remove() {
    let collector = Collector::start(Mode::Http).await;
    let (server, _config) = serving(&collector, ConfigDir::base()).await;
    let client = server.client();
    client.add_world(add_of("alpha/bryn")).await.unwrap();
    let bryn = named(&client, "alpha/bryn").await;
    client.remove_world(&bryn).await.unwrap();
    stop(server).await;
    let span = one_span(&collector, "mu.v1.WorldService/RemoveWorld");
    assert_eq!(
        (
            attribute(&span, "mu.world.name").as_deref(),
            attribute(&span, "mu.world.id")
        ),
        (Some("alpha/bryn"), Some(bryn.id().to_string()))
    );
}

#[tokio::test]
async fn the_id_on_the_span_of_a_rename() {
    let collector = Collector::start(Mode::Http).await;
    let (server, _config) = serving(&collector, ConfigDir::base()).await;
    let client = server.client();
    let aria = named(&client, "alpha/aria").await;
    client.rename_world(&aria, "alpha/bryn").await.unwrap();
    let bryn = named(&client, "alpha/bryn").await;
    stop(server).await;
    let span = one_span(&collector, "mu.v1.WorldService/RenameWorld");
    assert_eq!(attribute(&span, "mu.world.id"), Some(bryn.id().to_string()));
}

#[tokio::test]
async fn the_id_on_the_span_of_a_password_call() {
    let collector = Collector::start(Mode::Http).await;
    let config = ConfigDir::empty().file("games/alpha.toml", BASE_GAME);
    let (server, _config) = serving(&collector, config).await;
    let client = server.client();
    let login = mu_proto::NewLogin {
        name: "Aria".to_owned(),
        password: Some(LoginPassword::Given(PW.to_owned())),
        ..Default::default()
    };
    let add = mu_proto::AddWorldRequest {
        login: Some(login).into(),
        ..add_of("alpha/aria")
    };
    client.add_world(add).await.unwrap();
    let aria = named(&client, "alpha/aria").await;
    let set = client.set_world_password(&aria, "new-pw".to_owned()).await;
    set.unwrap();
    client.get_secret_store(Some(&aria)).await.unwrap();
    stop(server).await;
    let ids = [
        "mu.v1.SecretService/SetWorldPassword",
        "mu.v1.SecretService/GetSecretStore",
    ]
    .map(|name| attribute(&one_span(&collector, name), "mu.world.id"));
    assert_eq!(
        ids,
        [Some(aria.id().to_string()), Some(aria.id().to_string())]
    );
}

#[tokio::test]
async fn a_text_that_is_no_id() {
    let collector = Collector::start(Mode::Http).await;
    let session = Setup::endpoint(&collector.url()).start().await;
    let request = mu_proto::ConnectRequest {
        world_id: "alpha/aria".to_owned(),
        ..Default::default()
    };
    let raw = Raw::on(session.server.socket());
    raw.play.connect(request).await.unwrap_err();
    stop(session.server).await;
    let span = one_span(&collector, "mu.v1.PlayService/Connect");
    assert_eq!(
        (
            attribute(&span, "rpc.connect_rpc.error_code").as_deref(),
            attribute(&span, "mu.world.id"),
            attribute(&span, "mu.world.name")
        ),
        (Some("invalid_argument"), None, None)
    );
}

#[tokio::test]
async fn subscribe_past_the_end() {
    let collector = Collector::start(Mode::Http).await;
    let session = Setup::endpoint(&collector.url()).start().await;
    let mut stream = session.client.subscribe(1_000_000).await.unwrap();
    while stream.next().await.is_ok_and(|item| item.is_some()) {}
    stop(session.server).await;
    let failed: Vec<_> = spans_named(&collector, "mu.v1.ViewService/Subscribe")
        .into_iter()
        .filter(is_error)
        .collect();
    assert_eq!(failed.len(), 1, "{failed:?}");
}

#[tokio::test]
async fn command_under_its_call() {
    let collector = Collector::start(Mode::Http).await;
    Setup::endpoint(&collector.url()).one_send().await;
    let call = one_span(&collector, "mu.v1.PlayService/Send");
    let commands: Vec<_> = spans_named(&collector, "command")
        .into_iter()
        .filter(|span| attribute(span, "mu.command").as_deref() == Some("send"))
        .collect();
    assert_eq!(commands.len(), 1, "{commands:?}");
    let command = &commands[0];
    assert_eq!(
        attribute(command, "mu.world.name").as_deref(),
        Some("alpha/aria")
    );
    assert_eq!(attribute(command, "mu.origin").as_deref(), Some("player"));
    assert_eq!(command.trace_id, call.trace_id);
    assert_eq!(command.parent_span_id, call.span_id);
}

#[tokio::test]
async fn command_of_the_server() {
    let collector = Collector::start(Mode::Http).await;
    Setup::endpoint(&collector.url()).run(&[]).await;
    let connects: Vec<_> = spans_named(&collector, "command")
        .into_iter()
        .filter(|span| attribute(span, "mu.command").as_deref() == Some("connect"))
        .collect();
    assert_eq!(connects.len(), 1, "{connects:?}");
    assert_eq!(
        attribute(&connects[0], "mu.origin").as_deref(),
        Some("system")
    );
}

#[tokio::test]
async fn connection_of_a_fake_world() {
    let collector = Collector::start(Mode::Http).await;
    Setup::endpoint(&collector.url()).run(&[]).await;
    let span = one_span(&collector, "world.connection");
    assert_eq!(
        attribute(&span, "mu.world.name").as_deref(),
        Some("alpha/aria")
    );
    assert_eq!(
        attribute(&span, "mu.connection.end").as_deref(),
        Some("stopped")
    );
}

/// Whether `span` has the status `error`.
fn is_error(span: &Span) -> bool {
    span.status
        .as_ref()
        .is_some_and(|status| status.code == StatusCode::Error as i32)
}

#[tokio::test]
async fn failed_command_span_is_error() {
    let collector = Collector::start(Mode::Http).await;
    let mut session = Setup::endpoint(&collector.url()).start().await;
    session
        .client
        .disconnect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    let error = session
        .client
        .send_text("alpha/aria", "hello")
        .await
        .unwrap_err();
    assert_eq!(error.code_name(), "failed_precondition");
    stop(session.server).await;
    let sends: Vec<_> = spans_named(&collector, "command")
        .into_iter()
        .filter(|span| attribute(span, "mu.command").as_deref() == Some("send"))
        .collect();
    assert_eq!(sends.len(), 1, "{sends:?}");
    assert!(is_error(&sends[0]), "{:?}", sends[0]);
}

#[tokio::test]
async fn failed_connect_span_is_error() {
    let collector = Collector::start(Mode::Http).await;
    let refused = mu_fake_server::RefusedPort::new().unwrap();
    let config = ConfigDir::tcp_world(refused.port(), "[reconnect]\nmode = \"off\"\n").file(
        "server.toml",
        &format!("[telemetry]\nendpoint = \"{}\"\n", collector.url()),
    );
    let builder = ServerBuilder::new().env("MU_CONFIG", Some(config.path()));
    let mut session = Session::start(builder).await;
    session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    stop(session.server).await;
    let span = one_span(&collector, "world.connection");
    assert_eq!(
        attribute(&span, "mu.connection.end").as_deref(),
        Some("connect_failed")
    );
    assert!(is_error(&span), "{span:?}");
}

#[tokio::test]
async fn closed_connection_span_is_not_error() {
    let collector = Collector::start(Mode::Http).await;
    let mut session = Setup::endpoint(&collector.url()).start().await;
    session
        .client
        .send_text("alpha/aria", "@drop")
        .await
        .unwrap();
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    stop(session.server).await;
    let span = one_span(&collector, "world.connection");
    assert_eq!(
        attribute(&span, "mu.connection.end").as_deref(),
        Some("closed")
    );
    assert!(!is_error(&span), "{span:?}");
}

#[tokio::test]
async fn events_of_a_world() {
    let collector = Collector::start(Mode::Http).await;
    Setup::endpoint(&collector.url()).run(&["one", "two"]).await;
    let inputs = last_value(
        &collector,
        "mu.journal.events",
        &[("mu.world.name", "alpha/aria"), ("mu.event.kind", "input")],
    );
    assert_eq!(inputs, Some(2.0));
}

#[tokio::test]
async fn lag_of_a_subscriber() {
    let collector = Collector::start(Mode::Http).await;
    let session = Setup::endpoint(&collector.url()).start().await;
    assert!(session.seen().len() >= 3, "{:?}", session.seen());
    stop(session.server).await;
    let metric = last_metric(&collector, "mu.subscriber.lag").expect("the lag is exported");
    let Some(Data::Histogram(histogram)) = metric.data else {
        panic!("not a histogram: {metric:?}");
    };
    let count: u64 = histogram.data_points.iter().map(|point| point.count).sum();
    assert!(count >= 3, "{count}");
}

#[tokio::test]
async fn world_that_never_connects() {
    let collector = Collector::start(Mode::Http).await;
    let config = ConfigDir::base().file(
        "server.toml",
        &format!("[telemetry]\nendpoint = \"{}\"\n", collector.url()),
    );
    let server = ServerBuilder::new()
        .env("MU_CONFIG", Some(config.path()))
        .start()
        .await;
    stop(server).await;
    assert_eq!(world_state(&collector, "disconnected"), Some(1.0));
}

#[tokio::test]
async fn state_at_the_stop() {
    let collector = Collector::start(Mode::Http).await;
    Setup::endpoint(&collector.url()).run(&[]).await;
    assert_eq!(world_state(&collector, "disconnected"), Some(1.0));
    assert_eq!(world_state(&collector, "connected"), Some(0.0));
    assert_eq!(world_state(&collector, "connecting"), Some(0.0));
}

/// Whether `text` occurs in a body that `collector` got.
fn in_a_body(collector: &Collector, text: &str) -> bool {
    collector.requests().iter().any(|request| {
        request
            .body
            .windows(text.len())
            .any(|window| window == text.as_bytes())
    })
}

#[tokio::test]
async fn password_stays_out() {
    let collector = Collector::start(Mode::Http).await;
    let session =
        Setup::with_password_variable(&[format!("endpoint = \"{}\"", collector.url())], "ALPHA_PW")
            .start()
            .await;
    let text = format!("say {PW}");
    session.client.send_text("alpha/aria", &text).await.unwrap();
    let run = stop(session.server).await;
    assert!(!collector.requests().is_empty());
    assert!(!in_a_body(&collector, PW), "a body holds the password");
    assert!(
        run.stderr.iter().all(|line| !line.contains(PW)),
        "{:?}",
        run.stderr
    );
}

#[tokio::test]
async fn line_text_stays_out() {
    let collector = Collector::start(Mode::Http).await;
    Setup::endpoint(&collector.url())
        .run(&["say marker-7f3a"])
        .await;
    assert!(!collector.requests().is_empty());
    assert!(
        !in_a_body(&collector, "marker-7f3a"),
        "a body holds the line"
    );
}

/// A request for the lines that match `query`.
fn search_for(query: &str) -> SearchLinesRequest {
    SearchLinesRequest {
        query: query.to_owned(),
        ..Default::default()
    }
}

/// The value of the attribute `key` of `span`, with its type.
fn value(span: &Span, key: &str) -> Option<Value> {
    let attribute = span.attributes.iter().find(|it| it.key == key)?;
    attribute.value.as_ref()?.value.clone()
}

/// The span of one search of `alpha/aria` by a server with a journal file that exports to a
/// collector. The client sends `sent` to `alpha/aria` first.
async fn span_of_a_search_for(sent: &str, request: SearchLinesRequest) -> Span {
    let collector = Collector::start(Mode::Http).await;
    let dir = support::process::private_tempdir();
    let session = on_journal(&collector, &dir.path().join("j.db"))
        .start()
        .await;
    session.client.send_text("alpha/aria", sent).await.unwrap();
    let aria = session.named("alpha/aria").await;
    let search = session.client.search_lines(Some(&aria), request);
    search.await.unwrap();
    let run = stop(session.server).await;
    assert!(run.status.success(), "{}: {:?}", run.status, run.stderr);
    one_span(&collector, "mu.v1.ViewService/SearchLines")
}

#[tokio::test]
async fn the_span_of_a_search() {
    // The fake game answers a sent line with a line that holds the same words. The search reads
    // the sent lines only, so its count does not depend on the time of that answer.
    let request = SearchLinesRequest {
        kinds: vec![LineKind::LINE_KIND_SENT.into()],
        ..search_for("marker-5")
    };
    let span = span_of_a_search_for("say marker-5", request).await;
    assert_eq!(
        attribute(&span, "mu.world.name").as_deref(),
        Some("alpha/aria")
    );
    assert_eq!(
        (
            value(&span, "mu.search.matches"),
            value(&span, "mu.search.indexed")
        ),
        (Some(Value::IntValue(1)), Some(Value::BoolValue(true)))
    );
    let examined = value(&span, "mu.search.examined");
    assert!(
        matches!(examined, Some(Value::IntValue(1..))),
        "{examined:?}"
    );
}

#[tokio::test]
async fn a_search_with_a_short_word() {
    let span = span_of_a_search_for("say hello", search_for("ox")).await;
    assert_eq!(
        value(&span, "mu.search.indexed"),
        Some(Value::BoolValue(false))
    );
}

/// Makes sure that no export and no line of stderr holds `text`.
#[track_caller]
fn stays_out(collector: &Collector, run: &Run, text: &str) {
    assert!(!collector.requests().is_empty());
    assert!(!in_a_body(collector, text), "a body holds {text}");
    assert!(
        run.stderr.iter().all(|line| !line.contains(text)),
        "{:?}",
        run.stderr
    );
}

#[tokio::test]
async fn the_query_stays_out() {
    let collector = Collector::start(Mode::Http).await;
    let session = Setup::endpoint(&collector.url()).start().await;
    let aria = session.named("alpha/aria").await;
    let search = session
        .client
        .search_lines(Some(&aria), search_for("marker-9c2e"));
    search.await.unwrap();
    let run = stop(session.server).await;
    one_span(&collector, "mu.v1.ViewService/SearchLines");
    stays_out(&collector, &run, "marker-9c2e");
}

#[tokio::test]
async fn the_query_of_a_refused_search_stays_out() {
    let collector = Collector::start(Mode::Http).await;
    let session = Setup::endpoint(&collector.url()).start().await;
    let query = format!("marker-9c2e{}", "a".repeat(1020));
    let aria = session.named("alpha/aria").await;
    let refused = session.client.search_lines(Some(&aria), search_for(&query));
    let refused = refused.await;
    assert!(
        matches!(
            refused,
            Err(ClientError::Refused {
                refusal: Refusal::InvalidArgument,
                ..
            })
        ),
        "{refused:?}"
    );
    let run = stop(session.server).await;
    one_span(&collector, "mu.v1.ViewService/SearchLines");
    stays_out(&collector, &run, "marker-9c2e");
}

/// The number of calls that make more than twice the spans of the default queue of the batch
/// span processor. Each call makes two spans: `rpc` and `command`.
const CALLS: usize = 2100;
const _: () = assert!(CALLS > opentelemetry_sdk::trace::OTEL_BSP_MAX_QUEUE_SIZE_DEFAULT);

/// The longest time from SIGTERM to the exit: the bound of the stop and a margin.
const EXIT_BOUND: std::time::Duration = std::time::Duration::from_secs(7);

async fn silent_collector_with(protocol: &str) {
    let collector = Collector::start(Mode::Silent).await;
    let session = Setup::new(&[
        format!("endpoint = \"{}\"", collector.url()),
        format!("protocol = \"{protocol}\""),
    ])
    .start()
    .await;
    for n in 0..CALLS {
        let seq = session
            .client
            .send_text("alpha/aria", &format!("line {n}"))
            .await;
        assert!(matches!(seq, Ok(Some(_))), "call {n}: {seq:?}");
    }
    let mut server = session.server;
    let start = std::time::Instant::now();
    server.signal(Signal::TERM);
    let status = server.wait_exit().await;
    let elapsed = start.elapsed();
    assert!(status.success(), "{status:?}");
    assert!(
        elapsed <= EXIT_BOUND,
        "{protocol}: the exit took {elapsed:?}"
    );
    server.wait_stderr(|_| false).await;
    let stderr = server.stderr();
    assert!(
        stderr
            .iter()
            .any(|line| line.contains("WARN") && line.contains(LATE_STOP)),
        "{protocol}: {stderr:?}"
    );
}

#[tokio::test]
async fn silent_collector_does_not_delay_a_send() {
    for protocol in ["http/protobuf", "grpc"] {
        silent_collector_with(protocol).await;
    }
}

/// macOS volumes ignore case by default, so there `SERVER.toml` is `server.toml`.
#[cfg(target_os = "macos")]
#[tokio::test]
async fn server_toml_in_another_case() {
    let config = ConfigDir::empty().file(
        "SERVER.toml",
        "[telemetry]\nendpont = \"http://127.0.0.1:4318\"\n",
    );
    assert!(
        config.path().join("server.toml").exists(),
        "the volume of the temporary directory does not ignore case"
    );
    let output = ServerBuilder::new()
        .env("MU_CONFIG", Some(config.path()))
        .output()
        .await;
    fails_naming(&output, &["server.toml", "telemetry.endpont"]);
}

#[tokio::test]
async fn the_url_of_a_picture_stays_out_of_the_telemetry() {
    // The first one is refused before the HTTP client gets it, and the second one inside it.
    let urls = [
        "https://10.77.88.99/marker-9c1d.png",
        "https://localhost/marker-9c1d.png",
    ];
    let collector = Collector::start(Mode::Http).await;
    let script = Script::new().send(urls.map(|url| format!("{url}\r\n")).concat());
    let game = ScriptedGame::new(script);
    let listening = game.listen().await.unwrap();
    let character = "autoconnect = true\n[images]\nmode = \"fetch\"\n";
    let config = ConfigDir::tcp_world(listening.addr().port(), character).file(
        "server.toml",
        &format!("[telemetry]\nendpoint = \"{}\"\n", collector.url()),
    );
    let builder = ServerBuilder::new().env("MU_CONFIG", Some(config.path()));
    let mut session = Session::start(builder).await;
    let id = id_of_aria(&session).await;
    for url in urls {
        let seq = session.line("alpha/aria", url).await.seq;
        session.client.image(seq, url).await.unwrap().unwrap_err();
    }
    let run = stop(session.server).await;

    let fetches = spans_named(&collector, "image.fetch");
    assert_eq!(fetches.len(), 2, "{fetches:?}");
    for fetch in &fetches {
        assert_eq!(
            attribute(fetch, "mu.world.id").as_ref(),
            Some(&id),
            "{fetch:?}"
        );
    }
    let of_aria = [
        ("mu.world.name", "alpha/aria"),
        ("mu.world.id", id.as_str()),
    ];
    let counted = last_value(&collector, "mu.image.fetches", &of_aria);
    assert!(counted.is_some(), "no count of a fetch has the id {id}");
    let requests = collector.requests().into_iter().map(|it| it.body);
    let texts = requests.chain([run.stderr.join("\n").into_bytes()]);
    for text in texts {
        let text = String::from_utf8_lossy(&text);
        for part in ["10.77.88.99", "marker-9c1d"] {
            assert!(!text.contains(part), "{part}: {text}");
        }
    }
}

#[tokio::test]
async fn the_span_of_a_paired_device() {
    let collector = Collector::start(Mode::Http).await;
    let table = format!(
        "{NO_RELAYS}[telemetry]\nendpoint = \"{}\"\n",
        collector.url()
    );
    let server = host_with(&table).start().await;
    let device = Device::new();
    paired_with(&server, &device, "laptop", &[]).await;
    let shown = device.mu(&["config", "show"]).await;
    assert_eq!(shown.status.code(), Some(0), "{}", stderr(&shown));
    stop(server).await;

    let call = one_span(&collector, "mu.v1.ViewService/GetClientConfig");
    let value = |key| attribute(&call, key);
    assert_eq!(value("mu.listener").as_deref(), Some("iroh"));
    assert_eq!(value("mu.scope").as_deref(), Some("play"));
    assert_eq!(value("mu.device").as_deref(), Some("laptop"));

    let pairing = one_span(&collector, "mu.pairing");
    let outcome = attribute(&pairing, "mu.pairing.outcome");
    assert_eq!(outcome.as_deref(), Some("paired"));
    // One handshake of the pairing, and one of the call.
    let handshakes = spans_named(&collector, "mu.device.handshake");
    let outcomes: Vec<_> = handshakes
        .iter()
        .map(|span| attribute(span, "mu.handshake.outcome").unwrap())
        .collect();
    assert_eq!(outcomes, ["accepted", "accepted"]);
}

const REPORT: &str = "mu.v1.PlayService/ReportPresence";

/// Waits until `collector` has a span with the name `name`.
async fn wait_span(collector: &Collector, name: &str) {
    wait_until(BOUND, name, async {
        while spans_named(collector, name).is_empty() {
            tokio::task::yield_now().await;
        }
    })
    .await;
}

#[tokio::test]
async fn the_span_of_a_report_ends_early() {
    let collector = Collector::start(Mode::Http).await;
    let setup = Setup::endpoint(&collector.url()).env("OTEL_BSP_SCHEDULE_DELAY", "100");
    let session = setup.start().await;
    let client = &session.client;
    let _desk = attach_host(client).await;
    // Only a span that ended goes to the collector, and the call of the client is still open.
    wait_span(&collector, REPORT).await;
    client.send_text("alpha/aria", "hello").await.unwrap();
    stop(session.server).await;
    let report = one_span(&collector, REPORT);
    let send = one_span(&collector, "mu.v1.PlayService/Send");
    assert!(report.end_time_unix_nano <= send.start_time_unix_nano);
}

#[tokio::test]
async fn three_reports_make_one_span() {
    let collector = Collector::start(Mode::Http).await;
    let session = Setup::endpoint(&collector.url()).start().await;
    let client = &session.client;
    let desk = attach_host(client).await;
    for seq in 1..=2 {
        desk.sees(client, seq).await;
    }
    stop(session.server).await;
    assert!(!is_error(&one_span(&collector, REPORT)));
}

#[tokio::test]
async fn a_bad_first_report_marks_its_span() {
    let collector = Collector::start(Mode::Http).await;
    let setup = Setup::endpoint(&collector.url()).env("OTEL_BSP_SCHEDULE_DELAY", "100");
    let session = setup.start().await;
    let raw = Raw::on(session.server.socket());
    let no_current = mu_proto::ReportPresenceRequest::default();
    let answer = raw
        .play
        .report_presence(futures::stream::iter([no_current]));
    assert_eq!(refusal(answer.await).0, ErrorCode::InvalidArgument);
    stop(session.server).await;
    let span = one_span(&collector, REPORT);
    assert!(is_error(&span));
    let code = attribute(&span, "rpc.connect_rpc.error_code");
    assert_eq!(code.as_deref(), Some("invalid_argument"));
}

/// Whether `text` holds `word` with no letter, digit or `-` beside it.
fn has_word(text: &str, word: &str) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
        .any(|part| part == word)
}

#[tokio::test]
async fn a_report_leaves_no_trace_in_the_export() {
    // A metric counts the lines of a world, so the count goes past 4711 before the stop.
    let lines = "a line\r\n".repeat(4800);
    let game = ScriptedGame::new(Script::new().send(lines.as_bytes()).silent());
    let listening = game.listen().await.unwrap();
    let collector = Collector::start(Mode::Http).await;
    let table = format!("[telemetry]\nendpoint = \"{}\"\n", collector.url());
    let config = ConfigDir::tcp_world(listening.addr().port(), "autoconnect = true\n")
        .file("server.toml", &table);
    let builder = ServerBuilder::new()
        .host_device("quiet-otter")
        .env("MU_CONFIG", Some(config.path()));
    let mut session = Session::start(builder).await;
    session.until("event 4800", |event| event.seq >= 4800).await;
    let client = &session.client;
    let otter = attach_surface(client, "amber-den").await;
    assert!(
        otter.states.borrow().current_world.is_some(),
        "the client reports a current world"
    );
    otter.sees(client, 4711).await;
    let run = stop(session.server).await;

    let report = one_span(&collector, REPORT);
    assert_eq!(
        (
            attribute(&report, "mu.world.name"),
            attribute(&report, "mu.world.id")
        ),
        (None, None)
    );
    // The export library adds two times in nanoseconds to each span, and one of them can be 4711.
    let mut traces = collector.traces();
    for span in traces
        .iter_mut()
        .flat_map(|request| &mut request.resource_spans)
        .flat_map(|spans| &mut spans.scope_spans)
        .flat_map(|scope| &mut scope.spans)
    {
        span.attributes
            .retain(|attribute| !["busy_ns", "idle_ns"].contains(&attribute.key.as_str()));
    }
    let export = format!("{traces:?}{:?}", collector.metrics());
    for call in ["OpenSurface", "ReportPresence"] {
        assert!(has_word(&export, call), "the export holds no {call}");
    }
    for word in ["quiet-otter", "amber-den", "4711"] {
        assert!(!has_word(&export, word), "the export holds {word}");
        assert!(!has_word(&run.stderr.join("\n"), word), "{:?}", run.stderr);
    }
}
