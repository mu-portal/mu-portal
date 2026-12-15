//! The contract of [`Journal`]: the behavior that every implementation must have.
//!
//! An implementation runs the contract with [`journal_contract!`](crate::journal_contract),
//! which takes a function that makes a fresh, empty journal. The contract needs the feature
//! `contract` of this crate, and the crate that runs it needs `proptest`.
#![expect(
    clippy::missing_panics_doc,
    reason = "each function of the contract panics when its journal breaks the contract"
)]

use std::num::NonZeroUsize;
use std::sync::Arc;

use mu_config::stream::Streams;
use proptest::prelude::*;
use proptest::test_runner::TestRunner;

use super::{Journal, Subscription};
use crate::error::PortalError;
use crate::event::{Event, EventKind, NewEvent, Seq, Source};
use crate::id::WorldId;

/// A function that makes a fresh, empty journal.
pub type Make<'a> = &'a dyn Fn() -> Arc<dyn Journal>;

/// Runs the contract of [`Journal`] on the journals that `$make` makes. `$make` is a function
/// with no argument that gives an `Arc<dyn Journal>`.
#[macro_export]
macro_rules! journal_contract {
    ($make:expr) => {
        $crate::journal_contract!(
            @each $make,
            sequence_has_no_gap,
            ids_sort_in_the_order_of_seq,
            read_pages,
            a_read_of_one_world,
            a_read_of_one_world_in_pages,
            a_read_past_the_last_number,
            live_meets_the_backlog,
            resume_has_no_gap_for_any_cut,
            subscribe_from_the_middle,
            subscribe_from_zero,
            subscribe_from_the_next_number,
            subscribe_past_end,
            streams_never_skip,
            journal_id_is_stable,
            a_read_under_the_new_id,
            the_old_id_starts_again,
            an_id_with_events_is_refused,
            a_world_with_no_event_into_an_id_with_events_is_refused,
            an_append_under_the_new_id_after_a_rename,
            a_world_with_no_event_renames
        );
    };
    (@each $make:expr, $($name:ident),+) => {
        $(
            #[test]
            fn $name() {
                $crate::journal::contract::$name(&$make);
            }
        )+
    };
}

/// An event of `world` with `text`.
#[must_use]
pub fn new_event(world: &str, text: &str) -> NewEvent {
    NewEvent {
        world: world.parse::<WorldId>().unwrap(),
        kind: EventKind::Line,
        source: Source::Game,
        text: text.to_owned(),
        depth: 0,
        streams: Streams::main(),
    }
}

fn alpha() -> WorldId {
    "alpha/aria".parse().unwrap()
}

/// A journal with `count` events of `alpha/aria`.
fn journal_of(make: Make<'_>, count: u64) -> Arc<dyn Journal> {
    let journal = make();
    for i in 1..=count {
        journal
            .append(&new_event("alpha/aria", &i.to_string()))
            .unwrap();
    }
    journal
}

fn seqs(events: &[Event]) -> Vec<u64> {
    events.iter().map(|event| event.seq.0).collect()
}

/// Every event that is ready now, as sequence numbers.
fn ready(subscription: &mut Subscription) -> Vec<u64> {
    std::iter::from_fn(|| subscription.try_next())
        .map(|item| item.expect("no error").seq.0)
        .collect()
}

/// The journal id stays the same across appends and reads, and two journals have two ids.
pub fn journal_id_is_stable(make: Make<'_>) {
    let journal = make();
    let id = journal.journal_id();
    journal.append(&new_event("alpha/aria", "one")).unwrap();
    journal.read(Seq(1), 10).unwrap();
    assert_eq!(journal.journal_id(), id);
    assert_ne!(make().journal_id(), id);
}

/// The numbers start at 1 and grow by 1, across worlds.
pub fn sequence_has_no_gap(make: Make<'_>) {
    let journal = make();
    let numbers: Vec<u64> = (0..10)
        .map(|i| {
            let world = if i % 2 == 0 {
                "alpha/aria"
            } else {
                "beta/bryn"
            };
            journal.append(&new_event(world, "x")).unwrap().seq.0
        })
        .collect();
    assert_eq!(numbers, (1..=10).collect::<Vec<_>>());
    assert_eq!(journal.last(), Seq(10));
}

/// The ids are unique and sort as the numbers do.
pub fn ids_sort_in_the_order_of_seq(make: Make<'_>) {
    let journal = journal_of(make, 300);
    let events = journal.read(Seq(1), 1000).unwrap().events;
    assert_eq!(events.len(), 300);
    assert!(events.windows(2).all(|pair| pair[0].id < pair[1].id));
}

/// A read starts at its number, gives at most `limit` events and reports the bounds.
pub fn read_pages(make: Make<'_>) {
    let journal = journal_of(make, 6);
    for (from, limit, expected) in [
        (0, 10, vec![1, 2, 3, 4, 5, 6]),
        (1, 10, vec![1, 2, 3, 4, 5, 6]),
        (4, 10, vec![4, 5, 6]),
        (1, 2, vec![1, 2]),
        (3, 2, vec![3, 4]),
        (7, 10, vec![]),
        (9, 10, vec![]),
    ] {
        let page = journal.read(Seq(from), limit).unwrap();
        assert_eq!(seqs(&page.events), expected, "from {from}, limit {limit}");
        assert_eq!((page.first, page.last), (Seq(1), Seq(6)));
    }
    let empty = make().read(Seq(1), 10).unwrap();
    assert_eq!(
        (empty.events.len(), empty.first, empty.last),
        (0, Seq(0), Seq(0))
    );
}

/// A read of one world holds only its events, in order.
pub fn a_read_of_one_world(make: Make<'_>) {
    let journal = make();
    for (world, text) in [
        ("alpha/aria", "a1"),
        ("beta/bryn", "b1"),
        ("alpha/aria", "a2"),
        ("beta/bryn", "b2"),
    ] {
        journal.append(&new_event(world, text)).unwrap();
    }
    let events = journal.read_world(&alpha(), Seq(1), 10).unwrap();
    let got: Vec<(u64, &str)> = events
        .iter()
        .map(|event| (event.seq.0, event.text.as_str()))
        .collect();
    assert_eq!(got, [(1, "a1"), (3, "a2")]);
}

/// A read of one world gives at most `limit` events, and the next read goes on.
pub fn a_read_of_one_world_in_pages(make: Make<'_>) {
    let journal = make();
    for i in 0..10 {
        let world = if i % 2 == 0 {
            "alpha/aria"
        } else {
            "beta/bryn"
        };
        journal.append(&new_event(world, "x")).unwrap();
    }
    let first = journal.read_world(&alpha(), Seq(1), 2).unwrap();
    assert_eq!(seqs(&first), [1, 3]);
    let next = first.last().unwrap().seq.next();
    let second = journal.read_world(&alpha(), next, 2).unwrap();
    assert_eq!(seqs(&second), [5, 7]);
}

/// The world and the text of each event.
fn texts(events: &[Event]) -> Vec<(String, &str)> {
    events
        .iter()
        .map(|event| (event.world.to_string(), event.text.as_str()))
        .collect()
}

/// The world and the text of each event of `world` in `journal`.
fn texts_of(journal: &dyn Journal, world: &str) -> Vec<(String, String)> {
    let events = journal
        .read_world(&world.parse().unwrap(), Seq(1), 10)
        .unwrap();
    texts(&events)
        .into_iter()
        .map(|(world, text)| (world, text.to_owned()))
        .collect()
}

fn pair(world: &str, text: &str) -> (String, String) {
    (world.to_owned(), text.to_owned())
}

fn rename(journal: &dyn Journal, old: &str, new: &str) -> Result<(), super::JournalError> {
    journal.rename_world(&old.parse().unwrap(), &new.parse().unwrap())
}

/// After a rename, a read under the new id gives the events with their numbers, and a read
/// under the old id gives none.
pub fn a_read_under_the_new_id(make: Make<'_>) {
    let journal = make();
    journal.append(&new_event("alpha/aria", "a1")).unwrap();
    journal.append(&new_event("beta/bryn", "b1")).unwrap();
    rename(&*journal, "alpha/aria", "gamma/gil").unwrap();
    let renamed = journal
        .read_world(&"gamma/gil".parse().unwrap(), Seq(1), 10)
        .unwrap();
    assert_eq!(seqs(&renamed), [1]);
    assert_eq!(texts(&renamed), [("gamma/gil".to_owned(), "a1")]);
    assert_eq!(texts_of(&*journal, "alpha/aria"), []);
    assert_eq!(
        texts(&journal.read(Seq(1), 10).unwrap().events),
        [
            ("gamma/gil".to_owned(), "a1"),
            ("beta/bryn".to_owned(), "b1")
        ]
    );
}

/// An event that the journal records for the old id after a rename belongs to another world.
pub fn the_old_id_starts_again(make: Make<'_>) {
    let journal = make();
    journal.append(&new_event("alpha/aria", "a1")).unwrap();
    rename(&*journal, "alpha/aria", "gamma/gil").unwrap();
    journal.append(&new_event("alpha/aria", "a2")).unwrap();
    assert_eq!(
        texts_of(&*journal, "alpha/aria"),
        [pair("alpha/aria", "a2")]
    );
    assert_eq!(texts_of(&*journal, "gamma/gil"), [pair("gamma/gil", "a1")]);
}

/// A rename to an id with events fails and changes nothing.
pub fn an_id_with_events_is_refused(make: Make<'_>) {
    let journal = make();
    journal.append(&new_event("alpha/aria", "a1")).unwrap();
    journal.append(&new_event("beta/bryn", "b1")).unwrap();
    let error = rename(&*journal, "alpha/aria", "beta/bryn").unwrap_err();
    assert!(
        matches!(error, super::JournalError::WorldHasEvents(_)),
        "{error}"
    );
    assert_eq!(
        texts_of(&*journal, "alpha/aria"),
        [pair("alpha/aria", "a1")]
    );
}

/// A rename of a world with no event to an id with events fails too.
pub fn a_world_with_no_event_into_an_id_with_events_is_refused(make: Make<'_>) {
    let journal = make();
    journal.append(&new_event("beta/bryn", "b1")).unwrap();
    let error = rename(&*journal, "alpha/aria", "beta/bryn").unwrap_err();
    assert!(
        matches!(error, super::JournalError::WorldHasEvents(_)),
        "{error}"
    );
    assert_eq!(texts_of(&*journal, "beta/bryn"), [pair("beta/bryn", "b1")]);
}

/// An event that the journal records for the new id after a rename joins the renamed events.
pub fn an_append_under_the_new_id_after_a_rename(make: Make<'_>) {
    let journal = make();
    journal.append(&new_event("alpha/aria", "a1")).unwrap();
    rename(&*journal, "alpha/aria", "gamma/gil").unwrap();
    journal.append(&new_event("gamma/gil", "a2")).unwrap();
    assert_eq!(
        texts_of(&*journal, "gamma/gil"),
        [pair("gamma/gil", "a1"), pair("gamma/gil", "a2")]
    );
}

/// A rename of a world with no event succeeds and changes nothing.
pub fn a_world_with_no_event_renames(make: Make<'_>) {
    let journal = make();
    journal.append(&new_event("beta/bryn", "b1")).unwrap();
    rename(&*journal, "alpha/aria", "gamma/gil").unwrap();
    assert_eq!(
        texts(&journal.read(Seq(1), 10).unwrap().events),
        [("beta/bryn".to_owned(), "b1")]
    );
}

/// A read past the last number gives no event.
pub fn a_read_past_the_last_number(make: Make<'_>) {
    let journal = journal_of(make, 6);
    assert_eq!(
        seqs(&journal.read(Seq(9), 10).unwrap().events),
        Vec::<u64>::new()
    );
    assert_eq!(
        seqs(&journal.read_world(&alpha(), Seq(9), 10).unwrap()),
        Vec::<u64>::new()
    );
}

/// A subscriber that opens while events go in gets each event once, with no gap. The journal
/// under test must have a live channel of at least 500 events, because this test reads after the
/// last append.
pub fn live_meets_the_backlog(make: Make<'_>) {
    const TOTAL: u64 = 500;
    let journal = make();
    let mut subscriptions = Vec::new();
    std::thread::scope(|scope| {
        let writer = scope.spawn(|| {
            for i in 0..TOTAL {
                journal
                    .append(&new_event("alpha/aria", &i.to_string()))
                    .unwrap();
            }
        });
        while subscriptions.len() < 64 && !writer.is_finished() {
            subscriptions.push(Subscription::open(&journal, Seq(1)).unwrap());
            std::thread::yield_now();
        }
    });
    // The writer can finish first. A subscription after the end still reads the backlog.
    subscriptions.push(Subscription::open(&journal, Seq(1)).unwrap());
    for mut subscription in subscriptions {
        assert_eq!(ready(&mut subscription), (1..=TOTAL).collect::<Vec<_>>());
    }
}

/// A subscriber that resumes from the number after its last event misses nothing.
pub fn resume_has_no_gap_for_any_cut(make: Make<'_>) {
    let mut runner = TestRunner::default();
    runner
        .run(&(0_u64..60, 0_u64..60, 0_u64..10), |(total, cut, later)| {
            let cut = cut.min(total);
            let journal = journal_of(make, total);
            let mut first = Subscription::open(&journal, Seq(1)).unwrap();
            let mut seen: Vec<u64> = ready(&mut first)
                .into_iter()
                .take(usize::try_from(cut).unwrap())
                .collect();
            drop(first);
            for i in 0..later {
                journal
                    .append(&new_event("beta/bryn", &i.to_string()))
                    .unwrap();
            }
            let from = Seq(seen.last().copied().unwrap_or(0) + 1);
            let mut second = Subscription::open(&journal, from).unwrap();
            seen.extend(ready(&mut second));
            prop_assert_eq!(seen, (1..=total + later).collect::<Vec<_>>());
            Ok(())
        })
        .unwrap();
}

/// A subscription from the middle sends the backlog, then each new event.
pub fn subscribe_from_the_middle(make: Make<'_>) {
    let journal = journal_of(make, 6);
    let mut subscription = Subscription::open(&journal, Seq(4)).unwrap();
    assert_eq!(subscription.last(), Seq(6));
    assert_eq!(subscription.first(), Seq(1));
    assert_eq!(ready(&mut subscription), [4, 5, 6]);
    journal.append(&new_event("alpha/aria", "7")).unwrap();
    assert_eq!(ready(&mut subscription), [7]);
    assert_eq!(subscription.last(), Seq(6));
}

/// 0 means the first event.
pub fn subscribe_from_zero(make: Make<'_>) {
    let journal = journal_of(make, 6);
    let mut subscription = Subscription::open(&journal, Seq(0)).unwrap();
    assert_eq!(ready(&mut subscription), [1, 2, 3, 4, 5, 6]);
}

/// The next number gives no backlog and then the next event.
pub fn subscribe_from_the_next_number(make: Make<'_>) {
    let journal = journal_of(make, 6);
    let mut subscription = Subscription::open(&journal, Seq(7)).unwrap();
    assert_eq!(subscription.last(), Seq(6));
    assert_eq!(ready(&mut subscription), Vec::<u64>::new());
    journal.append(&new_event("alpha/aria", "7")).unwrap();
    assert_eq!(ready(&mut subscription), [7]);
}

/// A number past the next one fails, and the error carries the bounds.
pub fn subscribe_past_end(make: Make<'_>) {
    let journal = journal_of(make, 6);
    let error = Subscription::open(&journal, Seq(8)).unwrap_err();
    assert_eq!(
        error,
        PortalError::PastEnd {
            from: Seq(8),
            first: Seq(1),
            last: Seq(6),
        }
    );
}

/// A step of the property test of [`streams_never_skip_with`].
#[derive(Clone, Copy, Debug)]
pub enum Op {
    /// An append.
    Append,
    /// A subscription from this number.
    Open(u64),
    /// One read of the subscription at this place, modulo the count of subscriptions.
    Step(usize),
}

/// The steps of the property test.
pub fn operations() -> impl Strategy<Value = Vec<Op>> {
    prop::collection::vec(
        prop_oneof![
            Just(Op::Append),
            (0_u64..40).prop_map(Op::Open),
            (0_usize..8).prop_map(Op::Step),
        ],
        0..120,
    )
}

/// After its first event, a stream gives each next number, or it ends with an error.
pub fn streams_never_skip(make: Make<'_>) {
    let mut runner = TestRunner::default();
    runner
        .run(&operations(), |operations| {
            streams_never_skip_with(make, NonZeroUsize::new(256).unwrap(), &operations);
            Ok(())
        })
        .unwrap();
}

/// One subscription of [`streams_never_skip_with`].
struct Watch {
    from: u64,
    subscription: Subscription,
    seen: Vec<u64>,
    ended: bool,
}

impl Watch {
    fn step(&mut self) {
        if self.ended {
            return;
        }
        match self.subscription.try_next() {
            Some(Ok(event)) => self.seen.push(event.seq.0),
            Some(Err(_)) => self.ended = true,
            None => {}
        }
    }
}

/// Runs `operations` on a journal from `make`, with `page` events in each read of a backlog.
/// Each subscription must give consecutive numbers from its first one, and it must end in an
/// error or hold every event up to the last.
pub fn streams_never_skip_with(make: Make<'_>, page: NonZeroUsize, operations: &[Op]) {
    let journal = make();
    let mut watches: Vec<Watch> = Vec::new();
    for operation in operations {
        match *operation {
            Op::Append => {
                journal.append(&new_event("alpha/aria", "x")).unwrap();
            }
            Op::Open(from) => match Subscription::open_paged(&journal, Seq(from), page) {
                Ok(subscription) => watches.push(Watch {
                    from: from.max(1),
                    subscription,
                    seen: Vec::new(),
                    ended: false,
                }),
                Err(error) => {
                    assert!(matches!(error, PortalError::PastEnd { .. }), "{error}");
                    assert!(from > journal.last().0 + 1);
                }
            },
            Op::Step(place) => {
                if !watches.is_empty() {
                    let place = place % watches.len();
                    watches[place].step();
                }
            }
        }
    }
    let last = journal.last().0;
    for watch in &mut watches {
        while !watch.ended
            && watch
                .subscription
                .try_next()
                .map(|item| match item {
                    Ok(event) => watch.seen.push(event.seq.0),
                    Err(_) => watch.ended = true,
                })
                .is_some()
        {}
        assert!(
            watch.seen.windows(2).all(|pair| pair[1] == pair[0] + 1),
            "a gap in {:?}",
            watch.seen
        );
        if let Some(&first) = watch.seen.first() {
            assert!(first >= watch.from, "{first} before {}", watch.from);
        }
        if !watch.ended {
            match watch.seen.last() {
                Some(&seen) => assert_eq!(seen, last),
                None => assert!(watch.from > last),
            }
        }
    }
}
