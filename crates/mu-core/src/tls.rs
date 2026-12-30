//! The TLS transport: a TCP connection with a TLS handshake. The roots of the system check
//! each certificate. With no pin, they decide alone. With a pin, the certificate must also have
//! that fingerprint, and the pin can stand in for a fallback cause of the roots.

use std::fmt;
use std::io;
use std::pin::Pin;
use std::str::FromStr;
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Context, Poll};
use std::time::Duration;

use futures::future::BoxFuture;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{CryptoProvider, WebPkiSupportedAlgorithms};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{CertificateError, ClientConfig, DigitallySignedStruct, SignatureScheme};
use sha2::{Digest as _, Sha256};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio_rustls::TlsConnector;
use x509_parser::prelude::{FromDer as _, GeneralName, X509Certificate};

use crate::transport::{ByteStream, Refused, Transport, open_tcp};
use crate::world_name::WorldName;

/// The SHA-256 fingerprint of a whole certificate. Its text is the form of
/// `openssl x509 -fingerprint -sha256`: upper-case hex pairs joined by `:`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Fingerprint([u8; 32]);

impl Fingerprint {
    /// The fingerprint of the certificate `der`, in its DER form.
    #[must_use]
    pub fn of(der: &[u8]) -> Self {
        Self(Sha256::digest(der).into())
    }

    /// The fingerprint whose hash is `bytes`.
    #[must_use]
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }
}

/// The same text as `Display`, so that a test failure shows the form of `openssl`.
impl fmt::Debug for Fingerprint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl fmt::Display for Fingerprint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, byte) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(":")?;
            }
            write!(f, "{byte:02X}")?;
        }
        Ok(())
    }
}

/// Text that is not 32 hex pairs joined by `:`. It holds the text of the pin, so that the error
/// can show it. A pin is a public hash, not a secret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FingerprintError(pub String);

impl fmt::Display for FingerprintError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?} is not a SHA-256 fingerprint: 32 hex pairs joined by `:`",
            self.0
        )?;
        // `openssl x509 -fingerprint` prints a name and `=` before the fingerprint.
        if self.0.contains('=') {
            f.write_str(". Keep only the text after the last `=`")?;
        }
        Ok(())
    }
}

impl std::error::Error for FingerprintError {}

impl FromStr for Fingerprint {
    type Err = FingerprintError;

    /// Reads 32 hex pairs joined by `:`, in either case.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let error = || FingerprintError(text.to_owned());
        let mut bytes = [0; 32];
        let mut pairs = text.split(':');
        for byte in &mut bytes {
            let pair = pairs.next().ok_or_else(error)?;
            // `from_str_radix` also takes a sign, which a pair must not have.
            if pair.len() != 2 || !pair.bytes().all(|digit| digit.is_ascii_hexdigit()) {
                return Err(error());
            }
            *byte = u8::from_str_radix(pair, 16).map_err(|_| error())?;
        }
        if pairs.next().is_some() {
            return Err(error());
        }
        Ok(Self(bytes))
    }
}

/// The crypto provider of each TLS connection to a game.
#[must_use]
pub fn provider() -> Arc<CryptoProvider> {
    Arc::new(rustls::crypto::aws_lc_rs::default_provider())
}

/// A verifier of the roots, or the text of why it did not load.
pub type Roots = Result<Arc<dyn ServerCertVerifier>, String>;

/// The verifier of the roots of the system, with [`provider`].
///
/// # Errors
///
/// A text when the platform gives no verifier. On Linux this happens when the system has no
/// root certificate. Each connect of a TLS world is then refused with the text, so the world
/// does not connect again by itself, and the other worlds connect.
pub fn platform_verifier() -> Roots {
    rustls_platform_verifier::Verifier::new(provider())
        .map(|verifier| Arc::new(verifier) as Arc<dyn ServerCertVerifier>)
        .map_err(|error| format!("the roots of the system did not load: {error}"))
}

/// The `host:port` of the game at `host` and `port`, for the text of an error. An IPv6 address
/// goes in brackets, so that the port stays apart from the address.
#[must_use]
pub fn host_port(host: &str, port: u16) -> String {
    if host.contains(':') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    }
}

/// The TLS connection to the game at `host` and `port`.
#[derive(Clone)]
pub struct TlsTransport {
    host: String,
    port: u16,
    base: Roots,
    pin: Option<Fingerprint>,
}

impl fmt::Debug for TlsTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TlsTransport")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("pin", &self.pin)
            .finish_non_exhaustive()
    }
}

impl TlsTransport {
    /// A transport to `host` and `port`. `base` checks each certificate first, with or without a
    /// `pin`. A pin can stand in only for a fallback cause of `base`, as the private function
    /// `is_fallback_cause` names them.
    #[must_use]
    pub fn new(host: impl Into<String>, port: u16, base: Roots, pin: Option<Fingerprint>) -> Self {
        Self {
            host: host.into(),
            port,
            base,
            pin,
        }
    }
}

impl Transport for TlsTransport {
    fn connect(&self, _world: &WorldName) -> BoxFuture<'static, io::Result<Box<dyn ByteStream>>> {
        let transport = self.clone();
        Box::pin(async move { transport.open().await })
    }
}

impl TlsTransport {
    async fn open(self) -> io::Result<Box<dyn ByteStream>> {
        let (server_name, verifier) = self.prepare()?;
        self.handshake(server_name, &verifier).await
    }

    /// The server name and the verifier of one handshake.
    fn prepare(&self) -> io::Result<(ServerName<'static>, Arc<PinningVerifier>)> {
        let key = host_port(&self.host, self.port);
        // Each error before the TCP connect is `Refused`, because a reconnect fails the same way.
        let base = self
            .base
            .clone()
            .map_err(|error| io::Error::other(Refused(format!("{key}: {error}"))))?;
        let server_name = ServerName::try_from(self.host.clone()).map_err(|error| {
            io::Error::other(Refused(format!(
                "{key}: the host is not a valid server name for TLS: {error}"
            )))
        })?;
        let verifier = Arc::new(PinningVerifier::new(
            base,
            Target {
                host: self.host.clone(),
                host_port: key,
            },
            self.pin,
            provider().signature_verification_algorithms,
        ));
        Ok((server_name, verifier))
    }

    /// The TCP connect and the TLS handshake.
    async fn handshake(
        &self,
        server_name: ServerName<'static>,
        verifier: &Arc<PinningVerifier>,
    ) -> io::Result<Box<dyn ByteStream>> {
        let key = host_port(&self.host, self.port);
        let provider = provider();
        let config = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|error| {
                io::Error::other(Refused(format!(
                    "{key}: the TLS setup of the server is broken: {error}"
                )))
            })?
            .dangerous()
            .with_custom_certificate_verifier(Arc::clone(verifier) as Arc<dyn ServerCertVerifier>)
            .with_no_client_auth();
        let tcp = open_tcp(&self.host, self.port).await?;
        match TlsConnector::from(Arc::new(config))
            .connect(server_name, tcp)
            .await
        {
            Ok(stream) => Ok(Box::new(CloseNotifyOptional::new(stream))),
            Err(error) => Err(match verifier.refusal() {
                Some(refused) => io::Error::other(refused),
                None => io::Error::new(error.kind(), format!("{key}: {error}")),
            }),
        }
    }
}

/// The time that `mu world import` gives [`check_certificate`] for one game.
pub const CHECK_TIMEOUT: Duration = Duration::from_secs(10);

/// What a connect to a game with no pin says about its certificate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CertificateCheck {
    /// The roots accept the certificate.
    Trusted,
    /// The roots reject the certificate, and a connect with its fingerprint as the pin works.
    Pinnable {
        /// The fingerprint of the certificate that the game showed.
        fingerprint: Fingerprint,
        /// Why the roots reject it.
        cause: String,
    },
    /// No connect works, even with a pin: the host is no TLS server name, or the certificate is
    /// refused.
    Refused(String),
    /// The check did not reach the certificate, such as for a game that does not answer.
    Unreached(String),
}

/// Checks the certificate of the game at `host` and `port` against `base`, as a connect of a
/// TLS world with no pin does. For a certificate that a pin can accept, it connects again with
/// that pin. The check stops after `timeout`.
pub async fn check_certificate(
    host: &str,
    port: u16,
    base: Roots,
    timeout: Duration,
) -> CertificateCheck {
    let check = async {
        let plain = TlsTransport::new(host, port, base.clone(), None);
        let (server_name, verifier) = match plain.prepare() {
            Ok(prepared) => prepared,
            Err(error) => return CertificateCheck::Refused(error.to_string()),
        };
        let Err(error) = plain.handshake(server_name, &verifier).await else {
            return CertificateCheck::Trusted;
        };
        let Some((fingerprint, cause)) = verifier.offered() else {
            return match verifier.refusal() {
                Some(refused) => CertificateCheck::Refused(refused.0),
                None => CertificateCheck::Unreached(error.to_string()),
            };
        };
        // Only a refusal of the pinned verifier says that no pin helps. Any other failure of
        // the second connect, such as a dropped connection, leaves the certificate unchecked.
        let pinned = TlsTransport::new(host, port, base, Some(fingerprint));
        let (server_name, verifier) = match pinned.prepare() {
            Ok(prepared) => prepared,
            Err(error) => return CertificateCheck::Unreached(error.to_string()),
        };
        match pinned.handshake(server_name, &verifier).await {
            Ok(_) => CertificateCheck::Pinnable { fingerprint, cause },
            Err(error) => match verifier.refusal() {
                Some(refused) => CertificateCheck::Refused(refused.0),
                None => CertificateCheck::Unreached(error.to_string()),
            },
        }
    };
    tokio::time::timeout(timeout, check)
        .await
        .unwrap_or_else(|_| {
            CertificateCheck::Unreached(format!(
                "{}: no answer in {} seconds",
                host_port(host, port),
                timeout.as_secs()
            ))
        })
}

/// The rustls stream of a game, where a close with no `close_notify` reads as the end of the
/// stream, as on TCP. Many games close TLS with no `close_notify`. A cut at the close of TCP
/// then has the risk that it has on plain TCP, and no more: the last lines can be lost, and a
/// cut line shows as a prompt. rustls gives a cut record the same error, so it also reads as
/// the end. Each other error of a read stays an error.
struct CloseNotifyOptional<S> {
    inner: S,
    /// Whether the stream ended with no `close_notify`. Each later read gives the end again.
    ended: bool,
}

impl<S> CloseNotifyOptional<S> {
    fn new(inner: S) -> Self {
        Self {
            inner,
            ended: false,
        }
    }
}

impl<S: AsyncRead + Unpin> AsyncRead for CloseNotifyOptional<S> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if self.ended {
            return Poll::Ready(Ok(()));
        }
        match Pin::new(&mut self.inner).poll_read(cx, buf) {
            Poll::Ready(Err(error)) if error.kind() == io::ErrorKind::UnexpectedEof => {
                tracing::debug!(%error, "the game closed TLS with no close_notify");
                self.ended = true;
                Poll::Ready(Ok(()))
            }
            other => other,
        }
    }
}

impl<S: AsyncWrite + Unpin> AsyncWrite for CloseNotifyOptional<S> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.inner).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_shutdown(cx)
    }
}

/// The game that a handshake reaches.
#[derive(Debug)]
struct Target {
    /// The `host` of the world, as its configuration names it.
    host: String,
    /// The `host:port` of the game, for the text of a refusal.
    host_port: String,
}

/// The verifier of one handshake: the roots, and the pin of the world when it has one. Each
/// handshake must have its own, because the verifier keeps the reason of a refusal for the
/// transport and never clears it.
#[derive(Debug)]
struct PinningVerifier {
    base: Arc<dyn ServerCertVerifier>,
    target: Target,
    pin: Option<Fingerprint>,
    algorithms: WebPkiSupportedAlgorithms,
    refusal: Mutex<Option<Refused>>,
    /// The certificate that a pin can accept, and why the roots reject it, for a world with no
    /// pin.
    offered: Mutex<Option<(Fingerprint, String)>>,
}

impl PinningVerifier {
    /// A verifier that asks `base` first. With a `pin`, it accepts only the certificate with that
    /// fingerprint. `algorithms` check each handshake signature.
    fn new(
        base: Arc<dyn ServerCertVerifier>,
        target: Target,
        pin: Option<Fingerprint>,
        algorithms: WebPkiSupportedAlgorithms,
    ) -> Self {
        Self {
            base,
            target,
            pin,
            algorithms,
            refusal: Mutex::new(None),
            offered: Mutex::new(None),
        }
    }

    /// The reason of a refused certificate, after a handshake.
    fn refusal(&self) -> Option<Refused> {
        self.refusal
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// The certificate that a pin can accept, after a handshake with no pin.
    fn offered(&self) -> Option<(Fingerprint, String)> {
        self.offered
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn refuse<T>(&self, cause: impl fmt::Display) -> Result<T, rustls::Error> {
        let refused = Refused(format!("{}: {cause}", self.target.host_port));
        let error = rustls::Error::General(refused.0.clone());
        *self.refusal.lock().unwrap_or_else(PoisonError::into_inner) = Some(refused);
        Err(error)
    }

    /// Accepts `end_entity` when the world has no pin, or when its fingerprint is the pin. A pin
    /// stands for one certificate, so it refuses also a certificate that the roots trust.
    fn pinned(&self, end_entity: &CertificateDer<'_>) -> Result<ServerCertVerified, rustls::Error> {
        let Some(pin) = self.pin else {
            return Ok(ServerCertVerified::assertion());
        };
        let fingerprint = Fingerprint::of(end_entity);
        if fingerprint == pin {
            Ok(ServerCertVerified::assertion())
        } else {
            self.refuse(format_args!(
                "the certificate is not the pinned one: the pin is SHA-256 {pin}, and the game \
                 showed SHA-256 {fingerprint}"
            ))
        }
    }

    /// `result`, with a refusal recorded when the game did not sign with the key of its
    /// certificate. A pin never stands in for this signature.
    fn signature_checked(
        &self,
        result: Result<HandshakeSignatureValid, rustls::Error>,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        match result {
            Ok(valid) => Ok(valid),
            Err(error) if is_version_1(&error) => self.refuse(VERSION_1),
            Err(error) => self.refuse(format_args!(
                "the game did not sign with the key of its certificate: {error}"
            )),
        }
    }

    /// The answer of the base for a certificate with a date error or an error of the platform,
    /// asked again at a time inside its dates, or none when the dates do not parse. `webpki`
    /// checks the dates before the revocation, so a revoked certificate that also expired first
    /// shows only its dates. macOS gives an expired certificate as an error of the platform.
    fn inside_the_dates(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
    ) -> Option<Result<(), rustls::Error>> {
        let (_, certificate) = X509Certificate::from_der(end_entity).ok()?;
        let validity = certificate.validity();
        let start = validity.not_before.timestamp();
        let end = validity.not_after.timestamp();
        // A middle before 1970 asks at the epoch. The date error that it gives counts for
        // nothing, as for any certificate that is only out of its dates.
        let middle = u64::try_from(start + (end - start) / 2).unwrap_or(0);
        let now = UnixTime::since_unix_epoch(Duration::from_secs(middle));
        Some(
            self.base
                .verify_server_cert(end_entity, intermediates, server_name, ocsp_response, now)
                .map(|_| ()),
        )
    }

    /// The answer of the base for `end_entity` with `intermediates`. For a date error or an
    /// error of the platform, the error is the one inside the dates, when there is one.
    fn ask(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Answer {
        let Err(error) = self.base.verify_server_cert(
            end_entity,
            intermediates,
            server_name,
            ocsp_response,
            now,
        ) else {
            return Answer::Accepted;
        };
        if is_date_error(&error) || is_platform_error(&error) {
            match self.inside_the_dates(end_entity, intermediates, server_name, ocsp_response) {
                Some(Ok(())) => return Answer::OnlyDates(error),
                Some(Err(inside)) if !is_date_error(&inside) => return Answer::Rejected(inside),
                Some(Err(_)) | None => {}
            }
        }
        Answer::Rejected(error)
    }

    /// The fallback of a certificate that the roots rejected only for a fallback cause, as
    /// [`is_fallback_cause`] names them. The roots may not have checked its name, so the
    /// fallback checks it first. With no pin, the refusal shows the line that pins the
    /// certificate.
    fn fallback(
        &self,
        end_entity: &CertificateDer<'_>,
        server_name: &ServerName<'_>,
        error: &rustls::Error,
    ) -> Result<ServerCertVerified, rustls::Error> {
        if let Err(cause) = check_name(end_entity, server_name, &self.target.host) {
            return self.refuse(cause);
        }
        if self.pin.is_some() {
            return self.pinned(end_entity);
        }
        let fingerprint = Fingerprint::of(end_entity);
        let cause = fallback_cause(error);
        *self.offered.lock().unwrap_or_else(PoisonError::into_inner) =
            Some((fingerprint, cause.clone()));
        self.refuse(format_args!(
            "the roots of the system do not trust the certificate: {cause}. Its SHA-256 \
             fingerprint is {fingerprint}. Compare it with the fingerprint that the owner of the \
             game gives. To trust only this certificate, add the line \
             `pin = \"{fingerprint}\"` to the table `tls` of the world"
        ))
    }
}

/// What the base says about a certificate.
enum Answer {
    /// The base accepts the certificate.
    Accepted,
    /// The base rejects the certificate, and accepts it at a time inside its dates.
    OnlyDates(rustls::Error),
    /// The base rejects the certificate with this error.
    Rejected(rustls::Error),
}

/// Whether the roots found a certificate with the name of an issuer in the chain, and its key
/// did not sign. For a certificate with no intermediates, that issuer is its own. `BadSignature` is the error for a key of the kind of the signature, and
/// `UnsupportedSignatureAlgorithmForPublicKeyContext` the error for a key of another kind, such
/// as an RSA key for an ECDSA signature.
fn is_chain_signature_error(error: &rustls::Error) -> bool {
    matches!(
        error,
        rustls::Error::InvalidCertificate(
            CertificateError::BadSignature
                | CertificateError::UnsupportedSignatureAlgorithmForPublicKeyContext { .. },
        )
    )
}

/// Whether the roots rejected a certificate only for a cause that a pin can stand in for: an
/// unknown issuer, a certificate that signs itself, a wrong key purpose, the dates, or a
/// signature error of the chain, as [`is_chain_signature_error`] names it. `webpki` checks a
/// signature with the key of each certificate that has the name of the issuer. So a trusted
/// certificate with that name and another key gives a signature error and no unknown issuer.
/// The trust store of a Debian or Ubuntu system can hold such a certificate, which is no
/// authority: the package `ssl-cert` writes `ssl-cert-snakeoil.pem` with the host name of the
/// machine into the directory of the roots. `webpki`
/// refuses a certificate that signs itself and says that it is an authority with
/// `CaUsedAsEndEntity`. Each other error of `webpki` that rustls does not name, such as a broken
/// name constraint or a certificate of X.509 version 1, refuses the certificate. On macOS the platform verifier gives most
/// errors of the system only as text, such as an unknown root and an expired certificate, so
/// each such error falls back, whatever its cause. On another system, an error that rustls does
/// not name falls back only for a wrong key purpose, and each other one refuses the certificate.
fn is_fallback_cause(error: &rustls::Error) -> bool {
    match error {
        rustls::Error::InvalidCertificate(
            CertificateError::UnknownIssuer
            | CertificateError::Expired
            | CertificateError::ExpiredContext { .. }
            | CertificateError::NotValidYet
            | CertificateError::NotValidYetContext { .. }
            | CertificateError::InvalidPurpose
            | CertificateError::InvalidPurposeContext { .. },
        ) => true,
        error if is_chain_signature_error(error) => true,
        rustls::Error::InvalidCertificate(CertificateError::Other(other)) => {
            match other.0.downcast_ref::<webpki::Error>() {
                Some(webpki::Error::CaUsedAsEndEntity) => true,
                Some(_) => false,
                None => cfg!(target_vendor = "apple") || other.0.to_string() == WRONG_KEY_PURPOSE,
            }
        }
        _ => false,
    }
}

/// The text of the error that the platform verifier gives for a wrong key purpose, on Linux
/// and on macOS. Its type is private to that crate, so only the text names it.
const WRONG_KEY_PURPOSE: &str = "certificate had invalid extensions";

/// Whether the error is an error of the platform that rustls does not name. It can hide an
/// expired certificate, as on macOS.
fn is_platform_error(error: &rustls::Error) -> bool {
    matches!(
        error,
        rustls::Error::InvalidCertificate(CertificateError::Other(other))
            if other.0.downcast_ref::<webpki::Error>().is_none()
    )
}

fn is_date_error(error: &rustls::Error) -> bool {
    matches!(
        error,
        rustls::Error::InvalidCertificate(
            CertificateError::Expired
                | CertificateError::ExpiredContext { .. }
                | CertificateError::NotValidYet
                | CertificateError::NotValidYetContext { .. }
        )
    )
}

/// A fallback cause of the roots, in words. An error of the platform keeps its own text.
fn fallback_cause(error: &rustls::Error) -> String {
    match error {
        rustls::Error::InvalidCertificate(CertificateError::UnknownIssuer) => {
            "its issuer is not known".to_owned()
        }
        rustls::Error::InvalidCertificate(
            CertificateError::Expired | CertificateError::ExpiredContext { .. },
        ) => "it expired".to_owned(),
        rustls::Error::InvalidCertificate(
            CertificateError::NotValidYet | CertificateError::NotValidYetContext { .. },
        ) => "it is not valid yet".to_owned(),
        error if is_chain_signature_error(error) => {
            "no certificate with the name of its issuer signed it".to_owned()
        }
        rustls::Error::InvalidCertificate(CertificateError::Other(other))
            if matches!(
                other.0.downcast_ref::<webpki::Error>(),
                Some(webpki::Error::CaUsedAsEndEntity)
            ) =>
        {
            "it signs itself and says that it is an authority".to_owned()
        }
        rustls::Error::InvalidCertificate(CertificateError::Other(other)) => other.0.to_string(),
        other => other.to_string(),
    }
}

/// Whether `error` says that the certificate has X.509 version 1. rustls checks each handshake
/// signature through `webpki`, which cannot read such a certificate, so no pin can stand in.
fn is_version_1(error: &rustls::Error) -> bool {
    matches!(
        error,
        rustls::Error::InvalidCertificate(CertificateError::Other(other))
            if matches!(
                other.0.downcast_ref::<webpki::Error>(),
                Some(webpki::Error::UnsupportedCertVersion)
            )
    )
}

/// The refusal of a certificate of X.509 version 1.
const VERSION_1: &str = "the certificate has X.509 version 1, which the server does not support. \
                         The owner of the game can make a certificate of version 3";

/// The cause of a refusal by the roots, in words.
fn cause(error: &rustls::Error) -> String {
    match error {
        error if is_version_1(error) => VERSION_1.to_owned(),
        rustls::Error::InvalidCertificate(CertificateError::Revoked) => {
            "the certificate is revoked".to_owned()
        }
        rustls::Error::InvalidCertificate(
            CertificateError::NotValidForName | CertificateError::NotValidForNameContext { .. },
        ) => "the certificate is not for this host".to_owned(),
        other => format!("the certificate is refused: {other}"),
    }
}

impl ServerCertVerifier for PinningVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let mut answer = self.ask(end_entity, intermediates, server_name, ocsp_response, now);
        // The game chooses the intermediates, and the roots give the error of the highest rank
        // of all paths. So a certificate of the game with the name of an issuer and another
        // key gives a signature error that hides a lower error, such as a broken name
        // constraint. The answer for the certificate alone has no such path.
        if !intermediates.is_empty()
            && matches!(&answer, Answer::Rejected(error) if is_chain_signature_error(error))
        {
            answer = self.ask(end_entity, &[], server_name, ocsp_response, now);
        }
        match answer {
            Answer::Accepted => self.pinned(end_entity),
            Answer::OnlyDates(error) => self.fallback(end_entity, server_name, &error),
            Answer::Rejected(error) if is_fallback_cause(&error) => {
                self.fallback(end_entity, server_name, &error)
            }
            Answer::Rejected(error) => self.refuse(cause(&error)),
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let result = rustls::crypto::verify_tls12_signature(message, cert, dss, &self.algorithms);
        self.signature_checked(result)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let result = rustls::crypto::verify_tls13_signature(message, cert, dss, &self.algorithms);
        self.signature_checked(result)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.algorithms.supported_schemes()
    }
}

/// Checks that `end_entity` is for `host`, the host of the world, which `server_name` holds
/// as a DNS name or an IP address. A subject alternative name of the kind of the host decides.
/// With none of that kind, a common name must match the host, as [`common_name_matches`] says.
///
/// # Errors
///
/// The cause of a refusal. A certificate that does not parse gives the error of its parser.
/// Otherwise the cause lists the names of the certificate, and says if a common name cannot be
/// read as text.
fn check_name(
    end_entity: &CertificateDer<'_>,
    server_name: &ServerName<'_>,
    host: &str,
) -> Result<(), String> {
    let (_, certificate) =
        X509Certificate::from_der(end_entity).map_err(|error| format!("{NOT_PARSED}: {error}"))?;
    let alternative: Vec<&GeneralName<'_>> = match certificate.subject_alternative_name() {
        Ok(Some(extension)) => extension.value.general_names.iter().collect(),
        Ok(None) => Vec::new(),
        Err(error) => return Err(format!("{NOT_PARSED}: {error}")),
    };
    let ip_host = matches!(server_name, ServerName::IpAddress(_));
    let has_kind = alternative.iter().any(|name| {
        matches!(
            (ip_host, name),
            (false, GeneralName::DNSName(_)) | (true, GeneralName::IPAddress(_))
        )
    });
    let mut unreadable = false;
    let common: Vec<String> = certificate
        .subject()
        .iter_common_name()
        .filter_map(|name| {
            let text = name.as_str().ok().map(str::to_owned);
            unreadable |= text.is_none();
            text
        })
        .collect();
    let valid = if has_kind {
        match webpki::EndEntityCert::try_from(end_entity)
            .map_err(|error| format!("{NOT_PARSED}: {error}"))?
            .verify_is_valid_for_subject_name(server_name)
        {
            Ok(()) => true,
            Err(webpki::Error::CertNotValidForName(_)) => false,
            Err(error) => return Err(format!("{NOT_PARSED}: {error}")),
        }
    } else {
        common
            .iter()
            .any(|name| common_name_matches(name, server_name))
    };
    if valid {
        return Ok(());
    }
    // The refusal names each name of the certificate, so that the user sees what it is for.
    let mut names: Vec<String> = alternative
        .iter()
        .filter_map(|name| match name {
            GeneralName::DNSName(dns) => Some((*dns).to_owned()),
            GeneralName::IPAddress(bytes) => ip_text(bytes),
            _ => None,
        })
        .collect();
    for name in common {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    if unreadable {
        names.push("a common name that the server cannot read".to_owned());
    }
    let names = if names.is_empty() {
        "no name".to_owned()
    } else {
        names.join(", ")
    };
    Err(format!("the certificate is for {names}, not for {host}"))
}

/// The start of the refusal of a certificate that does not parse.
const NOT_PARSED: &str = "the certificate does not parse";

/// Whether the common name `name` matches the host in `server_name`. An IP address matches the
/// same address in any form that [`std::net::IpAddr`] parses, such as the short or the long
/// form of an IPv6 address. A DNS name matches with no regard to ASCII case or to one
/// final dot on either name.
fn common_name_matches(name: &str, server_name: &ServerName<'_>) -> bool {
    match server_name {
        ServerName::IpAddress(address) => name
            .parse::<std::net::IpAddr>()
            .is_ok_and(|parsed| parsed == std::net::IpAddr::from(*address)),
        ServerName::DnsName(dns) => bare(name).eq_ignore_ascii_case(bare(dns.as_ref())),
        _ => false,
    }
}

/// `name` with no final dot.
fn bare(name: &str) -> &str {
    name.strip_suffix('.').unwrap_or(name)
}

/// The text of an IP address in a subject alternative name.
fn ip_text(bytes: &[u8]) -> Option<String> {
    match bytes.len() {
        4 => <[u8; 4]>::try_from(bytes)
            .ok()
            .map(|octets| std::net::Ipv4Addr::from(octets).to_string()),
        16 => <[u8; 16]>::try_from(bytes)
            .ok()
            .map(|octets| std::net::Ipv6Addr::from(octets).to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use rustls::pki_types::pem::PemObject as _;

    use super::*;

    #[test]
    fn fingerprint_form() {
        let fixtures = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/tls");
        let der = CertificateDer::from_pem_file(format!("{fixtures}/game.pem")).unwrap();
        let openssl = std::fs::read_to_string(format!("{fixtures}/game.fingerprint")).unwrap();
        let (_, expected) = openssl.trim_end().split_once('=').unwrap();
        assert_eq!(Fingerprint::of(&der).to_string(), expected);
    }

    #[test]
    fn fingerprint_reads_either_case() {
        let fingerprint = Fingerprint::from_bytes([0xAB; 32]);
        let lower = fingerprint.to_string().to_ascii_lowercase();
        assert_eq!(lower.parse(), Ok(fingerprint));
    }

    #[test]
    fn fingerprint_refuses_other_text() {
        let pairs = |n: usize| vec!["AB"; n].join(":");
        for text in [
            String::new(),
            pairs(31),
            pairs(33),
            pairs(32).replace(':', "-"),
            pairs(32).replacen("AB", "ABC", 1),
            pairs(32).replacen("AB", "ZZ", 1),
            pairs(32).replacen("AB", "+A", 1),
        ] {
            assert!(text.parse::<Fingerprint>().is_err(), "{text:?}");
        }
    }

    #[test]
    fn pin_error_shows_the_value() {
        let error = "AB:CD".parse::<Fingerprint>().unwrap_err().to_string();
        let prefixed = format!("sha256 Fingerprint={}", ["AB"; 32].join(":"))
            .parse::<Fingerprint>()
            .unwrap_err()
            .to_string();
        assert!(
            error.starts_with("\"AB:CD\" is not") && !error.contains("Keep only"),
            "{error}"
        );
        assert!(
            prefixed.starts_with("\"sha256 Fingerprint=AB:")
                && prefixed.ends_with("Keep only the text after the last `=`"),
            "{prefixed}"
        );
    }

    #[test]
    fn pin_hint_shows_for_each_value_with_an_equals_sign() {
        let error = "x=AB:CD".parse::<Fingerprint>().unwrap_err().to_string();
        assert!(
            error.ends_with("Keep only the text after the last `=`"),
            "{error}"
        );
    }

    #[test]
    fn host_port_keeps_an_ipv6_address_apart() {
        assert_eq!(
            [host_port("game.example.org", 4201), host_port("::1", 4201)],
            ["game.example.org:4201", "[::1]:4201"]
        );
    }

    proptest! {
        #[test]
        fn fingerprint_text_parses_back(bytes in any::<[u8; 32]>()) {
            let fingerprint = Fingerprint::from_bytes(bytes);
            prop_assert_eq!(fingerprint.to_string().parse::<Fingerprint>(), Ok(fingerprint));
        }
    }

    /// A self-signed certificate with the subject alternative names `names`, the common name
    /// `common_name` and the changes of `change`.
    fn certificate(
        names: &[&str],
        common_name: Option<rcgen::DnValue>,
        change: impl FnOnce(&mut rcgen::CertificateParams),
    ) -> CertificateDer<'static> {
        let names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
        let mut params = rcgen::CertificateParams::new(names).unwrap();
        params.distinguished_name = rcgen::DistinguishedName::new();
        if let Some(common_name) = common_name {
            params
                .distinguished_name
                .push(rcgen::DnType::CommonName, common_name);
        }
        change(&mut params);
        let key = rcgen::KeyPair::generate().unwrap();
        params.self_signed(&key).unwrap().der().clone()
    }

    /// A certificate with only the common name `name`.
    fn common_name_only(name: &str) -> CertificateDer<'static> {
        certificate(
            &[],
            Some(rcgen::DnValue::Utf8String(name.to_owned())),
            |_| {},
        )
    }

    /// The name check of `der` for the host `host`.
    fn check(der: &CertificateDer<'_>, host: &str) -> Result<(), String> {
        let server_name = ServerName::try_from(host.to_owned()).unwrap();
        check_name(der, &server_name, host)
    }

    /// Whether `error` is the refusal of a certificate that does not parse, with a cause.
    fn does_not_parse(error: &str) -> bool {
        error
            .strip_prefix("the certificate does not parse: ")
            .is_some_and(|cause| !cause.is_empty())
            && !error.contains("the certificate is for")
    }

    #[test]
    fn ipv6_common_name_in_long_form() {
        assert_eq!(check(&common_name_only("0:0:0:0:0:0:0:1"), "::1"), Ok(()));
    }

    #[test]
    fn host_with_a_final_dot() {
        assert_eq!(check(&common_name_only("localhost"), "localhost."), Ok(()));
    }

    #[test]
    fn common_name_with_a_final_dot_matches() {
        assert_eq!(check(&common_name_only("localhost."), "localhost"), Ok(()));
    }

    #[test]
    fn another_address_is_refused() {
        assert!(check(&common_name_only("::2"), "::1").is_err());
    }

    /// The long form of `address`: eight groups of hex with no `::`.
    fn long_form(address: std::net::Ipv6Addr) -> String {
        address
            .segments()
            .iter()
            .map(|segment| format!("{segment:x}"))
            .collect::<Vec<_>>()
            .join(":")
    }

    proptest! {
        #[test]
        fn any_address_form_matches(
            v6 in any::<[u8; 16]>(),
            v4 in any::<[u8; 4]>(),
            other in any::<[u8; 16]>(),
        ) {
            let v6 = std::net::Ipv6Addr::from(v6);
            let v4 = std::net::Ipv4Addr::from(v4);
            let host = ServerName::IpAddress(std::net::IpAddr::V6(v6).into());
            for form in [v6.to_string(), long_form(v6), v6.to_string().to_ascii_uppercase()] {
                prop_assert!(common_name_matches(&form, &host), "{form}");
            }
            let host_v4 = ServerName::IpAddress(std::net::IpAddr::V4(v4).into());
            prop_assert!(common_name_matches(&v4.to_string(), &host_v4));
            let other = std::net::Ipv6Addr::from(other);
            prop_assert_eq!(common_name_matches(&other.to_string(), &host), other == v6);
        }
    }

    #[test]
    fn unreadable_certificate_does_not_parse() {
        let der = certificate(&["localhost"], None, |params| {
            // An extension that the server does not know, marked critical.
            let mut unknown = rcgen::CustomExtension::from_oid_content(
                &[1, 3, 6, 1, 4, 1, 55555, 1],
                vec![0x05, 0x00],
            );
            unknown.set_criticality(true);
            params.custom_extensions.push(unknown);
        });
        let error = check(&der, "localhost").unwrap_err();
        assert!(does_not_parse(&error), "{error}");
    }

    #[test]
    fn truncated_certificate_does_not_parse() {
        let der = common_name_only("localhost");
        let truncated = CertificateDer::from(der[..der.len() / 2].to_vec());
        let error = check(&truncated, "localhost").unwrap_err();
        assert!(does_not_parse(&error), "{error}");
    }

    #[test]
    fn malformed_names_do_not_parse() {
        let der = certificate(&[], None, |params| {
            // The subject alternative names, as a list that is shorter than its length.
            let names =
                rcgen::CustomExtension::from_oid_content(&[2, 5, 29, 17], vec![0x30, 0x05, 0x01]);
            params.custom_extensions.push(names);
        });
        let error = check(&der, "localhost").unwrap_err();
        assert!(does_not_parse(&error), "{error}");
    }

    #[test]
    fn name_that_webpki_cannot_read_does_not_parse() {
        let der = certificate(&[], None, |params| {
            // A DNS name with the constructed bit, which webpki refuses, then `localhost`.
            let mut names = vec![0x30, 0x0E, 0xA2, 0x01, b'x', 0x82, 0x09];
            names.extend_from_slice(b"localhost");
            let names = rcgen::CustomExtension::from_oid_content(&[2, 5, 29, 17], names);
            params.custom_extensions.push(names);
        });
        let error = check(&der, "localhost").unwrap_err();
        assert!(does_not_parse(&error), "{error}");
    }

    /// A stream whose reads give the error `kind`.
    struct Failing(io::ErrorKind);

    impl AsyncRead for Failing {
        fn poll_read(
            self: Pin<&mut Self>,
            _: &mut Context<'_>,
            _: &mut ReadBuf<'_>,
        ) -> Poll<io::Result<()>> {
            Poll::Ready(Err(self.0.into()))
        }
    }

    #[tokio::test]
    async fn other_read_errors_stay_errors() {
        use tokio::io::AsyncReadExt as _;
        for kind in [io::ErrorKind::ConnectionReset, io::ErrorKind::InvalidData] {
            let mut stream = CloseNotifyOptional::new(Failing(kind));
            let mut bytes = [0; 1];
            let reads = [
                stream.read(&mut bytes).await.map_err(|e| e.kind()),
                stream.read(&mut bytes).await.map_err(|e| e.kind()),
            ];
            assert_eq!(reads, [Err(kind), Err(kind)]);
        }
    }

    #[tokio::test]
    async fn unexpected_eof_reads_as_the_end() {
        use tokio::io::AsyncReadExt as _;
        let mut stream = CloseNotifyOptional::new(Failing(io::ErrorKind::UnexpectedEof));
        let mut bytes = [0; 1];
        let reads = [
            stream.read(&mut bytes).await.map_err(|e| e.kind()),
            stream.read(&mut bytes).await.map_err(|e| e.kind()),
        ];
        assert_eq!(reads, [Ok(0), Ok(0)]);
    }

    /// An error of the platform that rustls does not name, with `text`.
    fn unnamed(text: &str) -> rustls::Error {
        rustls::Error::InvalidCertificate(CertificateError::Other(rustls::OtherError(Arc::new(
            io::Error::other(text.to_owned()),
        ))))
    }

    #[test]
    fn unnamed_error_falls_back_only_on_apple() {
        assert_eq!(
            is_fallback_cause(&unnamed("an untrusted root")),
            cfg!(target_vendor = "apple")
        );
    }

    #[test]
    fn wrong_key_purpose_falls_back() {
        let named = rustls::Error::InvalidCertificate(CertificateError::InvalidPurpose);
        assert_eq!(
            (
                is_fallback_cause(&unnamed(WRONG_KEY_PURPOSE)),
                is_fallback_cause(&named)
            ),
            (true, true)
        );
    }
}
