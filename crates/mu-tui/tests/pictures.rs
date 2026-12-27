//! The pictures of the image lines: the requests, the terminal and its answers. Each test runs the
//! messages, the effects and the frames through the functions of the loop of the client.

use std::collections::BTreeSet;

use mu_client::ClientEvent;
use mu_model::{Effect, Input, Picture, PictureAnswer, PictureFailure, PictureResult};
use mu_proto::Event;
use mu_tui::links::{Links, split};
use mu_tui::probe::Outcome;
use mu_tui::screen::{Restore, leave};
use mu_tui::{EntryId, Msg, Pending, first_msgs};
use ratatui::Terminal;
use ratatui::layout::Size;
use ratatui::style::{Color, Modifier};
use support::{Client, Recorder, game_event, reset_to, row_of};

mod support;

const WORLD: &str = "alpha/aria";
const A: &str = "https://example.com/a.png";
const B: &str = "https://example.com/b.png";
const DA1: &[u8] = b"\x1b[?62;22c";

/// The URL number `n` of a test with many pictures.
fn url(n: usize) -> String {
    format!("https://example.com/{n}.png")
}

/// The line `text` with the pictures `urls`, as the event `seq`.
fn line(seq: u64, text: &str, urls: &[String]) -> ClientEvent {
    let ClientEvent::Event(event) = game_event(WORLD, text, &[]) else {
        unreachable!("a game event is an event");
    };
    ClientEvent::Event(Event {
        seq,
        image_urls: urls.to_vec(),
        ..event
    })
}

/// A client with one world, and what the loop holds beside it.
struct Rig {
    client: Client,
    terminal: Terminal<Links<Recorder>>,
    restore: Restore,
    pending: Pending,
    now: i64,
    seq: u64,
    /// The URLs that the client asked the server for.
    asked: Vec<String>,
}

impl Rig {
    fn new(graphics: bool) -> Self {
        Self::of_height(graphics, 24)
    }

    fn of_height(graphics: bool, rows: u16) -> Self {
        let client = Client::new([WORLD.to_owned()]);
        let outcome = Outcome {
            graphics,
            complete: true,
            measured: true,
            ..Outcome::default()
        };
        let msgs = first_msgs(&client.core, None, outcome, Vec::new());
        let mut rig = Self {
            client,
            terminal: Terminal::new(Links::new(Recorder::new(80, rows))).unwrap(),
            restore: Restore::default(),
            pending: Pending { msgs, frame: true },
            now: 0,
            seq: 0,
            asked: Vec::new(),
        };
        rig.settle();
        rig
    }

    /// Gives each change of the core to the client until none is left.
    fn settle(&mut self) {
        loop {
            let now = self.now;
            let waits =
                self.pending
                    .settle(&mut self.terminal, &mut self.client, &|| now, &self.restore);
            assert!(waits.unwrap().is_some(), "the client goes on");
            let taken = self.client.port.take();
            for effect in taken.effects {
                if let Effect::AskPicture { url, .. } = effect {
                    self.asked.push(url);
                }
            }
            let Some(change) = taken.change else { return };
            self.pending.msgs.push_back(Msg::Core(change));
        }
    }

    fn send(&mut self, msg: Msg) {
        self.pending.msgs.push_back(msg);
        self.settle();
    }

    /// Draws a frame at the time `now`.
    fn frame_at(&mut self, now: i64) {
        self.now = now;
        self.send(Msg::Clock(now));
    }

    fn feed(&mut self, event: ClientEvent) {
        self.client.port.feed(Input::Event(event));
    }

    /// A game line with the pictures `urls`.
    fn line(&mut self, urls: &[String]) {
        self.seq += 1;
        self.feed(line(self.seq, "look", urls));
    }

    /// The server gives the picture `content` of `width` by `height` pixels for `url`.
    fn answer(&self, url: &str, content: &str, width: u32, height: u32) {
        self.client.port.feed(Input::Picture(PictureAnswer {
            url: url.to_owned(),
            result: PictureResult::Picture(Picture {
                content_id: content.to_owned(),
                width,
                height,
                png: b"PNG".to_vec(),
            }),
        }));
    }

    /// The server gives a picture of one cell for `url`.
    fn give(&mut self, url: &str, content: &str) {
        self.answer(url, content, 10, 20);
        self.settle();
    }

    fn fail(&mut self, url: &str, can_retry: bool) {
        self.client.port.feed(Input::Picture(PictureAnswer {
            url: url.to_owned(),
            result: PictureResult::Failure(PictureFailure {
                reason: "no luck".to_owned(),
                can_retry,
            }),
        }));
        self.settle();
    }

    /// The bytes `bytes` come from the terminal.
    fn types(&mut self, bytes: &[u8]) {
        let mut parser = termina::Parser::default();
        parser.parse(bytes, false);
        for event in std::iter::from_fn(|| parser.pop()) {
            self.pending.msgs.push_back(Msg::Terminal(event));
        }
        self.settle();
    }

    fn run(&mut self, entry: &str) {
        self.send(Msg::Run {
            entry: EntryId::named(entry).expect("an entry"),
            arg: None,
        });
    }

    fn log(&self) -> &[String] {
        &self.terminal.backend().inner().log
    }

    /// The count of the parts of the log that hold `bytes`.
    fn written(&self, bytes: &[u8]) -> usize {
        let bytes = bytes.escape_ascii().to_string();
        self.log()
            .iter()
            .map(|part| part.matches(&bytes).count())
            .sum()
    }

    /// The count of the frames, which each begin a synchronized update.
    fn frames(&self) -> usize {
        self.written(b"\x1b[?2026h")
    }

    fn rows(&self) -> Vec<String> {
        let buffer = self.terminal.backend().inner().screen.buffer();
        (0..buffer.area.height)
            .map(|y| row_of(buffer, y, 0..buffer.area.width))
            .collect()
    }

    fn shows(&self, text: &str) -> bool {
        self.rows().iter().any(|row| row.contains(text))
    }

    /// The id of the picture in each row whose text area starts with a placeholder.
    fn ids(&self) -> Vec<u32> {
        let buffer = self.terminal.backend().inner().screen.buffer();
        (0..buffer.area.height)
            .map(|y| &buffer[(1, y)])
            .filter(|cell| split(cell.symbol()).1.starts_with('\u{10EEEE}'))
            .map(|cell| match cell.fg {
                Color::Rgb(red, green, blue) => u32::from_be_bytes([0, red, green, blue]),
                color => panic!("no id: {color}"),
            })
            .collect()
    }
}

/// A client that shows the picture `a` of [`A`] with the id 256.
fn with_picture() -> Rig {
    let mut rig = Rig::new(true);
    rig.line(&[A.to_owned()]);
    rig.settle();
    rig.give(A, "a");
    assert_eq!(rig.ids(), [256]);
    rig
}

/// The error `message` of the terminal for the picture `id`.
fn error(id: u32, message: &str) -> Vec<u8> {
    format!("\x1b_Gi={id};{message}\x1b\\").into_bytes()
}

#[test]
fn a_line_on_the_screen_asks() {
    let mut rig = Rig::new(true);
    rig.line(&[A.to_owned()]);
    rig.settle();
    assert_eq!(
        (rig.asked.as_slice(), rig.shows(A)),
        (&[A.to_owned()][..], true)
    );
}

#[test]
fn a_line_above_the_screen_does_not_ask() {
    let mut rig = Rig::new(true);
    rig.line(&[A.to_owned()]);
    for _ in 0..50 {
        rig.line(&[]);
    }
    rig.settle();
    let before = rig.asked.len();
    rig.run("scroll-top");
    assert_eq!((before, rig.asked), (0, vec![A.to_owned()]));
}

#[test]
fn a_terminal_without_graphics_asks_nothing() {
    let mut rig = Rig::new(false);
    rig.line(&[A.to_owned()]);
    rig.settle();
    assert_eq!(
        (rig.shows("look"), rig.shows(A), rig.asked.len()),
        (true, false, 0)
    );
}

#[test]
fn five_pictures_on_one_screen() {
    let mut rig = Rig::new(true);
    let urls: Vec<String> = (1..=5).map(url).collect();
    let before = rig.frames();
    rig.line(&urls);
    rig.settle();
    let first = rig.asked.clone();
    let frames = rig.frames() - before;
    let wants = rig.client.wants_pictures();
    rig.give(&urls[0], "1");
    assert_eq!((frames, wants, first.as_slice()), (1, false, &urls[..4]));
    assert_eq!(rig.asked, urls);
}

#[test]
fn a_lost_change_loses_no_picture() {
    let mut rig = Rig::new(true);
    rig.line(&[A.to_owned()]);
    rig.settle();
    rig.answer(A, "a", 10, 20);
    while rig.client.port.take().change.is_some() {}
    rig.send(Msg::Behind);
    assert_eq!((rig.written(b"\x1b_Ga=T"), rig.ids()), (1, vec![256]));
}

/// Whether the first picture of the log from `from` comes before the first frame there.
fn comes_before_its_frame(rig: &Rig, from: usize) -> bool {
    let log = &rig.log()[from..];
    let picture = log.iter().position(|part| part.contains("_Ga=T"));
    let frame = log.iter().position(|part| part == "cells");
    picture.expect("a picture") < frame.expect("a frame")
}

#[test]
fn a_picture_goes_to_the_terminal_before_its_frame() {
    let mut rig = Rig::new(true);
    rig.line(&[A.to_owned()]);
    rig.settle();
    let from = rig.log().len();
    rig.give(A, "a");
    assert_eq!(
        (comes_before_its_frame(&rig, from), rig.ids()),
        (true, vec![256])
    );
}

#[test]
fn a_picture_of_a_load_goes_to_the_terminal_before_its_frame() {
    let mut rig = Rig::new(true);
    rig.line(&[A.to_owned()]);
    rig.settle();
    rig.feed(reset_to(1, 2));
    rig.settle();
    rig.send(Msg::Loading);
    assert!(rig.shows("loading the journal"), "{:?}", rig.rows());
    let from = rig.log().len();
    rig.answer(A, "a", 10, 20);
    rig.send(Msg::Loading);
    rig.feed(line(1, "look", &[A.to_owned()]));
    rig.feed(line(2, "look", &[]));
    rig.settle();
    rig.send(Msg::Loading);
    assert_eq!(
        (comes_before_its_frame(&rig, from), rig.ids()),
        (true, vec![256])
    );
}

#[test]
fn the_cell_size_of_the_terminal_gives_the_rows() {
    let mut rig = Rig::new(true);
    rig.send(Msg::Cell(Some(Size::new(5, 10))));
    rig.line(&[A.to_owned()]);
    rig.settle();
    rig.give(A, "a");
    assert_eq!(rig.ids(), [256, 256]);
}

#[test]
fn a_terminal_with_no_cell_size_gets_a_cell_of_10_by_20_pixels() {
    let mut rig = Rig::new(true);
    rig.line(&[A.to_owned()]);
    rig.settle();
    rig.answer(A, "a", 100, 100);
    rig.settle();
    assert_eq!(
        (rig.written(b"c=10,r=5,"), rig.ids(), rig.shows(A)),
        (1, vec![256; 5], false)
    );
}

#[test]
fn one_picture_at_two_urls_goes_one_time() {
    let mut rig = Rig::new(true);
    rig.line(&[A.to_owned(), B.to_owned()]);
    rig.settle();
    rig.give(A, "same");
    rig.give(B, "same");
    assert_eq!((rig.written(b"\x1b_Ga=T"), rig.ids()), (1, vec![256, 256]));
}

#[test]
fn a_final_failure_is_not_asked_again() {
    let mut rig = Rig::new(true);
    rig.line(&[A.to_owned()]);
    rig.settle();
    rig.fail(A, false);
    for minute in 1..=10 {
        rig.frame_at(minute * 60_000);
    }
    assert_eq!(
        (
            rig.asked.len(),
            rig.shows(&format!("no picture, no luck: {A}"))
        ),
        (1, true)
    );
}

#[test]
fn a_passing_failure_is_asked_after_a_minute() {
    let mut rig = Rig::new(true);
    rig.line(&[A.to_owned()]);
    rig.settle();
    rig.now = 5_000;
    rig.fail(A, true);
    rig.frame_at(64_000);
    let early = rig.asked.len();
    rig.frame_at(65_000);
    assert_eq!((early, rig.asked.len()), (1, 2));
}

#[test]
fn an_error_of_the_terminal_shows_the_url() {
    let mut rig = with_picture();
    rig.types(&error(256, "ENOMEM:no room"));
    rig.types(DA1);
    let row = format!("no picture, the terminal refused it (ENOMEM:no room): {A}");
    assert_eq!(
        (rig.shows(&row), rig.ids(), rig.client.input()),
        (true, vec![], String::new())
    );
}

#[test]
fn an_accepted_picture_stays() {
    let mut rig = with_picture();
    rig.types(DA1);
    assert_eq!(rig.ids(), [256]);
}

#[test]
fn each_picture_asks_for_the_device_attributes() {
    let rig = with_picture();
    assert_eq!(rig.written(b"UE5H\x1b\\\x1b[c"), 1);
}

#[test]
fn two_pictures_wait_for_two_answers() {
    let mut rig = with_picture();
    rig.line(&[B.to_owned()]);
    rig.settle();
    rig.give(B, "b");
    rig.types(DA1);
    rig.types(&[error(257, "EBADPNG:bad"), DA1.to_vec()].concat());
    let row = format!("no picture, the terminal refused it (EBADPNG:bad): {B}");
    assert_eq!(
        (rig.ids(), rig.shows(&row), rig.client.input()),
        (vec![256], true, String::new())
    );
}

#[test]
fn a_key_between_two_answers_is_typed() {
    let mut rig = with_picture();
    rig.types(b"a");
    assert_eq!(rig.client.input(), "a");
}

#[test]
fn a_long_answer_of_the_terminal_types_nothing() {
    for length in [257, 600] {
        let mut rig = with_picture();
        rig.types(&error(256, &"x".repeat(length)));
        rig.types(DA1);
        let shown = rig.rows().join("");
        assert_eq!(
            (
                shown.contains("no picture, the terminal refused it (xxxxx"),
                shown.contains(&format!("x: {A}")),
                rig.client.input()
            ),
            (true, true, String::new()),
            "{length} characters"
        );
    }
}

/// Fails `count` new URLs, each on its own line.
fn fail_others(rig: &mut Rig, count: usize) {
    for n in 0..count {
        rig.line(&[url(n)]);
        rig.settle();
        rig.fail(&url(n), false);
    }
}

#[test]
fn a_refused_picture_is_not_sent_again() {
    let mut rig = with_picture();
    rig.types(&error(256, "ENOMEM:no room"));
    rig.types(DA1);
    rig.line(&[B.to_owned()]);
    rig.settle();
    rig.give(B, "a");
    let reason = "no picture, the terminal refused it (ENOMEM:no room)";
    let other_url = rig.shows(&format!("{reason}: {B}"));
    fail_others(&mut rig, 512);
    rig.run("scroll-top");
    rig.give(A, "a");
    assert_eq!(
        (
            other_url,
            rig.asked.iter().filter(|url| *url == A).count(),
            // The scroll bar takes a column, so the URL loses its last character.
            rig.shows(&format!("{reason}: https://example.com/a.pn")),
            rig.written(b"\x1b_Ga=T"),
        ),
        (true, 2, true, 1)
    );
}

#[test]
fn an_error_for_an_unknown_picture_does_nothing() {
    let mut rig = with_picture();
    let before = rig.rows();
    rig.types(&error(999, "ENOENT:none"));
    rig.types(DA1);
    assert_eq!((rig.rows(), rig.client.input()), (before, String::new()));
}

/// A client with 64 pictures of one line each, whose screen shows the first ones, after a request
/// for the one with the number 64.
fn with_64_pictures() -> Rig {
    let mut rig = Rig::new(true);
    for n in 0..64 {
        rig.line(&[url(n)]);
        rig.settle();
        rig.give(&url(n), &n.to_string());
    }
    rig.line(&[url(64)]);
    rig.settle();
    rig.run("scroll-top");
    rig
}

#[test]
fn the_picture_seen_the_longest_time_ago_goes() {
    let mut rig = with_64_pictures();
    let shown: BTreeSet<u32> = rig.ids().into_iter().collect();
    rig.give(&url(64), "64");
    let first_hidden = shown.last().unwrap() + 1;
    let delete = format!("\x1b_Ga=d,d=I,i={first_hidden},q=2\x1b\\");
    assert_eq!(
        (
            shown.first(),
            rig.written(b"\x1b_Ga=d"),
            rig.written(delete.as_bytes())
        ),
        (Some(&256), 1, 1)
    );
}

#[test]
fn an_error_for_a_deleted_picture_stays_known() {
    let mut rig = with_64_pictures();
    let id = rig.ids().into_iter().max().unwrap() + 1;
    let number = usize::try_from(id - 256).unwrap();
    rig.give(&url(64), "64");
    rig.types(&error(id, "ENOMEM:no space"));
    rig.run("scroll-page-down");
    let sent = rig.written(b"\x1b_Ga=T");
    rig.give(&url(number), &number.to_string());
    let shown = rig.rows().join("");
    assert_eq!(
        (
            shown.contains("(ENOMEM:no space"),
            rig.written(b"\x1b_Ga=T") - sent
        ),
        (true, 0)
    );
}

#[test]
fn a_deleted_picture_is_asked_again() {
    let mut rig = with_64_pictures();
    let number = rig.ids().into_iter().max().unwrap() + 1 - 256;
    let deleted = url(usize::try_from(number).unwrap());
    rig.give(&url(64), "64");
    let before = rig.asked.len();
    rig.run("scroll-page-down");
    assert_eq!(
        (&rig.asked[before..], rig.shows(&deleted)),
        (&[deleted.clone()][..], true)
    );
}

/// Answers each request with its own picture until the client asks for nothing more, or until
/// `count` answers went.
fn answer_all(rig: &mut Rig, count: usize) {
    let mut given = 0;
    while given < count && given < rig.asked.len() {
        let asked = rig.asked[given].clone();
        rig.give(&asked, &asked);
        given += 1;
    }
}

#[test]
fn a_65th_picture_on_one_screen_makes_no_loop() {
    let mut rig = Rig::of_height(true, 100);
    let urls: Vec<String> = (0..65).map(url).collect();
    rig.line(&urls);
    rig.settle();
    answer_all(&mut rig, usize::MAX);
    for second in 1..=5 {
        rig.frame_at(second * 1000);
    }
    assert_eq!(
        (
            rig.ids().len(),
            rig.shows(&urls[64]),
            rig.written(b"\x1b_Ga=d"),
            rig.asked.len()
        ),
        (64, true, 0, 65)
    );
}

#[test]
fn a_dropped_answer_is_asked_again() {
    let mut rig = Rig::of_height(true, 100);
    let urls: Vec<String> = (0..67).map(url).collect();
    rig.line(&urls);
    rig.settle();
    answer_all(&mut rig, 63);
    let running = rig.asked[63..].to_vec();
    for url in &running {
        rig.answer(url, url, 10, 20);
    }
    rig.settle();
    let (shown, deleted) = (rig.ids().len(), rig.written(b"\x1b_Ga=d"));
    let before = rig.asked.len();
    rig.terminal.backend_mut().inner_mut().screen.resize(80, 40);
    rig.frame_at(1000);
    assert_eq!((running.len(), shown, deleted), (4, 64, 0));
    assert_eq!(&rig.asked[before..], &urls[64..]);
}

#[test]
fn the_client_holds_512_failures() {
    let mut rig = Rig::new(true);
    fail_others(&mut rig, 513);
    let before = rig.asked.len();
    rig.run("scroll-top");
    assert_eq!(&rig.asked[before..], &[url(0)]);
}

#[test]
fn the_end_deletes_each_picture() {
    let mut rig = with_picture();
    rig.line(&[B.to_owned()]);
    rig.settle();
    rig.give(B, "b");
    let mut out = Vec::new();
    leave(&mut out, &rig.restore).unwrap();
    let left = String::from_utf8(out).unwrap();
    let deletes = "\x1b_Ga=d,d=I,i=256,q=2\x1b\\\x1b_Ga=d,d=I,i=257,q=2\x1b\\";
    let (delete, screen) = (left.find(deletes), left.find("\x1b[?1049l"));
    assert!(delete.is_some() && delete < screen, "{left:?}");
}

/// The colors of a placeholder name its image and its placement, so no part of arrange mode
/// changes them.
#[test]
fn a_drawn_picture_under_a_modal() {
    let mut rig = with_picture();
    let mut reply = mu_proto::GetClientConfigResponse {
        revision: "backdrop".to_owned(),
        theme: support::builtin_theme(),
        ..Default::default()
    };
    let red = ("modal-backdrop.fg".to_owned(), "\"red\"".to_owned());
    reply.theme.extend([red]);
    rig.client.apply_config(reply);
    rig.run("help-toggle");
    let buffer = rig.terminal.backend().inner().screen.buffer();
    let red = buffer.content.iter().any(|cell| cell.fg == Color::Red);
    assert_eq!((red, rig.ids()), (true, vec![256]));
}

#[test]
fn arrange_mode_keeps_the_ids_of_a_picture() {
    let mut rig = with_picture();
    let mut reply = mu_proto::GetClientConfigResponse {
        revision: "arrange".to_owned(),
        theme: support::builtin_theme(),
        ..Default::default()
    };
    for part in ["arrange-content", "arrange-drop"] {
        for field in ["fg", "underline-color"] {
            reply
                .theme
                .insert(format!("{part}.{field}"), "\"red\"".to_owned());
        }
    }
    rig.client.apply_config(reply);
    let line = |rig: &Rig| {
        let buffer = rig.terminal.backend().inner().screen.buffer().clone();
        let y = (0..buffer.area.height)
            .find(|&y| split(buffer[(1, y)].symbol()).1.starts_with('\u{10EEEE}'))
            .expect("a picture");
        let end = buffer[(40, y)].clone();
        (y, buffer[(1, y)].underline_color, end)
    };
    rig.types(b"\x1bl");
    rig.types(b"a");
    let (y, placement, text) = line(&rig);
    assert_eq!((rig.ids(), placement), (vec![256], Color::Reset));
    assert_eq!(text.underline_color, Color::Red);
    assert!(!text.modifier.contains(Modifier::REVERSED));

    // The mouse is on the arrow that puts the picked block on the left of the output.
    let shown = mu_tui::arrange_view::overlay(&rig.client).expect("the mode is on");
    let (column, row) = shown
        .panes
        .iter()
        .flat_map(|pane| &pane.points)
        .find(|point| {
            let part = &point.landing;
            point.kind.symbol() == "◀"
                && (part.y..part.y + part.height).contains(&y)
                && part.width > 1
        })
        .map(|point| point.cell)
        .expect("an arrow of the output");
    rig.types(format!("\x1b[<35;{};{}M", column + 1, row + 1).as_bytes());
    let buffer = rig.terminal.backend().inner().screen.buffer();
    let picture = &buffer[(1, y)];
    assert!(picture.modifier.contains(Modifier::REVERSED));
    assert_eq!(
        (rig.ids(), picture.underline_color),
        (vec![256], Color::Reset)
    );
}
