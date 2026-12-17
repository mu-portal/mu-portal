//! The pages of lines of a pane.

use std::collections::HashMap;

use mu_model::{CLIENT_MAIN, LineKind, Owner, Page, PaneId, PaneKey, Panes};
use proptest::prelude::*;

/// The panes of one core, with the pane of `main` of one world.
struct World {
    panes: Panes,
    main: PaneId,
}

const WORLD: &str = "alpha/aria";

impl World {
    /// A pane that got `count` lines, whose texts are their numbers.
    fn with_lines(count: u64) -> Self {
        let mut panes = Panes::new();
        let main = panes.make(&PaneKey::main(Some(WORLD)));
        let mut world = Self { panes, main };
        for number in 0..count {
            world.game(&number.to_string());
        }
        world
    }

    fn game(&mut self, text: &str) {
        self.panes.push(
            self.main,
            &Owner::of(Some(WORLD)),
            LineKind::Game,
            &text.into(),
        );
    }

    fn prompt(&mut self, text: &str) {
        self.panes.set_unfinished(self.main, &text.into());
    }

    fn reset(&mut self) {
        self.panes.clear_where(|key| key.owner != Owner::Client);
    }

    fn page(&self, before: Option<u64>, count: u32) -> Page {
        self.panes.page(self.main, before, count)
    }

    /// The number and the text of each line of a page.
    fn lines(&self, before: Option<u64>, count: u32) -> Vec<(u64, String)> {
        numbered(self.page(before, count))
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
    let mut other = World::with_lines(0);
    let unknown = other.panes.make(&PaneKey::main(Some("beta/bryn")));
    let mut panes = Panes::new();
    panes.push(CLIENT_MAIN, &Owner::Client, LineKind::Game, &"a".into());
    assert_eq!(panes.page(unknown, None, 5), Page::default());
}

#[test]
fn the_numbers_go_on_after_a_reset() {
    let mut world = World::with_lines(10);
    world.reset();
    world.game("10");
    assert_eq!(world.lines(None, 1000), each([10]));
}

#[test]
fn a_prompt_is_the_unfinished_line() {
    let mut world = World::with_lines(1);
    world.prompt("HP: 10>");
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
    let mut world = World::with_lines(1);
    world.prompt("HP: 10>");
    world.game("You rest.");
    let page = world.page(None, 1);
    assert_eq!(
        (page.unfinished.clone(), numbered(page)),
        (None, vec![(1, "You rest.".to_owned())])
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
        let mut world = World::with_lines(0);
        let mut seen: HashMap<u64, String> = HashMap::new();
        let mut text = 0_u32;
        for step in steps {
            match step {
                Step::Lines(count) => for _ in 0..count {
                    world.game(&format!("line {text}"));
                    text += 1;
                },
                Step::Reset => world.reset(),
            }
            let places = before.iter().copied().map(Some).chain([None]);
            for (number, line) in places.flat_map(|before| world.lines(before, 1000)) {
                let first = seen.entry(number).or_insert_with(|| line.clone());
                prop_assert_eq!(&*first, &line);
            }
        }
    }
}
