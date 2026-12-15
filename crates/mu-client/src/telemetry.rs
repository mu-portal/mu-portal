//! The spans of the calls of the client. A span field never holds the text of a send or the
//! message of an error.

use connectrpc::ConnectError;
use mu_proto as proto;
use tracing::{Instrument as _, Span};

use crate::ClientError;

/// The span of the kind client of one call of `method`, with `world` if the call names one. It
/// has the name and the attributes of the span of the server for the same call.
pub(crate) fn call_span(method: &'static str, world: Option<&str>) -> Span {
    let service = proto::PORTAL_SERVICE_SERVICE_NAME;
    let span = tracing::info_span!(
        "rpc",
        otel.name = format!("{service}/{method}"),
        otel.kind = "client",
        rpc.system = "connect_rpc",
        rpc.service = service,
        rpc.method = method,
        mu.world = tracing::field::Empty,
        otel.status_code = tracing::field::Empty,
        rpc.connect_rpc.error_code = tracing::field::Empty,
    );
    if let Some(world) = world {
        span.record("mu.world", world);
    }
    span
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

/// The open of the stream of `method`, in its span. The span ends at the open, as the span of
/// the server does.
pub(crate) async fn opened<T>(
    method: &'static str,
    open: impl Future<Output = Result<T, ConnectError>>,
) -> Result<T, ClientError> {
    let span = call_span(method, None);
    let result = open
        .instrument(span.clone())
        .await
        .map_err(ClientError::from);
    ended(&span, result)
}
