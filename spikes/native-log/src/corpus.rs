//! The text of the spike: recorded game text from the telnet transcripts of `mu-core`, and
//! invented text. No line comes from a real player.
//!
//! The invented parts carry a tag that the app looks for:
//! - `align`: rows of the graphemes of the character width spike, padded by the widths that Rex
//!   recorded, so that the `|` columns line up in a terminal.
//! - `wide`: a table of 120 columns.
//! - `sgr`: the SGR colors and styles.

use std::fmt::Write as _;

const TRANSCRIPTS: &[&str] = &[
    include_str!("../../../crates/mu-core/tests/fixtures/telnet/aresmush.txt"),
    include_str!("../../../crates/mu-core/tests/fixtures/telnet/evennia.txt"),
    include_str!("../../../crates/mu-core/tests/fixtures/telnet/pennmush.txt"),
    include_str!("../../../crates/mu-core/tests/fixtures/telnet/rhostmush.txt"),
    include_str!("../../../crates/mu-core/tests/fixtures/telnet/tinymux-utf8.txt"),
];

const REX_WIDTHS: &str = include_str!("../../char-width/results/rex.tsv");

/// The lines that the games sent in the transcripts, with the telnet commands removed.
pub fn recorded() -> Vec<String> {
    let mut lines = Vec::new();
    for transcript in TRANSCRIPTS {
        let mut bytes = Vec::new();
        for line in transcript.lines() {
            let Some(rest) = line.strip_prefix("< ") else {
                continue;
            };
            let Some((_, hex)) = rest.split_once(' ') else {
                continue;
            };
            bytes.extend(unhex(hex));
        }
        let text = String::from_utf8_lossy(&strip_telnet(&bytes)).into_owned();
        lines.extend(
            text.split('\n')
                .map(|line| line.trim_end_matches('\r').to_owned())
                .filter(|line| !line.trim().is_empty()),
        );
    }
    lines
}

fn unhex(hex: &str) -> impl Iterator<Item = u8> + '_ {
    hex.as_bytes()
        .chunks(2)
        .filter_map(|pair| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok())
}

/// The bytes with each telnet command removed, and IAC IAC as one 0xFF. The bytes stop where a
/// game starts MCCP compression (IAC SB 85 or 86), because the rest is zlib data, not text.
fn strip_telnet(bytes: &[u8]) -> Vec<u8> {
    const IAC: u8 = 255;
    const SB: u8 = 250;
    const SE: u8 = 240;
    const COMPRESS: u8 = 85;
    const COMPRESS2: u8 = 86;
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != IAC {
            out.push(bytes[i]);
            i += 1;
            continue;
        }
        match bytes.get(i + 1) {
            Some(&IAC) => {
                out.push(IAC);
                i += 2;
            }
            Some(&SB) => {
                if matches!(bytes.get(i + 2), Some(&(COMPRESS | COMPRESS2))) {
                    break;
                }
                i += 2;
                while i + 1 < bytes.len() && !(bytes[i] == IAC && bytes[i + 1] == SE) {
                    i += 1;
                }
                i += 2;
            }
            Some(251..=254) => i += 3,
            _ => i += 2,
        }
    }
    out
}

/// One grapheme of the character width spike, with the width that Rex measured.
pub struct Probe {
    pub class: String,
    pub grapheme: String,
    pub cells: usize,
    pub code_points: String,
}

/// The graphemes of the recorded table of Rex, which agrees with `unicode-width`.
pub fn probes() -> Vec<Probe> {
    REX_WIDTHS
        .lines()
        .filter(|line| line.starts_with("probe\t") || line.starts_with("test\t"))
        .filter_map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            let class = fields.get(1)?.to_string();
            let cells = fields
                .iter()
                .find_map(|field| field.strip_prefix("term="))?
                .parse()
                .ok()?;
            let code_points = fields.last()?.to_string();
            let grapheme = code_points
                .split(' ')
                .filter_map(|cp| {
                    char::from_u32(u32::from_str_radix(cp.strip_prefix("U+")?, 16).ok()?)
                })
                .collect();
            Some(Probe {
                class,
                grapheme,
                cells,
                code_points,
            })
        })
        .collect()
}

/// The cell of each `|` in an `align` row: the app measures where they land.
pub const ALIGN_BARS: [usize; 4] = [0, 9, 24, 59];

/// Rows whose `|` columns line up in a terminal that agrees with Rex. The first column holds a
/// grapheme, or a run of graphemes, in 6 cells.
pub fn align_rows() -> Vec<String> {
    let mut rows = vec![row("ascii", "abcdef", 6, "U+0061..U+0066")];
    for probe in probes() {
        rows.push(row(
            &probe.class,
            &probe.grapheme,
            probe.cells,
            &probe.code_points,
        ));
    }
    // Runs of several wide or emoji graphemes, as a game draws them in a table.
    rows.push(row("wide-run", "漢字テ", 6, "U+6F22 U+5B57 U+30C6"));
    rows.push(row("emoji-run", "😀🎉🚀", 6, "U+1F600 U+1F389 U+1F680"));
    rows.push(row(
        "mixed-run",
        "a漢😀b",
        6,
        "U+0061 U+6F22 U+1F600 U+0062",
    ));
    rows.push(row("box", "╔══╗", 4, "U+2554 U+2550 U+2550 U+2557"));
    rows.push(row("blocks", "▄█▀░", 4, "U+2584 U+2588 U+2580 U+2591"));
    rows
}

fn row(class: &str, grapheme: &str, cells: usize, code_points: &str) -> String {
    let pad = " ".repeat(6usize.saturating_sub(cells));
    let mut cps = code_points.to_owned();
    cps.truncate(32);
    format!("| {grapheme}{pad} | {class:<12} | {cps:<32} | align")
}

/// A table of 120 columns, with a header and ten rows.
pub fn wide_rows() -> Vec<String> {
    let widths = [5, 20, 12, 10, 28, 26];
    let border = {
        let mut line = String::from("+");
        for width in widths {
            line.push_str(&"-".repeat(width + 2));
            line.push('+');
        }
        line
    };
    let cell = |line: &mut String, text: &str, width: usize| {
        let _ = write!(line, " {text:<width$} |");
    };
    let names = [
        "Lantern Hall",
        "Grey Harbour",
        "Copper Lane",
        "Old Mill",
        "North Gate",
    ];
    let mut rows = vec![border.clone()];
    let mut header = String::from("|");
    for (text, width) in ["#", "Room", "Owner", "Exits", "Notes", "Last seen"]
        .iter()
        .zip(widths)
    {
        cell(&mut header, text, width);
    }
    rows.push(header);
    rows.push(border.clone());
    for n in 0..10 {
        let mut line = String::from("|");
        cell(&mut line, &format!("W{n:02}"), widths[0]);
        cell(&mut line, names[n % names.len()], widths[1]);
        cell(&mut line, &format!("Keeper{n}"), widths[2]);
        cell(&mut line, &format!("{} exits", 2 + n % 4), widths[3]);
        cell(&mut line, "A quiet room, a long note", widths[4]);
        cell(
            &mut line,
            &format!("2026-12-{:02} 21:{:02}", 1 + n, n * 5),
            widths[5],
        );
        rows.push(line);
    }
    rows.push(border);
    for row in &rows {
        debug_assert_eq!(row.chars().count(), 120);
    }
    rows
}

/// The SGR colors and styles: the 16 named colors as text and as background, the 256-color
/// table, 24-bit colors and each style.
pub fn sgr_rows() -> Vec<String> {
    let names = [
        "black", "red", "green", "yellow", "blue", "magenta", "cyan", "white",
    ];
    let mut rows = Vec::new();
    let mut fg = String::from("sgr fg ");
    let mut bright = String::from("sgr fg+ ");
    let mut bg = String::from("sgr bg ");
    let mut bg_bright = String::from("sgr bg+ ");
    for (n, name) in names.iter().enumerate() {
        let _ = write!(fg, "\x1b[3{n}m{name}\x1b[0m ");
        let _ = write!(bright, "\x1b[9{n}m{name}\x1b[0m ");
        let _ = write!(bg, "\x1b[4{n}m {name} \x1b[0m");
        let _ = write!(bg_bright, "\x1b[10{n}m {name} \x1b[0m");
    }
    rows.extend([fg, bright, bg, bg_bright]);
    for block in 0..2 {
        let mut line = String::from("sgr 256 ");
        for index in (block * 128)..((block + 1) * 128) {
            let _ = write!(line, "\x1b[48;5;{index}m ");
        }
        line.push_str("\x1b[0m");
        rows.push(line);
    }
    let mut rgb = String::from("sgr rgb ");
    for step in 0..64 {
        let value = step * 4;
        let _ = write!(rgb, "\x1b[48:2::{value}:{}:{}m ", 255 - value, 128);
    }
    rgb.push_str("\x1b[0m");
    rows.push(rgb);
    rows.push(
        "sgr style \x1b[1mbold\x1b[0m \x1b[2mdim\x1b[0m \x1b[3mitalic\x1b[0m \x1b[4munderline\x1b[0m \
         \x1b[5mblink\x1b[0m \x1b[7minverse\x1b[0m \x1b[9mstrike\x1b[0m \x1b[1;3;4;31mall\x1b[0m"
            .to_owned(),
    );
    rows
}

/// An image line in the form of the spike, `image:<rows>x<columns> <url>`. mu has no image event
/// in the journal yet, so the app reads this form. The URL is never fetched.
pub fn image_line(n: usize) -> String {
    let rows = 3 + n % 4;
    format!("image:{rows}x24 https://example.invalid/mu-spike/map-{n}.png")
}

const NAMES: [&str; 6] = ["Aria", "Bryn", "Corin", "Dace", "Elm", "Fenn"];
const WORDS: [&str; 16] = [
    "lantern", "harbour", "rain", "copper", "bell", "ledger", "window", "tide", "stair", "market",
    "ember", "map", "quill", "door", "lamp", "song",
];

/// One invented line of play, which differs with `n`.
pub fn chatter(n: usize) -> String {
    let name = NAMES[n % NAMES.len()];
    let words: Vec<&str> = (0..(4 + n % 13))
        .map(|i| WORDS[(n * 7 + i * 3) % WORDS.len()])
        .collect();
    match n % 5 {
        0 => format!(
            "{name} says, \"The {} by the {}.\" ({n})",
            words.join(" "),
            WORDS[n % 16]
        ),
        1 => format!("\x1b[1m{name}\x1b[0m {} ({n})", words.join(" ")),
        2 => format!("[\x1b[36mPublic\x1b[0m] {name}: {} ({n})", words.join(" ")),
        3 => format!("{name} pages: {} ({n})", words.join(" ")),
        _ => format!("{} ({n})", words.join(" ")),
    }
}

/// `n` lines for the journal: the recorded text and invented lines, with the tagged parts at the
/// end, so they are in the tail.
pub fn journal(n: usize) -> Vec<String> {
    let recorded = recorded();
    let mut tagged = Vec::new();
    tagged.extend(sgr_rows());
    tagged.extend(align_rows());
    tagged.extend(wide_rows());
    tagged.extend(render_rows());
    let body = n.saturating_sub(tagged.len());
    let mut lines = Vec::with_capacity(n);
    for i in 0..body {
        // A few image lines: one in each 50,000 lines, and one in each 150 of the last 2,000.
        if i % 50_000 == 25_000 || (body - i <= 2_000 && i % 150 == 0) {
            lines.push(image_line(i));
        // About one line in five is recorded game text.
        } else if i % 5 == 4 {
            lines.push(recorded[(i / 5) % recorded.len()].clone());
        } else {
            lines.push(chatter(i));
        }
    }
    lines.extend(tagged);
    lines.truncate(n);
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use unicode_width::UnicodeWidthStr as _;

    #[test]
    fn the_recorded_text_has_game_lines_with_sgr() {
        let lines = recorded();
        assert!(lines.len() > 100, "{}", lines.len());
        assert!(lines.iter().any(|line| line.contains("\x1b[")));
        assert!(lines.iter().all(|line| !line.contains('\u{ff}')));
        // No zlib data of MCCP reaches the text: only the test line of the UTF-8 game has
        // characters past Latin-1.
        let wide: Vec<_> = lines
            .iter()
            .filter(|line| line.chars().any(|c| c > '\u{ff}' && c != '\u{fffd}'))
            .collect();
        assert_eq!(wide.len(), 1, "{wide:?}");
    }

    #[test]
    fn the_align_bars_sit_at_the_same_cells_by_the_rex_widths() {
        let probes = probes();
        assert_eq!(probes.len(), 48);
        for row in align_rows() {
            let mut cells = 0;
            let mut bars = Vec::new();
            for g in unicode_segmentation::UnicodeSegmentation::graphemes(row.as_str(), true) {
                if g == "|" {
                    bars.push(cells);
                }
                let probe = probes.iter().find(|probe| probe.grapheme == g);
                cells += probe.map_or_else(|| g.width(), |probe| probe.cells);
            }
            assert_eq!(bars, ALIGN_BARS, "{row}");
        }
    }

    #[test]
    fn the_wide_rows_have_120_columns() {
        assert!(wide_rows().iter().all(|row| row.chars().count() == 120));
    }
}

/// One case of the render check: a line, and what each part of it must look like.
pub struct RenderCase {
    pub name: String,
    /// The line as the game sends it, with SGR.
    pub line: String,
    /// The parts of the visible text after the name, each with its SGR value: `fg` and `bg` as
    /// `default`, `named:<n>`, `indexed:<n>` or `rgb:<r>,<g>,<b>`, and the style flags of
    /// [`crate::style::flag`].
    pub parts: Vec<(String, String, String, u16)>,
}

fn case(name: &str, raw: &str, parts: &[(&str, &str, &str, u16)]) -> RenderCase {
    RenderCase {
        name: name.to_owned(),
        line: format!("render:{name} {raw}"),
        parts: parts
            .iter()
            .map(|(text, fg, bg, flags)| {
                (
                    (*text).to_owned(),
                    (*fg).to_owned(),
                    (*bg).to_owned(),
                    *flags,
                )
            })
            .collect(),
    }
}

/// The SGR cases: the 16, 256 and 24-bit colors as text and as background, each style, their
/// combinations, and a reset in the middle of a line.
pub fn sgr_cases() -> Vec<RenderCase> {
    use crate::style::flag::*;
    let mut cases = Vec::new();
    for n in 0..16u8 {
        let (fg, bg) = if n < 8 {
            (30 + n, 40 + n)
        } else {
            (90 + n - 8, 100 + n - 8)
        };
        let named = format!("named:{n}");
        cases.push(case(
            &format!("fg{n}"),
            &format!("\x1b[{fg}mtext\x1b[0m"),
            &[("text", &named, "default", 0)],
        ));
        cases.push(case(
            &format!("bg{n}"),
            &format!("\x1b[{bg}mback\x1b[0m"),
            &[("back", "default", &named, 0)],
        ));
    }
    for n in [16u8, 21, 46, 88, 196, 226, 231, 232, 244, 255] {
        let indexed = format!("indexed:{n}");
        cases.push(case(
            &format!("fg256-{n}"),
            &format!("\x1b[38;5;{n}mtext\x1b[0m"),
            &[("text", &indexed, "default", 0)],
        ));
        cases.push(case(
            &format!("bg256-{n}"),
            &format!("\x1b[48;5;{n}mback\x1b[0m"),
            &[("back", "default", &indexed, 0)],
        ));
    }
    cases.push(case(
        "fg-rgb",
        "\x1b[38;2;255;105;180mpink\x1b[0m",
        &[("pink", "rgb:255,105,180", "default", 0)],
    ));
    cases.push(case(
        "fg-rgb-colon",
        "\x1b[38:2::18:52:86mnavy\x1b[0m",
        &[("navy", "rgb:18,52,86", "default", 0)],
    ));
    cases.push(case(
        "bg-rgb",
        "\x1b[48;2;20;120;60mgreen\x1b[0m",
        &[("green", "default", "rgb:20,120,60", 0)],
    ));
    cases.push(case(
        "bg-rgb-colon",
        "\x1b[48:2::200:30:40mred\x1b[0m",
        &[("red", "default", "rgb:200,30,40", 0)],
    ));
    for (name, code, flags) in [
        ("bold", "1", BOLD),
        ("dim", "2", DIM),
        ("italic", "3", ITALIC),
        ("underline", "4", UNDERLINE),
        ("reverse", "7", INVERSE),
        ("strike", "9", STRIKE),
        ("bold-italic", "1;3", BOLD | ITALIC),
        ("bold-underline-red", "1;4;31", BOLD | UNDERLINE),
        ("dim-italic-strike", "2;3;9", DIM | ITALIC | STRIKE),
        (
            "all",
            "1;3;4;7;9",
            BOLD | ITALIC | UNDERLINE | INVERSE | STRIKE,
        ),
    ] {
        let fg = if name == "bold-underline-red" {
            "named:1"
        } else {
            "default"
        };
        cases.push(case(
            name,
            &format!("\x1b[{code}mstyled\x1b[0m"),
            &[("styled", fg, "default", flags)],
        ));
    }
    cases.push(case(
        "reverse-colors",
        "\x1b[7;33;44mswap\x1b[0m",
        &[("swap", "named:3", "named:4", INVERSE)],
    ));
    cases.push(case(
        "reset-mid-line",
        "\x1b[1;31mred bold\x1b[0m plain \x1b[4;42munder\x1b[24m back only\x1b[49m end",
        &[
            ("red bold", "named:1", "default", BOLD),
            (" plain ", "default", "default", 0),
            ("under", "default", "named:2", UNDERLINE),
            (" back only", "default", "named:2", 0),
            (" end", "default", "default", 0),
        ],
    ));
    cases
}

/// The grapheme cases: a cell of each case between box-drawing borders, padded by the width rule
/// of mu (`unicode-width`), so the borders line up in a terminal that follows it.
pub fn column_cases() -> Vec<(String, String)> {
    let cases: [(&str, &str); 18] = [
        ("ascii", "abcd"),
        ("emoji", "😀"),
        ("vs15-text", "\u{263A}\u{FE0E}"),
        ("vs16-emoji", "\u{263A}\u{FE0F}"),
        ("vs16-heart", "\u{2764}\u{FE0F}"),
        ("vs15-watch", "\u{231A}\u{FE0E}"),
        ("zwj-family", "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}"),
        ("skin-tone", "\u{1F44D}\u{1F3FD}"),
        ("flag", "\u{1F1FA}\u{1F1F8}"),
        ("keycap", "1\u{FE0F}\u{20E3}"),
        ("cjk", "漢字"),
        ("kana-hangul", "テ한"),
        ("combining", "e\u{0301}a\u{0323}\u{0302}"),
        ("ambiguous", "\u{2460}\u{00B1}\u{00A7}"),
        ("box", "┌─┬┐"),
        ("blocks", "▄█▀░"),
        ("mixed", "a漢😀"),
        ("emoji-run", "😀🎉"),
    ];
    cases
        .iter()
        .map(|(name, g)| {
            let width = unicode_width::UnicodeWidthStr::width(*g);
            let pad = " ".repeat(6usize.saturating_sub(width));
            (
                (*name).to_owned(),
                format!("render:cols-{name} │ {g}{pad} │ {name:<12} │"),
            )
        })
        .collect()
}

/// The render cases as JSON, for the app.
pub fn render_json() -> serde_json::Value {
    serde_json::json!({
        "sgr": sgr_cases().iter().map(|c| serde_json::json!({
            "name": c.name,
            "parts": c.parts.iter().map(|(text, fg, bg, flags)| serde_json::json!({
                "text": text, "fg": fg, "bg": bg, "flags": flags,
            })).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "columns": column_cases().iter().map(|(name, _)| name).collect::<Vec<_>>(),
    })
}

/// The lines of the render cases.
pub fn render_rows() -> Vec<String> {
    sgr_cases()
        .into_iter()
        .map(|c| c.line)
        .chain(column_cases().into_iter().map(|(_, line)| line))
        .collect()
}

#[cfg(test)]
mod render_tests {
    use super::*;
    use crate::style::{Color, convert};

    fn color(value: &str) -> Color {
        match value.split_once(':') {
            None => Color::Default,
            Some(("named", n)) => Color::Named {
                index: n.parse().unwrap(),
            },
            Some(("indexed", n)) => Color::Indexed {
                index: n.parse().unwrap(),
            },
            Some(("rgb", rgb)) => {
                let v: Vec<u8> = rgb.split(',').map(|x| x.parse().unwrap()).collect();
                Color::Rgb {
                    r: v[0],
                    g: v[1],
                    b: v[2],
                }
            }
            _ => panic!("{value}"),
        }
    }

    #[test]
    fn the_core_gives_each_part_of_each_sgr_case_its_expected_style() {
        for case in sgr_cases() {
            let (line, _) = convert(1, &case.line, crate::style::Style::default());
            let prefix = format!("render:{} ", case.name).encode_utf16().count() as u32;
            let mut at = prefix;
            for (text, fg, bg, flags) in &case.parts {
                let length = text.encode_utf16().count() as u32;
                let run = line
                    .runs
                    .iter()
                    .find(|run| run.start <= at && at < run.start + run.length);
                let style = run.map(|run| run.style).unwrap_or_default();
                assert_eq!(
                    (style.fg, style.bg, style.flags),
                    (color(fg), color(bg), *flags),
                    "{} part {text:?}",
                    case.name
                );
                at += length;
            }
            assert_eq!(
                at as usize,
                line.text.encode_utf16().count(),
                "{}",
                case.name
            );
        }
    }

    #[test]
    fn the_column_borders_line_up_by_the_width_rule() {
        for (name, row) in column_cases() {
            let mut cells = 0;
            let mut bars = Vec::new();
            for g in unicode_segmentation::UnicodeSegmentation::graphemes(row.as_str(), true) {
                if g == "│" {
                    bars.push(cells);
                }
                cells += unicode_width::UnicodeWidthStr::width(g);
            }
            let start = bars[0];
            assert_eq!(
                bars.iter().map(|b| b - start).collect::<Vec<_>>(),
                [0, 9, 24],
                "{name}"
            );
        }
    }
}
