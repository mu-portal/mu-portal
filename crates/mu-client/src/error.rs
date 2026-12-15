//! The error of a call.

use connectrpc::ConnectError;
use thiserror::Error;

/// A failed call. `code` is the name of the `ConnectRPC` code, for example `not_found`.
#[derive(Clone, Debug, Error, PartialEq, Eq)]
#[error("{code}: {message}")]
pub struct ClientError {
    /// The name of the code.
    pub code: &'static str,
    /// The message of the server.
    pub message: String,
}

impl From<ConnectError> for ClientError {
    fn from(error: ConnectError) -> Self {
        Self {
            code: error.code.as_str(),
            message: error.message.unwrap_or_default(),
        }
    }
}
