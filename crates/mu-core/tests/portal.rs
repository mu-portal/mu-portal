//! The scenarios of the world-sessions and event-journal capabilities, run on the engine
//! with the fake game.

use std::sync::Arc;
use std::time::Duration;

use mu_core::world::Backoff;
use mu_core::{
    Command, Envelope, EventKind, Journal, LineBreak, LineBreakError, MemoryJournal, Metadata,
    NewEvent, Origin, Portal, PortalError, Reconnect, ResolvedWorld, Retired, SETTINGS_APPLIED,
    Secret, Seq, Source, WorldIds, WorldName, WorldSetup, WorldState, WorldStatus,
};
use mu_fake_server::{ConnectGate, FakeGame, FakeTransport};

use support::*;

mod support;

const PW: &str = "s3cret-pw";

#[tokio::test(start_paused = true)]
async fn two_characters_on_one_game() {
    let (aria, _) = world("alpha/aria", PW);
    let (ash, _) = world("alpha/ash", PW);
    let portal = started(vec![aria, ash]).await;
    portal.send(&world_name("alpha/aria"), "one").await.unwrap();
    wait_event(&portal, |event| {
        event.world == world_name("alpha/aria") && event.text == "You say, \"one\""
    })
    .await;
    assert!(
        events(&portal)
            .iter()
            .filter(|event| event.world == world_name("alpha/ash"))
            .all(|event| !event.text.contains("one"))
    );
}

#[tokio::test(start_paused = true)]
async fn send_to_unknown_world() {
    let (aria, _) = world("alpha/aria", PW);
    let portal = started(vec![aria]).await;
    let last = portal.journal().last();
    assert_eq!(
        portal.send(&world_name("nowhere/nobody"), "hello").await,
        Err(PortalError::UnknownWorld(world_name("nowhere/nobody")))
    );
    assert_eq!(portal.journal().last(), last);
}

#[tokio::test(start_paused = true)]
async fn send_to_disconnected_world() {
    let (aria, game) = world("alpha/aria", PW);
    let portal = started(vec![aria]).await;
    portal.disconnect(&world_name("alpha/aria")).await.unwrap();
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Disconnected).await;
    let last = portal.journal().last();
    let lines = game.lines().len();
    assert_eq!(
        portal.send(&world_name("alpha/aria"), "hello").await,
        Err(PortalError::NotConnected(world_name("alpha/aria")))
    );
    assert_eq!(portal.journal().last(), last);
    assert_eq!(game.lines().len(), lines);
}

#[tokio::test(start_paused = true)]
async fn send_to_connecting_world() {
    let (transport, _gate) = FakeTransport::new("aria", PW).held();
    let (aria, _) = world_on("alpha/aria", PW, transport);
    let portal = portal(vec![aria], Vec::new());
    portal.connect_at_start().await;
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Connecting).await;
    assert_eq!(
        portal.send(&world_name("alpha/aria"), "hello").await,
        Err(PortalError::NotConnected(world_name("alpha/aria")))
    );
    assert_eq!(portal.journal().last().0, 0);
}

#[tokio::test(start_paused = true)]
async fn empty_send_reaches_game() {
    let (aria, game) = world("alpha/aria", PW);
    let portal = started(vec![aria]).await;
    let seq = portal
        .send(&world_name("alpha/aria"), "")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(game.wait_for_lines(2).await[1], "");
    let event = wait_event(&portal, |event| event.seq == seq).await;
    assert_eq!(
        (event.kind, event.source, event.text.as_str()),
        (EventKind::Input, Source::Player, "")
    );
}

async fn refused_line_break(aria: WorldSetup, game: FakeGame, text: &str, why: LineBreakError) {
    let portal = started(vec![aria]).await;
    let last = portal.journal().last();
    assert_eq!(
        portal.send(&world_name("alpha/aria"), text).await,
        Err(PortalError::LineBreak(why))
    );
    idle(&portal).await;
    assert_eq!(portal.journal().last(), last);
    assert_eq!(game.lines(), [format!("connect aria {PW}")]);
}

#[tokio::test(start_paused = true)]
async fn send_with_lf_is_refused() {
    let (aria, game) = world("alpha/aria", PW);
    refused_line_break(aria, game, "one\ntwo", LineBreakError::NotJoined).await;
}

#[tokio::test(start_paused = true)]
async fn send_with_cr_is_refused() {
    let (aria, game) = world("alpha/aria", PW);
    refused_line_break(aria, game, "one\rtwo", LineBreakError::CarriageReturn).await;
}

#[tokio::test(start_paused = true)]
async fn carriage_return_to_a_world_that_joins() {
    let (aria, game) = world_joining("alpha/aria", PW, "%r");
    refused_line_break(aria, game, "one\r\ntwo", LineBreakError::CarriageReturn).await;
}

#[tokio::test(start_paused = true)]
async fn line_break_that_the_world_joins() {
    let (aria, game) = world_joining("alpha/aria", PW, "|/");
    let portal = started(vec![aria]).await;
    let seq = portal
        .send(&world_name("alpha/aria"), "one\ntwo\n\nthree")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(game.wait_for_lines(2).await[1], "one|/two|/|/three");
    let event = wait_event(&portal, |event| event.seq == seq).await;
    assert_eq!(
        (event.kind, event.source, event.text.as_str()),
        (EventKind::Input, Source::Player, "one|/two|/|/three")
    );
}

#[tokio::test(start_paused = true)]
async fn one_world_drops() {
    let (aria, _) = world("alpha/aria", PW);
    let (bryn, _) = world("beta/bryn", PW);
    let portal = started(vec![aria, bryn]).await;
    portal.disconnect(&world_name("alpha/aria")).await.unwrap();
    wait_event(&portal, |event| {
        event.world == world_name("alpha/aria") && event.kind == EventKind::Disconnected
    })
    .await;
    portal
        .send(&world_name("beta/bryn"), "still here")
        .await
        .unwrap();
    wait_event(&portal, |event| {
        event.world == world_name("beta/bryn") && event.text == "You say, \"still here\""
    })
    .await;
    assert_eq!(
        portal.worlds(),
        [
            (
                world_name("alpha/aria"),
                WorldStatus::of(WorldState::Disconnected)
            ),
            (
                world_name("beta/bryn"),
                WorldStatus::of(WorldState::Connected)
            )
        ]
    );
}

#[tokio::test(start_paused = true)]
async fn world_connects_again() {
    let (aria, _) = world("alpha/aria", PW);
    let portal = started(vec![aria]).await;
    portal.disconnect(&world_name("alpha/aria")).await.unwrap();
    let gone = wait_event(&portal, |event| event.kind == EventKind::Disconnected).await;
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    wait_event(&portal, |event| {
        event.seq > gone.seq && event.kind == EventKind::Connected
    })
    .await;
    wait_event(&portal, |event| {
        event.seq > gone.seq && event.kind == EventKind::Login
    })
    .await;
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Connected).await;
}

#[tokio::test(start_paused = true)]
async fn connect_from_api_has_source_system() {
    let (aria, _) = world("alpha/aria", PW);
    let portal = portal(vec![aria], Vec::new());
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    let event = wait_event(&portal, |event| event.kind == EventKind::Connected).await;
    assert_eq!(event.source, Source::System);
}

#[tokio::test(start_paused = true)]
async fn sources_of_a_session() {
    let (aria, _) = world("alpha/aria", PW);
    let portal = started(vec![aria]).await;
    portal
        .send(&world_name("alpha/aria"), "hello")
        .await
        .unwrap();
    wait_event(&portal, |event| event.text == "You say, \"hello\"").await;
    let source = |kind, text: Option<&str>| {
        events(&portal)
            .into_iter()
            .find(|event| event.kind == kind && text.is_none_or(|text| event.text == text))
            .unwrap()
            .source
    };
    assert_eq!(source(EventKind::Connected, None), Source::System);
    assert_eq!(source(EventKind::Login, None), Source::Credential);
    assert_eq!(source(EventKind::Input, Some("hello")), Source::Player);
    assert_eq!(
        source(EventKind::Line, Some("You say, \"hello\"")),
        Source::Game
    );
}

#[tokio::test(start_paused = true)]
async fn login_event_is_redacted() {
    let (aria, game) = world("alpha/aria", PW);
    let portal = started(vec![aria]).await;
    assert_eq!(game.lines(), [format!("connect aria {PW}")]);
    let login = of_kind(&portal, EventKind::Login);
    assert_eq!(login.len(), 1);
    assert_eq!(login[0].text, "connect aria ****");
    assert!(events(&portal).iter().all(|event| !event.text.contains(PW)));
}

#[tokio::test(start_paused = true)]
async fn typed_password_is_masked() {
    let (aria, game) = world("alpha/aria", PW);
    let portal = started(vec![aria]).await;
    portal
        .send(&world_name("alpha/aria"), "my pw is s3cret-pw")
        .await
        .unwrap();
    wait_event(&portal, |event| event.text == "You say, \"my pw is ****\"").await;
    assert_eq!(game.lines()[1], "my pw is s3cret-pw");
    assert!(
        of_kind(&portal, EventKind::Input)
            .iter()
            .any(|event| event.text == "my pw is ****")
    );
    assert!(events(&portal).iter().all(|event| !event.text.contains(PW)));
}

#[tokio::test(start_paused = true)]
async fn password_with_star_masks_whole_text() {
    let (aria, _) = world("alpha/aria", "a*");
    let portal = started(vec![aria]).await;
    let seq = portal
        .send(&world_name("alpha/aria"), "aa*")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        wait_event(&portal, |event| event.seq == seq).await.text,
        "****"
    );
    wait_event(&portal, |event| {
        event.kind == EventKind::Line && event.text == "****"
    })
    .await;
    assert!(
        events(&portal)
            .iter()
            .all(|event| !event.text.contains("a*"))
    );
}

#[tokio::test(start_paused = true)]
async fn the_game_drops_the_world() {
    let (aria, _) = world("alpha/aria", PW);
    let portal = started(vec![aria]).await;
    portal
        .send(&world_name("alpha/aria"), "@drop")
        .await
        .unwrap();
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Disconnected).await;
    let gone = of_kind(&portal, EventKind::Disconnected);
    assert_eq!((gone.len(), gone[0].source), (1, Source::System));
}

#[tokio::test(start_paused = true)]
async fn failed_write_records_disconnect() {
    let (portal, aria) = broken_world(bare_world(BrokenTransport::refusing_writes())).await;
    assert_eq!(
        portal.send(&aria, "hello").await,
        Err(PortalError::NotConnected(aria.clone()))
    );
    let gone: Vec<String> = of_kind(&portal, EventKind::Disconnected)
        .into_iter()
        .map(|event| event.text)
        .collect();
    assert_eq!(gone, ["the connection failed: broken pipe"]);
    assert_eq!(of_kind(&portal, EventKind::Input), []);
    wait_state(&portal, &aria, WorldState::Disconnected).await;
}

#[tokio::test(start_paused = true)]
async fn stop_disconnects_every_world_and_refuses_connect() {
    let (aria, _) = world("alpha/aria", PW);
    let (bryn, _) = world("beta/bryn", PW);
    let portal = started(vec![aria, bryn]).await;
    portal.stop().await;
    assert_eq!(
        portal.worlds(),
        [
            (
                world_name("alpha/aria"),
                WorldStatus::of(WorldState::Disconnected)
            ),
            (
                world_name("beta/bryn"),
                WorldStatus::of(WorldState::Disconnected)
            )
        ]
    );
    let gone: Vec<(WorldName, Source)> = of_kind(&portal, EventKind::Disconnected)
        .into_iter()
        .map(|event| (event.world, event.source))
        .collect();
    assert_eq!(
        gone,
        [
            (world_name("alpha/aria"), Source::System),
            (world_name("beta/bryn"), Source::System)
        ]
    );
    let last = portal.journal().last();
    let refused = portal.connect(&world_name("alpha/aria")).await;
    assert!(matches!(refused, Err(PortalError::Stopped)), "{refused:?}");
    idle(&portal).await;
    assert_eq!(
        portal.journal().last(),
        last,
        "a connect after the stop records no event"
    );
    assert_eq!(
        portal.worlds()[0],
        (
            world_name("alpha/aria"),
            WorldStatus::of(WorldState::Disconnected)
        )
    );
}

#[tokio::test(start_paused = true)]
async fn login_with_no_secret_is_refused() {
    let transport = FakeTransport::new("aria", PW);
    let game = transport.game();
    let resolved =
        ResolvedWorld::with_default_login(world_name("alpha/aria"), "env:PW".parse().unwrap());
    let portal = portal(
        vec![WorldSetup::new(resolved, None, Arc::new(transport))],
        Vec::new(),
    );
    let refused = portal.connect(&world_name("alpha/aria")).await;
    assert!(
        matches!(&refused, Err(PortalError::NoSecret(world, _)) if *world == world_name("alpha/aria")),
        "{refused:?}"
    );
    idle(&portal).await;
    assert_eq!(
        portal.worlds()[0],
        (
            world_name("alpha/aria"),
            WorldStatus::of(WorldState::Disconnected)
        )
    );
    assert!(game.lines().is_empty(), "{:?}", game.lines());
}

/// Returns after the session of `world` handled each request sent before it. While the connect
/// of `world` is held, a send gets `NotConnected`.
async fn queue_barrier(portal: &Portal, world: &WorldName) {
    assert_eq!(
        portal.send(world, "barrier").await,
        Err(PortalError::NotConnected(world.clone()))
    );
}

/// A world on a held connect, with a portal that connected it.
async fn world_in_held_connect() -> (Portal, ConnectGate) {
    let (transport, gate) = FakeTransport::new("aria", PW).held();
    let (aria, _) = world_on("alpha/aria", PW, transport);
    let portal = portal(vec![aria], Vec::new());
    portal.connect_at_start().await;
    (portal, gate)
}

fn has_text(portal: &Portal, text: &str) -> bool {
    events(portal).iter().any(|event| event.text == text)
}

#[tokio::test(start_paused = true)]
async fn wait_covers_game_echo() {
    let (aria, _) = world("alpha/aria", PW);
    let portal = started(vec![aria]).await;
    as_task(async move {
        portal.send(&world_name("alpha/aria"), "one").await.unwrap();
        idle(&portal).await;
        assert!(has_text(&portal, "You say, \"one\""));
    })
    .await;
}

#[tokio::test(start_paused = true)]
async fn wait_adds_nothing() {
    let (aria, game) = world("alpha/aria", PW);
    let portal = started(vec![aria]).await;
    let last = portal.journal().last();
    let lines = game.lines();
    idle(&portal).await;
    assert_eq!(portal.journal().last(), last);
    assert_eq!(game.lines(), lines);
}

#[tokio::test(start_paused = true)]
async fn wait_on_world_that_is_down() {
    let (aria, _) = world("alpha/aria", PW);
    let portal = portal(vec![aria], Vec::new());
    idle(&portal).await;
    assert_eq!(events(&portal), []);
}

#[tokio::test(start_paused = true)]
async fn wait_outlasts_connect() {
    let (portal, gate) = world_in_held_connect().await;
    let aria = world_name("alpha/aria");
    let (waited, ()) = tokio::join!(try_idle(&portal), async {
        queue_barrier(&portal, &aria).await;
        gate.open();
    });
    assert_eq!(waited, Ok(()));
    assert!(has_text(&portal, "Welcome, aria."));
}

#[tokio::test(start_paused = true)]
async fn wait_survives_drop() {
    let (aria, _) = world("alpha/aria", PW);
    let portal = started(vec![aria]).await;
    let aria = world_name("alpha/aria");
    let (sent, waited) = tokio::join!(portal.send(&aria, "@drop"), try_idle(&portal));
    assert!(sent.is_ok());
    assert_eq!(waited, Ok(()));
    let gone = of_kind(&portal, EventKind::Disconnected);
    assert_eq!(gone.len(), 1);
    assert_eq!(gone[0].world, aria);
}

#[tokio::test(start_paused = true)]
async fn wait_survives_failed_connect() {
    let (portal, gate) = world_in_held_connect().await;
    let aria = world_name("alpha/aria");
    let (waited, ()) = tokio::join!(try_idle(&portal), async {
        queue_barrier(&portal, &aria).await;
        drop(gate);
    });
    assert_eq!(waited, Ok(()));
    let gone = of_kind(&portal, EventKind::Disconnected);
    assert_eq!(gone.len(), 1);
    assert_eq!(gone[0].world, aria);
    assert_eq!(gone[0].text, "the connect failed: the connect gate closed");
}

#[tokio::test(start_paused = true)]
async fn wait_survives_failed_mark_write() {
    let (portal, aria) = broken_world(bare_world(BrokenTransport::refusing_writes())).await;
    assert_eq!(try_idle(&portal).await, Ok(()));
    let gone = of_kind(&portal, EventKind::Disconnected);
    assert_eq!(gone.len(), 1);
    assert_eq!(gone[0].world, aria);
}

#[tokio::test(start_paused = true)]
async fn two_waits_on_one_world() {
    let (aria, _) = world("alpha/aria", PW);
    let connected = started(vec![aria]).await;
    let (first, second) = tokio::join!(try_idle(&connected), try_idle(&connected));
    assert_eq!((first, second), (Ok(()), Ok(())));

    let (held, gate) = world_in_held_connect().await;
    let aria = world_name("alpha/aria");
    let (first, second, ()) = tokio::join!(try_idle(&held), try_idle(&held), async {
        queue_barrier(&held, &aria).await;
        gate.open();
    });
    assert_eq!((first, second), (Ok(()), Ok(())));
    assert!(has_text(&held, "Welcome, aria."));
}

#[tokio::test(start_paused = true)]
async fn wait_on_journal_with_events_at_start() {
    let journal = Arc::new(MemoryJournal::new(mu_core::journal::DEFAULT_CAPACITY).unwrap());
    journal
        .append(&NewEvent {
            world: world_name("alpha/aria"),
            kind: EventKind::Custom,
            source: Source::Script,
            text: "early".to_owned(),
            depth: 0,
            metadata: mu_core::Metadata::default(),
            streams: mu_config::stream::Streams::main(),
            ways: mu_config::Ways::NONE,
        })
        .unwrap();
    let (aria, _) = world("alpha/aria", PW);
    let portal = Portal::start(journal, vec![aria], vec![on(|_| Vec::new())]);
    assert_eq!(try_idle(&portal).await, Ok(()));
}

// A change of the worlds while the engine runs.

/// `alpha/aria` on `transport`, with reconnect on and the line break `line_break`.
fn reconnecting(transport: FakeTransport, line_break: Option<&str>) -> (WorldSetup, FakeGame) {
    let reconnect = Reconnect::Backoff(Backoff::new(1, 60, 0).unwrap());
    aria_setup(transport, line_break, reconnect)
}

/// `alpha/aria` on `transport`, with `reconnect` and the line break `line_break`.
fn aria_setup(
    transport: FakeTransport,
    line_break: Option<&str>,
    reconnect: Reconnect,
) -> (WorldSetup, FakeGame) {
    let game = transport.game();
    let world = ResolvedWorld {
        autoconnect: true,
        reconnect,
        line_break: line_break.map(|text| LineBreak::new(text).unwrap()),
        ..ResolvedWorld::with_default_login(world_name("alpha/aria"), "env:PW".parse().unwrap())
    };
    let password = Some(Secret::new(PW.to_owned()));
    (WorldSetup::new(world, password, Arc::new(transport)), game)
}

fn fresh() -> FakeTransport {
    FakeTransport::new("aria", PW)
}

/// Waits until the session of `alpha/aria` ends, which it does after it left the list.
async fn gone(portal: &Portal) {
    let Ok(mut status) = portal.state(&world_name("alpha/aria")) else {
        return;
    };
    tokio::time::timeout(BOUND, async { while status.changed().await.is_ok() {} })
        .await
        .expect("the world never left");
}

#[tokio::test(start_paused = true)]
async fn a_changed_connected_world_stays() {
    let (aria, old) = reconnecting(fresh(), None);
    let (changed, new) = reconnecting(fresh(), None);
    let portal = started(vec![aria]).await;
    portal.replace(changed).unwrap();
    portal.send(&world_name("alpha/aria"), "one").await.unwrap();
    idle(&portal).await;
    let open = (old.lines().last().cloned(), new.lines());
    portal.disconnect(&world_name("alpha/aria")).await.unwrap();
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    let lines = tokio::time::timeout(BOUND, new.wait_for_lines(1))
        .await
        .expect("the new game got no login");
    assert_eq!(
        (open, lines),
        (
            (Some("one".to_owned()), Vec::<String>::new()),
            vec![format!("connect aria {PW}")]
        )
    );
}

#[tokio::test(start_paused = true)]
async fn a_reconnect_takes_the_new_setup() {
    let (aria, _) = reconnecting(fresh(), None);
    let (changed, new) = reconnecting(fresh(), None);
    let portal = started(vec![aria]).await;
    portal.replace(changed).unwrap();
    portal
        .send(&world_name("alpha/aria"), "@drop")
        .await
        .unwrap();
    let lines = tokio::time::timeout(BOUND, new.wait_for_lines(1))
        .await
        .expect("the new game got no login");
    assert_eq!(lines, [format!("connect aria {PW}")]);
}

#[tokio::test(start_paused = true)]
async fn a_drop_takes_the_new_reconnect_setting() {
    let (aria, _) = reconnecting(fresh(), None);
    let (changed, new) = aria_setup(fresh(), None, Reconnect::Off);
    let portal = started(vec![aria]).await;
    portal.replace(changed).unwrap();
    portal
        .send(&world_name("alpha/aria"), "@drop")
        .await
        .unwrap();
    idle(&portal).await;
    let state = portal
        .state(&world_name("alpha/aria"))
        .unwrap()
        .borrow()
        .state;
    assert_eq!(
        (state, new.lines()),
        (WorldState::Disconnected, Vec::<String>::new())
    );
}

#[tokio::test(start_paused = true)]
async fn the_line_break_follows_the_session() {
    let (aria, _) = reconnecting(fresh(), Some("%r"));
    let (changed, _) = reconnecting(fresh(), Some("%n"));
    let portal = started(vec![aria]).await;
    let line_break = |portal: &Portal| {
        portal
            .line_break(&world_name("alpha/aria"))
            .map(|line_break| line_break.as_str().to_owned())
    };
    portal.replace(changed).unwrap();
    idle(&portal).await;
    let open = line_break(&portal);
    portal.disconnect(&world_name("alpha/aria")).await.unwrap();
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Connected).await;
    assert_eq!(
        (open, line_break(&portal)),
        (Some("%n".to_owned()), Some("%n".to_owned()))
    );
}

#[tokio::test(start_paused = true)]
async fn a_new_login_waits_for_the_next_connect() {
    let (aria, game) = reconnecting(fresh(), None);
    let portal = started(vec![aria]).await;
    let secret = || "env:PW".parse().unwrap();
    // The login name of the changed world is `ann`.
    let world = ResolvedWorld {
        autoconnect: true,
        reconnect: Reconnect::Backoff(Backoff::new(1, 60, 0).unwrap()),
        login: ResolvedWorld::with_default_login(world_name("alpha/ann"), secret()).login,
        ..ResolvedWorld::with_default_login(world_name("alpha/aria"), secret())
    };
    let password = Some(Secret::new(PW.to_owned()));
    let changed = WorldSetup::new(world, password, Arc::new(fresh()));
    portal.replace(changed).unwrap();
    let envelope = Envelope {
        command: Command::Login {
            world: world_name("alpha/aria"),
        },
        origin: Origin::Player,
        depth: 0,
    };
    portal.submit(envelope).await.unwrap();
    idle(&portal).await;
    assert_eq!(
        (
            game.lines().last().cloned(),
            has_text(&portal, SETTINGS_APPLIED)
        ),
        (Some(format!("connect aria {PW}")), false)
    );
}

#[tokio::test(start_paused = true)]
async fn a_removed_world_does_not_reconnect() {
    let (aria, game) = reconnecting(fresh(), None);
    let portal = started(vec![aria]).await;
    let retired = portal.retire(&world_name("alpha/aria")).await;
    portal
        .send(&world_name("alpha/aria"), "@drop")
        .await
        .unwrap();
    gone(&portal).await;
    assert_eq!(
        (retired, portal.worlds(), game.lines()),
        (
            Ok(Retired::Stays),
            vec![],
            vec![format!("connect aria {PW}"), "@drop".to_owned()]
        )
    );
}

#[tokio::test(start_paused = true)]
async fn a_removed_waiting_world_leaves() {
    let (aria, _) = reconnecting(fresh(), None);
    let portal = started(vec![aria]).await;
    portal
        .send(&world_name("alpha/aria"), "@drop")
        .await
        .unwrap();
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Reconnecting).await;
    assert_eq!(
        (
            portal.retire(&world_name("alpha/aria")).await,
            portal.worlds()
        ),
        (Ok(Retired::Left), vec![])
    );
}

#[tokio::test(start_paused = true)]
async fn a_removed_connecting_world_leaves() {
    let (transport, held) = fresh().held();
    let (aria, game) = reconnecting(transport, None);
    let portal = portal(vec![aria], Vec::new());
    portal.connect_at_start().await;
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Connecting).await;
    let retired = portal.retire(&world_name("alpha/aria")).await;
    held.open();
    idle(&portal).await;
    assert_eq!(
        (retired, portal.worlds(), game.say("anyone?")),
        (Ok(Retired::Left), vec![], false)
    );
}

#[tokio::test(start_paused = true)]
async fn a_world_that_comes_back_keeps_one_session() {
    let (aria, _) = reconnecting(fresh(), None);
    let (back, new) = reconnecting(fresh(), None);
    let portal = started(vec![aria]).await;
    portal.retire(&world_name("alpha/aria")).await.unwrap();
    portal.add(back).await.unwrap();
    portal.disconnect(&world_name("alpha/aria")).await.unwrap();
    idle(&portal).await;
    assert_eq!(
        (portal.worlds(), new.lines()),
        (
            vec![(
                world_name("alpha/aria"),
                WorldStatus::of(WorldState::Disconnected)
            )],
            Vec::<String>::new()
        )
    );
}

#[tokio::test(start_paused = true)]
async fn a_removed_disconnected_world_is_unknown() {
    let (aria, _) = reconnecting(fresh(), None);
    let portal = portal(vec![aria], Vec::new());
    let retired = portal.retire(&world_name("alpha/aria")).await;
    assert_eq!(
        (
            retired,
            portal.worlds(),
            portal.connect(&world_name("alpha/aria")).await
        ),
        (
            Ok(Retired::Left),
            vec![],
            Err(PortalError::UnknownWorld(world_name("alpha/aria")))
        )
    );
}

// A journal that fails.

/// The seq and the text of each line of `world` that the game sent.
fn game_lines(journal: &FlakyJournal, world: &str) -> Vec<(u64, String)> {
    journal
        .events()
        .into_iter()
        .filter(|event| event.world == world_name(world) && event.kind == EventKind::Line)
        .map(|event| (event.seq.0, event.text))
        .collect()
}

/// Moves the paused clock forward by `time`, and lets each task that is due run.
async fn pass(time: Duration) {
    tokio::time::advance(time).await;
    for _ in 0..50 {
        tokio::task::yield_now().await;
    }
}

fn state_of(portal: &Portal, world: &str) -> WorldState {
    let world = world_name(world);
    portal
        .worlds()
        .into_iter()
        .find(|(name, _)| *name == world)
        .unwrap()
        .1
        .state
}

#[tokio::test(start_paused = true)]
async fn the_journal_recovers_during_the_wait() {
    let journal = FlakyJournal::new();
    let (aria, game) = world("alpha/aria", PW);
    let portal = started_on(journal.clone(), vec![aria]).await;
    journal.fail_next(3);
    game.say("one");
    game.say("two");
    wait_event(&portal, |event| event.text == "two").await;
    let lines = game_lines(&journal, "alpha/aria");
    let seqs: Vec<u64> = lines.iter().map(|(seq, _)| *seq).collect();
    let texts: Vec<&str> = lines.iter().map(|(_, text)| text.as_str()).collect();
    assert_eq!(&texts[1..], ["one", "two"], "{lines:?}");
    assert_eq!(seqs[2], seqs[1] + 1);
    assert_eq!(state_of(&portal, "alpha/aria"), WorldState::Connected);
}

#[tokio::test(start_paused = true)]
async fn the_journal_recovers_on_the_last_try() {
    let journal = FlakyJournal::new();
    let (aria, game) = world("alpha/aria", PW);
    let portal = started_on(journal.clone(), vec![aria]).await;
    journal.fail_next(8);
    game.say("one");
    wait_event(&portal, |event| event.text == "one").await;
    let tries: Vec<Try> = journal
        .tries()
        .into_iter()
        .filter(|attempt| attempt.text == "one")
        .collect();
    assert_eq!(tries.len(), 9);
    assert!(tries[..8].iter().all(|attempt| !attempt.worked));
    assert!(tries[8].worked);
    assert_eq!(tries[8].at - tries[0].at, Duration::from_millis(22_700));
    assert_eq!(state_of(&portal, "alpha/aria"), WorldState::Connected);
}

#[tokio::test(start_paused = true)]
async fn other_worlds_go_on_during_a_wait() {
    let journal = FlakyJournal::new();
    let (aria, aria_game) = world("alpha/aria", PW);
    let (bryn, bryn_game) = world("beta/bryn", PW);
    let portal = started_on(journal.clone(), vec![aria, bryn]).await;
    journal.fail_world(&world_name("alpha/aria"));
    let start = tokio::time::Instant::now();
    aria_game.say("one");
    bryn_game.say("two");
    // Yields let the tasks run, and the clock stays where it is.
    for _ in 0..100 {
        tokio::task::yield_now().await;
    }
    assert!(start.elapsed() < Duration::from_millis(100));
    let texts: Vec<String> = journal
        .events()
        .into_iter()
        .map(|event| event.text)
        .collect();
    assert!(texts.contains(&"two".to_owned()), "{texts:?}");
    assert!(!texts.contains(&"one".to_owned()), "{texts:?}");
    assert_eq!(state_of(&portal, "alpha/aria"), WorldState::Connected);
}

/// A world with a reconnect policy whose journal failed for 30 seconds, and its log.
async fn halted_world() -> (
    Arc<FlakyJournal>,
    Portal,
    Logs,
    tracing::subscriber::DefaultGuard,
) {
    let (logs, guard) = capture_logs();
    let journal = FlakyJournal::new();
    let (aria, game) = reconnecting(FakeTransport::new("aria", PW), None);
    let portal = started_on(journal.clone(), vec![aria]).await;
    journal.fail_after(0);
    game.say("one");
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Disconnected).await;
    (journal, portal, logs, guard)
}

#[tokio::test(start_paused = true)]
async fn the_journal_fails_for_30_seconds() {
    let (journal, portal, logs, _guard) = halted_world().await;
    // The halt is an error. The warning of the first failed try also names the world and the cause.
    let text = logs.text();
    let errors: Vec<&str> = text.lines().filter(|line| line.contains("ERROR")).collect();
    assert_eq!(errors.len(), 1, "{text}");
    assert!(errors[0].contains("so the world disconnected"), "{text}");
    assert!(errors[0].contains("alpha/aria"), "{text}");
    assert!(errors[0].contains("the disk is full"), "{text}");
    assert!(errors[0].contains("9 tries over 22.7 seconds"), "{text}");
    // One warning for the first failed try, and one for the disconnect that the journal dropped.
    let warnings: Vec<&str> = text.lines().filter(|line| line.contains("WARN")).collect();
    assert_eq!(warnings.len(), 2, "{text}");
    assert!(warnings[0].contains("failed to record an event"), "{text}");
    assert!(
        warnings[1].contains("dropped the disconnected event"),
        "{text}"
    );
    // The world does not connect again by itself, with its reconnect policy.
    let tries = journal.tries().len();
    pass(Duration::from_secs(60)).await;
    assert_eq!(journal.tries().len(), tries);
    assert_eq!(state_of(&portal, "alpha/aria"), WorldState::Disconnected);
}

#[tokio::test(start_paused = true)]
async fn a_connect_after_the_journal_recovers() {
    let (journal, portal, _logs, _guard) = halted_world().await;
    journal.heal();
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Connected).await;
    let connected = journal
        .events()
        .into_iter()
        .filter(|event| event.kind == EventKind::Connected)
        .count();
    assert_eq!(connected, 2);
}

#[tokio::test(start_paused = true)]
async fn a_retried_line_stays_masked() {
    let journal = FlakyJournal::new();
    let (aria, game) = world("alpha/aria", PW);
    let portal = started_on(journal.clone(), vec![aria]).await;
    journal.fail_next(2);
    game.say(&format!("the password is {PW}"));
    wait_event(&portal, |event| event.text == "the password is ****").await;
    let tries = journal.tries();
    assert!(tries.iter().all(|attempt| !attempt.text.contains(PW)));
    let masked = tries
        .iter()
        .filter(|attempt| attempt.text == "the password is ****")
        .count();
    assert_eq!(masked, 3);
}

#[tokio::test(start_paused = true)]
async fn a_halt_drops_the_rest_of_the_read() {
    let journal = FlakyJournal::new();
    // The connect records one event. The first line of the read then fails 9 times, which is each
    // try of its retry, and then the journal works again.
    journal.fail_window(1, 9);
    let transport = BrokenTransport::after_writes(0, b"one\r\ntwo\r\n");
    let portal = Portal::start(journal.clone(), vec![bare_world(transport)], Vec::new());
    portal.connect_at_start().await;
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Disconnected).await;
    pass(Duration::from_secs(60)).await;
    let texts: Vec<String> = journal
        .events()
        .into_iter()
        .map(|event| event.text)
        .collect();
    // The halt tries once to record the disconnect, and the journal works again by then.
    assert_eq!(texts, ["connected", "the journal failed"]);
}

#[tokio::test(start_paused = true)]
async fn server_handlers_wait_after_a_failed_read() {
    let journal = FlakyJournal::new();
    journal.fail_reads(2);
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let handler = {
        let seen = Arc::clone(&seen);
        on(move |event| {
            seen.lock().unwrap().push(event.text.clone());
            Vec::new()
        })
    };
    let _portal = Portal::start(journal.clone(), Vec::new(), vec![handler]);
    let settle = || async {
        for _ in 0..50 {
            tokio::task::yield_now().await;
        }
    };
    settle().await;
    // The open at the start failed, and so did the first try of the task. Now it waits.
    assert_eq!(journal.opens(), 2);
    tokio::time::advance(Duration::from_millis(99)).await;
    settle().await;
    assert_eq!(journal.opens(), 2);
    tokio::time::advance(Duration::from_millis(1)).await;
    settle().await;
    assert_eq!(journal.opens(), 3);
    journal
        .append(&NewEvent {
            world: world_name("alpha/aria"),
            kind: EventKind::Custom,
            source: Source::Script,
            text: "late".to_owned(),
            depth: 0,
            metadata: mu_core::Metadata::default(),
            streams: mu_config::stream::Streams::main(),
            ways: mu_config::Ways::NONE,
        })
        .unwrap();
    settle().await;
    assert_eq!(*seen.lock().unwrap(), ["late"]);
}

#[tokio::test(start_paused = true)]
async fn a_halt_records_the_disconnect_when_the_journal_works_again() {
    let journal = FlakyJournal::new();
    let (aria, game) = world("alpha/aria", PW);
    let portal = started_on(journal.clone(), vec![aria]).await;
    journal.fail_next(9);
    game.say("one");
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Disconnected).await;
    let events = journal.events();
    assert!(events.iter().all(|event| event.text != "one"));
    let last = events.last().unwrap();
    assert_eq!(
        (last.kind, last.world.clone()),
        (EventKind::Disconnected, world_name("alpha/aria"))
    );
}

#[tokio::test(start_paused = true)]
async fn a_journal_failure_names_its_cause_once() {
    let journal = FlakyJournal::new();
    let (aria, _game) = world("alpha/aria", PW);
    let portal = started_on(journal.clone(), vec![aria]).await;
    journal.fail_reads(1);
    let error = portal.subscribe(Seq(1)).unwrap_err();
    assert_eq!(error, PortalError::Journal("the disk is full".to_owned()));
    assert_eq!(error.to_string(), "the journal failed: the disk is full");
}

#[tokio::test(start_paused = true)]
async fn a_halted_send_says_that_the_line_was_sent() {
    let journal = FlakyJournal::new();
    let (aria, game) = world("alpha/aria", PW);
    let portal = started_on(journal.clone(), vec![aria]).await;
    journal.fail_after(0);
    let error = portal
        .send(&world_name("alpha/aria"), "hello")
        .await
        .unwrap_err();
    assert_eq!(
        error,
        PortalError::SentNotRecorded("the disk is full".to_owned())
    );
    assert!(error.to_string().contains("went to the game"), "{error}");
    let sent = game.lines().iter().filter(|line| *line == "hello").count();
    assert_eq!(sent, 1);
}

#[tokio::test(start_paused = true)]
async fn server_handlers_log_a_failed_open() {
    let (logs, _guard) = capture_logs();
    let journal = FlakyJournal::new();
    journal.fail_reads(2);
    let _portal = Portal::start(journal.clone(), Vec::new(), vec![on(|_| Vec::new())]);
    pass(Duration::from_millis(100)).await;
    let text = logs.text();
    assert_eq!(text.matches("cannot open the journal").count(), 1, "{text}");
    assert!(text.contains("the disk is full"), "{text}");
}

#[tokio::test(start_paused = true)]
async fn a_listed_world_has_an_id() {
    let journal: Arc<dyn Journal> = Arc::new(MemoryJournal::new(64).unwrap());
    let (aria, _) = world("alpha/aria", PW);
    let (bryn, _) = world("beta/bryn", PW);
    let portal = Portal::start(Arc::clone(&journal), vec![aria, bryn], Vec::new());
    let aria = portal.ids().get(&world_name("alpha/aria")).unwrap();
    let bryn = portal.ids().get(&world_name("beta/bryn")).unwrap();
    assert_ne!(aria, bryn);
    assert_eq!(aria.to_string().len(), 26);
    // The journal holds the two ids before the first event of a world.
    assert_eq!(journal.last(), Seq(0));
    assert_eq!(
        journal.worlds().unwrap(),
        [
            (aria, world_name("alpha/aria")),
            (bryn, world_name("beta/bryn"))
        ]
        .into()
    );
    assert_eq!(portal.ids().get(&world_name("gamma/gil")), None);
}

#[tokio::test(start_paused = true)]
async fn a_journal_that_fails_at_an_add_of_the_engine() {
    let journal = FlakyJournal::new();
    let (aria, _) = world("alpha/aria", PW);
    let portal = started_on(journal.clone(), vec![aria]).await;
    journal.fail_id_of(&world_name("beta/bryn"));
    let changes = *portal.list_changes().borrow();
    let (bryn, _) = world("beta/bryn", PW);
    let error = portal.add(bryn).await.unwrap_err();
    assert!(matches!(error, PortalError::Journal(_)), "{error}");
    let listed: Vec<WorldName> = portal.worlds().into_iter().map(|(name, _)| name).collect();
    assert_eq!(listed, [world_name("alpha/aria")]);
    assert_eq!(portal.ids().get(&world_name("beta/bryn")), None);
    assert_eq!(*portal.list_changes().borrow(), changes);
}

#[tokio::test(start_paused = true)]
async fn the_list_gives_each_world_with_its_id() {
    let journal = FlakyJournal::new();
    let (aria, _) = world("alpha/aria", PW);
    let (bryn, _) = world("beta/bryn", PW);
    let portal = started_on(journal.clone(), vec![aria, bryn]).await;
    let ids: Vec<(WorldName, Option<mu_core::Ulid>)> = portal
        .listed()
        .into_iter()
        .map(|(name, id, _)| (name, id))
        .collect();
    let stored = |name: &str| journal.world_id(&world_name(name)).ok();
    assert_eq!(
        ids,
        [
            (world_name("alpha/aria"), stored("alpha/aria")),
            (world_name("beta/bryn"), stored("beta/bryn")),
        ]
    );
    assert!(ids.iter().all(|(_, id)| id.is_some()));
}

#[tokio::test(start_paused = true)]
async fn one_world_of_two_with_no_id() {
    let journal = FlakyJournal::new();
    journal.fail_id_of(&world_name("beta/bryn"));
    let (logs, _guard) = capture_logs();
    let (aria, _) = world("alpha/aria", PW);
    let (bryn, _) = world("beta/bryn", PW);
    let portal = started_on(journal.clone(), vec![aria, bryn]).await;
    let listed: Vec<WorldName> = portal.worlds().into_iter().map(|(name, _)| name).collect();
    assert_eq!(listed, [world_name("alpha/aria")]);
    let logs = logs.text();
    let errors: Vec<&str> = logs
        .lines()
        .filter(|line| line.contains("ERROR") && line.contains("has no id"))
        .collect();
    assert_eq!(errors.len(), 1, "{logs}");
    assert!(errors[0].contains("beta/bryn"), "{logs}");
}

#[tokio::test(start_paused = true)]
async fn a_cell_of_another_name_is_not_used() {
    let ids = Arc::new(WorldIds::new(Arc::new(
        MemoryJournal::new(mu_core::journal::DEFAULT_CAPACITY).unwrap(),
    )));
    let bryn = ids.cell(&world_name("beta/bryn")).unwrap();
    let (aria, _game) = world("alpha/aria", PW);
    let portal = Portal::start_with_ids(
        Arc::clone(&ids),
        vec![aria.with_id(Arc::clone(&bryn))],
        Vec::new(),
        Arc::new(()),
        false,
    );
    let id = portal.ids().get(&world_name("alpha/aria")).unwrap();
    assert_ne!(id, bryn.get());
    assert_eq!(
        ids.journal().world_id(&world_name("alpha/aria")).unwrap(),
        id
    );
}

/// The rule `said`, which gives each echo of a sent line the stream `stream`.
fn said(stream: &str) -> String {
    format!("[rules.said]\npattern = '^You say'\nstream = '{stream}'")
}

/// Sends `text`, and gives the streams of each line of the game that has `You say`.
async fn say(portal: &Portal, text: &str) -> Vec<String> {
    portal.send(&world_name("alpha/aria"), text).await.unwrap();
    let echo = format!("You say, \"{text}\"");
    wait_event(portal, |event| event.text == echo).await;
    said_streams(portal)
}

fn said_streams(portal: &Portal) -> Vec<String> {
    events(portal)
        .iter()
        .filter(|event| event.text.starts_with("You say"))
        .map(|event| event.streams.to_string())
        .collect()
}

#[tokio::test(start_paused = true)]
async fn a_journal_that_fails_in_the_pass_of_a_start() {
    let journal = FlakyJournal::new();
    let start = async |stream: &str| {
        let (aria, game) = world_with_rules("alpha/aria", PW, &said(stream));
        let journal = Arc::clone(&journal) as Arc<dyn Journal>;
        (started_on(journal, vec![aria]).await, game)
    };
    let (portal, _game) = start("old").await;
    assert_eq!(say(&portal, "one").await, ["old"]);
    drop(portal);
    journal.fail_next_change();
    let (portal, _game) = start("new").await;
    assert_eq!(say(&portal, "two").await, ["old", "new"]);
    drop(portal);
    // The journal must not take the rules of the first start for the ones of the line `two`.
    let (portal, _game) = start("old").await;
    assert_eq!(portal.settle_streams().await, []);
    assert_eq!(said_streams(&portal), ["old", "old"]);
}

#[tokio::test(start_paused = true)]
async fn a_journal_that_fails_in_a_pass_keeps_the_old_rules() {
    let journal = FlakyJournal::new();
    let (aria, _game) = world_with_rules("alpha/aria", PW, &said("old"));
    let portal = started_on(Arc::clone(&journal) as Arc<dyn Journal>, vec![aria]).await;
    assert_eq!(say(&portal, "one").await, ["old"]);
    journal.fail_next_change();
    let (changed, _) = world_with_rules("alpha/aria", PW, &said("new"));
    portal.replace(changed).unwrap();
    let failed = portal.settle_streams().await;
    assert_eq!(failed.len(), 1);
    assert_eq!(failed[0].0, world_name("alpha/aria"));
    assert!(failed[0].1.contains("the disk is full"), "{}", failed[0].1);
    assert_eq!(say(&portal, "two").await, ["old", "old"]);
    assert_eq!(portal.settle_streams().await, []);
    assert_eq!(said_streams(&portal), ["new", "new"]);
    assert_eq!(say(&portal, "three").await, ["new", "new", "new"]);
}

/// A pass that fails after a restore has no reload that waits for it, so the next reload must try
/// again.
#[tokio::test(start_paused = true)]
async fn a_journal_that_fails_in_the_pass_after_a_restore() {
    let journal = FlakyJournal::new();
    let line = NewEvent {
        world: world_name("alpha/aria"),
        kind: EventKind::Line,
        source: Source::Game,
        text: "You say, \"one\"".to_owned(),
        depth: 0,
        streams: mu_config::stream::Streams::main(),
        metadata: Metadata::default(),
        ways: mu_config::Ways::NONE,
    };
    journal.append(&line).unwrap();
    let (aria, _game) = world_with_rules("alpha/aria", PW, &said("new"));
    let journal_of = Arc::clone(&journal) as Arc<dyn Journal>;
    let portal = Portal::start_held(journal_of, vec![aria], Vec::new());
    // The answer comes from the session, so the session runs before the hold ends.
    assert_eq!(portal.settle_streams().await, []);
    journal.fail_next_change();
    portal.release(portal.take_restore().unwrap()).await;
    assert_eq!(said_streams(&portal), ["main"]);
    assert_eq!(portal.settle_streams().await, []);
    assert_eq!(said_streams(&portal), ["new"]);
}

#[tokio::test(start_paused = true)]
async fn a_journal_that_names_the_rules_again_keeps_the_streams() {
    let journal = FlakyJournal::new();
    let (aria, _game) = world_with_rules("alpha/aria", PW, &said("old"));
    let portal = started_on(Arc::clone(&journal) as Arc<dyn Journal>, vec![aria]).await;
    assert_eq!(say(&portal, "one").await, ["old"]);
    let version = *journal.stream_versions().subscribe().borrow();
    journal.fail_rules(2);
    assert_eq!(portal.settle_streams().await.len(), 1);
    assert_eq!(portal.settle_streams().await, []);
    assert_eq!(say(&portal, "two").await, ["old", "old"]);
    assert_eq!(*journal.stream_versions().subscribe().borrow(), version);
}
