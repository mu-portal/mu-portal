//! The readout of the text of an editor on a divider line, read from the drawn screen.

mod support;

use mu_proto::{EditorCounts, GetClientConfigResponse};
use mu_tui::probe::Outcome;
use mu_tui::view;
use proptest::prelude::*;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::{Buffer, Cell};
use ratatui::style::{Color, Modifier};
use support::{Client, Msg, press, type_text, update};
use termina::Event as TermEvent;
use termina::event::{KeyCode, Modifiers, MouseEvent, MouseEventKind};

const LIMIT: usize = mu_model::DRAFT_MAX;

/// The full readout of `hello world`.
const FULL: &str = " 11 chars · 2 words · 1 line · <1% of 1 MiB ";

/// The stacked editors `editor` and `notes`.
const STACKED: [&str; 3] = [
    "output",
    "editor below main",
    "editor as notes below editor",
];

/// The layout of the reply, the list and the label form of `[editor-counts]`, and the fields of
/// `[theme]` over the built-in theme.
#[derive(Clone, Copy, Default)]
struct Set<'a> {
    lines: Option<&'a [&'a str]>,
    counts: Option<(&'a [&'a str], &'a str)>,
    theme: &'a [(&'a str, &'a str)],
    typed: bool,
}

impl Set<'_> {
    fn reply(self) -> GetClientConfigResponse {
        let mut reply = GetClientConfigResponse {
            revision: format!("{:?} {:?} {:?}", self.lines, self.counts, self.theme),
            echo: "dim".to_owned(),
            theme: support::builtin_theme(),
            statusline_left: vec![if self.typed { "typed" } else { "world" }.to_owned()],
            ..Default::default()
        };
        if let Some(lines) = self.lines {
            "mine".clone_into(&mut reply.layout_name);
            reply.layout = support::plan(lines).into();
        }
        reply.editor_counts = self
            .counts
            .map(|(show, labels)| EditorCounts {
                show: show.iter().map(|each| (*each).to_owned()).collect(),
                labels: labels.to_owned(),
                ..Default::default()
            })
            .into();
        for (field, value) in self.theme {
            reply.theme.insert((*field).to_owned(), (*value).to_owned());
        }
        reply
    }

    /// A client of the world `alpha/aria` with this configuration.
    fn client(self) -> Client {
        let mut app = support::clocked(Client::new(["alpha/aria".to_owned()]));
        app.apply_config(self.reply());
        draw(&mut app);
        app
    }
}

fn client() -> Client {
    Set::default().client()
}

fn laid(lines: &[&str]) -> Client {
    Set {
        lines: Some(lines),
        ..Set::default()
    }
    .client()
}

fn counting(show: &[&str], labels: &str) -> Client {
    Set {
        counts: Some((show, labels)),
        ..Set::default()
    }
    .client()
}

fn draw_at(app: &mut Client, width: u16, height: u16) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("a terminal");
    terminal.draw(|frame| view(app, frame)).expect("a frame");
    terminal.backend().buffer().clone()
}

fn draw(app: &mut Client) -> Buffer {
    draw_at(app, 80, 24)
}

fn symbols(buffer: &Buffer, y: u16, columns: std::ops::RangeInclusive<u16>) -> String {
    columns
        .map(|x| buffer[(x - 1, y - 1)].symbol())
        .collect::<String>()
}

/// The row `y` of the 80 by 24 screen, from 1.
fn row(app: &mut Client, y: u16) -> String {
    symbols(&draw(app), y, 1..=80)
}

fn screen(buffer: &Buffer) -> String {
    (1..=buffer.area.height)
        .map(|y| symbols(buffer, y, 1..=buffer.area.width) + "\n")
        .collect()
}

fn plain(columns: usize) -> String {
    "─".repeat(columns)
}

fn paste(app: &mut Client, text: &str) {
    update(app, Msg::Terminal(TermEvent::Paste(text.to_owned())));
}

fn pasted(text: &str) -> String {
    let mut app = client();
    paste(&mut app, text);
    row(&mut app, 23)
}

fn alt(app: &mut Client, key: char) {
    press(app, KeyCode::Char(key), Modifiers::ALT);
}

#[test]
fn each_count_has_its_meaning() {
    let typed = |text: &str| {
        let mut app = client();
        type_text(&mut app, text);
        row(&mut app, 23)
    };
    let mut two = client();
    type_text(&mut two, "one");
    press(&mut two, KeyCode::Char('j'), Modifiers::CONTROL);
    type_text(&mut two, "two three");

    for (found, wanted) in [
        (typed("héllo"), "5 chars · 1 word · 1 line ·"),
        (row(&mut two, 23), "13 chars · 3 words · 2 lines ·"),
        (typed(&"x".repeat(100)), "100 chars · 1 word · 1 line ·"),
        (pasted("one\ttwo"), "2 words"),
        (typed("   "), "3 chars · 0 words · 1 line ·"),
    ] {
        assert!(found.contains(wanted), "{wanted}: {found}");
    }
}

#[test]
fn one_of_a_count_is_singular() {
    let mut app = client();
    type_text(&mut app, "a");
    let found = row(&mut app, 23);
    assert!(found.contains(" 1 char · 1 word · 1 line · "), "{found}");
}

#[test]
fn the_limit_is_a_percent_of_bytes() {
    for (text, wanted) in [
        ("a".repeat(10_485), "· <1% of 1 MiB "),
        (
            "é".repeat(5_243),
            " 5243 chars · 1 word · 1 line · 1% of 1 MiB ",
        ),
        ("a".repeat(LIMIT - 1), "· 99% of 1 MiB "),
        ("a".repeat(LIMIT), "· 100% of 1 MiB "),
    ] {
        let found = pasted(&text);
        assert!(found.contains(wanted), "{wanted}: {found}");
    }
}

#[test]
fn a_text_over_the_limit_is_not_saved() {
    let mut app = client();
    paste(&mut app, &"a".repeat(LIMIT + 1));
    let over = row(&mut app, 23);
    press(&mut app, KeyCode::Backspace, Modifiers::NONE);
    let back = row(&mut app, 23);

    assert!(
        over.contains(" 1048577 chars · 1 word · 1 line · over 1 MiB, not saved "),
        "{over}"
    );
    assert!(back.contains("· 100% of 1 MiB "), "{back}");
    assert!(!back.contains("not saved"), "{back}");
}

#[test]
fn the_limit_count_off_still_warns() {
    let mut app = counting(&["chars"], "none");
    paste(&mut app, &"a".repeat(LIMIT + 1));
    let found = row(&mut app, 23);
    assert!(
        found.ends_with(" 1048577 · over 1 MiB, not saved ─"),
        "{found}"
    );
}

/// The line above the editor `scratch` of `columns` columns, which holds `text`, and its width.
fn above_scratch(columns: u16, text: &str) -> (String, usize) {
    let scratch = format!("editor as scratch right of editor, {columns}");
    let mut app = laid(&["output", "editor below main", &scratch]);
    alt(&mut app, 'e');
    paste(&mut app, text);
    let buffer = draw(&mut app);
    let (left, right, top, _) = support::rect_of(&app, "scratch");
    (
        symbols(&buffer, top - 1, left..=right),
        usize::from(right - left + 1),
    )
}

#[test]
fn a_narrow_editor_shortens_the_readout() {
    let words = " 11 chars · 2 words · <1% of 1 MiB ";
    let share = " 11 chars · <1% of 1 MiB ";
    let chars = " 11 chars ";
    let over = "a".repeat(LIMIT + 1);
    let warning = " over 1 MiB, not saved ";
    let mut cases = vec![
        ("hello world", 45, FULL),
        ("hello world", 44, words),
        ("hello world", 36, words),
        ("hello world", 35, share),
        ("hello world", 26, share),
        ("hello world", 25, chars),
        ("hello world", 11, chars),
        ("hello world", 10, ""),
        (&over, 24, warning),
        (&over, 23, ""),
    ];
    cases.extend((1..10).map(|columns| ("hello world", columns, "")));

    for (text, columns, readout) in cases {
        let (found, width) = above_scratch(columns, text);
        let wanted = if readout.is_empty() {
            plain(width)
        } else {
            format!("{}{readout}─", plain(width - readout.chars().count() - 1))
        };
        assert_eq!(found, wanted, "{columns} columns");
    }
}

#[test]
fn the_list_sets_the_order() {
    let mut app = counting(&["words", "chars"], "words");
    type_text(&mut app, "hello world");
    let found = row(&mut app, 23);
    assert_eq!(found, format!("{} 2 words · 11 chars ─", plain(59)));
}

#[test]
fn an_empty_list_shows_nothing() {
    for text in ["hello world".to_owned(), "a".repeat(LIMIT + 1)] {
        let mut app = counting(&[], "words");
        paste(&mut app, &text);
        assert_eq!(row(&mut app, 23), plain(80));
    }
}

#[test]
fn letters_and_no_labels() {
    let all = ["chars", "words", "lines", "limit"];
    for (labels, wanted) in [
        ("letters", " 11c · 2w · 1l · <1% ─"),
        ("none", " 11 · 2 · 1 · <1% ─"),
    ] {
        let mut app = counting(&all, labels);
        type_text(&mut app, "hello world");
        let found = row(&mut app, 23);
        assert!(found.ends_with(wanted), "{labels}: {found}");
    }
}

#[test]
fn chars_match_the_typed_segment() {
    let mut app = Set {
        typed: true,
        ..Set::default()
    }
    .client();
    type_text(&mut app, "héllo ✓");
    let readout = row(&mut app, 23);
    let statusline = row(&mut app, 24);

    assert!(readout.contains(" 7 chars "), "{readout}");
    assert_eq!(statusline.trim(), "7");
}

#[test]
fn counts_follow_a_new_text() {
    let mut app = client();
    type_text(&mut app, "one two");
    let typed = row(&mut app, 23);
    press(&mut app, KeyCode::Enter, Modifiers::NONE);
    let sent = row(&mut app, 23);
    press(&mut app, KeyCode::Up, Modifiers::NONE);
    let walked = row(&mut app, 23);

    assert!(typed.contains(" 7 chars "), "{typed}");
    assert_eq!(sent, plain(80));
    assert!(walked.contains(" 7 chars "), "{walked}");
}

#[test]
fn default_readout() {
    let mut app = client();
    type_text(&mut app, "hello world");

    assert!(row(&mut app, 23).ends_with(&format!("{FULL}─")));
    assert_eq!(row(&mut app, 22).trim_end(), "hello world");
}

#[test]
fn an_empty_editor_has_none() {
    let mut app = client();
    type_text(&mut app, "hi");
    press(&mut app, KeyCode::Backspace, Modifiers::NONE);
    press(&mut app, KeyCode::Backspace, Modifiers::NONE);
    assert_eq!(row(&mut app, 23), plain(80));
}

#[test]
fn no_line_below_takes_the_line_above() {
    let mut app = laid(&["output", "editor below main"]);
    type_text(&mut app, "one");
    let found = row(&mut app, 23);
    assert!(
        found.ends_with(" 3 chars · 1 word · 1 line · <1% of 1 MiB ─"),
        "{found}"
    );
}

#[test]
fn no_line_shows_none() {
    let mut app = laid(&["output", "editor at right, 50%"]);
    type_text(&mut app, "one");
    let found = screen(&draw(&mut app));
    assert!(found.contains("one") && !found.contains("chars"), "{found}");
}

#[test]
fn a_readout_covers_a_join() {
    let mut app = laid(&[
        "output",
        "editor below main",
        "output as notices right of main, 25%",
    ]);
    let empty = row(&mut app, 23);
    type_text(&mut app, "hello world");
    let found = row(&mut app, 23);

    assert!(empty.contains('┴'), "{empty}");
    assert!(found.ends_with(&format!("{FULL}─")), "{found}");
    assert!(!found.contains('┴'), "{found}");
}

#[test]
fn a_column_line_is_not_the_line_of_an_editor() {
    let mut app = laid(&[
        "output",
        "editor below main",
        "tabs above main",
        "editor as e2 above editor",
        "editor as e3 left of editor, 50%",
        "editor as e4 right of e2, 38",
        "output as o2 above main, 50%",
    ]);
    for _ in 0..4 {
        paste(&mut app, &["zzz"; 8].join("\n"));
        alt(&mut app, 'e');
    }
    let found = screen(&draw_at(&mut app, 80, 9));

    assert!(found.contains("zzz"), "{found}");
    assert!(
        !found
            .lines()
            .any(|row| row.contains("zzz") && row.contains("1 MiB")),
        "{found}"
    );
}

#[test]
fn two_editors_side_by_side() {
    let mut app = laid(&[
        "output",
        "editor below main",
        "editor as scratch right of editor",
    ]);
    type_text(&mut app, "one");
    alt(&mut app, 'e');
    type_text(&mut app, "two three");
    let found = symbols(&draw_at(&mut app, 120, 24), 23, 1..=120);

    assert!(
        found.ends_with(" 9 chars · 2 words · 1 line · <1% of 1 MiB ─"),
        "{found}"
    );
    assert!(
        found.contains(" 3 chars · 1 word · 1 line · <1% of 1 MiB ─"),
        "{found}"
    );
}

#[test]
fn a_shared_line_is_the_upper_editors() {
    let mut both = laid(&STACKED);
    type_text(&mut both, "one");
    alt(&mut both, 'e');
    type_text(&mut both, "two three");
    let shared = row(&mut both, 23);
    let all = screen(&draw(&mut both));
    let mut lower = laid(&STACKED);
    alt(&mut lower, 'e');
    type_text(&mut lower, "two three");

    assert!(
        shared.ends_with(" 3 chars · 1 word · 1 line · <1% of 1 MiB ─"),
        "{shared}"
    );
    assert!(!all.contains("9 chars"), "{all}");
    assert_eq!(row(&mut lower, 23), plain(80));
}

#[test]
fn arrange_mode_hides_the_readout() {
    let mut app = client();
    type_text(&mut app, "one");
    alt(&mut app, 'l');
    let on = screen(&draw(&mut app));
    assert!(app.arranges() && !on.contains("chars"), "{on}");

    press(&mut app, KeyCode::Escape, Modifiers::NONE);
    let off = row(&mut app, 23);
    assert!(off.contains(" 3 chars "), "{off}");
}

#[test]
fn a_new_configuration_applies() {
    let mut app = client();
    type_text(&mut app, "one");
    app.apply_config(
        Set {
            counts: Some((&["chars"], "words")),
            ..Set::default()
        }
        .reply(),
    );
    assert_eq!(row(&mut app, 23), format!("{} 3 chars ─", plain(70)));
}

/// Tells `app` that its terminal draws 24-bit colors, as `COLORTERM` does for a client.
fn truecolor(app: &mut Client) {
    let outcome = Outcome {
        truecolor: true,
        complete: true,
        measured: true,
        ..Outcome::default()
    };
    update(app, Msg::Probe(outcome));
}

/// The cells of the first place of `text` in the row `y`.
fn cells<'a>(buffer: &'a Buffer, y: u16, text: &str) -> Vec<&'a Cell> {
    let row = symbols(buffer, y, 1..=buffer.area.width);
    let byte = row.find(text).unwrap_or_else(|| panic!("{text}: {row}"));
    let from = row[..byte].chars().count();
    (from..from + text.chars().count())
        .map(|x| &buffer[(u16::try_from(x).expect("a column"), y - 1)])
        .collect()
}

/// The cells of the count of characters of `one` in a client with the fields `theme`, and the
/// first cell of its line.
fn styled(theme: &[(&str, &str)]) -> (Vec<Cell>, Cell) {
    let mut app = Set {
        theme,
        ..Set::default()
    }
    .client();
    truecolor(&mut app);
    type_text(&mut app, "one");
    let buffer = draw(&mut app);
    let readout = cells(&buffer, 23, " 3 chars ");
    (
        readout.into_iter().cloned().collect(),
        buffer[(0, 22)].clone(),
    )
}

#[test]
fn the_readout_has_the_line_style() {
    let (readout, line) = styled(&[]);
    assert_eq!(line.fg, Color::Rgb(92, 99, 112));
    assert!(readout.iter().all(|cell| cell.style() == line.style()));

    let (readout, line) = styled(&[("editor-count.fg", "\"green\"")]);
    assert_eq!(line.fg, Color::Rgb(92, 99, 112));
    assert!(readout.iter().all(|cell| cell.fg == Color::Green));

    // The line below the editor lights under the mouse.
    let mut app = laid(&[
        "output",
        "editor below main",
        "output as notices below editor",
    ]);
    truecolor(&mut app);
    type_text(&mut app, "one");
    let (_, _, _, bottom) = support::rect_of(&app, "editor");
    let event = MouseEvent {
        kind: MouseEventKind::Moved,
        column: 0,
        row: bottom,
        modifiers: Modifiers::NONE,
    };
    update(&mut app, Msg::Terminal(TermEvent::Mouse(event)));
    let buffer = draw(&mut app);
    let lit = &buffer[(0, bottom)];
    assert_eq!(lit.fg, Color::Rgb(97, 175, 239), "{}", screen(&buffer));
    let readout = cells(&buffer, bottom + 1, " 3 chars ");
    assert!(readout.iter().all(|cell| cell.style() == lit.style()));
}

/// The cells of the warning in a client with the fields `theme`.
fn warned(theme: &[(&str, &str)]) -> Vec<Cell> {
    let mut app = Set {
        theme,
        ..Set::default()
    }
    .client();
    truecolor(&mut app);
    paste(&mut app, &"a".repeat(LIMIT + 1));
    let buffer = draw(&mut app);
    let readout = cells(&buffer, 23, "over 1 MiB, not saved");
    readout.into_iter().cloned().collect()
}

#[test]
fn the_look_of_a_text_over_the_limit() {
    let mut app = client();
    paste(&mut app, &"a".repeat(LIMIT + 1));

    insta::assert_snapshot!(screen(&draw(&mut app)));
}

#[test]
fn the_warning_has_the_warning_style() {
    let built_in = warned(&[("editor-count.underline", "true")]);
    assert!(built_in.iter().all(|cell| {
        cell.fg == Color::Rgb(229, 192, 123) && !cell.modifier.contains(Modifier::UNDERLINED)
    }));

    let set = warned(&[
        ("editor-count-over.fg", "\"magenta\""),
        ("editor-count-over.bold", "true"),
    ]);
    assert!(
        set.iter()
            .all(|cell| cell.fg == Color::Magenta && cell.modifier.contains(Modifier::BOLD))
    );
}

/// The layouts of the property, each with one or more editors.
fn any_layout() -> impl Strategy<Value = Option<&'static [&'static str]>> {
    prop_oneof![
        Just(None),
        Just(Some(&["output", "editor below main"][..])),
        Just(Some(&["output", "editor at right, 50%"][..])),
        Just(Some(&STACKED[..])),
        Just(Some(
            &[
                "output",
                "editor below main",
                "editor as scratch right of editor, 20",
                "statusline below editor",
            ][..]
        )),
        Just(Some(
            &[
                "output",
                "editor above main",
                "editor as notes right of main"
            ][..]
        )),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn the_readout_changes_only_divider_cells(
        lines in any_layout(),
        width in 40..130_u16,
        height in 8..32_u16,
        text in "[a-z \n]{0,90}",
        other in "[a-z \n]{0,90}",
        show in proptest::sample::subsequence(vec!["chars", "words", "lines", "limit"], 0..=4),
    ) {
        let set = Set {
            lines,
            counts: Some((&show, "words")),
            ..Set::default()
        };
        let mut app = set.client();
        paste(&mut app, &text);
        alt(&mut app, 'e');
        paste(&mut app, &other);
        let with = draw_at(&mut app, width, height);
        app.apply_config(Set { counts: Some((&[], "words")), ..set }.reply());
        let without = draw_at(&mut app, width, height);

        let solved = mu_tui::solved(&app, width, height);
        let editors: Vec<_> = ["editor", "scratch", "notes"]
            .iter()
            .filter_map(|name| solved.pane_of(&support::block(name)))
            .map(|pane| pane.area)
            .collect();
        for y in 0..height {
            for x in 0..width {
                if with[(x, y)] == without[(x, y)] {
                    continue;
                }
                let on_line = solved.dividers.iter().any(|line| line.holds(x, y));
                let beside = editors.iter().any(|area| {
                    (area.x..area.x + area.width).contains(&x)
                        && (y == area.y + area.height || y + 1 == area.y)
                });
                prop_assert!(on_line && beside, "({x}, {y})\n{}", screen(&with));
            }
        }
    }
}
