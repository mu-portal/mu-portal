//! The tests of the rules that the sub-models hold, with random orders of messages.

use mu_client::ClientEvent;
use mu_proto::{Event, EventKind, Source, World as ProtoWorld};
use proptest::prelude::*;
use termina::Event as TermEvent;
use termina::event::{KeyCode, KeyEvent, Modifiers};

use super::Model;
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

proptest! {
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
