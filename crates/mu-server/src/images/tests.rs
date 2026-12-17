//! The tests of the pictures.

use std::future::{Future, ready};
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
use rustls::client::WebPkiServerVerifier;
use tokio::net::TcpStream;
use tokio::sync::{oneshot, watch};
use tokio::task::JoinHandle;
use tokio::time::Instant;

use super::*;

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
            prop_assert!(rules::plain(&line).contains(url.as_str()), "{url}");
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

impl Host {
    async fn start<F>(
        authority: &Authority,
        answer: impl Fn(String) -> F + Send + Sync + 'static,
    ) -> Self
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
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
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
async fn host<F>(answer: impl Fn(String) -> F + Send + Sync + 'static) -> (Host, Images)
where
    F: Future<Output = Response> + Send + 'static,
{
    let authority = Authority::new();
    let host = Host::start(&authority, answer).await;
    let images = Images::with_rules(rules_for(&authority, host.port));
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
    })
    .await;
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
        "[::ffff:10.0.0.1]",
        "[::10.0.0.1]",
        "[64:ff9b::a00:1]",
        "[2002:a00:1::]",
        "[2001:0:a00:1::f5ff:fffe]",
    ];
    for host in refused {
        assert_eq!(check(host), Err(Failure::Address), "{host}");
    }
    for host in ["172.32.0.1", "198.17.255.255", "198.20.0.1"] {
        assert_eq!(check(host), Ok(()), "{host}");
    }
}

#[tokio::test]
async fn a_name_with_a_local_address_is_refused() {
    let images = Images::default();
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
    let (host, images) = host(countdown).await;
    let picture = images.fetch(&host.url("/3.png")).await.unwrap();
    assert_eq!((picture.width, picture.height), (3, 2));
}

#[tokio::test]
async fn four_redirects_fail() {
    let (host, images) = host(countdown).await;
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
    let other = Host::start(&authority, countdown).await;
    let target = other.url("/0.png");
    let host = Host::start(&authority, move |_| ready(redirect(&target))).await;
    let images = Images::with_rules(rules_for(&authority, host.port));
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
    })
    .await;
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
    let (host, images) =
        host(|_| ready(body(Some(9 * 1024 * 1024), futures::stream::pending()))).await;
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
                let _held = &held;
                Ok(vec![0; 64 * 1024])
            }),
        ))
    })
    .await;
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
    })
    .await;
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
    })
    .await;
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
    })
    .await;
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
    let (host, images) = host(move |_| ready(bytes.clone().into_response())).await;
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

/// A WebP animation of 4 by 4 pixels with one frame for each color of `frames`. The crate writes
/// no animation, so this puts the pictures that it writes into the chunks of one.
fn webp(frames: &[Rgba<u8>]) -> Vec<u8> {
    fn chunk(name: &[u8; 4], data: &[u8]) -> Vec<u8> {
        let length = u32::try_from(data.len()).unwrap().to_le_bytes();
        [&name[..], &length, data, &vec![0; data.len() % 2]].concat()
    }
    // The flag of an animation, and the width and the height, each less 1 in 3 bytes.
    let mut chunks = chunk(b"VP8X", &[2, 0, 0, 0, 3, 0, 0, 3, 0, 0]);
    chunks.extend(chunk(b"ANIM", &[0; 6]));
    for color in frames {
        let still = file(
            &DynamicImage::from(RgbaImage::from_pixel(4, 4, *color)),
            ImageFormat::WebP,
        );
        // The place, the size, the time of 100 ms and the flags, then the chunk of the still.
        let mut frame = vec![0, 0, 0, 0, 0, 0, 3, 0, 0, 3, 0, 0, 100, 0, 0, 0];
        frame.extend(&still[12..]);
        chunks.extend(chunk(b"ANMF", &frame));
    }
    chunk(b"RIFF", &[b"WEBP", &chunks[..]].concat())
}

#[tokio::test]
async fn a_false_header_does_not_matter() {
    let (host, images) =
        host(|_| ready(([(CONTENT_TYPE, "text/html")], png(3, 2)).into_response())).await;
    let picture = images.fetch(&host.url("/a.jpg")).await.unwrap();
    assert_eq!((picture.width, picture.height), (3, 2));
}

#[tokio::test]
async fn a_page_is_no_picture() {
    let (host, images) = host(|_| {
        ready(([(CONTENT_TYPE, "image/png")], "<!doctype html><p>hi</p>").into_response())
    })
    .await;
    assert_eq!(
        images.fetch(&host.url("/a.png")).await,
        Err(Failure::NotAPicture)
    );
}

#[tokio::test]
async fn a_status_that_is_no_success() {
    let (host, images) = host(|_| ready((StatusCode::NOT_FOUND, png(3, 2)).into_response())).await;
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
    })
    .await;
    let cut = images.fetch(&host.url("/cut.png")).await;
    let whole = images.fetch(&host.url("/whole.png")).await;
    assert_eq!(
        (cut, whole.map(|picture| picture.width)),
        (Err(Failure::NotAPicture), Ok(300))
    );
}

#[tokio::test]
async fn a_huge_picture_is_not_decoded() {
    // A PNG of 30000 by 30000 pixels with no data. A decode of it gives `NotAPicture`.
    let bytes = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0u0\0\0u0\x08\x02\0\0\0\xe9Eo\xed\
        \0\0\0\x08IDATx\x9c\x03\0\0\0\0\x01H\x06\x89\xd2\0\0\0\0IEND\xaeB`\x82";
    assert_eq!(fetched(bytes.to_vec()).await, Err(Failure::TooManyPixels));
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

/// Waits until a fetch or a call waits for the one decode, beside the `held` place of the test.
async fn waits_for_the_decode(images: &Images) {
    // The images, the place that the test holds, and the one that waits.
    while Arc::strong_count(&images.decodes) < 3 {
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
}

#[tokio::test]
async fn one_decode_at_a_time() {
    for goes_away in [false, true] {
        let images = Arc::new(Images::default());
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
        let has_run = Arc::new(AtomicUsize::new(0));
        let runs = Arc::clone(&has_run);
        let mut second = Box::pin(images.decode_alone(move || {
            runs.fetch_add(1, Ordering::SeqCst);
            Err(Failure::TooManyPixels)
        }));
        assert!(futures::poll!(&mut second).is_pending());
        assert_eq!(
            (
                images.decodes.available_permits(),
                has_run.load(Ordering::SeqCst)
            ),
            (0, 0),
            "{goes_away}"
        );
        end.send(()).unwrap();
        assert_eq!(second.await, Err(Failure::TooManyPixels), "{goes_away}");
    }
}

#[tokio::test]
async fn a_fetch_that_waits_for_the_decode_ends_in_time() {
    let (host, images) = host(|_| ready(png(3, 2).into_response())).await;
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
