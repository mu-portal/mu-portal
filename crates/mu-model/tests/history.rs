//! The input history of one world.

use mu_model::history::{HISTORY_LIMIT, History};
use proptest::prelude::*;

/// A history with the pushes `0` to `count - 1`.
fn pushed(count: usize) -> History {
    let mut history = History::default();
    for each in 0..count {
        assert!(history.push(&each.to_string()));
    }
    history
}

#[test]
fn history_drops_the_oldest_past_1000() {
    let full = pushed(HISTORY_LIMIT);
    assert_eq!((full.len(), full.get(0)), (1000, Some("0")));
    let past = pushed(HISTORY_LIMIT + 1);
    assert_eq!((past.len(), past.get(0)), (1000, Some("1")));
}

#[test]
fn a_push_during_a_walk_ends_it() {
    let mut history = pushed(2);
    assert_eq!(history.older(|| "draft".to_owned()), Some("1"));
    assert_eq!(history.walk_place(), Some(1));
    history.push("2");
    assert_eq!(history.walk_place(), None);
    assert_eq!(history.newer(), None);
}

#[test]
fn a_walk_at_the_limit_keeps_its_entry() {
    let mut history = pushed(HISTORY_LIMIT);
    assert_eq!(history.older(String::new), Some("999"));
    assert_eq!(history.older(String::new), Some("998"));
    // A push at the limit drops the oldest entry, so it ends the walk instead of moving it.
    history.push("new");
    assert_eq!(history.older(|| "draft".to_owned()), Some("new"));
    assert_eq!(history.newer().as_deref(), Some("draft"));
}

#[test]
fn walk_to_opens_a_walk_with_the_draft() {
    let mut history = pushed(3);
    assert_eq!(history.walk_to(1, || "draft".to_owned()), Some("1"));
    assert_eq!(history.walk_place(), Some(1));
    assert_eq!(history.newer().as_deref(), Some("2"));
    assert_eq!(history.newer().as_deref(), Some("draft"));
}

#[test]
fn walk_to_keeps_the_draft_of_an_open_walk() {
    let mut history = pushed(3);
    assert_eq!(history.older(|| "first".to_owned()), Some("2"));
    assert_eq!(history.walk_to(0, || "second".to_owned()), Some("0"));
    assert_eq!(history.walk_place(), Some(0));
    assert_eq!(history.end_walk().as_deref(), Some("first"));
}

#[test]
fn walk_to_a_place_with_no_entry() {
    let mut history = pushed(3);
    assert_eq!(history.walk_to(3, || "draft".to_owned()), None);
    assert_eq!(history.walk_place(), None);
    assert_eq!(history.older(|| "draft".to_owned()), Some("2"));
    assert_eq!(history.walk_to(3, String::new), None);
    assert_eq!(history.walk_place(), Some(2));
}

/// The texts `a0` to `a<count - 1>`, the oldest first.
fn texts(count: usize) -> Vec<String> {
    (0..count).map(|each| format!("a{each}")).collect()
}

#[test]
fn prepend_moves_an_open_walk() {
    let mut history = pushed(2);
    assert_eq!(history.older(|| "draft".to_owned()), Some("1"));
    assert_eq!(history.prepend(texts(2)), 2);
    assert_eq!(history.walk_place(), Some(3));
    assert_eq!(history.older(String::new), Some("0"));
    assert_eq!(history.older(String::new), Some("a1"));
    assert_eq!(history.newer().as_deref(), Some("0"));
}

#[test]
fn prepend_drops_the_oldest_past_1000() {
    let mut history = pushed(HISTORY_LIMIT - 1);
    assert_eq!(history.prepend(texts(3)), 1);
    assert_eq!(
        (history.len(), history.get(0), history.get(1)),
        (1000, Some("a2"), Some("0"))
    );
}

#[test]
fn arrive_keeps_an_open_walk() {
    let mut history = pushed(1);
    assert_eq!(history.older(|| "draft".to_owned()), Some("0"));
    assert!(history.arrive("+who"));
    assert_eq!(history.walk_place(), Some(0));
    assert_eq!(history.newer().as_deref(), Some("+who"));
    assert_eq!(history.newer().as_deref(), Some("draft"));
}

#[test]
fn arrive_at_the_limit_moves_the_walk() {
    let mut history = pushed(HISTORY_LIMIT);
    assert_eq!(history.walk_to(5, || "draft".to_owned()), Some("5"));
    assert!(history.arrive("new"));
    assert_eq!(history.walk_place(), Some(4));
    assert_eq!(history.get(4), Some("5"));
    history.walk_to(0, String::new);
    assert!(history.arrive("newer"));
    assert_eq!((history.walk_place(), history.get(0)), (Some(0), Some("2")));
    assert_eq!(history.end_walk().as_deref(), Some("draft"));
}

#[test]
fn arrive_drops_a_repeat() {
    let mut history = pushed(1);
    assert!(!history.arrive("0"));
    assert!(!history.arrive(""));
    assert_eq!(history.len(), 1);
}

#[test]
fn clear_ends_the_walk() {
    let mut history = pushed(2);
    history.older(|| "draft".to_owned());
    history.clear();
    assert_eq!((history.len(), history.walk_place()), (0, None));
}

/// One step of the property test of the walk.
#[derive(Clone, Debug)]
enum Step {
    Push(String),
    Prepend(usize),
    Arrive(String),
    Older,
    Newer,
    WalkTo(usize),
}

fn step() -> impl Strategy<Value = Step> {
    let text = prop::sample::select(vec!["a", "b", "c", ""]).prop_map(str::to_owned);
    prop_oneof![
        text.clone().prop_map(Step::Push),
        (0..1100_usize).prop_map(Step::Prepend),
        text.prop_map(Step::Arrive),
        Just(Step::Older),
        Just(Step::Newer),
        (0..1100_usize).prop_map(Step::WalkTo),
    ]
}

proptest! {
    #[test]
    fn a_walk_keeps_its_entry(steps in prop::collection::vec(step(), 1..40)) {
        let mut history = History::default();
        let mut stamp = 0;
        for step in steps {
            let before = history.walk_place().and_then(|place| history.get(place)).map(str::to_owned);
            let full = history.len() == HISTORY_LIMIT;
            let kept = match &step {
                Step::Push(text) => {
                    history.push(text);
                    false
                }
                Step::Prepend(count) => {
                    // Each prepended text is unique, so the walk can be followed by its text.
                    let texts = (0..*count).map(|each| format!("p{stamp}-{each}")).collect();
                    stamp += 1;
                    history.prepend(texts);
                    true
                }
                Step::Arrive(text) => {
                    let place = history.walk_place();
                    let added = history.arrive(text);
                    // At the limit, an added text drops the oldest entry, so a walk on it moves.
                    !(full && added && place == Some(0))
                }
                Step::Older => {
                    history.older(String::new);
                    false
                }
                Step::Newer => {
                    history.newer();
                    false
                }
                Step::WalkTo(place) => {
                    history.walk_to(*place, String::new);
                    false
                }
            };
            prop_assert!(history.len() <= HISTORY_LIMIT);
            if let Some(place) = history.walk_place() {
                prop_assert!(place < history.len());
            }
            if kept && before.is_some() {
                let now = history.walk_place().and_then(|place| history.get(place)).map(str::to_owned);
                prop_assert_eq!(now, before, "{:?} moved the walk off its entry", step);
            }
        }
    }
}
