//! The key of a server or of a device: one ML-DSA-65 key pair in software.

use std::fmt;
use std::sync::Arc;

use aws_lc_rs::signature::{ML_DSA_65_SIGNING, PqdsaKeyPair};
use rustls::crypto::aws_lc_rs::sign::any_supported_type;
use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::sign::{CertifiedKey, SigningKey};
use rustls::{CommonState, SignatureScheme};
use secrecy::{ExposeSecret as _, SecretSlice};
use sha2::{Digest as _, Sha256};
use thiserror::Error;

/// The one signature scheme of the keys.
pub(crate) const SCHEME: SignatureScheme = SignatureScheme::ML_DSA_65;

/// The kind of a stored key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyKind {
    /// ML-DSA with the parameter set 65.
    MlDsa65,
}

impl KeyKind {
    /// The name of the kind in a file.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::MlDsa65 => "ml-dsa-65",
        }
    }

    /// The kind with the name `name`, or none for a name that this build does not know.
    #[must_use]
    pub fn of_name(name: &str) -> Option<Self> {
        (name == Self::MlDsa65.name()).then_some(Self::MlDsa65)
    }
}

/// A key that this build cannot make or read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum KeyError {
    /// The library made no key.
    #[error("no new key could be made")]
    Generate,
    /// The bytes are no private key of the kind.
    #[error("the stored key is no ML-DSA-65 key")]
    Read,
}

/// The SHA-256 of a public key in the form `SubjectPublicKeyInfo`. It names a device or a server.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KeyHash([u8; 32]);

impl KeyHash {
    /// The hash with these bytes.
    #[must_use]
    pub const fn new(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// The bytes of the hash.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl fmt::Display for KeyHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&hex::encode(self.0))
    }
}

impl fmt::Debug for KeyHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "KeyHash({self})")
    }
}

/// A public key in the form `SubjectPublicKeyInfo`, which also holds the kind of the key.
#[derive(Clone, PartialEq, Eq)]
pub struct PublicKey(Vec<u8>);

impl PublicKey {
    /// The key with these DER bytes. A handshake checks them, and this does not.
    #[must_use]
    pub fn new(der: &[u8]) -> Self {
        Self(der.to_vec())
    }

    /// The key that the other side of a finished handshake proved.
    pub(crate) fn of_peer(connection: &CommonState) -> Option<Self> {
        let entry = connection.peer_certificates()?.first()?;
        Some(Self::new(entry))
    }

    /// The DER bytes of the key.
    #[must_use]
    pub fn der(&self) -> &[u8] {
        &self.0
    }

    /// The hash of the key.
    #[must_use]
    pub fn hash(&self) -> KeyHash {
        KeyHash(Sha256::digest(&self.0).into())
    }
}

impl fmt::Debug for PublicKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PublicKey({})", self.hash())
    }
}

/// The key pair of this side. Its `Debug` shows the hash of the public key alone.
#[derive(Clone)]
pub struct PrivateKey {
    pkcs8: SecretSlice<u8>,
    signer: Arc<dyn SigningKey>,
    public: PublicKey,
}

impl PrivateKey {
    /// A new key.
    ///
    /// # Errors
    ///
    /// [`KeyError::Generate`] if the library makes no key.
    pub fn generate() -> Result<Self, KeyError> {
        let document = PqdsaKeyPair::generate(&ML_DSA_65_SIGNING)
            .and_then(|pair| pair.to_pkcs8v1())
            .map_err(|_| KeyError::Generate)?;
        Self::from_pkcs8(document.as_ref())
    }

    /// The key in the PKCS#8 bytes of a file.
    ///
    /// # Errors
    ///
    /// [`KeyError::Read`] if the bytes hold no ML-DSA-65 key.
    pub fn from_pkcs8(bytes: &[u8]) -> Result<Self, KeyError> {
        let der = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(bytes.to_vec()));
        let signer = any_supported_type(&der).map_err(|_| KeyError::Read)?;
        signer.choose_scheme(&[SCHEME]).ok_or(KeyError::Read)?;
        let public = signer.public_key().ok_or(KeyError::Read)?;
        Ok(Self {
            pkcs8: bytes.to_vec().into(),
            public: PublicKey::new(&public),
            signer,
        })
    }

    /// The PKCS#8 bytes for a file. They are the secret of this side.
    #[must_use]
    pub fn pkcs8(&self) -> &[u8] {
        self.pkcs8.expose_secret()
    }

    /// The kind of the key.
    #[must_use]
    pub const fn kind(&self) -> KeyKind {
        KeyKind::MlDsa65
    }

    /// The public key.
    #[must_use]
    pub const fn public(&self) -> &PublicKey {
        &self.public
    }

    /// The raw public key and the signer for a handshake.
    pub(crate) fn certified(&self) -> Arc<CertifiedKey> {
        let entry = self.public.der().to_vec().into();
        Arc::new(CertifiedKey::new(vec![entry], Arc::clone(&self.signer)))
    }
}

impl fmt::Debug for PrivateKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PrivateKey({})", self.public.hash())
    }
}
