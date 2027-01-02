//! The keymap binds keys and wheel steps to the entries of the registry.

use std::collections::BTreeMap;

use mu_config::{
    Binding, KeyContext, KeySequence, KeyTables, Step, check_keys, default_keys, drop_shadowed,
};
use mu_model::{ArgKind, Command};
use mu_tui::arrange::Slot;
use mu_tui::{Action, Bound, ENTRIES, EntryId, Group, Hint, Keymap, Next, Wheel, dictionary};

mod support;

fn named(name: &str) -> EntryId {
    EntryId::named(name).expect("the entry exists")
}

/// The entry that each of the wheel steps Up and Down runs in `keymap`.
fn wheel_entries(keymap: &Keymap) -> [Option<EntryId>; 2] {
    [Wheel::Up, Wheel::Down].map(|step| keymap.wheel(step).map(|bound| bound.entry))
}

#[test]
fn entry_names_follow_the_dictionary() {
    let registry: Vec<(Group, &str)> = ENTRIES
        .iter()
        .map(|entry| (entry.group, entry.name))
        .collect();
    let faults = dictionary::check(&registry);
    let other_group = dictionary::check(&[(Group::Editor, "world-next")]);
    let verb_first = dictionary::check(&[(Group::Worlds, "refresh-player-names")]);
    let accepted: Vec<&str> = [
        (Group::Arrange, "arrange"),
        (Group::Search, "search"),
        (Group::Worlds, "world-1"),
        (Group::Worlds, "worlds-next"),
    ]
    .into_iter()
    .filter(|entry| dictionary::check(&[*entry]).is_empty())
    .map(|(_, name)| name)
    .collect();
    let long_noun = dictionary::check(&[(Group::Search, "search-quote-open")]);
    assert!(
        faults.is_empty()
            && matches!(other_group.as_slice(), [line] if line.contains("world-next") && line.contains("Worlds"))
            && matches!(verb_first.as_slice(), [line] if line.contains("refresh-player-names"))
            && accepted.is_empty()
            && long_noun.is_empty(),
        "{faults:?} {other_group:?} {verb_first:?} {accepted:?} {long_noun:?}"
    );
}

#[test]
fn old_names_name_no_entry() {
    let named: Vec<&str> = mu_config::RENAMED_ENTRIES
        .iter()
        .map(|(old, _)| *old)
        .filter(|old| EntryId::named(old).is_some())
        .collect();
    assert_eq!(named, Vec::<&str>::new());
}

#[test]
fn default_wheel_scrolls_three_rows() {
    let keymap = Keymap::default();
    assert_eq!(
        wheel_entries(&keymap),
        [Some(named("scroll-up")), Some(named("scroll-down"))]
    );
}

#[test]
fn wheel_binding_replaces_the_default() {
    let mut keymap = Keymap::default();
    keymap.bind_wheel(Wheel::Up, named("scroll-page-up"));
    assert_eq!(
        keymap.wheel(Wheel::Up),
        Some(named("scroll-page-up").into())
    );
}

/// The bindings of `pairs`, each a key name and an entry, checked as a table of `context`.
fn bindings_of(context: KeyContext, pairs: &[(&str, &str)]) -> Vec<(KeySequence, Binding)> {
    let keys: BTreeMap<String, String> = pairs
        .iter()
        .map(|(key, entry)| ((*key).to_owned(), (*entry).to_owned()))
        .collect();
    check_keys(context, &keys).unwrap_or_else(|error| panic!("{error}"))
}

#[test]
fn a_wheel_name_binds_a_step() {
    let bindings = bindings_of(KeyContext::Panes, &[("wheel-down", "world-next")]);
    let keymap = Keymap::with_bindings(KeyContext::Panes, &[], &bindings);
    assert_eq!(
        wheel_entries(&keymap),
        [Some(named("scroll-up")), Some(named("world-next"))]
    );
}

#[test]
fn none_removes_a_wheel_step() {
    let bindings = bindings_of(KeyContext::Modal, &[("wheel-down", "none")]);
    let keymap = Keymap::with_bindings(KeyContext::Modal, &[], &bindings);
    assert_eq!(wheel_entries(&keymap), [Some(named("modal-up")), None]);
}

#[test]
fn each_arrange_entry_has_a_default_key() {
    let keymap = Keymap::arrange();
    let unbound: Vec<&str> = ENTRIES
        .iter()
        .map(|entry| entry.name)
        .filter(|name| name.starts_with("arrange-") && *name != "arrange-start")
        .filter(|name| keymap.keys_of(named(name)).is_empty())
        .collect();
    // The movement letters and `w` are no marks, so the last five slots have no letter.
    assert_eq!(
        unbound,
        [
            "arrange-pick-22",
            "arrange-pick-23",
            "arrange-pick-24",
            "arrange-pick-25",
            "arrange-pick-26",
        ]
    );
}

#[test]
fn the_default_marks_skip_the_movement_letters() {
    let keymap = Keymap::arrange();
    let key_of = |name: &str| {
        keymap
            .keys_of(named(name))
            .into_iter()
            .filter_map(|(chord, _)| chord.name())
            .map(|name| name.to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        [
            key_of("arrange-left"),
            key_of("arrange-below"),
            key_of("arrange-above"),
            key_of("arrange-right"),
        ],
        [["h", "left"], ["j", "down"], ["k", "up"], ["l", "right"]]
    );
    assert_eq!(
        [
            key_of("arrange-pick-7"),
            key_of("arrange-pick-8"),
            key_of("arrange-pick-9"),
            key_of("arrange-pick-21"),
        ],
        [["g"], ["i"], ["m"], ["z"]]
    );
    assert_eq!(
        [key_of("arrange-pick-18"), key_of("arrange-pick-19")],
        [["v"], ["x"]]
    );
}

#[test]
fn the_count_of_the_pick_slots_is_the_count_of_the_pick_entries() {
    let slots = usize::from(mu_config::PICK_SLOTS);
    let of_the_slots: Vec<String> = Slot::all().map(Slot::entry).collect();
    let of_the_registry: Vec<&str> = ENTRIES
        .iter()
        .map(|entry| entry.name)
        .filter(|name| name.starts_with(mu_config::PICK_PREFIX))
        .collect();
    let of_the_names: Vec<&str> = mu_config::ENTRY_NAMES
        .iter()
        .map(|entry| entry.name)
        .filter(|name| name.starts_with(mu_config::PICK_PREFIX))
        .collect();
    assert_eq!(of_the_slots.len(), slots);
    assert_eq!(of_the_registry, of_the_slots);
    assert_eq!(of_the_names, of_the_slots);
}

#[test]
fn empty_keymap_has_no_wheel() {
    assert_eq!(Keymap::empty().wheel(Wheel::Down), None);
}

/// True if `name` is lowercase words of letters and digits joined with `-`, the first word of
/// letters only.
fn is_kebab(name: &str) -> bool {
    let mut words = name.split('-');
    let first = words.next().unwrap_or_default();
    !first.is_empty()
        && first.chars().all(|c| c.is_ascii_lowercase())
        && words.all(|word| {
            !word.is_empty()
                && word
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
}

#[test]
fn the_help_texts_of_the_registry() {
    let says_id = |text: &str| {
        text.split(|c: char| !c.is_alphanumeric())
            .any(|word| word.eq_ignore_ascii_case("id") || word.eq_ignore_ascii_case("ids"))
    };
    let bad: Vec<&str> = ENTRIES
        .iter()
        .filter(|entry| {
            says_id(entry.description)
                || entry
                    .arg
                    .as_ref()
                    .is_some_and(|arg| says_id(arg.kind.word()))
        })
        .map(|entry| entry.name)
        .collect();
    assert_eq!(bad, Vec::<&str>::new());
}

#[test]
fn entry_names_are_unique_and_kebab() {
    let mut names: Vec<&str> = ENTRIES.iter().map(|entry| entry.name).collect();
    let bad: Vec<&str> = names
        .iter()
        .copied()
        .filter(|name| !is_kebab(name))
        .collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!((bad, names.len()), (Vec::<&str>::new(), ENTRIES.len()));
}

#[test]
fn each_default_key_holds_the_argument_that_its_entry_needs() {
    let keymap = Keymap::default();
    let bounds = keymap
        .chords()
        .map(|(_, bound)| bound)
        .chain(keymap.wheels().map(|(_, bound)| bound))
        .chain(keymap.sequences().map(|(_, bound)| bound));
    let (mut with, mut without) = (Vec::new(), Vec::new());
    for bound in bounds {
        let entry = bound.entry.entry();
        if entry.arg.is_some_and(|arg| arg.required) {
            match &bound.arg {
                Some(arg) => with.push((entry.name, arg.to_string())),
                None => without.push(entry.name),
            }
        }
    }
    with.sort_unstable();
    let places: Vec<(&str, String)> = (1..=9).map(|n| ("world-switch", n.to_string())).collect();
    assert_eq!((with, without), (places, Vec::new()));
}

#[test]
fn only_world_switch_takes_a_world_or_a_place() {
    let names: Vec<&str> = ENTRIES
        .iter()
        .filter(|entry| {
            entry
                .arg
                .is_some_and(|arg| arg.kind == ArgKind::WorldOrPlace)
        })
        .map(|entry| entry.name)
        .collect();
    assert_eq!(names, ["world-switch"]);
}

#[test]
fn world_switch_reads_each_place() {
    let action = |text: &str| named("world-switch").entry().action(Some(text.to_owned()));
    let places: Vec<Action> = (1..=9u8).map(|n| action(&n.to_string())).collect();
    let expected: Vec<Action> = (1..=9u8)
        .map(|n| Action::Shared(Command::FocusIndex(n)))
        .collect();
    assert_eq!(places, expected);
    let names = ["0", "10", "01", "12"];
    assert_eq!(
        names.map(action),
        names.map(|text| Action::Shared(Command::Focus(text.to_owned())))
    );
}

#[test]
fn edits_flag_matches_the_editing_rows() {
    let editing: Vec<&str> = ENTRIES
        .iter()
        .filter(|entry| entry.edits)
        .map(|entry| entry.name)
        .collect();
    assert_eq!(
        editing,
        [
            "editor-send",
            "editor-send-lines",
            "editor-newline",
            "editor-join-lines",
            "editor-delete-to-start",
            "editor-undo",
            "editor-redo",
            "completion-accept",
            "completion-next",
            "completion-menu",
            "history-prev",
            "history-next",
            "history-search"
        ]
    );
}

// Key names of the client layers, mapped to the chords of the terminal.

use mu_config::{ArgUse, ENTRY_NAMES, Key, KeyName, Modifiers as Held};
use mu_tui::Chord;
use proptest::prelude::*;
use support::{Client, Msg, update};
use termina::Event as TermEvent;
use termina::event::{KeyCode, KeyEvent, Modifiers};

fn parse(name: &str) -> Chord {
    Chord::of_name(KeyName::parse(name).unwrap_or_else(|error| panic!("{error}")))
        .unwrap_or_else(|| panic!("{name} is no chord"))
}

#[test]
fn the_entry_table_matches_the_registry() {
    let registry: Vec<(&str, ArgUse)> = ENTRIES
        .iter()
        .map(|entry| {
            let arg = match entry.arg {
                None => ArgUse::None,
                Some(arg) if arg.required => ArgUse::Required,
                Some(_) => ArgUse::Optional,
            };
            (entry.name, arg)
        })
        .collect();
    let table: Vec<(&str, ArgUse)> = ENTRY_NAMES
        .iter()
        .map(|entry| (entry.name, entry.arg))
        .collect();
    assert_eq!(table, registry);
}

#[test]
fn the_world_entries_are_the_ones_that_take_a_world() {
    let taking: Vec<&str> = ENTRIES
        .iter()
        .filter(|entry| {
            entry
                .arg
                .is_some_and(|arg| matches!(arg.kind, ArgKind::World | ArgKind::WorldOrPlace))
        })
        .map(|entry| entry.name)
        .collect();
    assert_eq!(taking, mu_config::WORLD_ENTRIES);
}

#[test]
fn a_tab_step_offers_the_names_of_the_blocks() {
    let kinds = ["pane-tab-next", "pane-tab-prev"].map(|name| {
        let entry = ENTRIES.iter().find(|entry| entry.name == name).unwrap();
        entry.arg.map(|arg| (arg.kind, arg.required))
    });
    assert_eq!(kinds, [Some((ArgKind::Block, false)); 2]);
}

#[test]
fn shift_tab_matches_back_tab() {
    let mut keymap = Keymap::empty();
    keymap.bind(parse("shift+tab"), named("world-prev"));
    let keys = [
        KeyEvent::new(KeyCode::BackTab, Modifiers::SHIFT),
        KeyEvent::new(KeyCode::Tab, Modifiers::SHIFT),
    ];
    assert_eq!(
        keys.map(|key| keymap.get(&key).map(|bound| bound.entry)),
        [Some(named("world-prev")); 2]
    );
}

#[test]
fn shift_and_a_letter_match_the_key() {
    let mut keymap = Keymap::empty();
    keymap.bind(parse("shift+z"), named("client-quit"));
    let keys = [
        KeyEvent::new(KeyCode::Char('z'), Modifiers::SHIFT),
        KeyEvent::new(KeyCode::Char('Z'), Modifiers::SHIFT),
        KeyEvent::new(KeyCode::Char('Z'), Modifiers::NONE),
    ];
    assert_eq!(
        keys.map(|key| keymap.get(&key).map(|bound| bound.entry)),
        [Some(named("client-quit")); 3]
    );
}

#[test]
fn an_unbound_shift_letter_types_it() {
    let mut model = Client::new(["alpha/aria".to_owned()]);
    // The first read of the clock starts the tick of the statusline.
    update(&mut model, Msg::Clock(0));
    for modifiers in [Modifiers::SHIFT, Modifiers::NONE] {
        let key = KeyEvent::new(KeyCode::Char('Z'), modifiers);
        assert_eq!(update(&mut model, Msg::Terminal(TermEvent::Key(key))), []);
    }
    assert_eq!(model.input(), "ZZ");
}

/// A neutral key, and whether Shift can go with it.
fn neutral_key() -> impl Strategy<Value = (Key, bool)> {
    let special = vec![
        Key::Enter,
        Key::Tab,
        Key::Backspace,
        Key::Esc,
        Key::Up,
        Key::Down,
        Key::Left,
        Key::Right,
        Key::Home,
        Key::End,
        Key::PageUp,
        Key::PageDown,
        Key::Insert,
        Key::Delete,
    ];
    prop_oneof![
        proptest::sample::select(special).prop_map(|key| (key, true)),
        (1u8..=12).prop_map(|n| (Key::F(n), true)),
        proptest::char::range('a', 'z').prop_map(|c| (Key::Char(c), true)),
        proptest::sample::select(
            " +.0123456789!@#$%^&*()-=[]{};:'\",<>/?`~|\\_"
                .chars()
                .collect::<Vec<_>>()
        )
        .prop_map(|c| (Key::Char(c), false)),
    ]
}

/// The key code that the terminal reports for `key`.
fn code_of(key: Key, shift: bool) -> KeyCode {
    match key {
        Key::Char(c) => KeyCode::Char(c),
        Key::Enter => KeyCode::Enter,
        Key::Tab if shift => KeyCode::BackTab,
        Key::Tab => KeyCode::Tab,
        Key::Backspace => KeyCode::Backspace,
        Key::Esc => KeyCode::Escape,
        Key::Up => KeyCode::Up,
        Key::Down => KeyCode::Down,
        Key::Left => KeyCode::Left,
        Key::Right => KeyCode::Right,
        Key::Home => KeyCode::Home,
        Key::End => KeyCode::End,
        Key::PageUp => KeyCode::PageUp,
        Key::PageDown => KeyCode::PageDown,
        Key::Insert => KeyCode::Insert,
        Key::Delete => KeyCode::Delete,
        Key::F(n) => KeyCode::Function(n),
        Key::WheelUp | Key::WheelDown => panic!("a step of the wheel has no key code"),
    }
}

proptest! {
    #[test]
    fn each_key_maps_to_the_chord_of_its_event(
        (key, shift_ok) in neutral_key(),
        ctrl in any::<bool>(),
        alt in any::<bool>(),
        shift in any::<bool>(),
        super_key in any::<bool>(),
    ) {
        let shift = shift && shift_ok;
        let name = KeyName { modifiers: Held { ctrl, alt, shift, super_key }, key };
        let mut modifiers = Modifiers::NONE;
        for (on, modifier) in [
            (ctrl, Modifiers::CONTROL),
            (alt, Modifiers::ALT),
            (shift, Modifiers::SHIFT),
            (super_key, Modifiers::SUPER),
        ] {
            if on {
                modifiers |= modifier;
            }
        }
        let event = KeyEvent::new(code_of(key, shift), modifiers);
        prop_assert_eq!(Chord::of_name(name), Some(Chord::of_key(&event)));
    }
}

// The default keymaps.

#[test]
fn the_default_keymaps_hold_the_keys_of_the_file() {
    for context in KeyContext::ALL {
        let mut chords = Vec::new();
        let mut wheels = Vec::new();
        let mut sequences = Vec::new();
        for (sequence, entry, arg) in default_keys().of(context) {
            let bound = Bound::with(named(entry), arg);
            match sequence.single() {
                None => sequences.push((sequence.clone(), bound)),
                Some(key) => match Wheel::of_key(key.key) {
                    Some(step) => wheels.push((step, bound)),
                    None => chords.push((Chord::of_name(key).expect("a chord"), bound)),
                },
            }
        }
        let keymap = Keymap::default_of(context);
        assert_eq!(
            keymap
                .chords()
                .map(|(chord, bound)| (chord, bound.clone()))
                .collect::<Vec<_>>(),
            chords,
            "{context:?}"
        );
        assert_eq!(
            keymap
                .wheels()
                .map(|(step, bound)| (step, bound.clone()))
                .collect::<Vec<_>>(),
            wheels,
            "{context:?}"
        );
        assert_eq!(
            keymap
                .sequences()
                .map(|(sequence, bound)| (sequence.clone(), bound.clone()))
                .collect::<Vec<_>>(),
            sequences,
            "{context:?}"
        );
    }
}

#[test]
fn a_chord_names_each_default_key() {
    for context in KeyContext::ALL {
        for (chord, _) in Keymap::default_of(context).chords() {
            let name = chord.name().expect("a key name");
            assert_eq!(Chord::of_name(name), Some(chord), "{name}");
        }
    }
}

#[test]
fn keys_of_lists_each_chord_of_an_entry() {
    let names: Vec<String> = Keymap::default()
        .keys_of(named("editor-send"))
        .into_iter()
        .filter_map(|(chord, _)| chord.name())
        .map(|name| name.to_string())
        .collect();
    assert_eq!(names, ["enter", "ctrl+m"]);
}

#[test]
fn the_focus_keys_are_off_ctrl_n_and_ctrl_p() {
    let keymap = Keymap::default();
    let entry_of = |code, modifiers| {
        keymap
            .get_exact(&KeyEvent::new(code, modifiers))
            .map(|bound| bound.entry.entry().name)
    };
    let found = [
        entry_of(KeyCode::Right, Modifiers::ALT),
        entry_of(KeyCode::Down, Modifiers::ALT),
        entry_of(KeyCode::Left, Modifiers::ALT),
        entry_of(KeyCode::Up, Modifiers::ALT),
        entry_of(KeyCode::Char('n'), Modifiers::CONTROL),
        entry_of(KeyCode::Char('p'), Modifiers::CONTROL),
    ];
    assert_eq!(
        found,
        [
            Some("world-next"),
            Some("world-next"),
            Some("world-prev"),
            Some("world-prev"),
            Some("history-next"),
            Some("history-prev"),
        ]
    );
}

// Key sequences.

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, Modifiers::NONE)
}

fn step(text: &str) -> Step {
    Step::Key(KeyName::parse(text).unwrap_or_else(|error| panic!("{error}")))
}

/// Each binding of `keymap`, as one key sequence each.
fn all_keys(keymap: &Keymap) -> Vec<KeySequence> {
    keymap
        .chords()
        .filter_map(|(chord, _)| chord.name())
        .map(KeySequence::from)
        .chain(keymap.sequences().map(|(sequence, _)| sequence.clone()))
        .collect()
}

/// The pairs of keys of `keymap` that clash.
fn clashes(keymap: &Keymap) -> Vec<(String, String)> {
    let keys = all_keys(keymap);
    let mut found = Vec::new();
    for (place, one) in keys.iter().enumerate() {
        for other in &keys[place + 1..] {
            if one.clashes_with(other) {
                found.push((one.to_string(), other.to_string()));
            }
        }
    }
    found
}

#[test]
fn the_default_keymap_has_no_clash() {
    assert_eq!(clashes(&Keymap::default()), []);
}

#[test]
fn the_default_sequences_follow_the_leader() {
    let keymap = Keymap::default();
    let others: Vec<String> = keymap
        .sequences()
        .map(|(sequence, _)| sequence.to_string())
        .filter(|text| !text.starts_with("leader "))
        .collect();
    assert_eq!(
        (others, keymap.keys_of(named("leader-start"))),
        (Vec::new(), vec![(Chord::ctrl('g'), None)])
    );
}

#[test]
fn a_layer_drops_a_clashing_default() {
    let bindings = bindings_of(
        KeyContext::Panes,
        &[("leader w", "world-prev"), ("ctrl+g x", "world-next")],
    );
    let keymap = Keymap::with_bindings(KeyContext::Panes, &[], &bindings);
    let texts: Vec<String> = keymap
        .sequences()
        .map(|(sequence, _)| sequence.to_string())
        .filter(|text| text.starts_with("leader w") || text.starts_with("ctrl+g"))
        .collect();
    assert_eq!(
        (texts, keymap.keys_of(named("leader-start"))),
        (
            vec!["ctrl+g x".to_owned(), "leader w".to_owned()],
            Vec::new()
        )
    );
}

#[test]
fn next_walks_a_sequence() {
    let keymap = Keymap::default();
    let ctrl_n = KeyEvent::new(KeyCode::Char('n'), Modifiers::CONTROL);
    assert_eq!(
        [
            keymap.next(&[Step::Leader], &key(KeyCode::Char('w'))),
            keymap.next(&[Step::Leader, step("w")], &key(KeyCode::Char('n'))),
            keymap.next(&[Step::Leader, step("w")], &key(KeyCode::Char('x'))),
            keymap.next(&[], &ctrl_n),
        ],
        [
            Next::Wait(step("w")),
            Next::Run(named("world-next").into()),
            Next::Stop,
            Next::Stop,
        ]
    );
}

#[test]
fn next_falls_back_to_the_plain_key() {
    let keymap = Keymap::default();
    let shift_w = KeyEvent::new(KeyCode::Char('W'), Modifiers::SHIFT);
    let ctrl_w = KeyEvent::new(KeyCode::Char('w'), Modifiers::CONTROL);
    assert_eq!(
        [
            keymap.next(&[Step::Leader], &shift_w),
            keymap.next(&[Step::Leader], &ctrl_w)
        ],
        [Next::Wait(step("w")), Next::Wait(step("w"))]
    );
}

#[test]
fn a_chord_starts_a_sequence_with_no_fallback() {
    let bindings = bindings_of(KeyContext::Panes, &[("ctrl+o w", "world-next")]);
    let keymap = Keymap::with_bindings(KeyContext::Panes, &[], &bindings);
    let ctrl_o = KeyEvent::new(KeyCode::Char('o'), Modifiers::CONTROL);
    assert_eq!(
        [
            keymap.next(&[], &ctrl_o),
            keymap.next(&[], &key(KeyCode::Char('o'))),
            keymap.next(&[step("ctrl+o")], &key(KeyCode::Char('w'))),
        ],
        [
            Next::Wait(step("ctrl+o")),
            Next::Stop,
            Next::Run(named("world-next").into())
        ]
    );
}

#[test]
fn none_removes_a_sequence() {
    let bindings = bindings_of(
        KeyContext::Panes,
        &[
            ("leader w n", "none"),
            ("leader e n", "none"),
            ("leader e s", "none"),
        ],
    );
    let keymap = Keymap::with_bindings(KeyContext::Panes, &[], &bindings);
    let texts: Vec<String> = keymap
        .sequences()
        .map(|(sequence, _)| sequence.to_string())
        .collect();
    let after_w: Vec<Step> = keymap
        .hint(&[Step::Leader, step("w")])
        .into_iter()
        .map(|(step, _)| step)
        .collect();
    let after_leader: Vec<Step> = keymap
        .hint(&[Step::Leader])
        .into_iter()
        .map(|(step, _)| step)
        .collect();
    assert!(
        !texts
            .iter()
            .any(|text| text.starts_with("leader w n") || text.starts_with("leader e"))
            && !after_w.contains(&step("n"))
            && !after_leader.contains(&step("e"))
            && keymap.next(&[Step::Leader, step("w")], &key(KeyCode::Char('n'))) == Next::Stop,
        "{texts:?}"
    );
}

#[test]
fn the_hint_names_entries_and_groups() {
    let keymap = Keymap::default();
    assert_eq!(
        keymap.hint(&[Step::Leader, step("e")]),
        [
            (step("n"), Hint::Entry(named("editor-next").into())),
            (step("s"), Hint::Entry(named("editor-send-stop").into()))
        ]
    );
    assert_eq!(
        keymap.hint(&[Step::Leader])[0],
        (
            step("w"),
            Hint::Under(
                [
                    "world-next",
                    "world-prev",
                    "world-connect",
                    "world-disconnect"
                ]
                .into_iter()
                .chain(std::iter::repeat_n("world-switch", 9))
                .map(named)
                .collect()
            )
        )
    );
}

/// A binding of `[keys]` as a text: a key sequence of 1 to 3 steps from a small set of keys.
fn small_sequence() -> impl Strategy<Value = String> {
    proptest::collection::vec(
        proptest::sample::select(vec!["ctrl+g", "ctrl+o", "f", "l", "n"]),
        1..=3,
    )
    .prop_map(|steps| steps.join(" "))
}

proptest! {
    #[test]
    fn no_clash_after_the_bindings(
        texts in proptest::collection::vec((any::<bool>(), small_sequence()), 0..8),
        none in any::<bool>(),
    ) {
        let mut keys: BTreeMap<String, String> = BTreeMap::new();
        for (leader, text) in texts {
            let text = if leader { format!("leader {text}") } else { text };
            let value = if none { "none" } else { "client-quit" };
            keys.insert(text, value.to_owned());
        }
        // Only a reply with no clash of its own can come from the server.
        let Ok(bindings) = check_keys(KeyContext::Panes, &keys) else {
            return Ok(());
        };
        let keymap = Keymap::with_bindings(KeyContext::Panes, &[], &bindings);
        prop_assert_eq!(clashes(&keymap), Vec::<(String, String)>::new());
    }
}

#[test]
fn a_shadowed_key_drops_its_clashing_defaults() {
    let shadowed = [KeySequence::parse("leader w").unwrap()];
    let bindings = bindings_of(KeyContext::Panes, &[("leader w n", "editor-redo")]);
    let keymap = Keymap::with_bindings(KeyContext::Panes, &shadowed, &bindings);
    let after_w: Vec<(String, EntryId)> = keymap
        .sequences()
        .filter(|(sequence, _)| sequence.to_string().starts_with("leader w"))
        .map(|(sequence, bound)| (sequence.to_string(), bound.entry))
        .collect();
    assert_eq!(after_w, [("leader w n".to_owned(), named("editor-redo"))]);
}

#[test]
fn the_entries_of_a_tab_are_in_blocks() {
    let groups: Vec<(&str, Group)> = ENTRIES
        .iter()
        .filter(|entry| entry.name.starts_with("pane-tab-"))
        .map(|entry| (entry.name, entry.group))
        .collect();
    assert_eq!(
        groups,
        [
            ("pane-tab-next", Group::Blocks),
            ("pane-tab-prev", Group::Blocks),
            ("pane-tab-send", Group::Blocks)
        ]
    );
    let groups_of = |noun: &str| -> Vec<Group> {
        dictionary::NOUNS
            .iter()
            .filter(|(_, nouns)| nouns.contains(&noun))
            .map(|(group, _)| *group)
            .collect()
    };
    assert_eq!(
        (groups_of("pane-tab"), groups_of("tab")),
        (vec![Group::Blocks], vec![])
    );
    let rows: Vec<(Group, &str)> = groups.iter().map(|(name, group)| (*group, *name)).collect();
    assert_eq!(dictionary::check(&rows), [""; 0]);
}

// The argument of a binding.

#[test]
fn a_key_keeps_its_argument() {
    let bindings = bindings_of(
        KeyContext::Panes,
        &[
            ("f8", "world-switch beta/bryn"),
            ("leader x 2", "world-switch 2"),
            ("wheel-down", "world-switch gamma/gil"),
        ],
    );
    let keymap = Keymap::with_bindings(KeyContext::Panes, &[], &bindings);
    let switch = |world| Bound::with(named("world-switch"), Some(world));
    assert_eq!(
        (
            keymap.get(&key(KeyCode::Function(8))),
            keymap.next(&[Step::Leader, step("x")], &key(KeyCode::Char('2'))),
            keymap.wheel(Wheel::Down),
        ),
        (
            Some(switch("beta/bryn")),
            Next::Run(switch("2")),
            Some(switch("gamma/gil")),
        )
    );
}

#[test]
fn a_later_binding_replaces_the_argument() {
    let switch = named("world-switch");
    let mut keymap = Keymap::empty();
    keymap.bind(parse("f8"), Bound::with(switch, Some("alpha/aria")));
    keymap.bind(parse("f8"), Bound::with(switch, Some("beta/bryn")));
    assert_eq!(keymap.keys_of(switch), [(parse("f8"), Some("beta/bryn"))]);
}

/// An entry of the panes that takes an argument, and whether it needs one.
fn entry_with_an_argument() -> impl Strategy<Value = (&'static str, bool)> {
    let entries: Vec<(&str, bool)> = ENTRY_NAMES
        .iter()
        .filter(|entry| entry.arg != ArgUse::None && entry.contexts.has(KeyContext::Panes))
        .map(|entry| (entry.name, entry.arg == ArgUse::Required))
        .collect();
    proptest::sample::select(entries)
}

proptest! {
    #[test]
    fn a_binding_and_a_command_read_the_same_argument(
        (entry, required) in entry_with_an_argument(),
        text in "\\PC{0,12}",
        before in 1usize..4,
        after in 0usize..4,
    ) {
        let value = format!("{entry}{}{text}{}", " ".repeat(before), " ".repeat(after));
        let command = format!("/{value}");
        let typed = mu_model::command::parse(&command, 0)
            .expect("a command")
            .arg
            .map(str::to_owned);
        let keys = BTreeMap::from([("f8".to_owned(), value)]);
        match check_keys(KeyContext::Panes, &keys) {
            Ok(bindings) => {
                let bound = Binding::Entry { name: entry, arg: typed };
                prop_assert_eq!(&bindings[0].1, &bound);
            }
            // The only refusal is no argument for an entry that needs one.
            Err(error) => prop_assert!(required && typed.is_none(), "{error}"),
        }
    }
}

/// The keymap of `context` from the answer of a server that merges `layers`, later layers last. Each
/// key of a layer has its canonical name.
fn keymap_of(context: KeyContext, layers: &[BTreeMap<String, String>]) -> Keymap {
    let mut places = BTreeMap::new();
    let mut merged = BTreeMap::new();
    for (place, layer) in layers.iter().enumerate() {
        for (key, value) in layer {
            places.insert(key.clone(), place);
            merged.insert(key.clone(), value.clone());
        }
    }
    let shadowed: Vec<KeySequence> = drop_shadowed(&mut merged, |key| places[key])
        .iter()
        .map(|key| KeySequence::parse(key).expect("a key of a layer"))
        .collect();
    let bindings = check_keys(context, &merged).expect("a good merge");
    Keymap::with_bindings(context, &shadowed, &bindings)
}

/// A good layer of `context`: some of its default keys and some other keys, each with an entry of
/// the default keys or with `none`.
fn layer_of(context: KeyContext) -> impl Strategy<Value = BTreeMap<String, String>> {
    let defaults = KeyTables::defaults().of(context).clone();
    let keys = proptest::sample::select(defaults.keys().cloned().collect::<Vec<_>>());
    let values = proptest::sample::select(defaults.into_values().collect::<Vec<_>>());
    let values = prop_oneof![2 => values, 1 => Just("none".to_owned())];
    let others = prop_oneof![
        small_sequence(),
        small_sequence().prop_map(|keys| format!("leader {keys}")),
        Just("f9".to_owned()),
    ];
    let pairs = proptest::collection::vec((prop_oneof![2 => keys, 1 => others], values), 0..8);
    pairs.prop_map(move |pairs| {
        let mut layer = BTreeMap::new();
        for (key, value) in pairs {
            let Ok(sequence) = KeySequence::parse(&key) else {
                continue;
            };
            let mut with_key = layer.clone();
            with_key.insert(sequence.to_string(), value);
            if check_keys(context, &with_key).is_ok() {
                layer = with_key;
            }
        }
        layer
    })
}

/// A key context with two layers of it.
fn two_layers() -> impl Strategy<Value = (KeyContext, [BTreeMap<String, String>; 2])> {
    proptest::sample::select(KeyContext::ALL.to_vec())
        .prop_flat_map(|context| (Just(context), [layer_of(context), layer_of(context)]))
}

proptest! {
    #[test]
    fn the_default_keys_of_the_answer_change_no_keymap(
        (context, [first, second]) in two_layers(),
    ) {
        let defaults = KeyTables::defaults().of(context).clone();
        let without = keymap_of(context, &[first.clone(), second.clone()]);
        let with = keymap_of(context, &[defaults, first, second]);
        // The text holds each key of each list, in its order.
        prop_assert_eq!(format!("{with:?}"), format!("{without:?}"));
    }
}
