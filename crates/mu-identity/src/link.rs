//! The link of a pairing: one line that a person carries from the server to the device.

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use mu_config::DeviceName;
use secrecy::{ExposeSecret as _, SecretString};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::key::KeyHash;
use crate::relays::Reach;
use crate::token::Token;

/// The start of each link.
pub const START: &str = "mu://pair/";

/// The version of the links of this build. It goes up with each change of the bytes of [`Parts`],
/// also inside [`Reach`].
const VERSION: u32 = 1;

/// What a link holds. Its `Debug` shows no secret.
#[derive(Clone, Debug)]
pub struct Link {
    /// The hash of the server key.
    pub server: KeyHash,
    /// How the device reaches the server.
    pub reach: Reach,
    /// The proof that the device got the link.
    pub token: Token,
    /// The name of the server.
    pub name: DeviceName,
}

/// The parts of a link, in the order of its bytes.
#[derive(Serialize, Deserialize)]
struct Parts {
    server: [u8; 32],
    reach: Reach,
    token: Token,
    name: String,
}

/// A text that is no link for this build. It never holds the text, which can be a secret.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum LinkError {
    /// The text is no link.
    #[error("the text is no link of mu pair")]
    NotALink,
    /// A later build made the link.
    #[error("a newer mu made this link, so update mu on this device")]
    Later,
}

impl Link {
    /// The link as one line, with no line end: the start, the version, and the parts in base64.
    /// No character of it needs a quote in a shell.
    ///
    /// # Errors
    ///
    /// [`LinkError::NotALink`] if the parts have no text form.
    pub fn text(&self) -> Result<SecretString, LinkError> {
        let parts = Parts {
            server: *self.server.as_bytes(),
            reach: self.reach.clone(),
            token: self.token.clone(),
            name: self.name.as_str().to_owned(),
        };
        let bytes = postcard::to_stdvec(&parts).map_err(|_| LinkError::NotALink)?;
        Ok(format!("{START}{VERSION}/{}", URL_SAFE_NO_PAD.encode(bytes)).into())
    }

    /// The link in `text`. White space around it does not count.
    ///
    /// # Errors
    ///
    /// A [`LinkError`] that says what is wrong, and does not hold the text.
    pub fn parse(text: &SecretString) -> Result<Self, LinkError> {
        let rest = text
            .expose_secret()
            .trim()
            .strip_prefix(START)
            .ok_or(LinkError::NotALink)?;
        let (version, parts) = rest.split_once('/').ok_or(LinkError::NotALink)?;
        match version.parse::<u32>() {
            Ok(VERSION) => {}
            Ok(later) if later > VERSION => return Err(LinkError::Later),
            _ => return Err(LinkError::NotALink),
        }
        let parts: Parts = URL_SAFE_NO_PAD
            .decode(parts)
            .ok()
            .and_then(|bytes| postcard::from_bytes(&bytes).ok())
            .ok_or(LinkError::NotALink)?;
        Ok(Self {
            server: KeyHash::new(parts.server),
            reach: parts.reach,
            token: parts.token,
            name: DeviceName::new(&parts.name).map_err(|_| LinkError::NotALink)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use iroh::SecretKey;

    use super::*;
    use crate::relays::RelayChoice;

    const VERSION_1: &str = "mu://pair/1/BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwf9FyQ4WqDHW2T7eM1gL6HZkf3r92sTxY7XAurINen2GAEBGmh0dHBzOi8vcmVsYXkuZXhhbXBsZS5vcmcvAQDAAAIHoB-KpOW8aDX1NaL38iGE6sQiBGRlc2s";

    fn link() -> Link {
        Link {
            server: KeyHash::new([7; 32]),
            reach: Reach {
                endpoint: SecretKey::generate().public(),
                choice: RelayChoice::Named,
                relays: vec!["https://relay.example.org".parse().unwrap()],
                addresses: vec!["192.0.2.7:4000".parse().unwrap()],
            },
            token: Token::generate().unwrap(),
            name: DeviceName::new("desk").unwrap(),
        }
    }

    fn text(link: &Link) -> String {
        link.text().unwrap().expose_secret().to_owned()
    }

    #[test]
    fn a_link_keeps_its_parts() {
        let link = link();
        let text = text(&link);
        assert!(text.starts_with("mu://pair/1/"), "{text}");
        let read = Link::parse(&format!(" {text}\n").into()).unwrap();
        assert_eq!(read.server, link.server);
        assert_eq!(read.reach, link.reach);
        assert_eq!(read.name, link.name);
        assert!(read.token.matches(&link.token));
        assert!(!read.token.matches(&Token::generate().unwrap()));
    }

    /// A link of the first build with version 1. A build that reads version 1 must read it.
    #[test]
    fn a_link_of_version_1_opens() {
        let link = Link::parse(&VERSION_1.to_owned().into()).unwrap();
        assert_eq!(link.server, KeyHash::new([7; 32]));
        assert_eq!(link.name.as_str(), "desk");
        assert_eq!(
            link.reach.endpoint,
            SecretKey::from_bytes(&[9; 32]).public()
        );
        assert_eq!(link.reach.choice, RelayChoice::Named);
        let relay: iroh::RelayUrl = "https://relay.example.org".parse().unwrap();
        assert_eq!(link.reach.relays, [relay]);
        assert_eq!(link.reach.addresses, ["192.0.2.7:4000".parse().unwrap()]);
        assert_eq!(text(&link), VERSION_1);
    }

    #[test]
    fn a_link_of_a_later_version() {
        let later = text(&link()).replace("/1/", "/2/");
        assert_eq!(Link::parse(&later.into()).unwrap_err(), LinkError::Later);
        let other = "mu://pair/2/a-form-of-later".to_owned();
        assert_eq!(Link::parse(&other.into()).unwrap_err(), LinkError::Later);
    }

    #[test]
    fn a_text_that_is_no_link() {
        let whole = text(&link());
        let cut = whole[..whole.len() - 8].to_owned();
        for text in ["", "hello-7d1c", "mu://pair/abc", "mu://desk", &cut] {
            let error = Link::parse(&text.to_owned().into()).unwrap_err();
            assert_eq!(error, LinkError::NotALink, "{text}");
        }
    }

    #[test]
    fn a_link_with_a_relay_that_is_no_https_url() {
        let mut link = link();
        link.reach.relays = vec!["http://relay.example.org".parse().unwrap()];
        let error = Link::parse(&text(&link).into()).unwrap_err();
        assert_eq!(error, LinkError::NotALink);
    }

    #[test]
    fn an_error_never_holds_the_text() {
        for text in [
            "hello-7d1c",
            "mu://pair/1/hello-7d1c",
            "mu://pair/2/hello-7d1c",
        ] {
            let error = Link::parse(&text.to_owned().into()).unwrap_err();
            assert!(!format!("{error} {error:?}").contains("7d1c"), "{error}");
        }
    }

    #[test]
    fn a_debug_shows_no_secret() {
        let link = link();
        let shown = format!("{link:?}");
        let key = crate::key::PrivateKey::generate().unwrap();
        let shown_key = format!("{key:?}");
        let token = postcard::to_stdvec(&link.token).unwrap();
        for bytes in [&token[..], link.reach.endpoint.as_bytes()] {
            assert!(!shown.contains(&hex::encode(bytes)), "{shown}");
            assert!(!shown.contains(&format!("{bytes:?}")), "{shown}");
        }
        assert!(!shown.contains("192.0.2.7"), "{shown}");
        assert_eq!(shown_key, format!("PrivateKey({})", key.public().hash()));
    }
}
