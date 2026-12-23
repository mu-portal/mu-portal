//! The ways to reach a server over iroh: its relays and its addresses.

use std::collections::BTreeSet;
use std::fmt;
use std::net::{Ipv4Addr, SocketAddr};

use iroh::{EndpointAddr, EndpointId, RelayMap, RelayMode, RelayUrl, TransportAddr};
use serde::{Deserialize, Deserializer, Serialize, de};
use thiserror::Error;

use crate::endpoint::Sockets;

/// The most addresses of a server that a link or a message holds, without the loopback address.
pub const ADDRESSES_MAX: usize = 8;

/// The default relays of this build.
fn built_in() -> RelayMap {
    iroh::defaults::prod::default_relay_map()
}

/// Which relays a server uses. A link holds the place of the case in this list, so a change of the
/// order needs a new version of the links.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RelayChoice {
    /// The default relays of its build.
    BuiltIn,
    /// Relays that the owner named.
    Named,
    /// None.
    Off,
}

impl RelayChoice {
    const ALL: [Self; 3] = [Self::BuiltIn, Self::Named, Self::Off];

    /// The name of the case in a file.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::BuiltIn => "built-in",
            Self::Named => "named",
            Self::Off => "off",
        }
    }

    /// The case with the name `name`.
    #[must_use]
    pub fn of_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|choice| choice.name() == name)
    }
}

/// The relays that a server uses.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Relays {
    /// The default relays of the build.
    #[default]
    BuiltIn,
    /// The relays that the owner named. An empty list is no relay.
    Named(Vec<RelayUrl>),
}

/// A text that is no URL of a relay.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[error("each relay is an https:// URL")]
pub struct NoRelay;

fn is_https(url: &RelayUrl) -> bool {
    url.scheme() == "https"
}

/// Reads the relays of a link, of a message or of a file.
///
/// # Errors
///
/// An error of `from`, also for a URL that is no `https` URL.
pub fn https_relays<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<RelayUrl>, D::Error> {
    let urls = Vec::<RelayUrl>::deserialize(from)?;
    if urls.iter().all(is_https) {
        Ok(urls)
    } else {
        Err(de::Error::custom(NoRelay))
    }
}

impl Relays {
    /// The relays that the owner named in `urls`. An empty list is no relay.
    ///
    /// # Errors
    ///
    /// [`NoRelay`] for a text that is no `https` URL.
    pub fn named(urls: &[String]) -> Result<Self, NoRelay> {
        urls.iter()
            .map(|url| url.parse::<RelayUrl>().ok().filter(is_https).ok_or(NoRelay))
            .collect::<Result<_, _>>()
            .map(Self::Named)
    }

    /// Which of the three cases the relays are.
    #[must_use]
    pub const fn choice(&self) -> RelayChoice {
        match self {
            Self::BuiltIn => RelayChoice::BuiltIn,
            Self::Named(urls) if urls.is_empty() => RelayChoice::Off,
            Self::Named(_) => RelayChoice::Named,
        }
    }

    /// The URL of each relay.
    #[must_use]
    pub fn urls(&self) -> Vec<RelayUrl> {
        match self {
            Self::BuiltIn => built_in().urls(),
            Self::Named(urls) => urls.clone(),
        }
    }

    /// The relays for the start of an endpoint.
    pub(crate) fn mode(&self) -> RelayMode {
        mode(self.choice(), self.urls())
    }
}

fn mode(choice: RelayChoice, urls: Vec<RelayUrl>) -> RelayMode {
    match choice {
        RelayChoice::Off => RelayMode::Disabled,
        RelayChoice::BuiltIn => {
            let map = built_in();
            map.extend(&RelayMap::from_iter(
                urls.into_iter().filter(|url| !map.contains(url)),
            ));
            RelayMode::Custom(map)
        }
        RelayChoice::Named => RelayMode::Custom(RelayMap::from_iter(urls)),
    }
}

/// How a device reaches a server. Its `Debug` shows no key and no address. A link holds the fields
/// in this order, so a change of them needs a new version of the links.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reach {
    /// The iroh key of the server. It finds the server, and it proves nothing.
    pub endpoint: EndpointId,
    /// Which relays the server uses.
    pub choice: RelayChoice,
    /// The relays that the server gave.
    #[serde(deserialize_with = "https_relays")]
    pub relays: Vec<RelayUrl>,
    /// The addresses that the server gave.
    pub addresses: Vec<SocketAddr>,
}

impl Reach {
    /// The relays that a device tries: those of the server, and for a server with the default
    /// relays also those of this build.
    pub(crate) fn mode(&self) -> RelayMode {
        mode(self.choice, self.relays.clone())
    }

    /// The URL of each relay that a device tries.
    #[must_use]
    pub fn tried_relays(&self) -> BTreeSet<RelayUrl> {
        self.mode().relay_map().urls()
    }

    /// The sockets that a device needs: the loopback address alone, if the server is on the same
    /// machine and nothing else leads to it.
    #[must_use]
    pub fn sockets(&self) -> Sockets {
        let has_address = !self.addresses.is_empty();
        let mut addresses = self.addresses.iter();
        let relays = self.tried_relays();
        let is_local = has_address
            && addresses.all(|address| address.ip() == Ipv4Addr::LOCALHOST)
            && relays.iter().all(|url| url.host_str() == Some("127.0.0.1"));
        if is_local {
            Sockets::Loopback
        } else {
            Sockets::Every
        }
    }

    /// The address that a device dials. iroh tries each part of it.
    #[must_use]
    pub fn address(&self) -> EndpointAddr {
        let relays = self.tried_relays().into_iter().map(TransportAddr::Relay);
        let addresses = self.addresses.iter().copied().map(TransportAddr::Ip);
        EndpointAddr::from_parts(self.endpoint, relays.chain(addresses))
    }
}

impl fmt::Debug for Reach {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Reach")
            .field("choice", &self.choice)
            .field("relays", &self.relays.len())
            .field("addresses", &self.addresses.len())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use iroh::SecretKey;

    use super::*;

    fn relay() -> RelayUrl {
        "https://relay.example.org".parse().unwrap()
    }

    fn reach(choice: RelayChoice, relays: Vec<RelayUrl>) -> Reach {
        Reach {
            endpoint: SecretKey::generate().public(),
            choice,
            relays,
            addresses: vec!["192.0.2.7:4000".parse().unwrap()],
        }
    }

    fn dialed(reach: &Reach) -> Vec<RelayUrl> {
        reach.address().relay_urls().cloned().collect()
    }

    #[test]
    fn the_dialed_address_holds_the_stored_and_the_built_in_relays() {
        let dialed = dialed(&reach(RelayChoice::BuiltIn, vec![relay()]));
        assert!(dialed.contains(&relay()));
        let built_in: Vec<RelayUrl> = built_in().urls();
        assert_ne!(built_in, []);
        assert!(built_in.iter().all(|url| dialed.contains(url)));
    }

    #[test]
    fn only_a_server_on_the_same_machine_needs_the_loopback_address_alone() {
        let near = "127.0.0.1:4000";
        let far = "192.0.2.7:4000";
        let near_relay = || vec!["https://127.0.0.1:9".parse().unwrap()];
        for (choice, relays, addresses, sockets) in [
            (RelayChoice::Off, vec![], vec![near], Sockets::Loopback),
            (
                RelayChoice::Named,
                near_relay(),
                vec![near],
                Sockets::Loopback,
            ),
            (
                RelayChoice::Named,
                vec![relay()],
                vec![near],
                Sockets::Every,
            ),
            (RelayChoice::BuiltIn, vec![], vec![near], Sockets::Every),
            (RelayChoice::Off, vec![], vec![near, far], Sockets::Every),
            (RelayChoice::Off, vec![], vec![], Sockets::Every),
        ] {
            let mut reach = reach(choice, relays);
            reach.addresses = addresses.iter().map(|text| text.parse().unwrap()).collect();
            assert_eq!(reach.sockets(), sockets, "{choice:?} {addresses:?}");
        }
    }

    #[test]
    fn a_named_relay_leaves_out_the_built_in_ones() {
        assert_eq!(dialed(&reach(RelayChoice::Named, vec![relay()])), [relay()]);
    }

    #[test]
    fn a_server_with_no_relay_gives_an_address_with_none() {
        let reach = reach(Relays::Named(Vec::new()).choice(), Vec::new());
        assert_eq!(dialed(&reach), []);
        assert_eq!(reach.address().ip_addrs().count(), 1);
        assert!(matches!(reach.mode(), RelayMode::Disabled));
        assert!(matches!(
            Relays::Named(Vec::new()).mode(),
            RelayMode::Disabled
        ));
    }
}
