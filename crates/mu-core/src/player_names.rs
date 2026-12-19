//! The names of players in the events of a world: the sender of a page or a whisper, which the
//! patterns of the world find, the names that the player types in a list, and the names in the
//! rows of a list of the players of the game.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::SystemTime;

use fancy_regex::{Captures, Regex};
use mu_config::ansi::plain;
use mu_config::{NameList, PlayerName};

use crate::event::{Event, EventKind, Source};
use crate::id::WorldId;
use crate::rules::{ErrorKind, Guard, MatchGuard, RuleError, UNTIL_CONNECT, Watch, cut};
use crate::who::ListReader;
use crate::world::{MatchKib, Names};

/// What a session says about the names of its world.
#[derive(Clone, Debug, PartialEq)]
pub struct NameSettings {
    /// The name commands and the patterns.
    pub names: Names,
    /// The count of KiB of a line that a pattern sees.
    pub match_kib: MatchKib,
    /// The login name, or none for a world that logs in by hand or whose login name is no name of a
    /// player.
    pub login: Option<PlayerName>,
}

/// The names of one event or of one line, and the errors of the patterns on it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// The names, in the order of the text.
    pub names: Vec<PlayerName>,
    /// The name of a row of a list of the players of the game.
    pub listed: Vec<PlayerName>,
    /// The errors, in order. The text of an error does not hold the line.
    pub errors: Vec<RuleError>,
}

/// The patterns of one world, and the guard of their matches.
#[derive(Debug)]
struct Patterns {
    names: Names,
    /// The name of each pattern in an error, such as `names.patterns[0]`.
    subjects: Vec<String>,
    guard: MatchGuard,
    /// The reader of the replies of the list of the game.
    list: Option<ListReader<SystemTime>>,
}

impl Patterns {
    fn new(names: &Names) -> Self {
        Self {
            names: names.clone(),
            subjects: (0..names.patterns().len())
                .map(|index| format!("names.patterns[{index}]"))
                .collect(),
            guard: MatchGuard::new("pattern", UNTIL_CONNECT),
            list: names.who().map(|list| ListReader::new(Arc::clone(list))),
        }
    }

    /// The name that the first pattern that matches `text` gives. A pattern with an error is off
    /// until the next connect, so it gives one error until then.
    fn sender(
        &mut self,
        matches: &mut impl Guard,
        errors: &mut Vec<RuleError>,
        text: &str,
    ) -> Option<PlayerName> {
        for (index, pattern) in self.names.patterns().iter().enumerate() {
            let subject = self.subjects[index].as_str();
            let captures =
                guarded_captures(&mut self.guard, matches, errors, subject, pattern, text);
            if let Some(captures) = captures {
                return PlayerName::new(captures.get(1)?.as_str());
            }
        }
        None
    }
}

/// The captures of `pattern` in `text`, by the policy of each pattern of `names`: a pattern whose
/// match ends in an error, takes too long or panics is off until the world connects again, and
/// gives one error.
pub(crate) fn guarded_captures<'t>(
    guard: &mut MatchGuard,
    matches: &mut impl Guard,
    errors: &mut Vec<RuleError>,
    subject: &str,
    pattern: &Regex,
    text: &'t str,
) -> Option<Captures<'t, str>> {
    if guard.is_off(subject) {
        return None;
    }
    let timed = matches.run(subject, || pattern.captures(text));
    let mut failed = Vec::new();
    let captures = guard.judge(&mut failed, subject, timed).flatten();
    let Some(mut error) = failed.into_iter().next() else {
        return captures;
    };
    match error.kind {
        // The text of a panic can quote the line.
        ErrorKind::Panicked => {
            error.text = format!(
                "pattern {subject}: the match panicked, so the pattern is off until the world connects again"
            );
        }
        ErrorKind::SlowMatch | ErrorKind::EngineError => {
            guard.turn_off(subject);
            error
                .text
                .push_str(", and the pattern is off until the world connects again");
        }
        ErrorKind::SlowRule
        | ErrorKind::BadName
        | ErrorKind::TooManyStreams
        | ErrorKind::ListCut => {}
    }
    errors.push(error);
    None
}

/// Finds the names of players in a stream of events. It holds the guard of the patterns of each
/// world, so one finder reads one stream.
#[derive(Debug, Default)]
pub struct NameFinder {
    worlds: BTreeMap<WorldId, Patterns>,
}

impl NameFinder {
    /// The names of `event`, by the `settings` of its world: the sender of a line from the game,
    /// or the names in the list of a line of the player. The login name and the character part of
    /// the id are no such name, in any case. A connect turns each pattern of the world on again.
    pub fn event(&mut self, event: &Event, settings: &NameSettings) -> Found {
        let mut found = match (event.kind, event.source) {
            (EventKind::Connected, _) => {
                self.worlds.remove(&event.world);
                Found::default()
            }
            (EventKind::Line, _) => self.line_with(
                &mut Watch,
                &event.world,
                &settings.names,
                settings.match_kib,
                &event.text,
                event.time,
            ),
            (EventKind::Input, Source::Player) => Found {
                names: NameList::parse(&event.text, settings.names.commands())
                    .filter(NameList::is_closed)
                    .map_or_else(Vec::new, |list| list.names()),
                ..Found::default()
            },
            _ => Found::default(),
        };
        if !found.names.is_empty() || !found.listed.is_empty() {
            let login = settings.login.as_ref().map(PlayerName::key);
            let character = event.world.character().to_lowercase();
            let other = |name: &PlayerName| {
                let key = name.key();
                Some(&key) != login.as_ref() && key != character
            };
            found.names.retain(other);
            found.listed.retain(other);
        }
        found
    }

    /// The sender of the line `text` from the game of `world`, by the patterns of `names`: one name
    /// or none. The name of a row of a list of the players is apart from it. The patterns see the
    /// first `match_kib` KiB of the text of the line without its colors. Lines given here have no
    /// time, so the time limit ends no list: its last line or the count of lines does.
    pub fn line(
        &mut self,
        world: &WorldId,
        names: &Names,
        match_kib: MatchKib,
        text: &str,
    ) -> Found {
        self.line_with(
            &mut Watch,
            world,
            names,
            match_kib,
            text,
            SystemTime::UNIX_EPOCH,
        )
    }

    fn line_with(
        &mut self,
        matches: &mut impl Guard,
        world: &WorldId,
        names: &Names,
        match_kib: MatchKib,
        text: &str,
        at: SystemTime,
    ) -> Found {
        if names.patterns().is_empty() && names.who().is_none() {
            return Found::default();
        }
        let patterns = self
            .worlds
            .entry(world.clone())
            .or_insert_with(|| Patterns::new(names));
        if !patterns.names.same_patterns(names) {
            *patterns = Patterns::new(names);
        }
        let plain = plain(text);
        let mut errors = Vec::new();
        let text = cut(&plain, match_kib);
        let sender = patterns.sender(matches, &mut errors, text);
        let listed = patterns.list.as_mut().and_then(|list| {
            list.read(&mut patterns.guard, matches, &mut errors, text, at)
                .name
        });
        Found {
            names: sender.into_iter().collect(),
            listed: listed.into_iter().collect(),
            errors,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::panic::UnwindSafe;
    use std::time::{Duration, SystemTime};

    use fancy_regex::RuntimeError;
    use mu_config::stream::Streams;
    use ulid::Ulid;

    use super::*;
    use crate::event::Seq;
    use crate::rules::{Ran, SLOW_CALL, Timed};
    use crate::world::WhoFields;

    const NOW: SystemTime = SystemTime::UNIX_EPOCH;

    /// How one match of the test guard ends.
    #[derive(Clone, Copy)]
    enum End {
        Slow,
        Panic,
        Backtrack(Duration),
        Overflow(Duration),
    }

    /// A time of more than the limit of one match.
    const SLOWER: Duration = SLOW_CALL.saturating_add(Duration::from_nanos(1));

    /// A guard in which each match of `names.patterns[0]` ends as `end`. It counts those matches.
    struct Fake {
        end: End,
        calls: usize,
    }

    impl Guard for Fake {
        fn run<T>(
            &mut self,
            subject: &str,
            f: impl FnOnce() -> Result<T, fancy_regex::Error> + UnwindSafe,
        ) -> Timed<T> {
            let done = |f: Result<T, fancy_regex::Error>| f.map_or_else(Ran::Failed, Ran::Done);
            if subject != "names.patterns[0]" {
                return Timed {
                    ran: done(f()),
                    took: Duration::ZERO,
                };
            }
            self.calls += 1;
            let (ran, took) = match self.end {
                End::Slow => (done(f()), SLOWER),
                End::Panic => (Ran::Panicked("boom".to_owned()), Duration::ZERO),
                End::Backtrack(took) => (
                    Ran::Failed(fancy_regex::Error::RuntimeError(
                        RuntimeError::BacktrackLimitExceeded,
                    )),
                    took,
                ),
                End::Overflow(took) => (
                    Ran::Failed(fancy_regex::Error::RuntimeError(
                        RuntimeError::StackOverflow,
                    )),
                    took,
                ),
            };
            Timed { ran, took }
        }
    }

    fn aria() -> WorldId {
        "alpha/aria".parse().unwrap()
    }

    fn patterns(patterns: &[&str]) -> Names {
        let patterns: Vec<String> = patterns.iter().map(|text| (*text).to_owned()).collect();
        Names::new(Vec::new(), &patterns, &WhoFields::default()).unwrap()
    }

    /// The name of a line that `found` has.
    fn name(found: &Found) -> Option<&str> {
        found.names.first().map(PlayerName::as_str)
    }

    /// Gives `finder` a connect event, which starts its guard again.
    fn connect(finder: &mut NameFinder) {
        let event = Event {
            seq: Seq(1),
            id: Ulid::nil(),
            world: aria(),
            kind: EventKind::Connected,
            source: Source::System,
            text: String::new(),
            time: SystemTime::UNIX_EPOCH,
            depth: 0,
            streams: Streams::main(),
        };
        let settings = NameSettings {
            names: Names::default(),
            match_kib: MatchKib::DEFAULT,
            login: None,
        };
        finder.event(&event, &settings);
    }

    /// The name of each line, and the kinds of its errors.
    type Lines = Vec<(Option<String>, Vec<ErrorKind>)>;

    /// Two lines, a connect and one more line, with the first pattern ending as `end`. Gives the
    /// name of each line, the kinds of its errors, and the matches of the first pattern.
    fn two_lines_a_connect_and_a_line(end: End) -> (Lines, usize) {
        let names = patterns(&["^(a)", "^a(b)"]);
        let mut finder = NameFinder::default();
        let mut guard = Fake { end, calls: 0 };
        let mut line = |finder: &mut NameFinder| {
            let found = finder.line_with(&mut guard, &aria(), &names, MatchKib::DEFAULT, "ab", NOW);
            let kinds = found.errors.iter().map(|error| error.kind).collect();
            (name(&found).map(str::to_owned), kinds)
        };
        let mut lines = vec![line(&mut finder), line(&mut finder)];
        connect(&mut finder);
        lines.push(line(&mut finder));
        (lines, guard.calls)
    }

    /// The lines of [`two_lines_a_connect_and_a_line`] when the first pattern goes off with one
    /// error of `kind` at each connect, and the second pattern gives the name.
    fn off_with(kind: ErrorKind) -> (Lines, usize) {
        let line = |kinds: &[ErrorKind]| (Some("b".to_owned()), kinds.to_vec());
        (vec![line(&[kind]), line(&[]), line(&[kind])], 2)
    }

    #[test]
    fn the_first_pattern_decides() {
        let names = patterns(&["^x(.)", "^(a)", "^a(b)"]);
        let mut finder = NameFinder::default();
        let mut line = |text| finder.line(&aria(), &names, MatchKib::DEFAULT, text);
        assert_eq!(name(&line("ab")), Some("a"));
        // The first pattern matches and gives no name, so the second one does not run.
        let names = patterns(&["^(,)", "^,(b)"]);
        let found = NameFinder::default().line(&aria(), &names, MatchKib::DEFAULT, ",b");
        assert_eq!(found, Found::default());
    }

    #[test]
    fn a_slow_pattern_is_off_until_a_connect() {
        assert_eq!(
            two_lines_a_connect_and_a_line(End::Slow),
            off_with(ErrorKind::SlowRule)
        );
    }

    #[test]
    fn a_panic_turns_a_pattern_off() {
        assert_eq!(
            two_lines_a_connect_and_a_line(End::Panic),
            off_with(ErrorKind::Panicked)
        );
    }

    #[test]
    fn a_pattern_at_the_backtrack_limit_is_off() {
        assert_eq!(
            two_lines_a_connect_and_a_line(End::Backtrack(Duration::ZERO)),
            off_with(ErrorKind::SlowMatch)
        );
    }

    #[test]
    fn a_slow_match_at_the_backtrack_limit_gives_one_error() {
        assert_eq!(
            two_lines_a_connect_and_a_line(End::Backtrack(SLOWER)),
            off_with(ErrorKind::SlowMatch)
        );
    }

    #[test]
    fn a_stack_overflow_turns_a_pattern_off() {
        for took in [Duration::ZERO, SLOWER] {
            assert_eq!(
                two_lines_a_connect_and_a_line(End::Overflow(took)),
                off_with(ErrorKind::EngineError)
            );
        }
    }

    #[test]
    fn each_error_says_that_the_pattern_is_off() {
        for end in [
            End::Slow,
            End::Panic,
            End::Backtrack(SLOWER),
            End::Overflow(SLOWER),
        ] {
            let found = NameFinder::default().line_with(
                &mut Fake { end, calls: 0 },
                &aria(),
                &patterns(&["^(a)"]),
                MatchKib::DEFAULT,
                "a",
                NOW,
            );
            let [error] = found.errors.as_slice() else {
                panic!("one error: {:?}", found.errors);
            };
            assert!(error.text.contains("names.patterns[0]"), "{}", error.text);
            assert!(
                error.text.ends_with("off until the world connects again"),
                "{}",
                error.text
            );
        }
    }

    #[test]
    fn new_patterns_start_a_new_guard() {
        let mut finder = NameFinder::default();
        let mut guard = Fake {
            end: End::Slow,
            calls: 0,
        };
        let mut calls = Vec::new();
        let (old, new) = (patterns(&["^(a)"]), patterns(&["^(a)", "^(b)"]));
        for names in [&old, &old, &new, &new] {
            finder.line_with(&mut guard, &aria(), names, MatchKib::DEFAULT, "a", NOW);
            calls.push(guard.calls);
        }
        assert_eq!(calls, [1, 1, 2, 2]);
    }

    #[test]
    fn a_pattern_sees_match_kib() {
        let names = patterns(&["^(Bob)x*!"]);
        let eight = MatchKib::new(8).unwrap();
        let mut finder = NameFinder::default();
        // The line has `bytes` bytes, and its last one is the last one of the match.
        let mut line = |bytes: usize| {
            let text = format!("Bob{}!", "x".repeat(bytes - 4));
            name(&finder.line(&aria(), &names, eight, &text)).map(str::to_owned)
        };
        assert_eq!((line(8192), line(8193)), (Some("Bob".to_owned()), None));
    }
}
