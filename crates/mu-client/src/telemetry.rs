//! The spans of the calls of the client. A span field never holds the text of a send or the
//! message of an error.

use connectrpc::{ConnectError, Spec};
use tracing::{Instrument as _, Span};

use crate::{ClientError, NamedWorld};

/// The world that a call names.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Named<'a> {
    /// A world that exists. Its span holds the id and the name.
    World(&'a NamedWorld),
    /// Only a name, of a world that the call adds or of a layout entry. Its span holds the name.
    Name(&'a str),
}

/// The span of the kind client of one call of the method of `spec`, with `world` if the call
/// names one. It has the name of the span of the server for the same call.
pub(crate) fn call_span(spec: Spec, world: Option<Named<'_>>) -> Span {
    let (service, method) = (spec.service(), spec.method());
    let span = tracing::info_span!(
        "rpc",
        otel.name = format!("{service}/{method}"),
        otel.kind = "client",
        rpc.system = "connect_rpc",
        rpc.service = service,
        rpc.method = method,
        mu.world.id = tracing::field::Empty,
        mu.world.name = tracing::field::Empty,
        otel.status_code = tracing::field::Empty,
        rpc.connect_rpc.error_code = tracing::field::Empty,
    );
    match world {
        Some(Named::World(world)) => {
            span.record("mu.world.id", tracing::field::display(world.id()));
            span.record("mu.world.name", world.name());
        }
        Some(Named::Name(name)) => {
            span.record("mu.world.name", name);
        }
        None => {}
    }
    span
}

/// The target of the counts, which the metrics layer of the binary reads. It is the text of
/// `METRICS_TARGET` of `mu-core`, which `mu-client` does not depend on.
pub const METRICS_TARGET: &str = "mu::metrics";

/// The span of one open of the transport `transport`. The open records the status of a failure.
pub(crate) fn open_span(transport: &'static str) -> Span {
    tracing::info_span!(
        "transport.open",
        mu.transport = transport,
        otel.status_code = tracing::field::Empty,
    )
}

/// Counts one call of `method` with no answer in time.
pub(crate) fn no_answer(method: &'static str) {
    tracing::event!(
        target: METRICS_TARGET,
        tracing::Level::INFO,
        "monotonic_counter.mu.client.calls.no_answer" = 1_u64,
        rpc.method = method,
    );
}

/// Counts one end of the event stream: `ended` with no error, else `failed`.
pub(crate) fn stream_lost(end: &'static str) {
    tracing::event!(
        target: METRICS_TARGET,
        tracing::Level::INFO,
        "monotonic_counter.mu.client.stream.losses" = 1_u64,
        mu.stream.end = end,
    );
}

/// Marks `span` as failed if `result` is an error: the status and the name of the code, never
/// the message.
pub(crate) fn ended<T>(span: &Span, result: Result<T, ClientError>) -> Result<T, ClientError> {
    if let Err(error) = &result {
        span.record("otel.status_code", "ERROR");
        span.record("rpc.connect_rpc.error_code", error.code_name());
    }
    result
}

/// An open stream, with the span of its call until the first message. The server sends a refusal
/// as the first message, after an open with no error.
pub(crate) struct Opened<S> {
    pub(crate) stream: S,
    span: Option<Span>,
}

impl<S> Opened<S> {
    /// Gives `message`, a message of the stream. The first one ends the span of the call, and
    /// marks it as failed if the message is an error.
    pub(crate) fn read<T>(&mut self, message: Result<T, ConnectError>) -> Result<T, ClientError> {
        let message = message.map_err(ClientError::from);
        match self.span.take() {
            Some(span) => ended(&span, message),
            None => message,
        }
    }
}

/// The open of the stream of the method of `spec`, in the span of the call.
pub(crate) async fn opened<S>(
    spec: Spec,
    open: impl Future<Output = Result<S, ConnectError>>,
) -> Result<Opened<S>, ClientError> {
    let span = call_span(spec, None);
    let result = open
        .instrument(span.clone())
        .await
        .map_err(ClientError::from);
    let stream = ended(&span, result)?;
    Ok(Opened {
        stream,
        span: Some(span),
    })
}
