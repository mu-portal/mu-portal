//! The token of a link: it proves that a device got the link.

use std::fmt;

use aws_lc_rs::constant_time::verify_slices_are_equal;
use secrecy::{ExposeSecret as _, SecretBox};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::key::KeyError;

type Bytes = [u8; 16];

/// 128 random bits, good for one pairing. Its `Debug` shows nothing of them.
pub struct Token(SecretBox<Bytes>);

impl Token {
    /// A new random token.
    ///
    /// # Errors
    ///
    /// [`KeyError::Generate`] if the library gives no random bytes.
    pub fn generate() -> Result<Self, KeyError> {
        let mut bytes = Bytes::default();
        aws_lc_rs::rand::fill(&mut bytes).map_err(|_| KeyError::Generate)?;
        Ok(Self(SecretBox::new(Box::new(bytes))))
    }

    /// Whether both tokens are the same, in a time that does not depend on their bytes.
    #[must_use]
    pub fn matches(&self, other: &Self) -> bool {
        verify_slices_are_equal(self.0.expose_secret(), other.0.expose_secret()).is_ok()
    }
}

impl Clone for Token {
    fn clone(&self) -> Self {
        Self(SecretBox::new(Box::new(*self.0.expose_secret())))
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token")
    }
}

impl Serialize for Token {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.expose_secret().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Token {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Bytes::deserialize(deserializer).map(|bytes| Self(SecretBox::new(Box::new(bytes))))
    }
}
