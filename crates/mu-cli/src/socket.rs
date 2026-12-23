//! The socket path of the server and the private directory that holds it.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use clap::Args;
use mu_identity::private_file::{PrivatePathError, current_uid, private_dir};

use crate::env_path::{PathValue, parse_path, xdg_base};

/// The variable that names the socket.
pub const SOCKET_ENV: &str = "MU_SOCKET";

/// The path of the socket: `--socket`, then `MU_SOCKET`, then the default.
#[derive(Clone, Debug, Default, Args)]
pub struct SocketArgs {
    /// The Unix socket of the server
    #[arg(long, env = SOCKET_ENV, value_name = "PATH", value_parser = parse_path)]
    socket: Option<PathValue>,
}

impl SocketArgs {
    /// The socket path, with `runtime_dir` as the value of `XDG_RUNTIME_DIR`.
    #[must_use]
    pub fn path(&self, runtime_dir: Option<OsString>, uid: u32) -> PathBuf {
        self.socket
            .as_ref()
            .and_then(PathValue::path)
            .map_or_else(|| default_socket(runtime_dir, uid), Path::to_path_buf)
    }

    /// The socket path from the environment of the process.
    #[must_use]
    pub fn resolve(&self) -> PathBuf {
        self.path(std::env::var_os("XDG_RUNTIME_DIR"), current_uid())
    }

    /// The absolute socket path, after [`private_dir`] accepts its directory. A relative path
    /// is relative to the working directory.
    ///
    /// # Errors
    ///
    /// A [`PrivatePathError`] that names the directory.
    pub fn private_socket(&self) -> Result<PathBuf, PrivatePathError> {
        let socket = self.resolve();
        let socket = std::path::absolute(&socket).map_err(|source| PrivatePathError::Io {
            path: socket.clone(),
            source,
        })?;
        private_dir(socket_dir(&socket), current_uid())?;
        Ok(socket)
    }
}

/// The directory of an absolute socket path.
#[must_use]
pub fn socket_dir(socket: &Path) -> &Path {
    socket.parent().unwrap_or_else(|| Path::new("/"))
}

/// `server.sock` in `mu` under the runtime directory. An empty or relative runtime directory
/// counts as unset, and then the directory is `mu-<uid>` under the temporary directory.
#[must_use]
pub fn default_socket(runtime_dir: Option<OsString>, uid: u32) -> PathBuf {
    let dir = match xdg_base(runtime_dir) {
        Some(runtime) => runtime.join("mu"),
        None => std::env::temp_dir().join(format!("mu-{uid}")),
    };
    dir.join("server.sock")
}

#[cfg(test)]
mod tests {
    use super::*;

    const UID: u32 = 501;

    fn under_tmp() -> PathBuf {
        std::env::temp_dir().join("mu-501/server.sock")
    }

    #[test]
    fn default_socket_under_runtime_dir_path() {
        let path = default_socket(Some("/run/user/501".into()), UID);
        assert_eq!(path, Path::new("/run/user/501/mu/server.sock"));
    }

    #[test]
    fn default_socket_without_runtime_dir() {
        assert_eq!(default_socket(None, UID), under_tmp());
    }

    #[test]
    fn empty_runtime_dir_counts_as_unset() {
        assert_eq!(default_socket(Some(OsString::new()), UID), under_tmp());
    }

    #[test]
    fn relative_runtime_dir_counts_as_unset() {
        assert_eq!(default_socket(Some("run/user".into()), UID), under_tmp());
    }

    #[test]
    fn empty_socket_env_counts_as_unset() {
        let args = SocketArgs {
            socket: Some(parse_path("").unwrap()),
        };
        let path = args.path(Some("/run/user/501".into()), UID);
        assert_eq!(path, Path::new("/run/user/501/mu/server.sock"));
    }
}
