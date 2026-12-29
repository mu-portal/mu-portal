//! The join of the styles of the rules with the styles of the game.

use mu_config::theme::Color;
use proptest::prelude::*;

use super::*;

const RED: Color = Color::Named(1);
const GREEN: Color = Color::Named(2);
const YELLOW: Color = Color::Named(3);
const BLUE: Color = Color::Named(4);
const CYAN: Color = Color::Named(6);

/// The style of `fields`, lines of the form `<field> = <TOML value>`.
fn style(fields: &str) -> LineStyle {
    let fields = fields.lines().map(|line| {
        let (field, value) = line.split_once(" = ").unwrap();
        (field.to_owned(), value.to_owned())
    });
    LineStyle::from_reply(&compile("Aria").unwrap(), &fields.collect()).unwrap()
}

/// The runs of a text with the runs `runs` and one span of each of `spans`.
fn join(runs: &[StyleRun], spans: &[(Range<usize>, LineStyle)]) -> Vec<StyleRun> {
    joined(runs, spans.iter().map(|(bytes, style)| (bytes, style))).unwrap()
}

fn run(start: u32, end: u32, style: TextStyle) -> StyleRun {
    StyleRun { start, end, style }
}

fn colors(fg: Color, bg: Color) -> TextStyle {
    TextStyle {
        fg,
        bg,
        ..TextStyle::default()
    }
}

#[test]
fn the_background_of_the_game_stays() {
    let game = [run(0, 4, colors(GREEN, BLUE))];
    let want = TextStyle {
        bold: true,
        ..colors(YELLOW, BLUE)
    };
    let me = style("fg = \"yellow\"\nbold = true");
    assert_eq!(join(&game, &[(0..4, me)]), [run(0, 4, want)]);
}

#[test]
fn one_part_of_the_game_goes() {
    let bold = TextStyle {
        bold: true,
        ..colors(GREEN, BLUE)
    };
    let me = style("bg = \"default\"\nbold = false");
    assert_eq!(
        join(&[run(0, 4, bold)], &[(0..4, me)]),
        [run(0, 4, colors(GREEN, Color::Default))]
    );
}

#[test]
fn a_reset_clears_the_style_of_the_game() {
    let game = TextStyle {
        bold: true,
        crossed_out: true,
        ..colors(GREEN, BLUE)
    };
    let me = style("reset = true\nfg = \"yellow\"");
    assert_eq!(
        join(&[run(0, 4, game)], &[(0..4, me)]),
        [run(0, 4, colors(YELLOW, Color::Default))]
    );
}

#[test]
fn a_match_over_two_styles_of_the_game() {
    let game = |fg| colors(fg, Color::Default);
    let bold = |fg| TextStyle {
        bold: true,
        ..game(fg)
    };
    assert_eq!(
        join(
            &[run(0, 2, game(RED)), run(2, 4, game(BLUE))],
            &[(0..4, style("bold = true"))]
        ),
        [run(0, 2, bold(RED)), run(2, 4, bold(BLUE))]
    );
}

#[test]
fn two_rules_on_one_name() {
    let red = TextStyle {
        bold: true,
        ..colors(RED, Color::Default)
    };
    let mine = style("fg = \"red\"");
    let all = style("fg = \"yellow\"\nbold = true");
    assert_eq!(join(&[], &[(0..4, mine), (0..4, all)]), [run(0, 4, red)]);
}

#[test]
fn a_name_in_a_styled_line() {
    let me = style("fg = \"red\"");
    let row = style("on = \"line\"\nfg = \"cyan\"\nbg = \"blue\"");
    assert_eq!(
        join(&[], &[(3..7, me), (0..7, row)]),
        [run(0, 3, colors(CYAN, BLUE)), run(3, 7, colors(RED, BLUE))]
    );
}

#[test]
fn a_reset_of_a_later_rule() {
    let game = [run(0, 4, colors(GREEN, BLUE))];
    let me = style("fg = \"red\"");
    let row = style("on = \"line\"\nreset = true");
    assert_eq!(
        join(&game, &[(0..4, me), (0..4, row)]),
        [run(0, 4, colors(RED, Color::Default))]
    );
}

#[test]
fn no_span_keeps_the_runs() {
    let game = [run(0, 4, colors(GREEN, BLUE))];
    assert_eq!(joined(&game, std::iter::empty()), None);
}

/// The style of the byte `at` by `runs`.
fn style_at(runs: &[StyleRun], at: usize) -> TextStyle {
    let at = u32::try_from(at).unwrap();
    let run = runs.iter().find(|run| (run.start..run.end).contains(&at));
    run.map_or_else(TextStyle::default, |run| run.style)
}

/// Runs of a text of 24 bytes, in order.
fn game_runs() -> impl Strategy<Value = Vec<StyleRun>> {
    prop::collection::vec((0..4u32, 1..5u32, 0..8u8), 0..6).prop_map(|parts| {
        let mut at = 0;
        let mut runs = Vec::new();
        for (gap, length, color) in parts {
            let (start, end) = (at + gap, at + gap + length);
            if end > 24 {
                break;
            }
            runs.push(run(start, end, colors(Color::Named(color), Color::Default)));
            at = end;
        }
        runs
    })
}

/// A span in a text of 24 bytes, with a style.
fn span() -> impl Strategy<Value = (Range<usize>, LineStyle)> {
    let looks = prop::sample::select(vec![
        "fg = 1",
        "fg = \"default\"",
        "bold = true",
        "bold = false\nbg = 2",
        "reset = true",
        "reset = false\nitalic = true",
    ]);
    (0..24usize, 1..12usize, looks)
        .prop_map(|(start, length, look)| (start..(start + length).min(24), style(look)))
}

proptest! {
    #[test]
    fn runs_cover_the_text(
        game in game_runs(),
        spans in prop::collection::vec(span(), 1..6),
    ) {
        let runs = join(&game, &spans);
        for at in 0..24 {
            let over = || spans.iter().filter(|(bytes, _)| bytes.contains(&at)).map(|(_, style)| style);
            let mut want = style_at(&game, at);
            if over().find_map(LineStyle::reset) == Some(true) {
                want = TextStyle::default();
            }
            want.fg = over().find_map(|style| style.look().fg).unwrap_or(want.fg);
            want.bg = over().find_map(|style| style.look().bg).unwrap_or(want.bg);
            want.bold = over().find_map(|style| style.look().bold).unwrap_or(want.bold);
            want.italic = over().find_map(|style| style.look().italic).unwrap_or(want.italic);
            prop_assert_eq!(style_at(&runs, at), want, "the byte {}", at);
        }
        prop_assert!(runs.iter().all(|run| run.start < run.end && run.end <= 24));
        prop_assert!(runs.windows(2).all(|two| two[0].end < two[1].start
            || (two[0].end == two[1].start && two[0].style != two[1].style)));
    }
}
