//! The TLS of the spike: one software key for each side, in two forms, and a verifier that trusts
//! a peer by its public key alone.

pub mod api;
pub mod memory;

use std::fmt;
use std::sync::Arc;

use ::aws_lc_rs::signature::{Ed25519KeyPair, ML_DSA_65_SIGNING, PqdsaKeyPair};
use rustls::client::AlwaysResolvesClientRawPublicKeys;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{
    CryptoProvider, WebPkiSupportedAlgorithms, aws_lc_rs, verify_tls13_signature,
    verify_tls13_signature_with_raw_key,
};
use rustls::pki_types::{
    CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName, SubjectPublicKeyInfoDer,
    UnixTime,
};
use rustls::server::danger::{ClientCertVerified, ClientCertVerifier};
use rustls::server::{AlwaysResolvesServerRawPublicKeys, ParsedCertificate};
use rustls::sign::{CertifiedKey, SingleCertAndKey};
use rustls::{
    CertificateError, ClientConfig, DigitallySignedStruct, DistinguishedName, Error, ServerConfig,
    SignatureScheme,
};
use sha2::{Digest, Sha256};

/// How a side shows its public key in the handshake.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// A raw public key (RFC 7250).
    RawKey,
    /// An X.509 certificate that signs itself.
    SelfSigned,
}

/// The type of a key. Ed25519 is here only to compare the cost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyType {
    MlDsa65,
    Ed25519,
}

impl KeyType {
    const fn scheme(self) -> SignatureScheme {
        match self {
            Self::MlDsa65 => SignatureScheme::ML_DSA_65,
            Self::Ed25519 => SignatureScheme::ED25519,
        }
    }

    fn certificate_algorithm(self) -> &'static rcgen::SignatureAlgorithm {
        match self {
            Self::MlDsa65 => &rcgen::PKCS_ML_DSA_65,
            Self::Ed25519 => &rcgen::PKCS_ED25519,
        }
    }
}

/// The public key of a side: its `SubjectPublicKeyInfo` in DER, which holds the type of the key
/// too. It is the same in both forms.
#[derive(Clone, PartialEq, Eq)]
pub struct PublicKey(Vec<u8>);

impl PublicKey {
    #[must_use]
    pub fn der(&self) -> &[u8] {
        &self.0
    }

    /// The SHA-256 hash, in hex.
    #[must_use]
    pub fn hash(&self) -> String {
        Sha256::digest(&self.0)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    /// The key in the first entry of the certificate message of a peer.
    ///
    /// # Errors
    ///
    /// An error if the entry is not a certificate, in the form [`Form::SelfSigned`].
    pub fn of_entry(form: Form, entry: &CertificateDer<'_>) -> Result<Self, Error> {
        Ok(Self(match form {
            Form::RawKey => entry.to_vec(),
            Form::SelfSigned => ParsedCertificate::try_from(entry)?
                .subject_public_key_info()
                .to_vec(),
        }))
    }

    /// The key that the peer of a finished handshake proved.
    #[must_use]
    pub fn of_peer(form: Form, connection: &rustls::CommonState) -> Option<Self> {
        Self::of_entry(form, connection.peer_certificates()?.first()?).ok()
    }
}

impl fmt::Debug for PublicKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PublicKey({} bytes, {})", self.0.len(), self.hash())
    }
}

/// The key pair of one side.
pub struct Identity {
    key_type: KeyType,
    pkcs8: PrivatePkcs8KeyDer<'static>,
}

impl Identity {
    /// A new software key.
    #[must_use]
    pub fn generate(key_type: KeyType) -> Self {
        let document = match key_type {
            KeyType::MlDsa65 => PqdsaKeyPair::generate(&ML_DSA_65_SIGNING)
                .and_then(|pair| pair.to_pkcs8v1())
                .expect("a new ML-DSA-65 key"),
            KeyType::Ed25519 => Ed25519KeyPair::generate()
                .and_then(|pair| pair.to_pkcs8v1())
                .expect("a new Ed25519 key"),
        };
        Self {
            key_type,
            pkcs8: document.as_ref().to_vec().into(),
        }
    }

    /// The private key as PKCS#8, which is what a key file holds.
    #[must_use]
    pub fn pkcs8(&self) -> &[u8] {
        self.pkcs8.secret_pkcs8_der()
    }

    fn signing_key(&self) -> Arc<dyn rustls::sign::SigningKey> {
        aws_lc_rs::sign::any_supported_type(&PrivateKeyDer::Pkcs8(self.pkcs8.clone_key()))
            .expect("rustls reads the key")
    }

    /// The public key of this side.
    #[must_use]
    pub fn public_key(&self) -> PublicKey {
        let signing_key = self.signing_key();
        PublicKey(signing_key.public_key().expect("a public key").to_vec())
    }

    /// What this side shows in the handshake.
    #[must_use]
    pub fn entry(&self, form: Form) -> CertificateDer<'static> {
        match form {
            Form::RawKey => self.public_key().0.into(),
            Form::SelfSigned => {
                let pair = rcgen::KeyPair::from_pkcs8_der_and_sign_algo(
                    &self.pkcs8,
                    self.key_type.certificate_algorithm(),
                )
                .expect("rcgen reads the key");
                rcgen::CertificateParams::default()
                    .self_signed(&pair)
                    .expect("a certificate")
                    .der()
                    .clone()
            }
        }
    }

    /// The entry and the key that signs the handshake.
    #[must_use]
    pub fn certified(&self, form: Form) -> Arc<CertifiedKey> {
        self.certified_as(self.entry(form))
    }

    /// The key of this side behind the entry of another side: an impostor.
    #[must_use]
    pub fn certified_as(&self, entry: CertificateDer<'static>) -> Arc<CertifiedKey> {
        Arc::new(CertifiedKey::new(vec![entry], self.signing_key()))
    }
}

/// Whether a side trusts a public key.
pub type Trust = Arc<dyn Fn(&PublicKey) -> bool + Send + Sync>;

/// Trusts a peer by its public key. It reads no name and no date of a certificate, and it does not
/// check the signature of a certificate on itself. The signature of the handshake proves the key.
struct KeyVerifier {
    form: Form,
    scheme: SignatureScheme,
    trust: Trust,
    algorithms: WebPkiSupportedAlgorithms,
}

impl fmt::Debug for KeyVerifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("KeyVerifier")
            .field("form", &self.form)
            .field("scheme", &self.scheme)
            .finish_non_exhaustive()
    }
}

impl KeyVerifier {
    fn check(&self, entry: &CertificateDer<'_>) -> Result<(), Error> {
        if (self.trust)(&PublicKey::of_entry(self.form, entry)?) {
            Ok(())
        } else {
            Err(CertificateError::ApplicationVerificationFailure.into())
        }
    }

    fn signature(
        &self,
        message: &[u8],
        entry: &CertificateDer<'_>,
        signed: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        match self.form {
            Form::RawKey => verify_tls13_signature_with_raw_key(
                message,
                &SubjectPublicKeyInfoDer::from(entry.as_ref()),
                signed,
                &self.algorithms,
            ),
            Form::SelfSigned => verify_tls13_signature(message, entry, signed, &self.algorithms),
        }
    }
}

/// Both configurations allow only TLS 1.3, so `rustls` never asks for a TLS 1.2 signature.
fn no_tls12() -> Result<HandshakeSignatureValid, Error> {
    Err(Error::General("TLS 1.2 is off".to_owned()))
}

impl ServerCertVerifier for KeyVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        self.check(end_entity)?;
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        no_tls12()
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        self.signature(message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![self.scheme]
    }

    fn requires_raw_public_keys(&self) -> bool {
        self.form == Form::RawKey
    }
}

impl ClientCertVerifier for KeyVerifier {
    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        &[]
    }

    fn verify_client_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _now: UnixTime,
    ) -> Result<ClientCertVerified, Error> {
        self.check(end_entity)?;
        Ok(ClientCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        no_tls12()
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        self.signature(message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![self.scheme]
    }

    fn requires_raw_public_keys(&self) -> bool {
        self.form == Form::RawKey
    }
}

fn verifier(
    form: Form,
    key_type: KeyType,
    trust: Trust,
    provider: &CryptoProvider,
) -> Arc<KeyVerifier> {
    Arc::new(KeyVerifier {
        form,
        scheme: key_type.scheme(),
        trust,
        algorithms: provider.signature_verification_algorithms,
    })
}

/// The server side. It accepts only a client that proves a key of the type `peers` that `trust`
/// takes. It sends no tickets, so each connection is a full handshake.
#[must_use]
pub fn server_config(
    form: Form,
    own: Arc<CertifiedKey>,
    peers: KeyType,
    trust: Trust,
) -> ServerConfig {
    let provider = Arc::new(aws_lc_rs::default_provider());
    let verifier = verifier(form, peers, trust, &provider);
    let builder = ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .expect("the provider has TLS 1.3")
        .with_client_cert_verifier(verifier);
    let mut config = match form {
        Form::RawKey => {
            builder.with_cert_resolver(Arc::new(AlwaysResolvesServerRawPublicKeys::new(own)))
        }
        Form::SelfSigned => builder.with_cert_resolver(Arc::new(SingleCertAndKey::from(own))),
    };
    config.alpn_protocols = vec![b"h2".to_vec()];
    config.send_tls13_tickets = 0;
    config
}

/// The client side. It accepts only a server that proves a key of the type `peers` that `trust`
/// takes.
#[must_use]
pub fn client_config(
    form: Form,
    own: Arc<CertifiedKey>,
    peers: KeyType,
    trust: Trust,
) -> ClientConfig {
    let provider = Arc::new(aws_lc_rs::default_provider());
    let verifier = verifier(form, peers, trust, &provider);
    let builder = ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .expect("the provider has TLS 1.3")
        .dangerous()
        .with_custom_certificate_verifier(verifier);
    let mut config = match form {
        Form::RawKey => {
            builder.with_client_cert_resolver(Arc::new(AlwaysResolvesClientRawPublicKeys::new(own)))
        }
        Form::SelfSigned => {
            builder.with_client_cert_resolver(Arc::new(SingleCertAndKey::from(own)))
        }
    };
    config.alpn_protocols = vec![b"h2".to_vec()];
    config
}
