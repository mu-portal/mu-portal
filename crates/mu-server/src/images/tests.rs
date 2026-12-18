//! The tests of the pictures.

use std::fs::{self, Permissions};
use std::future::{Future, Ready, ready};
use std::os::unix::fs::PermissionsExt as _;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::Router;
use axum::body::Body;
use axum::extract::Request;
use axum::http::header::{CONTENT_LENGTH, CONTENT_TYPE, LOCATION, SET_COOKIE};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse as _, Response};
use axum_server::accept::Accept;
use axum_server::tls_rustls::{RustlsAcceptor, RustlsConfig};
use futures::Stream;
use futures::future::BoxFuture;
use image::codecs::gif::GifEncoder;
use image::codecs::jpeg::JpegEncoder;
use image::{Frame, ImageEncoder as _, Rgb, RgbImage, Rgba, RgbaImage};
use mu_fake_server::certificates::{Authority, GameTls, params};
use proptest::prelude::*;
use rusqlite::Connection;
use rustls::client::WebPkiServerVerifier;
use tempfile::TempDir;
use tokio::net::TcpStream;
use tokio::sync::{oneshot, watch};
use tokio::task::JoinHandle;
use tokio::time::Instant;
use tracing_subscriber::fmt::format::FmtSpan;

use super::store::Limits as FileLimits;
use super::*;

mod call;

fn find(line: &str) -> Vec<String> {
    Rules::public().find(line)
}

/// A URL of a picture with `len` bytes that starts with `start`.
fn url_of(start: &str, len: usize) -> String {
    let name = "a".repeat(len - start.len() - ".png".len());
    format!("{start}{name}.png")
}

#[test]
fn a_url_in_a_line() {
    assert_eq!(
        find("Image: https://example.com/aria.jpg"),
        ["https://example.com/aria.jpg"]
    );
}

#[test]
fn punctuation_around_a_url() {
    assert_eq!(
        find("(see https://example.com/a.png), or <https://example.com/b.GIF?size=2>."),
        [
            "https://example.com/a.png",
            "https://example.com/b.GIF?size=2"
        ]
    );
}

#[test]
fn a_color_inside_a_url() {
    assert_eq!(
        find("https://example.com/\u{1b}[31maria.png\u{1b}[0m"),
        ["https://example.com/aria.png"]
    );
}

#[test]
fn urls_that_are_no_pictures() {
    for line in [
        "http://example.com/a.png",
        "https://example.com/a",
        "https://example.com/?f=a.png",
        "https://u:p@example.com/a.png",
        "https://u@example.com/a.png",
        "https://example.com:8443/a.png",
        "example.com/a.png",
    ] {
        assert_eq!(find(line), Vec::<String>::new(), "{line}");
    }
}

#[test]
fn four_pictures_at_most() {
    let urls = ["a", "b", "c", "d", "e"].map(|name| format!("https://example.com/{name}.png"));
    assert_eq!(find(&urls.join(" ")), urls[..4]);
}

#[test]
fn one_url_two_times() {
    let url = "https://example.com/a.webp";
    assert_eq!(find(&format!("{url} {url}")), [url]);
}

#[test]
fn a_long_url() {
    let url = url_of("https://example.com/", 2049);
    assert_eq!(find(&url), Vec::<String>::new());
}

#[test]
fn the_longest_url() {
    let url = url_of("https://example.com:443/", 2048);
    assert_eq!(find(&url), [url]);
}

#[test]
fn a_url_after_8_kib() {
    let line = format!("{} https://example.com/a.png", "a".repeat(8192));
    assert_eq!(find(&line), Vec::<String>::new());
}

#[test]
fn a_url_over_the_end_of_the_8_kib() {
    let url = "https://example.com/a.png";
    for rest in ["/x", "./x", ")x"] {
        // The text ends directly after the URL, or after the mark that follows it.
        for over in 0..rest.len() {
            let before = " ".repeat(8192 - url.len() - over);
            let line = format!("{before}{url}{rest}");
            assert_eq!(find(&line), Vec::<String>::new(), "{rest} {over}");
        }
    }
}

/// Text that often holds a URL, or a part of one.
fn lines() -> impl Strategy<Value = String> {
    let part = prop_oneof![
        Just("https://".to_owned()),
        Just("http://".to_owned()),
        Just("example.com".to_owned()),
        Just("u:p@".to_owned()),
        Just(":8443".to_owned()),
        Just("/a.png".to_owned()),
        Just("/b.JPEG ".to_owned()),
        Just("https://example.com/c.gif ".to_owned()),
        Just("\u{1b}[31m".to_owned()),
        "[ -~]{1,3}",
        any::<char>().prop_map(String::from),
        (1_usize..3000).prop_map(|count| "x".repeat(count)),
    ];
    prop::collection::vec(part, 0..40).prop_map(|parts| parts.concat())
}

proptest! {
    #[test]
    fn each_found_url_is_allowed(line in lines()) {
        let found = find(&line);
        prop_assert!(found.len() <= 4);
        for url in &found {
            prop_assert!(Rules::public().allowed(&Url::parse(url).unwrap()), "{url}");
            prop_assert!(mu_config::ansi::plain(&line).contains(url.as_str()), "{url}");
        }
    }
}

// The fetch, with a TLS host on this machine.

/// How a [`Host`] answers a path.
type Answer = Arc<dyn Fn(String) -> BoxFuture<'static, Response> + Send + Sync>;

/// A TLS host for `localhost`, `127.0.0.1` and `::1` on a free port of `127.0.0.1`. It counts
/// each TCP connection, and keeps the headers of each request with its path.
struct Host {
    port: u16,
    connections: Arc<AtomicUsize>,
    requests: Arc<watch::Sender<Vec<(String, HeaderMap)>>>,
    task: JoinHandle<()>,
}

impl Drop for Host {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// The TLS of a [`Host`], which counts the connections.
#[derive(Clone)]
struct Counting(RustlsAcceptor, Arc<AtomicUsize>);

impl<S: Send + 'static> Accept<TcpStream, S> for Counting {
    type Stream = <RustlsAcceptor as Accept<TcpStream, S>>::Stream;
    type Service = <RustlsAcceptor as Accept<TcpStream, S>>::Service;
    type Future = <RustlsAcceptor as Accept<TcpStream, S>>::Future;

    fn accept(&self, stream: TcpStream, service: S) -> Self::Future {
        self.1.fetch_add(1, Ordering::SeqCst);
        self.0.accept(stream, service)
    }
}

/// A listener for `localhost`, and its port.
fn listener() -> (std::net::TcpListener, u16) {
    let listener = mu_fake_server::local_listener().unwrap();
    let port = listener.local_addr().unwrap().port();
    (listener, port)
}

impl Host {
    fn start<F>(authority: &Authority, answer: impl Fn(String) -> F + Send + Sync + 'static) -> Self
    where
        F: Future<Output = Response> + Send + 'static,
    {
        let answer: Answer = Arc::new(move |path| Box::pin(answer(path)));
        let connections = Arc::new(AtomicUsize::new(0));
        let requests = Arc::new(watch::Sender::new(Vec::new()));
        let log = Arc::clone(&requests);
        let app = Router::new().fallback(move |request: Request| {
            let path = request.uri().path().to_owned();
            log.send_modify(|log| log.push((path.clone(), request.headers().clone())));
            answer(path)
        });
        let signed = authority.sign(params(&["localhost", "127.0.0.1", "::1"], None));
        let tls = RustlsConfig::from_config(GameTls::new(&signed).config());
        let (listener, port) = listener();
        let server = axum_server::from_tcp(listener)
            .unwrap()
            .acceptor(Counting(RustlsAcceptor::new(tls), Arc::clone(&connections)));
        let task = tokio::spawn(async move {
            server.serve(app.into_make_service()).await.unwrap();
        });
        Self {
            port,
            connections,
            requests,
            task,
        }
    }

    fn url(&self, path: &str) -> String {
        format!("https://localhost:{}{path}", self.port)
    }

    fn connections(&self) -> usize {
        self.connections.load(Ordering::SeqCst)
    }

    /// Waits until the host got `count` requests.
    async fn got(&self, count: usize) {
        let mut requests = self.requests.subscribe();
        requests.wait_for(|log| log.len() >= count).await.unwrap();
    }

    /// The count of the requests for `path`.
    fn requests_for(&self, path: &str) -> usize {
        let requests = self.requests.borrow();
        requests.iter().filter(|(each, _)| each == path).count()
    }
}

/// The rules of the released server, but with `port`, the roots of `authority`, and the name
/// `localhost` as a host that they trust. An address in a URL stays refused.
fn rules_for(authority: &Authority, port: u16) -> Rules {
    let mut roots = rustls::RootCertStore::empty();
    roots.add(authority.der.clone()).unwrap();
    let verifier = WebPkiServerVerifier::builder_with_provider(Arc::new(roots), tls::provider())
        .build()
        .unwrap();
    let public = Rules::public();
    Rules {
        port,
        acl: public.acl.allow_host("localhost"),
        roots: Some(verifier),
    }
}

/// A [`Host`] and the pictures of a server that trusts it.
fn host<F>(answer: impl Fn(String) -> F + Send + Sync + 'static) -> (Host, Images)
where
    F: Future<Output = Response> + Send + 'static,
{
    let authority = Authority::new();
    let host = Host::start(&authority, answer);
    let images = Images::with_rules(rules_for(&authority, host.port), None);
    (host, images)
}

/// A PNG of `width` by `height` pixels in one color.
fn png(width: u32, height: u32) -> Vec<u8> {
    file(
        &DynamicImage::from(RgbImage::from_pixel(width, height, Rgb([200, 30, 30]))),
        ImageFormat::Png,
    )
}

fn file(picture: &DynamicImage, format: ImageFormat) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    picture.write_to(&mut bytes, format).unwrap();
    bytes.into_inner()
}

fn redirect(to: &str) -> Response {
    (StatusCode::FOUND, [(LOCATION, to.to_owned())]).into_response()
}

/// Answers `/<n>.png` with a redirect to the path with the number below it, and `/0.png` with
/// a picture.
async fn countdown(path: String) -> Response {
    match path.trim_start_matches('/').trim_end_matches(".png") {
        "0" => png(3, 2).into_response(),
        n => redirect(&format!("/{}.png", n.parse::<u32>().unwrap() - 1)),
    }
}

/// The failure of a fetch of `/a.png` from a host that redirects it to `target`.
async fn redirected_to(target: impl Fn(u16) -> String) -> (Failure, Host) {
    let to = Arc::new(OnceLock::new());
    let answer = Arc::clone(&to);
    let (host, images) = host(move |path| {
        let to: String = answer.get().cloned().unwrap();
        async move {
            if path == "/a.png" {
                redirect(&to)
            } else {
                png(3, 2).into_response()
            }
        }
    });
    to.set(target(host.port)).unwrap();
    let failure = images.fetch(&host.url("/a.png")).await.unwrap_err();
    (failure, host)
}

#[test]
fn each_refused_network() {
    let rules = Rules::public();
    let check =
        |host: &str| rules.check_address(&Url::parse(&format!("https://{host}/a.png")).unwrap());
    let refused = [
        "10.0.0.1",
        "172.16.0.1",
        "192.168.1.1",
        "127.0.0.1",
        "169.254.169.254",
        "100.64.0.1",
        "198.18.0.1",
        "0.0.0.0",
        "224.0.0.1",
        "240.0.0.1",
        "255.255.255.255",
        "192.0.2.1",
        "198.51.100.1",
        "203.0.113.1",
        "168.63.129.16",
        "192.88.99.1",
        "[::1]",
        "[fc00::1]",
        "[fe80::1]",
        "[2001:db8::1]",
        "[2001:2::1]",
        "[100::1]",
        "[3fff::1]",
        "[5f00::1]",
        "[1::1]",
        "[200::1]",
        "[1fff::1]",
        "[4000::1]",
        "[8000::1]",
        "[::ffff:10.0.0.1]",
        "[::10.0.0.1]",
        "[64:ff9b::a00:1]",
        "[2002:a00:1::]",
        "[2001:0:a00:1::f5ff:fffe]",
    ];
    for host in refused {
        assert_eq!(check(host), Err(Failure::Address), "{host}");
    }
    for host in [
        "172.32.0.1",
        "198.17.255.255",
        "198.20.0.1",
        "[2000::1]",
        "[3ffe::1]",
        "[64:ff9b::ac20:1]",
    ] {
        assert_eq!(check(host), Ok(()), "{host}");
    }
}

#[tokio::test]
async fn a_name_with_a_local_address_is_refused() {
    let images = Images::new(None);
    assert_eq!(
        images.fetch("https://localhost/a.png").await,
        Err(Failure::Address)
    );
}

#[tokio::test]
async fn a_redirect_to_a_private_address_is_refused() {
    let (failure, host) =
        redirected_to(|port| format!("https://127.0.0.1:{port}/target.png")).await;
    assert_eq!(
        (failure, host.requests_for("/target.png")),
        (Failure::Address, 0)
    );
}

#[tokio::test]
async fn three_redirects_work() {
    let (host, images) = host(countdown);
    let picture = images.fetch(&host.url("/3.png")).await.unwrap();
    assert_eq!((picture.width, picture.height), (3, 2));
}

#[tokio::test]
async fn four_redirects_fail() {
    let (host, images) = host(countdown);
    let failure = images.fetch(&host.url("/4.png")).await;
    assert_eq!(
        (failure, host.requests_for("/0.png")),
        (Err(Failure::Redirects), 0)
    );
}

#[tokio::test]
async fn a_redirect_to_http_is_refused() {
    let (failure, host) = redirected_to(|port| format!("http://localhost:{port}/target.png")).await;
    assert_eq!((failure, host.connections()), (Failure::Redirect, 1));
}

#[tokio::test]
async fn a_redirect_to_another_port_is_refused() {
    let authority = Authority::new();
    let other = Host::start(&authority, countdown);
    let target = other.url("/0.png");
    let host = Host::start(&authority, move |_| ready(redirect(&target)));
    let images = Images::with_rules(rules_for(&authority, host.port), None);
    let failure = images.fetch(&host.url("/a.png")).await;
    assert_eq!((failure, other.connections()), (Err(Failure::Redirect), 0));
}

#[tokio::test]
async fn a_redirect_with_a_user_name_is_refused() {
    let (failure, host) =
        redirected_to(|port| format!("https://aria@localhost:{port}/target.png")).await;
    assert_eq!(
        (failure, host.requests_for("/target.png")),
        (Failure::Redirect, 0)
    );
}

#[tokio::test]
async fn the_headers_tell_little() {
    let (host, images) = host(|path| async move {
        if path == "/1.png" {
            return redirect("/0.png");
        }
        ([(SET_COOKIE, "id=1")], png(3, 2)).into_response()
    });
    images.fetch(&host.url("/a.png")).await.unwrap();
    images.fetch(&host.url("/1.png")).await.unwrap();
    let requests = host.requests.borrow();
    let names: Vec<Vec<(&str, &str)>> = requests
        .iter()
        .map(|(_, headers)| {
            headers
                .iter()
                .filter(|(name, _)| *name != "host")
                .map(|(name, value)| (name.as_str(), value.to_str().unwrap()))
                .collect()
        })
        .collect();
    let expected = vec![("accept", "*/*"), ("user-agent", "mu")];
    assert_eq!(names, vec![expected; 3]);
}

// The limits of the time and the body.

/// A body that announces `length` bytes, or none, and that gives the chunks of `stream`.
fn body(
    length: Option<usize>,
    stream: impl Stream<Item = io::Result<Vec<u8>>> + Send + 'static,
) -> Response {
    let mut response = Response::new(Body::from_stream(stream));
    if let Some(length) = length {
        response.headers_mut().insert(CONTENT_LENGTH, length.into());
    }
    response
}

/// `bytes` with zeros after them, up to `length` bytes. A decoder stops at the end of the
/// picture.
fn padded(mut bytes: Vec<u8>, length: usize) -> Vec<u8> {
    bytes.resize(length, 0);
    bytes
}

/// Keeps the paused clock of tokio where it is until this drops, so that only
/// [`tokio::time::advance`] moves it. With no such hold, the clock jumps to the next timer while
/// the test waits for a socket.
struct HeldClock(
    #[expect(dead_code, reason = "the drop ends the thread")] std::sync::mpsc::Sender<()>,
);

impl HeldClock {
    fn hold() -> Self {
        let (sender, receiver) = std::sync::mpsc::channel::<()>();
        // tokio does not move a paused clock by itself while a blocking task runs.
        drop(tokio::task::spawn_blocking(move || receiver.recv()));
        tokio::time::pause();
        Self(sender)
    }
}

#[tokio::test]
async fn a_length_over_the_limit() {
    let (host, images) = host(|_| ready(body(Some(9 * 1024 * 1024), futures::stream::pending())));
    assert_eq!(
        images.fetch(&host.url("/a.png")).await,
        Err(Failure::TooLarge)
    );
}

#[tokio::test]
async fn a_body_with_no_end() {
    let open = Arc::new(());
    let held = Arc::clone(&open);
    let (host, images) = host(move |_| {
        let held = Arc::clone(&held);
        ready(body(
            None,
            futures::stream::repeat_with(move || {
                std::hint::black_box(&held);
                Ok(vec![0; 64 * 1024])
            }),
        ))
    });
    let failure = images.fetch(&host.url("/a.png")).await;
    // The host drops the body when the connection closes. The test and the host hold the rest.
    while Arc::strong_count(&open) > 2 {
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    assert_eq!(failure, Err(Failure::TooLarge));
}

#[tokio::test]
async fn a_body_at_the_limit() {
    let (host, images) = host(|path| {
        let more = usize::from(path == "/over.png");
        ready(padded(png(3, 2), 8 * 1024 * 1024 + more).into_response())
    });
    let widths = [
        images.fetch(&host.url("/at.png")).await,
        images.fetch(&host.url("/over.png")).await,
    ]
    .map(|picture| picture.map(|picture| picture.width));
    assert_eq!(widths, [Ok(3), Err(Failure::TooLarge)]);
}

#[tokio::test]
async fn a_slow_host() {
    let (host, images) = host(|_| {
        let bytes = futures::stream::unfold((), |()| async {
            tokio::time::sleep(Duration::from_secs(1)).await;
            Some((Ok(vec![0]), ()))
        });
        ready(body(None, bytes))
    });
    let url = host.url("/a.png");
    let start = Instant::now();
    let (failure, ()) = tokio::join!(images.fetch(&url), async {
        host.got(1).await;
        tokio::time::pause();
    });
    assert_eq!(
        (failure, start.elapsed().as_secs()),
        (Err(Failure::TooSlow), 20)
    );
}

#[tokio::test]
async fn slow_redirects_share_one_limit() {
    let (host, images) = host(|path| async move {
        tokio::time::sleep(Duration::from_secs(6)).await;
        countdown(path).await
    });
    let url = host.url("/3.png");
    let _held = HeldClock::hold();
    let start = Instant::now();
    let (failure, ()) = tokio::join!(images.fetch(&url), async {
        for (count, seconds) in [(1, 6), (2, 6), (3, 6), (4, 2)] {
            host.got(count).await;
            // A timer ends at the next whole millisecond.
            tokio::time::advance(Duration::from_millis(seconds * 1000 + 1)).await;
        }
    });
    assert_eq!(
        (failure, start.elapsed().as_secs()),
        (Err(Failure::TooSlow), 20)
    );
}

// The decode.

/// The picture that a host with the file `bytes` gives.
async fn fetched(bytes: Vec<u8>) -> Result<Picture, Failure> {
    let (host, images) = host(move |_| ready(bytes.clone().into_response()));
    images.fetch(&host.url("/a.png")).await
}

fn pixels(picture: &Picture) -> DynamicImage {
    image::load_from_memory_with_format(&picture.png, ImageFormat::Png).unwrap()
}

/// The Exif data of a photo with the orientation `turn`, and `text` after its only entry.
fn exif(turn: u8, text: &str) -> Vec<u8> {
    let mut bytes = b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0".to_vec();
    bytes.extend([turn, 0, 0, 0, 0, 0, 0, 0]);
    bytes.extend(text.as_bytes());
    bytes
}

/// A JPEG whose left half is red and whose right half is blue, with the Exif data `exif`.
fn photo(width: u32, height: u32, exif: Vec<u8>) -> Vec<u8> {
    let picture = RgbImage::from_fn(width, height, |x, _| {
        if x < width / 2 {
            Rgb([255, 0, 0])
        } else {
            Rgb([0, 0, 255])
        }
    });
    let mut bytes = Vec::new();
    let mut encoder = JpegEncoder::new(&mut bytes);
    encoder.set_exif_metadata(exif).unwrap();
    encoder.encode_image(&picture).unwrap();
    bytes
}

const RED: Rgba<u8> = Rgba([255, 0, 0, 255]);
const BLUE: Rgba<u8> = Rgba([0, 0, 255, 255]);

/// A GIF with one frame for each color of `frames`.
fn gif(width: u32, height: u32, frames: &[Rgba<u8>]) -> Vec<u8> {
    let mut bytes = Vec::new();
    GifEncoder::new_with_speed(&mut bytes, 30)
        .encode_frames(
            frames
                .iter()
                .map(|color| Frame::new(RgbaImage::from_pixel(width, height, *color))),
        )
        .unwrap();
    bytes
}

/// A chunk of a WebP file.
fn chunk(name: [u8; 4], data: &[u8]) -> Vec<u8> {
    let length = u32::try_from(data.len()).unwrap().to_le_bytes();
    [&name[..], &length, data, &vec![0; data.len() % 2]].concat()
}

/// A WebP animation of 4 by 4 pixels with one frame for each color of `frames`. The crate writes
/// no animation, so this puts the pictures that it writes into the chunks of one.
fn webp(frames: &[Rgba<u8>]) -> Vec<u8> {
    // The flag of an animation, and the width and the height, each less 1 in 3 bytes.
    let mut chunks = chunk(*b"VP8X", &[2, 0, 0, 0, 3, 0, 0, 3, 0, 0]);
    chunks.extend(chunk(*b"ANIM", &[0; 6]));
    for color in frames {
        let still = file(
            &DynamicImage::from(RgbaImage::from_pixel(4, 4, *color)),
            ImageFormat::WebP,
        );
        // The place, the size, the time of 100 ms and the flags, then the chunk of the still.
        let mut frame = vec![0, 0, 0, 0, 0, 0, 3, 0, 0, 3, 0, 0, 100, 0, 0, 0];
        frame.extend(&still[12..]);
        chunks.extend(chunk(*b"ANMF", &frame));
    }
    chunk(*b"RIFF", &[b"WEBP", &chunks[..]].concat())
}

#[tokio::test]
async fn a_false_header_does_not_matter() {
    let (host, images) =
        host(|_| ready(([(CONTENT_TYPE, "text/html")], png(3, 2)).into_response()));
    let picture = images.fetch(&host.url("/a.jpg")).await.unwrap();
    assert_eq!((picture.width, picture.height), (3, 2));
}

#[tokio::test]
async fn a_page_is_no_picture() {
    let (host, images) = host(|_| {
        ready(([(CONTENT_TYPE, "image/png")], "<!doctype html><p>hi</p>").into_response())
    });
    assert_eq!(
        images.fetch(&host.url("/a.png")).await,
        Err(Failure::NotAPicture)
    );
}

#[tokio::test]
async fn a_status_that_is_no_success() {
    let (host, images) = host(|_| ready((StatusCode::NOT_FOUND, png(3, 2)).into_response()));
    assert_eq!(
        images.fetch(&host.url("/a.png")).await,
        Err(Failure::Status(404))
    );
}

#[tokio::test]
async fn a_cut_file_fails_alone() {
    let (host, images) = host(|path| {
        let mut bytes = png(300, 200);
        if path == "/cut.png" {
            bytes.truncate(bytes.len() / 2);
        }
        ready(bytes.into_response())
    });
    let cut = images.fetch(&host.url("/cut.png")).await;
    let whole = images.fetch(&host.url("/whole.png")).await;
    assert_eq!(
        (cut, whole.map(|picture| picture.width)),
        (Err(Failure::NotAPicture), Ok(300))
    );
}

/// A PNG of 30000 by 30000 pixels with no data. A decode of it gives `NotAPicture`.
const HUGE: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0u0\0\0u0\x08\x02\0\0\0\xe9Eo\xed\
    \0\0\0\x08IDATx\x9c\x03\0\0\0\0\x01H\x06\x89\xd2\0\0\0\0IEND\xaeB`\x82";

#[tokio::test]
async fn a_huge_picture_is_not_decoded() {
    assert_eq!(fetched(HUGE.to_vec()).await, Err(Failure::TooManyPixels));
}

/// A WebP file of `chunks` with a canvas of 1 by 1 pixel and the `flags` of its header.
fn extended(flags: u8, chunks: &[Vec<u8>]) -> Vec<u8> {
    let header = chunk(*b"VP8X", &[flags, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    chunk(*b"RIFF", &[b"WEBP", &header[..], &chunks.concat()].concat())
}

/// A lossless chunk with one pixel.
fn one_pixel() -> Vec<u8> {
    file(&DynamicImage::from(RgbImage::new(1, 1)), ImageFormat::WebP)[12..].to_vec()
}

#[test]
fn a_webp_chunk_past_the_end_is_refused() {
    let size = |picture: Result<Picture, Failure>| picture.map(|it| (it.width, it.height));
    assert_eq!(size(decode(&extended(0, &[one_pixel()]))), Ok((1, 1)));
    for name in [*b"EXIF", *b"XMP "] {
        let huge = [&name[..], &[0xff; 4]].concat();
        assert_eq!(
            size(decode(&extended(0, &[one_pixel(), huge]))),
            Err(Failure::NotAPicture),
            "{name:?}"
        );
    }
}

#[test]
fn a_huge_frame_in_a_small_webp_is_not_decoded() {
    // The start of a key frame of 16383 by 16383 pixels.
    let start = [0x10, 0, 0, 0x9d, 0x01, 0x2a, 0xff, 0x3f, 0xff, 0x3f];
    let frame = chunk(*b"VP8 ", &start);
    let moving = |chunks: &[&[u8]]| {
        let data = [&[0; 16], &chunks.concat()[..]].concat();
        extended(2, &[chunk(*b"ANIM", &[0; 6]), chunk(*b"ANMF", &data)])
    };
    // The decoder takes the chunk after the one of the transparency as a frame.
    let hidden = chunk(*b"JUNK", &start);
    let files = [
        extended(0, std::slice::from_ref(&frame)),
        moving(&[&frame]),
        moving(&[&chunk(*b"ALPH", &[0, 0]), &hidden]),
    ];
    for (n, bytes) in files.iter().enumerate() {
        assert_eq!(decode(bytes), Err(Failure::TooManyPixels), "{n}");
    }
}

#[tokio::test]
async fn a_large_picture_gets_smaller() {
    let picture = fetched(png(4000, 2000)).await.unwrap();
    let shown = pixels(&picture);
    assert_eq!(
        (picture.width, picture.height, shown.width(), shown.height()),
        (960, 480, 960, 480)
    );
}

#[tokio::test]
async fn the_orientation_turns_the_picture() {
    let picture = fetched(photo(400, 200, exif(6, ""))).await.unwrap();
    let shown = pixels(&picture).into_rgb8();
    // A turn to the right puts the left half at the top.
    let is_red = |y| shown.get_pixel(100, y)[0] > 200;
    assert_eq!(
        (picture.width, picture.height, is_red(10), is_red(390)),
        (200, 400, true, false)
    );
}

#[tokio::test]
async fn an_animation_gives_its_first_frame() {
    for bytes in [gif(4, 4, &[RED, BLUE]), webp(&[RED, BLUE])] {
        let picture = fetched(bytes).await.unwrap();
        assert_eq!(*pixels(&picture).into_rgba8().get_pixel(1, 1), RED);
    }
}

/// Waits until a fetch waits for the one decode, whose place the test holds.
async fn waits_for_the_decode(images: &Images) {
    // The images, the place that the test holds, and the one that waits.
    while Arc::strong_count(&images.decodes) < 3 {
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
}

#[tokio::test]
async fn one_decode_at_a_time() {
    for goes_away in [false, true] {
        let images = Arc::new(Images::new(None));
        let (end, wait) = std::sync::mpsc::channel::<()>();
        let (started, start) = oneshot::channel();
        let first = {
            let images = Arc::clone(&images);
            tokio::spawn(async move {
                let work = move || {
                    started.send(()).unwrap();
                    wait.recv().unwrap();
                    Err(Failure::NotAPicture)
                };
                images.decode_alone(work).await
            })
        };
        start.await.unwrap();
        if goes_away {
            first.abort();
            assert!(first.await.unwrap_err().is_cancelled());
        }
        // The next poll would take a place that the first caller gave back.
        assert_eq!(images.decodes.available_permits(), 0, "{goes_away}");
        let has_run = Arc::new(AtomicUsize::new(0));
        let runs = Arc::clone(&has_run);
        let mut second = Box::pin(images.decode_alone(move || {
            runs.fetch_add(1, Ordering::SeqCst);
            Err(Failure::TooManyPixels)
        }));
        assert!(futures::poll!(&mut second).is_pending());
        assert_eq!(has_run.load(Ordering::SeqCst), 0, "{goes_away}");
        end.send(()).unwrap();
        assert_eq!(second.await, Err(Failure::TooManyPixels), "{goes_away}");
    }
}

#[tokio::test]
async fn a_fetch_that_waits_for_the_decode_ends_in_time() {
    let (host, images) = host(|_| ready(png(3, 2).into_response()));
    let _decode = Arc::clone(&images.decodes).acquire_owned().await.unwrap();
    let url = host.url("/a.png");
    let start = Instant::now();
    let (failure, ()) = tokio::join!(images.fetch(&url), async {
        waits_for_the_decode(&images).await;
        tokio::time::pause();
    });
    assert_eq!(
        (failure, start.elapsed().as_secs()),
        (Err(Failure::TooSlow), 20)
    );
}

#[test]
fn a_picture_at_the_decode_limit() {
    let clear = |height| {
        file(
            &DynamicImage::from(RgbaImage::new(8192, height)),
            ImageFormat::Png,
        )
    };
    let sizes = [clear(4096), gif(8192, 4096, &[RED]), clear(4097)]
        .map(|bytes| decode(&bytes).map(|picture| (picture.width, picture.height)));
    assert_eq!(
        sizes,
        [Ok((960, 480)), Ok((960, 480)), Err(Failure::TooManyPixels)]
    );
}

#[tokio::test]
async fn metadata_does_not_reach_the_client() {
    let marker = "marker-4b7e";
    let mut bytes = photo(40, 20, exif(1, marker));
    bytes.extend(marker.as_bytes());
    let count = |bytes: &[u8]| {
        bytes
            .windows(marker.len())
            .filter(|window| *window == marker.as_bytes())
            .count()
    };
    let before = count(&bytes);
    let picture = fetched(bytes).await.unwrap();
    assert_eq!((before, count(&picture.png)), (2, 0));
}

// The memory, the limit of a world and the places.

const MINUTE: i64 = 60 * 1000;
const DAY: i64 = 24 * 60 * MINUTE;

fn aria() -> WorldId {
    "alpha/aria".parse().unwrap()
}

/// Uses up the fetches that `world` can start at once.
fn reach_limit(images: &Images, world: &WorldId) {
    for _ in 0..30 {
        images.limiter.check_key(world).unwrap();
    }
}

/// Answers each path with a small picture.
fn small(_: String) -> Ready<Response> {
    ready(png(3, 2).into_response())
}

/// Polls `call` one time, so that its timers run, and makes sure that it waits.
async fn starts_to_wait<T>(call: &mut (impl Future<Output = T> + Unpin)) {
    assert!(futures::poll!(call).is_pending());
}

#[tokio::test]
async fn two_calls_make_one_request() {
    let (host, images) = host(small);
    let (world, url) = (aria(), host.url("/a.png"));
    let (first, second) = tokio::join!(images.get(&world, &url), images.get(&world, &url));
    assert_eq!(
        (first.is_ok(), first == second, host.requests_for("/a.png")),
        (true, true, 1)
    );
}

#[tokio::test]
async fn a_failure_stays_ten_minutes() {
    let (host, images) = host(|_| ready(StatusCode::NOT_FOUND.into_response()));
    let url = host.url("/a.png");
    let mut requests = Vec::new();
    for minutes in [0, 9, 11] {
        let failure = images.get_at(&aria(), &url, minutes * MINUTE).await;
        assert_eq!(failure, Err(Failure::Status(404)));
        requests.push(host.requests_for("/a.png"));
    }
    assert_eq!(requests, [1, 1, 2]);
}

/// A PNG of 960 by 960 pixels of random colors with transparency, which no encoder makes small.
fn noise(seed: u64) -> Vec<u8> {
    let mut state = seed + 1;
    let picture = RgbaImage::from_fn(960, 960, |_, _| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let [.., r, g, b, a] = state.to_be_bytes();
        Rgba([r, g, b, a])
    });
    file(&DynamicImage::from(picture), ImageFormat::Png)
}

#[tokio::test]
async fn the_memory_has_a_limit() {
    let cache = Cached::new(|path| {
        let seed = path.trim_matches(|c: char| !c.is_ascii_digit()).parse();
        ready(noise(seed.unwrap()).into_response())
    });
    let images = cache.images(FileLimits::RELEASED);
    let url = |n: i64| cache.host.url(&format!("/{n}.png"));
    for n in 0..10 {
        images.get_at(&aria(), &url(n), n).await.unwrap();
        // So the picture that nobody used for the longest time is the one of `/1.png`.
        images.get_at(&aria(), &url(0), n).await.unwrap();
    }
    let holds = |n| images.memory.contains_key(&url(n));
    assert_eq!((holds(9), holds(0), holds(1)), (true, true, false));
    assert!(images.memory.weighted_size() <= 32 * 1024 * 1024);
    assert_eq!(cache.count("pictures"), 10);
}

#[tokio::test]
async fn thirty_fetches_at_once() {
    let (host, images) = host(small);
    let _held = HeldClock::hold();
    let (world, urls) = (
        aria(),
        (0..31)
            .map(|n| host.url(&format!("/{n}.png")))
            .collect::<Vec<_>>(),
    );
    let calls = urls.iter().map(|url| images.get(&world, url));
    let answers = futures::future::join_all(calls).await;
    let refused: Vec<_> = answers
        .into_iter()
        .filter_map(Result::err)
        .map(|failure| (failure, failure.can_retry()))
        .collect();
    assert_eq!(
        (refused, host.requests.borrow().len()),
        (vec![(Failure::Limited, true)], 30)
    );
}

#[tokio::test]
async fn one_more_fetch_each_two_seconds() {
    let (host, images) = host(small);
    let _held = HeldClock::hold();
    reach_limit(&images, &aria());
    tokio::time::advance(Duration::from_secs(3)).await;
    let first = images.get(&aria(), &host.url("/a.png")).await;
    let second = images.get(&aria(), &host.url("/b.png")).await;
    assert_eq!(
        (first.is_ok(), second, host.requests_for("/b.png")),
        (true, Err(Failure::Limited), 0)
    );
}

#[tokio::test]
async fn the_limit_ends_after_a_minute() {
    let (host, images) = host(small);
    let _held = HeldClock::hold();
    reach_limit(&images, &aria());
    let url = host.url("/a.png");
    let refused = images.get_at(&aria(), &url, 0).await;
    tokio::time::advance(Duration::from_secs(60)).await;
    let later = images.get_at(&aria(), &url, MINUTE).await;
    assert_eq!((refused, later.is_ok()), (Err(Failure::Limited), true));
}

#[tokio::test]
async fn another_world_has_its_own_limit() {
    let (host, images) = host(small);
    let _held = HeldClock::hold();
    reach_limit(&images, &aria());
    let bryn = "beta/bryn".parse().unwrap();
    assert!(images.get(&bryn, &host.url("/a.png")).await.is_ok());
}

#[tokio::test]
async fn a_kept_picture_needs_no_fetch() {
    let (host, images) = host(small);
    let _held = HeldClock::hold();
    let url = host.url("/a.png");
    let bryn = "beta/bryn".parse().unwrap();
    let first = images.get(&bryn, &url).await.unwrap();
    reach_limit(&images, &aria());
    assert_eq!(images.get(&aria(), &url).await, Ok(first));
}

/// Starts 4 fetches, of `/1.png` to `/4.png`, and waits until `host` got them.
async fn take_places(images: &Arc<Images>, host: &Host) {
    for n in 1..=4 {
        let (images, url) = (Arc::clone(images), host.url(&format!("/{n}.png")));
        tokio::spawn(async move { images.get(&aria(), &url).await });
    }
    host.got(4).await;
}

#[tokio::test]
async fn a_fifth_fetch_waits() {
    let (host, images) = host(|path| async move {
        match path.as_str() {
            "/1.png" => tokio::time::sleep(Duration::from_secs(1)).await,
            "/5.png" => {}
            _ => std::future::pending().await,
        }
        small(path).await
    });
    let images = Arc::new(images);
    let _held = HeldClock::hold();
    take_places(&images, &host).await;
    let (world, url) = (aria(), host.url("/5.png"));
    let mut fifth = Box::pin(images.get(&world, &url));
    starts_to_wait(&mut fifth).await;
    let early = host.requests_for("/5.png");
    tokio::time::advance(Duration::from_millis(1001)).await;
    assert_eq!((early, fifth.await.is_ok()), (0, true));
}

#[tokio::test]
async fn a_fifth_fetch_waits_too_long() {
    let (host, images) = host(|_| std::future::pending::<Response>());
    let images = Arc::new(images);
    let _held = HeldClock::hold();
    take_places(&images, &host).await;
    let (world, url) = (aria(), host.url("/5.png"));
    let mut fifth = Box::pin(images.get(&world, &url));
    starts_to_wait(&mut fifth).await;
    tokio::time::advance(Duration::from_millis(4999)).await;
    starts_to_wait(&mut fifth).await;
    tokio::time::advance(Duration::from_millis(2)).await;
    let failure = fifth.await.unwrap_err();
    assert_eq!(
        (failure, failure.can_retry(), host.connections()),
        (Failure::Busy, true, 4)
    );
}

// The file.

/// A [`Host`], and the directory of a file of pictures that outlives each [`Images`].
struct Cached {
    host: Host,
    rules: Rules,
    dir: TempDir,
}

impl Cached {
    fn new<F>(answer: impl Fn(String) -> F + Send + Sync + 'static) -> Self
    where
        F: Future<Output = Response> + Send + 'static,
    {
        let (host, images) = host(answer);
        Self {
            host,
            rules: images.rules,
            dir: tempfile::tempdir().unwrap(),
        }
    }

    /// A host with another picture at each of `/1.png` to `/9.png`.
    fn with_pictures() -> Self {
        Self::new(|path| ready(numbered(path.as_bytes()[1] - b'0').into_response()))
    }

    fn path(&self) -> PathBuf {
        self.dir.path().join("mu").join("images.db")
    }

    /// The pictures of a server that starts now.
    fn images(&self, limits: FileLimits) -> Images {
        Images::with_rules(
            self.rules.clone(),
            Some(Store::with_limits(self.path(), limits)),
        )
    }

    fn conn(&self) -> Connection {
        Connection::open(self.path()).unwrap()
    }

    /// The count of the rows of `table`.
    fn count(&self, table: &str) -> i64 {
        self.conn()
            .query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .unwrap()
    }

    /// The paths of the URLs in the file, in their order.
    fn paths(&self) -> Vec<String> {
        let conn = self.conn();
        let mut urls = conn.prepare("SELECT url FROM urls ORDER BY url").unwrap();
        urls.query_map([], |row| row.get::<_, String>(0))
            .unwrap()
            .map(|url| Url::parse(&url.unwrap()).unwrap().path().to_owned())
            .collect()
    }

    /// Asks a server that starts now for `/1.png`, and then one that starts after it. Gives
    /// whether both gave the picture, and the count of the requests.
    async fn after_a_fault(&self) -> (bool, usize) {
        let expected = Ok(Arc::new(decode(&numbered(1)).unwrap()));
        let before = self.host.requests_for("/1.png");
        let mut are_good = true;
        for _ in 0..2 {
            let images = self.images(FileLimits::RELEASED);
            are_good &= images.get(&aria(), &self.host.url("/1.png")).await == expected;
        }
        (are_good, self.host.requests_for("/1.png") - before)
    }
}

/// A picture that differs for each `n`.
fn numbered(n: u8) -> Vec<u8> {
    png(u32::from(n), 1)
}

#[tokio::test]
async fn a_picture_outlives_a_restart() {
    let cache = Cached::with_pictures();
    assert_eq!(cache.after_a_fault().await, (true, 1));
}

#[tokio::test]
async fn a_kept_picture_comes_while_another_server_writes() {
    let cache = Cached::with_pictures();
    let url = cache.host.url("/1.png");
    let first = cache.images(FileLimits::RELEASED).get(&aria(), &url).await;
    let other = cache.conn();
    other.execute_batch("BEGIN IMMEDIATE").unwrap();
    let second = cache.images(FileLimits::RELEASED).get(&aria(), &url).await;
    assert_eq!(
        (second.unwrap(), cache.host.requests_for("/1.png")),
        (first.unwrap(), 1)
    );
}

#[tokio::test]
async fn the_file_gives_what_the_memory_lost() {
    let cache = Cached::with_pictures();
    let images = cache.images(FileLimits::RELEASED);
    let url = cache.host.url("/1.png");
    let first = images.get(&aria(), &url).await.unwrap();
    images.memory.invalidate(&url).await;
    let second = images.get(&aria(), &url).await.unwrap();
    assert_eq!((second, cache.host.requests_for("/1.png")), (first, 1));
}

#[tokio::test]
async fn a_picture_stays_thirty_days() {
    let cache = Cached::with_pictures();
    let images = cache.images(FileLimits::RELEASED);
    let url = cache.host.url("/1.png");
    let mut requests = Vec::new();
    for now in [0, 30 * DAY - MINUTE, 30 * DAY + MINUTE] {
        images.get_at(&aria(), &url, now).await.unwrap();
        requests.push(cache.host.requests_for("/1.png"));
    }
    assert_eq!(requests, [1, 1, 2], "with no restart");

    let url = cache.host.url("/2.png");
    images.get_at(&aria(), &url, 31 * DAY).await.unwrap();
    let images = cache.images(FileLimits::RELEASED);
    images.get_at(&aria(), &url, 60 * DAY).await.unwrap();
    let early = cache.host.requests_for("/2.png");
    images.get_at(&aria(), &url, 62 * DAY).await.unwrap();
    let late = cache.host.requests_for("/2.png");
    assert_eq!((early, late), (1, 2), "with a restart");

    let other = cache.host.url("/3.png");
    images.get_at(&aria(), &other, 93 * DAY).await.unwrap();
    assert_eq!(
        (cache.paths(), cache.count("pictures")),
        (vec!["/3.png".to_owned()], 1),
        "with no call"
    );
}

#[tokio::test]
async fn the_longest_unused_picture_goes() {
    let cache = Cached::with_pictures();
    let bytes: usize = (1..=3)
        .map(|n| decode(&numbered(n)).unwrap().png.len())
        .sum();
    // One byte too few for all three.
    let images = cache.images(FileLimits {
        bytes: i64::try_from(bytes).unwrap() - 1,
        urls: 100,
    });
    for (now, path) in [(1, "/1.png"), (2, "/2.png"), (3, "/1.png"), (4, "/3.png")] {
        let url = cache.host.url(path);
        images.get_at(&aria(), &url, now).await.unwrap();
    }
    assert_eq!(
        (cache.host.requests_for("/1.png"), cache.paths()),
        (1, vec!["/1.png".to_owned(), "/3.png".to_owned()])
    );
}

#[tokio::test]
async fn one_picture_at_many_urls() {
    let cache = Cached::new(small);
    let images = cache.images(FileLimits {
        bytes: 1024,
        urls: 3,
    });
    for (now, path) in (1..).zip(["/1.png", "/2.png", "/3.png", "/1.png", "/4.png"]) {
        let url = cache.host.url(path);
        images.get_at(&aria(), &url, now).await.unwrap();
    }
    assert_eq!(
        (cache.paths(), cache.count("pictures")),
        (
            ["/1.png", "/3.png", "/4.png"].map(str::to_owned).to_vec(),
            1
        )
    );
}

#[tokio::test]
async fn the_file_has_private_permissions() {
    let cache = Cached::with_pictures();
    let images = cache.images(FileLimits::RELEASED);
    images
        .get(&aria(), &cache.host.url("/1.png"))
        .await
        .unwrap();
    // With the files that SQLite keeps beside it while the server runs.
    let modes: Vec<u32> = fs::read_dir(cache.path().parent().unwrap())
        .unwrap()
        .map(|entry| entry.unwrap().metadata().unwrap().permissions().mode() & 0o777)
        .collect();
    assert_eq!((modes.is_empty(), modes), (false, vec![0o600; 3]));
}

#[tokio::test]
async fn a_damaged_file_is_replaced() {
    let cache = Cached::with_pictures();
    fs::create_dir(cache.path().parent().unwrap()).unwrap();
    fs::write(cache.path(), "no database ".repeat(1000)).unwrap();
    assert_eq!(cache.after_a_fault().await, (true, 1), "no database");

    let mut bytes = fs::read(cache.path()).unwrap();
    bytes[4096..].fill(0xff);
    fs::write(cache.path(), bytes).unwrap();
    assert_eq!(cache.after_a_fault().await, (true, 1), "damaged pages");
}

#[test]
fn a_replaced_file_gives_one_warning() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("images.db");
    fs::write(&path, "no database ".repeat(1000)).unwrap();
    let logs = Logs::default();
    let _here = tracing::dispatcher::set_default(&logs.dispatch());
    let store = Store::new(path.clone());
    for now in 1..=2 {
        store.add(
            "https://example.com/a.png",
            &Picture::new(vec![1], 1, 1),
            now,
        );
    }
    let log = logs.text();
    assert_eq!(
        (
            log.matches("WARN").count(),
            log.contains(&path.display().to_string()),
            log.contains("file is not a database"),
            log.contains("https://"),
        ),
        (1, true, true, false),
        "{log}"
    );
}

#[tokio::test]
async fn a_file_of_a_later_format_is_replaced() {
    let cache = Cached::with_pictures();
    cache.after_a_fault().await;
    cache.conn().pragma_update(None, "user_version", 2).unwrap();
    let after = cache.after_a_fault().await;
    let format: i64 = cache
        .conn()
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!((after, format), ((true, 1), 1));
}

#[tokio::test]
async fn a_damaged_picture_is_fetched_again() {
    let cache = Cached::with_pictures();
    cache.after_a_fault().await;
    cache
        .conn()
        .execute("UPDATE pictures SET png = x'00'", [])
        .unwrap();
    assert_eq!(cache.after_a_fault().await, (true, 1));
}

/// The log lines of a test.
#[derive(Clone, Default)]
struct Logs(Arc<Mutex<Vec<u8>>>);

impl io::Write for Logs {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Logs {
    /// The log of a subscriber that writes a line at the end of each span, with its fields.
    fn dispatch(&self) -> tracing::Dispatch {
        let writer = self.clone();
        tracing::Dispatch::new(
            tracing_subscriber::fmt()
                .with_writer(move || writer.clone())
                .with_ansi(false)
                .without_time()
                .with_span_events(FmtSpan::CLOSE)
                .finish(),
        )
    }

    fn text(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }

    /// The lines with `part`.
    fn with(&self, part: &str) -> Vec<String> {
        let text = self.text();
        let lines = text.lines().filter(|line| line.contains(part));
        lines.map(|line| line.trim().to_owned()).collect()
    }

    /// The end of each span of a fetch, with its fields, and each event of the metric.
    fn fetches(&self) -> (Vec<String>, Vec<String>) {
        (self.with("image.fetch{"), self.with("mu.image.fetches"))
    }
}

#[test]
fn a_file_that_cannot_be_written_stops_no_picture() {
    if rustix::process::geteuid().is_root() {
        // Root can write into each directory.
        return;
    }
    let logs = Logs::default();
    let dispatch = logs.dispatch();
    let _here = tracing::dispatcher::set_default(&dispatch);
    // The work on the file runs in the blocking threads of the runtime.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .on_thread_start(move || {
            std::mem::forget(tracing::dispatcher::set_default(&dispatch));
        })
        .build()
        .unwrap();
    let (cache, are_good) = runtime.block_on(async {
        let cache = Cached::with_pictures();
        fs::set_permissions(cache.dir.path(), Permissions::from_mode(0o500)).unwrap();
        let images = cache.images(FileLimits::RELEASED);
        let mut are_good = Vec::new();
        for path in ["/1.png", "/2.png"] {
            are_good.push(images.get(&aria(), &cache.host.url(path)).await.is_ok());
        }
        (cache, are_good)
    });
    let log = logs.text();
    let file = cache.path().display().to_string();
    assert_eq!(
        (
            are_good,
            log.matches("WARN").count(),
            log.matches(&file).count(),
            log.contains("https://"),
        ),
        (vec![true, true], 1, 1, false),
        "{log}"
    );
}

/// A step on a store: whether it adds a picture or only uses a URL, the URL and the picture.
fn step() -> impl Strategy<Value = (bool, u8, u8)> {
    (any::<bool>(), 0..8_u8, 1..8_u8)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn the_file_stays_in_its_limits(
        bytes in 1..40_i64,
        urls in 1..6_i64,
        steps in prop::collection::vec(step(), 1..24),
    ) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("images.db");
        let store = Store::with_limits(path.clone(), FileLimits { bytes, urls });
        for (now, (adds, url, size)) in (1..).zip(steps) {
            let url = format!("https://example.com/{url}.png");
            if adds {
                let png = vec![size; usize::from(size) * 3];
                store.add(&url, &Picture::new(png, 1, 1), now);
            } else {
                store.get(&url, now);
            }
            if !path.exists() {
                continue;
            }
            let held: (i64, i64, i64, i64) = Connection::open(&path)
                .unwrap()
                .query_row(
                    "SELECT (SELECT coalesce(sum(length(png)), 0) FROM pictures),
                         (SELECT count(*) FROM urls),
                         (SELECT count(*) FROM pictures
                          WHERE content_id NOT IN (SELECT content_id FROM urls)),
                         (SELECT count(*) FROM urls
                          WHERE content_id NOT IN (SELECT content_id FROM pictures))",
                    [],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
                )
                .unwrap();
            prop_assert!(held.0 <= bytes && held.1 <= urls, "{held:?}");
            prop_assert_eq!((held.2, held.3), (0, 0));
        }
    }
}

// The telemetry.

#[tokio::test]
async fn a_fetch_has_a_span_and_a_count() {
    let logs = Logs::default();
    let _guard = tracing::dispatcher::set_default(&logs.dispatch());
    let (host, images) = host(small);
    images.get(&aria(), &host.url("/a.png")).await.unwrap();
    let (spans, counts) = logs.fetches();
    assert_eq!((spans.len(), counts.len()), (1, 1), "{}", logs.text());
    assert!(
        spans[0].contains("image.fetch{mu.world=alpha/aria mu.image.result=\"ok\"}"),
        "{spans:?}"
    );
    assert!(
        counts[0].contains("mu::metrics: mu.world=alpha/aria mu.image.result=\"ok\"")
            && counts[0].contains("monotonic_counter.mu.image.fetches=1"),
        "{counts:?}"
    );
}

#[tokio::test]
async fn a_refused_address_marks_the_span() {
    let logs = Logs::default();
    let _guard = tracing::dispatcher::set_default(&logs.dispatch());
    let failure = Images::new(None)
        .get(&aria(), "https://10.77.88.99/a.png")
        .await;
    let (spans, _) = logs.fetches();
    assert_eq!((failure, spans.len()), (Err(Failure::Address), 1));
    assert!(
        spans[0].contains("mu.image.result=\"blocked\" otel.status_code=\"ERROR\""),
        "{spans:?}"
    );
}

#[tokio::test]
async fn a_kept_picture_has_no_span() {
    let logs = Logs::default();
    let _guard = tracing::dispatcher::set_default(&logs.dispatch());
    let (host, images) = host(small);
    let url = host.url("/a.png");
    images.get(&aria(), &url).await.unwrap();
    images.get(&aria(), &url).await.unwrap();
    let (spans, counts) = logs.fetches();
    assert_eq!((spans.len(), counts.len()), (1, 1));
}

#[tokio::test]
async fn a_failed_fetch_names_no_url() {
    let logs = Logs::default();
    let _guard = tracing::dispatcher::set_default(&logs.dispatch());
    let (host, images) = host(|_| {
        let chunks = [Ok(vec![0; 10]), Err(io::Error::other("the host goes away"))];
        ready(body(Some(1000), futures::stream::iter(chunks)))
    });
    let failure = images.get(&aria(), &host.url("/marker-9c1d.png")).await;
    let (spans, _) = logs.fetches();
    let failure = failure.unwrap_err();
    assert_eq!((failure, spans.len()), (Failure::Connection, 1));
    assert!(spans[0].contains("mu.image.result=\"failed\""), "{spans:?}");
    let texts = [logs.text(), failure.to_string(), format!("{failure:?}")].concat();
    assert!(
        !texts.contains("marker-9c1d") && !texts.contains("localhost"),
        "{texts}"
    );
}

/// A check of the certificates that refuses each one, and logs the name of the host.
#[derive(Debug)]
struct Loud;

impl ServerCertVerifier for Loud {
    fn verify_server_cert(
        &self,
        _: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        tracing::error!("no certificate for {server_name:?}");
        Err(rustls::CertificateError::NotValidForName.into())
    }

    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        unreachable!("the certificate is refused first")
    }

    fn verify_tls13_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        unreachable!("the certificate is refused first")
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        tls::provider()
            .signature_verification_algorithms
            .supported_schemes()
    }
}

#[tokio::test]
async fn a_refused_certificate_names_no_host() {
    let logs = Logs::default();
    let _guard = tracing::dispatcher::set_default(&logs.dispatch());
    let (host, mut images) = host(small);
    images.rules.roots = Some(Arc::new(Loud));
    let failure = images.get(&aria(), &host.url("/a.png")).await;
    let (spans, _) = logs.fetches();
    assert_eq!((failure, spans.len()), (Err(Failure::Certificate), 1));
    assert!(!logs.text().contains("localhost"), "{}", logs.text());
}
