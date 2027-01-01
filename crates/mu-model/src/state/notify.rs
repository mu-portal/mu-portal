//! The lines that wait to notify the person, and the time of the last notification of each world.
//! It knows neither the clock nor the focus, so a method that needs one takes it as an argument.
//! The state says which pane shows a line.

use std::collections::HashMap;

use mu_client::WorldId;
use mu_config::ansi::{SCREEN, Sink, walk};
use mu_config::stream::StreamName;
use mu_config::{Way, Ways};
use mu_proto::Event;

use super::count;
use crate::Notification;
use crate::hidden::hidden_in;

/// How long a line waits before it notifies, in milliseconds.
const WAIT_MS: i64 = 2_000;

/// The shortest time between two notifications of a world, in milliseconds.
const BETWEEN_MS: i64 = 10_000;

/// The most characters of the text of a line.
const TEXT_MAX: usize = 200;

/// A line that waits.
#[derive(Debug)]
struct Waiting {
    /// The number of its event.
    number: u64,
    streams: Vec<StreamName>,
    /// The text, as [`text_of`] gives it.
    text: String,
    ways: Ways,
    /// The time of the clock when the line came, in milliseconds.
    came: i64,
    /// Whether the person saw the line. A seen line stays seen.
    seen: bool,
}

/// The lines of one world.
#[derive(Debug, Default)]
struct OfWorld {
    /// The lines that wait, in the order of their numbers and of their times.
    lines: Vec<Waiting>,
    /// The time of the last notification.
    last: Option<i64>,
}

impl OfWorld {
    /// When the wait of the oldest line and the time after the last notification both ended.
    fn due(&self) -> Option<i64> {
        let waited = self.lines.first()?.came.saturating_add(WAIT_MS);
        let after = self.last.map(|last| last.saturating_add(BETWEEN_MS));
        Some(after.map_or(waited, |after| after.max(waited)))
    }
}

/// The lines of each world that wait.
#[derive(Debug, Default)]
pub(crate) struct NotifyQueue {
    worlds: HashMap<WorldId, OfWorld>,
}

impl NotifyQueue {
    /// Adds the line `number` of `world` in `streams` with the text `text` of the game, which came
    /// at `now`. A line with no way does not wait. `seen` says whether the person read it already.
    pub(crate) fn add(
        &mut self,
        world: WorldId,
        (number, streams, text): (u64, &[StreamName], &str),
        ways: Ways,
        now: i64,
        seen: bool,
    ) {
        if ways.is_empty() {
            return;
        }
        self.worlds.entry(world).or_default().lines.push(Waiting {
            number,
            streams: streams.to_vec(),
            text: text_of(text),
            ways,
            came: now,
            seen,
        });
    }

    /// Gives the line `number` of `world` its new streams, if it waits. Says whether it waits.
    pub(crate) fn move_line(
        &mut self,
        world: WorldId,
        number: u64,
        streams: &[StreamName],
    ) -> bool {
        let lines = self.worlds.get_mut(&world).map(|world| &mut world.lines);
        let line = lines.and_then(|lines| lines.iter_mut().find(|line| line.number == number));
        if let Some(line) = line {
            line.streams = streams.to_vec();
            return true;
        }
        false
    }

    /// Counts each line that `sees` takes as seen, of `only` or of each world. `sees` gets the
    /// world, the streams and the number of the line.
    pub(crate) fn look(
        &mut self,
        only: Option<WorldId>,
        sees: impl Fn(WorldId, &[StreamName], u64) -> bool,
    ) {
        for (id, world) in &mut self.worlds {
            if only.is_some_and(|only| only != *id) {
                continue;
            }
            for line in world.lines.iter_mut().filter(|line| !line.seen) {
                line.seen = sees(*id, &line.streams, line.number);
            }
        }
    }

    /// The next time at which a world is due.
    pub(crate) fn next_due(&self) -> Option<i64> {
        self.worlds.values().filter_map(OfWorld::due).min()
    }

    /// Takes the lines whose wait ended out of each world that is due at `now`, and gives the
    /// notification of each of these worlds, in the order of their newest lines. Only the ways of
    /// `on` count. A world whose lines are seen or have no way left gives none. `name_of` gives the
    /// name of a world.
    pub(crate) fn take_due(
        &mut self,
        now: i64,
        on: Ways,
        name_of: impl Fn(WorldId) -> String,
    ) -> Vec<Notification> {
        let mut found = Vec::new();
        for (id, world) in &mut self.worlds {
            if world.due().is_none_or(|due| due > now) {
                continue;
            }
            let ended = |line: &mut Waiting| line.came.saturating_add(WAIT_MS) <= now;
            let mut lines: Vec<Waiting> = world.lines.extract_if(.., ended).collect();
            lines.retain(|line| !line.seen && !line.ways.and(on).is_empty());
            let ways = lines
                .iter()
                .fold(Ways::NONE, |ways, line| ways.or(line.ways.and(on)));
            if let Some(newest) = lines.pop() {
                world.last = Some(now);
                let notification = Notification {
                    world: *id,
                    name: name_of(*id),
                    text: newest.text,
                    more: count(lines.len()),
                    ways,
                };
                found.push((newest.number, notification));
            }
        }
        self.worlds.retain(|_, world| {
            let held = world
                .last
                .is_some_and(|last| last.saturating_add(BETWEEN_MS) > now);
            held || !world.lines.is_empty()
        });
        found.sort_by_key(|(number, _)| *number);
        found
            .into_iter()
            .map(|(_, notification)| notification)
            .collect()
    }

    /// Takes a clock that shows `now`. After a clock that went back, no time is in the future.
    pub(crate) fn follow_clock(&mut self, now: i64) {
        for world in self.worlds.values_mut() {
            world.last = world.last.map(|last| last.min(now));
            for line in &mut world.lines {
                line.came = line.came.min(now);
            }
        }
    }

    /// Drops the lines of `world`, which a current list of the worlds does not hold. The time of its last
    /// notification stays.
    pub(crate) fn forget(&mut self, world: WorldId) {
        if let Some(world) = self.worlds.get_mut(&world) {
            world.lines.clear();
        }
    }

    /// Drops each line after the event `last` of the journal. With 0, it drops each line.
    pub(crate) fn keep_up_to(&mut self, last: u64) {
        for world in self.worlds.values_mut() {
            world.lines.retain(|line| line.number <= last);
        }
    }

    /// Gives the world `to` the lines and the time of the world `from`.
    pub(crate) fn move_world(&mut self, from: WorldId, to: WorldId) {
        if let Some(moved) = self.worlds.remove(&from) {
            let world = self.worlds.entry(to).or_default();
            world.last = world.last.max(moved.last);
            world.lines.extend(moved.lines);
            world.lines.sort_by_key(|line| line.number);
        }
    }
}

/// The ways of `event`. A way that this build does not know does not count.
pub(crate) fn ways_of(event: &Event) -> Ways {
    event
        .ways
        .iter()
        .filter_map(|way| match way.as_known()? {
            mu_proto::Way::WAY_UNSPECIFIED => None,
            mu_proto::Way::WAY_NOTICE => Some(Way::Notice),
            mu_proto::Way::WAY_BELL => Some(Way::Bell),
            mu_proto::Way::WAY_DESKTOP => Some(Way::Desktop),
        })
        .collect()
}

/// The characters of a line that a notification can hold.
struct Text(String);

impl Sink for Text {
    fn char(&mut self, c: char) {
        self.0.push(c);
    }

    fn control(&mut self) {}

    fn sgr(&mut self, _groups: &[&[u16]]) {}
}

/// The text `line` of the game for a notification: with no color, a space for each tab, and
/// without each other control character, each placeholder of a kitty image and each hidden
/// character. A text that is longer than [`TEXT_MAX`] ends with `…`.
fn text_of(line: &str) -> String {
    let mut plain = Text(String::with_capacity(line.len()));
    walk(line, &SCREEN, &mut plain);
    let text = visible(&plain.0);
    if text.chars().count() <= TEXT_MAX {
        return text;
    }
    let end = text.char_indices().nth(TEXT_MAX - 1);
    // A cut inside a flag leaves characters that are hidden without the rest of the flag. The copy
    // also frees the memory of the whole line.
    let mut cut = visible(&text[..end.map_or(text.len(), |(at, _)| at)]);
    cut.push('…');
    cut
}

/// `text` without each hidden character.
fn visible(text: &str) -> String {
    let hidden = hidden_in(text);
    text.char_indices()
        .filter(|(at, _)| hidden.binary_search(at).is_err())
        .map(|(_, c)| c)
        .collect()
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn colors_and_control_characters() {
        assert_eq!(text_of("\x1b[31mHi\x1b[0m\x07 Aria\u{85}"), "Hi Aria");
    }

    #[test]
    fn a_tab_and_a_mark_of_the_game() {
        assert_eq!(text_of("Hi\tAria\u{fffd}"), "Hi Aria\u{fffd}");
    }

    #[test]
    fn the_longest_text() {
        assert_eq!(text_of(&"é".repeat(200)), "é".repeat(200));
        assert_eq!(text_of(&"é".repeat(201)), format!("{}…", "é".repeat(199)));
    }

    #[test]
    fn a_hidden_character() {
        assert_eq!(text_of("Hi\u{202e} Aria"), "Hi Aria");
    }

    /// The flag of England, which is one character on the screen and seven in the text.
    const FLAG: &str = "\u{1f3f4}\u{e0067}\u{e0062}\u{e0065}\u{e006e}\u{e0067}\u{e007f}";

    #[test]
    fn a_flag_at_the_cut() {
        let text = text_of(&format!("{}{FLAG}", "a".repeat(195)));
        assert_eq!(text, format!("{}\u{1f3f4}…", "a".repeat(195)));
    }

    /// A part of a line: a color, a control character, a hidden character, a flag, or other text.
    fn part() -> impl Strategy<Value = String> {
        prop_oneof![
            (30..38u8).prop_map(|color| format!("\x1b[{color}m")),
            prop::char::range('\0', '\u{9f}').prop_map(String::from),
            prop::char::range('\u{202a}', '\u{202e}').prop_map(String::from),
            prop::char::range('\u{e0000}', '\u{e007f}').prop_map(String::from),
            Just(FLAG.to_owned()),
            "[a-z]{0,40}",
            any::<char>().prop_map(String::from),
        ]
    }

    /// What happens to a queue.
    #[derive(Clone, Debug)]
    enum Step {
        /// A line of the world with this index comes, with these ways.
        Line(usize, Ways),
        /// The person sees the lines of the world with this index.
        See(usize),
        /// This many half seconds go by.
        Wait(u32),
    }

    fn step() -> impl Strategy<Value = Step> {
        let ways = prop::sample::subsequence(&Way::ALL[..], 1..=3);
        prop_oneof![
            4 => (0..2usize, ways).prop_map(|(world, ways)| {
                Step::Line(world, ways.into_iter().collect())
            }),
            1 => (0..2usize).prop_map(Step::See),
            4 => (1..12u32).prop_map(Step::Wait),
        ]
    }

    /// A line of the simple model.
    struct Modeled {
        world: usize,
        ways: Ways,
        came: i64,
        /// Whether the line is seen, or a notification stood for it.
        done: bool,
    }

    /// The notifications of the simple model at `now`, which looks at each line again.
    fn modeled(
        lines: &mut [Modeled],
        last: &mut [Option<i64>; 2],
        now: i64,
    ) -> Vec<(String, u32, Ways)> {
        let mut found = Vec::new();
        for (world, last) in last.iter_mut().enumerate() {
            let ready: Vec<usize> = (0..lines.len())
                .filter(|index| {
                    let line = &lines[*index];
                    line.world == world && !line.done && now - line.came >= 2_000
                })
                .collect();
            let waits = last.is_some_and(|last| now - last < 10_000);
            let Some(newest) = ready.last().copied().filter(|_| !waits) else {
                continue;
            };
            let ways = ready
                .iter()
                .fold(Ways::NONE, |ways, index| ways.or(lines[*index].ways));
            for index in &ready {
                lines[*index].done = true;
            }
            *last = Some(now);
            found.push((newest, count(ready.len() - 1), ways));
        }
        found.sort_by_key(|(newest, ..)| *newest);
        found
            .into_iter()
            .map(|(newest, more, ways)| (newest.to_string(), more, ways))
            .collect()
    }

    proptest! {
        #[test]
        fn the_text_is_safe_for_any_line(parts in prop::collection::vec(part(), 0..40)) {
            let text = text_of(&parts.concat());
            prop_assert!(!text.contains(char::is_control), "{text:?}");
            prop_assert_eq!(hidden_in(&text), Vec::<usize>::new());
            prop_assert!(text.chars().count() <= 200);
        }

        #[test]
        fn each_line_counts_one_time(steps in prop::collection::vec(step(), 0..60)) {
            let worlds = [1, 2].map(|n| WorldId::parse(&format!("01ARZ3NDEK{n:016X}")).unwrap());
            let stream = [StreamName::notices()];
            let (mut queue, mut lines, mut last) = (NotifyQueue::default(), Vec::new(), [None; 2]);
            let (mut now, mut counted) = (0, 0);
            // At the end, each line that waits gets its time.
            for step in steps.into_iter().chain([Step::Wait(60)]) {
                match step {
                    Step::Line(world, ways) => {
                        let text = lines.len().to_string();
                        let number = u64::try_from(lines.len()).unwrap() + 1;
                        queue.add(worlds[world], (number, &stream, &text), ways, now, false);
                        lines.push(Modeled { world, ways, came: now, done: false });
                    }
                    Step::See(world) => {
                        queue.look(Some(worlds[world]), |_, _, _| true);
                        for line in lines.iter_mut().filter(|line| line.world == world && !line.done) {
                            line.done = true;
                            counted += 1;
                        }
                    }
                    Step::Wait(halves) => for _ in 0..halves {
                        now += 500;
                        // The state can also ask when no world is due, and then gets nothing.
                        let due = if queue.next_due().is_some_and(|due| due <= now) {
                            queue.take_due(now, Ways::ALL, |_| String::new())
                        } else {
                            Vec::new()
                        };
                        counted += due.iter().map(|due| due.more + 1).sum::<u32>();
                        let found: Vec<_> =
                            due.into_iter().map(|due| (due.text, due.more, due.ways)).collect();
                        prop_assert_eq!(found, modeled(&mut lines, &mut last, now));
                    },
                }
            }
            prop_assert_eq!(counted, count(lines.len()));
            prop_assert_eq!(queue.next_due(), None);
        }
    }
}
