//! The text that the line rules match is the text that the screen shows, but for a hidden character:
//! the screen leaves it out, and the rules see it as the game sent it.

use proptest::prelude::*;

/// A character of game text: escape and control bytes, the parts of escape sequences, and
/// printable text.
fn game_char() -> impl Strategy<Value = char> {
    prop_oneof![
        Just('\u{1b}'),
        Just('\t'),
        Just('\r'),
        Just('\u{7}'),
        Just('\u{9b}'),
        Just('\u{fffd}'),
        Just('['),
        Just(']'),
        Just(';'),
        Just('m'),
        Just('\\'),
        prop::char::range('0', '9'),
        prop::char::range('\u{0}', '\u{1f}'),
        prop::char::range('a', 'z'),
        prop::char::range('\u{e9}', '\u{ff}'),
        Just(' '),
    ]
}

fn screen_text(line: &str) -> mu_model::StyledText {
    mu_model::convert(line, &mut mu_model::TextStyle::default(), false)
}

proptest! {
    #[test]
    fn the_rules_see_the_text_of_the_screen(chars in prop::collection::vec(game_char(), 0..64)) {
        let line: String = chars.into_iter().collect();
        let screen = screen_text(&line);
        let plain = mu_config::ansi::plain(&line);
        prop_assert_eq!(plain.as_ref(), screen.text.as_str());
    }
}
