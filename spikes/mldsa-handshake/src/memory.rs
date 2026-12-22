//! A handshake between two `rustls` connections in memory, with no socket. It counts the bytes
//! and the flights.

use std::sync::Arc;

use rustls::pki_types::ServerName;
use rustls::{
    ClientConfig, ClientConnection, Connection, Error, ServerConfig, ServerConnection, Side,
};

/// A handshake that ended, with success or with an error of one side.
pub struct Done {
    pub client: ClientConnection,
    pub server: ServerConnection,
    pub client_bytes: usize,
    pub server_bytes: usize,
    /// The number of times that one side sent bytes.
    pub flights: usize,
    /// The first error, and the side that found it.
    pub error: Option<(Side, Error)>,
    /// What the other side then reads: the alert of the side that failed.
    pub alert: Option<Error>,
}

/// Moves the bytes that `from` has to send into `to`.
fn carry(from: &mut Connection, to: &mut Connection) -> Result<usize, Error> {
    let mut bytes = Vec::new();
    while from.wants_write() {
        from.write_tls(&mut bytes).expect("a write to memory");
    }
    let mut rest = bytes.as_slice();
    while !rest.is_empty() {
        to.read_tls(&mut rest).expect("a read from memory");
        to.process_new_packets()?;
    }
    Ok(bytes.len())
}

/// Runs one handshake until neither side has more to send, or until a side fails.
#[must_use]
pub fn handshake(client: &Arc<ClientConfig>, server: &Arc<ServerConfig>) -> Done {
    let name = ServerName::try_from("mu").expect("a valid name");
    let client = ClientConnection::new(Arc::clone(client), name).expect("a client");
    let server = ServerConnection::new(Arc::clone(server)).expect("a server");
    let mut client = Connection::Client(client);
    let mut server = Connection::Server(server);
    let (mut client_bytes, mut server_bytes, mut flights) = (0, 0, 0);
    let (mut error, mut alert) = (None, None);
    while error.is_none() && (client.wants_write() || server.wants_write()) {
        let from_client = client.wants_write();
        let moved = if from_client {
            carry(&mut client, &mut server)
        } else {
            carry(&mut server, &mut client)
        };
        flights += 1;
        match moved {
            Ok(count) if from_client => client_bytes += count,
            Ok(count) => server_bytes += count,
            Err(found) if from_client => {
                error = Some((Side::Server, found));
                alert = carry(&mut server, &mut client).err();
            }
            Err(found) => {
                error = Some((Side::Client, found));
                alert = carry(&mut client, &mut server).err();
            }
        }
    }
    let (Connection::Client(client), Connection::Server(server)) = (client, server) else {
        unreachable!("each side keeps its kind")
    };
    Done {
        client,
        server,
        client_bytes,
        server_bytes,
        flights,
        error,
        alert,
    }
}
