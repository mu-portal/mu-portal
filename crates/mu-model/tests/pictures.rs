//! The lines of the pictures that an event names, and the requests for them.

mod support;

use std::io;
use std::sync::Arc;

use futures::FutureExt as _;
use futures::future::{BoxFuture, ready};
use mu_client::{ApiStream, ApiTransport, ClientEvent, OpenError, PortalClient};
use mu_config::Kind;
use mu_model::{
    Change, Line, LineKind, Listener, PaneId, Picture, PictureAnswer, PictureFailure,
    PictureResult, Setup, StatePart, core, drive,
};
use mu_proto::{Event, EventKind, Source};
use tokio::sync::mpsc;

use support::{ARIA, BRYN, Rig, id, named, parts, pictures_of};

const A: &str = "https://example.com/a.png";
const B: &str = "https://example.com/b.png";
const FIVE: [&str; 5] = ["1", "2", "3", "4", "5"];

/// A core of a client that draws pictures, with no change that waits.
fn draws(rig: Rig) -> Rig {
    rig.core.draw_pictures();
    rig.take();
    rig
}

/// A core with the outputs `west` and `east`, which both show the stream `pages`.
fn two_pages() -> Rig {
    draws(Rig::with_layout(
        &[
            "output",
            "output as west right of main",
            "output as east right of west",
            "editor below main",
        ],
        &[
            ("west", &["pages"], &[]),
            ("east", &["pages"], &[]),
            ("main", &["main", "notices"], &[]),
        ],
    ))
}

/// The kind and the text of each line of `pane`.
fn kinds(rig: &Rig, pane: PaneId) -> Vec<(LineKind, String)> {
    let lines = rig.core.lines(pane, None, 1000).lines.into_iter();
    lines.map(|Line { kind, text, .. }| (kind, text)).collect()
}

fn game(text: &str) -> (LineKind, String) {
    (LineKind::Game, text.to_owned())
}

fn image(event: u64, url: &str) -> (LineKind, String) {
    (LineKind::Image { event }, url.to_owned())
}

fn picture() -> PictureResult {
    PictureResult::Picture(Picture {
        content_id: "0a1b".to_owned(),
        width: 3,
        height: 2,
        png: vec![1, 2, 3],
    })
}

/// The answer `result` for `url`.
fn answer(url: &str, result: PictureResult) -> PictureAnswer {
    PictureAnswer {
        url: url.to_owned(),
        result,
    }
}

/// Asks for the picture at `url` of the event 7.
fn ask(rig: &Rig, url: &str) -> bool {
    rig.core.ask_picture(7, url.to_owned())
}

/// The URLs that the core asks the server for.
fn asked(rig: &Rig) -> Vec<String> {
    let asked = pictures_of(&rig.take().0).into_iter();
    asked.map(|(_, url)| url).collect()
}

#[test]
fn two_pictures_get_two_lines() {
    let rig = draws(Rig::new());
    for text in ["1", "2", "3", "4", "5", "6"] {
        rig.line(ARIA, text);
    }
    assert_eq!(rig.pictures_in(ARIA, "look", &[], &[A, B]), 7);
    assert_eq!(
        kinds(&rig, rig.main(ARIA))[6..],
        [game("look"), image(7, A), image(7, B)]
    );
}

#[test]
fn a_url_with_a_hidden_character() {
    let url = "https://example.com/\u{202E}a.png";
    let rig = draws(Rig::new());
    let event = rig.pictures_in(ARIA, "look", &[], &[url]);
    let mut lines = rig.core.lines(rig.main(ARIA), None, 1).lines;
    let line = lines.pop().expect("the image line");
    assert_eq!(
        (line.kind, line.left_out),
        (LineKind::Image { event }, false)
    );
    rig.take();
    assert!(rig.core.ask_picture(event, line.text));
    assert_eq!(pictures_of(&rig.take().0), [(event, url.to_owned())]);
}

#[test]
fn a_client_without_pictures_gets_the_text_alone() {
    let rig = Rig::new();
    rig.pictures_in(ARIA, "look", &[], &[A]);
    assert_eq!(kinds(&rig, rig.main(ARIA)), [game("look")]);
}

#[test]
fn an_image_line_in_two_panes() {
    let rig = two_pages();
    rig.pictures_in(ARIA, "look", &["pages"], &[A]);
    let lines = ["west", "east"].map(|name| kinds(&rig, rig.pane(name)));
    let want = vec![game("look"), image(1, A)];
    assert_eq!(lines, [want.clone(), want]);
}

#[test]
fn a_hidden_stream_gets_no_image_line() {
    let rig = two_pages();
    rig.pictures_in(ARIA, "look", &["__player_names"], &[A]);
    let panes = rig.snapshot().panes.into_iter();
    let lines: Vec<_> = panes.flat_map(|pane| kinds(&rig, pane.id)).collect();
    assert_eq!(lines, []);
}

#[test]
fn a_load_holds_the_image_lines() {
    let rig = draws(Rig::new());
    rig.reset(2);
    rig.pictures_in(ARIA, "look", &[], &[A]);
    rig.line(ARIA, "end");
    assert_eq!(
        (rig.snapshot().load, kinds(&rig, rig.main(ARIA))),
        (None, vec![game("look"), image(1, A), game("end")])
    );
}

#[test]
fn an_image_line_marks_nothing() {
    let rig = draws(Rig::with_layout(
        &["output", "editor below main"],
        &[("main", &["main", "sent", "notices"], &[])],
    ));
    // The text line of an anti-idle line marks nothing, so only its image line could.
    rig.feed(ClientEvent::Event(Event {
        seq: 1,
        world: BRYN.to_owned(),
        world_id: id(BRYN).to_string(),
        kind: EventKind::EVENT_KIND_INPUT.into(),
        source: Source::SOURCE_SYSTEM.into(),
        text: "idle".to_owned(),
        image_urls: vec![A.to_owned()],
        ..Default::default()
    }));
    let shown = kinds(&rig, rig.main(BRYN));
    assert_eq!(
        (
            shown.contains(&image(1, A)),
            rig.snapshot().world(BRYN).expect("a world").unseen
        ),
        (true, false)
    );
}

#[test]
fn no_request_makes_no_call() {
    let rig = draws(Rig::new());
    rig.pictures_in(ARIA, "look", &[], &[A]);
    assert_eq!(asked(&rig), Vec::<String>::new());
}

#[test]
fn two_requests_make_one_call() {
    let rig = draws(Rig::new());
    assert!(ask(&rig, A));
    assert!(ask(&rig, A));
    assert_eq!(pictures_of(&rig.take().0), [(7, A.to_owned())]);
    // The answer that waits counts too.
    rig.give(A, picture());
    assert!(ask(&rig, A));
    assert_eq!(asked(&rig), Vec::<String>::new());
}

#[test]
fn a_fifth_request_is_refused() {
    let rig = draws(Rig::new());
    assert_eq!(
        FIVE.map(|url| ask(&rig, url)),
        [true, true, true, true, false]
    );
    assert_eq!(asked(&rig), FIVE[..4]);
}

#[test]
fn an_answer_frees_a_place() {
    let rig = draws(Rig::new());
    for url in &FIVE[..4] {
        assert!(ask(&rig, url));
    }
    rig.take();
    rig.give("2", picture());
    // The answer still has its place.
    assert!(!ask(&rig, "5"));
    assert_eq!(rig.core.take_pictures().len(), 1);
    assert!(ask(&rig, "5"));
    assert_eq!(asked(&rig), ["5"]);
}

#[test]
fn an_answer_comes_one_time() {
    let rig = draws(Rig::new());
    assert!(ask(&rig, A));
    rig.give(A, picture());
    assert_eq!(
        [rig.core.take_pictures(), rig.core.take_pictures()],
        [vec![answer(A, picture())], vec![]]
    );
}

/// A transport of a server that is gone.
struct Gone;

impl ApiTransport for Gone {
    fn name(&self) -> &'static str {
        "gone"
    }

    fn open(&self) -> BoxFuture<'static, Result<Box<dyn ApiStream>, OpenError>> {
        let error = io::Error::from(io::ErrorKind::ConnectionRefused);
        ready(Err(OpenError::new("no server", error))).boxed()
    }
}

/// A listener that gives each change to a channel.
struct Heard(mpsc::UnboundedSender<Change>);

impl Listener for Heard {
    fn changed(&self, change: Change) {
        let _ = self.0.send(change);
    }
}

#[tokio::test(start_paused = true)]
async fn a_lost_server_can_be_asked_again() {
    let (core, port) = core(Setup {
        worlds: Some(vec![named(ARIA)]),
        ..Setup::new(Kind::Tui, "laptop".to_owned())
    });
    let (sender, mut changes) = mpsc::unbounded_channel();
    let client = PortalClient::over(Gone);
    let _driver = tokio::spawn(drive(port, client, Arc::new(Heard(sender))));
    assert!(core.ask_picture(7, A.to_owned()));
    while core.snapshot().pictures == 0 {
        changes.recv().await.expect("a change");
    }
    let answers = core.take_pictures();
    let [
        PictureAnswer {
            result: PictureResult::Failure(PictureFailure { reason, can_retry }),
            ..
        },
    ] = &answers[..]
    else {
        panic!("no failure: {answers:?}");
    };
    assert_eq!((reason.is_empty(), *can_retry), (false, true));
}

#[test]
fn a_snapshot_loses_no_answer() {
    let rig = draws(Rig::new());
    assert!(ask(&rig, A));
    rig.give(A, picture());
    let waiting = rig.snapshot().pictures;
    assert_eq!(
        (waiting, rig.core.take_pictures()),
        (1, vec![answer(A, picture())])
    );
}

#[test]
fn a_picture_names_its_part() {
    let rig = draws(Rig::new());
    assert!(ask(&rig, A));
    rig.take();
    rig.give(A, picture());
    assert_eq!(rig.changed(), [parts(&[StatePart::Pictures])]);
}
