//! The scenarios of the world-connection capability that run on the engine with a paused clock.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures::future::BoxFuture;
use mu_core::connection::Quiet;
use mu_core::rules::Rules;
use mu_core::telnet::{IAC, MARK, NOP, WILL, opt};
use mu_core::transport::Refused;
use mu_core::world::{
    ConfigError, Entry, Hidden, Layer, LayerFields, LayerKey, LayerOrigin, LayerSource, Trust,
    parse_toml, resolve,
};
use mu_core::{
    AntiIdle, AntiIdleMode, Backoff, ByteStream, Command, EnvSecretStore, Envelope, Event,
    EventKind, Journal, Keepalive, LineBreak, MemoryJournal, Metadata, NewEvent, Portal,
    PortalError, QuitPattern, Reconnect, ResolvedWorld, Secret, SecretError, SecretRef,
    SecretSource, SecretStore, Source, Transport, WorldName, WorldSetup, WorldState,
};
use mu_fake_server::{Script, ScriptedGame};
use tokio::sync::{Notify, watch};
use tokio::time::Instant;

use support::*;

mod support;

const PW: &str = "s3cret-pw";

/// The login line of `alpha/aria` with the default template.
const LOGIN: &[u8] = b"connect aria s3cret-pw\r\n";

/// The answer of a game to a mark.
const MARK_ANSWER: [u8; 3] = [IAC, WILL, opt::TIMING_MARK];

/// `alpha/aria` on `game`, which waits for a quiet second before its login. With `login` false,
/// the world has no login.
fn quiet_world(game: &ScriptedGame, login: bool) -> WorldSetup {
    let aria = world_name("alpha/aria");
    let (world, password) = if login {
        let world = ResolvedWorld::with_default_login(aria, "env:PW".parse().unwrap());
        (world, Some(Secret::new(PW.to_owned())))
    } else {
        (ResolvedWorld::new(aria), None)
    };
    WorldSetup::new(world, password, Arc::new(game.clone()))
        .with_login_moment(Arc::new(Quiet::default()))
}

/// Starts a portal with `alpha/aria` on `game`, and connects it. Gives the portal and the time
/// of the connect.
async fn connected(game: &ScriptedGame, login: bool) -> (Portal, Instant) {
    let portal = portal(vec![quiet_world(game, login)], Vec::new());
    let start = Instant::now();
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    (portal, start)
}

/// Waits for the login event, and gives the time from `start`.
async fn login_after(portal: &Portal, start: Instant) -> Duration {
    wait_event(portal, |event| event.kind == EventKind::Login).await;
    start.elapsed()
}

/// Waits for the line `text` from the game.
async fn line(portal: &Portal, text: &str) {
    wait_event(portal, |event| {
        event.kind == EventKind::Line && event.text == text
    })
    .await;
}

#[tokio::test(start_paused = true)]
async fn login_after_banner_and_quiet() {
    let game = ScriptedGame::new(
        Script::new()
            .send("one\r\n")
            .silent_for(Duration::from_millis(200))
            .send("two\r\n")
            .silent_for(Duration::from_millis(200))
            .send("three\r\n")
            .wait_for(LOGIN)
            .send("ready\r\n"),
    );
    let (portal, start) = connected(&game, true).await;
    assert_eq!(
        login_after(&portal, start).await,
        Duration::from_millis(1_400)
    );
    line(&portal, "ready").await;
    assert!(game.written()[0].starts_with(LOGIN), "{:?}", game.written());
}

#[tokio::test(start_paused = true)]
async fn login_after_a_silent_second() {
    let game = ScriptedGame::new(Script::new());
    let (portal, start) = connected(&game, true).await;
    assert_eq!(login_after(&portal, start).await, Duration::from_secs(1));
}

#[tokio::test(start_paused = true)]
async fn login_cap_for_a_noisy_game() {
    let noise = (0..40).fold(Script::new(), |script, _| {
        script
            .send("noise\r\n")
            .silent_for(Duration::from_millis(500))
    });
    let (portal, start) = connected(&ScriptedGame::new(noise), true).await;
    assert_eq!(login_after(&portal, start).await, Duration::from_secs(10));
}

#[tokio::test(start_paused = true)]
async fn send_during_quiet_second_is_refused() {
    let game = ScriptedGame::new(Script::new().wait_for(LOGIN).send("ready\r\n"));
    let (portal, _) = connected(&game, true).await;
    tokio::time::advance(Duration::from_millis(500)).await;
    let refused = portal.send(&world_name("alpha/aria"), "hello").await;
    assert!(
        matches!(refused, Err(PortalError::NotConnected(_))),
        "{refused:?}"
    );
    line(&portal, "ready").await;
    let written = &game.written()[0];
    assert!(written.starts_with(LOGIN), "{written:?}");
    assert!(
        !written.windows(5).any(|bytes| bytes == b"hello"),
        "{written:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn no_login_sends_no_line() {
    let game = ScriptedGame::new(Script::new().wait_for(MARK).send(MARK_ANSWER));
    let (portal, start) = connected(&game, false).await;
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Connected).await;
    assert_eq!(start.elapsed(), Duration::ZERO);
    tokio::time::advance(Duration::from_secs(20)).await;
    idle(&portal).await;
    assert_eq!(game.written(), [MARK.to_vec()]);
}

#[tokio::test(start_paused = true)]
async fn wait_covers_pending_login() {
    // The wait marks the world once, and once more because the login added events.
    let game = ScriptedGame::new(
        Script::new()
            .wait_for(LOGIN)
            .wait_for(MARK)
            .send(MARK_ANSWER)
            .wait_for(MARK)
            .send(MARK_ANSWER),
    );
    let (portal, _) = connected(&game, true).await;
    idle(&portal).await;
    assert_eq!(of_kind(&portal, EventKind::Login).len(), 1);
}

/// The keepalive on the wire.
const NOP_BYTES: [u8; 2] = [IAC, NOP];

/// The anti-idle line of the tests on the wire.
const ANTI_IDLE: &[u8] = b"@@\r\n";

/// The longest wait of a test on the paused clock.
const LONG_BOUND: Duration = Duration::from_secs(3_600);

/// The time from `start` of each read of the game that holds `needle`.
fn times_of(reads: &[Vec<(Instant, Vec<u8>)>], start: Instant, needle: &[u8]) -> Vec<Duration> {
    reads
        .iter()
        .flatten()
        .filter(|(_, bytes)| bytes.windows(needle.len()).any(|window| window == needle))
        .map(|(time, _)| *time - start)
        .collect()
}

/// The bytes that the game read, with each `IAC NOP` taken out.
fn lines_read(game: &ScriptedGame) -> Vec<u8> {
    let bytes: Vec<u8> = game
        .reads()
        .into_iter()
        .flatten()
        .flat_map(|(_, bytes)| bytes)
        .collect();
    let mut lines = Vec::new();
    let mut rest = bytes.as_slice();
    while let Some((&first, tail)) = rest.split_first() {
        if rest.starts_with(&NOP_BYTES) {
            rest = &rest[NOP_BYTES.len()..];
        } else {
            lines.push(first);
            rest = tail;
        }
    }
    lines
}

/// An anti-idle line `@@` in `mode` after `seconds` with no line.
fn anti_idle(mode: AntiIdleMode, seconds: u32) -> AntiIdle {
    AntiIdle::new(mode, Some("@@".to_owned()), seconds).unwrap()
}

/// Starts a portal with `alpha/aria`, which has no login, the keepalive `keepalive` and the
/// anti-idle line `anti_idle`, on a game that sends nothing. Connects it, and gives the time of the move to `connected`.
async fn idle_world(
    game: &ScriptedGame,
    keepalive: Option<Keepalive>,
    anti_idle: AntiIdle,
) -> (Portal, Instant) {
    let mut world = ResolvedWorld::new(world_name("alpha/aria"));
    world.keepalive = keepalive;
    world.anti_idle = anti_idle;
    let portal = portal(
        vec![WorldSetup::new(world, None, Arc::new(game.clone()))],
        Vec::new(),
    );
    let start = Instant::now();
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Connected).await;
    assert_eq!(start.elapsed(), Duration::ZERO);
    (portal, start)
}

/// Sends `hello` to `alpha/aria` at the time `at` after `start`. The caller must choose `at` so
/// that no timer of the world ends before it.
async fn hello_at(portal: &Portal, start: Instant, at: u64) {
    tokio::time::advance(start + Duration::from_secs(at) - Instant::now()).await;
    portal
        .send(&world_name("alpha/aria"), "hello")
        .await
        .unwrap();
}

/// Waits until the game read `needle` `count` times, and gives the time of each read.
async fn wait_for(
    game: &ScriptedGame,
    start: Instant,
    needle: &[u8],
    count: usize,
) -> Vec<Duration> {
    let read = game.wait_reads(|reads| times_of(reads, start, needle).len() >= count);
    tokio::time::timeout(LONG_BOUND, read).await.unwrap();
    times_of(&game.reads(), start, needle)
}

/// Whether the game reads no `needle` until the time `at` after `start`.
async fn none_until(game: &ScriptedGame, start: Instant, needle: &[u8], at: u64) -> bool {
    let any = game.wait_reads(|reads| !times_of(reads, start, needle).is_empty());
    tokio::time::timeout_at(start + Duration::from_secs(at), any)
        .await
        .is_err()
}

/// A world with the keepalive `keepalive`, no anti-idle line, and `hello` at the time 30.
async fn keepalive_after_hello(keepalive: Option<Keepalive>) -> (Portal, ScriptedGame, Instant) {
    let game = ScriptedGame::new(Script::new());
    let (portal, start) = idle_world(&game, keepalive, AntiIdle::default()).await;
    hello_at(&portal, start, 30).await;
    (portal, game, start)
}

fn seconds(list: &[u64]) -> Vec<Duration> {
    list.iter().copied().map(Duration::from_secs).collect()
}

#[tokio::test(start_paused = true)]
async fn keepalive_idle() {
    // The send at 30 moves the first NOP to 90, and each NOP starts the idle time again.
    let (_, game, start) = keepalive_after_hello(Some(Keepalive::new(60).unwrap())).await;
    assert_eq!(
        wait_for(&game, start, &NOP_BYTES, 2).await,
        seconds(&[90, 150])
    );
    assert_eq!(lines_read(&game), b"hello\r\n");
}

#[test]
fn keepalive_interval_is_an_error() {
    let text = "[keepalive]\nmode = \"interval\"\n";
    let error = parse_toml::<LayerFields>(&"games/alpha.toml", text, Hidden::All).unwrap_err();
    let error = error.to_string();
    assert!(error.contains("games/alpha.toml"), "{error}");
    assert!(error.contains("keepalive.mode"), "{error}");
}

#[tokio::test(start_paused = true)]
async fn keepalive_off() {
    let (_, game, start) = keepalive_after_hello(None).await;
    assert!(
        none_until(&game, start, &NOP_BYTES, 200).await,
        "{:?}",
        game.reads()
    );
}

#[tokio::test(start_paused = true)]
async fn journal_holds_no_keepalive() {
    let (portal, game, start) = keepalive_after_hello(Some(Keepalive::new(60).unwrap())).await;
    assert_eq!(wait_for(&game, start, &NOP_BYTES, 2).await.len(), 2);
    let journal = events(&portal);
    let last = journal.last().expect("an event");
    assert_eq!((last.kind, last.text.as_str()), (EventKind::Input, "hello"));
}

/// A game that sends one line each half second for 20 seconds.
fn noisy_game() -> ScriptedGame {
    let noise = (0..40).fold(Script::new(), |script, _| {
        script
            .send("noise\r\n")
            .silent_for(Duration::from_millis(500))
    });
    ScriptedGame::new(noise)
}

/// Connects `alpha/aria` with a login on a game that sends a line each half second, and waits
/// for the first read of the game. Gives the time of that read after the connect, and its bytes.
async fn first_read_after_noise(
    keepalive: Option<Keepalive>,
    anti_idle: AntiIdle,
) -> (Duration, Vec<u8>) {
    let game = noisy_game();
    let mut world =
        ResolvedWorld::with_default_login(world_name("alpha/aria"), "env:PW".parse().unwrap());
    world.keepalive = keepalive;
    world.anti_idle = anti_idle;
    let setup = WorldSetup::new(
        world,
        Some(Secret::new(PW.to_owned())),
        Arc::new(game.clone()),
    )
    .with_login_moment(Arc::new(Quiet::default()));
    let portal = portal(vec![setup], Vec::new());
    let start = Instant::now();
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    let read = game.wait_reads(|reads| reads.first().is_some_and(|reads| !reads.is_empty()));
    tokio::time::timeout(LONG_BOUND, read).await.unwrap();
    let (time, bytes) = game.reads()[0][0].clone();
    (time - start, bytes)
}

#[tokio::test(start_paused = true)]
async fn no_keepalive_before_login() {
    let keepalive = Some(Keepalive::new(1).unwrap());
    let (time, bytes) = first_read_after_noise(keepalive, AntiIdle::default()).await;
    assert_eq!(time, Duration::from_secs(10));
    assert!(bytes.starts_with(LOGIN), "{bytes:?}");
}

#[tokio::test(start_paused = true)]
async fn anti_idle_after_a_send() {
    let game = ScriptedGame::new(Script::new());
    let (portal, start) = idle_world(&game, None, anti_idle(AntiIdleMode::Idle, 600)).await;
    hello_at(&portal, start, 30).await;
    assert_eq!(
        wait_for(&game, start, ANTI_IDLE, 2).await,
        seconds(&[630, 1230])
    );
}

#[tokio::test(start_paused = true)]
async fn a_nop_does_not_delay_the_anti_idle_line() {
    let game = ScriptedGame::new(Script::new());
    let keepalive = Some(Keepalive::new(60).unwrap());
    let (_, start) = idle_world(&game, keepalive, anti_idle(AntiIdleMode::Idle, 600)).await;
    assert_eq!(wait_for(&game, start, ANTI_IDLE, 1).await, seconds(&[600]));
    assert_eq!(lines_read(&game), ANTI_IDLE);
}

#[tokio::test(start_paused = true)]
async fn the_anti_idle_line_starts_the_keepalive_again() {
    let game = ScriptedGame::new(Script::new());
    let keepalive = Some(Keepalive::new(60).unwrap());
    let (_, start) = idle_world(&game, keepalive, anti_idle(AntiIdleMode::Idle, 90)).await;
    // The NOP at 150 comes before the second anti-idle line.
    assert_eq!(
        wait_for(&game, start, ANTI_IDLE, 2).await,
        seconds(&[90, 180])
    );
    assert_eq!(
        times_of(&game.reads(), start, &NOP_BYTES),
        seconds(&[60, 150])
    );
}

/// The layers of `alpha/aria`, whose game extends `tinymux` and sets no anti-idle field.
struct TinymuxWorld;

impl LayerSource for TinymuxWorld {
    fn layers(&self) -> Result<Vec<Layer>, ConfigError> {
        let layer = |key, path: &str, extends: Option<&str>, fields| Layer {
            key,
            origin: LayerOrigin::File(path.to_owned()),
            trust: Trust::Owner,
            extends: extends.map(str::to_owned),
            fields,
        };
        Ok(vec![
            layer(
                LayerKey::Game("alpha".to_owned()),
                "games/alpha.toml",
                Some("tinymux"),
                LayerFields {
                    host: Some("mux.example.org".to_owned()),
                    port: Some(4201),
                    ..LayerFields::default()
                },
            ),
            layer(
                LayerKey::Character(world_name("alpha/aria")),
                "characters/alpha/aria.toml",
                None,
                LayerFields::default(),
            ),
        ])
    }
}

#[tokio::test(start_paused = true)]
async fn anti_idle_is_off_by_default() {
    let world = resolve(&[&TinymuxWorld]).unwrap().remove(0);
    assert_eq!(world.anti_idle.command(), Some("@@"));
    let game = ScriptedGame::new(Script::new());
    let (_, start) = idle_world(&game, world.keepalive, world.anti_idle).await;
    assert!(
        none_until(&game, start, ANTI_IDLE, 1300).await,
        "{:?}",
        game.reads()
    );
}

#[tokio::test(start_paused = true)]
async fn no_anti_idle_before_the_login() {
    let (time, bytes) = first_read_after_noise(None, anti_idle(AntiIdleMode::Idle, 1)).await;
    assert_eq!(time, Duration::from_secs(10));
    assert!(bytes.starts_with(LOGIN), "{bytes:?}");
}

#[tokio::test(start_paused = true)]
async fn an_anti_idle_line_in_the_journal() {
    let game = ScriptedGame::new(Script::new());
    let (portal, start) = idle_world(&game, None, anti_idle(AntiIdleMode::Idle, 600)).await;
    assert_eq!(wait_for(&game, start, ANTI_IDLE, 1).await, seconds(&[600]));
    // The session writes the line, then records it.
    wait_event(&portal, |event| event.source == Source::System).await;
    let inputs: Vec<(Source, String)> = events(&portal)
        .into_iter()
        .filter(|event| event.kind == EventKind::Input)
        .map(|event| (event.source, event.text))
        .collect();
    assert_eq!(inputs, [(Source::System, "@@".to_owned())]);
}

/// The tokio timer fires on a whole millisecond, so a wait can end up to this much later.
const TICK: Duration = Duration::from_millis(1);

/// More refusals than any test reaches.
const REFUSE_ALL: usize = 1_000;

/// A reconnect from 1 second up to 60, which stops after `attempts`.
fn backoff(attempts: u32) -> Reconnect {
    Reconnect::Backoff(Backoff::new(1, 60, attempts).unwrap())
}

/// Starts a portal with `alpha/aria`, which has no login and `reconnect`, on `game`.
fn reconnect_portal(game: &ScriptedGame, reconnect: Reconnect) -> Portal {
    let world = ResolvedWorld {
        reconnect,
        ..ResolvedWorld::new(world_name("alpha/aria"))
    };
    portal(
        vec![WorldSetup::new(world, None, Arc::new(game.clone()))],
        Vec::new(),
    )
}

/// A portal whose world waits for attempt 1, after its game refused the first connect. The game
/// refuses every connect.
async fn waiting(attempts: u32) -> (Portal, ScriptedGame) {
    let game = ScriptedGame::new(Script::new());
    game.refuse(REFUSE_ALL);
    let portal = reconnect_portal(&game, backoff(attempts));
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    game.wait_for_refused(1).await;
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Reconnecting).await;
    (portal, game)
}

/// Waits for the refused connects up to `count` in all, and gives the time of each from `start`.
async fn refusal_times(game: &ScriptedGame, start: Instant, count: usize) -> Vec<Duration> {
    let mut times = Vec::new();
    for refused in 1..=count {
        tokio::time::timeout(LONG_BOUND, game.wait_for_refused(refused))
            .await
            .unwrap();
        times.push(start.elapsed());
    }
    times
}

/// Whether `wait` is a wait before attempt `k` of [`backoff`]: from `min(2^(k-1), 60)` seconds
/// up to 1 + `min(0.05 * k, 0.20)` times that.
fn within_bounds(wait: Duration, k: u32) -> bool {
    let base = Duration::from_secs(2_u64.pow(k - 1).min(60));
    let share = (0.05 * f64::from(k)).min(0.20);
    base <= wait && wait <= base.mul_f64(1.0 + share) + TICK
}

/// Waits for a disconnect event that names the count of attempts.
async fn gave_up(portal: &Portal, attempts: u32) {
    let count = format!("{attempts} attempts");
    wait_event(portal, |event| {
        event.kind == EventKind::Disconnected && event.text.contains(&count)
    })
    .await;
}

#[tokio::test(start_paused = true)]
async fn waits_grow_until_the_last_attempt() {
    let game = ScriptedGame::new(Script::new());
    game.refuse(REFUSE_ALL);
    let portal = reconnect_portal(&game, backoff(10));
    let start = Instant::now();
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    let times = refusal_times(&game, start, 11).await;
    for (k, pair) in (1..).zip(times.windows(2)) {
        let wait = pair[1].checked_sub(pair[0]).unwrap();
        assert!(within_bounds(wait, k), "attempt {k} waited {wait:?}");
    }
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Disconnected).await;
}

#[tokio::test(start_paused = true)]
async fn world_stops_after_last_attempt() {
    let game = ScriptedGame::new(Script::new());
    game.refuse(REFUSE_ALL);
    let portal = reconnect_portal(&game, backoff(3));
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    gave_up(&portal, 3).await;
    assert_eq!(
        portal
            .state(&world_name("alpha/aria"))
            .unwrap()
            .borrow()
            .state,
        WorldState::Disconnected
    );
    let more = tokio::time::timeout(Duration::from_secs(120), game.wait_for_refused(5)).await;
    assert!(more.is_err());
    assert_eq!((game.refused(), game.connects()), (4, 0));
}

#[tokio::test(start_paused = true)]
async fn short_connections_count_as_attempts() {
    let game = ScriptedGame::new(
        Script::new()
            .wait_for(LOGIN)
            .silent_for(Duration::from_secs(2))
            .close(),
    );
    let world = ResolvedWorld {
        reconnect: backoff(3),
        ..ResolvedWorld::with_default_login(world_name("alpha/aria"), "env:PW".parse().unwrap())
    };
    let setup = WorldSetup::new(
        world,
        Some(Secret::new(PW.to_owned())),
        Arc::new(game.clone()),
    );
    let portal = portal(vec![setup], Vec::new());
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    gave_up(&portal, 3).await;
    assert_eq!(game.connects(), 4);
}

#[tokio::test(start_paused = true)]
async fn attempts_zero_never_stops() {
    let (portal, game) = waiting(0).await;
    tokio::time::timeout(LONG_BOUND, game.wait_for_refused(41))
        .await
        .unwrap();
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Reconnecting).await;
}

/// The wait before the attempt after a connection that stays up for `up`. The world reconnects
/// after 3 failed attempts, and its game closes each connection after `up`.
async fn wait_after_up_for(up: Duration) -> Duration {
    let game = ScriptedGame::new(Script::new().silent_for(up).close());
    // The first connect and 3 attempts.
    game.refuse(4);
    let portal = reconnect_portal(&game, backoff(10));
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    tokio::time::timeout(LONG_BOUND, game.wait_for_connects(1))
        .await
        .unwrap();
    let opened = Instant::now();
    tokio::time::timeout(LONG_BOUND, game.wait_for_connects(2))
        .await
        .unwrap();
    opened.elapsed().checked_sub(up).unwrap()
}

#[tokio::test(start_paused = true)]
async fn stable_connection_resets_the_count() {
    let wait = wait_after_up_for(Duration::from_secs(60)).await;
    assert!(wait <= Duration::from_millis(1_050) + TICK, "{wait:?}");
}

#[tokio::test(start_paused = true)]
async fn short_connection_keeps_the_count() {
    let wait = wait_after_up_for(Duration::from_secs(59)).await;
    assert!(wait >= Duration::from_secs(8), "{wait:?}");
}

#[tokio::test(start_paused = true)]
async fn a_missing_variable_fails_the_call() {
    let store = EnvSecretStore::with_lookup(|_| None);
    let reference: SecretRef = "env:PW".parse().unwrap();
    let world = ResolvedWorld {
        reconnect: Reconnect::Off,
        ..ResolvedWorld::with_default_login(world_name("alpha/aria"), reference.clone())
    };
    let game = ScriptedGame::new(Script::new());
    let setup = WorldSetup::new(world, None, Arc::new(game.clone()))
        .with_secret_source(SecretSource::Store(reference, Arc::new(store)));
    let portal = portal(vec![setup], Vec::new());
    let refused = portal.connect(&world_name("alpha/aria")).await.unwrap_err();
    assert!(
        matches!(&refused, PortalError::NoSecret(_, reason) if reason.contains("env:PW")),
        "{refused:?}"
    );
    idle(&portal).await;
    assert!(events(&portal).is_empty(), "{:#?}", events(&portal));
    assert_eq!(game.connects(), 0);
}

#[tokio::test(start_paused = true)]
async fn secret_gone_at_reconnect_stops() {
    let values = Mutex::new(vec![None, Some(OsString::from(PW))]);
    let store = EnvSecretStore::with_lookup(move |_| values.lock().unwrap().pop().flatten());
    let reference: SecretRef = "env:PW".parse().unwrap();
    let world = ResolvedWorld {
        reconnect: backoff(10),
        ..ResolvedWorld::with_default_login(world_name("alpha/aria"), reference.clone())
    };
    let game = ScriptedGame::new(Script::new().wait_for(LOGIN).close());
    let setup = WorldSetup::new(world, None, Arc::new(game.clone()))
        .with_secret_source(SecretSource::Store(reference, Arc::new(store)));
    let portal = portal(vec![setup], Vec::new());
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    wait_event(&portal, |event| {
        event.kind == EventKind::Disconnected && event.text.contains("env:PW")
    })
    .await;
    assert_eq!(
        portal
            .state(&world_name("alpha/aria"))
            .unwrap()
            .borrow()
            .state,
        WorldState::Disconnected
    );
    assert_eq!((game.connects(), game.refused()), (1, 0));
}

#[tokio::test(start_paused = true)]
async fn connect_during_a_wait() {
    let (portal, game) = waiting(10).await;
    // The first connect and 4 attempts, so the world waits for attempt 5.
    tokio::time::timeout(LONG_BOUND, game.wait_for_refused(5))
        .await
        .unwrap();
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Reconnecting).await;
    let call = Instant::now();
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    tokio::time::timeout(LONG_BOUND, game.wait_for_refused(6))
        .await
        .unwrap();
    assert!(
        call.elapsed() < Duration::from_secs(1),
        "{:?}",
        call.elapsed()
    );
    let refused = Instant::now();
    tokio::time::timeout(LONG_BOUND, game.wait_for_refused(7))
        .await
        .unwrap();
    let wait = refused.elapsed();
    assert!(wait <= Duration::from_millis(1_050) + TICK, "{wait:?}");
}

#[tokio::test(start_paused = true)]
async fn disconnect_during_a_wait() {
    let (portal, game) = waiting(10).await;
    portal.disconnect(&world_name("alpha/aria")).await.unwrap();
    let again = tokio::time::timeout(Duration::from_secs(120), game.wait_for_refused(2)).await;
    assert!(again.is_err());
    assert_eq!(
        portal
            .state(&world_name("alpha/aria"))
            .unwrap()
            .borrow()
            .state,
        WorldState::Disconnected
    );
}

#[tokio::test(start_paused = true)]
async fn wait_returns_during_reconnect_wait() {
    let (portal, game) = waiting(10).await;
    let start = Instant::now();
    idle(&portal).await;
    assert_eq!(start.elapsed(), Duration::ZERO);
    assert_eq!(game.refused(), 1);
}

#[tokio::test(start_paused = true)]
async fn send_to_reconnecting_world() {
    let (portal, _game) = waiting(10).await;
    let before = events(&portal).len();
    let refused = portal.send(&world_name("alpha/aria"), "hello").await;
    assert!(
        matches!(refused, Err(PortalError::NotConnected(_))),
        "{refused:?}"
    );
    assert_eq!(events(&portal).len(), before);
}

/// A transport whose connect never ends.
struct Hanging;

impl Transport for Hanging {
    fn connect(&self, _: &WorldName) -> BoxFuture<'static, io::Result<Box<dyn ByteStream>>> {
        Box::pin(std::future::pending())
    }
}

#[tokio::test(start_paused = true)]
async fn connect_that_hangs() {
    let mut world = ResolvedWorld::new(world_name("alpha/aria"));
    world.reconnect = Reconnect::Off;
    let portal = portal(
        vec![WorldSetup::new(world, None, Arc::new(Hanging))],
        Vec::new(),
    );
    let start = Instant::now();
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    let down = wait_event(&portal, |event| event.kind == EventKind::Disconnected).await;
    assert_eq!(start.elapsed(), Duration::from_secs(10));
    assert!(
        down.text.starts_with("the connect failed:") && down.text.contains("timed out"),
        "{}",
        down.text
    );
}

#[tokio::test(start_paused = true)]
async fn write_that_hangs() {
    let (portal, aria) = broken_world(bare_world(BrokenTransport::stalling_writes())).await;
    let start = Instant::now();
    assert_eq!(
        portal.send(&aria, "hello").await,
        Err(PortalError::NotConnected(aria.clone()))
    );
    assert_eq!(start.elapsed(), Duration::from_secs(10));
    let down = wait_event(&portal, |event| event.kind == EventKind::Disconnected).await;
    assert_eq!(
        down.text,
        "the connection failed: the write timed out after 10 seconds"
    );
    wait_state(&portal, &aria, WorldState::Disconnected).await;
}

#[tokio::test(start_paused = true)]
async fn failed_login_write_never_connects() {
    let world = ResolvedWorld {
        reconnect: Reconnect::Off,
        ..ResolvedWorld::with_default_login(world_name("alpha/aria"), "env:PW".parse().unwrap())
    };
    let setup = WorldSetup::new(
        world,
        Some(Secret::new(PW.to_owned())),
        Arc::new(BrokenTransport::refusing_writes()),
    );
    let portal = portal(vec![setup], Vec::new());
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    wait_event(&portal, |event| event.kind == EventKind::Disconnected).await;
    let connected = of_kind(&portal, EventKind::Connected);
    assert!(connected.is_empty(), "{:#?}", events(&portal));
}

/// Echoes `text` to `alpha/aria` and gives the text of its event.
async fn echo(portal: &Portal, text: &str) -> String {
    let command = Command::Echo {
        world: world_name("alpha/aria"),
        text: text.to_owned(),
    };
    let seq = portal
        .submit(Envelope::system(command))
        .await
        .unwrap()
        .unwrap();
    wait_event(portal, |event| event.seq == seq).await.text
}

#[tokio::test(start_paused = true)]
async fn secret_from_the_store_lasts_one_connection() {
    let store = EnvSecretStore::with_lookup(|_| Some(OsString::from(PW)));
    let reference: SecretRef = "env:PW".parse().unwrap();
    let world = ResolvedWorld {
        reconnect: Reconnect::Off,
        ..ResolvedWorld::with_default_login(world_name("alpha/aria"), reference.clone())
    };
    let game = ScriptedGame::new(Script::new().wait_for(LOGIN));
    let setup = WorldSetup::new(world, None, Arc::new(game.clone()))
        .with_secret_source(SecretSource::Store(reference, Arc::new(store)));
    let portal = portal(vec![setup], Vec::new());
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Connected).await;
    assert!(!echo(&portal, PW).await.contains(PW));
    portal.disconnect(&world_name("alpha/aria")).await.unwrap();
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Disconnected).await;
    // With no connection, the session holds no secret to mask the text with.
    assert_eq!(echo(&portal, PW).await, PW);
}

/// A transport whose every connect fails with a refused certificate, and that counts them.
#[derive(Clone, Default)]
struct Refusing(Arc<AtomicUsize>);

const REFUSAL: &str = "game.example.org:4201: the certificate is revoked";

impl Transport for Refusing {
    fn connect(&self, _: &WorldName) -> BoxFuture<'static, io::Result<Box<dyn ByteStream>>> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Box::pin(async { Err(io::Error::other(Refused(REFUSAL.to_owned()))) })
    }
}

#[tokio::test(start_paused = true)]
async fn refused_certificate_starts_no_wait() {
    let transport = Refusing::default();
    let world = ResolvedWorld {
        reconnect: backoff(5),
        ..ResolvedWorld::new(world_name("alpha/aria"))
    };
    let portal = portal(
        vec![WorldSetup::new(world, None, Arc::new(transport.clone()))],
        Vec::new(),
    );
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Disconnected).await;
    tokio::time::advance(Duration::from_secs(120)).await;
    idle(&portal).await;
    let texts: Vec<_> = of_kind(&portal, EventKind::Disconnected)
        .into_iter()
        .map(|event| event.text)
        .collect();
    assert_eq!(
        (transport.0.load(Ordering::SeqCst), texts),
        (1, vec![format!("the connect failed: {REFUSAL}")])
    );
}

// A reload that changes a timer of an open connection.

/// A world with the keepalive `keepalive` and the anti-idle line `anti_idle`, idle for 30
/// seconds, which then takes the setup that `change` gives.
async fn replaced_at_30(
    keepalive: Option<Keepalive>,
    anti_idle: AntiIdle,
    change: impl FnOnce(&mut ResolvedWorld),
) -> (Portal, ScriptedGame, Instant) {
    let game = ScriptedGame::new(Script::new());
    let (portal, start) = idle_world(&game, keepalive.clone(), anti_idle.clone()).await;
    tokio::time::advance(Duration::from_secs(30)).await;
    let mut world = ResolvedWorld::new(world_name("alpha/aria"));
    world.keepalive = keepalive;
    world.anti_idle = anti_idle;
    change(&mut world);
    portal
        .replace(WorldSetup::new(world, None, Arc::new(game.clone())))
        .unwrap();
    // The session takes its requests in order, so the answer to this one follows the replace.
    // A connect of a connected world does nothing.
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    (portal, game, start)
}

#[tokio::test(start_paused = true)]
async fn a_shorter_keepalive_counts_from_the_reload() {
    let keepalive = Some(Keepalive::new(60).unwrap());
    let (_portal, game, start) = replaced_at_30(keepalive, AntiIdle::default(), |world| {
        world.keepalive = Some(Keepalive::new(20).unwrap());
    })
    .await;
    assert_eq!(wait_for(&game, start, &NOP_BYTES, 1).await, seconds(&[50]));
}

#[tokio::test(start_paused = true)]
async fn a_shorter_anti_idle_counts_from_the_reload() {
    let (_portal, game, start) = replaced_at_30(None, anti_idle(AntiIdleMode::Idle, 60), |world| {
        world.anti_idle = anti_idle(AntiIdleMode::Idle, 20);
    })
    .await;
    assert_eq!(wait_for(&game, start, ANTI_IDLE, 1).await, seconds(&[50]));
}

#[tokio::test(start_paused = true)]
async fn a_keepalive_with_no_change_keeps_its_time() {
    let keepalive = Some(Keepalive::new(60).unwrap());
    let (_portal, game, start) = replaced_at_30(keepalive, AntiIdle::default(), |world| {
        world.line_break = Some(LineBreak::new("%r").unwrap());
    })
    .await;
    assert_eq!(wait_for(&game, start, &NOP_BYTES, 1).await, seconds(&[60]));
}

// A failed read of the password at a reconnect.

/// What one read of a [`ScriptedStore`] does.
enum Read {
    Gives(&'static str),
    Fails(SecretError),
    Hangs,
    /// Gives its result when the test opens the gate.
    Gate(Arc<Notify>, Result<&'static str, SecretError>),
}

/// The reference of each secret of a [`ScriptedStore`].
fn pw() -> SecretRef {
    "env:PW".parse().unwrap()
}

/// A read that fails for a cause that can end by itself.
fn unreachable() -> Read {
    Read::Fails(SecretError::Store {
        reference: pw(),
        cause: "cannot reach the store".to_owned(),
    })
}

/// A store whose read `n`, from 1, does what `script` says for `n`.
struct ScriptedStore {
    script: Box<dyn Fn(usize) -> Read + Send + Sync>,
    /// The start of each read.
    starts: watch::Sender<Vec<Instant>>,
    /// The count of the hanging reads that ended.
    ended: Arc<AtomicUsize>,
}

/// Counts its drop, which is the end of a hanging read.
struct CountsDrop(Arc<AtomicUsize>);

impl Drop for CountsDrop {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

impl ScriptedStore {
    fn new(script: impl Fn(usize) -> Read + Send + Sync + 'static) -> Arc<Self> {
        Arc::new(Self {
            script: Box::new(script),
            starts: watch::Sender::new(Vec::new()),
            ended: Arc::default(),
        })
    }

    /// Waits until read `n` starts, and gives its time.
    async fn started(&self, n: usize) -> Instant {
        let mut starts = self.starts.subscribe();
        let wait = starts.wait_for(|starts| starts.len() >= n);
        tokio::time::timeout(LONG_BOUND, wait)
            .await
            .unwrap()
            .unwrap()[n - 1]
    }

    /// The time from the start of read `n` to the start of the next one.
    async fn wait_after(&self, n: usize) -> Duration {
        self.started(n + 1).await - self.started(n).await
    }

    fn ended(&self) -> usize {
        self.ended.load(Ordering::SeqCst)
    }
}

impl SecretStore for ScriptedStore {
    fn get<'a>(&'a self, _: &'a SecretRef) -> BoxFuture<'a, Result<Secret, SecretError>> {
        let mut n = 0;
        self.starts.send_modify(|starts| {
            starts.push(Instant::now());
            n = starts.len();
        });
        match (self.script)(n) {
            Read::Gives(password) => Box::pin(async move { Ok(Secret::new(password.to_owned())) }),
            Read::Fails(error) => Box::pin(async move { Err(error) }),
            Read::Gate(gate, result) => Box::pin(async move {
                gate.notified().await;
                result.map(|password| Secret::new(password.to_owned()))
            }),
            Read::Hangs => {
                let ends = CountsDrop(Arc::clone(&self.ended));
                Box::pin(async move {
                    let _ends = ends;
                    std::future::pending().await
                })
            }
        }
    }
}

/// `alpha/aria` on `game` with `reconnect`, whose password comes from `store`.
fn stored_setup(
    game: &ScriptedGame,
    store: &Arc<ScriptedStore>,
    reconnect: Reconnect,
) -> WorldSetup {
    let world = ResolvedWorld {
        reconnect,
        ..ResolvedWorld::with_default_login(world_name("alpha/aria"), pw())
    };
    on_store(world, game, store)
}

fn on_store(world: ResolvedWorld, game: &ScriptedGame, store: &Arc<ScriptedStore>) -> WorldSetup {
    let store: Arc<dyn SecretStore> = store.clone();
    WorldSetup::new(world, None, Arc::new(game.clone()))
        .with_secret_source(SecretSource::Store(pw(), store))
}

/// The worlds that `portal` still connects by itself, and the state of `alpha/aria`, while `connects`
/// waits for the first read of `store`.
async fn during_the_read(
    portal: &Portal,
    store: &ScriptedStore,
    connects: impl Future<Output = ()>,
) -> (Option<BTreeSet<WorldName>>, WorldState) {
    // The look is in the branch, because `select!` drops the connect before it runs a handler.
    let look = async {
        store.started(1).await;
        (portal.to_connect(), state(portal))
    };
    tokio::select! {
        () = connects => panic!("the connect ended before its read"),
        seen = look => seen,
    }
}

fn autoconnected(store: &Arc<ScriptedStore>) -> WorldSetup {
    let world = ResolvedWorld {
        autoconnect: true,
        ..ResolvedWorld::with_default_login(world_name("alpha/aria"), pw())
    };
    on_store(world, &closing_game(), store)
}

#[tokio::test(start_paused = true)]
async fn a_world_of_the_start_is_to_connect_during_its_read() {
    let store = ScriptedStore::new(|_| Read::Hangs);
    let portal = portal(vec![autoconnected(&store)], Vec::new());
    let aria = Some(BTreeSet::from([world_name("alpha/aria")]));
    assert_eq!(portal.to_connect(), aria);
    assert_eq!(
        during_the_read(&portal, &store, portal.connect_at_start()).await,
        (aria, WorldState::Disconnected)
    );
}

#[tokio::test(start_paused = true)]
async fn a_released_world_is_to_connect_during_its_read() {
    let store = ScriptedStore::new(|_| Read::Hangs);
    let journal = Arc::new(MemoryJournal::new(mu_core::journal::DEFAULT_CAPACITY).unwrap());
    let portal = Portal::start_held(journal, vec![autoconnected(&store)], Vec::new());
    let release = portal.release(portal.take_restore().unwrap());
    assert_eq!(
        during_the_read(&portal, &store, release).await,
        (
            Some(BTreeSet::from([world_name("alpha/aria")])),
            WorldState::Disconnected
        )
    );
}

#[tokio::test(start_paused = true)]
async fn a_world_of_the_start_whose_read_failed_is_not_to_connect() {
    let store = ScriptedStore::new(|_| Read::Hangs);
    let portal = portal(vec![autoconnected(&store)], Vec::new());
    portal.connect_at_start().await;
    assert_eq!(portal.to_connect(), Some(BTreeSet::new()));
}

/// The setup of `alpha/aria` with `autoconnect` and `reconnect`, on `game` with `store`.
fn at_start(game: &ScriptedGame, store: &Arc<ScriptedStore>, reconnect: Reconnect) -> WorldSetup {
    let world = ResolvedWorld {
        autoconnect: true,
        reconnect,
        ..ResolvedWorld::with_default_login(world_name("alpha/aria"), pw())
    };
    on_store(world, game, store)
}

#[tokio::test(start_paused = true)]
async fn a_failed_read_at_the_start_gets_more_attempts() {
    let game = closing_game();
    let store = ScriptedStore::new(|n| match n {
        1 | 2 => unreachable(),
        _ => Read::Gives(PW),
    });
    let portal = portal(vec![at_start(&game, &store, backoff(30))], Vec::new());
    portal.connect_at_start().await;
    assert_eq!(state(&portal), WorldState::Reconnecting);
    let texts = failed_reads(&portal, 1).await;
    assert!(texts[0].contains("the next attempt is in"), "{texts:?}");
    game_connects(&game, 1).await;
    let first = store.wait_after(1).await;
    assert!(is_first(first), "{first:?}");
}

/// The journal ends in a capture, as after a kill of the server. A failed read of the secret records
/// a disconnect, which ends the capture for the next line and for a later pass.
#[tokio::test(start_paused = true)]
async fn a_failed_read_of_the_secret_ends_the_capture() {
    let aria = world_name("alpha/aria");
    let journal = Arc::new(MemoryJournal::new(mu_core::journal::DEFAULT_CAPACITY).unwrap());
    for (kind, source, text) in [
        (EventKind::Connected, Source::System, "connected"),
        (EventKind::Line, Source::Game, "WHO"),
    ] {
        let event = NewEvent {
            world: aria.clone(),
            kind,
            source,
            text: text.to_owned(),
            depth: 0,
            streams: mu_config::stream::Streams::main(),
            metadata: Metadata::default(),
            ways: mu_config::Ways::NONE,
        };
        journal.append(&event).unwrap();
    }
    let who = "pattern = '^WHO'\nuntil = '^End'\nstream = 'who'";
    let rules = Rules::new(vec![Entry {
        name: "who".to_owned(),
        table: who.parse().unwrap(),
        origin: LayerOrigin::Default,
    }]);
    let world = ResolvedWorld {
        autoconnect: true,
        reconnect: backoff(30),
        rules: rules.unwrap(),
        ..ResolvedWorld::with_default_login(aria, pw())
    };
    let game = ScriptedGame::new(Script::new().send("Hello.\r\n").wait_for(LOGIN));
    let store = ScriptedStore::new(|n| match n {
        1 => unreachable(),
        _ => Read::Gives(PW),
    });
    // The line of the game comes before the login.
    let setup = on_store(world, &game, &store).with_login_moment(Arc::new(Quiet::default()));
    let portal = Portal::start(journal, vec![setup], Vec::new());
    portal.connect_at_start().await;
    let hello = later_event(&portal, |event| event.text == "Hello.").await;
    assert_eq!(hello.streams.to_string(), "main");
    let captured = later_event(&portal, |event| event.text == "WHO").await;
    assert_eq!(captured.streams.to_string(), "who");
}

#[tokio::test(start_paused = true)]
async fn the_first_read_of_the_start_is_no_attempt() {
    let game = closing_game();
    let store = ScriptedStore::new(|_| unreachable());
    let portal = portal(vec![at_start(&game, &store, backoff(3))], Vec::new());
    portal.connect_at_start().await;
    let texts = failed_reads(&portal, 4).await;
    assert!(texts[3].contains("3 attempts"), "{texts:?}");
    assert_eq!(state(&portal), WorldState::Disconnected);
}

#[tokio::test(start_paused = true)]
async fn a_connect_by_the_server_starts_the_counts_again() {
    let game = closing_game();
    let store = ScriptedStore::new(|_| unreachable());
    let portal = portal(vec![at_start(&game, &store, backoff(3))], Vec::new());
    portal.connect_at_start().await;
    failed_reads(&portal, 4).await;
    let error = portal
        .connect_as_server(&world_name("alpha/aria"))
        .await
        .unwrap_err();
    assert!(error.to_string().ends_with("tries again"), "{error}");
    let wait = store.wait_after(5).await;
    assert!(is_first(wait), "{wait:?}");
    let texts = failed_reads(&portal, 8).await;
    assert!(texts[7].contains("3 attempts"), "{texts:?}");
}

/// Connects a world whose `store` gives no secret at the start, and checks that nothing follows.
async fn stays_down(store: Arc<ScriptedStore>, reconnect: Reconnect) {
    let game = closing_game();
    let portal = portal(vec![at_start(&game, &store, reconnect)], Vec::new());
    portal.connect_at_start().await;
    idle(&portal).await;
    assert_eq!(state(&portal), WorldState::Disconnected);
    assert!(events(&portal).is_empty(), "{:#?}", events(&portal));
}

#[tokio::test(start_paused = true)]
async fn a_missing_secret_at_the_start_needs_a_person() {
    let store = ScriptedStore::new(|_| Read::Fails(SecretError::Missing(pw())));
    stays_down(store, backoff(30)).await;
}

#[tokio::test(start_paused = true)]
async fn a_failed_read_at_the_start_with_no_reconnect() {
    stays_down(ScriptedStore::new(|_| unreachable()), Reconnect::Off).await;
}

#[tokio::test(start_paused = true)]
async fn a_failed_read_of_a_connect_call_starts_no_attempts() {
    let game = closing_game();
    let store = ScriptedStore::new(|_| unreachable());
    let portal = portal(vec![at_start(&game, &store, backoff(30))], Vec::new());
    let refused = portal.connect(&world_name("alpha/aria")).await.unwrap_err();
    assert!(matches!(refused, PortalError::NoSecret(..)), "{refused:?}");
    idle(&portal).await;
    assert_eq!(state(&portal), WorldState::Disconnected);
    assert!(events(&portal).is_empty(), "{:#?}", events(&portal));
}

#[tokio::test(start_paused = true)]
async fn an_added_world_is_to_connect_during_its_read() {
    let store = ScriptedStore::new(|_| Read::Hangs);
    let portal = portal(Vec::new(), Vec::new());
    let add = async {
        let _ = portal.add(autoconnected(&store)).await;
    };
    assert_eq!(
        during_the_read(&portal, &store, add).await.0,
        Some(BTreeSet::from([world_name("alpha/aria")]))
    );
}

#[tokio::test(start_paused = true)]
async fn a_disconnected_world_is_not_to_connect() {
    let store = ScriptedStore::new(|_| Read::Hangs);
    let portal = portal(vec![autoconnected(&store)], Vec::new());
    let aria = world_name("alpha/aria");
    let disconnect = async {
        store.started(1).await;
        // The session answers after the read, so the test takes no answer.
        let call = portal.disconnect(&aria);
        tokio::pin!(call);
        assert!(futures::poll!(&mut call).is_pending());
        portal.to_connect()
    };
    tokio::select! {
        () = portal.connect_at_start() => panic!("the connect ended before its read"),
        left = disconnect => assert_eq!(left, Some(BTreeSet::new())),
    }
}

// The start of the server settles the streams beside the connects of the start. Here the connect
// reaches the session first.
#[tokio::test(start_paused = true)]
async fn the_streams_settle_during_a_read_at_the_start() {
    let store = ScriptedStore::new(|_| Read::Hangs);
    let portal = portal(vec![autoconnected(&store)], Vec::new());
    tokio::spawn({
        let portal = portal.clone();
        async move { portal.connect_at_start().await }
    });
    store.started(1).await;
    let start = Instant::now();
    assert_eq!(portal.settle_streams().await, []);
    assert_eq!(start.elapsed(), Duration::ZERO);
}

#[tokio::test(start_paused = true)]
async fn a_connect_goes_on_with_the_settings_that_it_started_with() {
    let (game, other) = (closing_game(), closing_game());
    let password_gate = Arc::new(Notify::new());
    let opened = Arc::clone(&password_gate);
    let store = ScriptedStore::new(move |_| Read::Gate(Arc::clone(&opened), Ok(PW)));
    let portal = portal(
        vec![stored_setup(&game, &store, Reconnect::Off)],
        Vec::new(),
    );
    let aria = world_name("alpha/aria");
    let connect = tokio::spawn({
        let (portal, aria) = (portal.clone(), aria.clone());
        async move { portal.connect(&aria).await }
    });
    store.started(1).await;
    portal
        .replace(stored_setup(&other, &store, Reconnect::Off))
        .unwrap();
    assert!(portal.settings_wait(&aria).await);
    password_gate.notify_one();
    connect.await.unwrap().unwrap();
    game_connects(&game, 1).await;
    assert_eq!(other.connects(), 0);
}

#[tokio::test(start_paused = true)]
async fn reconnect_off_during_the_read_of_a_connect_ends_the_wait() {
    let game = closing_game();
    let password_gate = Arc::new(Notify::new());
    let opened = Arc::clone(&password_gate);
    let store = ScriptedStore::new(move |n| match n {
        1 => Read::Gives(PW),
        _ => Read::Gate(Arc::clone(&opened), Err(SecretError::Missing(pw()))),
    });
    let portal = dropped(&game, &store, backoff(30)).await;
    later_event(&portal, |event| event.kind == EventKind::Disconnected).await;
    assert_eq!(state(&portal), WorldState::Reconnecting);
    let connect = tokio::spawn({
        let portal = portal.clone();
        async move { portal.connect(&world_name("alpha/aria")).await }
    });
    store.started(2).await;
    portal
        .replace(stored_setup(&game, &store, Reconnect::Off))
        .unwrap();
    assert_eq!(portal.settle_streams().await, []);
    password_gate.notify_one();
    connect.await.unwrap().unwrap_err();
    assert_eq!(state(&portal), WorldState::Disconnected);
}

#[tokio::test(start_paused = true)]
async fn the_commands_during_the_read_of_a_connect_follow_it_in_their_order() {
    let password_gate = Arc::new(Notify::new());
    let opened = Arc::clone(&password_gate);
    let store = ScriptedStore::new(move |_| Read::Gate(Arc::clone(&opened), Ok(PW)));
    let portal = portal(
        vec![stored_setup(&closing_game(), &store, Reconnect::Off)],
        Vec::new(),
    );
    let aria = world_name("alpha/aria");
    let during = async {
        store.started(1).await;
        let echo = portal.submit(Envelope::system(Command::Echo {
            world: aria.clone(),
            text: "queued".to_owned(),
        }));
        let disconnect = portal.disconnect(&aria);
        tokio::pin!(echo, disconnect);
        assert!(futures::poll!(&mut echo).is_pending());
        assert!(futures::poll!(&mut disconnect).is_pending());
        password_gate.notify_one();
        echo.await.unwrap();
        disconnect.await.unwrap();
    };
    let (connected, ()) = tokio::join!(portal.connect(&aria), during);
    connected.unwrap();
    assert_eq!(state(&portal), WorldState::Disconnected);
    let events = events(&portal);
    let echoed = events.iter().position(|event| event.text == "queued");
    let ended = events
        .iter()
        .position(|event| event.kind == EventKind::Disconnected);
    assert!(echoed.unwrap() < ended.unwrap(), "{events:?}");
}

#[tokio::test(start_paused = true)]
async fn a_halt_during_the_read_of_a_connect_ends_it() {
    let journal = FlakyJournal::new();
    let game = closing_game();
    let store = ScriptedStore::new(|_| Read::Hangs);
    let portal = Portal::start(
        journal.clone(),
        vec![stored_setup(&game, &store, Reconnect::Off)],
        Vec::new(),
    );
    let connect = tokio::spawn({
        let portal = portal.clone();
        async move { portal.connect(&world_name("alpha/aria")).await }
    });
    store.started(1).await;
    journal.fail_after(0);
    // The record of the applied settings fails on each try.
    portal
        .replace(stored_setup(&game, &store, backoff(30)))
        .unwrap();
    assert_eq!(
        connect.await.unwrap(),
        Err(PortalError::Journal("the disk is full".to_owned()))
    );
    assert_eq!(store.ended(), 1);
    assert_eq!(game.connects(), 0);
}

/// A game that closes each connection after its login line.
fn closing_game() -> ScriptedGame {
    ScriptedGame::new(Script::new().wait_for(LOGIN).close())
}

/// A portal whose world [`stored_setup`] gives, after its first connect to `game`.
async fn dropped(game: &ScriptedGame, store: &Arc<ScriptedStore>, reconnect: Reconnect) -> Portal {
    let portal = portal(vec![stored_setup(game, store, reconnect)], Vec::new());
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    game_connects(game, 1).await;
    portal
}

async fn game_connects(game: &ScriptedGame, count: usize) {
    tokio::time::timeout(LONG_BOUND, game.wait_for_connects(count))
        .await
        .unwrap();
}

/// Like [`wait_event`], with [`LONG_BOUND`].
async fn later_event(portal: &Portal, check: impl Fn(&Event) -> bool) -> Event {
    let mut subscription = portal.subscribe(mu_core::Seq(1)).unwrap();
    let found = async {
        loop {
            let event = subscription.next().await.unwrap().unwrap();
            if check(&event) {
                return event;
            }
        }
    };
    tokio::time::timeout(LONG_BOUND, found)
        .await
        .unwrap_or_else(|_| panic!("no such event: {:#?}", events(portal)))
}

/// Waits for `count` disconnect events that name the reference, and gives their texts.
async fn failed_reads(portal: &Portal, count: usize) -> Vec<String> {
    let found = Mutex::new(Vec::new());
    later_event(portal, |event| {
        let mut found = found.lock().unwrap();
        if event.kind == EventKind::Disconnected && event.text.contains("env:PW") {
            found.push(event.text.clone());
        }
        found.len() == count
    })
    .await;
    found.into_inner().unwrap()
}

fn state(portal: &Portal) -> WorldState {
    portal
        .state(&world_name("alpha/aria"))
        .unwrap()
        .borrow()
        .state
}

/// Whether `wait` starts at `base` seconds, with at most 0.2 of it as the extra time.
fn starts_at(wait: Duration, base: u64) -> bool {
    let base = Duration::from_secs(base);
    base <= wait && wait <= base.mul_f64(1.2) + TICK
}

/// Whether `wait` is the first wait of a kind of failure with `reconnect.initial = 1`.
fn is_first(wait: Duration) -> bool {
    Duration::from_secs(1) <= wait && wait <= Duration::from_millis(1_050) + TICK
}

#[tokio::test(start_paused = true)]
async fn a_store_that_fails_for_a_moment() {
    let game = closing_game();
    let store = ScriptedStore::new(|n| match n {
        2 | 3 => unreachable(),
        _ => Read::Gives(PW),
    });
    let _portal = dropped(&game, &store, backoff(30)).await;
    let second = game.wait_reads(|reads| {
        let bytes: Vec<u8> = reads
            .get(1)
            .into_iter()
            .flatten()
            .flat_map(|(_, bytes)| bytes.clone())
            .collect();
        bytes.starts_with(LOGIN)
    });
    tokio::time::timeout(LONG_BOUND, second).await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn a_read_that_runs_out_of_time() {
    let game = closing_game();
    let store = ScriptedStore::new(|n| match n {
        1 => Read::Gives(PW),
        _ => Read::Hangs,
    });
    let portal = dropped(&game, &store, backoff(30)).await;
    let start = store.started(2).await;
    let texts = failed_reads(&portal, 1).await;
    assert_eq!(start.elapsed(), Duration::from_secs(60));
    assert!(texts[0].contains("the time ran out"), "{texts:?}");
    assert_eq!(state(&portal), WorldState::Reconnecting);
}

#[tokio::test(start_paused = true)]
async fn the_last_attempt_is_a_failed_read() {
    let game = closing_game();
    let store = ScriptedStore::new(|n| match n {
        1 => Read::Gives(PW),
        _ => unreachable(),
    });
    let portal = dropped(&game, &store, backoff(3)).await;
    let texts = failed_reads(&portal, 3).await;
    assert!(texts[2].contains("3 attempts"), "{texts:?}");
    assert_eq!(state(&portal), WorldState::Disconnected);
    let more = tokio::time::timeout(LONG_BOUND, game.wait_for_connects(2)).await;
    assert!(more.is_err());
    assert_eq!((game.connects(), game.refused()), (1, 0));
}

#[tokio::test(start_paused = true)]
async fn failed_reads_and_connects_share_the_limit() {
    let game = closing_game();
    let store = ScriptedStore::new(|n| match n {
        2 | 3 => unreachable(),
        _ => Read::Gives(PW),
    });
    let portal = dropped(&game, &store, backoff(3)).await;
    game.refuse(REFUSE_ALL);
    let last = later_event(&portal, |event| {
        event.kind == EventKind::Disconnected && event.text.contains("attempts")
    })
    .await;
    assert!(last.text.contains("3 attempts"), "{}", last.text);
    assert_eq!((game.connects(), game.refused()), (1, 1));
    assert_eq!(state(&portal), WorldState::Disconnected);
}

#[tokio::test(start_paused = true)]
async fn the_secret_waits_with_the_defaults() {
    let game = closing_game();
    let store = ScriptedStore::new(|n| match n {
        1 => Read::Gives(PW),
        _ => unreachable(),
    });
    let _portal = dropped(
        &game,
        &store,
        ResolvedWorld::new(world_name("alpha/aria")).reconnect,
    )
    .await;
    for (read, base) in (2..).zip([1, 4, 16, 64, 256, 600, 600]) {
        let wait = store.wait_after(read).await;
        assert!(starts_at(wait, base), "read {read} waited {wait:?}");
    }
}

#[tokio::test(start_paused = true)]
async fn a_failed_connect_after_failed_reads() {
    let game = closing_game();
    let store = ScriptedStore::new(|n| match n {
        2..=6 => unreachable(),
        _ => Read::Gives(PW),
    });
    let _portal = dropped(&game, &store, backoff(30)).await;
    game.refuse(REFUSE_ALL);
    // Read 7 gives the secret, and the game refuses its connect at once.
    let wait = store.wait_after(7).await;
    assert!(is_first(wait), "{wait:?}");
}

#[tokio::test(start_paused = true)]
async fn a_failed_read_after_failed_connects() {
    let game = closing_game();
    let store = ScriptedStore::new(|n| match n {
        2..=4 | 7 => unreachable(),
        _ => Read::Gives(PW),
    });
    let _portal = dropped(&game, &store, backoff(30)).await;
    game.refuse(REFUSE_ALL);
    let wait = store.wait_after(7).await;
    assert!(is_first(wait), "{wait:?}");
    assert_eq!(game.refused(), 3);
}

#[tokio::test(start_paused = true)]
async fn a_failed_read_after_a_connect_call() {
    let game = closing_game();
    let store = ScriptedStore::new(|n| match n {
        2..=4 | 6 => unreachable(),
        _ => Read::Gives(PW),
    });
    let portal = dropped(&game, &store, backoff(30)).await;
    failed_reads(&portal, 3).await;
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    game_connects(&game, 2).await;
    let wait = store.wait_after(6).await;
    assert!(is_first(wait), "{wait:?}");
}

#[tokio::test(start_paused = true)]
async fn the_event_names_the_next_attempt() {
    let game = closing_game();
    let store = ScriptedStore::new(|n| match n {
        1 => Read::Gives(PW),
        _ => unreachable(),
    });
    let portal = dropped(&game, &store, backoff(30)).await;
    let texts = failed_reads(&portal, 6).await;
    assert!(texts[0].contains("cannot reach the store"), "{}", texts[0]);
    assert!(
        texts[0].ends_with("the next attempt is in 1 s"),
        "{}",
        texts[0]
    );
    let long = ["10", "11", "12"].map(|minutes| format!("the next attempt is in {minutes} min"));
    assert!(
        long.iter().any(|end| texts[5].ends_with(end)),
        "{}",
        texts[5]
    );
}

#[tokio::test(start_paused = true)]
async fn each_cause_that_a_person_must_repair_stops() {
    let causes: [fn() -> Read; 6] = [
        || Read::Fails(SecretError::Missing(pw())),
        || Read::Gives(""),
        || Read::Fails(SecretError::NotUnicode(pw())),
        || Read::Gives("two\nlines"),
        || Read::Gives("****"),
        || {
            Read::Fails(SecretError::Refused {
                reference: pw(),
                cause: "the store asks for a person".to_owned(),
            })
        },
    ];
    for cause in causes {
        let game = closing_game();
        let store = ScriptedStore::new(move |n| match n {
            1 => Read::Gives(PW),
            _ => cause(),
        });
        let portal = dropped(&game, &store, backoff(30)).await;
        let texts = failed_reads(&portal, 1).await;
        assert_eq!(state(&portal), WorldState::Disconnected, "{texts:?}");
        let more = tokio::time::timeout(Duration::from_mins(20), store.started(3)).await;
        assert!(more.is_err(), "{texts:?}");
        assert_eq!(game.connects(), 1, "{texts:?}");
    }
}

// A command during the read of the password for an attempt.

/// A world whose first connection ended, and whose second read of the password runs and never
/// ends. Read 3 does what `third` says.
async fn reading(
    third: impl Fn() -> Read + Send + Sync + 'static,
) -> (Portal, ScriptedGame, Arc<ScriptedStore>) {
    let game = closing_game();
    let store = ScriptedStore::new(move |n| match n {
        2 => Read::Hangs,
        3 => third(),
        _ => Read::Gives(PW),
    });
    let portal = dropped(&game, &store, backoff(30)).await;
    store.started(2).await;
    assert_eq!(state(&portal), WorldState::Reconnecting);
    (portal, game, store)
}

#[tokio::test(start_paused = true)]
async fn disconnect_during_a_read() {
    let (portal, game, store) = reading(|| Read::Gives(PW)).await;
    let start = Instant::now();
    portal.disconnect(&world_name("alpha/aria")).await.unwrap();
    assert_eq!(start.elapsed(), Duration::ZERO);
    assert_eq!(
        (state(&portal), store.ended()),
        (WorldState::Disconnected, 1)
    );
    let more = tokio::time::timeout(Duration::from_mins(20), game.wait_for_connects(2)).await;
    assert!(more.is_err());
}

#[tokio::test(start_paused = true)]
async fn connect_during_a_read() {
    let (portal, game, store) = reading(|| Read::Gives(PW)).await;
    let start = Instant::now();
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    game_connects(&game, 2).await;
    assert_eq!((start.elapsed(), store.ended()), (Duration::ZERO, 1));
}

#[tokio::test(start_paused = true)]
async fn connect_during_a_read_with_a_store_that_fails() {
    let (portal, game, store) = reading(unreachable).await;
    let start = store.started(2).await;
    let refused = portal.connect(&world_name("alpha/aria")).await.unwrap_err();
    assert!(
        matches!(&refused, PortalError::NoSecret(_, reason) if reason.contains("env:PW")),
        "{refused:?}"
    );
    assert_eq!(
        (state(&portal), store.ended()),
        (WorldState::Reconnecting, 0)
    );
    let texts = failed_reads(&portal, 1).await;
    assert!(texts[0].contains("the time ran out"), "{texts:?}");
    assert_eq!(start.elapsed(), Duration::from_secs(60));
    assert_eq!(game.connects(), 1);
}

#[tokio::test(start_paused = true)]
async fn send_during_a_read() {
    let (portal, _game, _store) = reading(|| Read::Gives(PW)).await;
    let start = Instant::now();
    let refused = portal.send(&world_name("alpha/aria"), "hello").await;
    assert!(
        matches!(refused, Err(PortalError::NotConnected(_))),
        "{refused:?}"
    );
    assert_eq!(start.elapsed(), Duration::ZERO);
}

#[tokio::test(start_paused = true)]
async fn new_settings_during_a_read() {
    let (portal, game, store) = reading(|| Read::Gives(PW)).await;
    let new = ScriptedStore::new(|_| Read::Gives("other-pw"));
    let start = Instant::now();
    portal
        .replace(stored_setup(&game, &new, backoff(30)))
        .unwrap();
    game_connects(&game, 2).await;
    let login = game.wait_reads(|reads| reads.get(1).is_some_and(|reads| !reads.is_empty()));
    tokio::time::timeout(LONG_BOUND, login).await.unwrap();
    assert_eq!((start.elapsed(), store.ended()), (Duration::ZERO, 1));
    assert!(
        game.written()[1].starts_with(b"connect aria other-pw"),
        "{:?}",
        game.written()[1]
    );
}

#[tokio::test(start_paused = true)]
async fn a_removed_world_during_a_read() {
    let (portal, _game, store) = reading(|| Read::Gives(PW)).await;
    let start = Instant::now();
    portal.retire(&world_name("alpha/aria")).await.unwrap();
    assert_eq!((start.elapsed(), store.ended()), (Duration::ZERO, 1));
}

#[tokio::test(start_paused = true)]
async fn a_stop_during_a_read() {
    let (portal, _game, store) = reading(|| Read::Gives(PW)).await;
    let start = Instant::now();
    portal.stop().await;
    assert_eq!((start.elapsed(), store.ended()), (Duration::ZERO, 1));
    assert_eq!(state(&portal), WorldState::Disconnected);
}

#[tokio::test(start_paused = true)]
async fn reconnect_off_during_a_read() {
    let (portal, game, store) = reading(|| Read::Gives(PW)).await;
    let start = Instant::now();
    portal
        .replace(stored_setup(&game, &store, Reconnect::Off))
        .unwrap();
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Disconnected).await;
    assert_eq!((start.elapsed(), store.ended()), (Duration::ZERO, 1));
}

// A close after a quit command.

const QUIT: &str = "(?i)^quit$";

/// `alpha/aria` with no login, the quit pattern `pattern` and a reconnect.
fn quit_world(pattern: Option<&str>) -> ResolvedWorld {
    ResolvedWorld {
        quit_pattern: pattern.map(|pattern| QuitPattern::new(pattern).unwrap()),
        reconnect: backoff(30),
        ..ResolvedWorld::new(world_name("alpha/aria"))
    }
}

/// A portal whose world `world` is connected through `transport`.
async fn quitting(world: ResolvedWorld, transport: impl Transport) -> Portal {
    let (portal, _) = broken_world(WorldSetup::new(
        ResolvedWorld {
            autoconnect: true,
            ..world
        },
        None,
        Arc::new(transport),
    ))
    .await;
    portal
}

/// A portal whose world has the pattern [`QUIT`] and is connected to a game of `script`.
async fn quitting_on(script: Script) -> Portal {
    quitting(quit_world(Some(QUIT)), ScriptedGame::new(script)).await
}

async fn type_line(portal: &Portal, text: &str) {
    portal.send(&world_name("alpha/aria"), text).await.unwrap();
}

/// The state of the world after its disconnect event number `count`.
async fn state_after_drop(portal: &Portal, count: usize) -> WorldState {
    let seen = AtomicUsize::new(0);
    wait_event(portal, |event| {
        event.kind == EventKind::Disconnected && seen.fetch_add(1, Ordering::SeqCst) + 1 == count
    })
    .await;
    state(portal)
}

/// The state after `QUIT` and a close of the game `seconds` later.
async fn state_after_quit(seconds: u64) -> WorldState {
    let script = Script::new()
        .wait_for("QUIT\r\n")
        .silent_for(Duration::from_secs(seconds))
        .close();
    let portal = quitting_on(script).await;
    type_line(&portal, "QUIT").await;
    state_after_drop(&portal, 1).await
}

#[tokio::test(start_paused = true)]
async fn the_edge_of_the_quit_time() {
    assert_eq!(
        (state_after_quit(10).await, state_after_quit(11).await),
        (WorldState::Disconnected, WorldState::Reconnecting)
    );
}

#[tokio::test(start_paused = true)]
async fn a_line_after_the_quit_command() {
    let script = Script::new()
        .wait_for("QUIT\r\n")
        .wait_for("look\r\n")
        .close();
    let portal = quitting_on(script).await;
    type_line(&portal, "QUIT").await;
    type_line(&portal, "look").await;
    assert_eq!(state_after_drop(&portal, 1).await, WorldState::Disconnected);
}

#[tokio::test(start_paused = true)]
async fn later_lines_and_the_quit_time() {
    for (later, after) in [
        ("look", WorldState::Reconnecting),
        ("QUIT", WorldState::Disconnected),
    ] {
        let script = Script::new()
            .wait_for("QUIT\r\n")
            .silent_for(Duration::from_secs(6))
            .send("goodbye\r\n")
            .silent_for(Duration::from_secs(6))
            .close();
        let portal = quitting_on(script).await;
        type_line(&portal, "QUIT").await;
        line(&portal, "goodbye").await;
        type_line(&portal, later).await;
        assert_eq!(state_after_drop(&portal, 1).await, after, "{later}");
    }
}

#[tokio::test(start_paused = true)]
async fn a_line_that_only_holds_quit() {
    let portal = quitting_on(Script::new().wait_for("say quit\r\n").close()).await;
    type_line(&portal, "say quit").await;
    assert_eq!(state_after_drop(&portal, 1).await, WorldState::Reconnecting);
}

#[tokio::test(start_paused = true)]
async fn a_quit_whose_write_fails() {
    let portal = quitting(quit_world(Some(QUIT)), BrokenTransport::refusing_writes()).await;
    portal
        .send(&world_name("alpha/aria"), "QUIT")
        .await
        .unwrap_err();
    assert_eq!(state_after_drop(&portal, 1).await, WorldState::Disconnected);
    let text = &of_kind(&portal, EventKind::Disconnected)[0].text;
    assert!(text.starts_with("the connection failed:"), "{text}");
}

#[tokio::test(start_paused = true)]
async fn a_quit_whose_write_hangs() {
    let transport = BrokenTransport::stalling_writes();
    let stalled = transport.stalled();
    let portal = quitting(quit_world(Some(QUIT)), transport).await;
    // The write ends later than the quit time allows, as it does on a real clock.
    let late = async {
        stalled.notified().await;
        tokio::time::advance(Duration::from_secs(11)).await;
    };
    let aria = world_name("alpha/aria");
    let (sent, ()) = tokio::join!(portal.send(&aria, "QUIT"), late);
    sent.unwrap_err();
    assert_eq!(state_after_drop(&portal, 1).await, WorldState::Disconnected);
}

#[tokio::test(start_paused = true)]
async fn a_quit_while_the_journal_fails() {
    let journal = FlakyJournal::new();
    let script = Script::new()
        .send("Welcome, aria.\r\n")
        .wait_for("QUIT\r\n")
        .silent_for(Duration::from_secs(1))
        .close();
    let setup = WorldSetup::new(
        ResolvedWorld {
            autoconnect: true,
            ..quit_world(Some(QUIT))
        },
        None,
        Arc::new(ScriptedGame::new(script)),
    );
    let portal = started_on(journal.clone(), vec![setup]).await;
    // The last try comes 12.7 seconds after the write.
    journal.fail_next(7);
    let start = Instant::now();
    type_line(&portal, "QUIT").await;
    assert!(start.elapsed() > Duration::from_secs(10));
    assert_eq!(state_after_drop(&portal, 1).await, WorldState::Disconnected);
}

#[tokio::test(start_paused = true)]
async fn an_anti_idle_quit_reconnects() {
    let world = ResolvedWorld {
        anti_idle: AntiIdle::new(AntiIdleMode::Idle, Some("QUIT".to_owned()), 20).unwrap(),
        ..quit_world(Some(QUIT))
    };
    let game = ScriptedGame::new(Script::new().wait_for("QUIT\r\n").close());
    let portal = quitting(world, game).await;
    assert_eq!(state_after_drop(&portal, 1).await, WorldState::Reconnecting);
}

#[tokio::test(start_paused = true)]
async fn a_world_with_no_quit_pattern_reconnects() {
    let game = ScriptedGame::new(Script::new().wait_for("QUIT\r\n").close());
    let portal = quitting(quit_world(None), game).await;
    type_line(&portal, "QUIT").await;
    assert_eq!(state_after_drop(&portal, 1).await, WorldState::Reconnecting);
}

#[tokio::test(start_paused = true)]
async fn a_quit_on_an_earlier_connection() {
    // The second connection opens and closes in the 10 seconds after the quit command.
    let portal = quitting_on(Script::new().silent_for(Duration::from_secs(1)).close()).await;
    type_line(&portal, "QUIT").await;
    assert_eq!(state_after_drop(&portal, 1).await, WorldState::Disconnected);
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    assert_eq!(state_after_drop(&portal, 2).await, WorldState::Reconnecting);
}

/// A quit pattern that passes the limit of steps on [`LONG_LINE`].
const SLOW_QUIT: &str = r"^(a|aa)+\1b";

const LONG_LINE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

#[tokio::test(start_paused = true)]
async fn a_quit_pattern_over_the_limit() {
    let sent = format!("{LONG_LINE}\r\n");
    let game = ScriptedGame::new(
        Script::new()
            .wait_for(&sent)
            .wait_for(&sent)
            .send("both\r\n"),
    );
    let portal = quitting(quit_world(Some(SLOW_QUIT)), game).await;
    type_line(&portal, LONG_LINE).await;
    type_line(&portal, LONG_LINE).await;
    line(&portal, "both").await;
    let errors = of_kind(&portal, EventKind::ScriptError);
    assert_eq!(errors.len(), 1, "{errors:#?}");
    assert!(
        errors[0].text.contains("quit_pattern"),
        "{}",
        errors[0].text
    );
    assert!(!errors[0].text.contains(LONG_LINE), "{}", errors[0].text);
}

#[tokio::test(start_paused = true)]
async fn a_new_quit_pattern_after_one_that_failed() {
    let script = Script::new()
        .wait_for(format!("{LONG_LINE}\r\n"))
        .wait_for("QUIT\r\n")
        .close();
    let portal = quitting(quit_world(Some(SLOW_QUIT)), ScriptedGame::new(script)).await;
    type_line(&portal, LONG_LINE).await;
    assert_eq!(of_kind(&portal, EventKind::ScriptError).len(), 1);
    portal
        .replace(WorldSetup::new(
            quit_world(Some(QUIT)),
            None,
            Arc::new(ScriptedGame::new(Script::new())),
        ))
        .unwrap();
    type_line(&portal, "QUIT").await;
    assert_eq!(state_after_drop(&portal, 1).await, WorldState::Disconnected);
}

/// Whether a new port of `alpha/aria` waits for the next connect.
async fn a_new_port_waits(portal: &Portal, port: u16) -> bool {
    let world = ResolvedWorld {
        port,
        ..quit_world(None)
    };
    let game = ScriptedGame::new(Script::new());
    portal
        .replace(WorldSetup::new(world, None, Arc::new(game)))
        .unwrap();
    portal.settings_wait(&world_name("alpha/aria")).await
}

#[tokio::test(start_paused = true)]
async fn settings_wait_only_for_the_end_of_a_connection() {
    let portal = quitting(quit_world(None), ScriptedGame::new(Script::new())).await;
    let aria = world_name("alpha/aria");
    assert!(a_new_port_waits(&portal, 4201).await);
    portal.disconnect(&aria).await.unwrap();
    assert!(!portal.settings_wait(&aria).await);
    assert!(!a_new_port_waits(&portal, 4202).await);
}

#[tokio::test(start_paused = true)]
async fn the_error_of_a_quit_pattern_follows_the_write() {
    let portal = quitting(
        quit_world(Some(SLOW_QUIT)),
        BrokenTransport::refusing_writes(),
    )
    .await;
    portal
        .send(&world_name("alpha/aria"), LONG_LINE)
        .await
        .unwrap_err();
    // The failed write records the disconnect, so the error after it came after the write.
    let kinds: Vec<_> = events(&portal)
        .into_iter()
        .map(|event| event.kind)
        .collect();
    assert_eq!(
        kinds,
        [
            EventKind::Connected,
            EventKind::Disconnected,
            EventKind::ScriptError
        ]
    );
}
