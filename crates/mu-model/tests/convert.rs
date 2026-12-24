//! The conversion of game text on lines of a game.

use mu_model::{TextStyle, convert};

/// The raw game lines of the `aresmush` and `rhostmush` transcripts, with their escape
/// sequences, after the line that names the command with `--raw` that made them.
const TRANSCRIPT_LINES: &str = include_str!("data/transcript-lines.txt");

#[test]
fn transcript_lines_convert() {
    let (header, lines) = TRANSCRIPT_LINES.split_once('\n').unwrap();
    assert!(header.starts_with("# made by: "), "{header}");
    let mut style = TextStyle::default();
    let mut runs = 0;
    for line in lines.lines() {
        let converted = convert(line, &mut style, true);
        assert!(
            !converted.text.chars().any(char::is_control),
            "{:?}",
            converted.text
        );
        runs += converted.runs.len();
    }
    assert!(runs > 0);
}
