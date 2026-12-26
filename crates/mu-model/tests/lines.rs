//! The pages of lines of a pane.

mod support;

use mu_client::ClientEvent;
use mu_config::Kind;
use std::collections::HashMap;

use mu_config::theme::Color;
use mu_model::{
    Input, Level, Line, LineKind, Page, PaneId, SearchKinds, Setup, StyleRun, TextStyle,
};
use mu_proto::GetClientConfigResponse;
use proptest::prelude::*;
use support::{ARIA, Rig, game_line, plan, reply};

/// A core with the pane of `main` of one world.
struct World {
    rig: Rig,
    main: PaneId,
}

impl World {
    /// A pane that got `count` lines, whose texts are their numbers.
    fn with_lines(count: u64) -> Self {
        let rig = Rig::new();
        // Only a Reset after the first one clears a pane.
        rig.reset(0);
        let world = Self {
            main: rig.main(ARIA),
            rig,
        };
        for number in 0..count {
            world.game(&number.to_string());
        }
        world
    }

    fn game(&self, text: &str) {
        self.rig.line(ARIA, text);
    }

    fn page(&self, before: Option<u64>, count: u32) -> Page {
        self.rig.core.lines(self.main, before, count)
    }

    /// The number and the text of each line of a page.
    fn lines(&self, before: Option<u64>, count: u32) -> Vec<(u64, String)> {
        numbered(self.page(before, count))
    }

    /// The newest line.
    fn last(&self) -> Line {
        self.page(None, 1).lines.remove(0)
    }
}

fn numbered(page: Page) -> Vec<(u64, String)> {
    page.lines
        .into_iter()
        .map(|line| (line.number, line.text))
        .collect()
}

/// The lines of `numbers`, whose texts are their numbers.
fn each(numbers: impl IntoIterator<Item = u64>) -> Vec<(u64, String)> {
    numbers.into_iter().map(|n| (n, n.to_string())).collect()
}

#[test]
fn the_newest_lines() {
    let world = World::with_lines(10);
    assert_eq!(world.lines(None, 3), each(7..=9));
}

#[test]
fn the_lines_before_a_line() {
    let world = World::with_lines(10);
    assert_eq!(world.lines(Some(7), 3), each(4..=6));
}

#[test]
fn fewer_lines_than_the_count() {
    let world = World::with_lines(10);
    assert_eq!(world.lines(Some(2), 5), each(0..=1));
}

#[test]
fn the_oldest_lines_are_gone() {
    let world = World::with_lines(100_010);
    assert_eq!(world.lines(Some(12), 5), each(10..=11));
}

#[test]
fn a_page_holds_at_most_1000_lines() {
    let world = World::with_lines(2000);
    assert_eq!(world.lines(None, 5000), each(1000..=1999));
}

#[test]
fn a_number_past_the_end() {
    let world = World::with_lines(10);
    assert_eq!(world.lines(Some(50), 3), each(7..=9));
}

#[test]
fn a_page_before_the_oldest_line_is_empty() {
    let world = World::with_lines(100_010);
    assert_eq!(
        [world.page(Some(10), 5), world.page(Some(5), 5)],
        [Page::default(), Page::default()]
    );
}

#[test]
fn a_page_before_line_0_is_empty() {
    let world = World::with_lines(10);
    assert_eq!(world.page(Some(0), 5), Page::default());
}

#[test]
fn a_count_of_0_gives_an_empty_page() {
    let world = World::with_lines(10);
    assert_eq!(world.page(None, 0), Page::default());
}

#[test]
fn an_unknown_pane_has_an_empty_page() {
    let other = World::with_lines(1);
    let rig = Rig::of(Setup::new(Kind::Tui, "laptop".to_owned()));
    assert_eq!(rig.core.lines(other.main, None, 5), Page::default());
}

#[test]
fn the_numbers_go_on_after_a_reset() {
    let world = World::with_lines(10);
    world.rig.reset(0);
    world.game("10");
    assert_eq!(world.lines(None, 1000), each([10]));
}

#[test]
fn a_prompt_is_the_unfinished_line() {
    let world = World::with_lines(1);
    world.rig.prompt(ARIA, "HP: 10>");
    let page = world.page(None, 10);
    assert_eq!(
        (
            page.unfinished.clone().map(|line| line.text),
            numbered(page)
        ),
        (Some("HP: 10>".to_owned()), each([0]))
    );
}

#[test]
fn the_next_line_removes_the_prompt() {
    let world = World::with_lines(1);
    world.rig.prompt(ARIA, "HP: 10>");
    world.game("You rest.");
    let page = world.page(None, 1);
    assert_eq!(
        (page.unfinished.clone(), numbered(page)),
        (None, vec![(1, "You rest.".to_owned())])
    );
}

#[test]
fn a_notice_has_its_kind() {
    let world = World::with_lines(0);
    world.rig.send("/nosuch");
    let line = world.last();
    assert_eq!(
        (line.kind, line.text.as_str()),
        (LineKind::Notice(Level::Warning), "unknown command /nosuch")
    );
}

#[test]
fn a_game_color_is_a_run() {
    let world = World::with_lines(0);
    world.game("a\x1b[31mb");
    let line = world.last();
    let red = StyleRun {
        start: 1,
        end: 2,
        style: TextStyle {
            fg: Color::Named(1),
            ..TextStyle::default()
        },
    };
    assert_eq!((line.text.as_str(), line.runs), ("ab", vec![red]));
}

/// The configuration `revision` with the field `game-blink`.
fn blinks(revision: &str, game_blink: bool) -> GetClientConfigResponse {
    GetClientConfigResponse {
        game_blink,
        ..reply(revision)
    }
}

/// The styles of the runs of `text`, which the core with `game-blink` as `game_blink` gives as a
/// line of a pane, as an unfinished line and as a line of a search.
fn styles_of(game_blink: bool, text: &str) -> [Vec<TextStyle>; 3] {
    let styles = |runs: Vec<StyleRun>| runs.into_iter().map(|run| run.style).collect();
    let rig = Rig::with_config(blinks("a", game_blink));
    rig.line(ARIA, text);
    let line = rig.core.lines(rig.main(ARIA), None, 1).lines.remove(0);
    // The reset keeps the style of the line out of the prompt.
    rig.prompt(ARIA, &format!("\x1b[0m{text}"));
    let page = rig.core.lines(rig.main(ARIA), None, 1);
    let prompt = page.unfinished.expect("a prompt");
    rig.core
        .search(Some(ARIA.to_owned()), String::new(), SearchKinds::All);
    rig.found(vec![game_line(ARIA, 1, text)], 0, 1);
    let found = rig.core.search_page(None, 1).remove(0);
    [line.runs, prompt.runs, found.runs].map(styles)
}

#[test]
fn blink_is_off() {
    let red = TextStyle {
        fg: Color::Named(1),
        ..TextStyle::default()
    };
    let slow = styles_of(false, "\x1b[5;31mx");
    let rapid = styles_of(false, "\x1b[6my");
    assert_eq!(
        (slow, rapid),
        ([(); 3].map(|()| vec![red]), Default::default())
    );
}

#[test]
fn blink_is_on() {
    let slow = TextStyle {
        slow_blink: true,
        ..TextStyle::default()
    };
    let rapid = TextStyle {
        rapid_blink: true,
        ..TextStyle::default()
    };
    assert_eq!(
        (styles_of(true, "\x1b[5mx"), styles_of(true, "\x1b[6my")),
        ([(); 3].map(|()| vec![slow]), [(); 3].map(|()| vec![rapid]))
    );
}

#[test]
fn a_change_of_blink_between_two_lines() {
    let rig = Rig::with_config(blinks("a", false));
    rig.line(ARIA, "\x1b[5mone");
    let on = blinks("b", true);
    rig.feed(ClientEvent::StoreHash(on.store_hash.clone().into()));
    rig.port.feed(Input::Config(Ok(Box::new(on))));
    rig.line(ARIA, "two");
    let lines = rig.core.lines(rig.main(ARIA), None, 2).lines.into_iter();
    let blink = lines.map(|line| (line.text, line.runs.iter().any(|run| run.style.slow_blink)));
    assert_eq!(
        blink.collect::<Vec<_>>(),
        [("one".to_owned(), false), ("two".to_owned(), true)]
    );
}

#[test]
fn a_line_names_its_owner() {
    let rig = Rig::with_layout(
        &[
            "output",
            "output as pages right of main",
            "editor below main",
        ],
        &[
            ("main", &["main", "notices"], &[]),
            ("pages", &["pages"], &["*"]),
        ],
    );
    rig.line_in(ARIA, "hi", &["pages"]);
    let line = rig.core.lines(rig.pane("pages"), None, 1).lines.remove(0);
    assert_eq!(
        (line.owner.as_deref(), line.text.as_str()),
        (Some(ARIA), "hi")
    );
}

/// What a game and a server do to one pane.
#[derive(Clone, Copy, Debug)]
enum Step {
    Lines(u16),
    Reset,
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn a_number_names_one_line(
        steps in prop::collection::vec(
            prop_oneof![4 => (1..6000u16).prop_map(Step::Lines), 1 => Just(Step::Reset)],
            1..12,
        ),
        before in prop::collection::vec(0..60_000u64, 4),
    ) {
        let world = World::with_lines(0);
        let mut seen: HashMap<u64, String> = HashMap::new();
        let mut text = 0_u32;
        for step in steps {
            match step {
                Step::Lines(count) => for _ in 0..count {
                    world.game(&format!("line {text}"));
                    text += 1;
                },
                Step::Reset => world.rig.reset(0),
            }
            let places = before.iter().copied().map(Some).chain([None]);
            for (number, line) in places.flat_map(|before| world.lines(before, 1000)) {
                let first = seen.entry(number).or_insert_with(|| line.clone());
                prop_assert_eq!(&*first, &line);
            }
        }
    }
}

// The stream `main` of a layout with no `main`.

/// A core whose layout has only the output `side` of the pages and the notices, with the quiet
/// streams `quiet`.
fn no_main(quiet: &[&str]) -> Rig {
    let mut layout = plan(
        &["output as side", "editor below side"],
        &[("side", &["pages", "notices"], &[])],
    );
    layout.quiet = quiet.iter().map(ToString::to_string).collect();
    Rig::with_config(GetClientConfigResponse {
        layout_name: "mine".to_owned(),
        layout: layout.into(),
        ..reply("1")
    })
}

/// The kind and the text of each line of each pane of the snapshot.
fn all_lines(rig: &Rig) -> Vec<(LineKind, String)> {
    rig.snapshot()
        .panes
        .iter()
        .flat_map(|pane| rig.core.lines(pane.id, None, 1000).lines)
        .map(|line| (line.kind, line.text))
        .collect()
}

fn warnings(rig: &Rig) -> Vec<String> {
    warnings_of(all_lines(rig))
}

/// The text of each warning line of `lines`.
fn warnings_of(lines: Vec<(LineKind, String)>) -> Vec<String> {
    lines
        .into_iter()
        .filter(|(kind, _)| *kind == LineKind::Notice(Level::Warning))
        .map(|(_, text)| text)
        .collect()
}

#[test]
fn a_layout_with_no_main_and_no_quiet_stream() {
    let rig = no_main(&[]);
    rig.line(ARIA, "one");
    rig.line(ARIA, "two");
    let side = rig.pane("side");
    let in_side = warnings_of(
        rig.core
            .lines(side, None, 1000)
            .lines
            .into_iter()
            .map(|line| (line.kind, line.text))
            .collect(),
    );
    assert!(
        in_side.len() == 1 && in_side[0].contains("main") && in_side[0].contains(ARIA),
        "{in_side:?}"
    );
    assert_eq!(warnings(&rig), in_side);
    let texts: Vec<String> = all_lines(&rig).into_iter().map(|(_, text)| text).collect();
    assert!(
        !texts.iter().any(|text| text == "one" || text == "two"),
        "{texts:?}"
    );
}

#[test]
fn a_second_screen_that_is_quiet() {
    let rig = no_main(&["*"]);
    rig.line(ARIA, "one");
    rig.line_in(ARIA, "a page", &["pages"]);
    let texts: Vec<String> = all_lines(&rig).into_iter().map(|(_, text)| text).collect();
    assert!(texts.iter().any(|text| text == "a page"), "{texts:?}");
    assert_eq!(warnings(&rig), Vec::<String>::new());
}
