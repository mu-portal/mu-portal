//! The parse of a client command.

use mu_model::command::{CursorAt, WordKind, parse, word};

#[test]
fn parse_knows_the_place_of_the_cursor() {
    let text = "/world-switch  beta/bryn ";
    let places: Vec<CursorAt> = [0, 13, 14, 15, 24, 25]
        .into_iter()
        .map(|cursor| parse(text, cursor).expect("a command").cursor)
        .collect();
    assert_eq!(
        (parse(text, 0).and_then(|parse| parse.arg), places),
        (
            Some("beta/bryn"),
            vec![
                CursorAt::Name,
                CursorAt::Name,
                CursorAt::Arg,
                CursorAt::Arg,
                CursorAt::Arg,
                CursorAt::Past
            ]
        )
    );
}

/// The kind, the range and the text of the word under `cursor` in `text`.
fn command_word(text: &str, cursor: usize) -> (WordKind, std::ops::Range<usize>, String) {
    let word = word(text, cursor).expect("a command");
    (word.kind, word.range, word.text.to_owned())
}

#[test]
fn the_command_word_in_the_name() {
    assert_eq!(
        command_word("/wor beta", 2),
        (WordKind::Name, 1..4, "wor".to_owned())
    );
}

#[test]
fn the_command_word_in_the_argument() {
    assert_eq!(
        command_word("/world-switch  be", 17),
        (WordKind::Arg, 15..17, "be".to_owned())
    );
}

#[test]
fn the_command_word_of_an_empty_argument() {
    assert_eq!(
        command_word("/world-switch ", 14),
        (WordKind::Arg, 14..14, String::new())
    );
}

#[test]
fn the_command_word_past_the_argument() {
    assert_eq!(
        command_word("/world-switch be ", 17),
        (WordKind::Arg, 14..16, "be".to_owned())
    );
}

#[test]
fn no_command_word_in_game_text() {
    assert_eq!(word("say hi", 6), None);
}
