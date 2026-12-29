//! The search of the journal and the lines around a line: the calls of the core, their pages, and
//! what the snapshot says.

mod support;

use mu_client::fake::Asked;
use mu_config::theme::Color;
use mu_model::{
    AroundInfo, Changed, Effect, FindResult, FoundLine, Input, SearchFrom, SearchInfo, SearchKinds,
    StatePart, StyleRun, TextStyle, Toward,
};
use mu_proto::{EachWorld, Event, EventKind, LineKind, SearchLinesRequest, Source, World};

use support::{
    ARIA, BRYN, Rig, game_line, game_lines, id, listed, named, parts, searches_of, sent_event,
};

/// Starts a search of `alpha/aria` for `text`.
fn search(rig: &Rig, text: &str) {
    rig.core
        .search(Some(id(ARIA)), text.to_owned(), SearchKinds::All);
}

/// The call of `SearchLines` for the lines of `alpha/aria` that match `query`.
fn call(query: &str, from: SearchFrom, limit: u32) -> Effect {
    Effect::SearchLines {
        world: Some(named(ARIA)),
        query: query.to_owned(),
        kinds: SearchKinds::All,
        from,
        limit,
    }
}

/// The calls of `SearchLines` that the core asks for.
fn calls(rig: &Rig) -> Vec<Effect> {
    searches_of(&rig.take().0)
}

/// The numbers of the events of the lines of the search.
fn seqs(rig: &Rig) -> Vec<u64> {
    let lines = rig.core.search_page(None, 1000).into_iter();
    lines.map(|line| line.seq).collect()
}

/// The text of each line of the search.
fn texts(rig: &Rig) -> Vec<String> {
    let lines = rig.core.search_page(None, 1000).into_iter();
    lines.map(|line| line.text).collect()
}

/// The one line of the search for `dragon` after the answer `event`.
fn found(event: Event) -> FoundLine {
    let rig = Rig::new();
    search(&rig, "dragon");
    rig.found(vec![event], 0, 1);
    let [line] = <[FoundLine; 1]>::try_from(rig.core.search_page(None, 1000)).expect("one line");
    line
}

fn info(rig: &Rig) -> SearchInfo {
    rig.snapshot().search.expect("an open search")
}

/// A search with the text `dragon` that holds the lines `a dragon`, `two dragons` and
/// `dragon three`, with no call out.
fn three_lines() -> Rig {
    let rig = Rig::new();
    search(&rig, "dragon");
    let texts = ["dragon three", "two dragons", "a dragon"];
    let events = (1..=3).rev().zip(texts);
    rig.found(
        events
            .map(|(seq, text)| game_line(ARIA, seq, text))
            .collect(),
        0,
        1,
    );
    rig.take();
    rig
}

/// A search that holds `count` lines, whose last answer named the next number `next`. No call is
/// out.
fn holding(count: u64, next: u64) -> Rig {
    let rig = Rig::new();
    search(&rig, "");
    let (mut newest, mut left) = (next + count, count);
    while left > 0 {
        let size = left.min(100);
        rig.found(game_lines((newest - size..newest).rev()), newest - size, 1);
        (newest, left) = (newest - size, left - size);
        if size < 100 {
            // The step has fewer than 100 lines, so it reads on. A failed call ends it.
            rig.search_fails("down");
            assert_eq!(rig.core.take_search_failure().as_deref(), Some("down"));
        } else if left > 0 {
            rig.core.search_more();
        }
    }
    rig.take();
    rig
}

/// A core whose world `alpha/aria` has the line break `line_break`.
fn with_a_line_break(line_break: &str) -> Rig {
    let rig = Rig::new();
    rig.port.feed(Input::Listed(Ok(vec![World {
        line_break: Some(line_break.to_owned()),
        ..listed(ARIA)
    }])));
    rig
}

/// The numbers of the events of the lines around a line.
fn around_seqs(rig: &Rig) -> Vec<u64> {
    let lines = rig.core.around_page(None, 1000).into_iter();
    lines.map(|line| line.seq).collect()
}

/// The lines around the event 50 of `alpha/aria`: the events 1 to 50, after an answer with no
/// line for the newer side. No call is out.
fn around_fifty() -> Rig {
    let rig = Rig::new();
    rig.core.around(id(ARIA), 50, SearchKinds::All);
    rig.found(game_lines((1..=50).rev()), 0, 1);
    rig.found(Vec::new(), 0, 1);
    rig.take();
    rig
}

/// The lines around the event 2000 of `alpha/aria`: the 1000 events 1901 to 2900. The journal
/// holds older lines. No call is out.
fn around_a_thousand() -> Rig {
    let rig = Rig::new();
    rig.core.around(id(ARIA), 2000, SearchKinds::All);
    rig.found(game_lines((1901..=2000).rev()), 1901, 1);
    rig.found(game_lines(2001..=2100), 2100, 1);
    for first in (2101..2900).step_by(100) {
        rig.core.around_more(Toward::Newer);
        rig.found(game_lines(first..first + 100), first + 99, 1);
    }
    rig.take();
    rig
}

/// Whether one of `changes` names `part`.
fn names(changes: &[Changed], part: StatePart) -> bool {
    let mut named = changes.iter();
    named.any(|change| matches!(change, Changed::Parts(parts) if parts.contains(&part)))
}

#[test]
fn a_search() {
    let rig = Rig::new();
    search(&rig, "dragon");
    let (effects, _) = rig.take();
    rig.found(vec![game_line(ARIA, 1, "a dragon")], 0, 1);
    assert_eq!(
        (searches_of(&effects), rig.changed()),
        (
            vec![call("dragon", SearchFrom::Newest, 100)],
            vec![parts(&[StatePart::Search])]
        )
    );
}

#[tokio::test]
async fn a_search_of_all_the_worlds() {
    let rig = Rig::new();
    rig.take();
    rig.core
        .search(None, "dragon".to_owned(), SearchKinds::Sent);
    let mut server = rig.serve();
    assert_eq!(
        server.asked().await,
        Asked::SearchLines(SearchLinesRequest {
            scope: Some(EachWorld::default().into()),
            query: "dragon".to_owned(),
            kinds: vec![LineKind::LINE_KIND_SENT.into()],
            limit: 100,
            ..Default::default()
        })
    );
}

#[test]
fn a_new_search_replaces_the_one_before_it() {
    let rig = Rig::new();
    search(&rig, "dragon");
    rig.found(vec![game_line(ARIA, 1, "a dragon")], 0, 1);
    let before = texts(&rig);
    search(&rig, "cave");
    rig.found(Vec::new(), 0, 1);
    assert_eq!(
        (before, texts(&rig)),
        (vec!["a dragon".to_owned()], Vec::new())
    );
}

#[test]
fn the_fields_of_a_line() {
    let event = Event {
        time_ms: 1234,
        ..game_line(ARIA, 5, "a dragon")
    };
    assert_eq!(
        found(event),
        FoundLine {
            seq: 5,
            world: id(ARIA),
            world_name: ARIA.to_owned(),
            time_ms: 1234,
            sent: false,
            text: "a dragon".to_owned(),
            runs: Vec::new(),
            left_out: false,
            // The characters 3 to 8, counted from 1.
            matched: vec![2, 3, 4, 5, 6, 7],
        }
    );
}

#[test]
fn the_newest_line_last() {
    let rig = Rig::new();
    search(&rig, "");
    rig.found(game_lines([9, 7, 4]), 0, 1);
    assert_eq!(seqs(&rig), [4, 7, 9]);
}

#[test]
fn a_page_ends_before_an_event() {
    let rig = Rig::new();
    search(&rig, "");
    rig.found(game_lines([9, 7, 4, 2]), 0, 1);
    let page = rig.core.search_page(Some(9), 2).into_iter();
    assert_eq!(page.map(|line| line.seq).collect::<Vec<_>>(), [4, 7]);
}

#[test]
fn a_sent_line() {
    let event = Event {
        kind: EventKind::EVENT_KIND_INPUT.into(),
        source: Source::SOURCE_PLAYER.into(),
        ..game_line(ARIA, 1, "say dragon")
    };
    assert!(found(event).sent);
}

#[test]
fn a_sent_text_of_two_lines() {
    let rig = with_a_line_break("%r");
    search(&rig, "sits");
    let event = Event {
        kind: EventKind::EVENT_KIND_INPUT.into(),
        source: Source::SOURCE_PLAYER.into(),
        ..game_line(ARIA, 1, "Aria waves.%rShe sits down.")
    };
    rig.found(vec![event], 0, 1);
    let [line] = <[FoundLine; 1]>::try_from(rig.core.search_page(None, 1)).expect("one line");
    assert_eq!(
        (line.text.as_str(), line.matched),
        ("Aria waves.\nShe sits down.", vec![16, 17, 18, 19])
    );
}

#[test]
fn a_line_break_with_a_hidden_character() {
    let rig = with_a_line_break("%\u{202e}r");
    search(&rig, "");
    let event = Event {
        kind: EventKind::EVENT_KIND_INPUT.into(),
        source: Source::SOURCE_PLAYER.into(),
        ..game_line(ARIA, 1, "Aria\u{202e} waves.%\u{202e}rShe sits%r down.")
    };
    rig.found(vec![event], 0, 1);
    assert_eq!(texts(&rig), ["Aria waves.\nShe sits%r down."]);
}

/// The screen shows a sign for U+10EEEE, and an escape code takes the text after ESC.
#[test]
fn a_line_break_that_the_plain_text_changes() {
    for (line_break, text) in [("\u{10EEEE}", "one\u{10EEEE}two"), ("%r", "one\u{1b}%rtwo")] {
        let rig = with_a_line_break(line_break);
        search(&rig, "");
        rig.found(vec![sent_event(ARIA, 1, text)], 0, 1);
        let texts = texts(&rig);
        let rows: Vec<&str> = texts[0].split('\n').collect();
        assert!(
            rows.len() == 2 && rows[0].starts_with("one") && rows[1] == "two",
            "{line_break:?}: {texts:?}"
        );
    }
}

#[test]
fn a_line_of_the_game_keeps_the_text_of_a_line_break() {
    let rig = with_a_line_break("%r");
    search(&rig, "");
    rig.found(vec![game_line(ARIA, 1, "say %r")], 0, 1);
    assert_eq!(texts(&rig), ["say %r"]);
}

#[test]
fn a_line_with_a_color() {
    let line = found(game_line(ARIA, 1, "\x1b[31ma dragon\x1b[0m"));
    let red = TextStyle {
        fg: Color::Named(1),
        ..TextStyle::default()
    };
    assert_eq!(
        (line.text.as_str(), line.runs),
        (
            "a dragon",
            vec![StyleRun {
                start: 0,
                end: 8,
                style: red
            }]
        )
    );
}

#[test]
fn the_newest_search_wins() {
    let rig = Rig::new();
    for text in ["d", "dr", "dra"] {
        search(&rig, text);
    }
    let first = calls(&rig);
    rig.found(vec![game_line(ARIA, 1, "d")], 0, 1);
    assert_eq!(
        (first, calls(&rig), texts(&rig)),
        (
            vec![call("d", SearchFrom::Newest, 100)],
            vec![call("dra", SearchFrom::Newest, 100)],
            Vec::new()
        )
    );
}

#[test]
fn a_search_that_waits_goes_before_the_lines_around_a_line() {
    let rig = Rig::new();
    search(&rig, "d");
    search(&rig, "dr");
    rig.core.around(id(ARIA), 5, SearchKinds::All);
    rig.take();
    rig.found(vec![game_line(ARIA, 1, "d")], 0, 1);
    let second = calls(&rig);
    rig.found(vec![game_line(ARIA, 2, "dr")], 0, 1);
    assert_eq!(
        (second, calls(&rig), texts(&rig)),
        (
            vec![call("dr", SearchFrom::Newest, 100)],
            vec![call("", SearchFrom::Before(6), 100)],
            vec!["dr".to_owned()]
        )
    );
}

#[test]
fn the_lines_of_the_search_before_stay_until_a_line_comes() {
    let rig = three_lines();
    search(&rig, "drag");
    rig.take();
    // The call read to the event 7 and found no line, so the read goes on.
    rig.found(Vec::new(), 7, 1);
    let (kept, info) = (seqs(&rig), info(&rig));
    let next = calls(&rig);
    rig.found(vec![game_line(ARIA, 2, "two dragons")], 0, 1);
    assert_eq!(
        (kept, info.earlier, next, seqs(&rig)),
        (
            vec![1, 2, 3],
            true,
            vec![call("drag", SearchFrom::Before(7), 100)],
            vec![2]
        )
    );
}

#[test]
fn the_lines_of_the_search_before_go_at_the_end_of_the_journal() {
    let rig = three_lines();
    search(&rig, "drake");
    rig.found(Vec::new(), 0, 1);
    let info = info(&rig);
    assert_eq!(
        (seqs(&rig), info.earlier, info.reading),
        (Vec::new(), false, false)
    );
}

#[test]
fn a_read_in_two_calls() {
    let rig = Rig::new();
    search(&rig, "dragon");
    rig.take();
    rig.found(Vec::new(), 7, 1234);
    let info = info(&rig);
    assert_eq!(
        (calls(&rig), info.reading, info.reached_ms),
        (
            vec![call("dragon", SearchFrom::Before(7), 100)],
            true,
            Some(1234)
        )
    );
}

#[test]
fn each_answer_of_a_read_is_a_change() {
    let rig = Rig::new();
    search(&rig, "dragon");
    rig.found(Vec::new(), 7, 1234);
    rig.take();
    // The answer holds no line and the same time, and the search still reads.
    rig.found(Vec::new(), 3, 1234);
    assert_eq!(rig.changed(), [parts(&[StatePart::Search])]);
}

#[test]
fn a_step_in_two_calls_asks_for_the_rest() {
    let rig = Rig::new();
    search(&rig, "");
    rig.take();
    rig.found(game_lines((8..38).rev()), 7, 1);
    assert_eq!(calls(&rig), [call("", SearchFrom::Before(7), 70)]);
}

#[test]
fn the_end_of_the_journal() {
    let rig = Rig::new();
    search(&rig, "");
    rig.take();
    rig.found(game_lines([3, 2, 1]), 0, 1);
    let info = info(&rig);
    assert_eq!(
        (calls(&rig), info.reading, info.more),
        (Vec::new(), false, false)
    );
}

#[test]
fn a_full_step_ends_the_read() {
    let rig = holding(100, 40);
    let info = info(&rig);
    assert_eq!((info.lines, info.reading, info.more), (100, false, true));
}

#[test]
fn more_lines() {
    let rig = holding(100, 40);
    rig.core.search_more();
    assert_eq!(calls(&rig), [call("", SearchFrom::Before(40), 100)]);
}

#[test]
fn more_lines_near_the_limit() {
    let rig = holding(950, 40);
    rig.core.search_more();
    assert_eq!(
        (info(&rig).lines, calls(&rig)),
        (950, vec![call("", SearchFrom::Before(40), 50)])
    );
}

#[test]
fn the_limit_of_a_search() {
    let rig = holding(1000, 40);
    rig.core.search_more();
    let info = info(&rig);
    assert_eq!(
        (info.lines, info.more, calls(&rig)),
        (1000, true, Vec::new())
    );
}

#[test]
fn a_second_request_for_more_makes_no_second_call() {
    let rig = holding(100, 40);
    rig.core.search_more();
    rig.core.search_more();
    assert_eq!(calls(&rig).len(), 1);
}

#[test]
fn the_server_is_gone() {
    let rig = three_lines();
    search(&rig, "cave");
    rig.take();
    rig.search_fails("the server is gone");
    let reasons = [(); 2].map(|()| rig.core.take_search_failure());
    assert_eq!(
        (reasons, seqs(&rig), calls(&rig), info(&rig).reading),
        (
            [Some("the server is gone".to_owned()), None],
            vec![1, 2, 3],
            Vec::new(),
            false
        )
    );
}

#[test]
fn a_failure_while_a_newer_search_waits() {
    let rig = Rig::new();
    search(&rig, "d");
    search(&rig, "dr");
    rig.take();
    rig.search_fails("down");
    let reasons = [(); 2].map(|()| rig.core.take_search_failure());
    assert_eq!(
        (reasons, calls(&rig)),
        ([Some("down".to_owned()), None], Vec::new())
    );
}

#[test]
fn a_failure_names_the_search() {
    let rig = three_lines();
    search(&rig, "cave");
    rig.take();
    rig.search_fails("down");
    assert_eq!(
        (rig.changed(), rig.snapshot().search_failed),
        (vec![parts(&[StatePart::Search])], true)
    );
}

#[test]
fn more_after_a_failure_makes_the_call_again() {
    let rig = three_lines();
    search(&rig, "cave");
    rig.search_fails("down");
    rig.take();
    rig.core.search_more();
    assert_eq!(calls(&rig), [call("cave", SearchFrom::Newest, 100)]);
}

#[test]
fn the_two_calls() {
    let rig = Rig::new();
    rig.core.around(id(ARIA), 50, SearchKinds::All);
    let first = calls(&rig);
    rig.found(game_lines([50, 49]), 0, 1);
    assert_eq!(
        (first, calls(&rig)),
        (
            vec![call("", SearchFrom::Before(51), 100)],
            vec![call("", SearchFrom::After(50), 100)]
        )
    );
}

#[test]
fn a_search_waits_between_the_two_calls_of_the_lines_around_a_line() {
    let rig = Rig::new();
    rig.core.around(id(ARIA), 50, SearchKinds::All);
    search(&rig, "dragon");
    rig.take();
    rig.found(game_lines([50, 49]), 0, 1);
    let second = calls(&rig);
    rig.found(Vec::new(), 0, 1);
    assert_eq!(
        (second, calls(&rig)),
        (
            vec![call("dragon", SearchFrom::Newest, 100)],
            vec![call("", SearchFrom::After(50), 100)]
        )
    );
}

#[test]
fn a_request_for_older_lines_waits_behind_the_newer_side() {
    let rig = Rig::new();
    rig.core.around(id(ARIA), 250, SearchKinds::All);
    rig.found(game_lines((151..=250).rev()), 151, 1);
    rig.take();
    // The call for the newer side runs.
    rig.core.around_more(Toward::Older);
    let during = calls(&rig);
    rig.found(game_lines(251..=300), 0, 1);
    assert_eq!(
        (during, calls(&rig)),
        (Vec::new(), vec![call("", SearchFrom::Before(151), 100)])
    );
}

#[test]
fn a_world_that_does_not_show() {
    let rig = Rig::new();
    rig.list(&[ARIA]);
    rig.take();
    rig.core.around(id(BRYN), 50, SearchKinds::All);
    assert_eq!(calls(&rig), []);
    assert_eq!(rig.core.snapshot().around, None);
}

#[test]
fn the_search_stays() {
    let rig = three_lines();
    rig.core.around(id(ARIA), 2, SearchKinds::All);
    rig.core.around_close();
    assert_eq!(seqs(&rig), [1, 2, 3]);
}

#[test]
fn the_order_of_the_journal() {
    let rig = Rig::new();
    rig.core.around(id(ARIA), 50, SearchKinds::All);
    rig.found(game_lines([50, 49]), 0, 1);
    rig.found(game_lines([51]), 0, 1);
    let lines = rig.core.around_page(None, 1000);
    let matched = lines.iter().any(|line| !line.matched.is_empty());
    assert_eq!((around_seqs(&rig), matched), (vec![49, 50, 51], false));
}

#[test]
fn an_answer_for_the_lines_around_a_line_names_them() {
    let rig = Rig::new();
    rig.core.around(id(ARIA), 50, SearchKinds::All);
    rig.take();
    rig.found(game_lines([50, 49]), 0, 1);
    assert_eq!(rig.changed(), [parts(&[StatePart::Around])]);
}

#[test]
fn a_side_reads_on_to_100_lines() {
    let rig = Rig::new();
    rig.core.around(id(ARIA), 50, SearchKinds::All);
    rig.take();
    rig.found(game_lines((21..=50).rev()), 20, 1);
    assert_eq!(calls(&rig), [call("", SearchFrom::Before(20), 70)]);
}

#[test]
fn newer_lines() {
    let rig = around_fifty();
    rig.core.around_more(Toward::Newer);
    assert_eq!(calls(&rig), [call("", SearchFrom::After(50), 100)]);
}

#[test]
fn older_lines() {
    let rig = Rig::new();
    rig.core.around(id(ARIA), 250, SearchKinds::All);
    rig.found(game_lines((151..=250).rev()), 151, 1);
    rig.found(Vec::new(), 0, 1);
    rig.take();
    rig.core.around_more(Toward::Older);
    assert_eq!(calls(&rig), [call("", SearchFrom::Before(151), 100)]);
}

#[test]
fn no_older_line_makes_no_call() {
    let rig = around_fifty();
    rig.core.around_more(Toward::Older);
    let around = rig.snapshot().around.expect("open lines");
    assert_eq!((around.older, calls(&rig)), (false, Vec::new()));
}

#[test]
fn the_limit_of_the_lines() {
    let rig = around_a_thousand();
    let before = around_seqs(&rig);
    rig.core.around_more(Toward::Older);
    rig.found(game_lines((1801..=1900).rev()), 1801, 1);
    assert_eq!(
        (before, around_seqs(&rig)),
        (
            (1901..=2900).collect::<Vec<_>>(),
            (1801..=2800).collect::<Vec<_>>()
        )
    );
}

#[test]
fn newer_lines_after_a_drop_start_at_the_newest_line() {
    let rig = around_a_thousand();
    rig.core.around_more(Toward::Older);
    rig.found(game_lines((1801..=1900).rev()), 1801, 1);
    rig.take();
    rig.core.around_more(Toward::Newer);
    assert_eq!(calls(&rig), [call("", SearchFrom::After(2800), 100)]);
}

#[test]
fn older_lines_after_a_drop_start_at_the_oldest_line() {
    let rig = around_a_thousand();
    rig.core.around_more(Toward::Newer);
    rig.found(game_lines(2901..=3000), 3000, 1);
    rig.take();
    rig.core.around_more(Toward::Older);
    assert_eq!(
        (around_seqs(&rig).first().copied(), calls(&rig)),
        (Some(2001), vec![call("", SearchFrom::Before(2001), 100)])
    );
}

#[test]
fn a_restored_journal() {
    let rig = three_lines();
    rig.reset_to("other", 0);
    assert_eq!(
        (
            names(&rig.changed(), StatePart::Search),
            rig.snapshot().search
        ),
        (true, None)
    );
}

#[test]
fn a_restored_journal_ends_the_lines_around_a_line() {
    let rig = around_fifty();
    rig.reset_to("other", 0);
    assert_eq!(
        (
            names(&rig.changed(), StatePart::Around),
            rig.snapshot().around
        ),
        (true, None)
    );
}

#[test]
fn the_same_journal_keeps_the_search() {
    let rig = three_lines();
    rig.reset(0);
    assert_eq!(seqs(&rig), [1, 2, 3]);
}

#[test]
fn an_answer_of_another_journal() {
    let rig = holding(3, 40);
    rig.core.search_more();
    rig.found_in("other", game_lines([39]), 0, 1);
    let snapshot = rig.snapshot();
    assert_eq!((snapshot.search, snapshot.search_failed), (None, false));
}

#[test]
fn an_answer_from_before_a_new_journal_is_dropped() {
    let rig = holding(3, 40);
    rig.core.search_more();
    rig.reset_to("other", 0);
    rig.take();
    search(&rig, "dragon");
    // The answer of the call from before the new journal.
    rig.found(game_lines([39]), 0, 1);
    assert_eq!(
        (texts(&rig), calls(&rig)),
        (Vec::new(), vec![call("dragon", SearchFrom::Newest, 100)])
    );
}

#[test]
fn a_world_that_leaves_ends_its_search() {
    let rig = three_lines();
    rig.core.around(id(ARIA), 2, SearchKinds::All);
    rig.list(&[BRYN]);
    let snapshot = rig.snapshot();
    assert_eq!((snapshot.search, snapshot.around), (None, None));
}

#[test]
fn a_world_that_leaves_keeps_a_search_of_all_the_worlds() {
    let rig = Rig::new();
    rig.core.search(None, String::new(), SearchKinds::All);
    rig.found(game_lines([3, 2, 1]), 0, 1);
    rig.list(&[BRYN]);
    assert_eq!(seqs(&rig), [1, 2, 3]);
}

#[test]
fn an_open_search() {
    let rig = three_lines();
    let snapshot = rig.snapshot();
    assert_eq!(
        (snapshot.search.map(|search| search.lines), snapshot.around),
        (Some(3), None)
    );
}

#[test]
fn the_open_lines_around_a_line() {
    let rig = around_fifty();
    let snapshot = rig.snapshot();
    assert_eq!(
        (snapshot.search, snapshot.around.map(|around| around.lines)),
        (None, Some(50))
    );
}

#[test]
fn a_search_answer_while_the_lines_around_wait() {
    let rig = Rig::new();
    search(&rig, "dragon");
    rig.core.around(id(ARIA), 5, SearchKinds::All);
    rig.take();
    // The read of the search did not reach the end, so it goes on behind the request that waits.
    rig.found(vec![game_line(ARIA, 9, "a dragon")], 7, 1);
    let (second, reading) = (calls(&rig), info(&rig).reading);
    rig.found(game_lines([5, 4]), 0, 1);
    assert_eq!(
        (texts(&rig), second, reading, calls(&rig)),
        (
            vec!["a dragon".to_owned()],
            vec![call("", SearchFrom::Before(6), 100)],
            true,
            vec![call("dragon", SearchFrom::Before(7), 99)]
        )
    );
}

#[test]
fn a_closed_search_takes_no_answer() {
    let rig = Rig::new();
    search(&rig, "dragon");
    rig.core.search_close();
    rig.found(vec![game_line(ARIA, 1, "a dragon")], 0, 1);
    assert_eq!((rig.snapshot().search, texts(&rig)), (None, Vec::new()));
}

#[test]
fn a_failed_call_for_the_lines_around_a_line() {
    let rig = around_fifty();
    rig.core.around_more(Toward::Newer);
    rig.take();
    rig.search_fails("down");
    let around = rig.snapshot().around.expect("open lines");
    assert_eq!(
        (
            rig.core.take_search_failure().as_deref(),
            around.lines,
            around.reading,
            calls(&rig)
        ),
        (Some("down"), 50, false, Vec::new())
    );
}

/// The call of [`call`] with `kinds`.
fn call_of(kinds: SearchKinds, query: &str, from: SearchFrom, limit: u32) -> Effect {
    Effect::SearchLines {
        world: Some(named(ARIA)),
        query: query.to_owned(),
        kinds,
        from,
        limit,
    }
}

/// The lines of `kinds` around the event 50 of `alpha/aria`, with the search text `dragon`: the
/// events 40 to 60, of which the lines 45 and 55 hold `dragon`. No call is out.
fn forty_to_sixty(kinds: SearchKinds) -> Rig {
    let rig = Rig::new();
    let line = |seq: u64| match seq {
        45 | 55 => game_line(ARIA, seq, "a dragon"),
        _ => game_line(ARIA, seq, &format!("t{seq}")),
    };
    rig.core.around(id(ARIA), 50, kinds);
    rig.found((40..=50).rev().map(line).collect(), 0, 1);
    rig.found((51..=60).map(line).collect(), 0, 1);
    rig.core.around_text("dragon".to_owned());
    rig.take();
    rig
}

fn around_info(rig: &Rig) -> AroundInfo {
    rig.snapshot().around.expect("open lines around a line")
}

/// Whether a find runs, and what the last find gave.
fn find_of(rig: &Rig) -> (bool, Option<FindResult>) {
    let info = around_info(rig);
    (info.finding, info.found)
}

/// The text and the matched characters of each line around a line.
fn around_matched(rig: &Rig) -> Vec<(String, Vec<u32>)> {
    let lines = rig.core.around_page(None, 1000).into_iter();
    lines.map(|line| (line.text, line.matched)).collect()
}

/// The places of the characters 3 to 8 of a text, which `dragon` has in `a dragon`.
const DRAGON: [u32; 6] = [2, 3, 4, 5, 6, 7];

// A search can ask for the IC lines

#[test]
fn the_call_of_a_search_for_ic_lines() {
    let rig = Rig::new();
    rig.core
        .search(Some(id(ARIA)), "dragon".to_owned(), SearchKinds::Ic);
    assert_eq!(
        calls(&rig),
        [call_of(SearchKinds::Ic, "dragon", SearchFrom::Newest, 100)]
    );
}

#[test]
fn the_next_page() {
    let rig = Rig::new();
    rig.core
        .search(Some(id(ARIA)), String::new(), SearchKinds::Ic);
    rig.found(game_lines((101..=200).rev()), 101, 1);
    rig.take();
    rig.core.search_more();
    assert_eq!(
        calls(&rig),
        [call_of(SearchKinds::Ic, "", SearchFrom::Before(101), 100)]
    );
}

#[test]
fn a_search_for_kinds_stays_as_it_was() {
    let rig = Rig::new();
    rig.core
        .search(Some(id(ARIA)), String::new(), SearchKinds::Game);
    assert_eq!(
        calls(&rig),
        [call_of(SearchKinds::Game, "", SearchFrom::Newest, 100)]
    );
}

// The lines around a line have kinds

#[test]
fn the_ic_lines_around_an_event() {
    let rig = Rig::new();
    rig.core.around(id(ARIA), 50, SearchKinds::Ic);
    let first = calls(&rig);
    rig.found(game_lines([50, 49]), 0, 1);
    assert_eq!(
        (first, calls(&rig)),
        (
            vec![call_of(SearchKinds::Ic, "", SearchFrom::Before(51), 100)],
            vec![call_of(SearchKinds::Ic, "", SearchFrom::After(50), 100)]
        )
    );
}

#[test]
fn older_ic_lines() {
    let rig = Rig::new();
    rig.core.around(id(ARIA), 50, SearchKinds::Ic);
    // The step of the older side ends with 11 lines, because a failed call ends it.
    rig.found(game_lines((40..=50).rev()), 40, 1);
    rig.search_fails("down");
    rig.take();
    rig.core.around_more(Toward::Older);
    assert_eq!(
        calls(&rig),
        [call_of(SearchKinds::Ic, "", SearchFrom::Before(40), 100)]
    );
}

#[test]
fn the_sent_lines_around_an_event() {
    let rig = Rig::new();
    rig.core.around(id(ARIA), 50, SearchKinds::Sent);
    assert_eq!(
        calls(&rig),
        [call_of(SearchKinds::Sent, "", SearchFrom::Before(51), 100)]
    );
}

// The core opens the newest lines of a world

#[test]
fn the_newest_lines() {
    let rig = Rig::new();
    rig.core.around_newest(id(ARIA), SearchKinds::All);
    let first = calls(&rig);
    rig.found(game_lines([9, 8, 7]), 0, 1);
    assert_eq!(
        (first, calls(&rig), around_seqs(&rig)),
        (
            vec![call("", SearchFrom::Newest, 100)],
            vec![],
            vec![7, 8, 9]
        )
    );
}

#[test]
fn newer_lines_after_the_newest() {
    let rig = Rig::new();
    rig.core.around_newest(id(ARIA), SearchKinds::All);
    rig.found(game_lines((1..=50).rev()), 0, 1);
    rig.take();
    rig.core.around_more(Toward::Newer);
    assert_eq!(calls(&rig), [call("", SearchFrom::After(50), 100)]);
}

#[test]
fn newer_lines_after_an_answer_with_no_line() {
    let rig = Rig::new();
    rig.core.around_newest(id(ARIA), SearchKinds::All);
    rig.take();
    rig.found(Vec::new(), 60, 1);
    let older = calls(&rig);
    rig.found(game_lines((1..=50).rev()), 0, 1);
    rig.take();
    rig.core.around_more(Toward::Newer);
    assert_eq!(
        (older, calls(&rig)),
        (
            vec![call("", SearchFrom::Before(60), 100)],
            vec![call("", SearchFrom::After(50), 100)]
        )
    );
}

#[test]
fn newer_lines_after_a_failed_read_of_the_newest_lines() {
    let rig = Rig::new();
    rig.core.around_newest(id(ARIA), SearchKinds::All);
    rig.take();
    rig.search_fails("no journal");
    rig.core.around_more(Toward::Newer);
    let first = calls(&rig);
    rig.found(Vec::new(), 60, 1);
    rig.take();
    rig.search_fails("no journal");
    rig.core.around_more(Toward::Newer);
    assert_eq!(
        (first, calls(&rig)),
        (
            vec![call("", SearchFrom::Newest, 100)],
            vec![call("", SearchFrom::Before(60), 100)]
        )
    );
}

#[test]
fn the_newest_lines_of_a_world_that_does_not_show() {
    let rig = Rig::new();
    rig.list(&[ARIA]);
    rig.take();
    rig.core.around_newest(id(BRYN), SearchKinds::All);
    assert_eq!((calls(&rig), rig.snapshot().around), (vec![], None));
}

// The lines around a line take a search text

#[test]
fn the_matched_characters_of_a_held_line() {
    let rig = Rig::new();
    rig.core.around(id(ARIA), 2, SearchKinds::All);
    let lines = vec![game_line(ARIA, 2, "two"), game_line(ARIA, 1, "a dragon")];
    rig.found(lines, 0, 1);
    rig.found(Vec::new(), 0, 1);
    rig.take();
    rig.core.around_text("dragon".to_owned());
    let (effects, changes) = rig.take();
    let named: Vec<Changed> = changes.into_iter().map(|change| change.what).collect();
    assert_eq!(
        (effects, named, around_matched(&rig)),
        (
            vec![],
            vec![parts(&[StatePart::Around])],
            vec![
                ("a dragon".to_owned(), DRAGON.to_vec()),
                ("two".to_owned(), vec![])
            ]
        )
    );
}

#[test]
fn an_empty_search_text() {
    let rig = Rig::new();
    rig.core.around(id(ARIA), 1, SearchKinds::All);
    rig.found(vec![game_line(ARIA, 1, "a dragon")], 0, 1);
    rig.core.around_text("dragon".to_owned());
    rig.core.around_text(String::new());
    assert_eq!(around_matched(&rig), [("a dragon".to_owned(), vec![])]);
}

#[test]
fn the_text_stays_for_new_lines() {
    let rig = Rig::new();
    rig.core.around(id(ARIA), 50, SearchKinds::All);
    rig.found(game_lines((41..=50).rev()), 41, 1);
    rig.search_fails("down");
    rig.core.around_text("dragon".to_owned());
    rig.core.around_more(Toward::Older);
    rig.found(vec![game_line(ARIA, 40, "two dragons")], 0, 1);
    let oldest = around_matched(&rig).into_iter().next();
    assert_eq!(
        oldest,
        Some(("two dragons".to_owned(), vec![4, 5, 6, 7, 8, 9]))
    );
}

// The core finds the next line that matches

#[test]
fn a_find_toward_older_lines() {
    let rig = forty_to_sixty(SearchKinds::All);
    rig.core.around_find(Some(50), Toward::Older);
    assert_eq!(calls(&rig), [call("dragon", SearchFrom::Before(50), 1)]);
}

#[test]
fn a_find_that_gives_a_held_line() {
    let rig = forty_to_sixty(SearchKinds::All);
    rig.core.around_find(Some(50), Toward::Older);
    rig.take();
    rig.found(vec![game_line(ARIA, 45, "a dragon")], 44, 1);
    assert_eq!(
        (calls(&rig), find_of(&rig)),
        (vec![], (false, Some(FindResult::Line(45))))
    );
}

#[test]
fn a_find_that_gives_a_line_far_away() {
    let rig = forty_to_sixty(SearchKinds::All);
    rig.core.around_find(Some(50), Toward::Older);
    rig.take();
    rig.found(vec![game_line(ARIA, 7, "a dragon")], 6, 1);
    let (older, before_the_lines) = (calls(&rig), find_of(&rig));
    rig.found(
        vec![game_line(ARIA, 7, "a dragon"), game_line(ARIA, 6, "t6")],
        0,
        1,
    );
    let newer = calls(&rig);
    rig.found(game_lines([8]), 0, 1);
    assert_eq!(
        (older, before_the_lines, newer),
        (
            vec![call("", SearchFrom::Before(8), 100)],
            (true, None),
            vec![call("", SearchFrom::After(7), 100)]
        )
    );
    assert_eq!(
        (find_of(&rig), around_matched(&rig), calls(&rig)),
        (
            (false, Some(FindResult::Line(7))),
            vec![
                ("t6".to_owned(), vec![]),
                ("a dragon".to_owned(), DRAGON.to_vec()),
                ("t8".to_owned(), vec![])
            ],
            vec![]
        )
    );
}

#[test]
fn a_find_toward_newer_lines() {
    let rig = forty_to_sixty(SearchKinds::All);
    rig.core.around_find(Some(50), Toward::Newer);
    assert_eq!(calls(&rig), [call("dragon", SearchFrom::After(50), 1)]);
}

#[test]
fn a_find_that_gives_no_line() {
    let rig = forty_to_sixty(SearchKinds::All);
    rig.core.around_find(Some(50), Toward::Older);
    rig.found(Vec::new(), 0, 1);
    assert_eq!(
        (find_of(&rig), around_seqs(&rig)),
        (
            (false, Some(FindResult::NoLine(Toward::Older))),
            (40..=60).collect::<Vec<u64>>()
        )
    );
}

#[test]
fn a_find_with_no_event() {
    let rig = Rig::new();
    rig.core.around_newest(id(ARIA), SearchKinds::All);
    rig.found(Vec::new(), 0, 1);
    rig.core.around_text("dragon".to_owned());
    rig.take();
    rig.core.around_find(None, Toward::Older);
    assert_eq!(calls(&rig), [call("dragon", SearchFrom::Newest, 1)]);
}

#[test]
fn a_find_with_an_empty_search_text() {
    let rig = forty_to_sixty(SearchKinds::All);
    rig.core.around_text(String::new());
    rig.take();
    rig.core.around_find(Some(50), Toward::Older);
    assert_eq!((calls(&rig), find_of(&rig)), (vec![], (false, None)));
}

#[test]
fn a_find_with_a_search_text_of_one_space() {
    let rig = forty_to_sixty(SearchKinds::All);
    rig.core.around_text(" ".to_owned());
    rig.take();
    rig.core.around_find(Some(50), Toward::Older);
    assert_eq!(calls(&rig), [call(" ", SearchFrom::Before(50), 1)]);
}

#[test]
fn a_find_for_the_ic_lines() {
    let rig = forty_to_sixty(SearchKinds::Ic);
    rig.core.around_find(Some(50), Toward::Older);
    assert_eq!(
        calls(&rig),
        [call_of(
            SearchKinds::Ic,
            "dragon",
            SearchFrom::Before(50),
            1
        )]
    );
}

// A find reads on and the newest find wins

#[test]
fn a_find_in_two_calls() {
    let rig = forty_to_sixty(SearchKinds::All);
    rig.core.around_find(Some(50), Toward::Older);
    rig.take();
    rig.found(Vec::new(), 30, 1);
    assert_eq!(
        (calls(&rig), find_of(&rig)),
        (
            vec![call("dragon", SearchFrom::Before(30), 1)],
            (true, None)
        )
    );
}

#[test]
fn three_quick_finds() {
    let rig = forty_to_sixty(SearchKinds::All);
    let mut before_the_answer = Vec::new();
    for text in ["d", "dr", "dra"] {
        rig.core.around_text(text.to_owned());
        rig.core.around_find(Some(50), Toward::Older);
        before_the_answer.extend(calls(&rig));
    }
    // The answer to the find for `d` names the event 45, which the lines hold.
    rig.found(vec![game_line(ARIA, 45, "a dragon")], 44, 1);
    assert_eq!(
        (before_the_answer, find_of(&rig), calls(&rig)),
        (
            vec![call("d", SearchFrom::Before(50), 1)],
            (true, None),
            vec![call("dra", SearchFrom::Before(50), 1)]
        )
    );
}

#[test]
fn a_second_find_for_the_same_text_drops_the_answer_of_the_first() {
    let rig = forty_to_sixty(SearchKinds::All);
    rig.core.around_find(Some(50), Toward::Older);
    rig.core.around_find(Some(50), Toward::Newer);
    rig.take();
    rig.found(vec![game_line(ARIA, 45, "a dragon")], 44, 1);
    assert_eq!(
        (find_of(&rig), calls(&rig)),
        ((true, None), vec![call("dragon", SearchFrom::After(50), 1)])
    );
}

#[test]
fn a_closed_view_drops_the_find() {
    let rig = forty_to_sixty(SearchKinds::All);
    rig.core.around_find(Some(50), Toward::Older);
    rig.take();
    rig.core.around_close();
    rig.found(vec![game_line(ARIA, 7, "a dragon")], 6, 1);
    assert_eq!((calls(&rig), rig.snapshot().around), (vec![], None));
}

// A failed call of a search gives its reason

#[test]
fn a_find_that_fails() {
    let rig = forty_to_sixty(SearchKinds::All);
    rig.core.around_find(Some(50), Toward::Older);
    rig.search_fails("the server is gone");
    assert_eq!(
        (
            rig.core.take_search_failure().as_deref(),
            around_seqs(&rig),
            find_of(&rig)
        ),
        (
            Some("the server is gone"),
            (40..=60).collect::<Vec<u64>>(),
            (false, None)
        )
    );
}

// A snapshot says what a search holds

#[test]
fn open_lines_with_no_find() {
    let rig = around_fifty();
    assert_eq!(find_of(&rig), (false, None));
}
