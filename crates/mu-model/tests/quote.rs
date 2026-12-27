//! The quote: lines of the journal that go back to the game as texts.

mod support;

use std::time::Duration;

use mu_model::{Effect, FoundLine, Input, Level, QuoteEnds, QuotePlan};
use mu_proto::{QuoteValues, World, WorldState};
use proptest::prelude::*;
use support::{ARIA, BRYN, Rig, send_of, sends_of};

/// The quote values `prefix`, `escape`, `max_bytes` and `wait_ms`, as the server gives them.
fn values(prefix: &str, escape: &[(&str, &str)], max_bytes: u32, wait_ms: u32) -> QuoteValues {
    QuoteValues {
        prefix: prefix.to_owned(),
        escape: escape
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect(),
        max_bytes,
        wait_ms,
        ..Default::default()
    }
}

/// Quote values with a size limit of `max_bytes`, and no wait.
fn limit(max_bytes: u32) -> QuoteValues {
    values("", &[], max_bytes, 0)
}

/// A core whose connected world `alpha/aria` has `line_break` and `quote`. The world `beta/bryn`
/// is connected too, with no line break and no quote value.
fn aria(line_break: Option<&str>, quote: Option<QuoteValues>) -> Rig {
    let rig = Rig::new();
    let connected = |name: &str| World {
        name: name.to_owned(),
        state: WorldState::WORLD_STATE_CONNECTED.into(),
        ..Default::default()
    };
    let aria = World {
        line_break: line_break.map(str::to_owned),
        quote: quote.into(),
        ..connected(ARIA)
    };
    rig.port
        .feed(Input::Listed(Ok(vec![aria, connected(BRYN)])));
    rig.take();
    rig
}

/// The line of the game with the event `seq` of `world`.
fn game(world: &str, seq: u64, text: &str) -> FoundLine {
    FoundLine {
        seq,
        world: world.to_owned(),
        time_ms: 0,
        sent: false,
        text: text.to_owned(),
        runs: Vec::new(),
        left_out: false,
        matched: Vec::new(),
    }
}

/// Lines of the game of `alpha/aria` with `texts`, in the order of the journal.
fn lines(texts: &[&str]) -> Vec<FoundLine> {
    (1..)
        .zip(texts)
        .map(|(seq, text)| game(ARIA, seq, text))
        .collect()
}

/// Gives the quote of `lines` for `world` with `prefix` to the core. If the core took it, the
/// server takes each text, and each wait ends at once: the texts that the server got, in order.
fn quoted(rig: &Rig, world: &str, lines: Vec<FoundLine>, prefix: &str) -> Option<Vec<String>> {
    quoted_with(rig, world, lines, prefix, &QuoteEnds::default())
}

/// As [`quoted`], with the header and the footer `ends`.
fn quoted_with(
    rig: &Rig,
    world: &str,
    lines: Vec<FoundLine>,
    prefix: &str,
    ends: &QuoteEnds,
) -> Option<Vec<String>> {
    let core = &rig.core;
    if !core.quote(world.to_owned(), lines, prefix.to_owned(), ends.clone()) {
        return None;
    }
    let mut texts = Vec::new();
    loop {
        let effects = rig.take().0;
        if let Some(send) = send_of(&effects) {
            texts.push(send.text().to_owned());
            rig.accept(&send);
        } else if let Some(Effect::PacedWait { world, run, .. }) = effects.first() {
            rig.port.feed(Input::PacedWait {
                world: world.clone(),
                run: *run,
            });
        } else {
            return Some(texts);
        }
    }
}

/// The texts of the quote of the lines `texts` of `alpha/aria` with `prefix`.
fn quote(rig: &Rig, texts: &[&str], prefix: &str) -> Option<Vec<String>> {
    quoted(rig, ARIA, lines(texts), prefix)
}

/// No header and no footer.
fn none() -> QuoteEnds {
    QuoteEnds::default()
}

fn ends(header: &str, footer: &str) -> QuoteEnds {
    QuoteEnds {
        header: header.to_owned(),
        footer: footer.to_owned(),
    }
}

/// `values` with the header and the footer `ends` of the world.
fn with_ends(values: QuoteValues, ends: QuoteEnds) -> QuoteValues {
    QuoteValues {
        header: ends.header,
        footer: ends.footer,
        ..values
    }
}

fn owned(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| (*text).to_owned()).collect()
}

/// The text of the warning that shows.
fn warning(rig: &Rig) -> String {
    let alert = rig.alert().expect("a warning");
    assert_eq!(alert.level, Level::Warning);
    alert.text
}

// A quote takes lines of the game of one world

#[test]
fn the_order_of_the_journal() {
    let rig = aria(None, None);
    let lines = vec![
        game(ARIA, 9, "nine"),
        game(ARIA, 4, "four"),
        game(ARIA, 9, "nine"),
    ];
    assert_eq!(
        quoted(&rig, ARIA, lines, ""),
        Some(owned(&["four", "nine"]))
    );
}

#[test]
fn a_sent_line() {
    let rig = aria(None, None);
    let sent = FoundLine {
        sent: true,
        ..game(ARIA, 2, "look")
    };
    let took = quoted(&rig, ARIA, vec![game(ARIA, 1, "one"), sent], "");
    assert_eq!((took, rig.take().0), (None, vec![]));
}

#[test]
fn a_line_of_another_world() {
    let rig = aria(None, None);
    let took = quoted(&rig, ARIA, vec![game(BRYN, 1, "one")], "");
    assert_eq!((took, rig.take().0), (None, vec![]));
}

// A quote is plain text

#[test]
fn no_color() {
    let rig = aria(None, None);
    assert_eq!(
        quote(&rig, &["\u{1b}[31ma dragon"], ""),
        Some(owned(&["a dragon"]))
    );
}

#[test]
fn the_escape_table() {
    let escape = [("%", "\\%"), ("\\", "\\\\")];
    let rig = aria(None, Some(values("", &escape, 0, 0)));
    assert_eq!(
        quote(&rig, &["50% of a\\b"], "@emit %"),
        Some(owned(&["@emit %50\\% of a\\\\b"]))
    );
}

#[test]
fn a_character_with_no_key() {
    let rig = aria(None, Some(values("", &[("[", "\\[")], 0, 0)));
    assert_eq!(quote(&rig, &["é ] x"], ""), Some(owned(&["é ] x"])));
}

// With no groups each line is one text

#[test]
fn three_lines_and_an_empty_line() {
    let rig = aria(Some("%r"), None);
    assert_eq!(
        quote(&rig, &["one", "", "  ", "two"], "@emit "),
        Some(owned(&["@emit one", "@emit two"]))
    );
}

#[test]
fn an_escape_of_the_space() {
    let rig = aria(None, Some(values("", &[(" ", "%b")], 0, 0)));
    assert_eq!(quote(&rig, &["a b", "  "], ""), Some(owned(&["a%bb"])));
}

#[test]
fn a_size_limit_and_no_line_break() {
    let rig = aria(None, Some(limit(100)));
    assert_eq!(
        quote(&rig, &["one", "two"], ""),
        Some(owned(&["one", "two"]))
    );
}

// Lines join into groups under the size limit

#[test]
fn two_groups() {
    let rig = aria(Some("%r"), Some(limit(20)));
    assert_eq!(
        quote(&rig, &["aaaa", "bbbb", "cccc"], "@emit "),
        Some(owned(&["@emit aaaa\nbbbb", "@emit cccc"]))
    );
}

#[test]
fn a_size_that_equals_the_limit() {
    let rig = aria(Some("%r"), Some(limit(16)));
    assert_eq!(
        quote(&rig, &["aaaa", "bbbb"], "@emit "),
        Some(owned(&["@emit aaaa\nbbbb"]))
    );
}

#[test]
fn one_byte_over_the_limit() {
    let rig = aria(Some("%r"), Some(limit(15)));
    assert_eq!(
        quote(&rig, &["aaaa", "bbbb"], "@emit "),
        Some(owned(&["@emit aaaa", "@emit bbbb"]))
    );
}

#[test]
fn the_size_counts_bytes_after_the_escape() {
    let texts = |max_bytes| {
        let rig = aria(Some("%r"), Some(values("", &[("%", "\\%")], max_bytes, 0)));
        quote(&rig, &["é%", "ab"], "")
    };
    assert_eq!(
        (texts(8), texts(7)),
        (Some(owned(&["é\\%\nab"])), Some(owned(&["é\\%", "ab"])))
    );
}

// A line that is longer than the limit goes alone

#[test]
fn a_long_line_between_two_short_lines() {
    let rig = aria(Some("%r"), Some(limit(12)));
    let long = "x".repeat(30);
    assert_eq!(
        quote(&rig, &["ab", &long, "cd"], "@emit "),
        Some(owned(&["@emit ab", &format!("@emit {long}"), "@emit cd"]))
    );
}

// A group keeps an empty line only inside it

#[test]
fn an_empty_line_between_two_paragraphs() {
    let rig = aria(Some("%r"), Some(limit(100)));
    assert_eq!(
        quote(&rig, &["", "one", "", "two", ""], ""),
        Some(owned(&["one\n\ntwo"]))
    );
}

#[test]
fn an_empty_line_at_the_edge_of_a_group() {
    let rig = aria(Some("%r"), Some(limit(6)));
    assert_eq!(
        quote(&rig, &["aaaa", "", "bbbb"], ""),
        Some(owned(&["aaaa", "bbbb"]))
    );
}

// A quote has limits

#[test]
fn the_count_of_the_lines() {
    let rig = aria(None, None);
    let of = |world: &str, count: u64| (1..=count).map(|seq| game(world, seq, "x")).collect();
    let took = [
        rig.core
            .quote(ARIA.to_owned(), of(ARIA, 1000), String::new(), none()),
        rig.core
            .quote(BRYN.to_owned(), of(BRYN, 1001), String::new(), none()),
    ];
    let warning = warning(&rig);
    assert!(warning.contains("at most 1000 lines"), "{warning}");
    assert_eq!(took, [true, false]);
}

#[test]
fn the_prefix() {
    let rig = aria(None, None);
    let took = |world: &str, prefix: String| {
        let lines = vec![game(world, 1, "one")];
        rig.core.quote(world.to_owned(), lines, prefix, none())
    };
    assert_eq!(
        [
            took(ARIA, "é".repeat(64)),
            took(BRYN, "é".repeat(65)),
            took(BRYN, "say\t".to_owned())
        ],
        [true, false, false]
    );
}

#[test]
fn only_empty_lines() {
    let rig = aria(None, None);
    let took = quote(&rig, &["", "   "], "");
    let warning = warning(&rig);
    assert!(warning.contains("no line to send"), "{warning}");
    assert_eq!(took, None);
}

// A quote can have a header and a footer

#[test]
fn a_header_and_a_footer_around_two_lines() {
    let rig = aria(None, None);
    let ends = ends("replay starts", "replay ends");
    assert_eq!(
        quoted_with(&rig, ARIA, lines(&["one", "two"]), "@emit ", &ends),
        Some(owned(&[
            "@emit replay starts",
            "@emit one",
            "@emit two",
            "@emit replay ends"
        ]))
    );
}

#[test]
fn a_header_with_groups() {
    let rig = aria(Some("%r"), Some(limit(100)));
    let ends = ends("replay starts", "");
    assert_eq!(
        quoted_with(&rig, ARIA, lines(&["one", "two"]), "", &ends),
        Some(owned(&["replay starts", "one\ntwo"]))
    );
}

#[test]
fn a_header_that_is_longer_than_the_size_limit() {
    let rig = aria(Some("%r"), Some(limit(10)));
    let header = "x".repeat(30);
    assert_eq!(
        quoted_with(&rig, ARIA, lines(&["one"]), "", &ends(&header, "")),
        Some(owned(&[&header, "one"]))
    );
}

#[test]
fn a_header_with_a_key_of_the_escape_table() {
    let rig = aria(None, Some(values("", &[("%", "\\%")], 0, 0)));
    assert_eq!(
        quoted_with(&rig, ARIA, lines(&["5%"]), "", &ends("%chreplay", "")),
        Some(owned(&["%chreplay", "5\\%"]))
    );
}

#[test]
fn the_header_of_the_world_and_a_quote_with_none() {
    let of_world = with_ends(limit(0), ends("replay starts", ""));
    let rig = aria(None, Some(of_world));
    assert_eq!(quote(&rig, &["one"], ""), Some(owned(&["one"])));
}

// A header and a footer have limits

#[test]
fn the_edges_of_a_header_and_a_footer() {
    type Place = fn(&str) -> QuoteEnds;
    let places: [(&str, Place); 2] = [
        ("header", |text| ends(text, "")),
        ("footer", |text| ends("", text)),
    ];
    for (name, place) in places {
        for (text, good) in [
            ("é".repeat(256), true),
            ("é".repeat(257), false),
            ("a\t".to_owned(), false),
        ] {
            let rig = aria(None, None);
            let took = quoted_with(&rig, ARIA, lines(&["one"]), "", &place(&text));
            assert_eq!(took.is_some(), good, "{name} {text:?}");
            if !good {
                let warning = warning(&rig);
                let named = format!("the {name} of a quote");
                assert!(warning.contains(&named), "{text:?}: {warning}");
            }
        }
    }
}

#[test]
fn a_thousand_lines_with_a_header_and_a_footer() {
    let rig = aria(None, None);
    let lines = (1..=1000).map(|seq| game(ARIA, seq, "x")).collect();
    let ends = ends("replay starts", "replay ends");
    assert!(rig.core.quote(ARIA.to_owned(), lines, String::new(), ends));
}

#[test]
fn only_empty_lines_between_a_header_and_a_footer() {
    let rig = aria(None, None);
    let ends = ends("replay starts", "replay ends");
    let took = quoted_with(&rig, ARIA, lines(&[""]), "", &ends);
    let warning = warning(&rig);
    assert!(warning.contains("no line to send"), "{warning}");
    assert_eq!(took, None);
}

// A quote says its counts before it goes

/// The plan of the quote of the lines `texts` of `alpha/aria` with `prefix`.
fn plan(rig: &Rig, texts: &[&str], prefix: &str) -> QuotePlan {
    rig.core
        .quote_plan(ARIA.to_owned(), lines(texts), prefix.to_owned(), none())
}

fn plan_of(lines: u32, texts: u32, wait_ms: u32, prefix: &str) -> QuotePlan {
    QuotePlan {
        lines,
        texts,
        wait_ms,
        prefix: prefix.to_owned(),
        ends: none(),
    }
}

#[test]
fn the_plan_of_a_quote() {
    let rig = aria(Some("%r"), Some(values("@emit ", &[], 20, 500)));
    let plan = plan(&rig, &["aaaa", "bbbb", "cccc", ""], "@emit ");
    assert_eq!((plan, rig.take().0), (plan_of(3, 2, 500, "@emit "), vec![]));
}

#[test]
fn the_plan_of_a_quote_with_a_header_and_a_footer() {
    let ends = ends("replay starts", "replay ends");
    let rig = aria(Some("%r"), Some(with_ends(limit(20), ends.clone())));
    let lines = lines(&["aaaa", "bbbb", "cccc"]);
    let prefix = "@emit ".to_owned();
    let plan = rig
        .core
        .quote_plan(ARIA.to_owned(), lines, prefix, ends.clone());
    assert_eq!((plan.lines, plan.texts, plan.ends), (5, 4, ends));
}

#[test]
fn the_plan_without_the_header_of_the_world() {
    let ends = ends("replay starts", "");
    let rig = aria(None, Some(with_ends(limit(0), ends.clone())));
    let plan = plan(&rig, &["one"], "");
    assert_eq!((plan.lines, plan.texts, plan.ends), (1, 1, ends));
}

#[test]
fn an_empty_line_inside_a_group_counts() {
    let rig = aria(Some("%r"), Some(limit(100)));
    assert_eq!(plan(&rig, &["one", "", "two"], ""), plan_of(3, 1, 0, ""));
}

#[test]
fn a_world_with_no_quote_value() {
    let rig = aria(None, None);
    assert_eq!(plan(&rig, &["one"], ""), plan_of(1, 1, 1000, ""));
}

#[test]
fn a_world_with_the_wait_0() {
    let rig = aria(None, Some(values("", &[], 0, 0)));
    assert_eq!(plan(&rig, &["one"], "").wait_ms, 0);
}

// A quote goes as a paced send

#[test]
fn the_texts_go_with_the_wait_of_the_world() {
    let rig = aria(None, Some(values("", &[], 0, 500)));
    let took = rig.core.quote(
        ARIA.to_owned(),
        lines(&["one", "two"]),
        "@emit ".to_owned(),
        none(),
    );
    let first = rig.take().0;
    rig.accept(&send_of(&first).expect("the send of the first text"));
    let after_answer = rig.take().0;
    let [Effect::PacedWait { world, run, after }] = &after_answer[..] else {
        panic!("not one wait: {after_answer:?}");
    };
    rig.port.feed(Input::PacedWait {
        world: world.clone(),
        run: *run,
    });
    let pair = |text: &str| (ARIA.to_owned(), text.to_owned());
    assert_eq!(
        (took, sends_of(&first), *after, sends_of(&rig.take().0)),
        (
            true,
            vec![pair("@emit one")],
            Duration::from_millis(500),
            vec![pair("@emit two")]
        )
    );
}

#[test]
fn a_world_with_a_running_send() {
    let rig = aria(None, None);
    let texts = vec!["one".to_owned(), "two".to_owned()];
    assert!(rig.core.send_paced(ARIA.to_owned(), texts, 0));
    rig.take();
    assert_eq!(quote(&rig, &["one"], ""), None);
}

// A quote keeps each line, its order and the size limit, and its plan gives the same counts

/// The line break of the world of a case.
const BREAKS: [Option<&str>; 3] = [None, Some("%r"), Some("<br>")];

/// A quote that a property test gives to the core.
#[derive(Clone, Debug)]
struct Case {
    line_break: Option<&'static str>,
    max_bytes: u32,
    prefix: &'static str,
    /// The header and the footer.
    ends: (&'static str, &'static str),
    escape: Vec<(char, &'static str)>,
    /// The lines in the order of the journal, each with whether it is blank. A line that is not
    /// blank ends with its number, so it holds a digit, and no blank line and no value of the
    /// escape table holds one.
    lines: Vec<(String, bool)>,
    /// The order in which the client gives the lines.
    order: Vec<usize>,
}

fn line() -> impl Strategy<Value = (String, bool)> {
    let blank = prop::sample::select(vec!["", " ", "  ", "\u{a0}"]);
    let characters = prop::sample::select(vec!['a', 'b', ' ', '%', '\\', 'é', '\u{a0}']);
    prop_oneof![
        1 => blank.prop_map(|text| (text.to_owned(), true)),
        2 => prop::collection::vec(characters, 0..8)
            .prop_map(|characters| (characters.into_iter().collect(), false)),
    ]
}

fn case() -> impl Strategy<Value = Case> {
    let keys = prop::sample::select(vec![' ', '%', '\\', 'é', '\u{a0}']);
    let replacements = prop::sample::select(vec!["%b", "\\%", "\\\\", "e", "%%%"]);
    let lines = prop::collection::vec(line(), 1..14).prop_flat_map(|lines| {
        let order: Vec<usize> = (0..lines.len()).collect();
        (Just(lines), Just(order).prop_shuffle())
    });
    (
        prop::sample::select(BREAKS.to_vec()),
        0..40u32,
        prop::sample::select(vec!["", "@emit ", "é "]),
        // Each one can hold a key of the escape table, and be longer than the size limit.
        (
            prop::sample::select(vec![
                "",
                "-- % é --",
                "a header longer than the size limit is",
            ]),
            prop::sample::select(vec![
                "",
                "-- \\ --",
                "a footer longer than the size limit is",
            ]),
        ),
        prop::collection::btree_map(keys, replacements, 0..4),
        lines,
    )
        .prop_map(
            |(line_break, max_bytes, prefix, ends, escape, (lines, order))| Case {
                line_break,
                max_bytes,
                prefix,
                ends,
                escape: escape.into_iter().collect(),
                lines: (0..)
                    .zip(lines)
                    .map(|(number, (text, blank))| {
                        let text = if blank {
                            text
                        } else {
                            format!("{text}{number}")
                        };
                        (text, blank)
                    })
                    .collect(),
                order,
            },
        )
}

impl Case {
    fn rig(&self) -> Rig {
        let escape: Vec<(String, &str)> = self
            .escape
            .iter()
            .map(|(key, value)| (key.to_string(), *value))
            .collect();
        let escape: Vec<(&str, &str)> = escape
            .iter()
            .map(|(key, value)| (key.as_str(), *value))
            .collect();
        aria(
            self.line_break,
            Some(values("", &escape, self.max_bytes, 0)),
        )
    }

    /// The lines as the client gives them.
    fn given(&self) -> Vec<FoundLine> {
        let line = |index: &usize| {
            let seq = u64::try_from(*index).expect("a small index") + 1;
            game(ARIA, seq, &self.lines[*index].0)
        };
        self.order.iter().map(line).collect()
    }

    /// The plan of the quote with no header and no footer, and the texts that the server got.
    fn run(&self) -> (QuotePlan, Vec<String>) {
        self.run_with(&none())
    }

    /// The plan of the quote with `ends`, and the texts that the server got.
    fn run_with(&self, ends: &QuoteEnds) -> (QuotePlan, Vec<String>) {
        let rig = self.rig();
        let prefix = self.prefix.to_owned();
        let plan = rig
            .core
            .quote_plan(ARIA.to_owned(), self.given(), prefix, ends.clone());
        let texts = quoted_with(&rig, ARIA, self.given(), self.prefix, ends);
        (plan, texts.unwrap_or_default())
    }

    /// The lines of `text` of the quote: its parts between two line feeds, after the prefix.
    fn parts<'a>(&self, text: &'a str) -> Vec<&'a str> {
        let lines = text.strip_prefix(self.prefix).unwrap_or(text);
        lines.split('\n').collect()
    }

    /// `text` with each key of the escape table replaced.
    fn escaped(&self, text: &str) -> String {
        let replace = |character: char| {
            let found = self.escape.iter().find(|(key, _)| *key == character);
            found.map_or_else(|| character.to_string(), |(_, value)| (*value).to_owned())
        };
        text.chars().map(replace).collect()
    }
}

proptest! {
    #[test]
    fn a_group_is_under_the_limit_or_one_line(case in case()) {
        let (_, texts) = case.run();
        let line_break = case.line_break.map_or(0, str::len);
        for text in &texts {
            let feeds = text.matches('\n').count();
            let at_game = text.len() - feeds + feeds * line_break;
            let max_bytes = usize::try_from(case.max_bytes).expect("a small limit");
            prop_assert!(feeds == 0 || at_game <= max_bytes, "{text:?} has {at_game} bytes");
            prop_assert!(feeds == 0 || case.line_break.is_some(), "{text:?} has a line feed");
        }
    }

    #[test]
    fn the_texts_hold_each_line_in_order(case in case()) {
        let (_, texts) = case.run();
        let has_digit = |part: &str| part.chars().any(|character| character.is_ascii_digit());
        // The place in the lines of the journal.
        let mut next = 0;
        for text in &texts {
            let parts = case.parts(text);
            let edges = [parts.first(), parts.last()];
            prop_assert!(
                edges.iter().all(|part| part.is_some_and(|part| has_digit(part))),
                "{text:?} has a blank line at an edge"
            );
            for (index, part) in parts.iter().enumerate() {
                // The blank lines between two texts leave. Inside a text, each line stays.
                while index == 0 && case.lines.get(next).is_some_and(|(_, blank)| *blank) {
                    next += 1;
                }
                let expected = case.lines.get(next).map(|(line, _)| case.escaped(line));
                prop_assert_eq!(Some((*part).to_owned()), expected, "in {:?}", texts);
                next += 1;
            }
        }
        prop_assert!(
            case.lines[next..].iter().all(|(_, blank)| *blank),
            "{texts:?} lack a line"
        );
    }

    #[test]
    fn the_plan_counts_the_texts_of_the_quote(case in case()) {
        let (plan, texts) = case.run_with(&ends(case.ends.0, case.ends.1));
        let lines: usize = texts.iter().map(|text| case.parts(text).len()).sum();
        prop_assert_eq!(
            (plan.texts, plan.lines),
            (u32::try_from(texts.len()).expect("few texts"), u32::try_from(lines).expect("few lines"))
        );
    }

    #[test]
    fn a_header_and_a_footer_change_no_other_text(case in case()) {
        let (_, lines) = case.run();
        let (_, texts) = case.run_with(&ends(case.ends.0, case.ends.1));
        let end = |text: &str| (!text.is_empty()).then(|| format!("{}{text}", case.prefix));
        let mut expected = lines;
        if !expected.is_empty() {
            expected.splice(0..0, end(case.ends.0));
            expected.extend(end(case.ends.1));
        }
        prop_assert_eq!(texts, expected);
    }
}
