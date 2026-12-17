//! The call `GetImage`, over a real Connect route.

use connectrpc::ErrorCode;
use connectrpc::client::{ClientConfig, Http2Connection, SharedHttp2Connection};
use mu_config::stream::Streams;
use mu_core::world::DirSnapshot;
use mu_core::{ImagesMode, Journal, MemoryJournal, NewEvent, Portal, ResolvedWorld, WorldSetup};
use mu_proto as proto;
use proto::__buffa::oneof::get_image_response::Result as Answer;
use proto::__buffa::oneof::subscribe_response::Message;

use super::*;
use crate::secrets::SecretRouter;
use crate::service::Shown;
use crate::{Control, Identity, Opened, PortalApi, Store as ConfigStore, WorldRecipe};

/// A served API on a journal of `alpha/aria`, whose pictures are on.
struct Api {
    client: proto::PortalServiceClient<SharedHttp2Connection>,
    journal: Arc<MemoryJournal>,
    _dir: TempDir,
    _stop: watch::Sender<bool>,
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
    /// An API with `images` and a journal that keeps the last `limit` events.
    fn new(images: Images, limit: usize) -> Self {
        let journal = Arc::new(MemoryJournal::with_limit(16, limit).unwrap());
        let world = ResolvedWorld {
            images: ImagesMode::Fetch,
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
            _stop: stop,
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
            "lost" => {
                let chunks = [Ok(vec![0; 10]), Err(io::Error::other("the host goes away"))];
                body(Some(1000), futures::stream::iter(chunks))
            }
            "large" => body(Some(9 * 1024 * 1024), futures::stream::pending()),
            "page" => "<!doctype html>".into_response(),
            status => StatusCode::from_u16(status.parse().unwrap())
                .unwrap()
                .into_response(),
        }
    });
    let api = Api::new(images, 100);
    for (path, failure, can_retry) in [
        ("/404.png", Failure::Status(404), false),
        ("/428.png", Failure::Status(428), false),
        ("/429.png", Failure::Status(429), true),
        ("/430.png", Failure::Status(430), false),
        ("/499.png", Failure::Status(499), false),
        ("/500.png", Failure::Status(500), true),
        ("/503.png", Failure::Status(503), true),
        ("/599.png", Failure::Status(599), true),
        ("/lost.png", Failure::Connection, true),
        ("/large.png", Failure::TooLarge, false),
        ("/page.png", Failure::NotAPicture, false),
    ] {
        assert_eq!(
            api.failure(&host.url(path)).await,
            (failure.to_string(), can_retry),
            "{path}"
        );
    }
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
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = closed.local_addr().unwrap().port();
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
    assert_eq!(failure, (Failure::TooSlow.to_string(), true));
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
    assert_eq!((named, host.connections()), (vec![url], 0));
}
