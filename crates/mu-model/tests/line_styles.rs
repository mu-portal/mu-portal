//! The styles of the line rules on the lines of a pane.

mod support;

use std::sync::Arc;
use std::time::Duration;

use mu_config::theme::Color;
use mu_model::{
    Change, Changed, Input, Level, Line, Listener, PaneId, SearchKinds, StatePart, StyleRun,
    TextStyle,
};
use mu_proto::{EventKind, LineStyles, Source, StyleRule, World};
use support::{ARIA, BRYN, Rig, event_of, game_line, id, listed};
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use tokio::time::Instant;

/// A style rule: its name, its pattern, and the fields of its style with their TOML texts.
type Rule<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)]);

const BOLD: &[(&str, &str)] = &[("bold", "true")];
const ME: Rule<'_> = ("me", "Aria", BOLD);
/// A rule whose match passes the backtrack limit on a line of 40 `a` characters.
const SLOW: Rule<'_> = ("slow", r"^(a|aa)+\1b", BOLD);

/// The world `name` of a list with `rules`, whose patterns see `match_kib` KiB of a line.
fn with_rules(name: &str, match_kib: u32, rules: &[Rule<'_>]) -> World {
    let rules = rules.iter().map(|(name, pattern, style)| StyleRule {
        name: (*name).to_owned(),
        pattern: (*pattern).to_owned(),
        style: style
            .iter()
            .map(|(field, value)| ((*field).to_owned(), (*value).to_owned()))
            .collect(),
        ..Default::default()
    });
    World {
        line_styles: LineStyles {
            match_kib,
            rules: rules.collect(),
            ..Default::default()
        }
        .into(),
        ..listed(name)
    }
}

/// The server lists `alpha/aria` with `rules`, and `beta/bryn` with none.
fn list(rig: &Rig, rules: &[Rule<'_>]) {
    list_with(rig, 8, rules);
}

fn list_with(rig: &Rig, match_kib: u32, rules: &[Rule<'_>]) {
    let worlds = vec![with_rules(ARIA, match_kib, rules), listed(BRYN)];
    rig.port.feed(Input::Listed(Ok(worlds)));
}

/// A core whose world `alpha/aria` has `rules`, with no change that waits.
fn rig(rules: &[Rule<'_>]) -> Rig {
    let rig = Rig::new();
    list(&rig, rules);
    rig.take();
    rig
}

fn page(rig: &Rig, pane: PaneId) -> Vec<Line> {
    rig.core.lines(pane, None, 1000).lines
}

/// The runs of the line `text` of the pane of `main` of `alpha/aria`.
fn runs(rig: &Rig, text: &str) -> Vec<StyleRun> {
    let lines = page(rig, rig.main(ARIA)).into_iter();
    let found = lines.rev().find(|line| line.text == text);
    found.expect("a line with the text").runs
}

/// The number of the styles of the pane of `main` of `alpha/aria`.
fn number(rig: &Rig) -> u64 {
    styles_of(rig, rig.main(ARIA))
}

/// The number of the styles of `pane`.
fn styles_of(rig: &Rig, pane: PaneId) -> u64 {
    let panes = rig.snapshot().panes;
    panes.iter().find(|info| info.id == pane).unwrap().styles
}

fn names_pane(changes: &[Changed], pane: PaneId) -> bool {
    changes.iter().any(|change| match change {
        Changed::Parts(parts) => parts.contains(&StatePart::Pane(pane)),
        Changed::Lines(_) => false,
    })
}

fn bold(start: u32, end: u32) -> StyleRun {
    let style = TextStyle {
        bold: true,
        ..TextStyle::default()
    };
    StyleRun { start, end, style }
}

fn color(start: u32, end: u32, fg: u8) -> StyleRun {
    let style = TextStyle {
        fg: Color::Named(fg),
        ..TextStyle::default()
    };
    StyleRun { start, end, style }
}

fn warnings(rig: &Rig) -> Vec<String> {
    rig.notices(ARIA, Level::Warning)
}

#[test]
fn a_rule_colors_a_new_line_and_a_page() {
    let rig = rig(&[("me", "Aria", &[("fg", "\"yellow\"")])]);
    rig.line(ARIA, "Hi Aria");
    let changed = rig.changed().into_iter().find_map(|change| match change {
        Changed::Lines(new) => Some(new.lines[0].runs.clone()),
        Changed::Parts(_) => None,
    });
    let want = vec![color(3, 7, 3)];
    assert_eq!((changed, runs(&rig, "Hi Aria")), (Some(want.clone()), want));
}

#[test]
fn a_pane_of_two_worlds_uses_the_rules_of_each() {
    let rig = Rig::with_layout(
        &["output as all", "editor below all"],
        &[("all", &["*"], &["*"])],
    );
    list(&rig, &[ME]);
    rig.line(ARIA, "Aria");
    rig.line(BRYN, "Aria");
    let lines = page(&rig, rig.pane("all"));
    let got: Vec<_> = lines
        .iter()
        .map(|line| (line.owner.as_deref(), line.runs.clone()))
        .collect();
    assert_eq!(
        got,
        [(Some(ARIA), vec![bold(0, 4)]), (Some(BRYN), Vec::new())]
    );
}

#[test]
fn only_a_line_of_the_game_gets_a_style() {
    let rig = Rig::with_layout(
        &["output", "editor below main"],
        &[("main", &["main", "sent", "notices"], &[])],
    );
    list(&rig, &[ME]);
    let line = EventKind::EVENT_KIND_LINE;
    rig.next_event(event_of(ARIA, line, Source::SOURCE_SCRIPT, "Aria"));
    let input = EventKind::EVENT_KIND_INPUT;
    rig.next_event(event_of(ARIA, input, Source::SOURCE_PLAYER, "Aria"));
    rig.prompt(ARIA, "Aria");
    let page = rig.core.lines(rig.main(ARIA), None, 10);
    let mut got: Vec<_> = page
        .lines
        .into_iter()
        .map(|line| (line.text, line.runs))
        .collect();
    let prompt = page.unfinished.unwrap();
    got.push((prompt.text, prompt.runs));
    let plain = |text: &str| (text.to_owned(), Vec::new());
    assert_eq!(got, [plain("Aria"), plain("> Aria"), plain("Aria")]);
}

#[test]
fn a_search_shows_no_style_of_a_rule() {
    let rig = rig(&[ME]);
    rig.reset(0);
    let all = SearchKinds::All;
    rig.core.search(Some(id(ARIA)), "Aria".to_owned(), all);
    rig.found(vec![game_line(ARIA, 1, "Aria")], 0, 1);
    let mut lines = rig.core.search_page(None, 10);
    rig.core.around_newest(id(ARIA), all);
    rig.found(vec![game_line(ARIA, 1, "Aria")], 0, 1);
    lines.extend(rig.core.around_page(None, 10));
    let got: Vec<_> = lines.into_iter().map(|line| line.runs).collect();
    assert_eq!(got, [Vec::new(), Vec::new()]);
}

#[test]
fn a_new_rule_styles_an_old_line() {
    let rig = rig(&[]);
    rig.line(ARIA, "Aria");
    let before = number(&rig);
    rig.take();
    list(&rig, &[ME]);
    assert!(names_pane(&rig.changed(), rig.main(ARIA)));
    assert_eq!(
        (number(&rig), runs(&rig, "Aria")),
        (before + 1, vec![bold(0, 4)])
    );
}

#[test]
fn another_cut_styles_an_old_line() {
    let rig = rig(&[ME]);
    let text = "a".repeat(9000) + "Aria";
    rig.line(ARIA, &text);
    let before = (number(&rig), runs(&rig, &text));
    list_with(&rig, 32, &[ME]);
    assert_eq!(before.1, []);
    assert_eq!(
        (number(&rig), runs(&rig, &text)),
        (before.0 + 1, vec![bold(9000, 9004)])
    );
}

#[test]
fn a_new_rule_marks_a_pane_of_many_worlds() {
    let rig = Rig::with_layout(
        &["output as all", "editor below all"],
        &[("all", &["*"], &["*"])],
    );
    list(&rig, &[]);
    rig.line(ARIA, "Aria");
    let all = rig.pane("all");
    let before = styles_of(&rig, all);
    rig.take();
    list(&rig, &[ME]);
    assert!(names_pane(&rig.changed(), all));
    assert_eq!(styles_of(&rig, all), before + 1);
}

#[test]
fn a_rule_that_only_stops_ends_the_check() {
    let rig = Rig::new();
    let quiet = with_rules(ARIA, 8, &[("quiet", "^OOC", &[]), ME]);
    let mut styles = quiet.line_styles.into_option().unwrap();
    styles.rules[0].stop = true;
    let quiet = World {
        line_styles: styles.into(),
        ..listed(ARIA)
    };
    rig.port.feed(Input::Listed(Ok(vec![quiet])));
    rig.line(ARIA, "OOC Aria");
    rig.line(ARIA, "Hi Aria");
    assert_eq!(
        (runs(&rig, "OOC Aria"), runs(&rig, "Hi Aria")),
        (Vec::new(), vec![bold(3, 7)])
    );
}

#[test]
fn a_cut_out_of_its_range_counts_as_the_nearest() {
    let rig = Rig::new();
    let text = "a".repeat(33 * 1024) + "Aria";
    list_with(&rig, 0, &[ME]);
    rig.line(ARIA, "Aria");
    let low = runs(&rig, "Aria");
    list_with(&rig, 64, &[ME]);
    rig.line(ARIA, &text);
    assert_eq!((low, runs(&rig, &text)), (vec![bold(0, 4)], Vec::new()));
}

#[test]
fn a_second_rule_with_one_name_is_off() {
    let rig = rig(&[ME, ("me", "Bob", BOLD)]);
    rig.line(ARIA, "Aria Bob");
    assert_eq!(runs(&rig, "Aria Bob"), [bold(0, 4)]);
    let warnings = warnings(&rig);
    assert!(
        matches!(warnings.as_slice(), [one] if one.contains(ARIA) && one.contains("same name")),
        "{warnings:?}"
    );
}

#[test]
fn a_rule_that_goes_leaves_the_game_style() {
    let rig = rig(&[ME]);
    rig.line(ARIA, "\u{1b}[31mAria");
    list(&rig, &[]);
    assert_eq!(runs(&rig, "Aria"), [color(0, 4, 1)]);
}

#[test]
fn a_rule_that_goes_off_names_the_pane() {
    let rig = rig(&[("slow", r"ab|^(a|aa)+\1c", BOLD)]);
    rig.line(ARIA, "ab");
    let before = runs(&rig, "ab");
    rig.take();
    rig.line(ARIA, &"a".repeat(40));
    assert!(names_pane(&rig.changed(), rig.main(ARIA)));
    assert_eq!((before, runs(&rig, "ab")), (vec![bold(0, 2)], Vec::new()));
}

#[test]
fn the_same_rules_change_nothing() {
    let rig = rig(&[ME]);
    rig.line(ARIA, "Aria");
    rig.take();
    list(&rig, &[ME]);
    assert!(!names_pane(&rig.changed(), rig.main(ARIA)));
}

#[test]
fn a_failed_pattern_warns_one_time() {
    let rig = rig(&[SLOW, ("all", "a", &[("fg", "\"red\"")])]);
    let line = "a".repeat(40);
    rig.line(ARIA, &line);
    rig.line(ARIA, &line);
    let lines: Vec<_> = page(&rig, rig.main(ARIA))
        .into_iter()
        .filter(|each| each.text == line)
        .map(|each| each.runs)
        .collect();
    assert_eq!(lines, vec![vec![color(0, 40, 1)]; 2]);
    let warnings = warnings(&rig);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    for part in [ARIA, "slow", "backtrack limit"] {
        assert!(warnings[0].contains(part), "{part}: {warnings:?}");
    }
}

#[test]
fn a_page_with_a_failed_pattern_warns() {
    let rig = rig(&[]);
    rig.line(ARIA, &"a".repeat(40));
    list(&rig, &[SLOW]);
    rig.take();
    let pane = rig.main(ARIA);
    page(&rig, pane);
    let changed = rig.changed();
    page(&rig, pane);
    assert!(names_pane(&changed, pane), "{changed:?}");
    assert_eq!(warnings(&rig).len(), 1);
}

/// A listener that gives each change to the test.
struct Heard(UnboundedSender<Changed>);

impl Listener for Heard {
    fn changed(&self, change: Change) {
        // The test can end before the driver.
        let _ = self.0.send(change.what);
    }
}

/// The clock is the virtual time of tokio, which moves only when each task waits. So a change that
/// comes from a timer of the driver, and not from the page, moves the clock.
#[tokio::test(start_paused = true)]
async fn a_page_with_a_failed_pattern_wakes_the_driver() {
    let rig = rig(&[]);
    rig.line(ARIA, &"a".repeat(40));
    list(&rig, &[SLOW]);
    rig.take();
    let (core, pane) = (rig.core.clone(), rig.main(ARIA));
    let (sender, mut changes) = unbounded_channel();
    let _served = rig.serve_to(Arc::new(Heard(sender)));
    core.say(Level::Info, "ready".to_owned(), false);
    // The driver and the test share one thread. So when the test gets this change, the driver gave
    // out each change that it had, and waits for a wake.
    changes.recv().await.expect("the change of the notice");
    while changes.try_recv().is_ok() {}
    let start = Instant::now();
    let _ = core.lines(pane, None, 10);
    while !names_pane(&[changes.recv().await.expect("a change")], pane) {}
    assert_eq!(start.elapsed(), Duration::ZERO);
}

#[test]
fn a_connect_keeps_a_failed_rule_off() {
    let rig = rig(&[SLOW]);
    rig.line(ARIA, &"a".repeat(40));
    rig.event(ARIA, EventKind::EVENT_KIND_DISCONNECTED, "", &[]);
    rig.event(ARIA, EventKind::EVENT_KIND_CONNECTED, "", &[]);
    list(&rig, &[SLOW]);
    rig.line(ARIA, "aab");
    assert_eq!((runs(&rig, "aab"), warnings(&rig).len()), (Vec::new(), 1));
}

#[test]
fn another_rule_turns_a_failed_rule_on() {
    let rig = rig(&[SLOW]);
    rig.line(ARIA, &"a".repeat(40));
    rig.reset(0);
    list(&rig, &[SLOW, ME]);
    rig.line(ARIA, "aab");
    assert_eq!(runs(&rig, "aab"), [bold(0, 3)]);
}

#[test]
fn a_rule_that_the_client_cannot_read() {
    let rig = rig(&[
        ("one", "(", BOLD),
        ("two", "Aria", &[("blink", "true")]),
        ME,
    ]);
    rig.line(ARIA, "Aria");
    assert_eq!(runs(&rig, "Aria"), [bold(0, 4)]);
    let warnings = warnings(&rig);
    let [one, two] = warnings.as_slice() else {
        panic!("{warnings:?}");
    };
    assert!(one.contains(ARIA) && one.contains("one"), "{one}");
    assert!(two.contains("two") && two.contains("blink"), "{two}");
}
