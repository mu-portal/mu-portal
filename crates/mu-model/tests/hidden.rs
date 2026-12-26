//! The hidden characters of a text, which the core leaves out of each line that it gives.

mod support;

use mu_config::theme::Color;
use mu_model::{
    FoundLine, Level, Line, LineKind, QuoteEnds, SearchKinds, Sender, StyleRun, StyledText,
    TextStyle,
};
use proptest::prelude::*;
use support::{ARIA, Rig, game_line, login, sends_of, sent_event};

/// The character that turns the text after it around.
const RLO: char = '\u{202E}';

const ENGLAND: &str = "\u{1F3F4}\u{E0067}\u{E0062}\u{E0065}\u{E006E}\u{E0067}\u{E007F}";
const SCOTLAND: &str = "\u{1F3F4}\u{E0067}\u{E0062}\u{E0073}\u{E0063}\u{E0074}\u{E007F}";
const WALES: &str = "\u{1F3F4}\u{E0067}\u{E0062}\u{E0077}\u{E006C}\u{E0073}\u{E007F}";

/// A core whose output `main` also shows the stream `sent`.
fn with_sent() -> Rig {
    Rig::with_layout(
        &["output", "editor below main"],
        &[("main", &["main", "sent", "notices"], &[])],
    )
}

/// The newest line of the pane of `alpha/aria`.
fn newest(rig: &Rig) -> Line {
    let mut page = rig.core.lines(rig.main(ARIA), None, 1);
    page.lines.pop().expect("a line")
}

/// The line that the pane makes of the game line `text`.
fn game(text: &str) -> Line {
    let rig = Rig::new();
    rig.line(ARIA, text);
    newest(&rig)
}

/// The tag characters of `text`.
fn tags(text: &str) -> String {
    let tag = |c: char| char::from_u32(0xE_0000 + u32::from(c)).expect("a tag character");
    text.chars().map(tag).collect()
}

fn red(start: u32, end: u32) -> StyleRun {
    StyleRun {
        start,
        end,
        style: TextStyle {
            fg: Color::Named(1),
            ..TextStyle::default()
        },
    }
}

/// The one line of a search of `alpha/aria` that gives `text`, a line of the game.
fn searched(rig: &Rig, text: &str) -> FoundLine {
    rig.core
        .search(Some(ARIA.to_owned()), String::new(), SearchKinds::All);
    rig.found(vec![game_line(ARIA, 1, text)], 0, 1);
    rig.core.search_page(None, 1).pop().expect("a line")
}

#[test]
fn a_direction_character_goes() {
    assert_eq!(game(&format!("g{RLO}old")).text, "gold");
}

#[test]
fn each_direction_character_goes() {
    let characters = ('\u{202A}'..='\u{202E}').chain('\u{2066}'..='\u{2069}');
    let texts: Vec<String> = characters.map(|c| game(&format!("a{c}b")).text).collect();
    assert_eq!(texts, ["ab"; 9]);
}

#[test]
fn hidden_tags_go() {
    assert_eq!(game(&format!("hi{}", tags("secret"))).text, "hi");
}

#[test]
fn the_three_flags_stay() {
    let flags = format!("{ENGLAND}{SCOTLAND}{WALES}");
    assert_eq!(game(&flags).text, flags);
}

#[test]
fn another_flag_loses_its_tags() {
    let texas = format!("\u{1F3F4}{}\u{E007F}", tags("ustx"));
    assert_eq!(game(&texas).text, "\u{1F3F4}");
}

#[test]
fn a_hidden_character_inside_a_flag() {
    let broken = WALES.replace('\u{E0077}', "\u{202E}\u{E0077}");
    assert_eq!(game(&broken).text, "\u{1F3F4}");
}

#[test]
fn the_other_format_characters_stay() {
    let text = "a\u{200B}\u{200C}\u{200D}\u{200E}\u{200F}\u{061C}\u{2060}\u{FEFF}b";
    let line = game(text);
    assert_eq!((line.text.as_str(), line.left_out), (text, false));
}

#[test]
fn the_style_after_a_hidden_character() {
    let line = game(&format!("a{RLO}\x1b[31mb"));
    assert_eq!((line.text.as_str(), line.runs), ("ab", vec![red(1, 2)]));
}

#[test]
fn an_echo_splits_at_a_line_break_with_a_hidden_character() {
    let text = format!("fi{RLO}rst%{RLO}rsecond");
    let rows = |line_break: &str| mu_model::echo_rows(&text, Some(line_break));
    assert_eq!(rows(&format!("%{RLO}r")), ["> first", "  second"]);
    // The game does not take the text as its line break, so the echo does not split there.
    assert_eq!(rows("%r"), ["> first%rsecond"]);
}

#[test]
fn a_prompt_with_a_hidden_character() {
    let rig = Rig::new();
    rig.prompt(ARIA, &format!("HP{RLO}>"));
    let page = rig.core.lines(rig.main(ARIA), None, 1);
    let want = StyledText {
        left_out: true,
        ..StyledText::from("HP>")
    };
    assert_eq!(page.unfinished, Some(want));
}

#[test]
fn a_line_of_a_search() {
    let line = searched(&Rig::new(), &format!("g{RLO}\x1b[31mold"));
    assert_eq!(
        (line.text.as_str(), line.runs, line.left_out),
        ("gold", vec![red(1, 4)], true)
    );
}

#[test]
fn a_quote_of_the_line() {
    let rig = Rig::new();
    rig.list_connected(&[ARIA]);
    let line = searched(&rig, &format!("g{RLO}old"));
    rig.take();
    let ends = QuoteEnds::default();
    let took = rig
        .core
        .quote(ARIA.to_owned(), vec![line], String::new(), ends);
    assert!(took);
    assert_eq!(
        sends_of(&rig.take().0),
        [(ARIA.to_owned(), "gold".to_owned())]
    );
}

#[test]
fn the_line_says_that_a_character_was_left_out() {
    assert!(game(&format!("g{RLO}old")).left_out);
}

#[test]
fn a_line_with_none_says_no() {
    let says = ["gold", WALES].map(|text| game(text).left_out);
    assert_eq!(says, [false, false]);
}

#[test]
fn a_line_of_only_hidden_characters() {
    let line = game("\u{202E}");
    assert_eq!((line.text.as_str(), line.left_out), ("", true));
}

#[test]
fn a_sent_line_says_no() {
    let rig = with_sent();
    rig.next_event(sent_event(ARIA, 0, &format!("g{RLO}old")));
    let line = newest(&rig);
    assert_eq!(
        (line.kind, line.text.as_str(), line.left_out),
        (LineKind::Echo(Sender::Player), "> gold", false)
    );
}

#[test]
fn a_notice_and_a_line_of_the_system_say_no() {
    let rig = Rig::new();
    rig.line(ARIA, "one");
    rig.send(&format!("/no{RLO}such"));
    let notice = newest(&rig);
    rig.next_event(login(ARIA, &format!("connect{RLO} aria ****")));
    let system = newest(&rig);
    let of = |line: Line| (line.kind, line.text, line.left_out);
    assert_eq!(
        [of(notice), of(system)],
        [
            (
                LineKind::Notice(Level::Warning),
                "unknown command /nosuch".to_owned(),
                false
            ),
            (LineKind::System, "connect aria ****".to_owned(), false),
        ]
    );
}

#[test]
fn a_prompt_of_only_hidden_characters_keeps_the_unfinished_line() {
    let rig = Rig::new();
    rig.prompt(ARIA, "HP: 10>");
    rig.prompt(ARIA, "\u{202E}");
    let page = rig.core.lines(rig.main(ARIA), None, 1);
    assert_eq!(page.unfinished, Some("HP: 10>".into()));
}

/// Whether `text` holds a hidden character outside the three flags.
fn holds_hidden(text: &str) -> bool {
    let flags = [ENGLAND, SCOTLAND, WALES];
    let rest = flags.iter().fold(text.to_owned(), |text, flag| {
        // Another character in place of a flag, so that its neighbors do not join.
        text.replace(flag, "|")
    });
    rest.chars().any(|c| {
        matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{E0000}'..='\u{E007F}')
    })
}

/// A part of the text of a game: a hidden character, a flag that is whole or not, a control
/// character, a color code or a letter.
fn part() -> impl Strategy<Value = String> {
    let flag = prop::sample::select(vec![ENGLAND, SCOTLAND, WALES]);
    let broken = (flag.clone(), 1..7usize).prop_map(|(flag, gone)| {
        let left = flag.chars().enumerate().filter(|(at, _)| *at != gone);
        left.map(|(_, c)| c).collect::<String>()
    });
    prop_oneof![
        prop::char::range('\u{202A}', '\u{202E}').prop_map(String::from),
        prop::char::range('\u{2066}', '\u{2069}').prop_map(String::from),
        prop::char::range('\u{E0000}', '\u{E007F}').prop_map(String::from),
        Just("\u{1F3F4}".to_owned()),
        flag.prop_map(str::to_owned),
        broken,
        Just("\u{7}".to_owned()),
        Just("\x1b[31m".to_owned()),
        prop::char::range('a', 'z').prop_map(String::from),
    ]
}

proptest! {
    #[test]
    fn no_text_holds_a_hidden_character(parts in prop::collection::vec(part(), 1..24)) {
        let text = parts.concat();
        let rig = with_sent();
        rig.line(ARIA, &text);
        rig.next_event(sent_event(ARIA, 0, &text));
        rig.next_event(login(ARIA, &text));
        rig.send(&format!("/no{text}"));
        rig.prompt(ARIA, &text);
        let page = rig.core.lines(rig.main(ARIA), None, 100);
        let mut texts: Vec<String> = page.lines.into_iter().map(|line| line.text).collect();
        texts.extend(page.unfinished.map(|line| line.text));
        texts.push(searched(&rig, &text).text);
        for text in texts {
            prop_assert!(!holds_hidden(&text), "{text:?}");
        }
    }
}
