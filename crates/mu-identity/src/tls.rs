//! The TLS between a server and a device. Each side proves its raw public key, in each
//! connection. It runs over any stream, so it does not depend on the transport.

use std::fmt;
use std::io;
use std::sync::Arc;

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::client::{AlwaysResolvesClientRawPublicKeys, Resumption};
use rustls::crypto::aws_lc_rs::{default_provider, kx_group};
use rustls::crypto::{
    CryptoProvider, WebPkiSupportedAlgorithms, verify_tls13_signature_with_raw_key,
};
use rustls::pki_types::{CertificateDer, ServerName, SubjectPublicKeyInfoDer, UnixTime};
use rustls::server::danger::{ClientCertVerified, ClientCertVerifier};
use rustls::server::{Acceptor, AlwaysResolvesServerRawPublicKeys};
use rustls::version::TLS13;
use rustls::{
    AlertDescription, CertificateError, ClientConfig, DigitallySignedStruct, DistinguishedName,
    Error, OtherError, PeerMisbehaved, ServerConfig, SignatureScheme,
};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio_rustls::{LazyConfigAcceptor, TlsConnector, client, server};

use crate::key::{KeyHash, PrivateKey, PublicKey, SCHEME};

/// What a connection is for. The client asks for it by the protocol name (ALPN).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Protocol {
    /// The API, for a paired device.
    Api,
    /// One pairing, for a device with a link.
    Pairing,
}

impl Protocol {
    /// The protocol name in the first TLS message.
    #[must_use]
    pub const fn name(self) -> &'static [u8] {
        match self {
            Self::Api => b"mu/1",
            Self::Pairing => b"mu-pair/1",
        }
    }
}

/// Whether a side takes a key, or the error of the store that knows the keys.
type Takes = Box<dyn Fn(&KeyHash) -> Result<bool, OtherError> + Send + Sync>;

/// Takes the other side by its public key alone. The signature of the handshake proves the key.
struct KeyVerifier {
    takes: Takes,
    algorithms: WebPkiSupportedAlgorithms,
}

impl fmt::Debug for KeyVerifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("KeyVerifier").finish_non_exhaustive()
    }
}

impl KeyVerifier {
    fn new(provider: &CryptoProvider, takes: Takes) -> Arc<Self> {
        Arc::new(Self {
            takes,
            algorithms: provider.signature_verification_algorithms,
        })
    }

    /// Refuses a key with the alert `AccessDenied`. An error of the store gives another alert,
    /// because it says nothing about the key.
    fn check(&self, entry: &CertificateDer<'_>) -> Result<(), Error> {
        match (self.takes)(&PublicKey::new(entry).hash()) {
            Ok(true) => Ok(()),
            Ok(false) => Err(CertificateError::ApplicationVerificationFailure.into()),
            Err(error) => Err(CertificateError::Other(error).into()),
        }
    }

    fn signature(
        &self,
        message: &[u8],
        entry: &CertificateDer<'_>,
        signed: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        // A side can sign with a scheme that nobody offered to it.
        if signed.scheme != SCHEME {
            return Err(PeerMisbehaved::SignedHandshakeWithUnadvertisedSigScheme.into());
        }
        let key = SubjectPublicKeyInfoDer::from(entry.as_ref());
        verify_tls13_signature_with_raw_key(message, &key, signed, &self.algorithms)
    }
}

/// Each configuration allows only TLS 1.3, so `rustls` never asks for a TLS 1.2 signature.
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
        vec![SCHEME]
    }

    fn requires_raw_public_keys(&self) -> bool {
        true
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
        vec![SCHEME]
    }

    fn requires_raw_public_keys(&self) -> bool {
        true
    }
}

/// The provider with X25519MLKEM768 as its only key exchange.
fn provider() -> Arc<CryptoProvider> {
    Arc::new(CryptoProvider {
        kx_groups: vec![kx_group::X25519MLKEM768],
        ..default_provider()
    })
}

fn server_config(
    key: &PrivateKey,
    protocol: Protocol,
    takes: Takes,
) -> Result<ServerConfig, Error> {
    let provider = provider();
    let verifier = KeyVerifier::new(&provider, takes);
    let mut config = ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&TLS13])?
        .with_client_cert_verifier(verifier)
        .with_cert_resolver(Arc::new(AlwaysResolvesServerRawPublicKeys::new(
            key.certified(),
        )));
    config.alpn_protocols = vec![protocol.name().to_vec()];
    // A ticket would let a device come back with no proof of its key.
    config.send_tls13_tickets = 0;
    Ok(config)
}

/// The API side of a server with `key`. It takes a device whose key hash `knows` accepts. An
/// error of `knows` refuses the device with [`CertificateError::Other`].
///
/// # Errors
///
/// An [`Error`] if the library has no TLS 1.3.
pub fn api_config(
    key: &PrivateKey,
    knows: impl Fn(&KeyHash) -> Result<bool, OtherError> + Send + Sync + 'static,
) -> Result<ServerConfig, Error> {
    server_config(key, Protocol::Api, Box::new(knows))
}

/// The pairing side of a server with `key`. It takes each device that proves an ML-DSA-65 key.
///
/// # Errors
///
/// An [`Error`] if the library has no TLS 1.3.
pub fn pairing_config(key: &PrivateKey) -> Result<ServerConfig, Error> {
    server_config(key, Protocol::Pairing, Box::new(|_| Ok(true)))
}

/// The side of a device with `key`. It takes only the server with the key hash `server`.
///
/// # Errors
///
/// An [`Error`] if the library has no TLS 1.3.
pub fn client_config(
    key: &PrivateKey,
    protocol: Protocol,
    server: KeyHash,
) -> Result<ClientConfig, Error> {
    let provider = provider();
    let verifier = KeyVerifier::new(&provider, Box::new(move |hash| Ok(*hash == server)));
    let mut config = ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&TLS13])?
        .dangerous()
        .with_custom_certificate_verifier(verifier)
        .with_client_cert_resolver(Arc::new(AlwaysResolvesClientRawPublicKeys::new(
            key.certified(),
        )));
    config.alpn_protocols = vec![protocol.name().to_vec()];
    config.resumption = Resumption::disabled();
    Ok(config)
}

/// Why the two sides of a handshake do not accept each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mismatch {
    /// The other side does not accept the key of this side.
    OwnKey,
    /// This side does not accept the key of the other side.
    OtherKey,
}

impl Mismatch {
    /// The mismatch that `error` reports, or none for another error. The error of [`connect`] or
    /// of the first read can hold it.
    #[must_use]
    pub fn of(error: &io::Error) -> Option<Self> {
        match error.get_ref()?.downcast_ref()? {
            Error::AlertReceived(AlertDescription::AccessDenied) => Some(Self::OwnKey),
            Error::InvalidCertificate(CertificateError::ApplicationVerificationFailure) => {
                Some(Self::OtherKey)
            }
            _ => None,
        }
    }
}

/// The TLS stream of the server side.
pub type ServerStream<S> = server::TlsStream<S>;

/// The TLS stream of the device side.
pub type DeviceStream<S> = client::TlsStream<S>;

/// A finished handshake on the server side.
#[derive(Debug)]
pub struct Accepted<S> {
    /// The stream inside the TLS.
    pub stream: ServerStream<S>,
    /// What the device asked for.
    pub protocol: Protocol,
    /// The key that the device proved.
    pub peer: PublicKey,
}

/// Runs the server side of a handshake on `stream`. If the device asks for a pairing, `pairing`
/// gives the configuration of the open pairing, or none. With none, and for each other protocol
/// name, the configuration is `api`.
///
/// # Errors
///
/// The error of the stream or of the handshake.
pub async fn accept<S>(
    stream: S,
    api: Arc<ServerConfig>,
    pairing: impl FnOnce() -> Option<Arc<ServerConfig>>,
) -> io::Result<Accepted<S>>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let start = LazyConfigAcceptor::new(Acceptor::default(), stream).await?;
    let asks_to_pair = start
        .client_hello()
        .alpn()
        .is_some_and(|mut names| names.any(|name| name == Protocol::Pairing.name()));
    let open = asks_to_pair.then(pairing).flatten();
    let protocol = if open.is_some() {
        Protocol::Pairing
    } else {
        Protocol::Api
    };
    let stream = start.into_stream(open.unwrap_or(api)).await?;
    let peer = PublicKey::of_peer(stream.get_ref().1)
        .ok_or_else(|| io::Error::other(Error::NoCertificatesPresented))?;
    Ok(Accepted {
        stream,
        protocol,
        peer,
    })
}

/// Runs the device side of a handshake on `stream`. In TLS 1.3 this side ends first, so a refusal
/// of the server comes with the first read.
///
/// # Errors
///
/// The error of the stream or of the handshake.
pub async fn connect<S>(stream: S, config: Arc<ClientConfig>) -> io::Result<client::TlsStream<S>>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    // The key names the server, so no check reads this name.
    let name = ServerName::try_from("mu").map_err(io::Error::other)?;
    TlsConnector::from(config).connect(name, stream).await
}
