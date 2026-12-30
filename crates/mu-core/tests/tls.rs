//! The TLS transport against fake games with test certificates. The roots of these tests are a
//! test authority or one certificate that signs itself, through the webpki verifier of rustls,
//! in place of the roots of the system.

use std::io;
use std::sync::Arc;

use mu_core::tls::{
    CHECK_TIMEOUT, CertificateCheck, Fingerprint, TlsTransport, check_certificate, host_port,
    provider,
};
use mu_core::transport::Refused;
use mu_core::{EventKind, Transport, WorldState};
use mu_fake_server::certificates::{
    Authority, CertificateParams, GameTls, Signed, params, self_signed, self_signed_rsa,
    valid_between,
};
use mu_fake_server::{Listening, Script, ScriptedGame};
use rustls::client::WebPkiServerVerifier;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::pem::PemObject as _;
use rustls::pki_types::{
    CertificateDer, CertificateRevocationListDer, PrivateKeyDer, ServerName, UnixTime,
};
use rustls::{DigitallySignedStruct, RootCertStore, SignatureScheme, version};
use tokio::io::AsyncReadExt as _;

mod support;

use support::*;

/// The webpki verifier with the root `root` and the revocation lists `crls`.
fn roots(
    root: &CertificateDer<'static>,
    crls: Vec<CertificateRevocationListDer<'static>>,
) -> Arc<dyn ServerCertVerifier> {
    let mut store = RootCertStore::empty();
    store.add(root.clone()).unwrap();
    WebPkiServerVerifier::builder_with_provider(Arc::new(store), provider())
        .with_crls(crls)
        .build()
        .unwrap()
}

/// A game on `127.0.0.1` that sends `hello` over TLS with `tls`.
async fn game(tls: GameTls) -> (ScriptedGame, Listening) {
    let game = ScriptedGame::new(Script::new().send(b"hello"));
    let listening = game.listen_tls(tls.config()).await.unwrap();
    (game, listening)
}

fn transport(
    listening: &Listening,
    base: Arc<dyn ServerCertVerifier>,
    pin: Option<Fingerprint>,
) -> TlsTransport {
    TlsTransport::new("127.0.0.1", listening.addr().port(), Ok(base), pin)
}

fn key(listening: &Listening) -> String {
    host_port("127.0.0.1", listening.addr().port())
}

/// A certificate for `127.0.0.1` that `authority` signs.
fn signed_for_localhost(authority: &Authority) -> Signed {
    authority.sign(params(&["127.0.0.1"], None))
}

/// Connects and reads the `hello` of the game.
async fn connect_and_read(transport: &TlsTransport) {
    let mut stream = transport.connect(&world_name("alpha/aria")).await.unwrap();
    let mut hello = [0; 5];
    stream.read_exact(&mut hello).await.unwrap();
    assert_eq!(&hello, b"hello");
}

#[tokio::test]
async fn trusted_authority_with_no_pin_connects() {
    let authority = Authority::new();
    let (_game, listening) = game(GameTls::new(&signed_for_localhost(&authority))).await;
    connect_and_read(&transport(
        &listening,
        roots(&authority.der, Vec::new()),
        None,
    ))
    .await;
}

#[tokio::test]
async fn trusted_certificate_with_another_pin_is_refused() {
    let authority = Authority::new();
    let signed = signed_for_localhost(&authority);
    let (_game, listening) = game(GameTls::new(&signed)).await;
    let pin = Fingerprint::from_bytes([0xAB; 32]);
    let text = refusal_text(transport(
        &listening,
        roots(&authority.der, Vec::new()),
        Some(pin),
    ))
    .await;
    assert_eq!(
        text,
        format!(
            "the connect failed: {}: the certificate is not the pinned one: the pin is SHA-256 \
             {pin}, and the game showed SHA-256 {}",
            key(&listening),
            Fingerprint::of(&signed.der)
        )
    );
}

/// The text of the disconnect event of a world on `transport`, after its connect at the start.
async fn refusal_text(transport: TlsTransport) -> String {
    let portal = portal(vec![bare_world(transport)], Vec::new());
    portal.connect_at_start().await;
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Disconnected).await;
    let mut texts: Vec<_> = of_kind(&portal, EventKind::Disconnected)
        .into_iter()
        .map(|event| event.text)
        .collect();
    assert_eq!(texts.len(), 1, "{texts:?}");
    texts.remove(0)
}

/// Checks that a game that shows `signed`, which the revocation list of `authority` names, is
/// refused for a world with `pin`.
async fn revoked(authority: &Authority, signed: &Signed, pin: Option<Fingerprint>) {
    let (_game, listening) = game(GameTls::new(signed)).await;
    let base = roots(&authority.der, vec![authority.revocations(&[signed])]);
    let text = refusal_text(transport(&listening, base, pin)).await;
    assert_eq!(
        text,
        format!(
            "the connect failed: {}: the certificate is revoked",
            key(&listening)
        )
    );
}

#[tokio::test]
async fn revoked_certificate_is_refused() {
    let authority = Authority::new();
    let signed = signed_for_localhost(&authority);
    revoked(&authority, &signed, None).await;
}

#[tokio::test]
async fn revoked_and_expired_is_refused() {
    let authority = Authority::new();
    let mut params = params(&["127.0.0.1"], None);
    valid_between(&mut params, -30, -1);
    let signed = authority.sign(params);
    revoked(&authority, &signed, Some(Fingerprint::of(&signed.der))).await;
}

#[tokio::test]
async fn self_signed_authority_with_its_pin_connects() {
    let mut params = params(&["127.0.0.1"], None);
    params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
    let signed = self_signed(params);
    let (_game, listening) = game(GameTls::new(&signed)).await;
    let pin = Some(Fingerprint::of(&signed.der));
    connect_and_read(&transport(
        &listening,
        roots(&Authority::new().der, Vec::new()),
        pin,
    ))
    .await;
}

#[tokio::test]
async fn broken_name_constraint_is_refused() {
    let authority = Authority::excluding_localhost();
    let signed = signed_for_localhost(&authority);
    let (_game, listening) = game(GameTls::new(&signed)).await;
    let pin = Some(Fingerprint::of(&signed.der));
    let text = refusal_text(transport(
        &listening,
        roots(&authority.der, Vec::new()),
        pin,
    ))
    .await;
    assert!(
        text.starts_with(&format!(
            "the connect failed: {}: the certificate is refused:",
            key(&listening)
        )),
        "{text}"
    );
}

/// The parameters of a certificate for `names` with the common name `game.example.org`. Each
/// certificate of these parameters signs itself with a new key. So a root and a game certificate
/// of them have one name and two keys.
fn same_name(names: &[&str]) -> CertificateParams {
    params(names, Some("game.example.org"))
}

/// A root with the name of the game certificate and an RSA key. The key is of another kind
/// than the ECDSA signature of the game certificate, so the roots say that the algorithm does
/// not fit the key.
fn root_of_another_key_kind() -> Signed {
    self_signed_rsa(same_name(&[]))
}

/// A root with the name of the game certificate and another ECDSA key. The key is of the kind
/// of the signature, so the roots say that the signature is bad.
fn root_of_the_same_key_kind() -> Signed {
    self_signed(same_name(&[]))
}

/// Checks that a world with the pin of a game certificate connects, when `root` is the only
/// trusted root.
async fn pin_connects(root: &Signed) {
    let signed = self_signed(same_name(&["127.0.0.1"]));
    let (_game, listening) = game(GameTls::new(&signed)).await;
    let pin = Some(Fingerprint::of(&signed.der));
    connect_and_read(&transport(&listening, roots(&root.der, Vec::new()), pin)).await;
}

/// Checks that a world with no pin gets the refusal with the pin line, when `root` is the only
/// trusted root.
async fn no_pin_shows_the_pin_line(root: &Signed) {
    let signed = self_signed(same_name(&["127.0.0.1"]));
    let (_game, listening) = game(GameTls::new(&signed)).await;
    let text = refusal_text(transport(&listening, roots(&root.der, Vec::new()), None)).await;
    let fingerprint = Fingerprint::of(&signed.der);
    assert_eq!(
        text,
        format!(
            "the connect failed: {}: the roots of the system do not trust the certificate: no \
             certificate with the name of its issuer signed it. Its SHA-256 fingerprint is \
             {fingerprint}. Compare it with the fingerprint that the owner of the game gives. To \
             trust only this certificate, add the line `pin = \"{fingerprint}\"` to the table \
             `tls` of the world",
            key(&listening)
        )
    );
}

#[tokio::test]
async fn pin_with_a_same_name_root_of_another_key_kind_connects() {
    pin_connects(&root_of_another_key_kind()).await;
}

#[tokio::test]
async fn pin_with_a_same_name_root_of_the_same_key_kind_connects() {
    pin_connects(&root_of_the_same_key_kind()).await;
}

#[tokio::test]
async fn no_pin_with_a_same_name_root_of_another_key_kind_shows_the_pin_line() {
    no_pin_shows_the_pin_line(&root_of_another_key_kind()).await;
}

#[tokio::test]
async fn no_pin_with_a_same_name_root_of_the_same_key_kind_shows_the_pin_line() {
    no_pin_shows_the_pin_line(&root_of_the_same_key_kind()).await;
}

#[tokio::test]
async fn another_pin_with_a_same_name_root_is_refused() {
    let root = root_of_another_key_kind();
    let signed = self_signed(same_name(&["127.0.0.1"]));
    let (_game, listening) = game(GameTls::new(&signed)).await;
    let pin = Fingerprint::from_bytes([0xAB; 32]);
    let text = refusal_text(transport(
        &listening,
        roots(&root.der, Vec::new()),
        Some(pin),
    ))
    .await;
    assert_eq!(
        text,
        format!(
            "the connect failed: {}: the certificate is not the pinned one: the pin is SHA-256 \
             {pin}, and the game showed SHA-256 {}",
            key(&listening),
            Fingerprint::of(&signed.der)
        )
    );
}

#[tokio::test]
async fn same_name_root_does_not_pass_another_host() {
    let root = root_of_another_key_kind();
    let signed = self_signed(same_name(&["other.example.org"]));
    let (_game, listening) = game(GameTls::new(&signed)).await;
    let pin = Some(Fingerprint::of(&signed.der));
    let text = refusal_text(transport(&listening, roots(&root.der, Vec::new()), pin)).await;
    assert!(
        text.starts_with(&format!("the connect failed: {}:", key(&listening)))
            && text.contains("other.example.org"),
        "{text}"
    );
}

/// Checks that a pinned certificate that breaks the name constraint of its authority is refused,
/// when the game also shows a certificate with the name of the authority and another key. The
/// roots then find a second path, whose signature error ranks above the name constraint.
async fn junk_certificate_does_not_hide_the_name_constraint(params: CertificateParams) {
    let authority = Authority::excluding_localhost();
    let signed = authority.sign(params);
    let tls = GameTls::new(&signed).also_shows(Authority::new().der);
    let (_game, listening) = game(tls).await;
    let pin = Some(Fingerprint::of(&signed.der));
    let text = refusal_text(transport(
        &listening,
        roots(&authority.der, Vec::new()),
        pin,
    ))
    .await;
    assert!(
        text.starts_with(&format!(
            "the connect failed: {}: the certificate is refused:",
            key(&listening)
        )),
        "{text}"
    );
}

#[tokio::test]
async fn junk_certificate_of_the_game_does_not_hide_a_broken_name_constraint() {
    junk_certificate_does_not_hide_the_name_constraint(params(&["127.0.0.1"], None)).await;
}

#[tokio::test]
async fn junk_certificate_of_the_game_does_not_hide_a_broken_name_constraint_after_the_dates() {
    let mut params = params(&["127.0.0.1"], None);
    valid_between(&mut params, -30, -1);
    junk_certificate_does_not_hide_the_name_constraint(params).await;
}

#[tokio::test]
async fn expired_pin_with_a_same_name_root_connects() {
    let root = root_of_another_key_kind();
    let mut params = same_name(&["127.0.0.1"]);
    valid_between(&mut params, -30, -1);
    let signed = self_signed(params);
    let (_game, listening) = game(GameTls::new(&signed)).await;
    let pin = Some(Fingerprint::of(&signed.der));
    connect_and_read(&transport(&listening, roots(&root.der, Vec::new()), pin)).await;
}

/// Connects with the pin of a certificate, then connects to a game that shows the same
/// certificate but signs the handshake of `version` with another key. Gives the error of the
/// second connect.
async fn pinned_then_signed_by_another_key(
    version: &'static rustls::SupportedProtocolVersion,
) -> io::Error {
    let authority = Authority::new();
    let signed = self_signed(params(&["127.0.0.1"], None));
    let other = self_signed(params(&["127.0.0.1"], None));
    let pin = Some(Fingerprint::of(&signed.der));
    let (_game, listening) = game(GameTls::new(&signed).versions(&[version])).await;
    let base = roots(&authority.der, Vec::new());
    // With the right key, the pinned certificate connects.
    connect_and_read(&transport(&listening, Arc::clone(&base), pin)).await;
    drop(listening);
    let (_game, listening) =
        game(GameTls::new(&signed).signed_by(&other).versions(&[version])).await;
    transport(&listening, base, pin)
        .connect(&world_name("alpha/aria"))
        .await
        .map(|_| ())
        .unwrap_err()
}

fn refusal(error: &io::Error) -> Option<&Refused> {
    error.get_ref()?.downcast_ref()
}

#[tokio::test]
async fn pin_never_skips_the_tls12_signature() {
    let error = pinned_then_signed_by_another_key(&version::TLS12).await;
    let refused = refusal(&error).unwrap_or_else(|| panic!("{error}"));
    assert!(refused.0.contains("did not sign"), "{refused}");
}

#[tokio::test]
async fn pin_never_skips_the_tls13_signature() {
    let error = pinned_then_signed_by_another_key(&version::TLS13).await;
    let refused = refusal(&error).unwrap_or_else(|| panic!("{error}"));
    assert!(refused.0.contains("did not sign"), "{refused}");
}

/// The fixture `name` of the TLS tests.
fn fixture(name: &str) -> String {
    concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/tls/").to_owned() + name
}

/// A self-signed certificate of X.509 version 1 for the common name `127.0.0.1`.
/// `openssl req -x509 -x509v1 -subj "/CN=127.0.0.1"` made it and its key, because rcgen makes
/// only version 3.
fn version_1_certificate() -> CertificateDer<'static> {
    CertificateDer::from_pem_file(fixture("game-v1.pem")).unwrap()
}

/// A game that shows the certificate of version 1 and signs with its key.
fn version_1() -> GameTls {
    let key = PrivateKeyDer::from_pem_file(fixture("game-v1.key.pem")).unwrap();
    GameTls::from_der(version_1_certificate(), key)
}

/// A verifier that accepts each certificate, as a platform can, and checks each handshake
/// signature as rustls does.
#[derive(Debug)]
struct AcceptsEach;

impl ServerCertVerifier for AcceptsEach {
    fn verify_server_cert(
        &self,
        _end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let algorithms = provider().signature_verification_algorithms;
        rustls::crypto::verify_tls12_signature(message, cert, dss, &algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let algorithms = provider().signature_verification_algorithms;
        rustls::crypto::verify_tls13_signature(message, cert, dss, &algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        provider()
            .signature_verification_algorithms
            .supported_schemes()
    }
}

/// The refusal of the version-1 certificate with its pin, with `base` as the roots.
async fn version_1_refusal(base: Arc<dyn ServerCertVerifier>) -> String {
    let pin = Fingerprint::of(&version_1_certificate());
    let (_game, listening) = game(version_1()).await;
    let transport = transport(&listening, base, Some(pin));
    let error = transport
        .connect(&world_name("alpha/aria"))
        .await
        .err()
        .unwrap();
    refusal(&error)
        .unwrap_or_else(|| panic!("{error}"))
        .0
        .clone()
}

#[tokio::test]
async fn version_1_certificate_is_refused() {
    let text = version_1_refusal(roots(&Authority::new().der, Vec::new())).await;
    assert!(text.contains("X.509 version 1"), "{text}");
}

#[tokio::test]
async fn version_1_certificate_past_the_roots_is_refused() {
    let text = version_1_refusal(Arc::new(AcceptsEach)).await;
    assert!(text.contains("X.509 version 1"), "{text}");
}

#[tokio::test]
async fn no_roots_is_refused() {
    let signed = signed_for_localhost(&Authority::new());
    let (_game, listening) = game(GameTls::new(&signed)).await;
    let transport = TlsTransport::new(
        "127.0.0.1",
        listening.addr().port(),
        Err("the roots of the system did not load: none".to_owned()),
        Some(Fingerprint::of(&signed.der)),
    );
    let error = transport
        .connect(&world_name("alpha/aria"))
        .await
        .err()
        .unwrap();
    let refused = error
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<Refused>())
        .map(ToString::to_string);
    assert_eq!(
        refused.as_deref(),
        Some(
            format!(
                "{}: the roots of the system did not load: none",
                key(&listening)
            )
            .as_str()
        )
    );
}

#[tokio::test]
async fn bad_host_is_refused() {
    let base = roots(&Authority::new().der, Vec::new());
    let transport = TlsTransport::new("bad host", 4201, Ok(base), None);
    let error = transport
        .connect(&world_name("alpha/aria"))
        .await
        .err()
        .unwrap();
    let text = refusal(&error).map(|refused| refused.0.clone());
    assert!(
        text.as_deref()
            .is_some_and(|text| text.starts_with("bad host:4201: ")
                && text.contains("not a valid server name")),
        "{error}"
    );
}

mod certificate_check {
    use std::time::Duration;

    use tokio::net::TcpListener;

    use super::*;

    async fn check(listening: &Listening, authority: &Authority) -> CertificateCheck {
        check_certificate(
            "127.0.0.1",
            listening.addr().port(),
            Ok(roots(&authority.der, Vec::new())),
            CHECK_TIMEOUT,
        )
        .await
    }

    #[tokio::test]
    async fn a_trusted_certificate_needs_no_pin() {
        let authority = Authority::new();
        let (_game, listening) = game(GameTls::new(&signed_for_localhost(&authority))).await;
        assert_eq!(
            check(&listening, &authority).await,
            CertificateCheck::Trusted
        );
    }

    #[tokio::test]
    async fn a_certificate_that_signs_itself_gives_the_pin_that_connects() {
        let authority = Authority::new();
        let signed = self_signed(params(&["127.0.0.1"], None));
        let (_game, listening) = game(GameTls::new(&signed)).await;
        let CertificateCheck::Pinnable { fingerprint, cause } = check(&listening, &authority).await
        else {
            panic!("no pin is offered");
        };
        assert_eq!(fingerprint, Fingerprint::of(&signed.der));
        assert_ne!(cause, "");
        connect_and_read(&transport(
            &listening,
            roots(&authority.der, Vec::new()),
            Some(fingerprint),
        ))
        .await;
    }

    #[tokio::test]
    async fn a_certificate_of_another_name_is_refused_with_no_pin() {
        let authority = Authority::new();
        let signed = self_signed(params(&["mux.example.org"], None));
        let (_game, listening) = game(GameTls::new(&signed)).await;
        let found = check(&listening, &authority).await;
        assert!(matches!(found, CertificateCheck::Refused(_)), "{found:?}");
    }

    #[tokio::test]
    async fn no_game_leaves_the_certificate_unreached() {
        let refused = mu_fake_server::RefusedPort::new().unwrap();
        let authority = Authority::new();
        let found = check_certificate(
            "127.0.0.1",
            refused.port(),
            Ok(roots(&authority.der, Vec::new())),
            CHECK_TIMEOUT,
        )
        .await;
        assert!(matches!(found, CertificateCheck::Unreached(_)), "{found:?}");
    }

    // The clock is paused, so the timeout passes when the check waits on the silent game.
    #[tokio::test(start_paused = true)]
    async fn a_silent_game_times_out() {
        // The system accepts the TCP connection, and nothing answers the handshake.
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let authority = Authority::new();
        let found = check_certificate(
            "127.0.0.1",
            port,
            Ok(roots(&authority.der, Vec::new())),
            Duration::from_millis(200),
        )
        .await;
        assert!(
            matches!(&found, CertificateCheck::Unreached(text) if text.contains("no answer")),
            "{found:?}"
        );
    }
}
