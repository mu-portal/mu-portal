//! The pictures that the lines of a game name: the finder of their URLs, the fetch, and the
//! pictures that the server keeps.
//!
//! Another player can write a URL, so nothing here trusts it. `Rules` say which URL and which
//! address the server asks, and a client gets only a PNG that the server wrote.

use std::error::Error as StdError;
use std::io::{self, Cursor, ErrorKind};
use std::net::IpAddr;
use std::num::NonZeroU32;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, SystemTime};

use governor::state::keyed::HashMapStateStore;
use governor::{Quota, RateLimiter};
use image::{DynamicImage, ImageDecoder as _, ImageError, ImageFormat, ImageReader, Limits};
use linkify::{LinkFinder, LinkKind};
use moka::future::Cache;
use moka::policy::EvictionPolicy;
use mu_core::tls::{self, Roots};
use mu_core::{Event, EventKind, Source, TokioClock, Ulid, WorldIds, WorldName};
use reqwest::dns::{Name, Resolve, Resolving};
use reqwest::redirect::Policy;
use reqwest_ssrf_guard::{Acl, AclError};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, InvalidDnsNameError, ServerName, UnixTime};
use rustls::{DigitallySignedStruct, SignatureScheme};
use sha2::{Digest as _, Sha256};
use tokio::sync::Semaphore;
use tokio::time::timeout;
use tracing::{Instrument as _, Span};
use url::Url;

use self::store::{AGE_MAX_MS, Store};
use crate::convert::time_ms;

pub mod store;

/// The most pictures that one line names.
const PER_LINE: usize = 4;

/// The bytes of the visible text that the finder looks at.
const TEXT_MAX: usize = 8 * 1024;

/// The longest URL in bytes.
const URL_MAX: usize = 2048;

/// The ends of a path that name a picture, in lowercase.
const EXTENSIONS: [&str; 5] = [".png", ".jpg", ".jpeg", ".gif", ".webp"];

/// The most redirects of one fetch.
const REDIRECTS_MAX: usize = 3;

/// The time for the connection to a host.
const CONNECT_TIME: Duration = Duration::from_secs(5);

/// The time of one fetch, with its redirects, the read and the decode.
const FETCH_TIME: Duration = Duration::from_secs(20);

/// The most bytes of a file.
const BODY_MAX: usize = 8 * 1024 * 1024;

/// The most bytes of a picture after the decode.
const DECODED_MAX: u64 = 128 * 1024 * 1024;

/// The longest side of a picture that a client gets, in pixels.
const SIDE_MAX: u32 = 960;

/// The fetches that run at the same time.
const PLACES: usize = 4;

/// The time that a fetch waits for a place.
const PLACE_TIME: Duration = Duration::from_secs(5);

/// The fetches that a world can start at once.
const BURST: NonZeroU32 = NonZeroU32::new(30).expect("the burst is not 0");

/// The time after which a world can start one more fetch.
const REFILL: Duration = Duration::from_secs(2);

/// The most bytes that the server keeps in memory.
const MEMORY_MAX: u64 = 32 * 1024 * 1024;

/// How long the server keeps a failure, in milliseconds.
const FAILURE_MS: i64 = 10 * 60 * 1000;

/// The networks that are not public and that [`Acl::deny_local_network`] leaves open.
const REFUSED_NETWORKS: [&str; 9] = [
    // Benchmark tests.
    "198.18.0.0/15",
    // Documentation.
    "192.0.2.0/24",
    "198.51.100.0/24",
    "203.0.113.0/24",
    "2001:db8::/32",
    "3fff::/20",
    // The service address of the Azure hosts.
    "168.63.129.16/32",
    // The old 6to4 relays.
    "192.88.99.0/24",
    // Protocol assignments.
    "2001::/23",
];

/// Whether `address` is an IPv6 address outside `2000::/3`, the one block with public addresses.
/// The well-known prefix of NAT64 is no such address, because [`Acl`] checks the IPv4 address in
/// it.
fn is_reserved(address: IpAddr) -> bool {
    let IpAddr::V6(address) = address else {
        return false;
    };
    !matches!(
        address.segments(),
        [0x2000..=0x3fff, ..] | [0x64, 0xff9b, 0, 0, 0, 0, _, _]
    )
}

/// What the server accepts as the URL of a picture, and which hosts it asks.
#[derive(Clone)]
struct Rules {
    port: u16,
    acl: Acl,
    /// The roots of the certificates, or none for those of the system.
    roots: Option<Arc<dyn ServerCertVerifier>>,
}

impl Rules {
    /// The rules of the released server: only the port of `https`, only public addresses, and
    /// the roots of the system. Nothing changes them.
    fn public() -> Self {
        let acl = REFUSED_NETWORKS
            .iter()
            .map(|network| network.parse().expect("each network of the list parses"))
            .fold(Acl::new().deny_local_network(), Acl::deny_cidr)
            .deny_ip_when(is_reserved);
        Self {
            port: 443,
            acl,
            roots: None,
        }
    }

    /// Whether the server may ask for `url`, as far as the URL alone tells it.
    fn allowed(&self, url: &Url) -> bool {
        url.scheme() == "https"
            && url.has_host()
            && url.username().is_empty()
            && url.password().is_none()
            && url.port_or_known_default() == Some(self.port)
            && url.as_str().len() <= URL_MAX
    }

    /// Checks the address in `url`, if its host is one. The resolver checks the addresses of a
    /// name.
    fn check_address(&self, url: &Url) -> Result<(), Failure> {
        self.acl.validate_url(url).map_err(|_| Failure::Address)
    }

    /// The URLs of the pictures that `event` names: those of a line from the game that shows in
    /// some stream of the user. The setting of the world is not part of it.
    fn of_event(&self, event: &Event) -> Vec<String> {
        let is_shown = event.streams.names().iter().any(|name| !name.is_internal());
        if event.kind != EventKind::Line || event.source != Source::Game || !is_shown {
            return Vec::new();
        }
        self.find(&event.text)
    }

    /// The URLs of the pictures in the visible text of `text`, in their order and each one time.
    fn find(&self, text: &str) -> Vec<String> {
        let visible = mu_config::ansi::plain(text);
        let start = &visible[..visible.floor_char_boundary(TEXT_MAX)];
        let is_cut = start.len() < visible.len();
        let mut found: Vec<String> = Vec::new();
        for link in LinkFinder::new().kinds(&[LinkKind::Url]).links(start) {
            // The end of a link in the last word of a cut text is not known.
            if is_cut && !start[link.end()..].contains(char::is_whitespace) {
                break;
            }
            let url = link.as_str();
            if self.names_picture(url) && !found.iter().any(|known| known == url) {
                found.push(url.to_owned());
                if found.len() == PER_LINE {
                    break;
                }
            }
        }
        found
    }

    fn names_picture(&self, text: &str) -> bool {
        text.len() <= URL_MAX
            && Url::parse(text).is_ok_and(|url| {
                let path = url.path().to_ascii_lowercase();
                self.allowed(&url) && EXTENSIONS.iter().any(|end| path.ends_with(end))
            })
    }

    /// The HTTP client of these rules, or the text of why there is none.
    fn client(&self) -> Result<reqwest::Client, String> {
        let roots: Roots = match &self.roots {
            Some(roots) => Ok(Arc::clone(roots)),
            None => tls::platform_verifier(),
        };
        let tls = rustls::ClientConfig::builder_with_provider(tls::provider())
            .with_safe_default_protocol_versions()
            .map_err(|error| error.to_string())?
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(Silent(roots?)))
            .with_no_client_auth();
        let rules = self.clone();
        let redirects = Policy::custom(move |attempt| {
            if attempt.previous().len() > REDIRECTS_MAX {
                return attempt.error(Failure::Redirects);
            }
            if !rules.allowed(attempt.url()) {
                return attempt.error(Failure::Redirect);
            }
            match rules.check_address(attempt.url()) {
                Ok(()) => attempt.follow(),
                Err(failure) => attempt.error(failure),
            }
        });
        reqwest::Client::builder()
            .tls_backend_preconfigured(tls)
            .https_only(true)
            .dns_resolver(Resolver(self.acl.clone()))
            // A proxy does its own DNS, so it would go around the check of the addresses.
            .no_proxy()
            .redirect(redirects)
            .referer(false)
            .user_agent("mu")
            .no_gzip()
            .no_brotli()
            .no_zstd()
            .no_deflate()
            .pool_max_idle_per_host(0)
            .connect_timeout(CONNECT_TIME)
            .build()
            .map_err(|error| error.without_url().to_string())
    }
}

/// A check of the certificates that writes no log line. The check of the system logs each
/// certificate that it refuses, and its text can name the host.
#[derive(Debug)]
struct Silent(Arc<dyn ServerCertVerifier>);

impl ServerCertVerifier for Silent {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        tracing::dispatcher::with_default(&tracing::Dispatch::none(), || {
            self.0
                .verify_server_cert(end_entity, intermediates, server_name, ocsp_response, now)
        })
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.0.verify_tls12_signature(message, cert, dss)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.0.verify_tls13_signature(message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.0.supported_verify_schemes()
    }
}

/// The resolver of the client. It gives only the addresses that the rules accept, and the client
/// connects to those.
struct Resolver(Acl);

impl Resolve for Resolver {
    fn resolve(&self, name: Name) -> Resolving {
        let addresses = self.0.resolve(name);
        Box::pin(async move {
            addresses.await.map_err(|error| {
                let is_refused = error
                    .downcast_ref::<io::Error>()
                    .and_then(io::Error::get_ref)
                    .is_some_and(<dyn StdError + Send + Sync>::is::<AclError>);
                let failure = if is_refused {
                    Failure::Address
                } else {
                    Failure::Name
                };
                failure.into()
            })
        })
    }
}

/// Why the server gives no picture. The texts name no URL and no host.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum Failure {
    /// The address of the host is one that the rules refuse.
    #[error("the address of the host is not public")]
    Address,
    /// The fetch needs more than `REDIRECTS_MAX` redirects.
    #[error("the host gives too many redirects")]
    Redirects,
    /// A redirect goes to a URL that the rules refuse.
    #[error("the host redirects to a URL that mu does not follow")]
    Redirect,
    /// The host answered with a status that is no success.
    #[error("the host answered with the status {0}")]
    Status(u16),
    /// The file has more than `BODY_MAX` bytes.
    #[error("the file is larger than 8 MiB")]
    TooLarge,
    /// The fetch took more than `FETCH_TIME`.
    #[error("the fetch took longer than 20 seconds")]
    TooSlow,
    /// The name of the host does not resolve.
    #[error("the name of the host does not resolve")]
    Name,
    /// The connection did not open, or it ended too early.
    #[error("the connection to the host failed")]
    Connection,
    /// The system does not trust the certificate of the host, or it is for another name.
    #[error("the certificate of the host is not valid")]
    Certificate,
    /// The host answered with no TLS that the server takes, for example with an old version, or no
    /// certificate can hold its name.
    #[error("the host gives no secure connection that mu can use")]
    Tls,
    /// The answer of the host breaks the rules of HTTP.
    #[error("the host gives an answer that mu cannot read")]
    Answer,
    /// The server has no HTTP client, for example because the system has no root certificate. It
    /// tries to make one only one time.
    #[error("the server cannot check the certificate of a host")]
    NoClient,
    /// The file has another type, or it does not decode.
    #[error("the file is no PNG, JPEG, GIF or WebP picture")]
    NotAPicture,
    /// The picture takes more than `DECODED_MAX` bytes after the decode.
    #[error("the picture takes more than 128 MiB after the decode")]
    TooManyPixels,
    /// The world started too many fetches. The server asked no host.
    #[error("this world asks for too many pictures in a short time")]
    Limited,
    /// Too many fetches run. The server asked no host.
    #[error("the server fetches too many pictures at the moment")]
    Busy,
}

impl Failure {
    /// The value of `mu.image.result` for the fetch.
    fn name(self) -> &'static str {
        match self {
            Self::Address => "blocked",
            Self::Redirects | Self::Redirect => "redirects",
            Self::Status(_) => "status",
            Self::TooLarge => "too-large",
            Self::TooSlow => "too-slow",
            Self::NotAPicture => "not-a-picture",
            Self::TooManyPixels => "too-many-pixels",
            Self::Name
            | Self::Connection
            | Self::Certificate
            | Self::Tls
            | Self::Answer
            | Self::NoClient
            | Self::Limited
            | Self::Busy => "failed",
        }
    }

    /// Whether the server refused the call itself and asked no host.
    fn is_refusal(self) -> bool {
        matches!(self, Self::Limited | Self::Busy)
    }

    /// Whether a later call for the same picture can work.
    #[must_use]
    pub(crate) fn can_retry(self) -> bool {
        match self {
            Self::Status(status) => status == 429 || (500..600).contains(&status),
            Self::TooSlow | Self::Name | Self::Connection | Self::Limited | Self::Busy => true,
            Self::Address
            | Self::Redirects
            | Self::Redirect
            | Self::TooLarge
            | Self::Certificate
            | Self::Tls
            | Self::Answer
            | Self::NoClient
            | Self::NotAPicture
            | Self::TooManyPixels => false,
        }
    }

    /// The failure in `error`: one of our own from the redirects or the resolver, a TLS answer that
    /// the server refuses, a connection that did not open or that ended, or else an answer that the
    /// server cannot read. An alert means that the host refuses the connection. The text of `error`
    /// can hold the URL, so it goes nowhere.
    fn of(error: &reqwest::Error) -> Self {
        let mut is_lost = error.is_connect();
        let mut cause: Option<&(dyn StdError + 'static)> = Some(error);
        while let Some(error) = cause {
            if let Some(failure) = error.downcast_ref::<Self>() {
                return *failure;
            }
            if error.is::<InvalidDnsNameError>() {
                return Self::Tls;
            }
            is_lost |= error.downcast_ref().is_some_and(is_early_end)
                || error.downcast_ref().is_some_and(is_lost_connection);
            match error.downcast_ref() {
                Some(rustls::Error::InvalidCertificate(_)) => return Self::Certificate,
                Some(rustls::Error::AlertReceived(_)) => return Self::Connection,
                Some(_) => return Self::Tls,
                None => {}
            }
            // The source of an `io::Error` leaves out the error that it wraps.
            cause = match error.downcast_ref().and_then(io::Error::get_ref) {
                Some(wrapped) => Some(wrapped),
                None => error.source(),
            };
        }
        if is_lost {
            Self::Connection
        } else {
            Self::Answer
        }
    }
}

/// Whether `error` says that the connection ended before the whole answer came.
fn is_early_end(error: &hyper::Error) -> bool {
    error.is_incomplete_message() || error.is_closed() || error.is_canceled()
}

/// Whether `error` comes from a connection that ended, and not from what the host sent.
fn is_lost_connection(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        ErrorKind::ConnectionReset
            | ErrorKind::ConnectionAborted
            | ErrorKind::NotConnected
            | ErrorKind::BrokenPipe
            | ErrorKind::UnexpectedEof
            | ErrorKind::TimedOut
            | ErrorKind::HostUnreachable
            | ErrorKind::NetworkUnreachable
            | ErrorKind::NetworkDown
    )
}

/// The span and the metric of one fetch. They hold no URL and no host. A fetch whose caller goes
/// away counts as `failed`.
struct Record<'world> {
    world: &'world WorldName,
    /// The id of the world, if the engine lists it.
    id: Option<Ulid>,
    span: Span,
    result: &'static str,
}

impl<'world> Record<'world> {
    fn start(world: &'world WorldName, id: Option<Ulid>) -> Self {
        let span = tracing::info_span!(
            "image.fetch",
            mu.world.name = %world,
            mu.world.id = id.map(tracing::field::display),
            mu.image.result = tracing::field::Empty,
            otel.status_code = tracing::field::Empty,
        );
        Self {
            world,
            id,
            span,
            result: "failed",
        }
    }

    fn end(mut self, result: &'static str) {
        self.result = result;
    }
}

impl Drop for Record<'_> {
    fn drop(&mut self) {
        self.span.record("mu.image.result", self.result);
        if self.result != "ok" {
            self.span.record("otel.status_code", "ERROR");
        }
        tracing::event!(
            target: mu_core::METRICS_TARGET,
            tracing::Level::INFO,
            mu.world.name = %self.world,
            mu.world.id = self.id.map(tracing::field::display),
            mu.image.result = self.result,
            "monotonic_counter.mu.image.fetches" = 1_u64,
        );
    }
}

/// A picture that the server wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    /// The SHA-256 of `png` as lowercase hex.
    pub content_id: String,
    /// The width in pixels.
    pub width: u32,
    /// The height in pixels.
    pub height: u32,
    /// The file.
    pub png: Vec<u8>,
}

impl Picture {
    /// The picture in the file `png`, which the server wrote.
    #[must_use]
    pub fn new(png: Vec<u8>, width: u32, height: u32) -> Self {
        Self {
            content_id: hex::encode(Sha256::digest(&png)),
            width,
            height,
            png,
        }
    }
}

/// What the memory holds for a URL.
#[derive(Clone)]
enum Kept {
    Picture {
        picture: Arc<Picture>,
        fetched_ms: i64,
    },
    Failure {
        failure: Failure,
        at_ms: i64,
    },
}

impl Kept {
    /// Whether this is still the answer at `now_ms`. A refusal never is, because no host was
    /// asked.
    fn holds(&self, now_ms: i64) -> bool {
        match self {
            Self::Picture { fetched_ms, .. } => now_ms - fetched_ms < AGE_MAX_MS,
            Self::Failure { failure, at_ms } => {
                !failure.is_refusal() && (0..FAILURE_MS).contains(&(now_ms - at_ms))
            }
        }
    }

    /// The bytes that this takes in the memory with its key `url`.
    fn weight(&self, url: &str) -> u32 {
        // About what the cache itself needs for an entry.
        const ENTRY: usize = 256;
        let png = match self {
            Self::Picture { picture, .. } => picture.png.len(),
            Self::Failure { .. } => 0,
        };
        u32::try_from(ENTRY + url.len() + png).unwrap_or(u32::MAX)
    }
}

type WorldLimiter = RateLimiter<
    WorldName,
    HashMapStateStore<WorldName>,
    TokioClock,
    governor::middleware::NoOpMiddleware<std::time::Instant>,
>;

/// The pictures of the server: the finder, the fetch, and what the server keeps in memory and
/// in a file.
pub struct Images {
    rules: Rules,
    client: OnceLock<Option<reqwest::Client>>,
    memory: Cache<String, Kept>,
    file: Option<Arc<Store>>,
    limiter: WorldLimiter,
    places: Semaphore,
    /// The place of the one decode that can run.
    decodes: Arc<Semaphore>,
    /// The ids of the listed worlds, which the span and the metric of a fetch name.
    ids: Option<Arc<WorldIds>>,
}

impl Images {
    /// The pictures of the released server, which keeps them in the file at `file`. With none,
    /// it keeps them in memory alone. The first picture makes the file.
    #[must_use]
    pub fn new(file: Option<PathBuf>) -> Self {
        Self::with_rules(Rules::public(), file.map(Store::new))
    }

    fn with_rules(rules: Rules, file: Option<Store>) -> Self {
        let quota = Quota::with_period(REFILL)
            .expect("the time is not 0")
            .allow_burst(BURST);
        Self {
            rules,
            client: OnceLock::new(),
            memory: Cache::builder()
                .max_capacity(MEMORY_MAX)
                .weigher(|url: &String, kept: &Kept| kept.weight(url))
                // The default policy can refuse a new picture and keep an older one.
                .eviction_policy(EvictionPolicy::lru())
                .build(),
            file: file.map(Arc::new),
            limiter: RateLimiter::hashmap_with_clock(quota, TokioClock),
            places: Semaphore::new(PLACES),
            decodes: Arc::new(Semaphore::new(1)),
            ids: None,
        }
    }

    /// The same pictures, whose span and metric of a fetch name the id that `ids` holds for the
    /// world.
    #[must_use]
    pub(crate) fn with_ids(mut self, ids: Arc<WorldIds>) -> Self {
        self.ids = Some(ids);
        self
    }

    /// The URLs of the pictures that `event` names, whatever the setting of its world.
    #[must_use]
    pub(crate) fn of_event(&self, event: &Event) -> Vec<String> {
        self.rules.of_event(event)
    }

    /// The client, which the first fetch makes.
    fn client(&self) -> Option<&reqwest::Client> {
        self.client
            .get_or_init(|| {
                self.rules
                    .client()
                    .inspect_err(|error| tracing::warn!("the server fetches no pictures: {error}"))
                    .ok()
            })
            .as_ref()
    }

    /// The picture at `url`, which a line of `world` names: a kept one, or else the one of its
    /// host. Calls for one URL at the same time share one fetch.
    ///
    /// # Errors
    ///
    /// The [`Failure`] of the fetch, or the one that the server keeps from an earlier fetch.
    pub(crate) async fn get(&self, world: &WorldName, url: &str) -> Result<Arc<Picture>, Failure> {
        self.get_at(world, url, time_ms(SystemTime::now())).await
    }

    async fn get_at(
        &self,
        world: &WorldName,
        url: &str,
        now_ms: i64,
    ) -> Result<Arc<Picture>, Failure> {
        let entry = self
            .memory
            .entry_by_ref(url)
            .or_insert_with_if(self.load(world, url, now_ms), |kept| !kept.holds(now_ms))
            .await;
        let is_fresh = entry.is_fresh();
        if is_fresh {
            // The cache drops what is past its limit only now.
            self.memory.run_pending_tasks().await;
        }
        match entry.into_value() {
            Kept::Picture { picture, .. } => {
                if !is_fresh {
                    let url = url.to_owned();
                    self.in_file(move |file| file.used(&url, now_ms)).await;
                }
                Ok(picture)
            }
            Kept::Failure { failure, .. } => Err(failure),
        }
    }

    /// What the memory keeps for `url`: the picture of the file, or else the result of a fetch.
    async fn load(&self, world: &WorldName, url: &str, now_ms: i64) -> Kept {
        let key = url.to_owned();
        let stored = self.in_file(move |file| file.get(&key, now_ms)).await;
        if let Some(stored) = stored.flatten() {
            return Kept::Picture {
                picture: Arc::new(stored.picture),
                fetched_ms: stored.fetched_ms,
            };
        }
        match self.fetch_for(world, url).await {
            Ok(picture) => {
                let picture = Arc::new(picture);
                let (key, added) = (url.to_owned(), Arc::clone(&picture));
                self.in_file(move |file| file.add(&key, &added, now_ms))
                    .await;
                Kept::Picture {
                    picture,
                    fetched_ms: now_ms,
                }
            }
            Err(failure) => Kept::Failure {
                failure,
                at_ms: now_ms,
            },
        }
    }

    /// The result of `work` on the file, or none for a server with no file.
    async fn in_file<T: Send + 'static>(
        &self,
        work: impl FnOnce(&Store) -> T + Send + 'static,
    ) -> Option<T> {
        let file = Arc::clone(self.file.as_ref()?);
        tokio::task::spawn_blocking(move || work(&file)).await.ok()
    }

    /// Fetches the picture at `url` for `world`, if there is a place for one more fetch and the
    /// world did not reach its limit. The place comes first, so a fetch that gets none takes
    /// nothing from the limit.
    async fn fetch_for(&self, world: &WorldName, url: &str) -> Result<Picture, Failure> {
        let Ok(Ok(_place)) = timeout(PLACE_TIME, self.places.acquire()).await else {
            return Err(Failure::Busy);
        };
        self.limiter
            .check_key(world)
            .map_err(|_| Failure::Limited)?;
        let id = self.ids.as_ref().and_then(|ids| ids.get(world));
        let record = Record::start(world, id);
        let fetched = self.fetch(url).instrument(record.span.clone()).await;
        record.end(
            fetched
                .as_ref()
                .map_or_else(|failure| failure.name(), |_| "ok"),
        );
        fetched
    }

    /// Gets the picture at `url` from its host.
    async fn fetch(&self, url: &str) -> Result<Picture, Failure> {
        timeout(FETCH_TIME, async {
            let file = self.download(url).await?;
            self.decode_alone(move || decode(&file)).await
        })
        .await
        .unwrap_or(Err(Failure::TooSlow))
    }

    /// The bytes of the file at `url`.
    async fn download(&self, url: &str) -> Result<Vec<u8>, Failure> {
        let url = Url::parse(url)
            .ok()
            .filter(|url| self.rules.allowed(url))
            .ok_or(Failure::Redirect)?;
        self.rules.check_address(&url)?;
        let client = self.client().ok_or(Failure::NoClient)?;
        let sent = client.get(url).send().await;
        let mut response = sent.map_err(|error| Failure::of(&error))?;
        let status = response.status();
        if !status.is_success() {
            return Err(Failure::Status(status.as_u16()));
        }
        let is_too_large = |length: u64| length > BODY_MAX as u64;
        if response.content_length().is_some_and(is_too_large) {
            return Err(Failure::TooLarge);
        }
        let mut file = Vec::new();
        loop {
            let chunk = response.chunk().await;
            let Some(chunk) = chunk.map_err(|error| Failure::of(&error))? else {
                return Ok(file);
            };
            if file.len() + chunk.len() > BODY_MAX {
                return Err(Failure::TooLarge);
            }
            file.extend_from_slice(&chunk);
        }
    }

    /// Runs `work` in a thread of its own, after each earlier work ended. The place goes into
    /// the thread, so a caller that goes away does not let a second work start.
    async fn decode_alone(
        &self,
        work: impl FnOnce() -> Result<Picture, Failure> + Send + 'static,
    ) -> Result<Picture, Failure> {
        let place = Arc::clone(&self.decodes).acquire_owned().await;
        tokio::task::spawn_blocking(move || {
            let _place = place;
            work()
        })
        .await
        // A decoder that panicked.
        .unwrap_or(Err(Failure::NotAPicture))
    }
}

/// The picture in `file`, as a PNG of at most [`SIDE_MAX`] pixels on each side. Nothing of
/// `file` but its pixels goes into it.
fn decode(file: &[u8]) -> Result<Picture, Failure> {
    let mut reader = ImageReader::new(Cursor::new(file))
        .with_guessed_format()
        .map_err(|_| Failure::NotAPicture)?;
    if reader.format() == Some(ImageFormat::WebP) {
        check_webp(file)?;
    }
    let mut limits = Limits::no_limits();
    limits.max_alloc = Some(DECODED_MAX);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(|error| refused(&error))?;
    if decoder.total_bytes() > DECODED_MAX {
        return Err(Failure::TooManyPixels);
    }
    let orientation = decoder.orientation().map_err(|error| refused(&error))?;
    let mut picture = DynamicImage::from_decoder(decoder).map_err(|error| refused(&error))?;
    if picture.width() > SIDE_MAX || picture.height() > SIDE_MAX {
        picture = picture.thumbnail(SIDE_MAX, SIDE_MAX);
    }
    // After the copy, so that a turn needs no second large buffer.
    picture.apply_orientation(orientation);
    let picture = if picture.color().has_alpha() {
        DynamicImage::from(picture.into_rgba8())
    } else {
        DynamicImage::from(picture.into_rgb8())
    };
    let mut png = Cursor::new(Vec::new());
    picture
        .write_to(&mut png, ImageFormat::Png)
        .map_err(|error| refused(&error))?;
    Ok(Picture::new(
        png.into_inner(),
        picture.width(),
        picture.height(),
    ))
}

/// Checks the sizes in a WebP file, because the decoder of that format has no [`Limits`]. It
/// makes a buffer of the size that a chunk names before it reads the chunk, and it decodes a
/// `VP8` frame before it compares the size of the frame with the size of the picture. In an
/// animation, it decodes the chunk after an `ALPH` chunk as such a frame, whatever its name is.
fn check_webp(file: &[u8]) -> Result<(), Failure> {
    // The header of the file has 12 bytes, and the one of an animation frame has 16.
    let mut lists = vec![file.get(12..).unwrap_or_default()];
    while let Some(mut list) = lists.pop() {
        let mut is_after_alpha = false;
        while let Some((&[a, b, c, d, size @ ..], rest)) = list.split_first_chunk::<8>() {
            let size = usize::try_from(u32::from_le_bytes(size)).unwrap_or(usize::MAX);
            let data = rest.get(..size).ok_or(Failure::NotAPicture)?;
            let name = &[a, b, c, d];
            if name == b"VP8 " || is_after_alpha {
                let Some(&[w0, w1, h0, h1]) = data.get(6..10) else {
                    return Err(Failure::NotAPicture);
                };
                // The top 2 bits of each side are a scale that the decoder ignores.
                let pixels = |bytes| u64::from(u16::from_le_bytes(bytes) & 0x3fff);
                if pixels([w0, w1]) * pixels([h0, h1]) * 3 > DECODED_MAX {
                    return Err(Failure::TooManyPixels);
                }
            }
            if name == b"ANMF" {
                lists.push(data.get(16..).ok_or(Failure::NotAPicture)?);
            }
            is_after_alpha = name == b"ALPH";
            list = rest.get(size + size % 2..).unwrap_or_default();
        }
    }
    Ok(())
}

fn refused(error: &ImageError) -> Failure {
    match error {
        ImageError::Limits(_) => Failure::TooManyPixels,
        _ => Failure::NotAPicture,
    }
}

#[cfg(test)]
mod tests;
