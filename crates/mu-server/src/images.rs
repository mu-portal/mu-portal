//! The pictures that the lines of a game name: the finder of their URLs, the fetch, and the
//! pictures that the server keeps.
//!
//! Another player can write a URL, so nothing here trusts it. [`Rules`] say which URL and which
//! address the server asks, and a client gets only a PNG that the server wrote.

use std::error::Error as StdError;
use std::io::{self, Cursor};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use image::{DynamicImage, ImageDecoder as _, ImageError, ImageFormat, ImageReader, Limits};
use linkify::{LinkFinder, LinkKind};
use mu_core::tls::{self, Roots};
use mu_core::{Event, EventKind, Source, WorldId, rules};
use reqwest::dns::{Name, Resolve, Resolving};
use reqwest::redirect::Policy;
use reqwest_ssrf_guard::{Acl, AclError};
use rustls::client::danger::ServerCertVerifier;
use sha2::{Digest as _, Sha256};
use tokio::sync::Semaphore;
use tokio::time::timeout;
use url::Url;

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

/// The networks that are not public and that [`Acl::deny_local_network`] leaves open.
const REFUSED_NETWORKS: [&str; 11] = [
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
    // Protocol assignments, discard and segment routing.
    "2001::/23",
    "100::/64",
    "5f00::/16",
];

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
            .fold(Acl::new().deny_local_network(), Acl::deny_cidr);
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
        let visible = rules::plain(text);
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
            .with_custom_certificate_verifier(roots?)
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
                    .is_some_and(|inner| inner.is::<AclError>());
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
pub enum Failure {
    /// The address of the host is one that the rules refuse.
    #[error("the address of the host is not public")]
    Address,
    /// The fetch needs more than [`REDIRECTS_MAX`] redirects.
    #[error("the host gives too many redirects")]
    Redirects,
    /// A redirect goes to a URL that the rules refuse.
    #[error("the host redirects to a URL that mu does not follow")]
    Redirect,
    /// The host answered with a status that is no success.
    #[error("the host answered with the status {0}")]
    Status(u16),
    /// The file has more than [`BODY_MAX`] bytes.
    #[error("the file is larger than 8 MiB")]
    TooLarge,
    /// The fetch took more than [`FETCH_TIME`].
    #[error("the fetch took longer than 20 seconds")]
    TooSlow,
    /// The name of the host does not resolve.
    #[error("the name of the host does not resolve")]
    Name,
    /// The connection did not open, or it ended too early.
    #[error("the connection to the host failed")]
    Connection,
    /// The file has another type, or it does not decode.
    #[error("the file is no PNG, JPEG, GIF or WebP picture")]
    NotAPicture,
    /// The picture takes more than [`DECODED_MAX`] bytes after the decode.
    #[error("the picture takes more than 128 MiB after the decode")]
    TooManyPixels,
}

impl Failure {
    /// Whether a later call for the same picture can work.
    #[must_use]
    pub fn can_retry(self) -> bool {
        match self {
            Self::Status(status) => status == 429 || (500..600).contains(&status),
            Self::TooSlow | Self::Name | Self::Connection => true,
            Self::Address
            | Self::Redirects
            | Self::Redirect
            | Self::TooLarge
            | Self::NotAPicture
            | Self::TooManyPixels => false,
        }
    }

    /// The failure in `error`: one of our own from the redirects or the resolver, or else a
    /// failed connection. The text of `error` can hold the URL, so it goes nowhere.
    fn of(error: &reqwest::Error) -> Self {
        let mut cause: Option<&(dyn StdError + 'static)> = Some(error);
        while let Some(error) = cause {
            if let Some(failure) = error.downcast_ref::<Self>() {
                return *failure;
            }
            cause = error.source();
        }
        Self::Connection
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

/// The pictures of the server: the finder and the fetch.
pub struct Images {
    rules: Rules,
    client: OnceLock<Option<reqwest::Client>>,
    /// The place of the one decode that can run.
    decodes: Arc<Semaphore>,
}

impl Default for Images {
    fn default() -> Self {
        Self::with_rules(Rules::public())
    }
}

impl Images {
    fn with_rules(rules: Rules) -> Self {
        Self {
            rules,
            client: OnceLock::new(),
            decodes: Arc::new(Semaphore::new(1)),
        }
    }

    /// The URLs of the pictures that `event` names, whatever the setting of its world.
    #[must_use]
    pub fn of_event(&self, event: &Event) -> Vec<String> {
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
        let client = self.client().ok_or(Failure::Connection)?;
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
    let png = png.into_inner();
    Ok(Picture {
        content_id: hex::encode(Sha256::digest(&png)),
        width: picture.width(),
        height: picture.height(),
        png,
    })
}

fn refused(error: &ImageError) -> Failure {
    match error {
        ImageError::Limits(_) => Failure::TooManyPixels,
        _ => Failure::NotAPicture,
    }
}

#[cfg(test)]
mod tests;
