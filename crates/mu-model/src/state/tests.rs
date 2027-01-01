//! The rules that the sub-models hold together, with random orders of the inputs.

use jiff::tz::TimeZone;
use mu_client::{ClientEvent, LostCause, ResetCause, StreamsVersion};
use mu_proto::{Event, EventKind, Source, World as ProtoWorld};
use proptest::prelude::*;

use super::State;
use crate::edge::Command;
use crate::input::{Effect, Input};

/// The name of the world `n`, whose order is the order of `n`.
fn world_name(n: u8) -> String {
    format!("game{n}/ann")
}

/// The text of the id of the world `n`.
fn world_id(n: u8) -> String {
    format!("01JG3ZK0A1B2C3D4E5F6G7H8{n:02X}")
}

/// The good list of the worlds `worlds`.
fn list_of(worlds: &[u8]) -> Input {
    let worlds = worlds.iter().map(|n| ProtoWorld {
        name: world_name(*n),
        id: world_id(*n),
        ..Default::default()
    });
    Input::Listed(Ok(worlds.collect()))
}

/// An event of `kind` of the world `n`.
fn event_of(n: u8, kind: EventKind) -> Input {
    Input::Event(ClientEvent::Event(Event {
        world: world_name(n),
        world_id: world_id(n),
        kind: kind.into(),
        source: Source::SOURCE_GAME.into(),
        ..Default::default()
    }))
}

/// A Reset to a journal with no event.
fn reset() -> Input {
    Input::Event(ClientEvent::Reset {
        cause: ResetCause::Journal,
        streams_version: StreamsVersion::default(),
        journal_id: "i".to_owned().into(),
        first_seq: 0,
        last_seq: 0,
    })
}

/// What the program or the client does to the state.
#[derive(Clone, Debug)]
enum Act {
    Input(Box<Input>),
    Run(Command),
}

fn act(state: &mut State, act: Act) {
    match act {
        Act::Input(input) => state.step(*input, 0),
        Act::Run(command) => {
            let seen = state.snapshot().seen();
            state.call(0, |state| state.run(&seen, command));
        }
    }
}

/// A state before its first list of the worlds, or with `starting` off, a state with no list to
/// wait for.
fn state(starting: bool) -> State {
    let known = (!starting).then(Vec::new);
    State::new(TimeZone::UTC, None, known, Err(String::new()), 0)
}

/// An act that can change the worlds or the focus.
fn focus_act() -> impl Strategy<Value = Act> {
    let input = prop_oneof![
        prop::collection::vec(0_u8..5, 0..4).prop_map(|worlds| list_of(&worlds)),
        Just(Input::Listed(Err("no answer".to_owned()))),
        (0_u8..5).prop_map(|n| event_of(n, EventKind::EVENT_KIND_LINE)),
        Just(()).prop_map(|()| reset()),
    ];
    let command = prop::sample::select(vec![
        Command::FocusNext,
        Command::FocusPrev,
        Command::FocusIndex(1),
        Command::FocusIndex(3),
    ]);
    prop_oneof![
        4 => input.prop_map(|input| Act::Input(Box::new(input))),
        1 => command.prop_map(Act::Run)
    ]
}

/// A step of the traffic of the list of the worlds.
#[derive(Clone, Debug)]
enum ListStep {
    /// An act that can ask for a list.
    Act(Box<Act>),
    /// The reply to the list that is with the server, if one is. `None` is a failed list.
    Reply(Option<Vec<u8>>),
}

fn list_step() -> impl Strategy<Value = ListStep> {
    let input = |input| ListStep::Act(Box::new(Act::Input(Box::new(input))));
    prop_oneof![
        (0_u8..4).prop_map(move |n| input(event_of(n, EventKind::EVENT_KIND_CONNECTED))),
        (0_u8..4).prop_map(move |n| input(event_of(n, EventKind::EVENT_KIND_DISCONNECTED))),
        (0_u64..3).prop_map(move |count| input(Input::Event(ClientEvent::ListChanges {
            instance_id: "s".to_owned().into(),
            count,
        }))),
        Just(()).prop_map(move |()| input(reset())),
        Just(()).prop_map(move |()| input(Input::Event(ClientEvent::Lost(LostCause::Ended)))),
        Just(()).prop_map(move |()| input(Input::Event(ClientEvent::Resumed { last_seq: 0 }))),
        Just(ListStep::Act(Box::new(Act::Run(Command::ListWorlds)))),
        prop::option::of(prop::collection::vec(0_u8..4, 0..4)).prop_map(ListStep::Reply),
    ]
}

proptest! {
    #[test]
    fn the_focus_names_a_shown_world(
        starting in any::<bool>(),
        acts in prop::collection::vec(focus_act(), 0..24),
    ) {
        let mut state = state(starting);
        for each in acts {
            act(&mut state, each);
            let shown: Vec<usize> = state.session.shown().map(|(index, _)| index).collect();
            let focus = state.session.focus();
            if state.session.first_list() {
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
        let mut state = state(starting);
        let mut asked = 0;
        for step in std::iter::once(None).chain(steps.into_iter().map(Some)) {
            match step {
                // The new state asks for its first list by itself.
                None => {}
                Some(ListStep::Act(each)) => act(&mut state, *each),
                Some(ListStep::Reply(_)) if asked == 0 => continue,
                Some(ListStep::Reply(reply)) => {
                    asked -= 1;
                    let reply = reply.map_or_else(
                        || Input::Listed(Err("no answer".to_owned())),
                        |worlds| list_of(&worlds),
                    );
                    state.step(reply, 0);
                }
            }
            let effects = state.take_out().effects;
            let new = effects
                .iter()
                .filter(|effect| **effect == Effect::ListWorlds)
                .count();
            asked += new;
            prop_assert!(asked <= 1, "{asked} lists are with the server");
            prop_assert!(new == 0 || state.session.lost().is_none(), "a list of a lost server");
        }
    }
}
