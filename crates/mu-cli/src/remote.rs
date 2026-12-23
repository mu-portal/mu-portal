//! One call to a running server for a verb that never starts one, such as `mu config` and
//! `mu layout`.

use std::fs;

use mu_client::PortalClient;
use mu_identity::private_file::{checked_dir, current_uid};

use crate::bootstrap::Server;
use crate::client::answered;
use crate::socket::socket_dir;

/// Runs `call` with the client of `server` on a new runtime. The directory of the socket must
/// be private to this user.
///
/// # Errors
///
/// The text of the error of the directory check, of the runtime, or of the call.
pub fn call<T, F: Future<Output = Result<T, mu_client::ClientError>>>(
    server: &Server,
    call: impl FnOnce(PortalClient) -> F,
) -> Result<T, String> {
    run(server, async |client| {
        answered(&server.url, server.wait, call(client)).await
    })
}

/// As [`call`], for a verb that makes more than one call and bounds each one itself.
///
/// # Errors
///
/// The text of the error of the directory check, of the runtime, or of `work`.
pub fn run<T>(
    server: &Server,
    work: impl AsyncFnOnce(PortalClient) -> Result<T, String>,
) -> Result<T, String> {
    let dir = socket_dir(&server.socket);
    if fs::symlink_metadata(dir).is_ok() {
        checked_dir(dir, current_uid()).map_err(|error| error.to_string())?;
    }
    let runtime = tokio::runtime::Runtime::new().map_err(|error| error.to_string())?;
    runtime.block_on(async { work(PortalClient::unix(&server.socket).without_limit()).await })
}
