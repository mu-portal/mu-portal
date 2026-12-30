//! The line store: its capacity, its trim and the style tables of its chunks.

use mu_config::theme::Color;
use proptest::prelude::*;

use super::*;
use crate::edge::{CLIENT_OWNER, NewDay};

const KIND: LineKind = LineKind::Game;

fn push(store: &mut LineStore, text: &str) -> u64 {
    store.push(None, KIND, &text.into(), None, None)
}

fn texts(store: &LineStore) -> Vec<String> {
    (store.first..store.end)
        .filter_map(|number| store.line(number))
        .map(|line| line.text)
        .collect()
}

#[test]
fn oldest_line_goes() {
    let mut store = LineStore::new(1000);
    for n in 1..=1001 {
        push(&mut store, &n.to_string());
    }
    let want: Vec<String> = (2..=1001).map(|n: u32| n.to_string()).collect();
    assert_eq!(texts(&store), want);
}

#[test]
fn a_cleared_store_goes_on_with_its_numbers() {
    let mut store = LineStore::new(1000);
    push(&mut store, "a");
    push(&mut store, "b");
    store.clear();
    store.clear();
    let number = push(&mut store, "c");
    assert_eq!((number, texts(&store)), (2, vec!["c".to_owned()]));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn store_keeps_its_capacity_and_the_newest_line(
        capacity in 1..=10_000usize,
        pushes in 1..=20_000usize,
    ) {
        let mut store = LineStore::new(capacity);
        for n in 0..pushes {
            push(&mut store, &n.to_string());
        }
        let want: Vec<String> = (pushes.saturating_sub(capacity)..pushes)
            .map(|n| n.to_string())
            .collect();
        prop_assert_eq!(texts(&store), want);
    }
}

#[test]
fn lines_after_a_freed_chunk() {
    let ends: Vec<(String, String, usize)> = [4097, 8192, 8193]
        .into_iter()
        .map(|pushes| {
            let mut store = LineStore::new(4096);
            for n in 1..=pushes {
                push(&mut store, &n.to_string());
            }
            let kept = texts(&store);
            (kept[0].clone(), kept[kept.len() - 1].clone(), kept.len())
        })
        .collect();
    let want = |first: &str, last: &str| (first.to_owned(), last.to_owned(), 4096);
    assert_eq!(
        ends,
        [
            want("2", "4097"),
            want("4097", "8192"),
            want("4098", "8193")
        ]
    );
}

fn colored(fg: Color) -> TextStyle {
    TextStyle {
        fg,
        ..TextStyle::default()
    }
}

fn run(start: u32, end: u32, fg: Color) -> StyleRun {
    StyleRun {
        start,
        end,
        style: colored(fg),
    }
}

/// The style `n` of 16,777,216 different ones.
fn style(n: usize) -> TextStyle {
    let [.., red, green, blue] = n.to_be_bytes();
    colored(Color::Rgb(red, green, blue))
}

/// A line with a character for each number of `styles`, which has the style of that number.
fn line_of(styles: std::ops::Range<usize>) -> StyledText {
    let runs = (0..).zip(styles.clone()).map(|(start, n)| StyleRun {
        start,
        end: start + 1,
        style: style(n),
    });
    StyledText {
        text: "x".repeat(styles.len()),
        runs: runs.collect(),
        ..StyledText::default()
    }
}

/// The styles of the line `number`.
fn styles_of(store: &LineStore, number: u64) -> Vec<TextStyle> {
    let line = store.line(number).expect("a line that the store keeps");
    line.runs.iter().map(|run| run.style).collect()
}

/// The count of the styles that the store keeps.
fn kept_styles(store: &LineStore) -> usize {
    store.chunks.iter().map(|chunk| chunk.styles.len()).sum()
}

#[test]
fn more_than_65536_styles() {
    let mut store = LineStore::new(CAPACITY);
    for n in 0..=65_536 {
        store.push(None, KIND, &line_of(n..n + 1), None, None);
    }
    let ends = [0, 65_534, 65_535, 65_536].map(|number| styles_of(&store, number));
    let want = [0, 65_534, 65_535, 65_536].map(|n| vec![style(n)]);
    assert_eq!(ends, want);
}

#[test]
fn more_than_65536_styles_in_one_chunk() {
    let mut store = LineStore::new(CAPACITY);
    for n in 0..CHUNK_LINES {
        store.push(None, KIND, &line_of(n * 17..(n + 1) * 17), None, None);
    }
    assert!(store.chunks.len() == 1 && kept_styles(&store) > 65_536);
    let last = CHUNK_LINES - 1;
    let want: Vec<_> = (last * 17..CHUNK_LINES * 17).map(style).collect();
    assert_eq!(styles_of(&store, last as u64), want);
}

#[test]
fn the_first_line_of_a_chunk_has_its_styles() {
    let mut store = LineStore::new(CAPACITY);
    let red = StyledText {
        text: "x".to_owned(),
        runs: vec![run(0, 1, Color::Named(1))],
        ..StyledText::default()
    };
    // Each read comes before the next line, which could add the style that the line needs.
    let mut colors = Vec::new();
    for _ in 0..=CHUNK_LINES {
        let number = store.push(None, KIND, &red, None, None);
        colors.extend(styles_of(&store, number));
    }
    store.clear();
    let number = store.push(None, KIND, &red, None, None);
    colors.extend(styles_of(&store, number));
    assert_eq!(colors, vec![colored(Color::Named(1)); CHUNK_LINES + 2]);
}

#[test]
fn the_styles_of_a_line_stay_after_a_freed_chunk() {
    let mut store = LineStore::new(CHUNK_LINES);
    for n in 0..=2 * CHUNK_LINES {
        store.push(None, KIND, &line_of(n..n + 1), None, None);
    }
    let bounds = [CHUNK_LINES + 1, 2 * CHUNK_LINES];
    assert_eq!(
        bounds.map(|n| styles_of(&store, n as u64)),
        bounds.map(|n| vec![style(n)])
    );
    // The two chunks that are left have a style for each of their lines, and the default style.
    assert_eq!(kept_styles(&store), CHUNK_LINES + 1 + 2);
}

/// The runs of the line that a pane makes of `text` with `runs`.
fn runs_of(text: &str, runs: Vec<StyleRun>) -> Vec<StyleRun> {
    let text = StyledText {
        text: text.to_owned(),
        runs,
        ..StyledText::default()
    };
    let line = NewLine::new(KIND, &text);
    Panes::new()
        .push(CLIENT_MAIN, &Owner::Client, CLIENT_OWNER, &line)
        .unwrap()
        .runs
}

#[test]
fn spans_out_of_order_are_stored_in_order() {
    let (red, blue) = (Color::Named(1), Color::Named(4));
    assert_eq!(
        runs_of("ab", vec![run(1, 2, red), run(0, 1, blue)]),
        [run(0, 1, blue), run(1, 2, red)]
    );
}

#[test]
fn spans_out_of_order_are_stored_in_order_after_a_control_character() {
    let (red, blue) = (Color::Named(1), Color::Named(4));
    assert_eq!(
        runs_of("a\u{1}b", vec![run(2, 3, red), run(0, 2, blue)]),
        [run(0, 4, blue), run(4, 5, red)]
    );
}

#[test]
fn a_boundary_goes_with_its_line() {
    let divider = |time_ms| {
        Some(Divider {
            day: Some(NewDay {
                time_ms,
                other_year: false,
            }),
            reconnect: None,
        })
    };
    let mut store = LineStore::new(2);
    store.push(None, KIND, &"0".into(), None, None);
    store.push(None, KIND, &"1".into(), divider(1), None);
    store.push(None, KIND, &"2".into(), divider(2), None);
    push(&mut store, "3");
    let oldest = store.line(store.first).expect("the oldest line");
    assert_eq!((oldest.number, oldest.divider), (2, divider(2)));
    assert_eq!(store.dividers.len(), 1);
    push(&mut store, "4");
    assert!(store.dividers.is_empty());
}
