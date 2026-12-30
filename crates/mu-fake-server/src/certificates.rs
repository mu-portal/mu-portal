//! Certificates for the fake games over TLS: a test authority, its certificates and their
//! revocation, and certificates that sign themselves. Only tests use them.
#![expect(
    clippy::missing_panics_doc,
    reason = "a test certificate that rcgen cannot make is a broken test"
)]

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub use rcgen::{CertificateParams, DnType, SanType, date_time_ymd};
use rcgen::{
    CertificateRevocationListParams, Issuer, KeyIdMethod, KeyPair, RevokedCertParams, SerialNumber,
};
use rustls::crypto::SupportedKxGroup;
use rustls::pki_types::{
    CertificateDer, CertificateRevocationListDer, PrivateKeyDer, PrivatePkcs8KeyDer,
};
use rustls::server::{ClientHello, ResolvesServerCert};
use rustls::sign::CertifiedKey;
use rustls::{ServerConfig, SupportedProtocolVersion, version};

/// A certificate and its private key.
#[derive(Debug)]
pub struct Signed {
    /// The certificate, in its DER form.
    pub der: CertificateDer<'static>,
    /// The serial number of the certificate.
    pub serial: u64,
    key: PrivatePkcs8KeyDer<'static>,
}

impl Signed {
    /// The private key of the certificate.
    #[must_use]
    pub fn key(&self) -> PrivateKeyDer<'static> {
        PrivateKeyDer::Pkcs8(self.key.clone_key())
    }
}

/// The parameters of a certificate for `names`. A name that parses as an IP address becomes an
/// IP address among the subject alternative names, and each other name a DNS name. The common
/// name is `common_name`, when it is given.
#[must_use]
pub fn params(names: &[&str], common_name: Option<&str>) -> CertificateParams {
    let names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
    let mut params = CertificateParams::new(names).unwrap();
    // rcgen gives a common name of its own. A test certificate has only the names it asks for.
    params.distinguished_name = rcgen::DistinguishedName::new();
    if let Some(common_name) = common_name {
        params
            .distinguished_name
            .push(DnType::CommonName, common_name);
    }
    params
}

/// Sets the dates of `params`: valid from `from_days` to `to_days` days from now. A negative
/// count is in the past.
pub fn valid_between(params: &mut CertificateParams, from_days: i64, to_days: i64) {
    let now = date_time_ymd(1970, 1, 1)
        + SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
    let at = |days: i64| {
        let span = Duration::from_secs(days.unsigned_abs() * 86_400);
        if days < 0 { now - span } else { now + span }
    };
    params.not_before = at(from_days);
    params.not_after = at(to_days);
}

/// The serial number that each new certificate gets, so that a revocation can name one.
fn next_serial() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

fn signed(
    params: CertificateParams,
    sign: impl FnOnce(&CertificateParams, &KeyPair) -> CertificateDer<'static>,
) -> Signed {
    signed_with(params, &KeyPair::generate().unwrap(), sign)
}

/// A certificate of `params` with the next serial number, which `sign` signs for `key`.
fn signed_with(
    mut params: CertificateParams,
    key: &KeyPair,
    sign: impl FnOnce(&CertificateParams, &KeyPair) -> CertificateDer<'static>,
) -> Signed {
    let serial = next_serial();
    params.serial_number = Some(SerialNumber::from(serial));
    let der = sign(&params, key);
    Signed {
        der,
        serial,
        key: PrivatePkcs8KeyDer::from(key.serialize_der()),
    }
}

/// A certificate that signs itself.
#[must_use]
pub fn self_signed(params: CertificateParams) -> Signed {
    signed(params, |params, key| {
        params.self_signed(key).unwrap().der().clone()
    })
}

/// A certificate that signs itself with a new RSA key. [`self_signed`] makes an ECDSA key.
#[must_use]
pub fn self_signed_rsa(params: CertificateParams) -> Signed {
    let key = KeyPair::generate_for(&rcgen::PKCS_RSA_SHA256).unwrap();
    signed_with(params, &key, |params, key| {
        params.self_signed(key).unwrap().der().clone()
    })
}

/// A test authority that signs certificates and revokes them.
pub struct Authority {
    /// The certificate of the authority, the root of a test.
    pub der: CertificateDer<'static>,
    issuer: Issuer<'static, KeyPair>,
}

impl std::fmt::Debug for Authority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Authority").finish_non_exhaustive()
    }
}

impl Default for Authority {
    fn default() -> Self {
        Self::new()
    }
}

impl Authority {
    /// A new authority with a new key.
    #[must_use]
    pub fn new() -> Self {
        Self::with(|_| {})
    }

    /// A new authority whose name constraints exclude `127.0.0.0/8`. A certificate that it signs
    /// for `127.0.0.1` breaks them.
    #[must_use]
    pub fn excluding_localhost() -> Self {
        Self::with(|params| {
            params.name_constraints = Some(rcgen::NameConstraints {
                permitted_subtrees: Vec::new(),
                excluded_subtrees: vec![rcgen::GeneralSubtree::IpAddress(rcgen::CidrSubnet::V4(
                    [127, 0, 0, 0],
                    [255, 0, 0, 0],
                ))],
            });
        })
    }

    fn with(change: impl FnOnce(&mut CertificateParams)) -> Self {
        let key = KeyPair::generate().unwrap();
        let mut params = CertificateParams::new(Vec::<String>::new()).unwrap();
        params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
        change(&mut params);
        params
            .distinguished_name
            .push(DnType::CommonName, "mu test authority");
        params.key_identifier_method = KeyIdMethod::Sha256;
        let der = params.self_signed(&key).unwrap().der().clone();
        Self {
            der,
            issuer: Issuer::new(params, key),
        }
    }

    /// A certificate that the authority signs.
    #[must_use]
    pub fn sign(&self, params: CertificateParams) -> Signed {
        signed(params, |params, key| {
            params.signed_by(key, &self.issuer).unwrap().der().clone()
        })
    }

    /// The revocation list of the authority, which revokes `revoked`.
    #[must_use]
    pub fn revocations(&self, revoked: &[&Signed]) -> CertificateRevocationListDer<'static> {
        let params = CertificateRevocationListParams {
            this_update: date_time_ymd(2000, 1, 1),
            next_update: date_time_ymd(2999, 1, 1),
            crl_number: SerialNumber::from(1_u64),
            issuing_distribution_point: None,
            revoked_certs: revoked
                .iter()
                .map(|signed| RevokedCertParams {
                    serial_number: SerialNumber::from(signed.serial),
                    revocation_time: date_time_ymd(2000, 1, 1),
                    reason_code: None,
                    invalidity_date: None,
                })
                .collect(),
            key_identifier_method: KeyIdMethod::Sha256,
        };
        params.signed_by(&self.issuer).unwrap().der().clone()
    }
}

/// The game side of a handshake: the chain that it shows, the key that signs the handshake, the
/// TLS versions and the key exchange groups.
#[derive(Debug)]
pub struct GameTls {
    chain: Vec<CertificateDer<'static>>,
    key: PrivateKeyDer<'static>,
    versions: Vec<&'static SupportedProtocolVersion>,
    groups: Option<Vec<&'static dyn SupportedKxGroup>>,
}

impl GameTls {
    /// A game that shows `signed` alone and signs with its key, with TLS 1.2 and TLS 1.3 and
    /// each group of the provider.
    #[must_use]
    pub fn new(signed: &Signed) -> Self {
        Self {
            chain: vec![signed.der.clone()],
            key: signed.key(),
            versions: vec![&version::TLS13, &version::TLS12],
            groups: None,
        }
    }

    /// Shows `certificate` after the certificates so far, as a certificate of the chain.
    #[must_use]
    pub fn also_shows(mut self, certificate: CertificateDer<'static>) -> Self {
        self.chain.push(certificate);
        self
    }

    /// A game that shows `certificate` alone and signs with `key`, for a certificate that
    /// rcgen cannot make, such as one of X.509 version 1.
    #[must_use]
    pub fn from_der(certificate: CertificateDer<'static>, key: PrivateKeyDer<'static>) -> Self {
        Self {
            chain: vec![certificate],
            key,
            versions: vec![&version::TLS13, &version::TLS12],
            groups: None,
        }
    }

    /// Signs the handshake with the key of `other`, which does not match the certificate.
    #[must_use]
    pub fn signed_by(mut self, other: &Signed) -> Self {
        self.key = other.key();
        self
    }

    /// Offers only `versions`.
    #[must_use]
    pub fn versions(mut self, versions: &[&'static SupportedProtocolVersion]) -> Self {
        self.versions = versions.to_vec();
        self
    }

    /// Offers only `groups`.
    #[must_use]
    pub fn groups(mut self, groups: Vec<&'static dyn SupportedKxGroup>) -> Self {
        self.groups = Some(groups);
        self
    }

    /// The server configuration.
    #[must_use]
    pub fn config(self) -> Arc<ServerConfig> {
        let mut provider = rustls::crypto::aws_lc_rs::default_provider();
        if let Some(groups) = self.groups {
            provider.kx_groups = groups;
        }
        let signing = provider.key_provider.load_private_key(self.key).unwrap();
        // `CertifiedKey::new` does not compare the key with the certificate, so a test can show
        // a certificate and sign with another key.
        let certified = Arc::new(CertifiedKey::new(self.chain, signing));
        let config = ServerConfig::builder_with_provider(Arc::new(provider))
            .with_protocol_versions(&self.versions)
            .unwrap()
            .with_no_client_auth()
            .with_cert_resolver(Arc::new(Always(certified)));
        Arc::new(config)
    }
}

#[derive(Debug)]
struct Always(Arc<CertifiedKey>);

impl ResolvesServerCert for Always {
    fn resolve(&self, _: ClientHello<'_>) -> Option<Arc<CertifiedKey>> {
        Some(Arc::clone(&self.0))
    }
}
