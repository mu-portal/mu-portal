//! The start of an iroh endpoint, for a server and for a device. No endpoint publishes its
//! address or reads a directory.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Duration;

use iroh::endpoint::{
    BindOpts, Builder, Connection, ConnectionError, QuicTransportConfig, presets,
};
use iroh::{Endpoint, RelayUrl, SecretKey, Watcher as _};
use thiserror::Error;

use crate::relays::{ADDRESSES_MAX, Reach, RelayChoice, Relays};

/// The protocol name of the iroh connections of `mu`. The TLS inside the stream names what a
/// connection is for.
pub const ALPN: &[u8] = b"mu/1";

/// How long a connection lives with no packet of the other side. iroh sends one more often. So a
/// side learns after this time that the other one was killed or has no network.
const SILENCE_MAX: Duration = Duration::from_secs(15);

/// iroh opened no socket. The error does not say more, because the text of iroh can hold an
/// address.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[error("no UDP socket for iroh could be opened")]
pub struct StartError;

/// The addresses of the machine on which an endpoint opens its sockets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sockets {
    /// Every address, so that another machine can reach the endpoint.
    #[default]
    Every,
    /// Only `127.0.0.1`. No packet of the network arrives, so no firewall asks about the program.
    Loopback,
}

fn builder() -> Builder {
    let silence = SILENCE_MAX.try_into().ok();
    let transport = QuicTransportConfig::builder()
        .max_idle_timeout(silence)
        .build();
    Endpoint::builder(presets::Minimal).transport_config(transport)
}

/// Starts the endpoint of a server with the stored `key` on `sockets`. If `port` is taken, the
/// endpoint gets another port. [`port`] tells which one.
///
/// # Errors
///
/// [`StartError`] if no socket opens.
pub async fn serve(
    key: &SecretKey,
    relays: &Relays,
    port: Option<u16>,
    sockets: Sockets,
) -> Result<Endpoint, StartError> {
    let start = |port| {
        let builder = builder()
            .secret_key(key.clone())
            .alpns(vec![ALPN.to_vec()])
            .relay_mode(relays.mode());
        async move {
            let builder = match sockets {
                Sockets::Every => {
                    // A machine with no IPv6 has the IPv4 socket alone.
                    let optional = BindOpts::default().set_is_required(false);
                    builder
                        .bind_addr((Ipv4Addr::UNSPECIFIED, port))
                        .and_then(|builder| {
                            builder.bind_addr_with_opts((Ipv6Addr::UNSPECIFIED, port), optional)
                        })
                        .map_err(|_| StartError)?
                }
                Sockets::Loopback => on_loopback(builder, port)?,
            };
            builder.bind().await.map_err(|_| StartError)
        }
    };
    match port {
        Some(port) => match start(port).await {
            Ok(endpoint) => Ok(endpoint),
            Err(_) => start(0).await,
        },
        None => start(0).await,
    }
}

/// `builder` with one socket, at `port` of the loopback address.
fn on_loopback(builder: Builder, port: u16) -> Result<Builder, StartError> {
    builder
        .clear_ip_transports()
        .bind_addr((Ipv4Addr::LOCALHOST, port))
        .map_err(|_| StartError)
}

/// Starts the endpoint of a device for the server of `reach`, with a new key and only the relays
/// and the sockets that `reach` needs.
///
/// # Errors
///
/// [`StartError`] if no socket opens.
pub async fn dial(reach: &Reach) -> Result<Endpoint, StartError> {
    let mut builder = builder().relay_mode(reach.mode());
    if reach.sockets() == Sockets::Loopback {
        builder = on_loopback(builder, 0)?;
    }
    builder.bind().await.map_err(|_| StartError)
}

/// The UDP port of `endpoint` for IPv4.
#[must_use]
pub fn port(endpoint: &Endpoint) -> Option<u16> {
    let sockets = endpoint.bound_sockets();
    let socket = sockets.iter().find(|socket| socket.is_ipv4())?;
    Some(socket.port())
}

/// Waits until a device can reach `endpoint`: over its first relay, or with no relay at an
/// address of the machine. It can wait without an end, so the caller sets a limit.
pub async fn reachable(endpoint: &Endpoint, relays: &Relays) {
    if relays.choice() != RelayChoice::Off {
        return endpoint.online().await;
    }
    let mut address = endpoint.watch_addr();
    while address.get().ip_addrs().next().is_none() {
        if address.updated().await.is_err() {
            return;
        }
    }
}

/// Every way to reach `endpoint`, for a paired device.
#[must_use]
pub fn reach(endpoint: &Endpoint, relays: &Relays) -> Reach {
    Reach {
        endpoint: endpoint.id(),
        choice: relays.choice(),
        relays: relays.urls(),
        addresses: addresses(endpoint),
    }
}

/// The shortest way to reach `endpoint`, for a link: its connected relay. With no connected
/// relay, it is the addresses, and the relays that the owner named: a device knows only the
/// built-in ones.
#[must_use]
pub fn reach_of_link(endpoint: &Endpoint, relays: &Relays) -> Reach {
    // The address of an endpoint also names a relay that is down.
    let statuses = endpoint.home_relay_status().get();
    let connected: Vec<RelayUrl> = statuses
        .iter()
        .filter(|relay| relay.is_connected())
        .map(|relay| relay.url().clone())
        .collect();
    let choice = relays.choice();
    let (relays, addresses) = if !connected.is_empty() {
        (connected, Vec::new())
    } else if choice == RelayChoice::Named {
        (relays.urls(), addresses(endpoint))
    } else {
        (Vec::new(), addresses(endpoint))
    };
    Reach {
        endpoint: endpoint.id(),
        choice,
        relays,
        addresses,
    }
}

/// Why a server closed the connection of a device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Close {
    /// The connection did its work, or the server stops.
    Done,
    /// The server does not accept the key of the device.
    NotAccepted,
    /// The device paired again, so it connects again with its new scope.
    PairedAgain,
    /// The server cannot read its devices now, so it does not know the device.
    Unsure,
}

impl Close {
    const ALL: [Self; 4] = [
        Self::Done,
        Self::NotAccepted,
        Self::PairedAgain,
        Self::Unsure,
    ];

    /// The number of the reason, which the other side reads. Builds of different versions share
    /// these numbers, so a number never changes. iroh closes with 0 at the end of an endpoint.
    const fn code(self) -> u32 {
        match self {
            Self::Done => 0,
            Self::NotAccepted => 1,
            Self::PairedAgain => 2,
            Self::Unsure => 3,
        }
    }

    /// The name of the reason, which goes over the connection for a person who reads it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Done => "done",
            Self::NotAccepted => "not-accepted",
            Self::PairedAgain => "paired-again",
            Self::Unsure => "unsure",
        }
    }

    /// Closes `connection` for this reason. No byte passes after it.
    pub fn close(self, connection: &Connection) {
        connection.close(self.code().into(), self.name().as_bytes());
    }

    /// The reason that the other side of `connection` gave, or none for an open connection and
    /// for one that ended in another way.
    #[must_use]
    pub fn of(connection: &Connection) -> Option<Self> {
        let Some(ConnectionError::ApplicationClosed(close)) = connection.close_reason() else {
            return None;
        };
        Self::ALL
            .into_iter()
            .find(|reason| close.error_code == reason.code().into())
    }
}

/// Up to [`ADDRESSES_MAX`] addresses of `endpoint`, and the loopback address for a device on the
/// same machine.
fn addresses(endpoint: &Endpoint) -> Vec<SocketAddr> {
    let loopback =
        port(endpoint).map(|port| SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port));
    let address = endpoint.addr();
    address
        .ip_addrs()
        .copied()
        .filter(|address| !address.ip().is_loopback())
        .take(ADDRESSES_MAX)
        .chain(loopback)
        .collect()
}

#[cfg(test)]
mod tests {
    use std::net::UdpSocket;

    use super::*;

    #[tokio::test]
    async fn a_taken_port_gives_another_port() {
        let relays = Relays::Named(Vec::new());
        let key = SecretKey::generate();
        let taken = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let wanted = taken.local_addr().unwrap().port();

        let other = serve(&key, &relays, Some(wanted), Sockets::Loopback)
            .await
            .unwrap();
        assert!(port(&other).is_some_and(|port| port != wanted));
        other.close().await;

        drop(taken);
        let same = serve(&key, &relays, Some(wanted), Sockets::Loopback)
            .await
            .unwrap();
        assert_eq!(port(&same), Some(wanted));
        same.close().await;
    }

    #[tokio::test]
    async fn the_link_of_a_silent_relay_has_the_addresses_too() {
        // Nothing listens at the discard port of this machine.
        let relays = Relays::Named(vec!["https://127.0.0.1:9".parse().unwrap()]);
        let server = serve(&SecretKey::generate(), &relays, None, Sockets::Loopback)
            .await
            .unwrap();
        let reach = reach_of_link(&server, &relays);
        assert_eq!(reach.relays, relays.urls());
        assert_ne!(reach.addresses, []);
        server.close().await;
    }

    #[test]
    fn the_numbers_of_the_reasons_stay() {
        assert_eq!(Close::ALL.map(Close::code), [0, 1, 2, 3]);
    }

    #[tokio::test]
    async fn a_link_with_no_relay_has_the_addresses_of_the_machine() {
        let relays = Relays::Named(Vec::new());
        let server = serve(&SecretKey::generate(), &relays, None, Sockets::Every)
            .await
            .unwrap();
        reachable(&server, &relays).await;
        let reach = reach_of_link(&server, &relays);
        assert!((2..=ADDRESSES_MAX + 1).contains(&reach.addresses.len()));
        assert_eq!(reach.sockets(), Sockets::Every);
        server.close().await;
    }

    #[tokio::test]
    async fn a_device_reaches_a_server_on_the_loopback_address() {
        let relays = Relays::Named(Vec::new());
        let server = serve(&SecretKey::generate(), &relays, None, Sockets::Loopback)
            .await
            .unwrap();
        reachable(&server, &relays).await;
        let reach = reach_of_link(&server, &relays);

        let device = dial(&reach).await.unwrap();
        for endpoint in [&server, &device] {
            let sockets = endpoint.bound_sockets();
            assert!(
                sockets.iter().all(|socket| socket.ip().is_loopback()),
                "{sockets:?}"
            );
        }
        let accept = async { server.accept().await.unwrap().await.unwrap() };
        let connect = device.connect(reach.address(), ALPN);
        let (accepted, connected) = tokio::join!(accept, connect);
        let connection = connected.unwrap();
        assert_eq!(connection.remote_id(), server.id());
        assert_eq!(accepted.remote_id(), device.id());

        assert_eq!(Close::of(&connection), None);
        Close::PairedAgain.close(&accepted);
        connection.closed().await;
        assert_eq!(Close::of(&connection), Some(Close::PairedAgain));
        tokio::join!(device.close(), server.close());
    }
}
