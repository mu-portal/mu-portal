//! The grammar of key names and the check of a `[keys]` table.

use std::collections::BTreeMap;

use mu_config::{
    Binding, ENTRY_NAMES, Key, KeyContext, KeyName, KeySequence, KeyTables, KeyValue, Modifiers,
    Step, check_keys, default_keys, drop_shadowed, key_tables, no_way_out, parse_default_keys,
};
use proptest::prelude::*;

fn parse(name: &str) -> KeyName {
    KeyName::parse(name).unwrap_or_else(|error| panic!("{error}"))
}

fn with(key: Key, modifiers: Modifiers) -> KeyName {
    KeyName { modifiers, key }
}

const CTRL: Modifiers = Modifiers {
    ctrl: true,
    alt: false,
    shift: false,
    super_key: false,
};
const ALT: Modifiers = Modifiers {
    ctrl: false,
    alt: true,
    shift: false,
    super_key: false,
};

/// The reason of the check of a table of `context` with the one binding `key` = `value`.
fn reason_in(context: KeyContext, key: &str, value: &str) -> String {
    let keys = BTreeMap::from([(key.to_owned(), value.to_owned())]);
    let error = check_keys(context, &keys).expect_err(key);
    assert_eq!(error.key, key);
    error.reason
}

/// The reason of the check of `[keys]` with the one binding `key` = `value`.
fn reason(key: &str, value: &str) -> String {
    reason_in(KeyContext::Panes, key, value)
}

/// The binding of the entry `name` with the argument `arg`.
fn entry(name: &'static str, arg: Option<&str>) -> Binding {
    Binding::Entry {
        name,
        arg: arg.map(str::to_owned),
    }
}

/// What the one binding `key` = `value` of `[keys]` runs.
fn binding(key: &str, value: &str) -> Binding {
    let keys = BTreeMap::from([(key.to_owned(), value.to_owned())]);
    let mut bindings =
        check_keys(KeyContext::Panes, &keys).unwrap_or_else(|error| panic!("{error}"));
    bindings.pop().expect("one binding").1
}

#[test]
fn ctrl_plus_and_alt_1_are_read() {
    assert_eq!(
        [parse("ctrl+plus"), parse("alt+1")],
        [with(Key::Char('+'), CTRL), with(Key::Char('1'), ALT)]
    );
}

#[test]
fn f1_and_f12_are_read() {
    assert_eq!(
        [parse("f1"), parse("f12")],
        [
            with(Key::F(1), Modifiers::default()),
            with(Key::F(12), Modifiers::default())
        ]
    );
}

#[test]
fn a_bad_modifier_names_the_good_ones() {
    let error = KeyName::parse("hyper+n").expect_err("hyper").to_string();
    assert!(error.ends_with("use ctrl, alt, shift or super"), "{error}");
    let error = KeyName::parse("ctrl++").expect_err("ctrl++").to_string();
    assert!(error.ends_with("the key + is named plus"), "{error}");
}

#[test]
fn bad_key_names_are_refused_with_the_name() {
    for name in [
        "ctrl+N",
        "ctrl+ctrl+n",
        "ctrl++",
        "+",
        "ctrl+",
        "",
        "ctrl",
        "shift+1",
        "shift+space",
        "shift+plus",
        "shift+period",
        "shift+\u{5d0}",
        "f0",
        "f01",
        "f13",
        "alt+\t",
        "alt+\r",
        "alt+\u{7f}",
        "hyper+n",
    ] {
        let error = KeyName::parse(name).expect_err(name);
        assert!(
            error.to_string().starts_with(&format!("{name}: ")),
            "{error}"
        );
    }
}

#[test]
fn a_dot_key_has_the_canonical_name_period() {
    assert_eq!(
        [parse("alt+.").to_string(), parse("alt+period").to_string()],
        ["alt+period", "alt+period"]
    );
}

#[test]
fn two_names_of_one_key_in_one_layer() {
    let keys = BTreeMap::from([
        ("ctrl+shift+z".to_owned(), "editor-redo".to_owned()),
        ("shift+ctrl+z".to_owned(), "editor-undo".to_owned()),
    ]);
    let error = check_keys(KeyContext::Panes, &keys).expect_err("two names");
    assert_eq!(
        (error.key.as_str(), error.reason.as_str()),
        (
            "shift+ctrl+z",
            "ctrl+shift+z and shift+ctrl+z name the same key"
        )
    );
}

#[test]
fn an_uppercase_key() {
    assert!(reason("ctrl+N", "client-quit").contains("uppercase"));
}

#[test]
fn a_control_character() {
    assert!(reason("alt+\u{7f}", "client-quit").contains("control character"));
}

#[test]
fn shift_with_a_digit() {
    assert!(reason("shift+1", "client-quit").contains("shift with 1"));
}

#[test]
fn an_unknown_entry() {
    assert_eq!(reason("alt+n", "fly"), "no entry is named fly");
}

#[test]
fn an_unknown_key_name() {
    assert!(reason("hyper+n", "client-quit").contains("is no modifier"));
}

#[test]
fn an_entry_that_needs_an_argument() {
    assert!(reason("alt+f", "world-switch").starts_with("world-switch needs an argument"));
}

#[test]
fn a_binding_with_an_argument() {
    assert_eq!(
        [
            binding("f8", "world-switch beta/bryn"),
            binding("f8", "block-hide my notes"),
            binding("f8", "world-connect beta/bryn"),
            binding("f8", "world-connect"),
        ],
        [
            entry("world-switch", Some("beta/bryn")),
            entry("block-hide", Some("my notes")),
            entry("world-connect", Some("beta/bryn")),
            entry("world-connect", None),
        ]
    );
}

#[test]
fn spaces_around_the_argument() {
    assert_eq!(
        binding("f8", "world-switch   beta/bryn "),
        entry("world-switch", Some("beta/bryn"))
    );
}

#[test]
fn none_with_a_space_after_it() {
    assert_eq!(binding("alt+right", "none "), Binding::None);
}

#[test]
fn an_argument_for_an_entry_that_takes_none() {
    assert_eq!(
        reason("f5", "world-next 2"),
        "world-next takes no argument, so a key cannot give it one"
    );
}

#[test]
fn an_argument_for_none() {
    assert_eq!(reason("f5", "none 2"), "none takes no argument");
}

#[test]
fn only_spaces_after_an_entry_that_needs_an_argument() {
    assert_eq!(
        reason("f5", "world-switch  "),
        "world-switch needs an argument: write it after the entry and a space"
    );
}

#[test]
fn a_line_feed_in_the_argument() {
    assert_eq!(
        reason("f6", "pane-tab-send a\nb"),
        "the value of f6 holds a control character"
    );
}

#[test]
fn a_tab_between_the_entry_and_the_argument() {
    assert_eq!(
        reason("f8", "world-switch\tbeta/bryn"),
        "the value of f8 holds a control character"
    );
}

#[test]
fn an_empty_value() {
    assert_eq!(reason("f8", ""), "the value names no entry");
}

#[test]
fn a_value_that_starts_with_a_space() {
    assert_eq!(reason("f8", " world-next"), "the value names no entry");
}

#[test]
fn none_and_an_entry_are_bindings() {
    let keys = BTreeMap::from([
        ("alt+n".to_owned(), "world-next".to_owned()),
        ("ctrl+n".to_owned(), "none".to_owned()),
    ]);
    assert_eq!(
        check_keys(KeyContext::Panes, &keys).expect("good"),
        [
            (parse("alt+n").into(), entry("world-next", None)),
            (parse("ctrl+n").into(), Binding::None)
        ]
    );
}

#[test]
fn an_entry_of_the_panes_in_the_modal_table() {
    let reason = reason_in(KeyContext::Modal, "ctrl+n", "world-next");
    assert!(
        reason.starts_with("world-next does not run in a modal"),
        "{reason}"
    );
}

#[test]
fn a_modal_entry_in_the_keys_table() {
    let reason = reason("alt+x", "modal-run");
    assert!(
        reason.starts_with("modal-run runs only in a modal"),
        "{reason}"
    );
}

#[test]
fn help_and_quit_bind_in_both_contexts() {
    for context in [KeyContext::Panes, KeyContext::Modal] {
        let keys = BTreeMap::from([
            ("f1".to_owned(), "help-toggle".to_owned()),
            ("ctrl+c".to_owned(), "client-quit".to_owned()),
        ]);
        assert!(check_keys(context, &keys).is_ok(), "{context:?}");
    }
}

#[test]
fn the_marks_bind_in_the_modal_table() {
    let keys = BTreeMap::from([
        ("f3".to_owned(), "search-mark".to_owned()),
        ("f4".to_owned(), "search-range".to_owned()),
        ("f5".to_owned(), "search-quote-preview".to_owned()),
    ]);
    assert!(check_keys(KeyContext::Modal, &keys).is_ok());
}

#[test]
fn the_finds_bind_in_the_modal_table() {
    let keys = BTreeMap::from([
        ("f6".to_owned(), "search-older".to_owned()),
        ("f7".to_owned(), "search-newer".to_owned()),
        ("f8".to_owned(), "search-kind-next".to_owned()),
    ]);
    assert!(check_keys(KeyContext::Modal, &keys).is_ok());
}

#[test]
fn the_palette_on_a_key_of_a_layer() {
    for context in [KeyContext::Panes, KeyContext::Modal] {
        let keys = BTreeMap::from([("alt+p".to_owned(), "commands-toggle".to_owned())]);
        assert!(check_keys(context, &keys).is_ok(), "{context:?}");
    }
}

#[test]
fn an_unknown_key_context() {
    let keys = BTreeMap::from([(
        "editor".to_owned(),
        KeyValue::Table(BTreeMap::from([("q".to_owned(), "client-quit".to_owned())])),
    )]);
    let error = key_tables(&keys).expect_err("editor");
    assert_eq!(
        (error.key.as_str(), error.reason.contains("no key context")),
        ("editor", true)
    );
}

#[test]
fn every_context_but_the_confirm_box_runs_quit() {
    let keys = BTreeMap::from([("ctrl+c".to_owned(), "client-quit".to_owned())]);
    for context in KeyContext::ALL {
        let runs = context != KeyContext::Confirm;
        assert_eq!(check_keys(context, &keys).is_ok(), runs, "{context:?}");
    }
}

#[test]
fn the_confirm_table_takes_only_its_two_answers() {
    let taken: Vec<&str> = ENTRY_NAMES
        .iter()
        .filter(|entry| entry.contexts.has(KeyContext::Confirm))
        .map(|entry| entry.name)
        .collect();
    assert_eq!(taken, ["modal-close", "modal-run"]);
    for name in ["modal-up", "help-toggle", "client-quit", "editor-send"] {
        let expected = format!("{name} does not run in the confirm box");
        let reason = reason_in(KeyContext::Confirm, "ctrl+c", name);
        assert!(reason.starts_with(&expected), "{reason}");
    }
    let keys = BTreeMap::from([
        ("y".to_owned(), "modal-run".to_owned()),
        ("n".to_owned(), "modal-close".to_owned()),
        ("space".to_owned(), "none".to_owned()),
    ]);
    assert!(check_keys(KeyContext::Confirm, &keys).is_ok());
}

#[test]
fn a_wheel_step_in_the_confirm_table() {
    for step in ["wheel-up", "wheel-down"] {
        for value in ["modal-close", "none"] {
            assert_eq!(
                reason_in(KeyContext::Confirm, step, value),
                format!("{step} is a wheel step, and the mouse does not answer the confirm box")
            );
        }
    }
}

#[test]
fn undo_binds_in_the_panes_and_arrange_mode() {
    let undo = BTreeMap::from([("u".to_owned(), "editor-undo".to_owned())]);
    let help = BTreeMap::from([("f1".to_owned(), "help-toggle".to_owned())]);
    let taken: Vec<(KeyContext, bool)> = KeyContext::ALL
        .into_iter()
        .map(|context| (context, check_keys(context, &undo).is_ok()))
        .collect();
    assert_eq!(
        taken,
        [
            (KeyContext::Panes, true),
            (KeyContext::Modal, false),
            (KeyContext::Completion, false),
            (KeyContext::Arrange, true),
            (KeyContext::Confirm, false),
        ]
    );
    assert!(check_keys(KeyContext::Arrange, &help).is_err());
}

#[test]
fn the_arrange_table_is_apart_from_the_bindings() {
    let keys = BTreeMap::from([
        (
            "alt+n".to_owned(),
            KeyValue::Binding("world-next".to_owned()),
        ),
        (
            "arrange".to_owned(),
            KeyValue::Table(BTreeMap::from([(
                "s".to_owned(),
                "arrange-save".to_owned(),
            )])),
        ),
    ]);
    let tables = key_tables(&keys).expect("good");
    assert_eq!(
        (
            tables.panes.len(),
            tables.arrange.get("s").map(String::as_str)
        ),
        (1, Some("arrange-save"))
    );
    assert_eq!(tables.to_keys(), keys);
}

#[test]
fn the_default_keys_of_the_confirm_box() {
    let read: Vec<(String, &str)> = default_keys()
        .of(KeyContext::Confirm)
        .map(|(sequence, entry, _)| (sequence.to_string(), entry))
        .collect();
    let bound = |key: &str, entry| (key.to_owned(), entry);
    assert_eq!(
        read,
        [
            bound("enter", "modal-run"),
            bound("space", "modal-run"),
            bound("esc", "modal-close"),
        ]
    );
}

/// Why `table`, the default keys of `context` with `pairs` over them, is refused, or none.
fn why_no_way_out(context: KeyContext, pairs: &[(&str, &str)]) -> Option<String> {
    let mut table = KeyTables::defaults().of(context).clone();
    table.extend(
        pairs
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned())),
    );
    no_way_out(context, &table)
}

#[test]
fn a_confirm_table_needs_a_key_for_each_answer() {
    let confirm = KeyContext::Confirm;
    for pairs in [
        &[("esc", "none"), ("y", "modal-run")][..],
        &[("enter", "none"), ("space", "none")],
    ] {
        let why = why_no_way_out(confirm, pairs).unwrap_or_default();
        for part in ["keys.confirm", "modal-run", "modal-close"] {
            assert!(why.contains(part), "{part}: {why}");
        }
    }
    assert_eq!(why_no_way_out(confirm, &[("space", "none")]), None);
}

#[test]
fn an_arrange_table_needs_a_key_or_a_wheel_step_that_leaves() {
    let arrange = KeyContext::Arrange;
    let none = ["ctrl+s", "esc", "ctrl+c", "ctrl+d"].map(|key| (key, "none"));
    let why = why_no_way_out(arrange, &none).unwrap_or_default();
    for part in [
        "keys.arrange",
        "arrange-save",
        "arrange-cancel",
        "client-quit",
    ] {
        assert!(why.contains(part), "{part}: {why}");
    }
    assert_eq!(why_no_way_out(arrange, &none[..2]), None);
    let wheel = [&none[..], &[("wheel-down", "arrange-cancel")]].concat();
    assert_eq!(why_no_way_out(arrange, &wheel), None);
}

#[test]
fn the_other_tables_need_no_way_out() {
    for context in [KeyContext::Panes, KeyContext::Modal, KeyContext::Completion] {
        assert_eq!(no_way_out(context, &BTreeMap::new()), None);
    }
}

#[test]
fn an_entry_of_the_panes_in_the_arrange_table() {
    let reason = reason_in(KeyContext::Arrange, "ctrl+n", "world-next");
    assert!(
        reason.starts_with("world-next does not run in arrange mode"),
        "{reason}"
    );
}

#[test]
fn an_arrange_entry_in_the_other_tables() {
    let panes = reason("alt+s", "arrange-save");
    assert!(
        panes.starts_with("arrange-save runs only in arrange mode, so bind it in keys.arrange"),
        "{panes}"
    );
    for context in [KeyContext::Modal, KeyContext::Completion] {
        let reason = reason_in(context, "q", "arrange-cancel");
        assert!(
            reason.starts_with("arrange-cancel does not run"),
            "{reason}"
        );
    }
}

#[test]
fn the_modal_table_is_apart_from_the_bindings() {
    let keys = BTreeMap::from([
        (
            "alt+n".to_owned(),
            KeyValue::Binding("world-next".to_owned()),
        ),
        (
            "modal".to_owned(),
            KeyValue::Table(BTreeMap::from([("q".to_owned(), "modal-close".to_owned())])),
        ),
    ]);
    let tables = key_tables(&keys).expect("good");
    assert_eq!(
        (
            tables.panes.len(),
            tables.modal.get("q").map(String::as_str)
        ),
        (1, Some("modal-close"))
    );
    assert_eq!(tables.to_keys(), keys);
}

/// The bindings of one key context. A key has at most three letters, so none is the name of the
/// table of a context.
fn context_bindings() -> impl Strategy<Value = BTreeMap<String, String>> {
    proptest::collection::btree_map("[a-z]{1,3}", "[a-z-]{1,12}", 0..4)
}

proptest! {
    #[test]
    fn the_five_key_tables_read_back(
        panes in context_bindings(),
        modal in context_bindings(),
        completion in context_bindings(),
        arrange in context_bindings(),
        confirm in context_bindings(),
    ) {
        let tables = KeyTables {
            panes,
            modal,
            completion,
            arrange,
            confirm,
        };
        prop_assert_eq!(key_tables(&tables.to_keys()).ok(), Some(tables));
    }
}

/// A key of a key name, as the name writes it, whether Shift can go with it, and whether any
/// modifier can go with it.
fn key_part() -> impl Strategy<Value = (String, bool, bool)> {
    let special = [
        "enter",
        "tab",
        "backspace",
        "esc",
        "up",
        "down",
        "left",
        "right",
        "home",
        "end",
        "pageup",
        "pagedown",
        "insert",
        "delete",
    ];
    let keys = prop_oneof![
        proptest::sample::select(special.to_vec()).prop_map(|name| (name.to_owned(), true)),
        Just(("space".to_owned(), false)),
        Just(("plus".to_owned(), false)),
        Just(("period".to_owned(), false)),
        (1u8..=12).prop_map(|n| (format!("f{n}"), true)),
        proptest::char::range('a', 'z').prop_map(|c| (c.to_string(), true)),
        proptest::sample::select(
            "0123456789!@#$%^&*()-=[]{};:'\",.<>/?`~|\\_"
                .chars()
                .collect::<Vec<_>>()
        )
        .prop_map(|c| (c.to_string(), false)),
        proptest::char::any()
            .prop_filter("a key character", |c| {
                !c.is_control() && !c.is_uppercase() && *c != '+'
            })
            .prop_map(|c| (c.to_string(), c.is_lowercase())),
    ];
    prop_oneof![
        8 => keys.prop_map(|(name, shift_ok)| (name, shift_ok, true)),
        1 => proptest::sample::select(vec!["wheel-up", "wheel-down"])
            .prop_map(|name| (name.to_owned(), false, false)),
    ]
}

proptest! {
    #[test]
    fn key_names_read_back(
        (modifiers, turned) in proptest::sample::subsequence(vec!["ctrl", "alt", "shift", "super"], 0..=4)
            .prop_flat_map(|modifiers| (Just(modifiers.clone()), Just(modifiers).prop_shuffle())),
        (key, shift_ok, modifiers_ok) in key_part(),
    ) {
        prop_assume!(shift_ok || !modifiers.contains(&"shift"));
        prop_assume!(modifiers_ok || modifiers.is_empty());
        let name = modifiers.iter().copied().chain([key.as_str()]).collect::<Vec<_>>().join("+");
        let parsed = KeyName::parse(&name).map_err(|error| TestCaseError::fail(error.to_string()))?;
        let written = parsed.to_string();
        prop_assert!(!written.contains('.'), "{}", written);
        prop_assert_eq!(KeyName::parse(&written).ok(), Some(parsed));
        let other = turned.iter().copied().chain([key.as_str()]).collect::<Vec<_>>().join("+");
        prop_assert_eq!(KeyName::parse(&other).ok(), Some(parsed));
    }
}

#[test]
fn shift_goes_with_a_lowercase_letter_beyond_ascii() {
    assert!(KeyName::parse("shift+\u{e9}").is_ok());
}

#[test]
fn a_wheel_name_takes_no_modifier() {
    for wheel in ["wheel-up", "wheel-down"] {
        assert!(KeyName::parse(wheel).is_ok(), "{wheel}");
        for modifier in ["ctrl", "alt", "shift", "super"] {
            let name = format!("{modifier}+{wheel}");
            let error = KeyName::parse(&name).expect_err(&name);
            assert_eq!(error.name, name);
            assert!(error.reason.contains("no modifier"), "{}", error.reason);
        }
    }
}

fn sequence(text: &str) -> KeySequence {
    KeySequence::parse(text).unwrap_or_else(|error| panic!("{error}"))
}

/// A step of a key sequence that is no wheel name, as a key name writes it.
fn step_name() -> impl Strategy<Value = String> {
    (
        proptest::sample::subsequence(vec!["ctrl", "alt", "shift", "super"], 0..=4),
        key_part(),
    )
        .prop_filter(
            "a step of a sequence",
            |(modifiers, (key, shift_ok, modifiers_ok))| {
                *modifiers_ok
                    && (*shift_ok || !modifiers.contains(&"shift"))
                    && !key.contains(' ')
                    && !key.chars().any(char::is_whitespace)
            },
        )
        .prop_map(|(modifiers, (key, _, _))| {
            modifiers
                .into_iter()
                .chain([key.as_str()])
                .collect::<Vec<_>>()
                .join("+")
        })
}

proptest! {
    #[test]
    fn key_sequences_read_back(
        leader in any::<bool>(),
        steps in proptest::collection::vec(step_name(), 1..=4),
    ) {
        let mut words: Vec<String> = steps;
        if leader {
            words[0] = "leader".to_owned();
            prop_assume!(words.len() > 1);
        }
        prop_assume!(words.iter().skip(1).all(|word| !word.ends_with("esc")));
        let text = words.join(" ");
        let parsed = KeySequence::parse(&text).map_err(|error| TestCaseError::fail(error.to_string()))?;
        prop_assert_eq!(parsed.steps().len(), words.len());
        let written = parsed.to_string();
        prop_assert_eq!(KeySequence::parse(&written).ok(), Some(parsed));
    }
}

#[test]
fn bad_key_sequences() {
    for (text, step, reason) in [
        ("leader", "leader", "to the entry leader-start"),
        ("ctrl+o  w", "", "one space between its keys"),
        (" ctrl+o w", "", "one space between its keys"),
        ("ctrl+o w ", "", "one space between its keys"),
        ("ctrl+o a b c d", "", "at most 4 keys"),
        ("ctrl+o leader", "", "only be the first key"),
        ("leader esc", "esc", "only be the first key"),
        (
            "leader wheel-up",
            "wheel-up",
            "the wheel cannot be a key of a sequence",
        ),
        (
            "wheel-down x",
            "wheel-down",
            "the wheel cannot be a key of a sequence",
        ),
        ("ctrl+o hyper+x", "hyper+x", "is no modifier"),
        ("ctrl+o X", "X", "uppercase"),
    ] {
        let error = KeySequence::parse(text).expect_err(text);
        assert_eq!(error.name, text);
        assert!(error.reason.starts_with(step), "{text}: {}", error.reason);
        assert!(error.reason.contains(reason), "{text}: {}", error.reason);
    }
}

#[test]
fn four_steps_are_a_sequence() {
    assert_eq!(sequence("ctrl+o a b c").steps().len(), 4);
    let keys = BTreeMap::from([("ctrl+o a b c".to_owned(), "client-quit".to_owned())]);
    assert_eq!(
        check_keys(KeyContext::Panes, &keys).expect("good"),
        [(sequence("ctrl+o a b c"), entry("client-quit", None))]
    );
}

#[test]
fn esc_and_a_leader_start_a_sequence() {
    assert_eq!(
        sequence("esc x").steps(),
        [Step::Key(parse("esc")), Step::Key(parse("x"))]
    );
    assert_eq!(sequence("leader f n").steps()[0], Step::Leader);
}

#[test]
fn a_sequence_in_another_table() {
    for context in [
        KeyContext::Modal,
        KeyContext::Completion,
        KeyContext::Arrange,
        KeyContext::Confirm,
    ] {
        assert_eq!(
            reason_in(context, "ctrl+o x", "client-quit"),
            "ctrl+o x is a key sequence, and only the table keys takes one"
        );
    }
}

#[test]
fn a_sequence_that_binds_the_leader() {
    assert_eq!(
        reason("ctrl+o x", "leader-start"),
        "a sequence cannot run leader-start: bind leader-start to one key"
    );
}

#[test]
fn leader_binds_only_in_the_panes() {
    let keys = BTreeMap::from([("ctrl+o".to_owned(), "leader-start".to_owned())]);
    assert_eq!(
        check_keys(KeyContext::Panes, &keys).expect("good"),
        [(sequence("ctrl+o"), entry("leader-start", None))]
    );
    for context in [
        KeyContext::Modal,
        KeyContext::Completion,
        KeyContext::Arrange,
        KeyContext::Confirm,
    ] {
        assert!(
            reason_in(context, "ctrl+o", "leader-start").starts_with("leader-start does not run")
        );
    }
}

/// The key and the reason of the check of `[keys]` with `bindings`.
fn refused(bindings: &[(&str, &str)]) -> (String, String) {
    let keys: BTreeMap<String, String> = bindings
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
    let error = check_keys(KeyContext::Panes, &keys).expect_err("refused");
    (error.key, error.reason)
}

#[test]
fn a_clash_in_one_layer() {
    let clash = "a key cannot run an entry and start a sequence";
    assert_eq!(
        refused(&[("ctrl+o", "client-quit"), ("ctrl+o w", "world-next")]),
        (
            "ctrl+o w".to_owned(),
            format!("ctrl+o and ctrl+o w clash: {clash}")
        )
    );
    assert_eq!(
        refused(&[("leader f", "help-toggle"), ("leader f n", "none")]),
        (
            "leader f n".to_owned(),
            format!("leader f and leader f n clash: {clash}")
        )
    );
    assert_eq!(
        refused(&[
            ("ctrl+o a b", "client-quit"),
            ("ctrl+o a b c", "help-toggle")
        ]),
        (
            "ctrl+o a b c".to_owned(),
            format!("ctrl+o a b and ctrl+o a b c clash: {clash}")
        )
    );
}

#[test]
fn the_leader_word_clashes_only_with_itself() {
    let keys = BTreeMap::from([
        ("ctrl+g".to_owned(), "leader-start".to_owned()),
        ("leader f n".to_owned(), "world-next".to_owned()),
        ("ctrl+o w".to_owned(), "world-prev".to_owned()),
        ("ctrl+o x".to_owned(), "help-toggle".to_owned()),
    ]);
    assert!(check_keys(KeyContext::Panes, &keys).is_ok());
}

#[test]
fn two_names_of_one_sequence_in_one_layer() {
    assert_eq!(
        refused(&[
            ("ctrl+shift+o w", "client-quit"),
            ("shift+ctrl+o w", "help-toggle")
        ]),
        (
            "shift+ctrl+o w".to_owned(),
            "ctrl+shift+o w and shift+ctrl+o w name the same key".to_owned()
        )
    );
}

#[test]
fn the_later_layer_wins_a_clash() {
    let mut table = BTreeMap::from([
        ("ctrl+o".to_owned(), "world-prev".to_owned()),
        ("ctrl+o w".to_owned(), "world-next".to_owned()),
        ("ctrl+o x".to_owned(), "help-toggle".to_owned()),
        ("alt+n".to_owned(), "client-quit".to_owned()),
    ]);
    let places = BTreeMap::from([
        ("ctrl+o", 2),
        ("ctrl+o w", 1),
        ("ctrl+o x", 3),
        ("alt+n", 1),
    ]);
    let dropped = drop_shadowed(&mut table, |key| places[key]);
    // Layer 2 shadows `ctrl+o w` of layer 1, and layer 3 shadows `ctrl+o` of layer 2.
    assert_eq!(dropped, ["ctrl+o", "ctrl+o w"]);
    assert_eq!(
        table.keys().map(String::as_str).collect::<Vec<_>>(),
        ["alt+n", "ctrl+o x"]
    );
}

proptest! {
    #[test]
    fn no_clash_survives_the_merge(
        bindings in proptest::collection::vec(
            (proptest::collection::vec(proptest::sample::select(vec!["ctrl+o", "a", "b"]), 1..=3), 0usize..4),
            0..12,
        ),
    ) {
        let mut table = BTreeMap::new();
        let mut places = BTreeMap::new();
        for (steps, place) in bindings {
            let key = steps.join(" ");
            table.insert(key.clone(), "client-quit".to_owned());
            places.insert(key, place);
        }
        // Keys of one place clash only across layers, so give each key its own place.
        let mut seen = std::collections::BTreeSet::new();
        for place in places.values_mut() {
            while !seen.insert(*place) {
                *place += 1;
            }
        }
        drop_shadowed(&mut table, |key| places[key]);
        let kept: Vec<KeySequence> = table.keys().map(|key| sequence(key)).collect();
        for (place, one) in kept.iter().enumerate() {
            for other in &kept[place + 1..] {
                prop_assert!(!one.clashes_with(other), "{one} and {other}");
            }
        }
    }
}

// The file of the default keys.

/// The file as the crate `toml` reads it, with no check of a key or an entry.
fn default_keys_file() -> toml::Table {
    include_str!("../src/default-keys.toml")
        .parse()
        .expect("a TOML file")
}

#[test]
fn the_default_keys_follow_the_rules_of_a_layer() {
    let mut file = default_keys_file();
    let keys: BTreeMap<String, KeyValue> = file
        .remove("keys")
        .expect("the table keys")
        .try_into()
        .expect("the table keys of a layer");
    assert!(file.is_empty(), "{file:?}");
    let tables = key_tables(&keys).expect("only key contexts");
    for context in KeyContext::ALL {
        let bindings = check_keys(context, tables.of(context)).expect("good");
        let silent = bindings
            .iter()
            .find(|(_, binding)| *binding == Binding::None);
        assert_eq!(silent, None, "{context:?}");
    }
}

#[test]
fn the_reader_refuses_a_bad_file() {
    let cases = [
        (
            "[keys]\nesc = \"none\"",
            "keys.esc: a default key runs an entry",
        ),
        (
            "[keys]\n[keys.modal]\nesc = \"none\"",
            "keys.modal.esc: a default key runs an entry",
        ),
        (
            "[keys]\n[keys.other]\nesc = \"modal-close\"",
            "keys.other: other is no key context",
        ),
        ("echo = \"dim\"\n[keys]", "echo: the only table is [keys]"),
        ("", "no table [keys]"),
        ("[keys]\nesc = 1", "keys.esc: 1 is no name of an entry"),
        ("[keys]\nesc = \"no-entry\"", "keys.esc: no entry is named"),
    ];
    for (text, reason) in cases {
        let error = parse_default_keys(text).expect_err(text);
        assert!(error.starts_with(reason), "{text}: {error}");
    }
}

#[test]
fn the_reader_keeps_each_row_of_the_file() {
    let file = default_keys_file();
    let panes = file["keys"].as_table().expect("the table keys");
    for context in KeyContext::ALL {
        let table = match context {
            KeyContext::Panes => panes,
            KeyContext::Modal => panes["modal"].as_table().expect("a table"),
            KeyContext::Completion => panes["completion"].as_table().expect("a table"),
            KeyContext::Arrange => panes["arrange"].as_table().expect("a table"),
            KeyContext::Confirm => panes["confirm"].as_table().expect("a table"),
        };
        let rows: Vec<(KeySequence, String)> = table
            .iter()
            .filter_map(|(key, value)| Some((key, value.as_str()?)))
            .map(|(key, value)| (KeySequence::parse(key).expect("a key"), value.to_owned()))
            .collect();
        let read: Vec<(KeySequence, String)> = default_keys()
            .of(context)
            .map(|(sequence, entry, arg)| {
                let value = arg.map_or_else(|| entry.to_owned(), |arg| format!("{entry} {arg}"));
                (sequence.clone(), value)
            })
            .collect();
        assert!(!rows.is_empty(), "{context:?}");
        assert_eq!(read, rows, "{context:?}");
    }
}

// The keys of a place, and the values that the step `key-arguments` replaces.

#[test]
fn the_default_keys_of_each_place() {
    let keys: Vec<(String, &str, Option<&str>)> = default_keys()
        .of(KeyContext::Panes)
        .map(|(sequence, entry, arg)| (sequence.to_string(), entry, arg))
        .collect();
    for place in 1..=9 {
        let place = place.to_string();
        let bound: Vec<_> = keys
            .iter()
            .filter(|(key, ..)| {
                *key == format!("leader w {place}") || *key == format!("alt+{place}")
            })
            .collect();
        assert_eq!(
            bound,
            [&(
                format!("leader w {place}"),
                "world-switch",
                Some(place.as_str())
            )]
        );
    }
}

#[test]
fn key_argument_values_pass_the_check() {
    let tabs = ["next", "send"].map(|verb| (format!("tab-{verb}"), format!("pane-tab-{verb}")));
    let pairs: Vec<(String, String)> = (1..=9)
        .map(|place| {
            (
                format!("world-switch-{place}"),
                format!("world-switch {place}"),
            )
        })
        .chain(tabs)
        .collect();
    let table: Vec<(String, String)> = mu_config::KEY_ARGUMENT_VALUES
        .iter()
        .map(|(old, new)| ((*old).to_owned(), (*new).to_owned()))
        .collect();
    assert_eq!(table, pairs);
    for (old, new) in &table {
        let keys = BTreeMap::from([("f8".to_owned(), new.clone())]);
        assert!(check_keys(KeyContext::Panes, &keys).is_ok(), "{new}");
        assert!(
            !mu_config::ENTRY_NAMES.iter().any(|entry| entry.name == old),
            "{old} is still an entry"
        );
    }
}

#[test]
fn no_default_key_sends_a_text() {
    let sends: Vec<String> = KeyContext::ALL
        .into_iter()
        .flat_map(|context| default_keys().of(context))
        .filter(|(_, entry, _)| *entry == "pane-tab-send")
        .map(|(sequence, ..)| sequence.to_string())
        .collect();
    assert_eq!(sends, [""; 0]);
}
