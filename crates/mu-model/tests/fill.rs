//! The input history of each world: the record of each typed text, and the fill of the history
//! from the journal.

mod support;

use std::collections::BTreeMap;

use mu_config::Kind;
use mu_model::history::History;
use mu_model::{
    Arg, ArgKind, Changed, Effect, EntryInfo, FillKind, Input, Level, SearchKinds, Setup,
    StatePart, TypedId, WorldId, persons_key,
};
use mu_proto::{Event, EventKind, World};
use proptest::prelude::*;
use support::{
    ARIA, BRYN, Rig, id, listed, listed_as, named, other_id, reply, searches_of, sends_of,
    sent_event, typed_event,
};

/// The texts of the effects `RecordTyped` since the last call, as pairs of a world and a text.
fn recorded(rig: &Rig) -> Vec<(String, String)> {
    rig.take();
    let recorded = rig.take_recorded().into_iter();
    recorded
        .map(|effect| match effect {
            Effect::RecordTyped { world, text, .. } => (world.name().to_owned(), text),
            other => panic!("not a record: {other:?}"),
        })
        .collect()
}

/// The call of the one effect `RecordTyped` that waits.
fn record_call(rig: &Rig) -> TypedId {
    rig.take();
    let effects = rig.take_recorded();
    let [Effect::RecordTyped { call, .. }] = effects[..] else {
        panic!("not one record: {effects:?}");
    };
    call
}

fn pair(world: &str, text: &str) -> (String, String) {
    (world.to_owned(), text.to_owned())
}

fn history(rig: &Rig, world: &str) -> Vec<String> {
    rig.core.history(id(world), None)
}

fn strings(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| (*text).to_owned()).collect()
}

/// The steps of the fill of `effects`.
fn steps(effects: &[Effect]) -> Vec<Effect> {
    let steps = effects
        .iter()
        .filter(|effect| matches!(effect, Effect::FillStep { .. }));
    steps.cloned().collect()
}

/// A step of the fill of `world` that reads the events of `kind` below `before`.
fn step(world: &str, kind: FillKind, before: u64) -> Effect {
    Effect::FillStep {
        world: named(world),
        kind,
        before,
        limit: 200,
    }
}

/// `alpha/aria` as the server lists it, with the line break `%r`.
fn aria_with_a_line_break() -> World {
    World {
        line_break: Some("%r".to_owned()),
        ..listed(ARIA)
    }
}

/// The stream gives a Reset to a journal with `journal`, and then each event of it.
fn replay(rig: &Rig, journal: &[Event]) {
    rig.reset(journal.last().map_or(0, |event| event.seq));
    for event in journal {
        rig.give_event(event.clone());
    }
}

/// A core whose journal holds `journal`, after the replay, and whose list then gives
/// `alpha/aria`. Gives the effects of the list.
fn started(journal: &[Event]) -> (Rig, Vec<Effect>) {
    let rig = Rig::new();
    replay(&rig, journal);
    rig.list(&[ARIA]);
    let effects = rig.take().0;
    (rig, effects)
}

/// The answer of the server to the step `effect` from `journal`, as pages of at most `page`
/// events. Gives none for another effect.
fn page_of(effect: &Effect, journal: &[Event], page: usize) -> Option<(Vec<Event>, u64)> {
    let Effect::FillStep {
        world,
        kind,
        before,
        limit,
    } = effect
    else {
        return None;
    };
    let wanted = match kind {
        FillKind::Typed => EventKind::EVENT_KIND_TYPED,
        FillKind::Sent => EventKind::EVENT_KIND_INPUT,
    };
    let matching: Vec<&Event> = journal
        .iter()
        .rev()
        .filter(|event| {
            event.world == world.name()
                && event.kind.as_known() == Some(wanted)
                && event.seq < *before
        })
        .collect();
    let count = page.min(usize::try_from(*limit).unwrap_or(usize::MAX));
    let events: Vec<Event> = matching
        .iter()
        .take(count)
        .map(|event| (*event).clone())
        .collect();
    let next = if matching.len() > count {
        events.last().map_or(0, |event| event.seq)
    } else {
        0
    };
    Some((events, next))
}

/// Answers each step of the fill from `journal` until no step goes, with pages of at most `page`
/// events. Gives each step and each other effect.
fn serve_in(rig: &Rig, journal: &[Event], mut effects: Vec<Effect>, page: usize) -> Vec<Effect> {
    let mut seen = Vec::new();
    loop {
        effects.extend(rig.take().0);
        let Some(at) = effects
            .iter()
            .position(|effect| matches!(effect, Effect::FillStep { .. }))
        else {
            seen.extend(effects);
            return seen;
        };
        let effect = effects.remove(at);
        let (events, next) = page_of(&effect, journal, page).expect("a step");
        seen.push(effect);
        rig.found(events, next, 0);
    }
}

/// [`serve_in`] with pages of 200 events.
fn serve(rig: &Rig, journal: &[Event], effects: Vec<Effect>) -> Vec<Effect> {
    serve_in(rig, journal, effects, 200)
}

/// A core whose fill of `alpha/aria` read `journal` and ended.
fn filled(journal: &[Event]) -> Rig {
    let (rig, effects) = started(journal);
    serve(&rig, journal, effects);
    rig
}

/// The `typed` event `seq` of `alpha/aria` with `text` and the destination `name`.
fn typed_for(seq: u64, text: &str, name: &str) -> Event {
    let to = mu_proto::TypedTo {
        names: vec![name.to_owned()],
        ..Default::default()
    };
    Event {
        typed_to: Some(to).into(),
        ..typed_event(ARIA, seq, text)
    }
}

/// The history of the editors that send to `name` of `alpha/aria`.
fn history_for(rig: &Rig, name: &str) -> Vec<String> {
    let tab = persons_key(&[name.to_owned()]);
    rig.core.history(id(ARIA), Some(tab))
}

#[test]
fn the_history_after_a_restart() {
    let rig = filled(&[typed_event(ARIA, 1, "look"), typed_for(2, "yes", "Bob")]);
    assert_eq!(history(&rig, ARIA), ["look"]);
    assert_eq!(history_for(&rig, "Bob"), ["yes"]);
}

#[test]
fn the_same_text_to_two_persons_after_a_restart() {
    let rig = filled(&[typed_for(1, "yes", "Bob"), typed_for(2, "yes", "Joe")]);
    assert_eq!(history_for(&rig, "Bob"), ["yes"]);
    assert_eq!(history_for(&rig, "Joe"), ["yes"]);
}

#[test]
fn a_history_comes_back_to_another_spelling() {
    let rig = filled(&[typed_for(1, "yes", "BOB")]);
    assert_eq!(history_for(&rig, "Bob"), ["yes"]);
}

// The core records each typed text

/// A core with the entry `search-open` of a client, which takes a text.
fn with_search() -> Rig {
    let rig = Rig::new();
    rig.core.add_entries(vec![EntryInfo {
        name: "search-open".to_owned(),
        arg: Some(Arg {
            kind: ArgKind::Text,
            required: true,
        }),
        no_command: None,
    }]);
    rig
}

#[test]
fn a_sent_text_with_an_escaped_slash() {
    let rig = Rig::new();
    rig.send("//me waves");
    let sends = sends_of(&rig.take().0);
    assert_eq!(
        (recorded(&rig), sends),
        (
            vec![pair(ARIA, "//me waves")],
            vec![pair(ARIA, "/me waves")]
        )
    );
}

#[test]
fn a_sent_text_with_a_line_break() {
    let rig = Rig::new();
    rig.port
        .feed(Input::Listed(Ok(vec![aria_with_a_line_break()])));
    rig.send("one\ntwo");
    assert_eq!(recorded(&rig), [pair(ARIA, "one\ntwo")]);
}

#[test]
fn a_client_command() {
    let rig = with_search();
    rig.send("/search-open dragon");
    let sends = sends_of(&rig.take().0);
    assert_eq!(
        (recorded(&rig), sends),
        (vec![pair(ARIA, "/search-open dragon")], vec![])
    );
}

#[test]
fn a_command_with_no_world_in_focus() {
    let rig = with_search();
    rig.send_for(None, "/search-open dragon");
    assert_eq!(recorded(&rig), []);
}

#[test]
fn a_quote_is_no_typed_text() {
    let rig = Rig::new();
    rig.list_connected(&[ARIA]);
    rig.take();
    assert!(rig.core.send_paced(id(ARIA), strings(&["one", "two"]), 0));
    let mut given = Vec::new();
    while given.len() < 2 {
        for effect in rig.take().0 {
            match effect {
                Effect::Send(send) => {
                    given.push(send.text().to_owned());
                    rig.accept(&send);
                }
                Effect::PacedWait { world, run, .. } => {
                    rig.port.feed(Input::PacedWait { world, run });
                }
                _ => {}
            }
        }
    }
    assert_eq!((given, recorded(&rig)), (strings(&["one", "two"]), vec![]));
}

#[test]
fn a_draft_writes_no_typed_text() {
    let rig = Rig::new();
    rig.send("one");
    let call = record_call(&rig);
    rig.record_answer(call, Ok(1));
    assert_eq!(
        rig.core
            .older(id(ARIA), None, "draft".to_owned())
            .as_deref(),
        Some("one")
    );
    rig.send("two");
    assert_eq!(
        (recorded(&rig), history(&rig, ARIA)),
        (vec![pair(ARIA, "two")], strings(&["one", "draft", "two"]))
    );
}

// A typed text shows in no pane

#[test]
fn a_typed_text_of_another_client() {
    let rig = Rig::new();
    rig.line(ARIA, "Bob waves.");
    rig.focus(BRYN);
    let pane = rig.main(ARIA);
    let before = rig.lines(pane);
    rig.take();
    rig.changed();
    rig.typed(ARIA, "look");
    let world = rig.snapshot().world(ARIA).cloned().expect("aria");
    assert_eq!(
        (rig.lines(pane), world.unseen, rig.changed()),
        (before, false, vec![])
    );
}

#[test]
fn a_typed_text_of_an_unheld_world() {
    let rig = Rig::of(Setup {
        configuration: Some(reply("1")),
        worlds: Some(vec![named(ARIA)]),
        ..Setup::new(Kind::Tui)
    });
    rig.take();
    rig.typed(BRYN, "look");
    let effects = rig.take().0;
    assert_eq!(
        (rig.snapshot().world(BRYN).is_some(), effects),
        (false, vec![])
    );
}

// The core fills the history from the journal

#[test]
fn a_start_of_the_client() {
    let journal = [typed_event(ARIA, 1, "one"), typed_event(ARIA, 2, "two")];
    let (rig, effects) = started(&journal);
    assert_eq!(steps(&effects), [step(ARIA, FillKind::Typed, 3)]);
    serve(&rig, &journal, effects);
    let ups = [
        rig.core.older(id(ARIA), None, String::new()),
        rig.core.older(id(ARIA), None, String::new()),
    ];
    assert_eq!(ups, [Some("two".to_owned()), Some("one".to_owned())]);
}

#[test]
fn a_text_sent_before_the_fill_ends() {
    let journal = [typed_event(ARIA, 1, "one")];
    let (rig, effects) = started(&journal);
    rig.send("two");
    let call = record_call(&rig);
    // The answer of the fill and the event of the text wait for the answer of the record.
    serve(&rig, &journal, effects);
    rig.typed(ARIA, "two");
    assert_eq!(history(&rig, ARIA), ["two"]);
    rig.record_answer(call, Ok(2));
    assert_eq!(history(&rig, ARIA), ["one", "two"]);
}

#[test]
fn a_repeat_across_the_bound() {
    // A push of each text in the order of the journal keeps one `two`.
    let journal = [typed_event(ARIA, 1, "one"), typed_event(ARIA, 2, "two")];
    let (rig, effects) = started(&journal);
    rig.send("two");
    let call = record_call(&rig);
    rig.record_answer(call, Ok(3));
    serve(&rig, &journal, effects);
    assert_eq!(history(&rig, ARIA), ["one", "two"]);
}

#[test]
fn the_list_comes_before_the_replay() {
    let journal = [sent_event(ARIA, 1, "one%rtwo")];
    let rig = Rig::new();
    rig.reset(1);
    rig.port
        .feed(Input::Listed(Ok(vec![aria_with_a_line_break()])));
    let effects = rig.take().0;
    for event in &journal {
        rig.give_event(event.clone());
    }
    let steps = steps(&serve(&rig, &journal, effects));
    assert_eq!(
        (steps, history(&rig, ARIA)),
        (
            vec![
                step(ARIA, FillKind::Typed, 2),
                step(ARIA, FillKind::Sent, 2)
            ],
            strings(&["one\ntwo"])
        )
    );
}

#[test]
fn a_world_that_joins_the_list_later() {
    let journal = [typed_event(BRYN, 1, "look")];
    let (rig, effects) = started(&journal);
    serve(&rig, &journal, effects);
    rig.list(&[ARIA, BRYN]);
    let steps = steps(&serve(&rig, &journal, Vec::new()));
    assert_eq!(
        (steps, history(&rig, BRYN)),
        (vec![step(BRYN, FillKind::Typed, 2)], strings(&["look"]))
    );
}

#[test]
fn the_fill_of_a_history_ends() {
    let journal = [typed_event(ARIA, 1, "one")];
    let (rig, _) = started(&journal);
    rig.changed();
    rig.found(vec![typed_event(ARIA, 1, "one")], 0, 0);
    assert_eq!(rig.changed(), [Changed::Parts(vec![StatePart::History])]);
}

// The fill keeps the rules of the history

#[test]
fn more_than_1000_texts() {
    let journal: Vec<Event> = (1..=1001)
        .map(|seq| typed_event(ARIA, seq, &format!("t{seq}")))
        .collect();
    let rig = filled(&journal);
    let wanted: Vec<String> = (2..=1001).map(|seq| format!("t{seq}")).collect();
    assert_eq!(history(&rig, ARIA), wanted);
}

#[test]
fn a_repeated_text() {
    let journal = [
        typed_event(ARIA, 1, "a"),
        typed_event(ARIA, 2, "a"),
        typed_event(ARIA, 3, "b"),
    ];
    assert_eq!(history(&filled(&journal), ARIA), ["a", "b"]);
}

#[test]
fn sent_lines_with_an_empty_line() {
    let journal = [
        sent_event(ARIA, 1, "a"),
        sent_event(ARIA, 2, ""),
        sent_event(ARIA, 3, "a"),
    ];
    assert_eq!(history(&filled(&journal), ARIA), ["a"]);
}

// A journal with no typed text fills from the sent lines

/// A core whose list gives `alpha/aria` with the line break `%r`, and whose fill read
/// `journal`.
fn filled_with_a_line_break(journal: &[Event]) -> Rig {
    let rig = Rig::new();
    replay(&rig, journal);
    rig.port
        .feed(Input::Listed(Ok(vec![aria_with_a_line_break()])));
    serve(&rig, journal, Vec::new());
    rig
}

#[test]
fn a_line_break_comes_back() {
    let rig = filled_with_a_line_break(&[sent_event(ARIA, 1, "one%rtwo")]);
    assert_eq!(history(&rig, ARIA), ["one\ntwo"]);
}

#[test]
fn a_line_break_that_the_plain_text_changes_comes_back() {
    let journal = [sent_event(ARIA, 1, "one\u{10EEEE}two")];
    let rig = Rig::new();
    replay(&rig, &journal);
    rig.port.feed(Input::Listed(Ok(vec![World {
        line_break: Some("\u{10EEEE}".to_owned()),
        ..aria_with_a_line_break()
    }])));
    serve(&rig, &journal, Vec::new());
    assert_eq!(history(&rig, ARIA), ["one\ntwo"]);
}

#[test]
fn a_sent_text_of_two_lines_keeps_its_slash() {
    let rig = filled_with_a_line_break(&[sent_event(ARIA, 1, "/a%rb")]);
    assert_eq!(history(&rig, ARIA), ["/a\nb"]);
}

#[test]
fn a_sent_slash_comes_back_escaped() {
    let rig = filled(&[sent_event(ARIA, 1, "/me waves")]);
    assert_eq!(history(&rig, ARIA), ["//me waves"]);
}

#[test]
fn a_world_with_a_typed_text_reads_no_sent_line() {
    let journal = [sent_event(ARIA, 1, "old"), typed_event(ARIA, 2, "new")];
    let (rig, effects) = started(&journal);
    let steps = steps(&serve(&rig, &journal, effects));
    assert_eq!(
        (steps, history(&rig, ARIA)),
        (vec![step(ARIA, FillKind::Typed, 3)], strings(&["new"]))
    );
}

// A new journal fills the history again

#[test]
fn a_reset_to_the_same_journal_during_a_fill() {
    let journal = [typed_event(ARIA, 1, "one")];
    let (rig, effects) = started(&journal);
    assert_eq!(steps(&effects).len(), 1);
    replay(&rig, &journal);
    rig.list(&[ARIA]);
    // The answer of the call from before the Reset changes nothing, and the new step follows.
    rig.found(vec![typed_event(ARIA, 1, "stale")], 0, 0);
    serve(&rig, &journal, Vec::new());
    assert_eq!(history(&rig, ARIA), ["one"]);
}

#[test]
fn an_answer_of_record_typed_after_a_reset() {
    let rig = Rig::new();
    rig.send("look");
    let call = record_call(&rig);
    let journal = [typed_event(ARIA, 1, "+who")];
    replay(&rig, &journal);
    rig.list(&[ARIA]);
    let effects = rig.take().0;
    rig.record_answer(call, Ok(1));
    serve(&rig, &journal, effects);
    assert_eq!(history(&rig, ARIA), ["+who"]);
}

#[test]
fn another_journal() {
    let rig = Rig::new();
    rig.send("old");
    let journal = [typed_event(ARIA, 1, "new")];
    rig.reset_to("j2", 1);
    rig.give_event(journal[0].clone());
    rig.list(&[ARIA]);
    serve(&rig, &journal, Vec::new());
    assert_eq!(history(&rig, ARIA), ["new"]);
}

#[test]
fn a_reset_empties_a_history() {
    let rig = Rig::new();
    rig.send("old");
    rig.changed();
    rig.reset_to("j2", 0);
    let names = rig.changed().iter().any(
        |change| matches!(change, Changed::Parts(parts) if parts.contains(&StatePart::History)),
    );
    assert_eq!((names, history(&rig, ARIA)), (true, Vec::<String>::new()));
}

#[test]
fn a_reset_gives_back_a_waiting_text() {
    let rig = Rig::new();
    rig.sent("old");
    // The first text that comes back goes into the editor, and the others into the history.
    rig.send("next");
    rig.send("wait");
    let journal = [typed_event(ARIA, 1, "new")];
    rig.reset_to("j2", 1);
    rig.give_event(journal[0].clone());
    rig.list(&[ARIA]);
    assert_eq!(rig.take_returned(&[(ARIA, "")]), [pair(ARIA, "next")]);
    serve(&rig, &journal, Vec::new());
    assert_eq!(history(&rig, ARIA), ["new", "wait"]);
}

#[test]
fn a_replayed_typed_text_at_the_bound() {
    let journal = [typed_event(ARIA, 1, "one")];
    let rig = Rig::new();
    rig.reset(1);
    rig.list(&[ARIA]);
    let effects = rig.take().0;
    rig.give_event(journal[0].clone());
    serve(&rig, &journal, effects);
    assert_eq!(history(&rig, ARIA), ["one"]);
}

// The fill waits behind a search

#[test]
fn a_search_fails_during_a_fill() {
    let journal = [typed_event(ARIA, 1, "one")];
    let rig = Rig::new();
    replay(&rig, &journal);
    rig.core
        .search(Some(id(ARIA)), "dragon".to_owned(), SearchKinds::All);
    rig.take();
    rig.list(&[ARIA]);
    assert_eq!(steps(&rig.take().0), []);
    rig.search_fails("unavailable");
    let effects = rig.take().0;
    assert_eq!(
        (rig.snapshot().search_failed, steps(&effects)),
        (true, vec![step(ARIA, FillKind::Typed, 2)])
    );
}

#[test]
fn a_search_during_a_fill() {
    let journal = [typed_event(ARIA, 1, "one"), typed_event(BRYN, 2, "two")];
    let rig = Rig::new();
    replay(&rig, &journal);
    rig.list(&[ARIA, BRYN]);
    assert_eq!(steps(&rig.take().0), [step(ARIA, FillKind::Typed, 3)]);
    rig.core
        .search(Some(id(ARIA)), "dragon".to_owned(), SearchKinds::All);
    assert_eq!(rig.take().0, []);
    rig.found(vec![journal[0].clone()], 0, 0);
    let effects = rig.take().0;
    assert_eq!((searches_of(&effects).len(), steps(&effects)), (1, vec![]));
}

#[test]
fn a_search_that_comes_after_a_waiting_step() {
    let journal = [typed_event(ARIA, 1, "one")];
    let rig = Rig::new();
    replay(&rig, &journal);
    rig.core
        .search(Some(id(ARIA)), "dragon".to_owned(), SearchKinds::All);
    rig.take();
    rig.list(&[ARIA]);
    assert_eq!(steps(&rig.take().0), []);
    rig.core
        .search(Some(id(ARIA)), "wolf".to_owned(), SearchKinds::All);
    assert_eq!(rig.take().0, []);
    rig.found(Vec::new(), 0, 0);
    let effects = rig.take().0;
    assert_eq!((searches_of(&effects).len(), steps(&effects)), (1, vec![]));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn a_fill_equals_the_pushes(
        texts in prop::collection::vec(prop::sample::select(vec!["a", "b", "c", ""]), 0..1500),
        sent in any::<bool>(),
        page in 1..=200_usize,
    ) {
        let journal: Vec<Event> = texts
            .iter()
            .zip(1..)
            .map(|(text, seq)| if sent {
                sent_event(ARIA, seq, text)
            } else {
                typed_event(ARIA, seq, text)
            })
            .collect();
        let rig = Rig::new();
        rig.reset(journal.len() as u64);
        rig.list(&[ARIA]);
        serve_in(&rig, &journal, Vec::new(), page);
        let mut pushed = History::default();
        for text in &texts {
            pushed.push(None, text);
        }
        let pushed: Vec<String> = pushed.iter(None).map(str::to_owned).collect();
        prop_assert_eq!(history(&rig, ARIA), pushed);
    }
}

// A typed text of another client joins the history

#[test]
fn a_text_from_another_client() {
    let rig = filled(&[typed_event(ARIA, 1, "one")]);
    rig.typed(ARIA, "+who");
    assert_eq!(history(&rig, ARIA), ["one", "+who"]);
}

#[test]
fn a_typed_text_of_another_client_comes() {
    let rig = filled(&[typed_event(ARIA, 1, "one")]);
    rig.changed();
    rig.typed(ARIA, "+who");
    assert_eq!(rig.changed(), [Changed::Parts(vec![StatePart::History])]);
}

#[test]
fn an_own_text_comes_back_from_the_stream() {
    let rig = filled(&[typed_event(ARIA, 1, "one")]);
    rig.send("look");
    rig.send("b");
    let look_call = record_call(&rig);
    let look = rig.typed(ARIA, "look");
    rig.record_answer(look_call, Ok(look));
    let b_call = record_call(&rig);
    let b = rig.typed(ARIA, "b");
    rig.record_answer(b_call, Ok(b));
    assert_eq!(history(&rig, ARIA), ["one", "look", "b"]);
}

#[test]
fn a_failed_record_releases_the_held_texts() {
    let rig = filled(&[typed_event(ARIA, 1, "one")]);
    rig.send("look");
    let call = record_call(&rig);
    rig.typed(ARIA, "+who");
    assert_eq!(history(&rig, ARIA), ["one", "look"]);
    rig.record_answer(call, Err("unavailable"));
    assert_eq!(history(&rig, ARIA), ["one", "look", "+who"]);
}

// A new entry keeps an open walk

#[test]
fn a_text_of_another_client_during_a_walk() {
    let rig = filled(&[typed_event(ARIA, 1, "one")]);
    let up = rig.core.older(id(ARIA), None, "draft".to_owned());
    rig.typed(ARIA, "+who");
    let downs = [
        rig.core.newer(id(ARIA), None),
        rig.core.newer(id(ARIA), None),
    ];
    assert_eq!(
        (up.as_deref(), downs),
        (
            Some("one"),
            [Some("+who".to_owned()), Some("draft".to_owned())]
        )
    );
}

#[test]
fn the_fill_lands_during_a_walk() {
    let journal = [typed_event(ARIA, 1, "one")];
    let (rig, effects) = started(&journal);
    rig.send("two");
    let call = record_call(&rig);
    rig.record_answer(call, Ok(2));
    let up = rig.core.older(id(ARIA), None, "draft".to_owned());
    serve(&rig, &journal, effects);
    let up_again = rig.core.older(id(ARIA), None, String::new());
    let downs = [
        rig.core.newer(id(ARIA), None),
        rig.core.newer(id(ARIA), None),
    ];
    assert_eq!(
        (up.as_deref(), up_again.as_deref(), downs),
        (
            Some("two"),
            Some("one"),
            [Some("two".to_owned()), Some("draft".to_owned())]
        )
    );
}

// A resume needs no fill

#[test]
fn a_restart_of_the_server() {
    let rig = filled(&[typed_event(ARIA, 1, "one")]);
    rig.lose();
    rig.resume();
    let effects = rig.take().0;
    rig.typed(ARIA, "+who");
    assert_eq!(
        (steps(&effects), history(&rig, ARIA)),
        (vec![], strings(&["one", "+who"]))
    );
}

// A failed fill gives a warning and runs again

#[test]
fn the_server_refuses_the_read() {
    let journal = [typed_event(ARIA, 1, "one")];
    let (rig, _) = started(&journal);
    rig.send("two");
    let call = record_call(&rig);
    rig.record_answer(call, Ok(2));
    rig.search_fails("unavailable");
    assert_eq!(
        (
            rig.notices(ARIA, Level::Warning),
            history(&rig, ARIA),
            rig.snapshot().search_failed
        ),
        (
            strings(&["the input history of alpha/aria did not load: unavailable"]),
            strings(&["two"]),
            false
        )
    );
}

#[test]
fn a_fill_call_that_fails_when_the_stream_is_lost() {
    let journal = [typed_event(ARIA, 1, "one")];
    let (rig, _) = started(&journal);
    rig.lose();
    rig.search_fails("unavailable");
    let warnings = rig.notices(ARIA, Level::Warning);
    rig.resume();
    assert_eq!(
        (warnings, steps(&rig.take().0)),
        (vec![], vec![step(ARIA, FillKind::Typed, 2)])
    );
}

#[test]
fn the_fill_runs_again_after_a_resume() {
    let journal = [typed_event(ARIA, 1, "one")];
    let (rig, _) = started(&journal);
    rig.search_fails("unavailable");
    rig.lose();
    rig.resume();
    assert_eq!(steps(&rig.take().0), [step(ARIA, FillKind::Typed, 2)]);
}

#[test]
fn a_fill_that_runs_again_adds_no_text_twice() {
    let journal = [typed_event(ARIA, 1, "one")];
    let (rig, _) = started(&journal);
    rig.search_fails("unavailable");
    rig.send("two");
    let call = record_call(&rig);
    let two = rig.typed(ARIA, "two");
    rig.record_answer(call, Ok(two));
    rig.typed(ARIA, "+who");
    let journal = [
        journal[0].clone(),
        typed_event(ARIA, two, "two"),
        typed_event(ARIA, two + 1, "+who"),
    ];
    rig.lose();
    rig.resume();
    serve(&rig, &journal, Vec::new());
    let history = history(&rig, ARIA);
    let count = |text: &str| history.iter().filter(|each| *each == text).count();
    assert_eq!((count("two"), count("+who")), (1, 1));
}

#[test]
fn a_fill_that_runs_again_reads_no_sent_line() {
    let journal = [sent_event(ARIA, 1, "old")];
    let (rig, _) = started(&journal);
    rig.search_fails("unavailable");
    rig.send("two");
    let call = record_call(&rig);
    rig.take();
    let two = rig.typed(ARIA, "two");
    rig.record_answer(call, Ok(two));
    rig.give_event(sent_event(ARIA, two + 1, "two"));
    let journal = [
        journal[0].clone(),
        typed_event(ARIA, two, "two"),
        sent_event(ARIA, two + 1, "two"),
    ];
    rig.lose();
    rig.resume();
    serve(&rig, &journal, Vec::new());
    assert_eq!(history(&rig, ARIA), ["two"]);
}

/// One step of the property test of the own events.
#[derive(Clone, Debug)]
enum Act {
    /// The user sends a new text.
    Send,
    /// The server writes the event of the oldest call of `RecordTyped` that it did not take.
    Write,
    /// The answer of the oldest call that the server wrote comes.
    Answer,
    /// The oldest call that the server did not take fails, and writes no event.
    Fail,
    /// The stream gives the next event of the journal.
    Stream,
    /// Another client records a new text.
    Other,
    /// The server answers the oldest step of the fill.
    Step,
    /// The oldest step of the fill fails.
    StepFails,
    /// The stream ends and resumes.
    Resume,
    /// The stream gives a Reset to the same journal, or to a new and empty one.
    Reset { same: bool },
}

fn act() -> impl Strategy<Value = Act> {
    prop_oneof![
        3 => Just(Act::Send),
        3 => Just(Act::Write),
        3 => Just(Act::Answer),
        1 => Just(Act::Fail),
        4 => Just(Act::Stream),
        3 => Just(Act::Other),
        3 => Just(Act::Step),
        1 => Just(Act::StepFails),
        1 => Just(Act::Resume),
        1 => any::<bool>().prop_map(|same| Act::Reset { same }),
    ]
}

/// The server of the property test: its journal, and the calls and events on their way.
#[derive(Default)]
struct Server {
    journal: Vec<Event>,
    /// The number of the journal, which a Reset to a new journal raises.
    id: u64,
    /// The calls of `RecordTyped` that the server did not take: each with its text.
    calls: Vec<(TypedId, String)>,
    /// The answers on their way: the call and the number of its event.
    answers: Vec<(TypedId, u64)>,
    /// The count of the events of the journal that the stream gave.
    streamed: usize,
    /// The steps of the fill on their way.
    steps: Vec<Effect>,
    /// The count of the texts so far, which names each new text.
    texts: u64,
    /// The texts that the user sent since the last Reset.
    sent: Vec<String>,
}

impl Server {
    /// Takes the effects of the core.
    fn take(&mut self, rig: &Rig) {
        let effects = rig.take().0;
        self.steps.extend(steps(&effects));
        for effect in rig.take_recorded() {
            if let Effect::RecordTyped { call, text, .. } = effect {
                self.calls.push((call, text));
            }
        }
    }

    fn append(&mut self, text: &str) -> u64 {
        let seq = self.journal.len() as u64 + 1;
        self.journal.push(typed_event(ARIA, seq, text));
        seq
    }

    fn act(&mut self, rig: &Rig, act: &Act) {
        match act {
            Act::Send => {
                self.texts += 1;
                let text = format!("o{}", self.texts);
                rig.send(&text);
                self.sent.push(text);
            }
            Act::Write => {
                if !self.calls.is_empty() {
                    let (call, text) = self.calls.remove(0);
                    let seq = self.append(&text);
                    self.answers.push((call, seq));
                }
            }
            Act::Answer => {
                if !self.answers.is_empty() {
                    let (call, seq) = self.answers.remove(0);
                    rig.record_answer(call, Ok(seq));
                }
            }
            Act::Fail => {
                if !self.calls.is_empty() {
                    let (call, _) = self.calls.remove(0);
                    rig.record_answer(call, Err("unavailable"));
                }
            }
            Act::Stream => {
                if let Some(event) = self.journal.get(self.streamed) {
                    rig.give_event(event.clone());
                    self.streamed += 1;
                }
            }
            Act::Other => {
                self.texts += 1;
                self.append(&format!("x{}", self.texts));
            }
            Act::Step => {
                if !self.steps.is_empty() {
                    let step = self.steps.remove(0);
                    let (events, next) = page_of(&step, &self.journal, 3).expect("a step");
                    rig.found_in(&self.id.to_string(), events, next, 0);
                }
            }
            Act::StepFails => {
                if !self.steps.is_empty() {
                    self.steps.remove(0);
                    rig.search_fails("unavailable");
                }
            }
            Act::Resume => {
                rig.lose();
                rig.resume();
            }
            Act::Reset { same } => {
                if !same {
                    self.journal.clear();
                    self.id += 1;
                }
                self.sent.clear();
                self.streamed = self.journal.len();
                rig.reset_to(&self.id.to_string(), self.journal.len() as u64);
                rig.list(&[ARIA]);
            }
        }
        self.take(rig);
    }

    /// Gives each call, answer, event and step on its way, and resumes once so that a failed
    /// fill runs again.
    fn drain(&mut self, rig: &Rig) {
        for resumed in [false, true] {
            if resumed {
                self.act(rig, &Act::Resume);
            }
            while !(self.calls.is_empty()
                && self.answers.is_empty()
                && self.streamed == self.journal.len()
                && self.steps.is_empty())
            {
                for act in [Act::Write, Act::Answer, Act::Stream, Act::Step] {
                    self.act(rig, &act);
                }
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn own_events_enter_once(acts in prop::collection::vec(act(), 1..80)) {
        let rig = Rig::new();
        let mut server = Server::default();
        rig.reset_to("0", 0);
        rig.list(&[ARIA]);
        server.take(&rig);
        for act in &acts {
            server.act(&rig, act);
        }
        server.drain(&rig);
        let history = history(&rig, ARIA);
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        for text in &history {
            *counts.entry(text).or_default() += 1;
        }
        let mut wanted: BTreeMap<&str, usize> = BTreeMap::new();
        for text in server
            .sent
            .iter()
            .map(String::as_str)
            .chain(server.journal.iter().map(|event| event.text.as_str()))
        {
            wanted.insert(text, 1);
        }
        prop_assert_eq!(counts, wanted, "the history is {:?}", history);
    }
}

/// The calls and the texts of the effects `RecordTyped` since the last call.
fn record_calls(rig: &Rig) -> Vec<(TypedId, WorldId, String)> {
    rig.take();
    let recorded = rig.take_recorded().into_iter();
    recorded
        .map(|effect| match effect {
            Effect::RecordTyped {
                call, world, text, ..
            } => (call, world.id(), text),
            other => panic!("not a record: {other:?}"),
        })
        .collect()
}

/// The server numbers the typed texts as their calls arrive, and two calls have no order.
#[test]
fn a_typed_text_waits_for_the_answer_of_the_one_before_it() {
    let rig = Rig::new();
    rig.list(&[ARIA]);
    rig.send("one");
    rig.send("two");
    let first = record_calls(&rig);
    let [(call, _, text)] = &first[..] else {
        panic!("not one record: {first:?}");
    };
    rig.record_answer(*call, Ok(1));
    assert_eq!(
        (text.as_str(), recorded(&rig)),
        ("one", vec![pair(ARIA, "two")])
    );
}

/// The world gets another id while its call is with the server, and another world then holds the
/// old id and has a call too. Each answer lets the next text of its own world go.
#[test]
fn another_world_gets_the_id_of_a_world_with_a_call() {
    const CARA: &str = "alpha/cara";
    let rig = Rig::new();
    rig.list(&[ARIA]);
    rig.send("one");
    rig.send("two");
    let aria = record_call(&rig);
    rig.reset(0);
    let list = |worlds| rig.port.feed(Input::Listed(Ok(worlds)));
    list(vec![listed_as(ARIA, other_id(ARIA))]);
    list(vec![
        listed_as(ARIA, other_id(ARIA)),
        listed_as(CARA, id(ARIA)),
    ]);
    rig.focus(CARA);
    rig.send("three");
    rig.send("four");
    let cara = record_call(&rig);
    let mut next: Vec<Vec<_>> = Vec::new();
    for call in [aria, cara] {
        rig.record_answer(call, Ok(1));
        let calls = record_calls(&rig).into_iter();
        next.push(calls.map(|(_, world, text)| (world, text)).collect());
    }
    assert_eq!(
        next,
        [
            vec![(other_id(ARIA), "two".to_owned())],
            vec![(id(ARIA), "four".to_owned())]
        ]
    );
}

/// The order of the typed texts matters in one world only.
#[test]
fn a_call_with_no_answer_delays_no_other_world() {
    let rig = Rig::new();
    rig.list(&[ARIA, BRYN]);
    rig.send("one");
    rig.focus(BRYN);
    rig.send("two");
    assert_eq!(recorded(&rig), [pair(ARIA, "one"), pair(BRYN, "two")]);
}
