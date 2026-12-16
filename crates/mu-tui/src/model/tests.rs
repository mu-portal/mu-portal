//! The tests of the rules that the sub-models hold, with random orders of messages.

use mu_client::ClientEvent;
use mu_config::layout::Layout;
use mu_proto::{Event, EventKind, Source, World as ProtoWorld};
use proptest::prelude::*;
use termina::Event as TermEvent;
use termina::event::{KeyCode, KeyEvent, Modifiers, MouseEvent, MouseEventKind};

use super::Model;
use super::late_replies::{LateReplies, Taken};
use super::layout_set::{LayoutSet, WorldLayouts};
use crate::probe::PENDING_MAX;
use crate::registry::EntryId;
use crate::update::{Effect, Msg, update};

/// The id of the world `n`, whose order is the order of `n`.
fn world_id(n: u8) -> String {
    format!("game{n}/ann")
}

/// The good list of the worlds `worlds`.
fn list_of(worlds: &[u8]) -> Msg {
    let worlds = worlds.iter().map(|n| ProtoWorld {
        id: world_id(*n),
        ..Default::default()
    });
    Msg::Listed(Ok(worlds.collect()))
}

/// An event of `kind` of the world `n`.
fn event_of(n: u8, kind: EventKind) -> Msg {
    Msg::Client(ClientEvent::Event(Event {
        world: world_id(n),
        kind: kind.into(),
        source: Source::SOURCE_GAME.into(),
        ..Default::default()
    }))
}

/// A Reset to a journal with no event.
fn reset() -> Msg {
    Msg::Client(ClientEvent::Reset {
        journal_id: "i".to_owned().into(),
        first_seq: 0,
        last_seq: 0,
    })
}

fn run(entry: &str) -> Msg {
    Msg::Run {
        entry: EntryId::of(entry),
        arg: None,
    }
}

/// A model before its first list of the worlds, or with `starting` off, a model with no list to
/// wait for.
fn model(starting: bool) -> Model {
    if starting {
        Model::starting()
    } else {
        Model::new([])
    }
}

/// A message that can change the worlds or the focus.
fn focus_message() -> impl Strategy<Value = Msg> {
    prop_oneof![
        prop::collection::vec(0_u8..5, 0..4).prop_map(|worlds| list_of(&worlds)),
        Just(Msg::Listed(Err("no answer".to_owned()))),
        (0_u8..5).prop_map(|n| event_of(n, EventKind::EVENT_KIND_LINE)),
        prop_oneof![
            Just("focus-next"),
            Just("focus-prev"),
            Just("focus-1"),
            Just("focus-3")
        ]
        .prop_map(run),
        Just(()).prop_map(|()| reset()),
    ]
}

/// A step of the traffic of the list of the worlds.
#[derive(Clone, Debug)]
enum ListStep {
    /// A message that can ask for a list.
    Message(Msg),
    /// The reply to the list that is with the server, if one is. `None` is a failed list.
    Reply(Option<Vec<u8>>),
}

fn list_step() -> impl Strategy<Value = ListStep> {
    let alt_r = KeyEvent::new(KeyCode::Char('r'), Modifiers::ALT);
    prop_oneof![
        (0_u8..4).prop_map(|n| ListStep::Message(event_of(n, EventKind::EVENT_KIND_CONNECTED))),
        (0_u8..4).prop_map(|n| ListStep::Message(event_of(n, EventKind::EVENT_KIND_DISCONNECTED))),
        (0_u64..3).prop_map(
            |count| ListStep::Message(Msg::Client(ClientEvent::ListChanges {
                instance_id: "s".to_owned().into(),
                count,
            }))
        ),
        Just(()).prop_map(|()| ListStep::Message(reset())),
        Just(ListStep::Message(Msg::Terminal(TermEvent::Key(alt_r)))),
        prop::option::of(prop::collection::vec(0_u8..4, 0..4)).prop_map(ListStep::Reply),
    ]
}

/// A name and a layout, where each of the sizes gives another layout.
fn named_layout() -> impl Strategy<Value = (String, Layout)> {
    (
        prop_oneof![Just("one"), Just("two"), Just("three")],
        1_u8..9,
    )
        .prop_map(|(name, rows)| {
            let editor = format!("editor below main, max {rows}");
            let layout = Layout::parse(&["output", &editor]).unwrap();
            (name.to_owned(), layout)
        })
}

/// The worlds of the layouts: two of one game, one of another game, and no world.
const LAYOUT_WORLDS: [Option<&str>; 4] = [
    Some("game0/ann"),
    Some("game0/bob"),
    Some("game1/ann"),
    None,
];

/// A step of the layouts of the client.
#[derive(Clone, Debug)]
enum LayoutStep {
    Show(Option<&'static str>, Layout),
    ShowAs(Option<&'static str>, String, Layout),
    ShowSaved(String, Layout),
    /// A configuration with its layout, or none for one that holds no line of a layout.
    Serve(Option<(String, Layout)>, WorldLayouts),
}

fn layout_step() -> impl Strategy<Value = LayoutStep> {
    let world = || prop::sample::select(LAYOUT_WORLDS.to_vec());
    let key = prop::sample::select(vec!["game0", "game0/ann", "game1/ann"]).prop_map(str::to_owned);
    prop_oneof![
        (world(), named_layout()).prop_map(|(world, (_, layout))| LayoutStep::Show(world, layout)),
        (world(), named_layout())
            .prop_map(|(world, (name, layout))| LayoutStep::ShowAs(world, name, layout)),
        named_layout().prop_map(|(name, layout)| LayoutStep::ShowSaved(name, layout)),
        (
            prop::option::of(named_layout()),
            prop::collection::btree_map(key, named_layout(), 0..3),
        )
            .prop_map(|(default, worlds)| LayoutStep::Serve(default, worlds)),
    ]
}

/// The name and the layout of each of [`LAYOUT_WORLDS`].
fn in_use(layouts: &LayoutSet) -> Vec<(String, Layout)> {
    LAYOUT_WORLDS
        .iter()
        .map(|world| {
            (
                layouts.name_of(*world).to_owned(),
                layouts.of(*world).clone(),
            )
        })
        .collect()
}

fn text_key(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), Modifiers::NONE)
}

#[test]
fn a_graphics_answer_takes_256_keys() {
    let mut late = LateReplies::default();
    late.wait();
    let start = KeyEvent::new(KeyCode::Char('_'), Modifiers::ALT);
    assert_eq!(late.take(start), Taken::Part);
    let text: Vec<Taken> = std::iter::once('G')
        .chain(std::iter::repeat_n('x', 255))
        .map(|c| late.take(text_key(c)))
        .collect();
    assert_eq!(text, vec![Taken::Part; 256]);
    let next = text_key('y');
    assert_eq!(late.take(next), Taken::Keys(vec![start, next]));
}

/// A key or a wheel step of the player.
fn input() -> impl Strategy<Value = Msg> {
    let code = prop_oneof![
        any::<char>().prop_map(KeyCode::Char),
        prop::char::range('a', 'z').prop_map(KeyCode::Char),
        prop::sample::select(vec![
            KeyCode::Enter,
            KeyCode::Escape,
            KeyCode::Tab,
            KeyCode::Up,
            KeyCode::PageUp,
            KeyCode::Function(1),
        ]),
    ];
    let modifiers = prop::sample::select(vec![
        Modifiers::NONE,
        Modifiers::SHIFT,
        Modifiers::CONTROL,
        Modifiers::ALT,
    ]);
    let key = (code, modifiers)
        .prop_map(|(code, modifiers)| TermEvent::Key(KeyEvent::new(code, modifiers)));
    let wheel = prop::sample::select(vec![MouseEventKind::ScrollUp, MouseEventKind::ScrollDown])
        .prop_map(|kind| {
            TermEvent::Mouse(MouseEvent {
                kind,
                column: 0,
                row: 0,
                modifiers: Modifiers::NONE,
            })
        });
    prop_oneof![4 => key, 1 => wheel].prop_map(Msg::Terminal)
}

proptest! {
    #[test]
    fn no_press_stays_after_a_message(
        modal in prop::option::of(prop::sample::select(vec!["help", "commands", "complete-menu"])),
        inputs in prop::collection::vec(input(), 1..16),
    ) {
        let mut model = Model::new([world_id(0)]);
        if let Some(entry) = modal {
            update(&mut model, run(entry));
        }
        for message in inputs {
            update(&mut model, message);
            prop_assert_eq!(model.keys.take_press(), None);
        }
    }

    #[test]
    fn the_held_bytes_stay_in_their_limit(
        length in prop_oneof![1..=PENDING_MAX, PENDING_MAX - 16..=PENDING_MAX],
        keys in prop::collection::vec(
            prop_oneof![8 => prop::char::range('0', '?'), 1 => any::<char>()],
            0..32,
        ),
    ) {
        let mut late = LateReplies::default();
        late.wait();
        let mut bytes = b"\x1b[".to_vec();
        bytes.resize(length.max(2), b'1');
        bytes.truncate(length);
        late.hold(bytes);
        prop_assert_eq!(late.held(), length);
        for c in keys {
            late.take(text_key(c));
            prop_assert!(late.held() <= PENDING_MAX, "{} bytes are held", late.held());
        }
    }

    #[test]
    fn a_restore_gives_the_served_layouts(
        steps in prop::collection::vec(layout_step(), 0..16),
    ) {
        let mut layouts = LayoutSet::new();
        let mut served = in_use(&layouts);
        for step in steps {
            match step {
                LayoutStep::Show(world, layout) => layouts.show(world, layout),
                LayoutStep::ShowAs(world, name, layout) => layouts.show_as(world, name, layout),
                LayoutStep::ShowSaved(name, layout) => layouts.show_saved(&name, &layout),
                LayoutStep::Serve(default, worlds) => {
                    if let Some((name, layout)) = default {
                        layouts.serve_default(&name, layout);
                    }
                    layouts.serve(worlds);
                    served = in_use(&layouts);
                }
            }
        }
        layouts.restore();
        prop_assert_eq!(in_use(&layouts), served);
    }

    #[test]
    fn the_focus_names_a_shown_world(
        starting in any::<bool>(),
        messages in prop::collection::vec(focus_message(), 0..24),
    ) {
        let mut model = model(starting);
        for message in messages {
            update(&mut model, message);
            let shown: Vec<usize> = model.session.shown().map(|(index, _)| index).collect();
            let focus = model.session.focus();
            if model.session.first_list() {
                prop_assert_eq!(focus, None);
            } else {
                prop_assert_eq!(focus.is_some(), !shown.is_empty());
                prop_assert!(focus.is_none_or(|focus| shown.contains(&focus)));
            }
        }
    }

    #[test]
    fn one_list_is_with_the_server(
        starting in any::<bool>(),
        steps in prop::collection::vec(list_step(), 0..24),
    ) {
        let mut model = model(starting);
        // The caller of `Model::starting` asks for the first list.
        let mut asked = usize::from(starting);
        for step in steps {
            let message = match step {
                ListStep::Message(message) => message,
                ListStep::Reply(_) if asked == 0 => continue,
                ListStep::Reply(reply) => {
                    asked -= 1;
                    reply.map_or_else(
                        || Msg::Listed(Err("no answer".to_owned())),
                        |worlds| list_of(&worlds),
                    )
                }
            };
            let effects = update(&mut model, message);
            asked += effects
                .iter()
                .filter(|effect| **effect == Effect::ListWorlds)
                .count();
            prop_assert!(asked <= 1, "{asked} lists are with the server");
        }
    }
}
