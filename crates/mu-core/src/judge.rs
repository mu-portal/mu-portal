//! The judge of the lines of one world: the line rules in use with their state, and the pass that
//! gives the lines of the journal the streams of these rules.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Instant;

use mu_config::stream::Streams;
use ulid::Ulid;

use crate::event::Seq;
use crate::journal::{Fingerprint, Journal, JournalError, StreamsChange};
use crate::rules::{ErrorKind, Guard, Route, RuleInput, RuleState, Rules, Watch};
use crate::world::MatchKib;
use crate::world_name::WorldName;

/// A line of the journal whose streams change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MovedLine {
    /// The number of its event.
    pub seq: Seq,
    /// The streams that the journal has for it before the change.
    pub old: Streams,
    /// The streams that the journal has for it after the change.
    pub new: Streams,
}

/// Follows the changes of the streams of the lines in the journal.
pub trait StreamObserver: Send + Sync {
    /// The streams of `lines` of the world with the id `world` change. The call comes before the
    /// journal has the new streams, so no reader has them yet. If the journal then fails, the lines
    /// keep their old streams, and the same change can come again.
    fn on_moved(&self, world: Ulid, lines: &[MovedLine]);
}

/// For a portal with nothing that follows the streams.
impl StreamObserver for () {
    fn on_moved(&self, _: Ulid, _: &[MovedLine]) {}
}

/// The count of the events that a pass reads under one hold of the lock of the journal.
const PAGE: usize = 1000;

/// The line rules in use of one world, with their state.
#[derive(Clone, Debug, Default)]
pub(crate) struct Judge {
    rules: Rules,
    match_kib: MatchKib,
    state: RuleState,
}

impl Judge {
    /// A judge by `rules` before the first event of a world.
    pub(crate) fn new(rules: Rules, match_kib: MatchKib) -> Self {
        Self {
            rules,
            match_kib,
            state: RuleState::default(),
        }
    }

    /// Takes the next event of the world, as [`RuleState::take`] does.
    pub(crate) fn take(&mut self, input: RuleInput<'_>) -> Option<Route> {
        self.take_with(&mut Watch, input)
    }

    fn take_with(&mut self, guard: &mut impl Guard, input: RuleInput<'_>) -> Option<Route> {
        self.state
            .take_with(guard, &self.rules, input, self.match_kib)
    }

    /// The fingerprint of the rules.
    pub(crate) fn fingerprint(&self) -> Fingerprint {
        self.rules.fingerprint(self.match_kib)
    }

    /// Turns each rule on again.
    pub(crate) fn turn_on(&mut self) {
        self.state.turn_on();
    }

    /// Takes the rules of `next`, which have the same fingerprint. If the rules changed, each of
    /// them is on again, and the captures go on as [`RuleState::follow`] says.
    pub(crate) fn follow(&mut self, next: Self) {
        if !self.rules.same_tables(&next.rules) {
            self.state.follow(&self.rules, &next.rules);
        }
        self.rules = next.rules;
        self.match_kib = next.match_kib;
    }
}

/// What a pass over the lines of a world found.
#[derive(Debug)]
struct Pass {
    /// The judge after the last event.
    judge: Judge,
    /// Each line whose streams differ from the ones in the journal.
    lines: Vec<MovedLine>,
    /// The count of the lines that the rules judged.
    judged: u64,
    /// The kinds of the errors of each rule. The texts of the errors can hold text of a line.
    errors: BTreeMap<String, BTreeSet<ErrorKind>>,
}

/// Gives each event of `world` in `journal` to `judge`, in order. A rule that `guard` turns off
/// stays off to the end, and is on in the judge that the pass gives.
fn pass(
    guard: &mut impl Guard,
    journal: &dyn Journal,
    world: &WorldName,
    judge: Judge,
) -> Result<Pass, JournalError> {
    let mut pass = Pass {
        judge,
        lines: Vec::new(),
        judged: 0,
        errors: BTreeMap::new(),
    };
    let mut from = Seq(1);
    loop {
        let events = journal.read_world(world, from, PAGE)?;
        for event in &events {
            let Some(route) = pass.judge.take_with(guard, event.into()) else {
                continue;
            };
            pass.judged += 1;
            for error in route.errors {
                pass.errors
                    .entry(error.rule)
                    .or_default()
                    .insert(error.kind);
            }
            if route.streams != event.streams {
                pass.lines.push(MovedLine {
                    seq: event.seq,
                    old: event.streams.clone(),
                    new: route.streams,
                });
            }
        }
        match events.last() {
            Some(last) if events.len() == PAGE => from = last.seq.next(),
            _ => break,
        }
    }
    pass.judge.turn_on();
    Ok(pass)
}

/// Gives the lines of `world` in `journal` the streams of `rules`, and stores them with the
/// fingerprint of the rules. `observer` gets the lines whose streams change first. Gives the judge
/// that goes on with the next event of the world. With no `rules`, for a world that left the
/// configuration, each line that is not a reply gets the stream `main`.
///
/// The log gets one warning for each rule that failed. It does not hold the text of a line. Nothing
/// may append to the world before the end.
///
/// # Errors
///
/// The cause, if the journal cannot read or write. The streams then stay as they were.
pub(crate) async fn judge_older(
    journal: &Arc<dyn Journal>,
    observer: &Arc<dyn StreamObserver>,
    (world, id): (&WorldName, Ulid),
    rules: Option<(Rules, MatchKib)>,
) -> Result<Judge, String> {
    let start = Instant::now();
    let fingerprint = rules
        .as_ref()
        .map(|(rules, match_kib)| rules.fingerprint(*match_kib));
    let judge = rules.map_or_else(Judge::default, |(rules, match_kib)| {
        Judge::new(rules, match_kib)
    });
    let work = {
        let journal = Arc::clone(journal);
        let observer = Arc::clone(observer);
        let world = world.clone();
        move || {
            let mut pass = pass(&mut Watch, &*journal, &world, judge)?;
            let moved = std::mem::take(&mut pass.lines);
            if !moved.is_empty() {
                observer.on_moved(id, &moved);
            }
            let lines = moved.into_iter().map(|line| (line.seq, line.new));
            let change = StreamsChange {
                lines: lines.collect(),
                rules: fingerprint,
            };
            journal.set_streams(&world, &change)?;
            Ok((pass, change.lines.len()))
        }
    };
    let (pass, changed) = tokio::task::spawn_blocking(work)
        .await
        // The text of a panic can hold a part of a line, so the cause does not have it.
        .map_err(|_| "a panic of the server ended it".to_owned())?
        .map_err(|error: JournalError| error.cause())?;
    for (rule, kinds) in &pass.errors {
        let kinds: Vec<&str> = kinds.iter().map(|kind| kind.name()).collect();
        tracing::warn!(
            mu.world.name = %world,
            mu.world.id = %id,
            "the rule {rule} failed on lines that the journal of {world} holds already: {}",
            kinds.join(", "),
        );
    }
    if pass.judged > 0 {
        tracing::info!(
            mu.world.name = %world,
            mu.world.id = %id,
            "judged {} older lines by the line rules in use in {} ms, and {changed} of them have other streams",
            pass.judged,
            start.elapsed().as_millis(),
        );
    }
    Ok(pass.judge)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use mu_config::stream::Streams;
    use proptest::prelude::*;

    use super::*;
    use crate::event::{Event, EventKind, NewEvent, Source};
    use crate::journal::{DEFAULT_CAPACITY, MemoryJournal};
    use crate::metadata::Metadata;
    use crate::rules::tests::{Act, Fake, SLOWER, rules};

    fn world() -> WorldName {
        "alpha/aria".parse().expect("a name")
    }

    /// An event that a test puts in a journal.
    #[derive(Clone, Copy, Debug)]
    enum Put {
        Line(&'static str),
        /// A line that answers a command of mu.
        Reply(&'static str),
        Connected,
        Disconnected,
        /// A line that the player sent.
        Sent(&'static str),
    }

    fn append(journal: &MemoryJournal, put: Put, streams: Streams) -> Event {
        let (kind, source, text, metadata) = match put {
            Put::Line(text) => (EventKind::Line, Source::Game, text, Metadata::default()),
            Put::Reply(text) => (
                EventKind::Line,
                Source::Game,
                text,
                Metadata::player_names(),
            ),
            Put::Connected => (
                EventKind::Connected,
                Source::System,
                "connected",
                Metadata::default(),
            ),
            Put::Disconnected => (
                EventKind::Disconnected,
                Source::System,
                "closed",
                Metadata::default(),
            ),
            Put::Sent(text) => (EventKind::Input, Source::Player, text, Metadata::default()),
        };
        let event = NewEvent {
            world: world(),
            kind,
            source,
            text: text.to_owned(),
            depth: 0,
            metadata,
            streams,
            ways: mu_config::Ways::NONE,
        };
        journal.append(&event).expect("an append")
    }

    fn journal_of(puts: impl IntoIterator<Item = Put>) -> MemoryJournal {
        let journal = MemoryJournal::new(DEFAULT_CAPACITY).expect("a journal");
        for put in puts {
            append(&journal, put, Streams::main());
        }
        journal
    }

    fn judge(rules: &Rules) -> Judge {
        Judge::new(rules.clone(), MatchKib::DEFAULT)
    }

    /// Stores the streams that a pass by `rules` gives, and gives the pass with the lines that it
    /// moved.
    fn stored(guard: &mut Fake, journal: &MemoryJournal, rules: &Rules) -> Pass {
        let pass = pass(guard, journal, &world(), judge(rules)).expect("a pass");
        let change = StreamsChange {
            lines: pass
                .lines
                .iter()
                .map(|line| (line.seq, line.new.clone()))
                .collect(),
            rules: Some(rules.fingerprint(MatchKib::DEFAULT)),
        };
        journal.set_streams(&world(), &change).expect("a change");
        pass
    }

    /// The streams of each event of the journal.
    fn streams(journal: &MemoryJournal) -> Vec<String> {
        journal
            .read_world(&world(), Seq(1), usize::MAX)
            .expect("a read")
            .iter()
            .map(|event| event.streams.to_string())
            .collect()
    }

    fn slow() -> Rules {
        rules(&[("slow", "pattern = '^a'\nstream = 'slow'")])
    }

    /// A guard whose second match of the rule `slow` is slow.
    fn slow_at_the_second() -> Fake {
        Fake::plan(&[("slow", &[Act::Took(Duration::ZERO), Act::Took(SLOWER)])])
    }

    #[test]
    fn a_slow_match_in_older_lines() {
        let journal = journal_of([Put::Line("a1"), Put::Line("a2"), Put::Line("a3")]);
        let mut pass = stored(&mut slow_at_the_second(), &journal, &slow());
        assert_eq!(streams(&journal), ["slow", "slow", "main"]);
        let next = pass
            .judge
            .take_with(&mut Fake::default(), RuleInput::Line("a4"))
            .expect("a route");
        assert_eq!(next.streams.to_string(), "slow");
    }

    #[test]
    fn a_connect_after_a_slow_match_in_older_lines() {
        let journal = journal_of([
            Put::Line("a1"),
            Put::Line("a2"),
            Put::Disconnected,
            Put::Connected,
            Put::Line("a3"),
        ]);
        let pass = stored(&mut slow_at_the_second(), &journal, &slow());
        assert_eq!(streams(&journal)[4], "main");
        assert_eq!(
            pass.errors,
            BTreeMap::from([("slow".to_owned(), BTreeSet::from([ErrorKind::SlowRule]))])
        );
    }

    #[test]
    fn a_pass_moves_only_the_lines_that_change() {
        let journal = journal_of([Put::Line("a page"), Put::Line("a beep")]);
        let page = "pattern = 'page'\nstream = 'pages'";
        let beep = "pattern = 'beep'\nstream = 'beeps'";
        stored(&mut Fake::default(), &journal, &rules(&[("page", page)]));
        let both = rules(&[("page", page), ("beep", beep)]);
        let pass = stored(&mut Fake::default(), &journal, &both);
        let seqs: Vec<Seq> = pass.lines.iter().map(|line| line.seq).collect();
        assert_eq!(seqs, [Seq(2)]);
        assert_eq!(streams(&journal), ["pages", "beeps"]);
    }

    #[test]
    fn a_pass_at_the_edges_of_a_page() {
        for count in [PAGE - 1, PAGE, PAGE + 1] {
            let journal = journal_of(std::iter::repeat_n(Put::Line("a"), count));
            stored(&mut Fake::default(), &journal, &slow());
            assert_eq!(streams(&journal), vec!["slow"; count], "{count} lines");
        }
    }

    #[test]
    fn a_connect_with_no_disconnect_ends_the_capture() {
        let who = rules(&[("who", "pattern = '^WHO'\nuntil = '^End'\nstream = 'who'")]);
        let journal = journal_of([
            Put::Connected,
            Put::Line("WHO"),
            Put::Connected,
            Put::Line("b"),
        ]);
        stored(&mut Fake::default(), &journal, &who);
        assert_eq!(streams(&journal), ["main", "who", "main", "main"]);
    }

    #[test]
    fn a_capture_of_the_login_screen_goes_on_after_the_connect() {
        let who = rules(&[("who", "pattern = '^WHO'\nuntil = '^End'\nstream = 'who'")]);
        let journal = journal_of([
            Put::Disconnected,
            Put::Line("WHO"),
            Put::Connected,
            Put::Line("b"),
        ]);
        stored(&mut Fake::default(), &journal, &who);
        assert_eq!(streams(&journal), ["main", "who", "main", "who"]);
    }

    fn put() -> impl Strategy<Value = Put> {
        let text = prop::sample::select(vec!["WHO", "End", "#a", "#b", "b"]);
        prop_oneof![
            8 => text.clone().prop_map(Put::Line),
            1 => text.clone().prop_map(Put::Reply),
            1 => text.prop_map(Put::Sent),
            1 => Just(Put::Connected),
            1 => Just(Put::Disconnected),
        ]
    }

    /// Gives `judge` the event `put` as the session does, and appends it to `journal`.
    fn live(judge: &mut Judge, journal: &MemoryJournal, put: Put) {
        let input = match put {
            Put::Line(text) => RuleInput::Line(text),
            Put::Connected => RuleInput::Connected,
            Put::Disconnected => RuleInput::Disconnected,
            Put::Reply(_) | Put::Sent(_) => RuleInput::Other,
        };
        let route = judge.take_with(&mut Fake::default(), input);
        append(
            journal,
            put,
            route.map_or_else(Streams::main, |route| route.streams),
        );
    }

    proptest! {
        /// A world that always had the rules `new`, and a world that got them between two events,
        /// have the same streams.
        #[test]
        fn a_pass_gives_the_streams_of_the_live_lines(
            before in prop::collection::vec(put(), 0..30),
            after in prop::collection::vec(put(), 0..10),
        ) {
            let old = rules(&[("who", "pattern = '^WHO'\nuntil = '^#'\nstream = 'old'")]);
            let new = rules(&[
                ("who", "pattern = '^WHO'\nuntil = '^End'\nstream = 'who'\nlines = 4"),
                ("chan", "pattern = '^#(.)'\nstream = 'chan-$1'"),
            ]);
            let always = journal_of([]);
            let mut always_judge = judge(&new);
            let changed = journal_of([]);
            let mut changed_judge = judge(&old);
            for put in &before {
                live(&mut always_judge, &always, *put);
                live(&mut changed_judge, &changed, *put);
            }
            changed_judge = stored(&mut Fake::default(), &changed, &new).judge;
            for put in &after {
                live(&mut always_judge, &always, *put);
                live(&mut changed_judge, &changed, *put);
            }
            prop_assert_eq!(streams(&changed), streams(&always));
        }
    }
}
