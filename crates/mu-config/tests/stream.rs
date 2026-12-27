//! The names of streams and the lists of patterns over them.

use mu_config::layout::{BlockName, OutputTable};
use mu_config::stream::{MAIN, NOTICES, Pattern, Patterns, StreamName, Streams};
use proptest::prelude::*;
use support::{glob, name_of};

mod support;

fn name(text: &str) -> StreamName {
    StreamName::new(text).unwrap_or_else(|error| panic!("{text}: {error}"))
}

fn texts(streams: &Streams) -> Vec<&str> {
    streams.names().iter().map(StreamName::as_str).collect()
}

#[test]
fn a_stream_name_follows_the_name_rule() {
    assert_eq!(name("chan-public").as_str(), "chan-public");
}

#[test]
fn a_stream_name_in_upper_case() {
    assert_eq!(name("Chan-Public").as_str(), "chan-public");
}

#[test]
fn an_id_in_upper_case() {
    assert_eq!(
        BlockName::new("Comms").map(|block| block.to_string()),
        Ok("comms".to_owned())
    );
}

#[test]
fn a_stream_name_that_is_a_word() {
    assert!(StreamName::new("with").is_err());
}

#[test]
fn a_stream_name_of_64_characters() {
    assert!(StreamName::new(&"a".repeat(64)).is_ok());
}

#[test]
fn a_stream_name_of_65_characters() {
    let error = StreamName::new(&"a".repeat(65)).expect_err("65 characters");
    assert!(error.contains("64"), "{error}");
}

#[test]
fn a_stream_name_with_an_underscore() {
    assert_eq!(name("RP_request").as_str(), "rp_request");
}

#[test]
fn the_errors_of_a_bad_character_name_the_underscore() {
    let name = StreamName::new("a.b").expect_err("a dot");
    let pattern = Pattern::new("a.b").expect_err("a dot");
    assert!(
        name.contains("- and _") && pattern.contains("- and _"),
        "{name}; {pattern}"
    );
}

#[test]
fn streams_hold_one_to_eight() {
    let eight = (1..=8).map(|n| name(&format!("s{n}")));
    let nine = (1..=9).map(|n| name(&format!("s{n}")));
    assert_eq!(
        (
            Streams::new(Vec::new()).is_err(),
            Streams::new(eight).is_ok(),
            Streams::new(nine).is_err()
        ),
        (true, true, true)
    );
}

#[test]
fn streams_drop_a_name_twice() {
    let streams = Streams::new([name("pages"), name("main"), name("pages")]).expect("two names");
    assert_eq!(texts(&streams), ["pages", "main"]);
}

#[test]
fn the_main_streams() {
    assert_eq!(texts(&Streams::main()), [MAIN]);
}

#[test]
fn streams_from_the_wire_with_no_name() {
    assert_eq!(Streams::from_wire::<&str>(&[]), Streams::main());
}

#[test]
fn streams_from_the_wire_with_a_bad_name() {
    assert_eq!(Streams::from_wire(&["pages", "9bad"]), Streams::main());
}

#[test]
fn streams_from_the_wire_with_nine_names() {
    let nine: Vec<String> = (1..=9).map(|n| format!("s{n}")).collect();
    assert_eq!(Streams::from_wire(&nine), Streams::main());
}

#[test]
fn streams_from_the_wire_with_a_name_twice() {
    let mut names: Vec<String> = (1..=8).map(|n| format!("s{n}")).collect();
    names.push("s1".to_owned());
    assert_eq!(Streams::from_wire(&names).names().len(), 8);
}

#[test]
fn streams_from_the_wire_with_the_internal_stream() {
    assert_eq!(
        Streams::from_wire(&["__player_names"]),
        Streams::player_names()
    );
}

#[test]
fn streams_from_the_wire_with_another_internal_name() {
    assert_eq!(Streams::from_wire(&["__other"]), Streams::main());
}

fn pattern(text: &str) -> Pattern {
    Pattern::new(text).unwrap_or_else(|error| panic!("{text}: {error}"))
}

fn patterns(texts: &[&str]) -> Patterns {
    Patterns::new(texts).unwrap_or_else(|error| panic!("{texts:?}: {error:?}"))
}

#[test]
fn only_its_exact_name_matches_an_internal_stream() {
    let hidden = StreamName::player_names();
    let matched: Vec<bool> = ["*", "__*", "?_player_names", "__player_*", "__player_names"]
        .iter()
        .map(|text| pattern(text).matches(&hidden))
        .collect();
    assert_eq!(matched, [false, false, false, false, true]);
}

#[test]
fn a_glob_matches() {
    let list = patterns(&["chan-*", "page?"]);
    assert_eq!(
        ["chan-public", "pages", "main"].map(|text| list.matches(&name(text))),
        [true, true, false]
    );
}

#[test]
fn an_empty_list_matches_nothing() {
    assert!(!Patterns::default().matches(&name("main")));
}

#[test]
fn the_default_is_the_name_of_the_block() {
    let table = OutputTable::default();
    assert_eq!(
        ["comms", "main"].map(|text| table.takes(&name_of("comms"), &name(text))),
        [true, false]
    );
}

#[test]
fn the_default_of_main() {
    let table = OutputTable::default();
    assert_eq!(
        ["main", NOTICES, "pages"].map(|text| table.takes(&name_of(MAIN), &name(text))),
        [true, true, false]
    );
}

#[test]
fn a_pattern_in_upper_case() {
    assert_eq!(pattern("Chan-*").to_string(), "chan-*");
}

#[test]
fn an_exclusion_is_bad_and_names_omit() {
    let error = Pattern::new("!chan-ooc").expect_err("no `!`");
    assert!(error.contains("omit"), "{error}");
}

#[test]
fn an_empty_pattern_is_bad() {
    assert!(Pattern::new("").is_err());
}

#[test]
fn a_pattern_that_is_a_word_is_bad() {
    assert_eq!(
        (Pattern::new("at").is_err(), Pattern::new("Right").is_err()),
        (true, true)
    );
}

#[test]
fn a_digit_after_the_first_character_is_good() {
    assert_eq!(pattern("chan-1").as_str(), "chan-1");
}

#[test]
fn a_pattern_that_starts_with_a_digit_is_bad() {
    assert!(Pattern::new("30").is_err());
}

#[test]
fn a_reserved_pattern_is_bad() {
    assert_eq!(
        (
            Pattern::new("re:chan").is_err(),
            Pattern::new("/chan/").is_err()
        ),
        (true, true)
    );
}

#[test]
fn a_pattern_of_64_characters() {
    assert_eq!(
        (
            Pattern::new(&"a".repeat(64)).is_ok(),
            Pattern::new(&"a".repeat(65)).is_err()
        ),
        (true, true)
    );
}

#[test]
fn thirty_two_patterns_are_not_too_many() {
    let most = vec!["a"; 32];
    let more = vec!["a"; 33];
    assert_eq!(
        (Patterns::new(&most).is_ok(), Patterns::new(&more).is_err()),
        (true, true)
    );
}

#[test]
fn the_words_of_the_old_sentences_are_names() {
    for word in ["all", "worlds", "showing"] {
        assert!(StreamName::new(word).is_ok(), "{word}");
        assert!(Pattern::new(word).is_ok(), "{word}");
    }
}

#[test]
fn a_list_is_read_from_text_with_spaces_or_commas() {
    let read = Patterns::read("chan-*, pages  main,sent").expect("good");
    assert_eq!(read.to_texts(), ["chan-*", "pages", "main", "sent"]);
}

#[test]
fn nothing_and_a_hyphen_are_the_empty_list() {
    assert_eq!(
        (Patterns::read(""), Patterns::read(" - ")),
        (Ok(Patterns::default()), Ok(Patterns::default()))
    );
}

#[test]
fn a_bad_list_names_its_pattern() {
    let (word, _) = Patterns::read("pages !ooc").expect_err("bad");
    assert_eq!(word, "!ooc");
}

proptest! {
    #[test]
    fn any_order_of_the_patterns_matches_the_same(
        mut texts in prop::collection::vec(glob(), 1..5),
        seed in any::<u64>(),
        names in prop::collection::vec("[a-c][a-c0-9-]{0,4}", 1..8),
    ) {
        let Ok(list) = Patterns::new(&texts) else { return Ok(()); };
        let len = texts.len();
        texts.rotate_left(usize::try_from(seed % len as u64).unwrap_or(0));
        texts.reverse();
        let other = Patterns::new(&texts).expect("the same patterns");
        for text in &names {
            let stream = name(text);
            prop_assert_eq!(list.matches(&stream), other.matches(&stream));
        }
    }
}

#[test]
fn the_notices_is_a_stream_name() {
    assert_eq!(StreamName::notices(), name(NOTICES));
}

proptest! {
    #[test]
    fn the_wire_gives_the_same_streams(
        texts in prop::collection::vec("[a-z][a-z0-9_-]{0,63}", 1..=8),
    ) {
        let names = texts.iter().filter_map(|text| StreamName::new(text).ok());
        if let Ok(streams) = Streams::new(names) {
            prop_assert_eq!(Streams::from_wire(&streams.to_wire()), streams);
        }
    }
}
