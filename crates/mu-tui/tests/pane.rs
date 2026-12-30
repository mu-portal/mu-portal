//! The scenarios of the output-pane capability on the pane widget, drawn into a `Buffer`.

use std::num::NonZeroU16;
use std::sync::Arc;

use mu_config::theme::Color as TextColor;
use mu_model::{Divider, Line, LineKind, NewDay, Reconnect, StyleRun, StyledText, TextStyle};
use mu_tui::links::split;
use mu_tui::pictures::Pictures;
use mu_tui::probe::Outcome;
use mu_tui::width::Profile;
use mu_tui::{Caps, Image, LineId, Look, OutputPane, PaneState, Position, Source};
use ratatui::buffer::{Buffer, CellDiffOption};
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::widgets::StatefulWidget;
use unicode_width::UnicodeWidthStr;

/// The symbols of the scroll bar: the thumb and the track.
const BAR: [&str; 2] = ["█", "║"];

fn render(pane: &mut PaneState, width: u16, height: u16) -> Buffer {
    let mut buf = Buffer::empty(Rect::new(0, 0, width, height));
    OutputPane.render(buf.area, &mut buf, pane);
    buf
}

/// The rows of `buf` with no trailing spaces, and with no scroll bar column if it shows one. A
/// cell after a wide grapheme belongs to that grapheme.
fn rows(buf: &Buffer) -> Vec<String> {
    let width = if has_bar(buf) {
        buf.area.width - 1
    } else {
        buf.area.width
    };
    (0..buf.area.height)
        .map(|y| {
            let mut row = String::new();
            let mut x = 0;
            while x < width {
                let (_, symbol) = split(buf[(x, y)].symbol());
                row.push_str(symbol);
                x += u16::try_from(symbol.width().max(1)).unwrap();
            }
            row.trim_end().to_owned()
        })
        .collect()
}

fn last_column(buf: &Buffer) -> Vec<&str> {
    let x = buf.area.width - 1;
    (0..buf.area.height).map(|y| buf[(x, y)].symbol()).collect()
}

fn has_bar(buf: &Buffer) -> bool {
    last_column(buf).iter().any(|symbol| BAR.contains(symbol))
}

fn pane_with(lines: impl IntoIterator<Item = String>) -> PaneState {
    let mut pane = PaneState::default();
    for line in lines {
        pane.push(&line);
    }
    pane
}

fn numbers(range: std::ops::RangeInclusive<u32>) -> impl Iterator<Item = String> {
    range.map(|n| n.to_string())
}

fn id_of(pane: &mut PaneState, text: &str) -> LineId {
    (pane.first().0..)
        .map(LineId)
        .map_while(|id| pane.text_of(id).map(|line| (id, line == text)))
        .find_map(|(id, found)| found.then_some(id))
        .unwrap()
}

/// `text` with a color from each byte of `colors` to the next one, or to the end.
fn colored(text: &str, colors: &[(u32, TextColor)]) -> StyledText {
    let ends = colors.iter().skip(1).map(|(start, _)| *start);
    let last = u32::try_from(text.len()).unwrap();
    let runs = colors.iter().zip(ends.chain([last]));
    StyledText {
        text: text.to_owned(),
        runs: runs
            .map(|(&(start, fg), end)| StyleRun {
                start,
                end,
                style: TextStyle {
                    fg,
                    ..TextStyle::default()
                },
            })
            .collect(),
        left_out: false,
    }
}

#[test]
fn follows_at_the_bottom() {
    let mut pane = pane_with(numbers(1..=3));
    assert_eq!(rows(&render(&mut pane, 20, 3)), ["1", "2", "3"]);
    pane.push("4");
    assert_eq!(rows(&render(&mut pane, 20, 3)), ["2", "3", "4"]);
}

#[test]
fn holds_when_scrolled_back() {
    let mut pane = pane_with(numbers(1..=10));
    render(&mut pane, 20, 3);
    pane.scroll_rows(-4);
    assert_eq!(rows(&render(&mut pane, 20, 3)), ["4", "5", "6"]);
    pane.push("11");
    assert_eq!(rows(&render(&mut pane, 20, 3)), ["4", "5", "6"]);
}

#[test]
fn holds_when_scrolled_back_one_row() {
    let mut pane = pane_with(numbers(1..=10));
    render(&mut pane, 20, 3);
    pane.scroll_rows(-1);
    assert_eq!(rows(&render(&mut pane, 20, 3)), ["7", "8", "9"]);
    pane.push("11");
    assert_eq!(rows(&render(&mut pane, 20, 3)), ["7", "8", "9"]);
}

#[test]
fn follows_again_at_the_bottom() {
    let mut pane = pane_with(numbers(1..=10));
    render(&mut pane, 20, 3);
    pane.scroll_rows(-3);
    render(&mut pane, 20, 3);
    pane.scroll_rows(3);
    assert_eq!(rows(&render(&mut pane, 20, 3)), ["8", "9", "10"]);
    pane.push("11");
    assert_eq!(rows(&render(&mut pane, 20, 3)), ["9", "10", "11"]);
}

#[test]
fn narrower_pane_keeps_the_top_line() {
    let long = "x".repeat(25);
    let mut pane = pane_with((1..=100).map(|n| format!("line {n} {long}")));
    render(&mut pane, 40, 5);
    pane.scroll_rows(-46);
    assert_eq!(
        rows(&render(&mut pane, 40, 5))[0],
        format!("line 50 {long}")
    );
    assert_eq!(rows(&render(&mut pane, 20, 5))[0], "line 50");
}

#[test]
fn resize_at_the_bottom() {
    let mut pane = pane_with(["the quick brown fox jumps over the lazy dog".to_owned()]);
    render(&mut pane, 40, 3);
    let shown = rows(&render(&mut pane, 20, 3));
    assert_eq!(shown.last().unwrap(), "dog");
}

/// Adds `line` to a pane that holds as many lines as it can, so its oldest line goes.
fn push_at_capacity(pane: &mut PaneState, line: &str) {
    pane.push(line);
    pane.trim(1);
}

#[test]
fn anchor_on_a_dropped_line() {
    let mut pane = PaneState::default();
    for line in numbers(1..=1000) {
        pane.push(&line);
    }
    render(&mut pane, 20, 3);
    pane.scroll_rows(-2000);
    assert_eq!(rows(&render(&mut pane, 20, 3))[0], "1");
    for line in numbers(1001..=1005) {
        push_at_capacity(&mut pane, &line);
    }
    assert_eq!(rows(&render(&mut pane, 20, 3))[0], "6");
}

fn selected_one_and_two() -> PaneState {
    let mut pane = PaneState::default();
    for line in numbers(1..=1000) {
        pane.push(&line);
    }
    let one = id_of(&mut pane, "1");
    let two = id_of(&mut pane, "2");
    pane.select(
        Position { line: one, byte: 0 },
        Position { line: two, byte: 1 },
    );
    pane
}

#[test]
fn selection_on_a_dropped_line() {
    let mut pane = selected_one_and_two();
    push_at_capacity(&mut pane, "1001");
    assert_eq!(pane.copy_text().as_deref(), Some("2"));
}

#[test]
fn selection_cleared_when_both_ends_drop() {
    let mut pane = selected_one_and_two();
    push_at_capacity(&mut pane, "1001");
    push_at_capacity(&mut pane, "1002");
    assert_eq!(pane.selection(), None);
}

#[test]
fn scroll_bar_halfway() {
    let mut pane = pane_with(numbers(1..=100));
    render(&mut pane, 10, 10);
    pane.scroll_rows(-41);
    let buf = render(&mut pane, 10, 10);
    assert_eq!(rows(&buf)[0], "50");
    let thumb: Vec<usize> = last_column(&buf)
        .iter()
        .enumerate()
        .filter(|(_, symbol)| **symbol == "█")
        .map(|(y, _)| y)
        .collect();
    assert!(
        !thumb.is_empty() && thumb.iter().all(|y| (4..=5).contains(y)),
        "{thumb:?}"
    );
}

#[test]
fn no_scroll_bar_when_rows_fit() {
    let mut pane = pane_with(numbers(1..=3));
    assert!(!has_bar(&render(&mut pane, 10, 10)));
}

#[test]
fn no_scroll_bar_when_rows_equal_the_height() {
    let mut pane = pane_with(numbers(1..=10));
    assert!(!has_bar(&render(&mut pane, 10, 10)));
}

#[test]
fn scroll_bar_takes_a_column() {
    let mut pane = pane_with(["aaaaaaaaa".to_owned(), "bbbbbbbbbbb".to_owned()]);
    let buf = render(&mut pane, 10, 2);
    assert!(has_bar(&buf));
    assert_eq!(rows(&buf), ["bbbbbbbbb", "bb"]);
}

#[test]
fn no_scroll_bar_when_rows_fit_only_at_full_width() {
    let mut pane = pane_with(["aaaaaaaaaa".to_owned(), "b".to_owned()]);
    let first = render(&mut pane, 10, 2);
    let second = render(&mut pane, 10, 2);
    assert_eq!(
        (has_bar(&first), has_bar(&second), rows(&second)),
        (false, false, vec!["aaaaaaaaaa".to_owned(), "b".to_owned()])
    );
}

#[test]
fn second_cell_of_a_wide_grapheme() {
    let mut pane = pane_with(["a日b".to_owned()]);
    render(&mut pane, 20, 3);
    let line = id_of(&mut pane, "a日b");
    assert_eq!(pane.position(2, 0), Some(Position { line, byte: 1 }));
}

#[test]
fn past_the_end_of_a_line() {
    let mut pane = pane_with(["abc".to_owned()]);
    render(&mut pane, 20, 3);
    let line = id_of(&mut pane, "abc");
    assert_eq!(pane.position(9, 0), Some(Position { line, byte: 3 }));
}

#[test]
fn no_position() {
    let mut pane = pane_with(numbers(1..=10));
    pane.set_unfinished(Some(&"Name: ".into()));
    let buf = render(&mut pane, 10, 3);
    assert!(has_bar(&buf));
    assert_eq!((pane.position(9, 0), pane.position(0, 2)), (None, None));
}

#[test]
fn style_follows_its_text_across_a_wrap() {
    let mut pane = PaneState::default();
    pane.push_styled(&colored("aaaaaaaa redword", &[(9, TextColor::Named(1))]));
    let buf = render(&mut pane, 10, 3);
    assert_eq!(rows(&buf)[..2], ["aaaaaaaa", "redword"]);
    let red: Vec<Color> = (0..7).map(|x| buf[(x, 1)].fg).collect();
    let plain: Vec<Color> = (0..8).map(|x| buf[(x, 0)].fg).collect();
    assert_eq!((red, plain), (vec![Color::Red; 7], vec![Color::Reset; 8]));
}

#[test]
fn wide_grapheme_at_the_end_of_a_row() {
    let mut pane = pane_with(["abcd日本".to_owned()]);
    let buf = render(&mut pane, 5, 3);
    assert_eq!(rows(&buf)[..2], ["abcd", "日本"]);
    assert_eq!(buf[(4, 0)].symbol(), " ");
}

const FAMILY: &str = "👨\u{200D}👩\u{200D}👧";

#[test]
fn cells_take_the_learned_width() {
    let mut pane = PaneState::with_caps(Arc::new(Caps {
        profile: Profile::learn(&[(FAMILY, 8)]),
        ..Caps::default()
    }));
    pane.push(&format!("{FAMILY}x"));
    let buf = render(&mut pane, 20, 3);
    let family = &buf[(0, 0)];
    assert_eq!(
        (family.diff_option, buf[(8, 0)].symbol()),
        (
            CellDiffOption::ForcedWidth(NonZeroU16::new(8).unwrap()),
            "x"
        )
    );
}

#[test]
fn learned_width_of_a_class_that_is_not_risky_is_forced() {
    let mut pane = PaneState::with_caps(Arc::new(Caps {
        profile: Profile::learn(&[("①", 2)]),
        ..Caps::default()
    }));
    pane.push("①x");
    let buf = render(&mut pane, 20, 3);
    assert_eq!(
        (buf[(0, 0)].diff_option, buf[(2, 0)].symbol()),
        (
            CellDiffOption::ForcedWidth(NonZeroU16::new(2).unwrap()),
            "x"
        )
    );
}

#[test]
fn cells_take_the_default_width() {
    let mut pane = pane_with([format!("{FAMILY}x")]);
    let buf = render(&mut pane, 20, 3);
    let family = &buf[(0, 0)];
    assert_eq!(
        (family.diff_option, buf[(2, 0)].symbol()),
        (
            CellDiffOption::ForcedWidth(NonZeroU16::new(2).unwrap()),
            "x"
        )
    );
}

#[test]
fn unfinished_line_replaced_by_line() {
    let mut pane = pane_with(numbers(1..=2));
    pane.set_unfinished(Some(&"hel".into()));
    assert_eq!(rows(&render(&mut pane, 20, 4))[3], "hel");
    pane.push("hello");
    let shown = rows(&render(&mut pane, 20, 4));
    assert_eq!(shown.iter().rfind(|row| !row.is_empty()).unwrap(), "hello");
    assert!(!shown.iter().any(|row| row == "hel"), "{shown:?}");
}

#[test]
fn a_pushed_system_line_keeps_the_unfinished_line() {
    let mut pane = PaneState::default();
    pane.set_unfinished(Some(&"Name: ".into()));
    pane.push_line(Line {
        number: 0,
        owner: None,
        kind: LineKind::System,
        text: "connected".to_owned(),
        runs: Vec::new(),
        left_out: false,
        divider: None,
    });
    let shown = rows(&render(&mut pane, 20, 4));
    assert_eq!(shown.iter().rfind(|row| !row.is_empty()).unwrap(), "Name:");
}

#[test]
fn unfinished_line_replaced_by_unfinished_line() {
    let mut pane = pane_with(numbers(1..=2));
    pane.set_unfinished(Some(&"Name: ".into()));
    render(&mut pane, 20, 4);
    pane.set_unfinished(Some(&"Password: ".into()));
    let shown = rows(&render(&mut pane, 20, 4));
    assert_eq!(shown[3], "Password:");
    assert!(
        !shown.iter().any(|row| row.starts_with("Name:")),
        "{shown:?}"
    );
}

#[test]
fn selection_copies_game_lines() {
    let mut pane = pane_with(["first line here".to_owned(), "second".to_owned()]);
    render(&mut pane, 10, 5);
    let first = id_of(&mut pane, "first line here");
    let second = id_of(&mut pane, "second");
    pane.select(
        Position {
            line: first,
            byte: 6,
        },
        Position {
            line: second,
            byte: 6,
        },
    );
    assert_eq!(pane.copy_text().as_deref(), Some("line here\nsecond"));
}

#[test]
fn selection_shows_in_reverse() {
    use ratatui::style::Modifier;
    let mut pane = pane_with(["first line here".to_owned()]);
    let line = id_of(&mut pane, "first line here");
    pane.select(Position { line, byte: 11 }, Position { line, byte: 15 });
    let buf = render(&mut pane, 20, 3);
    let reversed: Vec<u16> = (0..20)
        .filter(|x| buf[(*x, 0)].modifier.contains(Modifier::REVERSED))
        .collect();
    assert_eq!(reversed, [11, 12, 13, 14]);
}

const MAP: &str = "https://example.com/map.png";

/// An empty pane in a terminal that draws kitty images if `graphics`.
fn image_pane(graphics: bool) -> PaneState {
    PaneState::with_caps(Arc::new(Caps {
        graphics,
        ..Caps::default()
    }))
}

/// Adds an image line for `url`, with no owner, at the bottom of `pane`.
fn push_url(pane: &mut PaneState, url: &str) {
    push_url_of(pane, url, None);
}

/// Adds the image line of `url` with `owner`, as the core gives it in a shared pane.
fn push_url_of(pane: &mut PaneState, url: &str, owner: Option<&str>) {
    pane.push_line(Line {
        number: 0,
        owner: owner.map(ToOwned::to_owned),
        kind: LineKind::Image { event: 1 },
        text: url.to_owned(),
        runs: Vec::new(),
        left_out: false,
        divider: None,
    });
}

/// Shows `image` in the lines of `url`.
fn show(pane: &mut PaneState, url: &str, image: Image) {
    let mut pictures = Pictures::default();
    pictures.show(url, image);
    pane.set_pictures(pictures.into());
}

/// Adds an image line for `url` that shows `image` at the bottom of `pane`.
fn push_image(pane: &mut PaneState, url: &str, image: Image) {
    push_url(pane, url);
    show(pane, url, image);
}

fn is_placeholder(buf: &Buffer, x: u16, y: u16) -> bool {
    split(buf[(x, y)].symbol()).1.starts_with('\u{10EEEE}')
}

/// The number of rows of `buf` that start with a placeholder, and the number of placeholders
/// in the first row.
fn placeholder_size(buf: &Buffer) -> (usize, usize) {
    let rows = (0..buf.area.height)
        .filter(|&y| is_placeholder(buf, 0, y))
        .count();
    let columns = (0..buf.area.width)
        .filter(|&x| is_placeholder(buf, x, 0))
        .count();
    (rows, columns)
}

#[test]
fn image_rows_do_not_wrap() {
    let mut pane = image_pane(true);
    push_image(&mut pane, MAP, Image::new(7, 4, 10).unwrap());
    let rows: Vec<usize> = [40, 20]
        .map(|width| placeholder_size(&render(&mut pane, width, 10)).0)
        .to_vec();
    assert_eq!(rows, [4, 4]);
}

#[test]
fn image_placeholder_cells() {
    let mut pane = image_pane(true);
    push_image(&mut pane, MAP, Image::new(7, 4, 10).unwrap());
    let buf = render(&mut pane, 40, 10);
    let cell = &buf[(2, 1)];
    assert_eq!(
        (split(cell.symbol()).1, cell.fg),
        ("\u{10EEEE}\u{030D}\u{030E}", Color::Rgb(0, 0, 7))
    );
}

#[test]
fn a_backdrop_keeps_the_image_id() {
    let mut pane = image_pane(true);
    push_image(&mut pane, MAP, Image::new(7, 4, 10).unwrap());
    let mut buf = render(&mut pane, 40, 10);
    let backdrop = Style::default()
        .fg(Color::Red)
        .underline_color(Color::Green);
    assert!(split(buf[(2, 1)].symbol()).0.is_some());
    mu_tui::modal::lay_backdrop(&mut buf, backdrop);
    let ids = |at| (buf[at].fg, buf[at].underline_color);
    assert_eq!(ids((2, 1)), (Color::Rgb(0, 0, 7), Color::Reset));
    assert_eq!(ids((20, 8)), (Color::Red, Color::Green));
}

#[test]
fn image_rows_capped_at_297() {
    let sizes: Vec<(usize, usize)> = [(297, 10), (298, 10), (400, 10), (1, 298), (0, 0)]
        .into_iter()
        .map(|(rows, columns)| {
            let mut pane = image_pane(true);
            push_image(&mut pane, MAP, Image::new(7, rows, columns).unwrap());
            placeholder_size(&render(&mut pane, 300, 400))
        })
        .collect();
    assert_eq!(sizes, [(297, 10), (297, 10), (297, 10), (1, 297), (1, 1)]);
}

#[test]
fn image_id_above_255() {
    let mut pane = image_pane(true);
    push_image(&mut pane, MAP, Image::new(256, 2, 3).unwrap());
    let buf = render(&mut pane, 10, 4);
    let colors: Vec<Color> = (0..2)
        .flat_map(|y| (0..3).map(move |x| (x, y)))
        .map(|(x, y)| buf[(x, y)].fg)
        .collect();
    assert_eq!(colors, [Color::Rgb(0, 1, 0); 6]);
}

#[test]
fn image_wider_than_the_pane() {
    let mut pane = image_pane(true);
    push_image(&mut pane, MAP, Image::new(7, 2, 10).unwrap());
    let buf = render(&mut pane, 5, 4);
    let cells: Vec<String> = (0..2)
        .flat_map(|y| (0..5).map(move |x| (x, y)))
        .map(|(x, y)| split(buf[(x, y)].symbol()).1.to_owned())
        .collect();
    let marks = ['\u{0305}', '\u{030D}', '\u{030E}', '\u{0310}', '\u{0312}'];
    let want: Vec<String> = (0..2)
        .flat_map(|row| (0..5).map(move |column| (row, column)))
        .map(|(row, column)| ['\u{10EEEE}', marks[row], marks[column]].iter().collect())
        .collect();
    assert_eq!(cells, want);
}

#[test]
fn image_url_fallback() {
    let mut pane = image_pane(false);
    push_image(&mut pane, MAP, Image::new(7, 4, 10).unwrap());
    assert_eq!(rows(&render(&mut pane, 40, 3)), [MAP, "", ""]);
}

#[test]
fn url_with_control_characters() {
    let mut pane = image_pane(false);
    push_image(
        &mut pane,
        "https://x/\x1b[2J\x07",
        Image::new(7, 4, 10).unwrap(),
    );
    assert_eq!(
        rows(&render(&mut pane, 40, 1)),
        ["https://x/\u{FFFD}[2J\u{FFFD}"]
    );
}

#[test]
fn image_copies_its_url() {
    let mut pane = image_pane(true);
    pane.push("before");
    push_image(&mut pane, MAP, Image::new(7, 2, 10).unwrap());
    pane.push("after");
    render(&mut pane, 40, 6);
    let press = pane.position(1, 1).unwrap();
    let end = pane.position(4, 2).unwrap();
    pane.press(press);
    pane.drag(end);
    assert_eq!(pane.release().as_deref(), Some(MAP));
}

#[test]
fn a_line_shows_its_url_until_the_picture_comes() {
    let mut pane = image_pane(true);
    push_url(&mut pane, MAP);
    let before = rows(&render(&mut pane, 40, 3));
    show(&mut pane, MAP, Image::new(300, 2, 5).unwrap());
    let after = placeholder_size(&render(&mut pane, 40, 3));
    assert_eq!(
        (before, after),
        (vec![MAP.to_owned(), String::new(), String::new()], (2, 5))
    );
}

#[test]
fn a_failed_line_shows_the_reason_first() {
    let mut pane = image_pane(true);
    push_url(&mut pane, MAP);
    let mut pictures = Pictures::default();
    pictures.fail(MAP, "the host answered with the status 404");
    pane.set_pictures(pictures.into());
    let shown = rows(&render(&mut pane, 90, 1));
    let press = pane.position(3, 0).unwrap();
    pane.press(press);
    pane.drag(press);
    assert_eq!(
        (shown, pane.release().as_deref()),
        (
            vec![format!(
                "no picture, the host answered with the status 404: {MAP}"
            )],
            Some(MAP)
        )
    );
}

#[test]
fn a_reason_with_control_characters() {
    let mut pane = image_pane(true);
    push_url(&mut pane, MAP);
    let mut pictures = Pictures::default();
    pictures.fail(MAP, "bad\x1b[2J\x07");
    pane.set_pictures(pictures.into());
    assert_eq!(
        rows(&render(&mut pane, 90, 1)),
        [format!("no picture, bad\u{FFFD}[2J\u{FFFD}: {MAP}")]
    );
}

#[test]
fn a_selected_image_line_is_in_reverse() {
    use ratatui::style::Modifier;
    let mut pane = image_pane(true);
    push_url(&mut pane, MAP);
    render(&mut pane, 40, 1);
    let press = pane.position(3, 0).unwrap();
    pane.press(press);
    pane.drag(press);
    let buf = render(&mut pane, 40, 1);
    let reversed = (0..40)
        .filter(|x| buf[(*x, 0)].modifier.contains(Modifier::REVERSED))
        .count();
    assert_eq!(reversed, MAP.len());
}

#[test]
fn a_pane_at_the_bottom_stays_there() {
    let mut pane = image_pane(true);
    for line in numbers(1..=10) {
        pane.push(&line);
    }
    push_url(&mut pane, MAP);
    render(&mut pane, 40, 6);
    show(&mut pane, MAP, Image::new(300, 5, 10).unwrap());
    let buf = render(&mut pane, 40, 6);
    let last = split(buf[(0, 5)].symbol()).1.to_owned();
    assert_eq!(
        (rows(&buf)[0].as_str(), last.as_str()),
        ("10", "\u{10EEEE}\u{0312}\u{0305}")
    );
}

/// A pane with the lines 1 to 5, `first`, an image line for [`MAP`], and the lines 11 to 20.
fn pane_around_an_image() -> PaneState {
    let mut pane = image_pane(true);
    for line in numbers(1..=5) {
        pane.push(&line);
    }
    pane.push("first");
    push_url(&mut pane, MAP);
    for line in numbers(11..=20) {
        pane.push(&line);
    }
    pane
}

#[test]
fn a_scrolled_pane_keeps_its_top_line() {
    let mut pane = pane_around_an_image();
    render(&mut pane, 40, 4);
    pane.scroll_rows(-8);
    let before = rows(&render(&mut pane, 40, 4));
    show(&mut pane, MAP, Image::new(300, 5, 10).unwrap());
    let after = rows(&render(&mut pane, 40, 4));
    assert_eq!(
        (&before[..2], after[0].as_str()),
        (&["first".to_owned(), MAP.to_owned()][..], "first")
    );
}

#[test]
fn the_image_line_at_the_top_stays_at_the_top() {
    let mut pane = pane_around_an_image();
    show(&mut pane, MAP, Image::new(300, 5, 10).unwrap());
    render(&mut pane, 40, 4);
    pane.scroll_rows(-8);
    let top = split(render(&mut pane, 40, 4)[(0, 0)].symbol())
        .1
        .to_owned();
    pane.set_pictures(Arc::default());
    let after = rows(&render(&mut pane, 40, 4));
    show(&mut pane, MAP, Image::new(301, 5, 10).unwrap());
    let back = split(render(&mut pane, 40, 4)[(0, 0)].symbol())
        .1
        .to_owned();
    assert_eq!(
        (top.as_str(), after[0].as_str(), back.as_str()),
        (
            "\u{10EEEE}\u{0310}\u{0305}",
            MAP,
            "\u{10EEEE}\u{0305}\u{0305}"
        )
    );
}

#[test]
fn an_image_line_in_a_pane_of_all_the_worlds() {
    let caps = Caps {
        graphics: true,
        ..Caps::default()
    };
    let source = Source::new(|_, _| mu_model::Page::default());
    let mut pane = PaneState::of(source, Look::default(), caps.into());
    push_url_of(&mut pane, MAP, Some("alpha/aria"));
    let copy = |pane: &mut PaneState| {
        let press = pane.position(1, 0).unwrap();
        pane.press(press);
        pane.drag(press);
        pane.release()
    };
    let before = rows(&render(&mut pane, 50, 1));
    let first = copy(&mut pane);
    show(&mut pane, MAP, Image::new(300, 1, 5).unwrap());
    let after = placeholder_size(&render(&mut pane, 50, 1));
    let url = Some(MAP.to_owned());
    assert_eq!(
        (before, first, after, copy(&mut pane)),
        (vec![format!("alpha/aria: {MAP}")], url.clone(), (1, 5), url)
    );
}

#[test]
fn a_selection_keeps_its_copy_text() {
    let mut pane = pane_around_an_image();
    let (from, to) = (id_of(&mut pane, "first"), id_of(&mut pane, "11"));
    pane.select(
        Position {
            line: from,
            byte: 2,
        },
        Position { line: to, byte: 1 },
    );
    let before = pane.copy_text();
    show(&mut pane, MAP, Image::new(300, 5, 10).unwrap());
    let want = Some(format!("rst\n{MAP}\n1"));
    assert_eq!((before, pane.copy_text()), (want.clone(), want));
}

#[test]
fn resize_that_shows_the_bottom_follows_new_lines() {
    let mut pane = pane_with(numbers(1..=10));
    render(&mut pane, 20, 3);
    pane.scroll_rows(-1);
    render(&mut pane, 20, 3);
    assert_eq!(rows(&render(&mut pane, 20, 5)), ["6", "7", "8", "9", "10"]);
    pane.push("11");
    pane.push("12");
    assert_eq!(rows(&render(&mut pane, 20, 5)).last().unwrap(), "12");
}

#[test]
fn resize_that_fits_every_row_hides_the_bar() {
    let mut pane = pane_with(numbers(1..=4));
    render(&mut pane, 20, 2);
    pane.scroll_rows(-1);
    let buf = render(&mut pane, 20, 6);
    assert_eq!((has_bar(&buf), pane.anchor()), (false, None));
}

#[test]
fn image_ids_outside_24_bits_are_refused() {
    let ids: Vec<Option<u32>> = [0, 1, 0x00FF_FFFF, 0x0100_0000]
        .into_iter()
        .map(|id| Image::new(id, 1, 1).map(Image::id))
        .collect();
    assert_eq!(ids, [None, Some(1), Some(0x00FF_FFFF), None]);
}

#[test]
fn empty_line_renders_an_empty_row() {
    let mut pane = pane_with(["a", "", "b"].map(str::to_owned));
    assert_eq!(rows(&render(&mut pane, 20, 3)), ["a", "", "b"]);
}

#[test]
fn grapheme_wider_than_the_pane_renders_as_one_replacement() {
    let mut pane = pane_with(["x日y".to_owned()]);
    assert_eq!(rows(&render(&mut pane, 1, 3)), ["x", "\u{FFFD}", "y"]);
}

#[test]
fn empty_pane_after_trims_renders_an_empty_area() {
    let mut pane = PaneState::default();
    pane.trim(1);
    pane.trim(0);
    let buf = render(&mut pane, 20, 3);
    assert_eq!(buf, Buffer::empty(buf.area));
}

#[test]
fn trim_moves_the_anchor_to_the_oldest_live_line() {
    let mut pane = pane_with(numbers(1..=10));
    render(&mut pane, 20, 3);
    pane.scroll_pages(-3);
    pane.trim(5);
    assert_eq!(pane.anchor().map(|at| at.line), Some(id_of(&mut pane, "6")));
}

#[test]
fn scroll_back_holds_when_lines_wrap_beside_the_bar() {
    let mut pane = pane_with(std::iter::repeat_n("a".repeat(10), 10));
    let bottom = rows(&render(&mut pane, 10, 3));
    pane.scroll_rows(-1);
    assert_ne!(rows(&render(&mut pane, 10, 3)), bottom);
}

#[test]
fn render_at_zero_width_keeps_the_scroll_position() {
    let mut pane = pane_with(numbers(1..=10));
    render(&mut pane, 20, 3);
    pane.scroll_rows(-2);
    let anchor = pane.anchor();
    render(&mut pane, 0, 3);
    assert_eq!((anchor.is_some(), pane.anchor()), (true, anchor));
}

#[test]
fn zero_width_grapheme_after_a_full_row_draws_nothing() {
    let mut pane = pane_with(["a".repeat(20) + "\u{200B}"]);
    assert_eq!(
        rows(&render(&mut pane, 20, 3)),
        ["a".repeat(20), String::new(), String::new()]
    );
}

#[test]
fn zero_width_grapheme_after_a_full_unfinished_line_draws_nothing() {
    let mut pane = PaneState::default();
    let prompt = "a".repeat(20) + "\u{200B}";
    pane.set_unfinished(Some(&prompt.as_str().into()));
    assert_eq!(rows(&render(&mut pane, 20, 1)), ["a".repeat(20)]);
}

#[test]
fn zero_width_grapheme_at_the_end_of_a_row_takes_no_cell() {
    let mut pane = pane_with(["ab\u{200B}".to_owned()]);
    assert_eq!(render(&mut pane, 20, 1)[(2, 0)].symbol(), " ");
}

/// The foreground color of each cell of the first row.
fn colors(buf: &Buffer, width: u16) -> Vec<Color> {
    (0..width).map(|x| buf[(x, 0)].fg).collect()
}

#[test]
fn pushed_escape_reaches_no_cell() {
    let mut pane = PaneState::default();
    pane.push("a\x1b[2Jb");
    assert_eq!(rows(&render(&mut pane, 10, 1)), ["a\u{FFFD}[2Jb"]);
}

#[test]
fn unfinished_escape_reaches_no_cell() {
    let mut pane = PaneState::default();
    pane.set_unfinished(Some(&"a\x07b".into()));
    assert_eq!(rows(&render(&mut pane, 10, 1)), ["a\u{FFFD}b"]);
}

#[test]
fn style_after_a_wider_replacement_starts_at_its_char() {
    let mut pane = PaneState::default();
    let (red, blue) = (TextColor::Named(1), TextColor::Named(4));
    pane.push_styled(&colored("\u{85}ab", &[(0, red), (3, blue)]));
    assert_eq!(
        colors(&render(&mut pane, 3, 1), 3),
        [Color::Red, Color::Red, Color::Blue]
    );
}

#[test]
fn placeholder_char_in_text_is_a_replacement() {
    let mut pane = PaneState::default();
    pane.push("\u{10EEEE}b");
    assert_eq!(rows(&render(&mut pane, 3, 1)), ["\u{FFFD}b"]);
}

fn small_pane_without_its_first_line() -> PaneState {
    let mut pane = PaneState::default();
    for line in ["a", "b", "c", "d"] {
        pane.push(line);
    }
    pane.trim(1);
    pane
}

#[test]
fn select_on_a_dropped_line_starts_at_the_oldest_live_line() {
    let mut pane = small_pane_without_its_first_line();
    let b = id_of(&mut pane, "b");
    let c = id_of(&mut pane, "c");
    pane.select(
        Position {
            line: LineId(0),
            byte: 0,
        },
        Position { line: c, byte: 1 },
    );
    assert_eq!(
        (pane.selection(), pane.copy_text().as_deref()),
        (
            Some((Position { line: b, byte: 0 }, Position { line: c, byte: 1 })),
            Some("b\nc")
        )
    );
}

#[test]
fn select_with_both_ends_on_dropped_lines_selects_nothing() {
    let mut pane = small_pane_without_its_first_line();
    pane.select(
        Position {
            line: LineId(0),
            byte: 0,
        },
        Position {
            line: LineId(0),
            byte: 1,
        },
    );
    assert_eq!(pane.selection(), None);
}

#[test]
fn press_on_a_dropped_line_starts_at_the_oldest_live_line() {
    let mut pane = small_pane_without_its_first_line();
    let b = id_of(&mut pane, "b");
    pane.press(Position {
        line: LineId(0),
        byte: 0,
    });
    assert_eq!(
        pane.selection(),
        Some((Position { line: b, byte: 0 }, Position { line: b, byte: 0 }))
    );
}

#[test]
fn select_inside_a_char_starts_at_the_char() {
    let mut pane = pane_with(["a日b".to_owned()]);
    let line = id_of(&mut pane, "a日b");
    pane.select(Position { line, byte: 2 }, Position { line, byte: 4 });
    assert_eq!(
        (pane.selection(), pane.copy_text().as_deref()),
        (
            Some((Position { line, byte: 1 }, Position { line, byte: 4 })),
            Some("日")
        )
    );
}

#[test]
fn press_inside_a_char_starts_at_the_char() {
    let mut pane = pane_with(["a日b".to_owned()]);
    let line = id_of(&mut pane, "a日b");
    pane.press(Position { line, byte: 2 });
    pane.drag(Position { line, byte: 4 });
    assert_eq!(pane.release().as_deref(), Some("日b"));
}

#[test]
fn select_past_the_end_of_a_line_ends_at_the_line() {
    let mut pane = pane_with(["abc".to_owned()]);
    let line = id_of(&mut pane, "abc");
    pane.select(Position { line, byte: 1 }, Position { line, byte: 9 });
    assert_eq!(pane.copy_text().as_deref(), Some("bc"));
}

#[test]
fn select_past_the_newest_line_ends_at_the_newest_line() {
    let mut pane = pane_with(["abc".to_owned()]);
    let line = id_of(&mut pane, "abc");
    pane.select(
        Position { line, byte: 1 },
        Position {
            line: LineId(line.0 + 5),
            byte: 0,
        },
    );
    assert_eq!(pane.copy_text().as_deref(), Some("bc"));
}

#[test]
fn select_in_an_empty_pane_selects_nothing() {
    let mut pane = PaneState::default();
    pane.select(
        Position {
            line: LineId(0),
            byte: 0,
        },
        Position {
            line: LineId(0),
            byte: 0,
        },
    );
    assert_eq!(pane.selection(), None);
}

#[test]
fn caps_come_from_the_outcome() {
    let profile = Profile::learn(&[("①", 2)]);
    let outcome = Outcome {
        profile: profile.clone(),
        graphics: true,
        ..Outcome::default()
    };
    let caps = Caps::from(&outcome);
    assert_eq!((caps.profile, caps.graphics), (profile, true));
}

/// A pane of the lines `1` to `10`, drawn at `width` by `height`, then scrolled back by `rows`.
fn scrolled(width: u16, height: u16, rows: i32) -> PaneState {
    let mut pane = pane_with(numbers(1..=10));
    render(&mut pane, width, height);
    pane.scroll_rows(-rows);
    pane
}

/// The mark of a line that came after the pane left its bottom.
const MARK: &str = "↓";

#[test]
fn a_new_line_below_a_scrolled_pane() {
    let mut pane = scrolled(20, 3, 4);
    render(&mut pane, 20, 3);
    pane.push("11");
    let buf = render(&mut pane, 20, 3);
    assert_eq!(rows(&buf), ["4", "5", "6"]);
    assert_eq!(last_column(&buf)[2], MARK);
    // The style of the part `scroll-unseen`, in the 256 colors of a terminal with no `COLORTERM`.
    let gold = anstyle_lossy::rgb_to_xterm(anstyle::RgbColor(0xe5, 0xc0, 0x7b)).index();
    let cell = &buf[(19, 2)];
    assert_eq!(
        (cell.fg, cell.modifier),
        (Color::Indexed(gold), ratatui::style::Modifier::BOLD)
    );
}

#[test]
fn a_scroll_with_no_new_line() {
    let mut pane = scrolled(20, 3, 1);
    let buf = render(&mut pane, 20, 3);
    assert!(has_bar(&buf) && !last_column(&buf).contains(&MARK));
}

#[test]
fn forward_but_not_to_the_bottom() {
    let mut pane = scrolled(20, 3, 4);
    pane.push("11");
    render(&mut pane, 20, 3);
    pane.scroll_rows(1);
    let buf = render(&mut pane, 20, 3);
    assert_eq!(rows(&buf), ["5", "6", "7"]);
    assert_eq!(last_column(&buf)[2], MARK);
}

#[test]
fn the_mark_goes_at_the_bottom() {
    let mut pane = scrolled(20, 3, 4);
    pane.push("11");
    assert_eq!(last_column(&render(&mut pane, 20, 3))[2], MARK);
    pane.to_bottom();
    render(&mut pane, 20, 3);
    pane.scroll_rows(-1);
    let buf = render(&mut pane, 20, 3);
    assert_eq!(rows(&buf), ["8", "9", "10"]);
    assert!(!last_column(&buf).contains(&MARK));
}

#[test]
fn an_unfinished_line_gives_no_mark() {
    let mut pane = scrolled(20, 3, 4);
    pane.set_unfinished(Some(&"Name: ".into()));
    let buf = render(&mut pane, 20, 3);
    assert_eq!(rows(&buf)[2], "Name:");
    assert!(!last_column(&buf).contains(&MARK));
}

#[test]
fn the_mark_above_an_unfinished_line() {
    let mut pane = scrolled(20, 4, 4);
    pane.push("11");
    pane.set_unfinished(Some(&"Name: ".into()));
    let buf = render(&mut pane, 20, 4);
    assert_eq!(rows(&buf)[3], "Name:");
    assert_eq!(last_column(&buf)[2..], [MARK, " "]);
}

#[test]
fn a_scroll_bar_of_one_row() {
    let mut pane = scrolled(20, 1, 4);
    pane.push("11");
    let buf = render(&mut pane, 20, 1);
    assert_eq!(last_column(&buf), [BAR[0]]);
}

/// Draws `pane` in `height` rows below a row of `title`, or at the row 0 with no such row, and
/// gives the rows of the screen.
fn below_title(pane: &mut PaneState, height: u16, title: bool) -> Vec<String> {
    let top = u16::from(title);
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, height + top));
    if title {
        buf.set_string(0, 0, "title", Style::default());
    }
    OutputPane.render(Rect::new(0, top, 20, height), &mut buf, pane);
    (0..buf.area.height)
        .map(|y| (0..20).map(|x| buf[(x, y)].symbol()).collect::<String>())
        .map(|row| row.trim_end().to_owned())
        .collect()
}

#[test]
fn a_pane_with_room_for_the_unfinished_line_only() {
    let mut pane = scrolled(20, 1, 4);
    pane.push("11");
    pane.set_unfinished(Some(&"Name: ".into()));
    assert_eq!(below_title(&mut pane, 1, true), ["title", "Name:"]);
}

#[test]
fn the_mark_stays_in_the_scroll_bar() {
    for height in 0..=2 {
        for unfinished in [false, true] {
            for title in [false, true] {
                let mut pane = scrolled(20, 2, 4);
                pane.push("11");
                if unfinished {
                    pane.set_unfinished(Some(&"Name: ".into()));
                }
                let screen = below_title(&mut pane, height, title);
                let marks: Vec<usize> = (0..screen.len())
                    .filter(|row| screen[*row].contains(MARK))
                    .collect();
                // Only the pane of two rows with no unfinished line has a bar of two rows.
                let wanted = if height == 2 && !unfinished {
                    vec![1 + usize::from(title)]
                } else {
                    Vec::new()
                };
                assert_eq!(marks, wanted, "{height} {unfinished} {title}: {screen:?}");
                assert!(!title || screen[0] == "title", "{screen:?}");
            }
        }
    }
}

/// One step of the property test of the mark.
#[derive(Clone, Debug)]
enum MarkStep {
    Push,
    Scroll(i32),
    Top,
    Bottom,
}

fn mark_step() -> impl proptest::strategy::Strategy<Value = MarkStep> {
    use proptest::prelude::*;
    prop_oneof![
        Just(MarkStep::Push),
        (-12..12).prop_map(MarkStep::Scroll),
        Just(MarkStep::Top),
        Just(MarkStep::Bottom),
    ]
}

proptest::proptest! {
    /// The mark shows if and only if a line came after the pane was last at its bottom.
    #[test]
    fn no_mark_at_the_bottom(
        steps in proptest::collection::vec(mark_step(), 0..40),
        height in 2u16..6,
    ) {
        let mut pane = pane_with(numbers(1..=10));
        render(&mut pane, 20, height);
        let mut waits = false;
        for step in steps {
            match step {
                MarkStep::Push => {
                    waits = pane.anchor().is_some();
                    pane.push("new");
                }
                MarkStep::Scroll(rows) => pane.scroll_rows(rows),
                MarkStep::Top => pane.to_top(),
                MarkStep::Bottom => pane.to_bottom(),
            }
            let buf = render(&mut pane, 20, height);
            waits &= pane.anchor().is_some();
            proptest::prop_assert_eq!(last_column(&buf).contains(&MARK), waits);
        }
    }
}

/// Noon of 2026-12-26 in UTC.
const NOON_MS: i64 = 1_798_286_400_000;

/// A new date, Sat 26 Dec.
const NEW_DATE: Divider = Divider {
    day: Some(NewDay {
        time_ms: NOON_MS,
        other_year: false,
    }),
    reconnect: None,
};

/// The row of [`NEW_DATE`] in a pane of 20 columns with a scroll bar.
const DATE_ROW: &str = "── Sat 26 Dec ─────";

fn push_with(pane: &mut PaneState, text: &str, divider: Option<Divider>) {
    pane.push_line(Line {
        number: 0,
        text: text.to_owned(),
        runs: Vec::new(),
        kind: LineKind::Game,
        owner: None,
        left_out: false,
        divider,
    });
}

/// A pane with the lines 1 to `last`, where each line of `dated` has a new date.
fn dated(last: u32, dated: &[u32]) -> PaneState {
    let mut pane = PaneState::default();
    for number in 1..=last {
        let divider = dated.contains(&number).then_some(NEW_DATE);
        push_with(&mut pane, &number.to_string(), divider);
    }
    pane
}

#[test]
fn a_new_date() {
    let mut pane = dated(2, &[2]);
    assert_eq!(
        rows(&render(&mut pane, 30, 3)),
        ["1", "── Sat 26 Dec ────────────────", "2"]
    );
}

#[test]
fn the_look_of_a_pane_with_both_boundaries() {
    let mut pane = PaneState::default();
    push_with(&mut pane, "The lamp goes out.", None);
    let reconnect = Some(Reconnect {
        connected_ms: NOON_MS,
        other_day: false,
        away_ms: 13 * 3_600_000,
    });
    let both = Divider {
        reconnect,
        ..NEW_DATE
    };
    push_with(&mut pane, "connected", Some(both));
    push_with(&mut pane, "Welcome back.", None);
    insta::assert_snapshot!(rows(&render(&mut pane, 60, 4)).join("\n"));
}

#[test]
fn scroll_by_one_row_onto_a_time_divider() {
    let mut pane = dated(5, &[3]);
    let bottom = rows(&render(&mut pane, 20, 3));
    pane.scroll_rows(-1);
    let back = rows(&render(&mut pane, 20, 3));
    pane.scroll_rows(1);
    let forward = rows(&render(&mut pane, 20, 3));
    assert_eq!(
        (bottom, back, forward),
        (
            ["3", "4", "5"].map(str::to_owned).to_vec(),
            [DATE_ROW, "3", "4"].map(str::to_owned).to_vec(),
            ["3", "4", "5"].map(str::to_owned).to_vec(),
        )
    );
}

/// A pane of 10 lines whose top row is the time divider of the line 5.
fn scrolled_to_a_time_divider() -> PaneState {
    let mut pane = dated(10, &[5]);
    render(&mut pane, 20, 3);
    pane.scroll_rows(-4);
    assert_eq!(rows(&render(&mut pane, 20, 3)), [DATE_ROW, "5", "6"]);
    pane
}

#[test]
fn a_resize_with_a_time_divider_at_the_top() {
    let mut pane = scrolled_to_a_time_divider();
    assert_eq!(
        rows(&render(&mut pane, 15, 4)),
        ["── Sat 26 Dec", "5", "6", "7"]
    );
}

#[test]
fn new_lines_with_a_time_divider_at_the_top() {
    let mut pane = scrolled_to_a_time_divider();
    pane.push("11");
    pane.push("12");
    assert_eq!(rows(&render(&mut pane, 20, 3)), [DATE_ROW, "5", "6"]);
}

#[test]
fn the_oldest_line_has_a_time_divider() {
    let mut pane = dated(10, &[4]);
    pane.trim(3);
    render(&mut pane, 20, 3);
    pane.to_top();
    assert_eq!(rows(&render(&mut pane, 20, 3)), [DATE_ROW, "4", "5"]);
}

#[test]
fn the_line_under_the_top_time_divider_goes() {
    let mut pane = dated(10, &[3, 5]);
    render(&mut pane, 20, 3);
    pane.scroll_rows(-7);
    assert_eq!(rows(&render(&mut pane, 20, 3))[..2], [DATE_ROW, "3"]);
    pane.trim(4);
    assert_eq!(rows(&render(&mut pane, 20, 3)), ["5", "6", "7"]);
}

#[test]
fn a_time_divider_that_takes_the_last_free_row() {
    let mut pane = dated(3, &[3]);
    let buf = render(&mut pane, 20, 3);
    assert_eq!(
        (has_bar(&buf), rows(&buf)),
        (
            true,
            vec!["2".to_owned(), DATE_ROW.to_owned(), "3".to_owned()]
        )
    );
}

#[test]
fn the_scroll_bar_counts_lines() {
    let mut pane = dated(100, &(2..=100).collect::<Vec<_>>());
    render(&mut pane, 20, 10);
    // The line n is the row 2n - 1, and the top row at the bottom is the row 190.
    pane.scroll_rows(-91);
    let buf = render(&mut pane, 20, 10);
    assert_eq!(rows(&buf)[0], "50");
    let last = last_column(&buf);
    let thumb: Vec<usize> = (0..10).filter(|&y| last[y] == "█").collect();
    // With each time divider as a line, the thumb is one row lower.
    assert_eq!(thumb, [4]);
}

#[test]
fn a_click_on_a_time_divider() {
    let mut pane = dated(2, &[2]);
    render(&mut pane, 20, 3);
    let places = (0..20).filter_map(|x| pane.position(x, 1)).count();
    assert_eq!(places, 0);
}

/// One line of a pane, and whether it has a time divider.
fn a_line() -> impl proptest::strategy::Strategy<Value = (usize, bool)> {
    use proptest::prelude::*;
    (0usize..25, any::<bool>())
}

/// Each row of the screen: whether it is a time divider, and its position.
fn places(pane: &mut PaneState, width: u16, height: u16) -> Vec<(bool, Option<Position>)> {
    let buf = render(pane, width, height);
    (0..height)
        .map(|y| (buf[(0, y)].symbol() == "─", pane.position(0, y)))
        .collect()
}

proptest::proptest! {
    /// Each time divider is directly above its line, and it counts as one row of a scroll.
    #[test]
    fn a_time_divider_is_at_its_line_for_any_size(
        lines in proptest::collection::vec(a_line(), 1..30),
        width in 2u16..30,
        height in 1u16..12,
        start in 0i32..60,
        step in 0i32..60,
    ) {
        let mut pane = PaneState::default();
        for (length, dated) in &lines {
            push_with(&mut pane, &"a".repeat(*length), dated.then_some(NEW_DATE));
        }
        let has_divider = |at: Position| lines[usize::try_from(at.line.0).unwrap()].1;
        render(&mut pane, width, height);
        pane.scroll_rows(-start);
        let before = places(&mut pane, width, height);
        for (y, (is_divider, at)) in before.iter().enumerate() {
            if *is_divider {
                let cells = (0..width).filter_map(|x| pane.position(x, u16::try_from(y).unwrap()));
                proptest::prop_assert_eq!(cells.count(), 0);
                if let Some((_, below)) = before.get(y + 1) {
                    let below = below.expect("a line below the time divider");
                    proptest::prop_assert!(below.byte == 0 && has_divider(below));
                }
            } else if let Some(at) = at.filter(|at| at.byte == 0 && y > 0) {
                proptest::prop_assert_eq!(before[y - 1].0, has_divider(at), "row {}", y);
            }
        }
        pane.scroll_rows(-step);
        let back = places(&mut pane, width, height);
        pane.scroll_rows(-1);
        // If one more row changes nothing, the scroll reached the top.
        if places(&mut pane, width, height) != back {
            pane.scroll_rows(step + 1);
            proptest::prop_assert_eq!(places(&mut pane, width, height), before);
        }
    }
}
