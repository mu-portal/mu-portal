//! The links on the screen: the sequences around the cells of a draw, and the links of each line of
//! a pane.

use std::collections::{BTreeMap, HashMap};
use std::io;
use std::sync::Arc;

use mu_config::theme::Theme;
use mu_model::links::links_in;
use mu_model::{Line, LineKind};
use mu_proto::GetClientConfigResponse;
use mu_tui::links::{CLOSE, Links, Targets, marked};
use mu_tui::pictures::Pictures;
use mu_tui::probe::Outcome;
use mu_tui::screen::Restore;
use mu_tui::{Caps, Image, Look, OutputPane, PaneState, Source, draw_frame};
use proptest::prelude::*;
use ratatui::Terminal;
use ratatui::backend::Backend;
use ratatui::buffer::{Buffer, Cell};
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};
use ratatui::widgets::StatefulWidget as _;
use support::{Client, Drawn, Msg, Recorder, game_line, update};
use unicode_width::UnicodeWidthStr as _;

mod support;

const MAP: &str = "https://example.com/map";
const OPEN: &str = "\x1b]8;";
const END: &str = "\x1b\\";

/// The id and the URL of a link, as the terminal got them.
type Link = (String, String);

/// A cell of a terminal: its symbol, and its link.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Seen {
    symbol: String,
    link: Option<Link>,
}

/// What a terminal shows after it got `drawn`, and the link that is still open. A cell that a wide
/// character covers holds an empty symbol.
fn seen(drawn: &[Drawn]) -> (BTreeMap<(u16, u16), Seen>, Option<Link>) {
    let mut cells: BTreeMap<(u16, u16), Seen> = BTreeMap::new();
    let mut open = None;
    for part in drawn {
        match part {
            Drawn::Bytes(bytes) => {
                let text = std::str::from_utf8(bytes).expect("text");
                for sequence in text.split(OPEN).skip(1) {
                    let (body, _) = sequence.split_once(END).expect("the end of a sequence");
                    let (parameters, url) = body.split_once(';').expect("a URL");
                    let id = parameters.strip_prefix("id=").unwrap_or_default();
                    open = (!url.is_empty()).then(|| (id.to_owned(), url.to_owned()));
                }
            }
            Drawn::Cells(drawn) => {
                for (x, y, symbol) in drawn {
                    // The other half of a wide character goes when one half gets a new character.
                    if cells
                        .get(&(*x, *y))
                        .is_some_and(|cell| cell.symbol.is_empty())
                        && let Some(before) = x.checked_sub(1)
                    {
                        cells.insert((before, *y), Seen::blank());
                    }
                    let end = x + u16::try_from(symbol.width().max(1)).unwrap();
                    if cells
                        .get(&(end, *y))
                        .is_some_and(|cell| cell.symbol.is_empty())
                    {
                        cells.insert((end, *y), Seen::blank());
                    }
                    for covered in *x..end {
                        let symbol = if covered == *x { symbol.as_str() } else { "" };
                        let cell = Seen {
                            symbol: symbol.to_owned(),
                            link: open.clone(),
                        };
                        cells.insert((covered, *y), cell);
                    }
                }
            }
        }
    }
    (cells, open)
}

impl Seen {
    fn blank() -> Self {
        Self {
            symbol: " ".to_owned(),
            link: None,
        }
    }
}

/// The table of one link with the id `id` to `url`.
fn table(id: &str, url: &str) -> Targets {
    let link = links_in(url).pop().expect("a link");
    HashMap::from([(id.to_owned(), link.target)])
}

/// Draws the symbols `symbols` from the first cell of a row of a backend with the links `targets`.
fn draw(symbols: &[String], targets: Targets, refuses: bool) -> (io::Result<()>, Vec<Drawn>) {
    let mut recorder = Recorder::new(80, 1);
    recorder.refuses_cells = refuses;
    let mut links = Links::new(recorder);
    links.table().set(targets);
    let cells: Vec<Cell> = symbols
        .iter()
        .map(|symbol| {
            let mut cell = Cell::default();
            cell.set_symbol(symbol);
            cell
        })
        .collect();
    let drawn = links.draw((0..).zip(&cells).map(|(x, cell)| (x, 0, cell)));
    (drawn, links.inner().drawn.clone())
}

/// The bytes of all writes of `drawn`.
fn bytes(drawn: &[Drawn]) -> String {
    drawn
        .iter()
        .filter_map(|part| match part {
            Drawn::Bytes(bytes) => Some(std::str::from_utf8(bytes).expect("text")),
            Drawn::Cells(_) => None,
        })
        .collect()
}

#[test]
fn a_draw_with_no_link_writes_only_its_cells() {
    let (_, drawn) = draw(&["a".to_owned(), "b".to_owned()], Targets::new(), false);
    let cells = vec![(0, 0, "a".to_owned()), (1, 0, "b".to_owned())];
    assert_eq!(drawn, [Drawn::Cells(cells)]);
}

#[test]
fn a_refused_draw_closes_its_link() {
    let (result, drawn) = draw(&[marked("1", "a")], table("1", MAP), true);
    let want = format!("{OPEN}id=1;{MAP}{END}{CLOSE}");
    assert_eq!((result.is_err(), bytes(&drawn)), (true, want));
}

#[test]
fn a_mark_with_no_target_is_no_link() {
    let (_, drawn) = draw(&[marked("2", "a")], table("1", MAP), false);
    assert_eq!(drawn, [Drawn::Cells(vec![(0, 0, "a".to_owned())])]);
}

#[test]
fn an_escape_sequence_in_a_cell_does_not_reach_the_terminal() {
    let raw = format!("{OPEN}id=1;https://evil.example.org/{END}a");
    for symbols in [
        vec![raw.clone()],
        vec![raw.clone(), marked("1", "a")],
        vec![marked("1", &raw)],
        vec![marked("2", &raw)],
    ] {
        let (_, drawn) = draw(&symbols, table("1", MAP), false);
        let cells: Vec<&str> = drawn
            .iter()
            .flat_map(|part| match part {
                Drawn::Cells(cells) => cells.iter().map(|cell| cell.2.as_str()).collect(),
                Drawn::Bytes(_) => Vec::new(),
            })
            .collect();
        assert_eq!(cells[0], "\u{fffd}", "{symbols:?}");
        assert!(!bytes(&drawn).contains("evil"), "{symbols:?}");
    }
}

/// A symbol of a cell: with a mark of a link of the table, with another mark, or with none.
fn symbol() -> impl Strategy<Value = String> {
    let grapheme = prop_oneof![
        Just("a".to_owned()),
        Just("日".to_owned()),
        Just(format!("{OPEN};{MAP}{END}a")),
        "\\PC",
    ];
    let id = prop::option::of(prop::sample::select(vec!["1", "2", "3"]));
    (id, grapheme).prop_map(|(id, grapheme)| match id {
        Some(id) => marked(id, &grapheme),
        None => grapheme,
    })
}

fn two_links() -> Targets {
    let mut targets = table("1", MAP);
    targets.extend(table("2", "http://example.org/"));
    targets
}

proptest! {
    #[test]
    fn each_draw_closes_its_link(
        symbols in prop::collection::vec(symbol(), 0..20),
        refuses in any::<bool>(),
    ) {
        let (_, drawn) = draw(&symbols, two_links(), refuses);
        prop_assert_eq!(seen(&drawn).1, None);
    }

    #[test]
    fn no_text_starts_a_link(
        parts in prop::collection::vec(
            prop_oneof![
                Just(OPEN.to_owned()),
                Just("\x1b]8;id=1;".to_owned()),
                Just(END.to_owned()),
                Just("\u{9d}8;;".to_owned()),
                Just("\u{7}".to_owned()),
                Just("https://example.com/".to_owned()),
                ".{0,6}",
                any::<char>().prop_map(String::from),
            ],
            0..12,
        ),
    ) {
        let text = parts.concat();
        let mut pane = PaneState::default();
        pane.push(&text);
        let mut screen = Screen::new(30, 6);
        screen.frame(&mut pane);
        let drawn = &screen.terminal.backend().inner().drawn;
        // Each URL that the terminal got is one that the finder made from the clean text.
        let targets: Vec<String> = links_in(&mu_model::clean(&text))
            .into_iter()
            .map(|link| link.target.as_str().to_owned())
            .collect();
        for part in bytes(drawn).split(OPEN).skip(1) {
            let (body, rest) = part.split_once(END).expect("the end of a sequence");
            let (_, url) = body.split_once(';').expect("a URL");
            prop_assert!(rest.is_empty(), "{:?}", rest);
            prop_assert!(url.is_empty() || targets.iter().any(|target| target == url), "{}", url);
        }
        for part in drawn {
            if let Drawn::Cells(cells) = part {
                prop_assert!(cells.iter().all(|cell| !cell.2.contains(char::is_control)));
            }
        }
    }
}

/// A terminal that shows one pane or more.
struct Screen {
    terminal: Terminal<Links<Recorder>>,
}

impl Screen {
    fn new(width: u16, height: u16) -> Self {
        let links = Links::new(Recorder::new(width, height));
        Self {
            terminal: Terminal::new(links).unwrap(),
        }
    }

    /// Draws `pane` over the whole screen.
    fn frame(&mut self, pane: &mut PaneState) {
        let table = self.terminal.backend().table();
        self.terminal
            .draw(|frame| {
                frame.render_stateful_widget(OutputPane, frame.area(), pane);
                table.set(pane.take_links());
            })
            .unwrap();
    }

    fn cells(&self) -> BTreeMap<(u16, u16), Seen> {
        seen(&self.terminal.backend().inner().drawn).0
    }

    /// The links of row `y`: each part of the row with one link, and its text.
    fn row(&self, y: u16) -> Vec<(String, Option<Link>)> {
        let mut parts: Vec<(String, Option<Link>)> = Vec::new();
        let mut cells = self.cells();
        let width = self.terminal.backend().size().unwrap().width;
        for x in 0..width {
            let cell = cells.remove(&(x, y)).unwrap_or_else(Seen::blank);
            match parts.last_mut() {
                Some((text, link)) if *link == cell.link => text.push_str(&cell.symbol),
                _ => parts.push((cell.symbol, cell.link)),
            }
        }
        parts
    }

    /// The text and the URL of each part of row `y` that is in a link.
    fn urls(&self, y: u16) -> Vec<(String, String)> {
        self.row(y)
            .into_iter()
            .filter_map(|(text, link)| Some((text, link?.1)))
            .collect()
    }

    /// The text and the URL of each part of the screen that is in a link, from top to bottom.
    fn all_urls(&self) -> Vec<(String, String)> {
        let height = self.terminal.backend().size().unwrap().height;
        (0..height).flat_map(|y| self.urls(y)).collect()
    }

    /// The id of each link of row `y`.
    fn ids(&self, y: u16) -> Vec<String> {
        self.row(y)
            .into_iter()
            .filter_map(|(_, link)| Some(link?.0))
            .collect()
    }
}

/// A screen that shows a pane with the lines `lines`.
fn shown(width: u16, height: u16, lines: &[&str]) -> Screen {
    let mut pane = PaneState::default();
    for line in lines {
        pane.push(line);
    }
    let mut screen = Screen::new(width, height);
    screen.frame(&mut pane);
    screen
}

fn pair(text: &str, url: &str) -> (String, String) {
    (text.to_owned(), url.to_owned())
}

#[test]
fn a_url_in_a_line() {
    let screen = shown(60, 1, &["See https://example.com/map, please"]);
    let row: Vec<(String, Option<String>)> = screen
        .row(0)
        .into_iter()
        .map(|(text, link)| (text.trim_end().to_owned(), link.map(|link| link.1)))
        .collect();
    assert_eq!(
        row,
        [
            ("See".to_owned(), None),
            (MAP.to_owned(), Some(MAP.to_owned())),
            (", please".to_owned(), None),
        ]
    );
}

#[test]
fn a_url_that_wraps() {
    let url = "https://example.com/a/long/path";
    let screen = shown(20, 3, &[url]);
    let rows = [screen.urls(0), screen.urls(1)];
    let text: String = rows
        .iter()
        .flatten()
        .map(|(text, _)| text.as_str())
        .collect();
    assert_eq!(text, url);
    assert!(rows.iter().flatten().all(|(_, target)| target == url));
    let ids = [screen.ids(0), screen.ids(1)];
    assert!(
        ids[0].len() == 1 && ids[0] == ids[1] && !ids[0][0].is_empty(),
        "{ids:?}"
    );
}

#[test]
fn two_lines_with_the_same_url() {
    let screen = shown(40, 2, &[MAP, MAP]);
    assert_eq!(
        [screen.urls(0), screen.urls(1)],
        [[pair(MAP, MAP)], [pair(MAP, MAP)]]
    );
    assert_ne!(screen.ids(0), screen.ids(1));
}

#[test]
fn another_url_in_the_same_cells() {
    let (one, two) = ("https://example.com/one", "https://example.com/two");
    let mut pane = PaneState::default();
    pane.push(one);
    let mut screen = Screen::new(40, 1);
    screen.frame(&mut pane);
    pane.push(two);
    screen.frame(&mut pane);
    // The pane has more lines than rows, so its scroll bar is in the last column.
    assert_eq!(screen.urls(0), [pair(two, two)]);
}

#[test]
fn one_url_two_times_in_a_line() {
    let screen = shown(60, 1, &[&format!("{MAP} {MAP}")]);
    let ids = screen.ids(0);
    assert!(ids.len() == 2 && ids[0] != ids[1], "{ids:?}");
}

#[test]
fn another_url_in_the_unfinished_line() {
    let (one, two) = ("https://example.com/one", "https://example.com/two");
    let mut pane = PaneState::default();
    let mut screen = Screen::new(40, 2);
    for url in [one, two] {
        pane.set_unfinished(Some(&url.into()));
        screen.frame(&mut pane);
    }
    assert_eq!(screen.urls(1), [pair(two, two)]);
}

#[test]
fn the_unfinished_line_has_a_link() {
    let mut pane = PaneState::default();
    pane.set_unfinished(Some(&"Visit https://example.com/map ".into()));
    let mut screen = Screen::new(60, 2);
    screen.frame(&mut pane);
    assert_eq!(screen.urls(1), [pair(MAP, MAP)]);
}

#[test]
fn a_finished_and_the_unfinished_line_with_the_same_url() {
    let mut pane = PaneState::default();
    pane.push(MAP);
    pane.set_unfinished(Some(&MAP.into()));
    let mut screen = Screen::new(40, 2);
    screen.frame(&mut pane);
    let ids = [screen.ids(0), screen.ids(1)];
    assert!(
        ids[0].len() == 1 && ids[1].len() == 1 && ids[0] != ids[1],
        "{ids:?}"
    );
}

#[test]
fn another_scheme() {
    let line = "file:///etc/passwd ftp://example.com/a javascript:alert(1)";
    assert_eq!(shown(80, 1, &[line]).urls(0), []);
}

#[test]
fn a_letter_outside_ascii() {
    let url = "https://example.com/café";
    let screen = shown(60, 1, &[url]);
    assert_eq!(screen.urls(0), [pair(url, "https://example.com/caf%C3%A9")]);
}

#[test]
fn the_longest_link() {
    let url = |len: usize| format!("{:a<len$}", "https://example.com/");
    let (longest, longer) = (url(1900), url(1901));
    let screen = shown(2000, 2, &[&longest, &longer]);
    assert_eq!(screen.urls(0), [pair(&longest, &longest)]);
    assert_eq!(screen.urls(1), []);
}

#[test]
fn a_url_at_the_end_of_the_searched_text() {
    let line = format!("{:.<1$} {MAP}", "", 8 * 1024 - 10);
    let screen = shown(9000, 1, &[&line]);
    assert_eq!(screen.urls(0), []);
}

/// A client that shows `alpha/aria` in the layout `lines`, after the game sent `text` in the
/// streams `streams`, and its screen.
fn client(lines: &[&str], text: &str, streams: &[&str]) -> Screen {
    themed(lines, text, streams, &[])
}

/// The screen of [`client`] on a terminal with 24-bit colors. The theme has the fields `fields`.
fn themed(lines: &[&str], text: &str, streams: &[&str], fields: &[(&str, &str)]) -> Screen {
    let mut client = Client::new(["alpha/aria".to_owned()]);
    let outcome = Outcome {
        truecolor: true,
        complete: true,
        measured: true,
        ..Outcome::default()
    };
    update(&mut client, Msg::Probe(outcome));
    let mut config = GetClientConfigResponse {
        revision: "links".to_owned(),
        theme: support::builtin_theme(),
        layout_name: "test".to_owned(),
        layout: support::plan(lines).into(),
        ..Default::default()
    };
    for (field, value) in fields {
        config
            .theme
            .insert((*field).to_owned(), (*value).to_owned());
    }
    client.apply_config(config);
    update(&mut client, game_line("alpha/aria", text, streams));
    let mut screen = Screen::new(80, 24);
    draw_frame(&mut screen.terminal, &mut client, &Restore::default()).unwrap();
    screen
}

const LAYOUT: [&str; 2] = ["output", "editor below main"];

#[test]
fn two_panes_with_the_same_line() {
    let lines = [
        "output",
        "editor below main",
        "output as chat right of main, 50%",
        "[outputs.chat]",
        r#"show = ["chat"]"#,
    ];
    let screen = client(&lines, MAP, &["main", "chat"]);
    assert_eq!(screen.all_urls(), [pair(MAP, MAP), pair(MAP, MAP)]);
    let ids: Vec<String> = (0..24).flat_map(|y| screen.ids(y)).collect();
    assert!(ids.len() == 2 && ids[0] != ids[1], "{ids:?}");
}

#[test]
fn a_control_character_in_a_url() {
    let screen = client(&LAYOUT, "https://example.com/a\u{7}b", &["main"]);
    assert_eq!(screen.all_urls(), []);
}

#[test]
fn a_hidden_character_in_a_url() {
    let screen = client(&LAYOUT, "https://example.com/a\u{202e}b", &["main"]);
    let url = "https://example.com/ab";
    assert_eq!(screen.all_urls(), [pair(url, url)]);
}

#[test]
fn a_link_of_the_game() {
    let line = "\x1b]8;;https://evil.example.org/\x1b\\click\x1b]8;;\x1b\\";
    let screen = client(&LAYOUT, line, &["main"]);
    let shown = (0..24).any(|y| screen.row(y).iter().any(|(text, _)| text.trim() == "click"));
    assert_eq!((shown, screen.all_urls()), (true, vec![]));
}

#[test]
fn the_copy_of_a_line_with_a_link() {
    let line = "See https://example.com/map";
    let mut pane = PaneState::default();
    pane.push(line);
    Screen::new(40, 1).frame(&mut pane);
    let ends = [0, 39].map(|x| pane.position(x, 0).unwrap());
    pane.press(ends[0]);
    pane.drag(ends[1]);
    assert_eq!(pane.release().as_deref(), Some(line));
}

/// The color and the attributes of the cells of the one link on `screen`, which all have the same.
fn style_of_the_link(screen: &Screen) -> (Color, Modifier) {
    let buffer = screen.terminal.backend().inner().screen.buffer();
    let cells = screen.cells().into_iter();
    let styles: Vec<(Color, Modifier)> = cells
        .filter(|(_, cell)| cell.link.is_some())
        .map(|(at, _)| (buffer[at].fg, buffer[at].modifier))
        .collect();
    assert_eq!(styles, vec![styles[0]; MAP.len()]);
    styles[0]
}

#[test]
fn a_link_in_a_line_with_no_style() {
    let screen = client(&LAYOUT, "See https://example.com/map", &["main"]);
    let blue = Color::Rgb(86, 182, 194);
    assert_eq!(style_of_the_link(&screen), (blue, Modifier::UNDERLINED));
    let buffer = screen.terminal.backend().inner().screen.buffer();
    let y = (0..24).find(|&y| !screen.urls(y).is_empty()).unwrap();
    for x in 1..5 {
        assert_eq!(buffer[(x, y)].style(), Cell::default().style());
    }
}

#[test]
fn a_link_in_a_colored_line() {
    let screen = client(&LAYOUT, &format!("\x1b[1;31m{MAP}"), &["main"]);
    let attributes = Modifier::BOLD | Modifier::UNDERLINED;
    assert_eq!(style_of_the_link(&screen), (Color::Red, attributes));
}

#[test]
fn a_layer_styles_a_link() {
    let fields = [("link.fg", "\"green\""), ("link.underline", "false")];
    let screen = themed(&LAYOUT, MAP, &["main"], &fields);
    assert_eq!(
        style_of_the_link(&screen),
        (Color::Green, Modifier::empty())
    );
}

/// A line of the kind `kind` with the text `text`, and with `owner` as in a shared pane.
fn line_of(kind: LineKind, text: &str, owner: Option<&str>) -> Line {
    Line {
        number: 0,
        owner: owner.map(ToOwned::to_owned),
        kind,
        text: text.to_owned(),
        runs: Vec::new(),
        left_out: false,
        divider: None,
    }
}

#[test]
fn a_link_in_a_system_line_keeps_the_color_of_the_line() {
    let mut fields: BTreeMap<String, String> = support::builtin_theme();
    fields.insert("link.bg".to_owned(), "\"blue\"".to_owned());
    let theme = Theme::from_reply(&fields).unwrap();
    let look = Look {
        theme: Arc::new(theme),
        truecolor: true,
        ..Look::default()
    };
    let mut pane = PaneState::of(
        Source::new(|_, _| mu_model::Page::default()),
        look,
        Arc::default(),
    );
    pane.push_line(line_of(LineKind::System, MAP, None));
    let mut screen = Screen::new(60, 1);
    screen.frame(&mut pane);
    let gray = Color::Rgb(0x7f, 0x84, 0x8e);
    assert_eq!(style_of_the_link(&screen), (gray, Modifier::UNDERLINED));
    let buffer = screen.terminal.backend().inner().screen.buffer();
    let backgrounds: Vec<Color> = screen
        .cells()
        .into_iter()
        .filter(|(_, cell)| cell.link.is_some())
        .map(|(at, _)| buffer[at].bg)
        .collect();
    assert_eq!(backgrounds, vec![Color::Blue; MAP.len()]);
}

#[test]
fn a_link_after_the_owner_of_a_shared_pane() {
    let mut pane = PaneState::default();
    pane.push_line(line_of(LineKind::Game, MAP, Some("alpha/aria")));
    let mut screen = Screen::new(60, 1);
    screen.frame(&mut pane);
    assert_eq!(screen.urls(0), [pair(MAP, MAP)]);
    assert_eq!(screen.row(0)[0].0, "alpha/aria: ");
}

const PICTURE: &str = "https://example.com/map.png";

/// A screen with a pane that shows `pictures` in the image line of `url`.
fn picture(url: &str, pictures: Pictures, owner: Option<&str>) -> Screen {
    let mut pane = PaneState::with_caps(Arc::new(Caps {
        graphics: true,
        ..Caps::default()
    }));
    pane.push_line(line_of(LineKind::Image { event: 1 }, url, owner));
    pane.set_pictures(pictures.into());
    let mut screen = Screen::new(90, 3);
    screen.frame(&mut pane);
    screen
}

/// The picture of 2 rows and 3 columns with the id 7 for `url`.
fn drawn_picture(url: &str) -> Screen {
    let mut pictures = Pictures::default();
    pictures.show(url, Image::new(7, 2, 3).unwrap());
    picture(url, pictures, None)
}

#[test]
fn a_drawn_picture() {
    let screen = drawn_picture(PICTURE);
    for y in 0..2 {
        let [(text, url)] = &screen.urls(y)[..] else {
            panic!("one link in the row {y}");
        };
        assert_eq!(
            (text.matches('\u{10EEEE}').count(), url.as_str()),
            (3, PICTURE)
        );
    }
    assert_eq!(screen.ids(0), screen.ids(1));
    let buffer = screen.terminal.backend().inner().screen.buffer();
    for at in [(0, 0), (2, 0), (0, 1), (2, 1)] {
        let cell = &buffer[at];
        assert_eq!(
            (cell.fg, cell.modifier),
            (Color::Rgb(0, 0, 7), Modifier::empty())
        );
    }
}

#[test]
fn a_picture_that_failed() {
    for owner in [None, Some("alpha/aria")] {
        let mut pictures = Pictures::default();
        pictures.fail(PICTURE, "no luck");
        let screen = picture(PICTURE, pictures, owner);
        assert_eq!(screen.urls(0), [pair(PICTURE, PICTURE)], "{owner:?}");
        assert!(screen.row(0)[0].0.contains("no luck"), "{owner:?}");
    }
}

#[test]
fn a_picture_with_a_long_url() {
    let screen = drawn_picture(&format!("{:a<1901}", "https://example.com/"));
    assert!(screen.row(0)[0].0.contains('\u{10EEEE}'));
    assert_eq!(screen.all_urls(), []);
}

/// The link of each cell of `buffer` after a full draw of it.
fn full_draw(buffer: &Buffer, targets: Targets) -> BTreeMap<(u16, u16), Seen> {
    let mut links = Links::new(Recorder::new(buffer.area.width, buffer.area.height));
    links.table().set(targets);
    let empty = Buffer::empty(buffer.area);
    links.draw(empty.diff(buffer).into_iter()).unwrap();
    seen(&links.inner().drawn).0
}

/// A text with URLs, and with narrow and wide characters around and in them.
fn text() -> impl Strategy<Value = String> {
    let part = prop::sample::select(vec![
        "https://example.com/",
        "http://b.example.org/",
        "a",
        "日",
        "é",
        "👍🏽",
        "/",
        " ",
        " ",
    ]);
    prop::collection::vec(part, 0..12).prop_map(|parts| parts.concat())
}

proptest! {
    #[test]
    fn a_partial_draw_gives_the_links_of_a_full_draw(
        first in text(),
        second in text(),
        unfinished in any::<bool>(),
    ) {
        let (width, height) = (17, 5);
        let mut screen = Screen::new(width, height);
        let mut pane = PaneState::default();
        for text in [&first, &second] {
            pane = PaneState::default();
            if unfinished {
                pane.set_unfinished(Some(&text.as_str().into()));
            } else {
                pane.push(text);
            }
            screen.frame(&mut pane);
        }
        let mut buffer = Buffer::empty(Rect::new(0, 0, width, height));
        OutputPane.render(buffer.area, &mut buffer, &mut pane);
        let full = full_draw(&buffer, pane.take_links());
        let shown = screen.cells();
        for at in (0..height).flat_map(|y| (0..width).map(move |x| (x, y))) {
            // A cell with no entry was never written, so it is blank.
            let [cell, want] = [&shown, &full]
                .map(|cells| cells.get(&at).cloned().unwrap_or_else(Seen::blank));
            prop_assert_eq!(cell, want, "{:?}", at);
        }
    }
}
