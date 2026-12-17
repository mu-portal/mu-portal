//! The call `GetImage`, over a real Connect route.

use connectrpc::ErrorCode;
use connectrpc::client::{ClientConfig, Http2Connection, SharedHttp2Connection};
use mu_config::stream::Streams;
use mu_core::world::DirSnapshot;
use mu_core::{ImagesMode, Journal, MemoryJournal, NewEvent, Portal, ResolvedWorld, WorldSetup};
use mu_fake_server::{Script, ScriptedGame, Step};
use mu_proto as proto;
use proto::__buffa::oneof::get_image_response::Result as Answer;
use proto::__buffa::oneof::subscribe_response::Message;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpListener;

use super::*;
use crate::secrets::SecretRouter;
use crate::service::Shown;
use crate::{Control, Identity, Opened, PortalApi, Store as ConfigStore, WorldRecipe};

/// A served API on a journal of `alpha/aria`.
struct Api {
    client: proto::PortalServiceClient<SharedHttp2Connection>,
    journal: Arc<MemoryJournal>,
    _dir: TempDir,
    stop: watch::Sender<bool>,
    task: JoinHandle<()>,
}

impl Drop for Api {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// A line of the game with `text`.
fn line(text: &str) -> NewEvent {
    NewEvent {
        world: aria(),
        kind: EventKind::Line,
        source: Source::Game,
        text: text.to_owned(),
        depth: 0,
        streams: Streams::main(),
    }
}

impl Api {
    /// An API with `images` for a world whose pictures are on, and a journal that keeps the last
    /// `limit` events.
    fn new(images: Images, limit: usize) -> Self {
        Self::with_mode(images, limit, ImagesMode::Fetch)
    }

    fn with_mode(images: Images, limit: usize, mode: ImagesMode) -> Self {
        let journal = Arc::new(MemoryJournal::with_limit(16, limit).unwrap());
        let world = ResolvedWorld {
            images: mode,
            ..ResolvedWorld::with_default_login(aria(), "env:UNUSED".parse().unwrap())
        };
        let portal = Portal::start(
            Arc::clone(&journal) as Arc<dyn Journal>,
            vec![WorldSetup::without_transport(world)],
            Vec::new(),
        );
        let Opened { store, .. } = ConfigStore::open(
            None,
            DirSnapshot::default(),
            Box::new(|_| Ok(())),
            Box::new(|_| {}),
        )
        .unwrap();
        let recipe = WorldRecipe::new(Arc::new(SecretRouter::env_only()));
        let identity = Identity {
            version: "test".to_owned(),
            binary_size: 0,
            binary_modified_ns: 0,
        };
        let (stop, stopping) = watch::channel(false);
        let api = PortalApi::new(
            portal,
            "id".to_owned(),
            stopping,
            Arc::new(store),
            Arc::new(recipe),
            Shown {
                config_dir: None,
                journal: "memory".to_owned(),
            },
            Arc::new(Control::new(
                identity,
                Box::new(|| Box::pin(async { Ok(()) })),
            )),
        )
        .with_images(images);
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("s.sock");
        let listener = tokio::net::UnixListener::bind(&socket).unwrap();
        let task = tokio::spawn(async move {
            axum::serve(listener, api.router()).await.unwrap();
        });
        let authority = axum::http::Uri::from_static("http://localhost");
        let connection = Http2Connection::lazy_unix(&socket, authority.clone()).shared(16);
        Self {
            client: proto::PortalServiceClient::new(connection, ClientConfig::new(authority)),
            journal,
            _dir: dir,
            stop,
            task,
        }
    }

    /// Records `event`, and gives its number.
    fn record(&self, event: &NewEvent) -> u64 {
        self.journal.append(event).unwrap().seq.0
    }

    async fn call(&self, seq: u64, url: &str) -> Result<Answer, ErrorCode> {
        let request = proto::GetImageRequest {
            seq,
            url: url.to_owned(),
            ..Default::default()
        };
        match self.client.get_image(request).await {
            Ok(reply) => Ok(reply.into_owned().result.unwrap()),
            Err(error) => Err(error.code),
        }
    }

    /// The picture at `url`, after the game sent a line with it.
    async fn picture(&self, url: &str) -> proto::Image {
        match self.call(self.record(&line(url)), url).await {
            Ok(Answer::Image(image)) => *image,
            other => panic!("not a picture: {other:?}"),
        }
    }

    /// The failure for `url`, after the game sent a line with it: its reason, and whether a
    /// later call can work.
    async fn failure(&self, url: &str) -> (String, bool) {
        match self.call(self.record(&line(url)), url).await {
            Ok(Answer::Failure(failure)) => (failure.reason.clone(), failure.can_retry),
            other => panic!("not a failure: {other:?}"),
        }
    }
}

#[tokio::test]
async fn a_call_gives_the_picture() {
    let (host, images) = host(|_| ready(photo(300, 200, exif(1, "")).into_response()));
    let api = Api::new(images, 16);
    let image = api.picture(&host.url("/a.jpg")).await;
    let shown = image::load_from_memory_with_format(&image.png, ImageFormat::Png).unwrap();
    assert_eq!(
        (image.width, image.height, shown.width(), shown.height()),
        (300, 200, 300, 200)
    );
    assert_eq!(image.content_id, hex::encode(Sha256::digest(&image.png)));
}

#[tokio::test]
async fn the_worst_case_fits_one_answer() {
    let (host, images) = host(|_| ready(noise(1).into_response()));
    let api = Api::new(images, 16);
    let image = api.picture(&host.url("/a.png")).await;
    assert_eq!((image.width, image.height), (960, 960));
    // Else this is not the worst case.
    assert!(image.png.len() > 960 * 960 * 4);
}

#[tokio::test]
async fn an_unknown_url_is_not_found() {
    let (host, images) = host(small);
    let api = Api::new(images, 16);
    let seq = api.record(&line(&host.url("/a.png")));
    assert_eq!(
        api.call(seq, &host.url("/b.png")).await,
        Err(ErrorCode::NotFound)
    );
    assert_eq!(host.connections(), 0);
}

#[tokio::test]
async fn an_unknown_event_is_not_found() {
    let (host, images) = host(small);
    let api = Api::new(images, 4);
    let url = host.url("/a.png");
    let last = (0..6).map(|_| api.record(&line(&url))).last().unwrap();
    // The journal holds the last 4 events, and each one names the URL.
    let codes = [
        api.call(0, &url).await,
        api.call(1, &url).await,
        api.call(last + 1, &url).await,
    ];
    assert_eq!(codes, [const { Err(ErrorCode::NotFound) }; 3]);
    assert_eq!(host.connections(), 0);
}

#[tokio::test]
async fn a_url_of_a_sent_line_is_not_found() {
    let (host, images) = host(small);
    let api = Api::new(images, 16);
    let url = host.url("/a.png");
    let sent = api.record(&NewEvent {
        kind: EventKind::Input,
        source: Source::Player,
        ..line(&url)
    });
    let hidden = api.record(&NewEvent {
        streams: Streams::player_names(),
        ..line(&url)
    });
    let codes = [api.call(sent, &url).await, api.call(hidden, &url).await];
    assert_eq!(codes, [const { Err(ErrorCode::NotFound) }; 2]);
    assert_eq!(host.connections(), 0);
}

#[tokio::test]
async fn each_failure_says_if_a_later_call_can_work() {
    let (host, images) = host(|path| async move {
        match path.trim_matches('/').trim_end_matches(".png") {
            "again" => redirect("/again.png"),
            "lost" => {
                let chunks = [Ok(vec![0; 10]), Err(io::Error::other("the host goes away"))];
                body(Some(1000), futures::stream::iter(chunks))
            }
            "large" => body(Some(9 * 1024 * 1024), futures::stream::pending()),
            "page" => "<!doctype html>".into_response(),
            "huge" => HUGE.into_response(),
            "away" => redirect("http://localhost/a.png"),
            status => StatusCode::from_u16(status.parse().unwrap())
                .unwrap()
                .into_response(),
        }
    });
    let api = Api::new(images, 100);
    let status = |status| format!("the host answered with the status {status}");
    for (path, reason, can_retry) in [
        ("/404.png", status(404), false),
        ("/428.png", status(428), false),
        ("/429.png", status(429), true),
        ("/430.png", status(430), false),
        ("/499.png", status(499), false),
        ("/500.png", status(500), true),
        ("/503.png", status(503), true),
        ("/599.png", status(599), true),
        (
            "/lost.png",
            "the connection to the host failed".to_owned(),
            true,
        ),
        (
            "/large.png",
            "the file is larger than 8 MiB".to_owned(),
            false,
        ),
        (
            "/page.png",
            "the file is no PNG, JPEG, GIF or WebP picture".to_owned(),
            false,
        ),
        (
            "/huge.png",
            "the picture takes more than 128 MiB after the decode".to_owned(),
            false,
        ),
        (
            "/away.png",
            "the host redirects to a URL that mu does not follow".to_owned(),
            false,
        ),
        (
            "/again.png",
            "the host gives too many redirects".to_owned(),
            false,
        ),
    ] {
        assert_eq!(
            api.failure(&host.url(path)).await,
            (reason, can_retry),
            "{path}"
        );
    }
}

#[tokio::test]
async fn a_certificate_of_another_authority_cannot_work_later() {
    let host = Host::start(&Authority::new(), small);
    let images = Images::with_rules(rules_for(&Authority::new(), host.port), None);
    let api = Api::new(images, 16);
    assert_eq!(
        api.failure(&host.url("/a.png")).await,
        ("the certificate of the host is not valid".to_owned(), false)
    );
}

/// The failure of a host that sends `answer` to the start of a TLS connection.
async fn after_the_hello(answer: &'static [u8]) -> (String, bool) {
    let (listener, port) = listener();
    let listener = TcpListener::from_std(listener).unwrap();
    let host = async {
        let (mut stream, _) = listener.accept().await.unwrap();
        // The host takes the whole first message, so the close after the answer resets nothing.
        let mut header = [0; 5];
        stream.read_exact(&mut header).await.unwrap();
        let length = u16::from_be_bytes([header[3], header[4]]);
        let mut hello = vec![0; length.into()];
        stream.read_exact(&mut hello).await.unwrap();
        stream.write_all(answer).await.unwrap();
    };
    let images = Images::with_rules(rules_for(&Authority::new(), port), None);
    let api = Api::new(images, 16);
    let url = format!("https://localhost:{port}/a.png");
    tokio::join!(api.failure(&url), host).0
}

#[tokio::test]
async fn a_host_with_no_tls_cannot_work_later() {
    assert_eq!(
        after_the_hello(b"HTTP/1.1 400 Bad Request\r\n\r\n").await,
        (
            "the host gives no secure connection that mu can use".to_owned(),
            false
        )
    );
}

#[tokio::test]
async fn a_host_that_refuses_the_connection_can_work_later() {
    // The fatal alert 80, an error inside the host.
    assert_eq!(
        after_the_hello(&[21, 3, 3, 0, 2, 2, 80]).await,
        ("the connection to the host failed".to_owned(), true)
    );
}

/// The failure of a host with a good certificate that sends `answer` to a request and then does
/// `end`.
async fn after_the_request(answer: &str, end: Step) -> (String, bool) {
    let authority = Authority::new();
    let signed = authority.sign(params(&["localhost"], None));
    let script = Script::new().wait_for("\r\n\r\n").send(answer).step(end);
    let listening = ScriptedGame::new(script)
        .listen_tls(GameTls::new(&signed).config())
        .await
        .unwrap();
    let port = listening.addr().port();
    let api = Api::new(Images::with_rules(rules_for(&authority, port), None), 16);
    api.failure(&format!("https://localhost:{port}/a.png"))
        .await
}

#[tokio::test]
async fn an_answer_that_mu_cannot_read_cannot_work_later() {
    for answer in [
        "SSH-2.0-example\r\n\r\n",
        "HTTP/1.1 200 OK\r\nContent-Length: abc\r\n\r\n",
        "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\nno size\r\n",
    ] {
        assert_eq!(
            after_the_request(answer, Step::Silent).await,
            (
                "the host gives an answer that mu cannot read".to_owned(),
                false
            ),
            "{answer}"
        );
    }
}

#[tokio::test]
async fn an_answer_that_ends_too_early_can_work_later() {
    for answer in [
        "",
        "HTTP/1.1 200 OK\r\nContent-Le",
        "HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\nabc",
        "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n9\r\nabc",
    ] {
        for end in [Step::Close, Step::Drop] {
            assert_eq!(
                after_the_request(answer, end.clone()).await,
                ("the connection to the host failed".to_owned(), true),
                "{answer} {end:?}"
            );
        }
    }
}

#[tokio::test]
async fn a_name_that_fits_no_certificate_cannot_work_later() {
    // A label of more than 63 letters.
    let url = format!("https://{}.example.org/a.png", "a".repeat(64));
    let api = Api::new(Images::new(None), 16);
    assert_eq!(
        api.failure(&url).await,
        (
            "the host gives no secure connection that mu can use".to_owned(),
            false
        )
    );
}

#[tokio::test]
async fn a_server_with_no_client_cannot_work_later() {
    let (host, images) = host(small);
    images.client.set(None).unwrap();
    let api = Api::new(images, 16);
    assert_eq!(
        api.failure(&host.url("/a.png")).await,
        (
            "the server cannot check the certificate of a host".to_owned(),
            false
        )
    );
}

#[tokio::test]
async fn a_call_with_the_mode_off_asks_no_host() {
    let (host, images) = host(small);
    let api = Api::with_mode(images, 16, ImagesMode::Off);
    let url = host.url("/a.png");
    let answer = api.call(api.record(&line(&url)), &url).await;
    assert_eq!(
        (answer.unwrap_err(), host.connections()),
        (ErrorCode::FailedPrecondition, 0)
    );
}

/// The client refuses such a name before it asks for the addresses, so this asks the resolver
/// itself. [`a_refused_address_cannot_work_later`] shows that its failure reaches the answer.
#[tokio::test]
async fn a_name_that_does_not_resolve_can_work_later() {
    // A label of more than 63 letters is no name, so the system asks no DNS server.
    let name = format!("{}.example.org", "a".repeat(64)).parse().unwrap();
    let error = Resolver(Rules::public().acl).resolve(name).await.err();
    let failure = error.and_then(|error| error.downcast_ref::<Failure>().copied());
    assert_eq!(
        failure.map(|failure| (failure, failure.can_retry())),
        Some((Failure::Name, true))
    );
}

#[tokio::test]
async fn a_closed_port_can_work_later() {
    let (closed, port) = listener();
    drop(closed);
    let images = Images::with_rules(rules_for(&Authority::new(), port), None);
    let api = Api::new(images, 16);
    let url = format!("https://localhost:{port}/a.png");
    assert_eq!(
        api.failure(&url).await,
        (Failure::Connection.to_string(), true)
    );
}

#[tokio::test]
async fn a_refused_address_cannot_work_later() {
    let api = Api::new(Images::new(None), 16);
    assert_eq!(
        api.failure("https://localhost/a.png").await,
        (Failure::Address.to_string(), false)
    );
}

#[tokio::test]
async fn a_slow_host_can_work_later() {
    let (host, images) = host(|_| std::future::pending::<Response>());
    let api = Api::new(images, 16);
    let url = host.url("/a.png");
    let (failure, ()) = tokio::join!(api.failure(&url), async {
        host.got(1).await;
        tokio::time::pause();
    });
    assert_eq!(
        failure,
        ("the fetch took longer than 20 seconds".to_owned(), true)
    );
}

#[tokio::test]
async fn a_stop_of_the_server_ends_a_call() {
    let (host, images) = host(|_| futures::future::pending());
    let api = Api::new(images, 16);
    let url = host.url("/a.png");
    let call = api.call(api.record(&line(&url)), &url);
    let stop = async {
        host.got(1).await;
        api.stop.send_replace(true);
    };
    // Less than the 20 seconds of a fetch.
    let (answer, ()) =
        tokio::time::timeout(Duration::from_secs(5), async { tokio::join!(call, stop) })
            .await
            .unwrap();
    assert_eq!(answer.unwrap_err(), ErrorCode::Unavailable);
}

#[tokio::test]
async fn a_line_alone_causes_no_fetch() {
    let (host, images) = host(small);
    let api = Api::new(images, 16);
    let url = host.url("/a.png");
    api.record(&line(&url));
    let request = proto::SubscribeRequest::default();
    let mut stream = api.client.subscribe(request).await.unwrap();
    let named = loop {
        let message = stream.message().await.unwrap().unwrap().to_owned_message();
        if let Some(Message::Event(event)) = message.message {
            break event.image_urls.clone();
        }
    };
    // A fetch of the line would reach the host before this one.
    api.picture(&host.url("/b.png")).await;
    assert_eq!((named, host.connections()), (vec![url], 1));
}
