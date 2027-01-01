//! The state of a world by its id: a rename, a restore of another journal, a command with a name,
//! and a call that the server refuses because it does not know the world.

mod support;

use mu_client::fake::Asked;
use mu_client::{ClientError, ClientEvent, Refusal, SendAnswer, WorldId};
use mu_model::{
    CallError, Command, ControlError, Effect, Held, Input, Level, LineKind, PaneKey, Returned,
    SearchKinds, Sent, WorldMove,
};
use mu_proto::{ConnectRequest, Event, World};
use support::{ARIA, BRYN, Rig, game_line, id, listed, listed_as, named, notice, other_id};

const CARA: &str = "alpha/cara";
const GIL: &str = "gamma/gil";

/// The warning of a call that the server refused because it does not know `beta/bryn`.
const NOT_LISTED: &str = "beta/bryn: the server no longer lists this world";

/// The server lists `worlds`.
fn list(rig: &Rig, worlds: Vec<World>) {
    rig.port.feed(Input::Listed(Ok(worlds)));
}

/// A core that lists `alpha/aria`, which is the current world. Its pane holds the line `hello`.
fn aria() -> Rig {
    let rig = Rig::with_no_world();
    list(&rig, vec![listed(ARIA)]);
    rig.line(ARIA, "hello");
    rig
}

/// A core that lists `alpha/aria`, which is the current world, and `beta/bryn`. The pane of the
/// first one holds the line `hello`, and the pane of the other one holds `there`.
fn aria_and_bryn() -> Rig {
    let rig = Rig::new();
    rig.list(&[ARIA, BRYN]);
    rig.line(ARIA, "hello");
    rig.line(BRYN, "there");
    rig
}

/// The core of [`aria`] after a list that gives the id of `alpha/aria` the name `alpha/cara`.
fn renamed() -> Rig {
    let rig = aria();
    list(&rig, vec![listed_as(CARA, id(ARIA))]);
    rig.take();
    rig
}

/// A line `text` of the game comes as an event with `world_id` and `name` for its world.
fn line_as(rig: &Rig, name: &str, world_id: &str, text: &str) {
    rig.next_event(Event {
        world_id: world_id.to_owned(),
        ..game_line(name, 0, text)
    });
}

/// The text of each line of the game in the pane of the output `main` of `world`.
fn lines(rig: &Rig, world: WorldId) -> Vec<String> {
    let key = PaneKey::main(Some(world));
    let pane = rig.snapshot().pane(&key).expect("the pane of the world");
    let held = rig.core.lines(pane, None, 1000).lines.into_iter();
    held.filter(|line| line.kind == LineKind::Game)
        .map(|line| line.text)
        .collect()
}

/// The id and the name of each world of a snapshot of `rig`, in its order.
fn worlds(rig: &Rig) -> Vec<(WorldId, String)> {
    let worlds = rig.snapshot().worlds.into_iter();
    worlds.map(|world| (world.id, world.name)).collect()
}

fn world(id: WorldId, name: &str) -> (WorldId, String) {
    (id, name.to_owned())
}

// The core keeps the state of a world by its id

#[test]
fn a_rename_keeps_the_lines_and_the_current_world() {
    let rig = renamed();
    assert_eq!(
        (worlds(&rig), rig.snapshot().focus, lines(&rig, id(ARIA))),
        (
            vec![world(id(ARIA), CARA)],
            Some(id(ARIA)),
            vec!["hello".to_owned()]
        )
    );
}

#[test]
fn a_rename_that_changes_the_order() {
    let rig = aria_and_bryn();
    list(&rig, vec![listed(BRYN), listed_as(GIL, id(ARIA))]);
    assert_eq!(
        (worlds(&rig), rig.snapshot().focus),
        (
            vec![world(id(BRYN), BRYN), world(id(ARIA), GIL)],
            Some(id(ARIA))
        )
    );
    assert_eq!(
        (lines(&rig, id(ARIA)), lines(&rig, id(BRYN))),
        (vec!["hello".to_owned()], vec!["there".to_owned()])
    );
}

#[test]
fn a_rename_of_another_world_that_changes_the_order() {
    let rig = aria_and_bryn();
    rig.focus(BRYN);
    list(&rig, vec![listed(BRYN), listed_as(GIL, id(ARIA))]);
    assert_eq!(rig.snapshot().focus, Some(id(BRYN)));
}

#[test]
fn a_rename_keeps_the_input_history() {
    let rig = aria();
    assert_eq!(rig.send("look"), Sent::Taken);
    list(&rig, vec![listed_as(CARA, id(ARIA))]);
    assert_eq!(rig.core.history(id(ARIA), None), ["look"]);
}

#[test]
fn an_event_after_a_rename() {
    let rig = renamed();
    line_as(&rig, CARA, &id(ARIA).to_string(), "two");
    assert_eq!(lines(&rig, id(ARIA)), ["hello", "two"]);
}

#[test]
fn a_list_in_the_middle_of_a_rename() {
    let rig = aria_and_bryn();
    rig.list(&[BRYN]);
    list(&rig, vec![listed(BRYN), listed_as(CARA, id(ARIA))]);
    assert_eq!(
        (rig.snapshot().focus, lines(&rig, id(ARIA))),
        (Some(id(BRYN)), vec!["hello".to_owned()])
    );
}

#[test]
fn a_rename_and_an_add_of_the_old_name() {
    let rig = aria();
    let added = other_id(ARIA);
    list(
        &rig,
        vec![listed_as(CARA, id(ARIA)), listed_as(ARIA, added)],
    );
    assert_eq!(
        (worlds(&rig), lines(&rig, id(ARIA)), lines(&rig, added)),
        (
            vec![world(added, ARIA), world(id(ARIA), CARA)],
            vec!["hello".to_owned()],
            vec![]
        )
    );
}

#[test]
fn an_event_with_a_name_that_the_list_does_not_have_yet() {
    let rig = aria();
    line_as(&rig, CARA, &id(ARIA).to_string(), "two");
    assert_eq!(
        (lines(&rig, id(ARIA)), worlds(&rig)),
        (
            vec!["hello".to_owned(), "two".to_owned()],
            vec![world(id(ARIA), ARIA)]
        )
    );
}

#[test]
fn an_event_with_no_id() {
    let rig = aria();
    line_as(&rig, ARIA, "", "two");
    let panes = rig.snapshot().panes.into_iter();
    let texts: Vec<String> = panes
        .flat_map(|pane| rig.core.lines(pane.id, None, 1000).lines)
        .map(|line| line.text)
        .collect();
    assert_eq!(
        (texts, worlds(&rig)),
        (vec!["hello".to_owned()], vec![world(id(ARIA), ARIA)])
    );
}

// A world keeps its state when a Reset gives its name another id

/// The world and the text of each send that goes to the server now.
fn sends(rig: &Rig) -> Vec<(WorldId, String)> {
    let effects = rig.take().0.into_iter();
    effects
        .filter_map(|effect| match effect {
            Effect::Send(send) => Some((send.world().id(), send.text().to_owned())),
            _ => None,
        })
        .collect()
}

/// The move of `alpha/aria` to its id of the other journal, as the first move of a core.
fn first_move() -> WorldMove {
    WorldMove {
        number: 1,
        from: id(ARIA),
        to: other_id(ARIA),
    }
}

#[test]
fn a_restore_with_the_list_first() {
    let rig = aria_and_bryn();
    rig.reset(0);
    list(&rig, vec![listed(BRYN), listed_as(ARIA, other_id(ARIA))]);
    let snapshot = rig.snapshot();
    assert_eq!(
        (worlds(&rig), snapshot.focus, snapshot.moves),
        (
            vec![world(other_id(ARIA), ARIA), world(id(BRYN), BRYN)],
            Some(other_id(ARIA)),
            vec![first_move()]
        )
    );
}

#[test]
fn a_restore_with_events_before_the_list() {
    let rig = aria_and_bryn();
    rig.reset(0);
    line_as(&rig, ARIA, &other_id(ARIA).to_string(), "two");
    list(&rig, vec![listed(BRYN), listed_as(ARIA, other_id(ARIA))]);
    let snapshot = rig.snapshot();
    assert_eq!(
        (worlds(&rig), snapshot.focus, snapshot.moves),
        (
            vec![world(other_id(ARIA), ARIA), world(id(BRYN), BRYN)],
            Some(other_id(ARIA)),
            vec![first_move()]
        )
    );
    assert_eq!(lines(&rig, other_id(ARIA)), ["two"]);
}

/// The reply of a list that the core asked for before the Reset holds the ids of the journal
/// before, and the next list holds the ids of the other journal.
#[test]
fn a_restore_with_a_list_from_before_the_reset() {
    let rig = aria_and_bryn();
    rig.run(Command::ListWorlds);
    rig.reset(0);
    list(&rig, vec![listed(ARIA), listed(BRYN)]);
    list(&rig, vec![listed(BRYN), listed_as(ARIA, other_id(ARIA))]);
    let snapshot = rig.snapshot();
    assert_eq!(
        (worlds(&rig), snapshot.focus, snapshot.moves),
        (
            vec![world(other_id(ARIA), ARIA), world(id(BRYN), BRYN)],
            Some(other_id(ARIA)),
            vec![first_move()]
        )
    );
}

/// The core asked for the first reply after the Reset, so that reply holds the ids of the
/// current journal, and the world of each id that it names is not open after it. A change of the
/// list came before the reply, so the core asks once more. In the next reply, the name has
/// another id, which is a new world: another client removed the world and added it again.
#[test]
fn a_list_from_after_the_reset_that_a_change_of_the_list_follows() {
    let rig = aria_and_bryn();
    rig.reset(0);
    rig.feed(ClientEvent::ListChanges {
        instance_id: "one".to_owned().into(),
        count: 1,
    });
    list(&rig, vec![listed(ARIA), listed(BRYN)]);
    list(&rig, vec![listed(BRYN), listed_as(ARIA, other_id(ARIA))]);
    let snapshot = rig.snapshot();
    assert_eq!(
        (worlds(&rig), snapshot.moves, lines(&rig, other_id(ARIA))),
        (
            vec![world(other_id(ARIA), ARIA), world(id(BRYN), BRYN)],
            vec![],
            Vec::<String>::new()
        )
    );
}

#[test]
fn a_text_after_a_restore_waits_for_the_answer_before_it() {
    let rig = aria();
    let one = rig.sent("one");
    rig.reset(0);
    list(&rig, vec![listed_as(ARIA, other_id(ARIA))]);
    rig.take();
    rig.send("two");
    let before_the_answer = sends(&rig);
    rig.accept(&one);
    assert_eq!(
        (before_the_answer, sends(&rig)),
        (vec![], vec![(other_id(ARIA), "two".to_owned())])
    );
}

#[test]
fn a_returned_text_after_a_restore_names_the_id_of_its_editor() {
    let rig = aria();
    let one = rig.sent("one");
    rig.refuse(&one, "gone");
    rig.reset(0);
    list(&rig, vec![listed_as(ARIA, other_id(ARIA))]);
    let held = Held {
        bound: None,
        world: id(ARIA),
        text: String::new(),
    };
    let back = Returned {
        bound: None,
        world: id(ARIA),
        text: "one".to_owned(),
    };
    assert_eq!(rig.core.take_returned(vec![held]), [back]);
}

#[test]
fn a_reset_that_keeps_the_ids() {
    let rig = aria();
    rig.reset(0);
    list(&rig, vec![listed(ARIA)]);
    let snapshot = rig.snapshot();
    assert_eq!((snapshot.focus, snapshot.moves), (Some(id(ARIA)), vec![]));
}

#[test]
fn another_world_takes_a_name_with_no_reset() {
    let rig = aria();
    list(&rig, vec![listed_as(ARIA, other_id(ARIA))]);
    assert_eq!(
        (
            worlds(&rig),
            lines(&rig, other_id(ARIA)),
            rig.snapshot().moves
        ),
        (vec![world(other_id(ARIA), ARIA)], vec![], vec![])
    );
}

// A command takes the name of a world

#[tokio::test]
async fn the_new_name_after_a_rename() {
    let rig = renamed();
    assert_eq!(rig.send("/world-connect alpha/cara"), Sent::Taken);
    let mut server = rig.serve();
    assert_eq!(
        server.asked().await,
        Asked::Connect(ConnectRequest {
            world_id: id(ARIA).to_string(),
            ..Default::default()
        })
    );
}

#[test]
fn the_old_name_after_a_rename() {
    let rig = renamed();
    rig.send("/world-connect alpha/aria");
    assert_eq!(
        (rig.take().0, rig.alert()),
        (
            vec![],
            Some(notice(Level::Warning, "no world is named alpha/aria"))
        )
    );
}

#[test]
fn an_id_as_the_argument() {
    let rig = aria_and_bryn();
    rig.take();
    rig.send(&format!("/world-switch {}", id(BRYN)));
    let warning = format!("no world is named {}", id(BRYN));
    assert_eq!(
        (rig.snapshot().focus, rig.take().0, rig.alert()),
        (
            Some(id(ARIA)),
            vec![],
            Some(notice(Level::Warning, &warning))
        )
    );
}

// The core reads the list again after an unknown id

/// A core whose first list of the worlds ended. It lists `alpha/aria`, the current world, and
/// `beta/bryn`, and no effect waits.
fn listed_worlds() -> Rig {
    let rig = Rig::new();
    rig.list(&[ARIA, BRYN]);
    rig.take();
    rig
}

/// The client runs `world-connect beta/bryn`, and the server refuses the call with `refusal` and
/// the message `reason`.
fn refuse_connect(rig: &Rig, refusal: Refusal, reason: &str) {
    assert_eq!(rig.send("/world-connect beta/bryn"), Sent::Taken);
    let world = named(BRYN);
    assert_eq!(rig.take().0, [Effect::Connect { world }]);
    rig.port.feed(Input::Control {
        world: id(BRYN),
        result: Err(ControlError::Refused {
            refusal,
            reason: reason.to_owned(),
        }),
    });
}

#[test]
fn a_send_to_a_world_that_another_client_removed() {
    let rig = listed_worlds();
    rig.focus(BRYN);
    let send = rig.sent("hi");
    rig.port.feed(Input::Answer {
        send: send.id(),
        answer: SendAnswer::Refused(ClientError::Refused {
            refusal: Refusal::NotFound,
            message: "unknown world \"beta/bryn\"".to_owned(),
        }),
    });
    let asked = rig.take().0;
    let back = rig.take_returned(&[(BRYN, "")]);
    assert_eq!(
        (back, rig.warnings(), asked),
        (
            vec![(BRYN.to_owned(), "hi".to_owned())],
            vec![NOT_LISTED.to_owned()],
            vec![Effect::ListWorlds]
        )
    );
}

#[test]
fn a_connect_to_a_world_that_another_client_removed() {
    let rig = listed_worlds();
    refuse_connect(&rig, Refusal::NotFound, "unknown world \"beta/bryn\"");
    assert_eq!(
        (rig.warnings(), rig.take().0),
        (vec![NOT_LISTED.to_owned()], vec![Effect::ListWorlds])
    );
}

#[test]
fn a_search_of_a_world_that_another_client_removed() {
    let rig = listed_worlds();
    rig.core
        .search(Some(id(BRYN)), "dragon".to_owned(), SearchKinds::All);
    rig.take();
    rig.port.feed(Input::Searched(Err(CallError {
        refusal: Some(Refusal::NotFound),
        reason: "unknown world \"beta/bryn\"".to_owned(),
    })));
    assert_eq!(
        (rig.warnings(), rig.take().0),
        (vec![NOT_LISTED.to_owned()], vec![Effect::ListWorlds])
    );
}

#[test]
fn a_refusal_with_another_code() {
    let rig = listed_worlds();
    refuse_connect(&rig, Refusal::FailedPrecondition, "the world is gone");
    assert_eq!(
        (rig.warnings(), rig.take().0),
        (vec!["beta/bryn: the world is gone".to_owned()], vec![])
    );
}

/// The first message of the watch of the server `instance`.
fn watch(rig: &Rig, instance: &str) {
    rig.feed(ClientEvent::ListChanges {
        instance_id: instance.to_owned().into(),
        count: 0,
    });
}

/// The count of the lists that the core asked for since the last call.
fn asked_lists(rig: &Rig) -> usize {
    let effects = rig.take().0;
    let lists = effects.iter().filter(|each| **each == Effect::ListWorlds);
    lists.count()
}

/// The core of [`aria_and_bryn`] on a server that stopped. The watch of the next server is back
/// before the event stream.
fn watched_before_the_stream() -> Rig {
    let rig = aria_and_bryn();
    watch(&rig, "one");
    rig.list(&[ARIA, BRYN]);
    rig.lose();
    rig.take();
    watch(&rig, "two");
    rig
}

/// Gives the list of the worlds with the ids of another journal.
fn list_of_the_new_server(rig: &Rig) {
    let new = [ARIA, BRYN].map(|name| listed_as(name, other_id(name)));
    list(rig, new.to_vec());
}

/// The next server has another journal, so each world has another id. Only the Reset tells the
/// core so, and a list before it would give worlds that look new.
#[test]
fn the_watch_of_a_new_server_comes_before_the_reset() {
    let rig = watched_before_the_stream();
    let before = asked_lists(&rig);
    rig.reset(0);
    let after = asked_lists(&rig);
    list_of_the_new_server(&rig);
    assert_eq!(
        (before, after, rig.snapshot().focus, worlds(&rig).len()),
        (0, 1, Some(other_id(ARIA)), 2)
    );
}

#[test]
fn the_watch_of_a_new_server_comes_before_the_resume() {
    let rig = watched_before_the_stream();
    let before = asked_lists(&rig);
    rig.resume();
    assert_eq!((before, asked_lists(&rig)), (0, 1));
}

/// The new server refuses the old id of a world before the Reset comes.
#[test]
fn an_unknown_id_before_the_reset_asks_for_no_list() {
    let rig = aria_and_bryn();
    rig.send("look");
    rig.lose();
    rig.take();
    let recorded = rig.take_recorded();
    let [Effect::RecordTyped { call, .. }] = recorded[..] else {
        panic!("not one record: {recorded:?}");
    };
    rig.port.feed(Input::Typed {
        call,
        result: Err(CallError {
            refusal: Some(Refusal::NotFound),
            reason: "unknown world".to_owned(),
        }),
    });
    let before = asked_lists(&rig);
    rig.reset(0);
    assert_eq!((before, asked_lists(&rig)), (0, 1));
}

/// A list is with the server when the client loses it, and the new server gives the reply
/// before the Reset.
#[test]
fn a_reply_of_the_new_server_before_the_reset() {
    let rig = aria_and_bryn();
    rig.run(Command::ListWorlds);
    rig.lose();
    list_of_the_new_server(&rig);
    let early = rig.snapshot().focus;
    rig.reset(0);
    list_of_the_new_server(&rig);
    assert_eq!(
        (early, rig.snapshot().focus, worlds(&rig).len()),
        (Some(id(ARIA)), Some(other_id(ARIA)), 2)
    );
}

#[test]
fn a_restore_keeps_the_seen_sets() {
    let rig = aria_and_bryn();
    rig.line_in(ARIA, "x", &["chan-public"]);
    rig.reset(0);
    list(&rig, vec![listed(BRYN), listed_as(ARIA, other_id(ARIA))]);
    let sets = rig.core.stream_sets();
    assert!(
        sets.iter()
            .flatten()
            .any(|name| name.as_str() == "chan-public"),
        "{sets:?}"
    );
}
