//! The keymap binds keys and wheel steps to the entries of the registry.

use std::collections::BTreeMap;

use mu_config::{Binding, KeyContext, KeySequence, Step, check_keys};
use mu_model::Command;
use mu_tui::arrange::Slot;
use mu_tui::{Action, ENTRIES, EntryId, Group, Hint, Keymap, Next, Wheel, dictionary};

mod support;

fn named(name: &str) -> EntryId {
    EntryId::named(name).expect("the entry exists")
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
        [keymap.wheel(Wheel::Up), keymap.wheel(Wheel::Down)],
        [Some(named("scroll-up")), Some(named("scroll-down"))]
    );
}

#[test]
fn wheel_binding_replaces_the_default() {
    let mut keymap = Keymap::default();
    keymap.bind_wheel(Wheel::Up, named("scroll-page-up"));
    assert_eq!(keymap.wheel(Wheel::Up), Some(named("scroll-page-up")));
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
        [keymap.wheel(Wheel::Up), keymap.wheel(Wheel::Down)],
        [Some(named("scroll-up")), Some(named("world-next"))]
    );
}

#[test]
fn none_removes_a_wheel_step() {
    let bindings = bindings_of(KeyContext::Modal, &[("wheel-down", "none")]);
    let keymap = Keymap::with_bindings(KeyContext::Modal, &[], &bindings);
    assert_eq!(
        [keymap.wheel(Wheel::Up), keymap.wheel(Wheel::Down)],
        [Some(named("modal-up")), None]
    );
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
            .filter_map(Chord::name)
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
fn default_keymap_binds_entries_with_no_required_argument() {
    let required: Vec<&str> = Keymap::default()
        .bindings()
        .map(EntryId::entry)
        .filter(|entry| entry.arg.is_some_and(|arg| arg.required))
        .map(|entry| entry.name)
        .collect();
    assert!(required.is_empty(), "{required:?}");
}

#[test]
fn world_switch_rows_match_their_index() {
    let rows: Vec<(String, Action)> = (1..=9u8)
        .map(|n| {
            let entry = named(&format!("world-switch-{n}")).entry();
            (entry.name.to_owned(), entry.action(None))
        })
        .collect();
    let expected: Vec<(String, Action)> = (1..=9u8)
        .map(|n| {
            (
                format!("world-switch-{n}"),
                Action::Shared(Command::FocusIndex(n)),
            )
        })
        .collect();
    assert_eq!(rows, expected);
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

use mu_config::{ENTRY_NAMES, Key, KeyName, Modifiers as Held};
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
    let registry: Vec<(&str, bool)> = ENTRIES
        .iter()
        .map(|entry| (entry.name, entry.arg.is_some_and(|arg| arg.required)))
        .collect();
    let table: Vec<(&str, bool)> = ENTRY_NAMES
        .iter()
        .map(|entry| (entry.name, entry.needs_arg))
        .collect();
    assert_eq!(table, registry);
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
        keys.map(|key| keymap.get(&key)),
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
        keys.map(|key| keymap.get(&key)),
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

// The guide lists each default key of each key context.

/// A key of a row of the guide: a chord, a step of the mouse wheel, or a key sequence.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Bound {
    Chord(Chord),
    Wheel(Wheel),
    Sequence(KeySequence),
}

/// The rows of the tables after the heading `### Default keys` of the client guide, one list
/// for each table, as pairs of the key of a key name and an entry.
fn guide_tables() -> Vec<Vec<(Bound, EntryId)>> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/src/content/docs/guides/client.md"
    );
    let text = std::fs::read_to_string(path).expect("the client guide");
    let part = text
        .split_once("### Default keys\n")
        .expect("the part Default keys")
        .1;
    let part = part.split("\n#").next().unwrap_or(part);
    let mut tables: Vec<Vec<(Bound, EntryId)>> = Vec::new();
    let mut in_table = false;
    for line in part.lines() {
        let Some(row) = line.strip_prefix('|') else {
            in_table = false;
            continue;
        };
        if !in_table {
            tables.push(Vec::new());
            in_table = true;
        }
        let cells: Vec<&str> = row
            .split('|')
            .map(|cell| cell.trim().trim_matches('`'))
            .collect();
        if cells[0] == "Key" || cells[0].starts_with("---") {
            continue;
        }
        let sequence = KeySequence::parse(cells[0]).unwrap_or_else(|error| panic!("{error}"));
        let bound = match sequence.single() {
            None => Bound::Sequence(sequence),
            Some(key) => match Wheel::of_key(key.key) {
                Some(step) => Bound::Wheel(step),
                None => Bound::Chord(Chord::of_name(key).expect("a chord")),
            },
        };
        tables.last_mut().unwrap().push((bound, named(cells[1])));
    }
    tables
}

/// Whether `a` and `b` hold the same pairs.
fn same_pairs(a: &[(Bound, EntryId)], b: &[(Bound, EntryId)]) -> bool {
    a.len() == b.len()
        && a.iter().all(|pair| b.contains(pair))
        && b.iter().all(|pair| a.contains(pair))
}

/// Each chord and each wheel step of `keymap`, with its entry.
fn pairs_of(keymap: &Keymap) -> Vec<(Bound, EntryId)> {
    keymap
        .chords()
        .map(|(chord, entry)| (Bound::Chord(chord), entry))
        .chain(
            keymap
                .wheels()
                .map(|(step, entry)| (Bound::Wheel(step), entry)),
        )
        .chain(
            keymap
                .sequences()
                .map(|(sequence, entry)| (Bound::Sequence(sequence.clone()), entry)),
        )
        .collect()
}

#[test]
fn the_guide_lists_every_default_key() {
    let tables = guide_tables();
    let keymaps = [
        Keymap::default(),
        Keymap::modal(),
        Keymap::completion(),
        Keymap::arrange(),
    ];
    assert_eq!(tables.len(), keymaps.len());
    for (table, keymap) in tables.iter().zip(&keymaps) {
        assert!(same_pairs(table, &pairs_of(keymap)), "{table:?}");
    }
}

#[test]
fn a_chord_names_each_key_of_the_guide() {
    let chords = guide_tables()
        .into_iter()
        .flatten()
        .filter_map(|(bound, _)| match bound {
            Bound::Chord(chord) => Some(chord),
            Bound::Wheel(_) | Bound::Sequence(_) => None,
        });
    for chord in chords {
        let name = chord.name().expect("a key name");
        assert_eq!(Chord::of_name(name), Some(chord), "{name}");
    }
}

#[test]
fn keys_of_lists_each_chord_of_an_entry() {
    let names: Vec<String> = Keymap::default()
        .keys_of(named("editor-send"))
        .into_iter()
        .filter_map(Chord::name)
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
            .map(|entry| entry.entry().name)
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
    let texts: Vec<(String, &str)> = keymap
        .sequences()
        .map(|(sequence, entry)| (sequence.to_string(), entry.entry().name))
        .collect();
    let expected: Vec<(String, &str)> = Keymap::DEFAULT_SEQUENCES
        .iter()
        .map(|(text, entry)| ((*text).to_owned(), *entry))
        .collect();
    assert_eq!(
        (texts, keymap.keys_of(named("leader-start"))),
        (expected, vec![Chord::ctrl('g')])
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
            Next::Run(named("world-next")),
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
            Next::Run(named("world-next"))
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
            (step("n"), Hint::Entry(named("editor-next"))),
            (step("s"), Hint::Entry(named("editor-send-stop")))
        ]
    );
    assert_eq!(
        keymap.hint(&[Step::Leader])[0],
        (
            step("w"),
            Hint::Under(vec![
                named("world-next"),
                named("world-prev"),
                named("world-connect"),
                named("world-disconnect")
            ])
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
        .map(|(sequence, entry)| (sequence.to_string(), entry))
        .collect();
    assert_eq!(after_w, [("leader w n".to_owned(), named("editor-redo"))]);
}

#[test]
fn the_entries_of_a_tab_are_in_blocks() {
    let groups: Vec<(&str, Group)> = ENTRIES
        .iter()
        .filter(|entry| entry.name.starts_with("tab-"))
        .map(|entry| (entry.name, entry.group))
        .collect();
    assert_eq!(
        groups,
        [("tab-next", Group::Blocks), ("tab-send", Group::Blocks)]
    );
    let nouns: Vec<Group> = dictionary::NOUNS
        .iter()
        .filter(|(_, nouns)| nouns.contains(&"tab"))
        .map(|(group, _)| *group)
        .collect();
    assert_eq!(nouns, [Group::Blocks]);
    let rows: Vec<(Group, &str)> = groups.iter().map(|(name, group)| (*group, *name)).collect();
    assert_eq!(dictionary::check(&rows), [""; 0]);
}
