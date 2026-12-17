//! The line store: its capacity, its trim and its style table.

use mu_config::theme::Color;
use proptest::prelude::*;

use super::*;

const KIND: LineKind = LineKind::Game;

fn push(store: &mut LineStore, text: &str) -> u64 {
    store.push(None, KIND, &text.into())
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

#[test]
fn style_past_the_table_limit_is_the_default() {
    let style = |n: u32| {
        let [_, _, high, low] = n.to_be_bytes();
        colored(Color::Rgb(1, high, low))
    };
    let mut store = LineStore::new(70_000);
    // The default style takes the first entry, so 65535 new styles fill the table.
    for n in 0..=65_535 {
        let text = StyledText {
            text: "x".to_owned(),
            runs: vec![StyleRun {
                start: 0,
                end: 1,
                style: style(n),
            }],
        };
        store.push(None, KIND, &text);
    }
    let style_of = |n: u64| store.line(n).unwrap().runs[0].style;
    assert_eq!(
        (style_of(65_534), style_of(65_535)),
        (style(65_534), TextStyle::default())
    );
}

/// The runs of the line that a pane makes of `text` with `runs`.
fn runs_of(text: &str, runs: Vec<StyleRun>) -> Vec<StyleRun> {
    let text = StyledText {
        text: text.to_owned(),
        runs,
    };
    Panes::new()
        .push(CLIENT_MAIN, &Owner::Client, KIND, &text)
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
