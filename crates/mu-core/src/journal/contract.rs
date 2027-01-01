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

use mu_config::Ways;
use mu_config::ansi::plain;
use mu_config::matching::Query;
use mu_config::stream::{StreamName, Streams};
use proptest::prelude::*;
use proptest::test_runner::TestRunner;
use ulid::Ulid;

use super::{
    Fingerprint, Journal, JournalError, Judged, LineKinds, SearchPage, SearchRequest, SearchStart,
    StreamsChange, Subscription, search_dropping,
};
use crate::error::PortalError;
use crate::event::{Event, EventKind, NewEvent, Seq, Source};
use crate::ic::Limits;
use crate::metadata::Metadata;
use crate::rules::{IcSettings, drop_test_within};
use crate::world::{Ic, IcFields};
use crate::world_name::WorldName;

/// A function that makes a fresh, empty journal.
pub type Make<'a> = &'a dyn Fn() -> Arc<dyn Journal>;

/// Runs the contract of [`Journal`] on the journals that `$make` makes. `$make` is a function
/// with no argument that gives an `Arc<dyn Journal>`.
///
/// The property tests run with the default configuration of proptest, or with the one after
/// `proptest:`. Each of their cases makes a new journal and appends to it, so a journal that writes
/// to a disk asks for fewer cases.
#[macro_export]
macro_rules! journal_contract {
    ($make:expr) => {
        $crate::journal_contract!($make, proptest: ::proptest::test_runner::Config::default());
    };
    ($make:expr, proptest: $config:expr) => {
        $crate::journal_contract!(
            @properties $make, $config,
            resume_has_no_gap_for_any_cut,
            streams_never_skip,
            a_search_gives_what_the_match_rule_gives
        );
        $crate::journal_contract!(
            @each $make,
            sequence_has_no_gap,
            ids_sort_in_the_order_of_seq,
            read_pages,
            a_read_of_one_world,
            a_read_of_one_world_in_pages,
            a_read_past_the_last_number,
            live_meets_the_backlog,
            subscribe_from_the_middle,
            subscribe_from_zero,
            subscribe_from_the_next_number,
            subscribe_past_end,
            journal_id_is_stable,
            a_read_under_the_new_id,
            the_old_id_starts_again,
            an_id_with_events_is_refused,
            a_world_with_no_event_into_a_name_with_events_is_refused,
            an_append_under_the_new_name_after_a_rename,
            a_world_with_no_event_renames,
            the_same_name_gives_the_same_id,
            two_names_give_two_ids,
            the_first_event_stores_the_id_of_the_load,
            the_names_by_their_ids,
            a_rename_keeps_the_id,
            a_rename_takes_the_name_of_a_world_with_no_event,
            an_event_holds_the_id_of_its_world,
            a_renamed_event_keeps_the_id_of_its_world,
            a_rename_to_the_same_name_keeps_the_id,
            a_search_stops_at_its_step,
            a_search_changes_no_event,
            a_search_reads_one_world_or_each_world,
            a_search_filters_the_kinds,
            a_search_for_typed_texts_reads_only_typed_texts,
            a_search_with_no_kind_reads_no_typed_text,
            a_search_for_typed_texts_with_a_query,
            a_search_for_other_events_with_a_query,
            a_search_reads_before_and_after_a_number,
            a_search_reads_the_text_with_no_color,
            the_pages_of_a_search_give_each_line_one_time,
            a_search_that_ends_at_its_step,
            a_search_reads_each_character_as_itself,
            a_search_for_ic_lines_reads_only_main,
            a_line_of_another_stream_counts_as_examined,
            a_search_asks_the_drop_test_for_each_line_of_main,
            a_dropped_line_counts_as_examined,
            a_drop_test_with_a_query,
            a_small_limit_reads_on_through_dropped_lines,
            a_stop_names_the_last_judged_line,
            a_match_outside_the_lock,
            a_search_for_every_event,
            a_window_has_a_limit,
            the_journal_keeps_no_way,
            each_read_gives_the_same_streams,
            a_change_of_the_streams_reaches_each_read,
            a_change_of_the_streams_gives_a_version,
            a_world_with_no_rules_has_only_main
        );
    };
    (@properties $make:expr, $config:expr, $($name:ident),+) => {
        $(
            #[test]
            fn $name() {
                $crate::journal::contract::$name(&$make, $config);
            }
        )+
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
        world: world.parse::<WorldName>().unwrap(),
        kind: EventKind::Line,
        source: Source::Game,
        text: text.to_owned(),
        depth: 0,
        metadata: Metadata::default(),
        streams: Streams::main(),
        ways: Ways::NONE,
    }
}

fn alpha() -> WorldName {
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

/// After a rename, a read under the new name gives the events with their numbers, and a read
/// under the old name gives none.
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

/// An event that the journal records for the old name after a rename belongs to another world.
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

/// A rename to a name with events fails and changes nothing.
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

/// A rename of a world with no event to a name with events fails too.
pub fn a_world_with_no_event_into_a_name_with_events_is_refused(make: Make<'_>) {
    let journal = make();
    journal.append(&new_event("beta/bryn", "b1")).unwrap();
    let error = rename(&*journal, "alpha/aria", "beta/bryn").unwrap_err();
    assert!(
        matches!(error, super::JournalError::WorldHasEvents(_)),
        "{error}"
    );
    assert_eq!(texts_of(&*journal, "beta/bryn"), [pair("beta/bryn", "b1")]);
}

/// An event that the journal records for the new name after a rename joins the renamed events.
pub fn an_append_under_the_new_name_after_a_rename(make: Make<'_>) {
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

/// A second question for the id of a name gives the id of the first one.
pub fn the_same_name_gives_the_same_id(make: Make<'_>) {
    let journal = make();
    let id = journal.world_id(&alpha()).unwrap();
    assert_eq!(journal.world_id(&alpha()).unwrap(), id);
}

/// Two names have two ids.
pub fn two_names_give_two_ids(make: Make<'_>) {
    let journal = make();
    let aria = journal.world_id(&alpha()).unwrap();
    let bryn = journal.world_id(&"beta/bryn".parse().unwrap()).unwrap();
    assert_ne!(aria, bryn);
}

/// The first event of a world makes no second id for it.
pub fn the_first_event_stores_the_id_of_the_load(make: Make<'_>) {
    let journal = make();
    let id = journal.world_id(&alpha()).unwrap();
    journal.append(&new_event("alpha/aria", "a1")).unwrap();
    assert_eq!(journal.world_id(&alpha()).unwrap(), id);
    assert_eq!(journal.worlds().unwrap(), [(id, alpha())].into());
}

/// The journal gives each name by its id: the name of a world with no event, and the name of
/// a world whose first event came with no question for its id.
pub fn the_names_by_their_ids(make: Make<'_>) {
    let journal = make();
    assert_eq!(journal.worlds().unwrap(), [].into());
    let aria = journal.world_id(&alpha()).unwrap();
    journal.append(&new_event("beta/bryn", "b1")).unwrap();
    let bryn = journal.world_id(&"beta/bryn".parse().unwrap()).unwrap();
    assert_eq!(
        journal.worlds().unwrap(),
        [(aria, alpha()), (bryn, "beta/bryn".parse().unwrap())].into()
    );
}

/// A renamed world has the id that it had under its old name, and the old name has none.
pub fn a_rename_keeps_the_id(make: Make<'_>) {
    let journal = make();
    let gil: WorldName = "gamma/gil".parse().unwrap();
    let id = journal.world_id(&alpha()).unwrap();
    journal.append(&new_event("alpha/aria", "a1")).unwrap();
    rename(&*journal, "alpha/aria", "gamma/gil").unwrap();
    assert_eq!(journal.worlds().unwrap(), [(id, gil.clone())].into());
    assert_eq!(journal.world_id(&gil).unwrap(), id);
}

/// A rename takes the name of a world that has an id and no event. The id of that world goes,
/// and the events of the renamed world read under the new name.
pub fn a_rename_takes_the_name_of_a_world_with_no_event(make: Make<'_>) {
    let journal = make();
    let bryn: WorldName = "beta/bryn".parse().unwrap();
    let id = journal.world_id(&alpha()).unwrap();
    journal.append(&new_event("alpha/aria", "a1")).unwrap();
    let removed = journal.world_id(&bryn).unwrap();
    rename(&*journal, "alpha/aria", "beta/bryn").unwrap();
    assert_eq!(journal.worlds().unwrap(), [(id, bryn.clone())].into());
    assert_ne!(journal.world_id(&bryn).unwrap(), removed);
    assert_eq!(texts_of(&*journal, "beta/bryn"), [pair("beta/bryn", "a1")]);
    assert_eq!(texts_of(&*journal, "alpha/aria"), []);
}

/// The id of the world that each event of `events` holds.
fn world_ids(events: &[Event]) -> Vec<Option<Ulid>> {
    events.iter().map(|event| event.world_id).collect()
}

/// Every event of `subscription` that is ready now.
fn ready_events(subscription: &mut Subscription) -> Vec<Event> {
    std::iter::from_fn(|| subscription.try_next())
        .map(|item| item.expect("no error"))
        .collect()
}

/// An event holds the id of its world: the event that an append gives, the live event, and the
/// same event from each read, from the backlog of a subscription and from a search.
pub fn an_event_holds_the_id_of_its_world(make: Make<'_>) {
    let journal = make();
    let bryn: WorldName = "beta/bryn".parse().unwrap();
    // The first world gets its id at a question, and the second one at its first event.
    let aria_id = journal.world_id(&alpha()).unwrap();
    let mut live = Subscription::open(&journal, Seq(1)).unwrap();
    let appended = [
        journal
            .append(&new_event("alpha/aria", "a dragon"))
            .unwrap(),
        journal
            .append(&new_event("beta/bryn", "two dragons"))
            .unwrap(),
    ];
    let bryn_id = journal.world_id(&bryn).unwrap();
    assert_ne!(aria_id, bryn_id);
    let ids = [Some(aria_id), Some(bryn_id)];
    assert_eq!(world_ids(&appended), ids);
    assert_eq!(world_ids(&ready_events(&mut live)), ids);
    assert_eq!(world_ids(&journal.read(Seq(1), 10).unwrap().events), ids);
    assert_eq!(
        world_ids(&journal.read_world(&bryn, Seq(1), 10).unwrap()),
        [Some(bryn_id)]
    );
    let mut backlog = Subscription::open(&journal, Seq(1)).unwrap();
    assert_eq!(world_ids(&ready_events(&mut backlog)), ids);
    // A journal file reads its index for a word of 3 characters, and each row for a shorter one.
    // A search gives the newest line first.
    for query in ["dragon", "dr"] {
        let found = journal.search(&search_for(None, query)).unwrap().events;
        assert_eq!(world_ids(&found), [Some(bryn_id), Some(aria_id)], "{query}");
        let found = journal.search(&search_for(Some("beta/bryn"), query));
        assert_eq!(
            world_ids(&found.unwrap().events),
            [Some(bryn_id)],
            "{query}"
        );
    }
}

/// A rename gives each event of the world the new name and keeps the id that the event holds. An
/// event that the journal records for the old name after the rename holds another id.
pub fn a_renamed_event_keeps_the_id_of_its_world(make: Make<'_>) {
    let journal = make();
    let gil: WorldName = "gamma/gil".parse().unwrap();
    let id = journal.world_id(&alpha()).unwrap();
    let recorded = journal.append(&new_event("alpha/aria", "a1")).unwrap();
    assert_eq!(recorded.world_id, Some(id));
    rename(&*journal, "alpha/aria", "gamma/gil").unwrap();
    let renamed = Event {
        world: gil.clone(),
        ..recorded
    };
    assert_eq!(
        journal.read_world(&gil, Seq(1), 10).unwrap(),
        std::slice::from_ref(&renamed)
    );
    let again = journal.append(&new_event("alpha/aria", "a2")).unwrap();
    assert_eq!(again.world_id, Some(journal.world_id(&alpha()).unwrap()));
    assert_ne!(again.world_id, Some(id));
    assert_eq!(journal.read(Seq(1), 10).unwrap().events, [renamed, again]);
}

/// A rename of a world with no event to the name that it has changes nothing: the world keeps
/// its id.
pub fn a_rename_to_the_same_name_keeps_the_id(make: Make<'_>) {
    let journal = make();
    let id = journal.world_id(&alpha()).unwrap();
    rename(&*journal, "alpha/aria", "alpha/aria").unwrap();
    assert_eq!(journal.world_id(&alpha()).unwrap(), id);
    let worlds: Vec<_> = journal.worlds().unwrap().into_iter().collect();
    assert_eq!(worlds, [(id, alpha())]);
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
pub fn resume_has_no_gap_for_any_cut(make: Make<'_>, config: ProptestConfig) {
    let mut runner = TestRunner::new(config);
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
    let streams_version = journal.open(Seq(1), 1).unwrap().streams_version;
    let error = Subscription::open(&journal, Seq(8)).unwrap_err();
    assert_eq!(
        error,
        PortalError::PastEnd {
            from: Seq(8),
            first: Seq(1),
            last: Seq(6),
            streams_version,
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
pub fn streams_never_skip(make: Make<'_>, config: ProptestConfig) {
    let mut runner = TestRunner::new(config);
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

/// A line that the player sent to `world`.
///
/// # Panics
///
/// If `world` is not a world name.
#[must_use]
pub fn sent(world: &str, text: &str) -> NewEvent {
    NewEvent {
        kind: EventKind::Input,
        source: Source::Player,
        ..new_event(world, text)
    }
}

/// A search for `query` in the lines of `world`, or of each world: both kinds, from the newest
/// line, with a limit of 100 lines and a step of 20,000 rows.
///
/// # Panics
///
/// If `world` is not a world name.
#[must_use]
pub fn search_for(world: Option<&str>, query: &str) -> SearchRequest {
    SearchRequest {
        world: world.map(|world| world.parse().unwrap()),
        query: Query::new(query),
        kinds: LineKinds::BOTH,
        start: SearchStart::Newest,
        limit: 100,
        step: 20_000,
        only_main: false,
    }
}

/// Each page of `request` on `journal`: the first call, and then one call from each `next`, in
/// the direction of the request, until the read runs out.
fn pages(journal: &dyn Journal, request: &SearchRequest) -> Vec<SearchPage> {
    let mut request = request.clone();
    let mut pages = Vec::new();
    loop {
        let page = journal.search(&request).unwrap();
        let next = page.next;
        pages.push(page);
        let Some(next) = next else {
            return pages;
        };
        request.start = match request.start {
            SearchStart::After(_) => SearchStart::After(next),
            SearchStart::Newest | SearchStart::Before(_) => SearchStart::Before(next),
        };
        assert!(pages.len() < 10_000, "the search does not end");
    }
}

/// The text of each line that `request` finds on `journal`, over each page, in the order of
/// the read.
fn found(journal: &dyn Journal, request: &SearchRequest) -> Vec<String> {
    pages(journal, request)
        .into_iter()
        .flat_map(|page| page.events)
        .map(|event| event.text)
        .collect()
}

/// The text of each line of the game for `alpha/aria` that the query `query` finds, among
/// `lines`, in the order of `lines`.
fn found_among(make: Make<'_>, lines: &[&str], query: &str) -> Vec<String> {
    let journal = make();
    for line in lines {
        journal.append(&new_event("alpha/aria", line)).unwrap();
    }
    let mut found = found(&*journal, &search_for(Some("alpha/aria"), query));
    found.reverse();
    found
}

/// The parts of the texts of [`a_search_gives_what_the_match_rule_gives`]: letters in both
/// cases, three characters that are special in a query language, a letter with an accent, an
/// accent of its own, a space and a color code.
const PARTS: [&str; 10] = [
    "a",
    "b",
    "B",
    "\"",
    "*",
    "%",
    "é",
    "\u{301}",
    " ",
    "\u{1b}[31m",
];

/// The worlds of [`a_search_gives_what_the_match_rule_gives`].
const WORLDS: [&str; 2] = ["alpha/aria", "beta/bryn"];

/// One event of [`a_search_gives_what_the_match_rule_gives`]: the place of its world in
/// [`WORLDS`], its kind and its text. The kind 0 is a line of the game, 1 is a sent line, and 2
/// is a prompt, which is no line.
type Drawn = (usize, usize, String);

fn drawn_events() -> impl Strategy<Value = Vec<Drawn>> {
    let text = prop::collection::vec(prop::sample::select(&PARTS[..]), 0..10)
        .prop_map(|parts| parts.concat());
    prop::collection::vec((0..WORLDS.len(), 0_usize..3, text), 0..12)
}

fn drawn_start() -> impl Strategy<Value = SearchStart> {
    prop_oneof![
        Just(SearchStart::Newest),
        (0_u64..14).prop_map(|seq| SearchStart::Before(Seq(seq))),
        (0_u64..14).prop_map(|seq| SearchStart::After(Seq(seq))),
    ]
}

/// A word of 1 to 5 characters for each cut, from the text of an event as the screen shows it.
/// A cut of white space only gives no word.
fn cut_words(
    events: &[Drawn],
    cuts: &[(prop::sample::Index, prop::sample::Index, usize)],
) -> String {
    let words: Vec<String> = cuts
        .iter()
        .filter(|_| !events.is_empty())
        .filter_map(|(event, start, len)| {
            let text: Vec<char> = plain(&event.get(events).2).chars().collect();
            if text.is_empty() {
                return None;
            }
            let word: String = text[start.index(text.len())..]
                .iter()
                .take(*len)
                .filter(|c| !c.is_whitespace())
                .collect();
            (!word.is_empty()).then_some(word)
        })
        .collect();
    words.join(" ")
}

/// For each query, each scope and each start, the pages of a search hold exactly the lines for
/// which the match rule gives places, each one time, in the order of the read. No page holds
/// more lines than the limit, and no call examines more rows than the step.
pub fn a_search_gives_what_the_match_rule_gives(make: Make<'_>, config: ProptestConfig) {
    let cuts = prop::collection::vec(
        (
            any::<prop::sample::Index>(),
            any::<prop::sample::Index>(),
            1_usize..=5,
        ),
        0..=3,
    );
    let scope = (
        prop::option::of(0..WORLDS.len()),
        any::<(bool, bool)>(),
        drawn_start(),
    );
    let mut runner = TestRunner::new(config);
    runner
        .run(
            &(drawn_events(), cuts, scope, 1_usize..=4, 1_usize..=5),
            |(events, cuts, (world, (game, sent), start), step, limit)| {
                let journal = make();
                for (world, kind, text) in &events {
                    let (kind, source) = match kind {
                        0 => (EventKind::Line, Source::Game),
                        1 => (EventKind::Input, Source::Player),
                        _ => (EventKind::Prompt, Source::Game),
                    };
                    let event = NewEvent {
                        kind,
                        source,
                        ..new_event(WORLDS[*world], text)
                    };
                    journal.append(&event).unwrap();
                }
                let query = Query::new(&cut_words(&events, &cuts));
                let world: Option<WorldName> = world.map(|world| WORLDS[world].parse().unwrap());
                let request = SearchRequest {
                    world: world.clone(),
                    query: query.clone(),
                    kinds: LineKinds {
                        game,
                        sent,
                        ..LineKinds::NONE
                    },
                    start,
                    limit,
                    step,
                    only_main: false,
                };
                let mut expected: Vec<u64> = journal
                    .read(Seq(1), usize::MAX)
                    .unwrap()
                    .events
                    .iter()
                    .filter(|event| match start {
                        SearchStart::Newest => true,
                        SearchStart::Before(seq) => event.seq < seq,
                        SearchStart::After(seq) => event.seq > seq,
                    })
                    .filter(|event| world.as_ref().is_none_or(|world| *world == event.world))
                    .filter(|event| match (event.kind, event.source) {
                        (EventKind::Line, Source::Game) => game,
                        (EventKind::Input, Source::Player) => sent,
                        _ => false,
                    })
                    .filter(|event| query.find(&plain(&event.text)).is_some())
                    .map(|event| event.seq.0)
                    .collect();
                if !matches!(start, SearchStart::After(_)) {
                    expected.reverse();
                }
                let pages = pages(&*journal, &request);
                for page in &pages {
                    prop_assert!(page.events.len() <= limit, "{} lines", page.events.len());
                    prop_assert!(page.examined <= step, "{} rows", page.examined);
                }
                let found: Vec<u64> = pages.iter().flat_map(|page| seqs(&page.events)).collect();
                prop_assert_eq!(found, expected, "{:?}", request);
                Ok(())
            },
        )
        .unwrap();
}

/// A call examines at most as many rows as its step, and the calls together examine each row.
pub fn a_search_stops_at_its_step(make: Make<'_>) {
    let journal = journal_of(make, 10);
    let request = SearchRequest {
        step: 3,
        ..search_for(Some("alpha/aria"), "zz")
    };
    let pages = pages(&*journal, &request);
    let examined: Vec<usize> = pages.iter().map(|page| page.examined).collect();
    let next: Vec<Option<Seq>> = pages.iter().map(|page| page.next).collect();
    assert_eq!(
        (examined, next),
        (
            vec![3, 3, 3, 1],
            vec![Some(Seq(8)), Some(Seq(5)), Some(Seq(2)), None]
        )
    );
}

/// A search changes no event, and it adds none.
pub fn a_search_changes_no_event(make: Make<'_>) {
    let journal = make();
    journal
        .append(&new_event("alpha/aria", "a dragon"))
        .unwrap();
    journal.append(&sent("alpha/aria", "look dragon")).unwrap();
    journal.append(&new_event("beta/bryn", "no match")).unwrap();
    let before = journal.read(Seq(1), 10).unwrap();
    for query in ["dragon", "dr", ""] {
        pages(&*journal, &search_for(None, query));
        pages(&*journal, &search_for(Some("alpha/aria"), query));
    }
    assert_eq!(journal.read(Seq(1), 10).unwrap(), before);
}

/// A search of one world gives only its lines. A search of each world gives the lines of each
/// world, the newest first. A world with no event has no line.
pub fn a_search_reads_one_world_or_each_world(make: Make<'_>) {
    let journal = make();
    journal
        .append(&new_event("alpha/aria", "a dragon"))
        .unwrap();
    journal
        .append(&new_event("beta/bryn", "two dragons"))
        .unwrap();
    let lines = |world: Option<&str>| -> Vec<(String, String)> {
        pages(&*journal, &search_for(world, "dragon"))
            .into_iter()
            .flat_map(|page| page.events)
            .map(|event| (event.world.to_string(), event.text))
            .collect()
    };
    assert_eq!(lines(Some("alpha/aria")), [pair("alpha/aria", "a dragon")]);
    assert_eq!(
        lines(None),
        [
            pair("beta/bryn", "two dragons"),
            pair("alpha/aria", "a dragon")
        ]
    );
    assert_eq!(lines(Some("gamma/gil")), []);
}

/// A search reads the lines of the game and the sent lines, by the kinds of its request, and
/// no other event.
pub fn a_search_filters_the_kinds(make: Make<'_>) {
    let journal = make();
    journal
        .append(&new_event("alpha/aria", "Bob waves."))
        .unwrap();
    journal.append(&sent("alpha/aria", "wave bob")).unwrap();
    for (kind, source) in [
        (EventKind::Prompt, Source::Game),
        (EventKind::Login, Source::Credential),
        (EventKind::Input, Source::Script),
        (EventKind::Echo, Source::Script),
        (EventKind::Line, Source::System),
    ] {
        let event = NewEvent {
            kind,
            source,
            ..new_event("alpha/aria", "bob is no line")
        };
        journal.append(&event).unwrap();
    }
    let lines = |game: bool, sent: bool| {
        let request = SearchRequest {
            kinds: LineKinds {
                game,
                sent,
                ..LineKinds::NONE
            },
            ..search_for(Some("alpha/aria"), "bob")
        };
        found(&*journal, &request)
    };
    assert_eq!(lines(true, true), ["wave bob", "Bob waves."]);
    assert_eq!(lines(true, false), ["Bob waves."]);
    assert_eq!(lines(false, true), ["wave bob"]);
}

/// A text that the player typed in `world`.
///
/// # Panics
///
/// If `world` is not a world name.
#[must_use]
pub fn typed(world: &str, text: &str) -> NewEvent {
    NewEvent {
        kind: EventKind::Typed,
        source: Source::Player,
        ..new_event(world, text)
    }
}

/// The journal of `make` with a line of the game, a sent line and a typed text of `alpha/aria`.
fn with_each_kind(make: Make<'_>) -> Arc<dyn Journal> {
    let journal = make();
    journal
        .append(&new_event("alpha/aria", "Bob waves."))
        .unwrap();
    journal.append(&sent("alpha/aria", "/me waves")).unwrap();
    journal.append(&typed("alpha/aria", "//me waves")).unwrap();
    journal
}

/// A search for the typed texts reads the events of the kind `typed`, and no line.
pub fn a_search_for_typed_texts_reads_only_typed_texts(make: Make<'_>) {
    let journal = with_each_kind(make);
    let request = SearchRequest {
        kinds: LineKinds::TYPED,
        ..search_for(Some("alpha/aria"), "")
    };
    assert_eq!(found(&*journal, &request), ["//me waves"]);
}

/// A search for the lines of the game and the sent lines reads no typed text.
pub fn a_search_with_no_kind_reads_no_typed_text(make: Make<'_>) {
    let journal = with_each_kind(make);
    let request = search_for(Some("alpha/aria"), "");
    assert_eq!(found(&*journal, &request), ["/me waves", "Bob waves."]);
}

/// A query with a word that the index of a file could read finds a typed text.
pub fn a_search_for_typed_texts_with_a_query(make: Make<'_>) {
    let journal = with_each_kind(make);
    let request = SearchRequest {
        kinds: LineKinds::TYPED,
        ..search_for(Some("alpha/aria"), "waves")
    };
    assert_eq!(found(&*journal, &request), ["//me waves"]);
}

/// A query with a word that the index of a file could read finds an event that is no line.
pub fn a_search_for_other_events_with_a_query(make: Make<'_>) {
    let journal = make();
    let echo = NewEvent {
        kind: EventKind::Echo,
        ..new_event("alpha/aria", "Bob waves.")
    };
    journal.append(&echo).unwrap();
    let request = SearchRequest {
        kinds: LineKinds {
            other: true,
            ..LineKinds::NONE
        },
        ..search_for(Some("alpha/aria"), "waves")
    };
    assert_eq!(found(&*journal, &request), ["Bob waves."]);
}

/// A search with no start reads from the newest line. A search before a number reads the lines
/// below it, the newest first. A search after a number reads the lines above it, the oldest
/// first.
pub fn a_search_reads_before_and_after_a_number(make: Make<'_>) {
    let journal = make();
    for text in ["one", "two", "three", "four"] {
        journal.append(&new_event("alpha/aria", text)).unwrap();
    }
    let lines = |start: SearchStart| {
        let request = SearchRequest {
            start,
            ..search_for(Some("alpha/aria"), "")
        };
        let page = journal.search(&request).unwrap();
        assert_eq!(page.next, None);
        page.events
            .into_iter()
            .map(|event| event.text)
            .collect::<Vec<_>>()
    };
    assert_eq!(lines(SearchStart::Newest), ["four", "three", "two", "one"]);
    assert_eq!(lines(SearchStart::Before(Seq(3))), ["two", "one"]);
    assert_eq!(lines(SearchStart::After(Seq(2))), ["three", "four"]);
    assert_eq!(lines(SearchStart::Before(Seq(1))), [""; 0]);
    assert_eq!(lines(SearchStart::After(Seq(4))), [""; 0]);
}

/// The match reads the text of a line as the screen shows it, and the line that the search
/// gives keeps its codes.
pub fn a_search_reads_the_text_with_no_color(make: Make<'_>) {
    let colored = "a dra\u{1b}[31mgon\u{1b}[0m";
    assert_eq!(found_among(make, &[colored], "dragon"), [colored]);
    assert_eq!(found_among(make, &["\u{1b}[31ma dragon"], "31m"), [""; 0]);
}

/// A page holds at most as many lines as its limit, and the next call goes on after its last
/// line, in both directions.
pub fn the_pages_of_a_search_give_each_line_one_time(make: Make<'_>) {
    let journal = journal_of(make, 7);
    let seqs_of = |start: SearchStart| -> Vec<(Vec<u64>, Option<Seq>)> {
        let request = SearchRequest {
            start,
            limit: 3,
            ..search_for(Some("alpha/aria"), "")
        };
        pages(&*journal, &request)
            .iter()
            .map(|page| (seqs(&page.events), page.next))
            .collect()
    };
    assert_eq!(
        seqs_of(SearchStart::Newest),
        [
            (vec![7, 6, 5], Some(Seq(5))),
            (vec![4, 3, 2], Some(Seq(2))),
            (vec![1], None)
        ]
    );
    assert_eq!(
        seqs_of(SearchStart::After(Seq(0))),
        [
            (vec![1, 2, 3], Some(Seq(3))),
            (vec![4, 5, 6], Some(Seq(6))),
            (vec![7], None)
        ]
    );
}

/// A call that stopped at its step or at its limit names the last row that it examined, also if
/// no row is left after it. Only a read that ran out of rows names none.
pub fn a_search_that_ends_at_its_step(make: Make<'_>) {
    let next_of = |count: u64, query: &str, step: usize, limit: usize| -> Vec<Option<Seq>> {
        let journal = make();
        for i in 1..=count {
            journal
                .append(&new_event("alpha/aria", &format!("dragon {i}")))
                .unwrap();
        }
        let request = SearchRequest {
            limit,
            step,
            ..search_for(Some("alpha/aria"), query)
        };
        pages(&*journal, &request)
            .iter()
            .map(|page| page.next)
            .collect()
    };
    // No line holds `zz`, so only the step stops a call.
    assert_eq!(next_of(3, "zz", 4, 100), [None]);
    assert_eq!(next_of(4, "zz", 4, 100), [Some(Seq(1)), None]);
    assert_eq!(next_of(5, "zz", 4, 100), [Some(Seq(2)), None]);
    // Each line holds `dragon`, so only the limit stops a call.
    assert_eq!(next_of(3, "dragon", 100, 4), [None]);
    assert_eq!(next_of(4, "dragon", 100, 4), [Some(Seq(1)), None]);
    assert_eq!(next_of(5, "dragon", 100, 4), [Some(Seq(2)), None]);
}

/// The match ignores case unless the query holds an uppercase letter, and each other character
/// stands for itself.
pub fn a_search_reads_each_character_as_itself(make: Make<'_>) {
    let cases: [(&[&str], &str, &[&str]); 13] = [
        (&["wave Bob", "wave bob"], "bob", &["wave Bob", "wave bob"]),
        (&["wave Bob", "wave bob"], "Bob", &["wave Bob"]),
        (&["Bob waves", "Bob Waves"], "Bob waves", &["Bob waves"]),
        (&["page Šarka"], "šarka", &["page Šarka"]),
        (&["one café", "one cafe"], "cafe", &["one cafe"]),
        (&["cafe\u{301}"], "cafe", &[]),
        (
            &["100% sure", "100 sure", "a_b", "axb"],
            "100%",
            &["100% sure"],
        ),
        (&["100% sure", "100 sure", "a_b", "axb"], "a_b", &["a_b"]),
        (
            &["Bob says \"now\"", "bob's hat", "a*b", "page bob"],
            "\"now\"",
            &["Bob says \"now\""],
        ),
        (
            &["Bob says \"now\"", "bob's hat", "a*b", "page bob"],
            "b's",
            &["bob's hat"],
        ),
        (
            &["Bob says \"now\"", "bob's hat", "a*b", "page bob"],
            "a*b",
            &["a*b"],
        ),
        (
            &["Bob says \"now\"", "bob's hat", "a*b", "page bob"],
            "!bob",
            &[],
        ),
        (&["a AND b", "a b"], "AND", &["a AND b"]),
    ];
    for (lines, query, expected) in cases {
        assert_eq!(found_among(make, lines, query), expected, "{query}");
    }
}

/// A line of the game of `alpha/aria` with `text` and the streams `streams`.
fn line_in(text: &str, streams: &[&str]) -> NewEvent {
    let names = streams.iter().map(|name| StreamName::new(name).unwrap());
    NewEvent {
        streams: Streams::new(names).unwrap(),
        ..new_event("alpha/aria", text)
    }
}

/// A search for the lines of the game of `alpha/aria` whose one stream is `main`, from the
/// newest line.
fn ic_search() -> SearchRequest {
    SearchRequest {
        kinds: LineKinds::GAME,
        only_main: true,
        ..search_for(Some("alpha/aria"), "")
    }
}

/// A journal with one line of the game of `alpha/aria` in the stream `main` for each text.
fn main_lines(make: Make<'_>, texts: &[&str]) -> Arc<dyn Journal> {
    let journal = make();
    for text in texts {
        journal.append(&new_event("alpha/aria", text)).unwrap();
    }
    journal
}

/// The texts of the lines of `page`, in the order of the read.
fn page_texts(page: &SearchPage) -> Vec<&str> {
    page.events
        .iter()
        .map(|event| event.text.as_str())
        .collect()
}

/// A drop test that drops each line whose text `dropped` holds, and stops after no line.
fn dropping<'a>(dropped: &'a [&'a str]) -> impl FnMut(&Event) -> Result<Judged, JournalError> + 'a {
    |event| {
        Ok(Judged {
            dropped: dropped.contains(&event.text.as_str()),
            stop: false,
        })
    }
}

/// A search with `only_main` gives a line whose one stream is `main`, and no line of another
/// stream or of two streams. It changes no event.
pub fn a_search_for_ic_lines_reads_only_main(make: Make<'_>) {
    let journal = make();
    for event in [
        line_in("Bob pages: hi", &["pages"]),
        line_in("Bob waves.", &["main"]),
        line_in("Bob says hi", &["main", "talk"]),
        sent("alpha/aria", "wave bob"),
    ] {
        journal.append(&event).unwrap();
    }
    let before = journal.read(Seq(1), 10).unwrap();
    assert_eq!(found(&*journal, &ic_search()), ["Bob waves."]);
    assert_eq!(journal.read(Seq(1), 10).unwrap(), before);
}

/// A line of another stream counts against the step of a search with `only_main`.
pub fn a_line_of_another_stream_counts_as_examined(make: Make<'_>) {
    let journal = make();
    for event in [
        line_in("one", &["main"]),
        line_in("two", &["pages"]),
        line_in("three", &["pages"]),
    ] {
        journal.append(&event).unwrap();
    }
    let whole = journal.search(&ic_search()).unwrap();
    let request = SearchRequest {
        step: 2,
        ..ic_search()
    };
    let stepped = journal.search(&request).unwrap();
    assert_eq!(
        (whole.examined, page_texts(&whole), whole.next),
        (3, vec!["one"], None)
    );
    assert_eq!(
        (stepped.examined, page_texts(&stepped), stepped.next),
        (2, vec![], Some(Seq(2)))
    );
}

/// The drop test gets each line that the search finds, and no other event.
pub fn a_search_asks_the_drop_test_for_each_line_of_main(make: Make<'_>) {
    let journal = make();
    for event in [
        line_in("a", &["main"]),
        line_in("b", &["pages"]),
        line_in("c", &["main"]),
        sent("alpha/aria", "d"),
        new_event("beta/bryn", "e"),
    ] {
        journal.append(&event).unwrap();
    }
    let mut asked = Vec::new();
    let page = search_dropping(&*journal, &ic_search(), &mut |event| {
        asked.push(event.text.clone());
        Ok(Judged::default())
    })
    .unwrap();
    assert_eq!(
        (asked, page_texts(&page)),
        (vec!["c".to_owned(), "a".to_owned()], vec!["c", "a"])
    );
}

/// A line that the drop test drops counts against the step of the call.
pub fn a_dropped_line_counts_as_examined(make: Make<'_>) {
    let journal = main_lines(make, &["1", "2", "3", "4", "5"]);
    let dropped = ["2", "3", "4", "5"];
    let whole = search_dropping(&*journal, &ic_search(), &mut dropping(&dropped)).unwrap();
    let request = SearchRequest {
        step: 3,
        ..ic_search()
    };
    let stepped = search_dropping(&*journal, &request, &mut dropping(&dropped)).unwrap();
    assert_eq!(
        (whole.examined, page_texts(&whole), whole.next),
        (5, vec!["1"], None)
    );
    assert_eq!(
        (stepped.examined, page_texts(&stepped), stepped.next),
        (3, vec![], Some(Seq(3)))
    );
}

/// The drop test gets only a line that the query of the search finds.
pub fn a_drop_test_with_a_query(make: Make<'_>) {
    let journal = main_lines(make, &["a dragon", "x dragon", "a cat"]);
    let request = SearchRequest {
        query: Query::new("dragon"),
        ..ic_search()
    };
    let mut asked = Vec::new();
    let page = search_dropping(&*journal, &request, &mut |event| {
        asked.push(event.text.clone());
        Ok(Judged {
            dropped: event.text.starts_with('x'),
            stop: false,
        })
    })
    .unwrap();
    assert_eq!(
        (asked, page_texts(&page)),
        (
            vec!["x dragon".to_owned(), "a dragon".to_owned()],
            vec!["a dragon"]
        )
    );
}

/// A call with a small limit reads on until its page is full, also through dropped lines.
pub fn a_small_limit_reads_on_through_dropped_lines(make: Make<'_>) {
    let journal = main_lines(make, &["1", "2", "3", "4", "5", "6"]);
    let request = SearchRequest {
        limit: 1,
        ..ic_search()
    };
    let page = search_dropping(&*journal, &request, &mut dropping(&["4", "5", "6"])).unwrap();
    assert_eq!(
        (page_texts(&page), page.examined, page.next),
        (vec!["3"], 4, Some(Seq(3)))
    );
}

/// A call that the drop test stops names the last line that the test saw, and the next call
/// goes on after that line.
pub fn a_stop_names_the_last_judged_line(make: Make<'_>) {
    let journal = main_lines(make, &["1", "2", "3", "4", "5"]);
    let mut asked = Vec::new();
    let first = search_dropping(&*journal, &ic_search(), &mut |event| {
        asked.push(event.text.clone());
        Ok(Judged {
            dropped: false,
            stop: event.text == "4",
        })
    })
    .unwrap();
    let request = SearchRequest {
        start: SearchStart::Before(first.next.unwrap()),
        ..ic_search()
    };
    let second = search_dropping(&*journal, &request, &mut dropping(&[])).unwrap();
    assert_eq!(
        (asked, page_texts(&first), first.next),
        (
            vec!["5".to_owned(), "4".to_owned()],
            vec!["5", "4"],
            Some(Seq(4))
        )
    );
    assert_eq!(
        (page_texts(&second), second.next),
        (vec!["3", "2", "1"], None)
    );
}

/// The drop test does not run under the lock of the journal: an append inside it succeeds.
pub fn a_match_outside_the_lock(make: Make<'_>) {
    let journal = main_lines(make, &["a1"]);
    let request = SearchRequest {
        start: SearchStart::After(Seq(0)),
        ..ic_search()
    };
    let mut appended = None;
    let page = search_dropping(&*journal, &request, &mut |event| {
        if event.text == "a1" {
            appended = Some(journal.append(&new_event("alpha/aria", "a2")).map(|_| ()));
        }
        Ok(Judged::default())
    })
    .unwrap();
    assert!(
        matches!(appended, Some(Ok(()))),
        "the append in the drop test"
    );
    assert_eq!((page_texts(&page), journal.last()), (vec!["a1"], Seq(2)));
}

/// A search with [`LineKinds::EVERY`] and no query gives each event of its world, in both
/// directions. A search for the three kinds of line gives no other event.
pub fn a_search_for_every_event(make: Make<'_>) {
    let journal = make();
    let mut stored = Vec::new();
    for kind in EventKind::ALL {
        for source in Source::ALL {
            let event = NewEvent {
                kind,
                source,
                ..new_event("alpha/aria", "bob")
            };
            stored.push(journal.append(&event).unwrap());
            journal.append(&new_event("beta/bryn", "bob")).unwrap();
        }
    }
    let every = SearchRequest {
        kinds: LineKinds::EVERY,
        limit: 1000,
        ..search_for(Some("alpha/aria"), "")
    };
    let newer = SearchRequest {
        start: SearchStart::After(Seq(0)),
        ..every.clone()
    };
    let lines = SearchRequest {
        kinds: LineKinds {
            other: false,
            ..LineKinds::EVERY
        },
        ..every.clone()
    };
    assert_eq!(journal.search(&newer).unwrap().events, stored);
    stored.reverse();
    assert_eq!(journal.search(&every).unwrap().events, stored);
    assert_eq!(journal.search(&lines).unwrap().events.len(), 3);
}

/// A search for the IC lines reads at most its limit of events of the world back from a line. The
/// events of another world do not count.
pub fn a_window_has_a_limit(make: Make<'_>) {
    let journal = make();
    let disconnect = NewEvent {
        kind: EventKind::Disconnected,
        source: Source::System,
        ..new_event("alpha/aria", "")
    };
    journal.append(&disconnect).unwrap();
    for text in ["1", "2", "3", "4", "5"] {
        for _ in 0..3 {
            journal.append(&new_event("beta/bryn", "x")).unwrap();
        }
        journal.append(&new_event("alpha/aria", text)).unwrap();
    }
    let limits = Limits {
        most: 3,
        block: 2,
        ..Limits::SEARCH
    };
    let fields = IcFields {
        login_ms: Some(0),
        ..IcFields::default()
    };
    let settings = IcSettings {
        ic: Ic::new(&fields).unwrap(),
        ..IcSettings::default()
    };
    let mut test = drop_test_within(&*journal, limits, |_| Some(settings.clone()));
    let page = search_dropping(&*journal, &ic_search(), &mut |event| test.judge(event)).unwrap();
    // The disconnect is the third event before the line `3`.
    assert_eq!(page_texts(&page), ["5", "4"]);
}

/// The streams `names`.
fn streams(names: &[&str]) -> Streams {
    Streams::new(names.iter().map(|name| StreamName::new(name).unwrap())).unwrap()
}

/// The streams of the events 1 to 10 in each way to read them. The function makes sure that each
/// way gives the same events.
fn streams_of_each_read(journal: &dyn Journal) -> Vec<Streams> {
    let read = journal.read(Seq(1), 10).unwrap().events;
    let opened = journal.open(Seq(1), 10).unwrap();
    let mut searched = journal
        .search(&SearchRequest {
            kinds: LineKinds::EVERY,
            ..search_for(None, "")
        })
        .unwrap()
        .events;
    searched.reverse();
    assert_eq!(opened.events, read);
    assert_eq!(journal.read_world(&alpha(), Seq(1), 10).unwrap(), read);
    assert_eq!(searched, read);
    read.into_iter().map(|event| event.streams).collect()
}

/// Each way to read an event gives the streams of its record, and a reply has the streams of its
/// metadata.
pub fn each_read_gives_the_same_streams(make: Make<'_>) {
    let journal = make();
    let mut live = journal.open(Seq(1), 10).unwrap().live;
    let events = [
        line_in("one", &["main"]),
        line_in("two", &["pages"]),
        line_in("three", &["main", "talk"]),
        NewEvent {
            metadata: Metadata::player_names(),
            ..line_in("four", &["pages"])
        },
        sent("alpha/aria", "five"),
    ];
    let expected = [
        Streams::main(),
        streams(&["pages"]),
        streams(&["main", "talk"]),
        Streams::player_names(),
        Streams::main(),
    ];
    for (event, streams) in events.iter().zip(&expected) {
        let recorded = journal.append(event).unwrap();
        assert_eq!(&recorded.streams, streams);
        assert_eq!(live.try_recv().unwrap(), recorded);
    }
    assert_eq!(streams_of_each_read(&*journal), expected);
}

/// A change of the streams reaches each way to read, and it changes nothing else of an event.
pub fn a_change_of_the_streams_reaches_each_read(make: Make<'_>) {
    let journal = make();
    for event in [
        line_in("one", &["main"]),
        line_in("two", &["pages"]),
        line_in("three", &["talk"]),
    ] {
        journal.append(&event).unwrap();
    }
    let before = journal.read(Seq(1), 10).unwrap().events;
    let change = StreamsChange {
        lines: vec![
            (Seq(1), streams(&["pages", "main"])),
            (Seq(2), Streams::main()),
        ],
        rules: Some(Fingerprint::new([1; 32])),
    };
    journal.set_streams(&alpha(), &change).unwrap();
    assert_eq!(
        streams_of_each_read(&*journal),
        [
            streams(&["pages", "main"]),
            Streams::main(),
            streams(&["talk"])
        ]
    );
    let after = journal.read(Seq(1), 10).unwrap().events;
    for (before, after) in before.into_iter().zip(after) {
        let streams = after.streams.clone();
        assert_eq!(Event { streams, ..before }, after);
    }
}

/// A change of the streams gives a new version only if the world holds a line of the game. An
/// announcement waits for the last guard, and only the newest version comes.
pub fn a_change_of_the_streams_gives_a_version(make: Make<'_>) {
    let journal = make();
    let version = || journal.open(Seq(1), 1).unwrap().streams_version;
    let change = |number: u8| StreamsChange {
        lines: Vec::new(),
        rules: Some(Fingerprint::new([number; 32])),
    };
    let mut announced = journal.stream_versions().subscribe();
    let first = version();
    assert_eq!(*announced.borrow_and_update(), first);

    journal.append(&sent("alpha/aria", "look")).unwrap();
    journal.append(&new_event("beta/bryn", "Hi.")).unwrap();
    journal.set_streams(&alpha(), &change(1)).unwrap();
    assert_eq!(version(), first);
    assert!(!announced.has_changed().unwrap());

    journal.append(&new_event("alpha/aria", "Hi.")).unwrap();
    journal.set_streams(&alpha(), &change(2)).unwrap();
    let second = version();
    assert_ne!(second, first);
    assert_eq!(*announced.borrow_and_update(), second);

    let outer = journal.stream_versions().hold();
    let inner = journal.stream_versions().hold();
    journal.set_streams(&alpha(), &change(3)).unwrap();
    journal.set_streams(&alpha(), &change(4)).unwrap();
    drop(inner);
    assert!(!announced.has_changed().unwrap());
    drop(outer);
    assert_eq!(*announced.borrow_and_update(), version());
    assert_ne!(version(), second);
}

/// A world has no rules before the first change and after a change with none, and its lines are
/// then all in `main`. The rules stay with the world through a rename.
pub fn a_world_with_no_rules_has_only_main(make: Make<'_>) {
    let journal = make();
    let rules = Some(Fingerprint::new([1; 32]));
    assert_eq!(journal.stream_rules(&alpha()).unwrap(), None);
    journal.append(&new_event("alpha/aria", "one")).unwrap();
    let change = |streams, rules| StreamsChange {
        lines: vec![(Seq(1), streams)],
        rules,
    };
    let into = change(streams(&["pages"]), rules.clone());
    journal.set_streams(&alpha(), &into).unwrap();
    assert_eq!(journal.stream_rules(&alpha()).unwrap(), rules);

    let other: WorldName = "beta/bryn".parse().unwrap();
    journal.rename_world(&alpha(), &other).unwrap();
    assert_eq!(journal.stream_rules(&alpha()).unwrap(), None);
    assert_eq!(journal.stream_rules(&other).unwrap(), rules);

    let none = change(Streams::main(), None);
    journal.set_streams(&other, &none).unwrap();
    assert_eq!(journal.stream_rules(&other).unwrap(), None);
    let events = journal.read(Seq(1), 10).unwrap().events;
    assert_eq!(events[0].streams, Streams::main());
}

/// The live event has the ways of the append, and each read of the same event has none.
pub fn the_journal_keeps_no_way(make: Make<'_>) {
    let journal = make();
    let mut live = Subscription::open(&journal, Seq(1)).unwrap();
    let event = NewEvent {
        ways: Ways::ALL,
        ..new_event("alpha/aria", "Hi Aria")
    };
    journal.append(&event).unwrap();
    let sent = live.try_next().expect("the live event").unwrap();
    let mut later = Subscription::open(&journal, Seq(1)).unwrap();
    let reads = [
        later.try_next().expect("the event of the backlog").unwrap(),
        journal.read(Seq(1), 1).unwrap().events.remove(0),
        journal.read_world(&alpha(), Seq(1), 1).unwrap().remove(0),
    ];
    assert_eq!(sent.ways, Ways::ALL);
    for read in reads {
        assert_eq!(read.ways, Ways::NONE);
    }
}
