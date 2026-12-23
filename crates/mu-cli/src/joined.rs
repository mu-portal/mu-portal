//! The servers that this device joined: the pairing file, and the way to one of its servers.

use std::path::PathBuf;
use std::time::Duration;

use mu_config::DeviceName;
use mu_remote::store::{JoinedServer, PairingFile};
use mu_remote::transport::RemoteTransport;

use crate::journal::data_dir;

/// The path of the pairing file, or none with no data directory and no home directory.
#[must_use]
pub fn pairing_path() -> Option<PathBuf> {
    let dir = data_dir(std::env::var_os("XDG_DATA_HOME"), std::env::var_os("HOME"))?;
    Some(dir.join("pairing.db"))
}

/// The pairing file of this device, or none if this device has no key yet. The first `mu join`
/// makes the file, so a file can hold no server.
pub(crate) fn open() -> Result<Option<PairingFile>, String> {
    pairing_path().map_or(Ok(None), |path| {
        PairingFile::open(&path).map_err(|error| error.to_string())
    })
}

/// The joined servers of `file`, or none for no file.
pub(crate) fn servers_of(file: Option<&PairingFile>) -> Result<Vec<JoinedServer>, String> {
    file.map_or(Ok(Vec::new()), |file| {
        file.servers().map_err(|error| error.to_string())
    })
}

/// The name of the only joined server, or none if the device joined no server.
///
/// # Errors
///
/// The text of a file that does not open, or a text that names each server if the device joined
/// more than one.
pub fn only_server() -> Result<Option<DeviceName>, String> {
    let mut servers = servers_of(open()?.as_ref())?;
    if servers.len() > 1 {
        return Err(format!(
            "this device joined more than one server: set --server to mu:// and one of {}",
            names(&servers)
        ));
    }
    Ok(servers.pop().map(|server| server.name))
}

/// The transport to the joined server `name`, with `wait` as the longest wait of an open.
///
/// # Errors
///
/// The text of a file that does not open, or a text that names the joined servers if none of
/// them has the name.
pub fn transport(name: &str, wait: Duration) -> Result<RemoteTransport, String> {
    let file = open()?;
    let mut servers = servers_of(file.as_ref())?;
    let at = servers
        .iter()
        .position(|server| server.name.as_str() == name);
    let (Some(file), Some(at)) = (file, at) else {
        return Err(unknown(name, &servers));
    };
    RemoteTransport::new(&file, servers.swap_remove(at), wait).map_err(|error| error.to_string())
}

/// The names of `servers`, for a message.
fn names(servers: &[JoinedServer]) -> String {
    let names: Vec<_> = servers.iter().map(|server| server.name.as_str()).collect();
    names.join(", ")
}

/// The text for a server `name` that is none of `servers`.
pub(crate) fn unknown(name: &str, servers: &[JoinedServer]) -> String {
    if servers.is_empty() {
        format!("this device did not join the server {name}, and it joined no other server")
    } else {
        format!(
            "this device did not join the server {name}: it joined {}",
            names(servers)
        )
    }
}
