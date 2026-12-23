//! Who refuses whom in a handshake, over a stream in memory.

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use aws_lc_rs::signature::Ed25519KeyPair;
use mu_identity::code::{Commitment, Nonce, agree_as_device, agree_as_server};
use mu_identity::key::PrivateKey;
use mu_identity::message::{self, FromDevice, FromServer};
use mu_identity::tls::{self, Accepted, Protocol, api_config, client_config, pairing_config};
use rustls::client::{AlwaysResolvesClientRawPublicKeys, Resumption};
use rustls::crypto::CryptoProvider;
use rustls::crypto::aws_lc_rs::{default_provider, kx_group, sign::any_supported_type};
use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::server::AlwaysResolvesServerRawPublicKeys;
use rustls::sign::{CertifiedKey, Signer, SigningKey};
use rustls::{
    AlertDescription, ClientConfig, Error, PeerIncompatible, PeerMisbehaved, ServerConfig,
    SignatureAlgorithm, SignatureScheme,
};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _, DuplexStream};
use tokio_rustls::client::TlsStream;

type ServerSide = io::Result<Accepted<DuplexStream>>;
type ClientSide = io::Result<TlsStream<DuplexStream>>;

/// Runs both sides of one handshake. The server writes one byte, and the client reads it, so the
/// client learns of a refusal.
async fn handshake(
    client: &Arc<ClientConfig>,
    api: &Arc<ServerConfig>,
    pairing: Option<&Arc<ServerConfig>>,
) -> (ClientSide, ServerSide) {
    let (near, far) = tokio::io::duplex(64 * 1024);
    let server = async {
        let mut accepted = tls::accept(far, Arc::clone(api), || pairing.cloned()).await?;
        accepted.stream.write_all(b"!").await?;
        accepted.stream.flush().await?;
        Ok(accepted)
    };
    let client = async {
        let mut stream = tls::connect(near, Arc::clone(client)).await?;
        stream.read_u8().await?;
        Ok(stream)
    };
    tokio::join!(client, server)
}

/// The TLS error of a side that failed.
fn error_of<T>(side: io::Result<T>) -> Error {
    let error = side.err().expect("the side fails");
    error
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<Error>())
        .unwrap_or_else(|| panic!("no TLS error: {error}"))
        .clone()
}

fn key() -> PrivateKey {
    PrivateKey::generate().unwrap()
}

/// The client configuration of `device` for `server`, and a server that knows only `device`.
fn pair(device: &PrivateKey, server: &PrivateKey) -> (Arc<ClientConfig>, Arc<ServerConfig>) {
    let known = device.public().hash();
    let api = api_config(server, move |hash| Ok(*hash == known)).unwrap();
    let client = client_config(device, Protocol::Api, server.public().hash()).unwrap();
    (Arc::new(client), Arc::new(api))
}

fn certified(entry: &[u8], pkcs8: &[u8]) -> Arc<CertifiedKey> {
    let der = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(pkcs8.to_vec()));
    let signer = any_supported_type(&der).unwrap();
    Arc::new(CertifiedKey::new(vec![entry.to_vec().into()], signer))
}

/// A side that shows the key of `shown` and signs with another key.
fn impostor(shown: &PrivateKey) -> Arc<CertifiedKey> {
    certified(shown.public().der(), key().pkcs8())
}

#[tokio::test]
async fn the_server_learns_the_key_of_the_device() {
    let (device, server) = (key(), key());
    let (client, api) = pair(&device, &server);
    let (client, accepted) = handshake(&client, &api, None).await;
    client.unwrap();
    let accepted = accepted.unwrap();
    assert_eq!(accepted.protocol, Protocol::Api);
    assert_eq!(&accepted.peer, device.public());
}

#[tokio::test]
async fn an_unpaired_device_is_refused() {
    let server = key();
    let (_, api) = pair(&key(), &server);
    let stranger = client_config(&key(), Protocol::Api, server.public().hash()).unwrap();
    let (client, accepted) = handshake(&Arc::new(stranger), &api, None).await;
    assert!(accepted.is_err());
    assert_eq!(
        error_of(client),
        Error::AlertReceived(AlertDescription::AccessDenied)
    );
}

#[tokio::test]
async fn another_server_is_refused() {
    let device = key();
    let (client, _) = pair(&device, &key());
    let (_, other) = pair(&device, &key());
    let (client, accepted) = handshake(&client, &other, None).await;
    assert!(client.is_err());
    assert_eq!(
        error_of(accepted),
        Error::AlertReceived(AlertDescription::AccessDenied)
    );
}

/// An Ed25519 key. If it is `stubborn`, it signs with Ed25519 for each offer.
#[derive(Debug)]
struct Ed25519 {
    signer: Arc<dyn SigningKey>,
    stubborn: bool,
}

impl SigningKey for Ed25519 {
    fn choose_scheme(&self, offered: &[SignatureScheme]) -> Option<Box<dyn Signer>> {
        let own = [SignatureScheme::ED25519];
        self.signer
            .choose_scheme(if self.stubborn { &own } else { offered })
    }

    fn algorithm(&self) -> SignatureAlgorithm {
        self.signer.algorithm()
    }
}

/// A client for `server` with an Ed25519 key.
fn classic_client(server: &PrivateKey, protocol: Protocol, stubborn: bool) -> Arc<ClientConfig> {
    let pkcs8 = Ed25519KeyPair::generate().unwrap().to_pkcs8v1().unwrap();
    let der = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(pkcs8.as_ref().to_vec()));
    let signer = any_supported_type(&der).unwrap();
    let entry = signer.public_key().unwrap().to_vec();
    let key = Arc::new(Ed25519 { signer, stubborn });
    let certified = Arc::new(CertifiedKey::new(vec![entry.into()], key));
    let mut client = client_config(&self::key(), protocol, server.public().hash()).unwrap();
    client.client_auth_cert_resolver = Arc::new(AlwaysResolvesClientRawPublicKeys::new(certified));
    Arc::new(client)
}

#[tokio::test]
async fn an_ed25519_device_is_refused() {
    let server = key();
    let api = Arc::new(api_config(&server, |_| Ok(true)).unwrap());
    let client = classic_client(&server, Protocol::Api, false);
    let (client, accepted) = handshake(&client, &api, None).await;
    assert!(accepted.is_err());
    assert_eq!(
        error_of(client),
        Error::AlertReceived(AlertDescription::CertificateRequired)
    );
}

#[tokio::test]
async fn a_signature_that_nobody_offered_cannot_pair() {
    let server = key();
    let (_, api) = pair(&key(), &server);
    let pairing = Arc::new(pairing_config(&server).unwrap());
    let client = classic_client(&server, Protocol::Pairing, true);
    let (_, accepted) = handshake(&client, &api, Some(&pairing)).await;
    assert_eq!(
        error_of(accepted),
        Error::PeerMisbehaved(PeerMisbehaved::SignedHandshakeWithUnadvertisedSigScheme)
    );
}

#[tokio::test]
async fn a_wrong_signature_is_refused() {
    let (device, server) = (key(), key());
    let (client, api) = pair(&device, &server);

    let mut thief = ClientConfig::clone(&client);
    thief.client_auth_cert_resolver =
        Arc::new(AlwaysResolvesClientRawPublicKeys::new(impostor(&device)));
    let (refused, _) = handshake(&Arc::new(thief), &api, None).await;
    assert_eq!(
        error_of(refused),
        Error::AlertReceived(AlertDescription::DecryptError)
    );

    let mut false_server = ServerConfig::clone(&api);
    false_server.cert_resolver =
        Arc::new(AlwaysResolvesServerRawPublicKeys::new(impostor(&server)));
    let (_, refused) = handshake(&client, &Arc::new(false_server), None).await;
    assert_eq!(
        error_of(refused),
        Error::AlertReceived(AlertDescription::DecryptError)
    );
}

#[tokio::test]
async fn another_key_exchange_is_refused() {
    let (device, server) = (key(), key());
    let (client, api) = pair(&device, &server);
    let classic = CryptoProvider {
        kx_groups: vec![kx_group::X25519],
        ..default_provider()
    };
    let resolver = Arc::clone(&client.client_auth_cert_resolver);
    let mut client = ClientConfig::builder_with_provider(Arc::new(classic))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .with_root_certificates(rustls::RootCertStore::empty())
        .with_client_cert_resolver(resolver);
    client.alpn_protocols = vec![Protocol::Api.name().to_vec()];
    let (_, accepted) = handshake(&Arc::new(client), &api, None).await;
    assert_eq!(
        error_of(accepted),
        Error::PeerIncompatible(PeerIncompatible::NoKxGroupsInCommon)
    );
}

#[tokio::test]
async fn a_revoked_device_cannot_resume() {
    let (device, server) = (key(), key());
    let paired = Arc::new(AtomicBool::new(true));
    let api = api_config(&server, {
        let paired = Arc::clone(&paired);
        move |_| Ok(paired.load(Ordering::SeqCst))
    });
    let api = Arc::new(api.unwrap());
    let mut client = client_config(&device, Protocol::Api, server.public().hash()).unwrap();
    // A client that keeps each ticket, as another program could.
    client.resumption = Resumption::in_memory_sessions(8);
    let client = Arc::new(client);

    let (first, _) = handshake(&client, &api, None).await;
    first.unwrap();
    paired.store(false, Ordering::SeqCst);
    let (second, _) = handshake(&client, &api, None).await;
    assert_eq!(
        error_of(second),
        Error::AlertReceived(AlertDescription::AccessDenied)
    );
}

#[tokio::test]
async fn a_pairing_name_needs_an_open_pairing() {
    let server = key();
    let (_, api) = pair(&key(), &server);
    let pairing = Arc::new(pairing_config(&server).unwrap());
    let device = client_config(&key(), Protocol::Pairing, server.public().hash()).unwrap();
    let device = Arc::new(device);

    let (client, _) = handshake(&device, &api, None).await;
    assert_eq!(
        error_of(client),
        Error::AlertReceived(AlertDescription::NoApplicationProtocol)
    );

    let (client, accepted) = handshake(&device, &api, Some(&pairing)).await;
    client.unwrap();
    assert_eq!(accepted.unwrap().protocol, Protocol::Pairing);
}

#[tokio::test]
async fn a_paired_device_connects_during_a_pairing() {
    let (device, server) = (key(), key());
    let (client, api) = pair(&device, &server);
    let pairing = Arc::new(pairing_config(&server).unwrap());
    let (client, accepted) = handshake(&client, &api, Some(&pairing)).await;
    client.unwrap();
    assert_eq!(accepted.unwrap().protocol, Protocol::Api);
}

#[tokio::test]
async fn each_connection_has_its_own_code() {
    let (device, server) = (key(), key());
    let (client, api) = pair(&device, &server);
    let mut codes = Vec::new();
    for _ in 0..2 {
        let (client, accepted) = handshake(&client, &api, None).await;
        let (mut client, mut stream) = (client.unwrap(), accepted.unwrap().stream);
        let (of_client, of_server) = tokio::join!(
            async {
                let hash = commitment(&mut client).await;
                agree_as_device(&mut client, hash).await.unwrap()
            },
            async { agree_as_server(&mut stream).await.unwrap() },
        );
        assert_eq!(of_client, of_server);
        let shown = of_client.to_string();
        assert!(shown.len() == 6 && shown.bytes().all(|byte| byte.is_ascii_digit()));
        codes.push(of_client);
    }
    assert_ne!(codes[0], codes[1]);
}

/// The hash that the server sends first.
async fn commitment(client: &mut TlsStream<DuplexStream>) -> Commitment {
    match message::read(client).await.unwrap() {
        FromServer::Commit { hash } => hash,
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn a_server_cannot_change_its_number() {
    let (client, api) = pair(&key(), &key());
    let (client, accepted) = handshake(&client, &api, None).await;
    let (mut client, mut stream) = (client.unwrap(), accepted.unwrap().stream);
    let (first, second) = (Nonce::generate().unwrap(), Nonce::generate().unwrap());
    let asking = FromServer::Asking { nonce: second };
    message::write(&mut stream, &asking).await.unwrap();
    let error = agree_as_device(&mut client, first.commitment())
        .await
        .unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
}

#[tokio::test]
async fn a_server_shows_its_number_only_after_the_one_of_the_device() {
    let (client, api) = pair(&key(), &key());
    let (client, accepted) = handshake(&client, &api, None).await;
    let (mut client, mut stream) = (client.unwrap(), accepted.unwrap().stream);
    let name = "laptop".to_owned();
    message::write(&mut client, &FromDevice::Name { name })
        .await
        .unwrap();
    agree_as_server(&mut stream).await.unwrap_err();
    drop(stream);
    commitment(&mut client).await;
    assert!(message::read::<FromServer, _>(&mut client).await.is_err());
}
