//! The scenarios of hooks and handlers, with the depth limit and the rate limit.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use mu_core::telnet::{IAC, NOP};
use mu_core::world::{LayerOrigin, Script};
use mu_core::{
    AntiIdle, AntiIdleMode, Backoff, Command, DEPTH_LIMIT, Envelope, Event, EventKind, Framer,
    Handler, Hook, HookAction, IDLE_LINE_BREAK_ERROR, Inbound, Keepalive, LineBreak, LineFramer,
    LuaHost, MemoryJournal, Note, Origin, PlayerLine, Portal, QuitPattern, Reconnect,
    ResolvedWorld, Secret, Source, WorldSetup, WorldState, WorldStatus,
};
use mu_fake_server::{FakeGame, FakeTransport, ScriptedGame};

use support::*;

mod support;

const PW: &str = "s3cret-pw";

/// The rate limit of the spec: 20 commands from handlers in one second.
const RATE: usize = 20;

/// The depth limit of the spec.
const DEPTH: usize = 8;

struct GameHook {
    on: &'static str,
    action: HookAction,
}

impl Hook for GameHook {
    fn on_game_line(&self, line: &str) -> HookAction {
        if line.contains(self.on) {
            self.action.clone()
        } else {
            HookAction::Pass
        }
    }
}

/// Gags each game line that contains `on`.
fn game_gag(on: &'static str) -> GameHook {
    GameHook {
        on,
        action: HookAction::Gag,
    }
}

struct PlayerHook {
    from: &'static str,
    action: HookAction,
}

impl Hook for PlayerHook {
    fn on_player_line(&self, line: PlayerLine<'_>, _notes: &mut Vec<Note>) -> HookAction {
        if line.text == self.from {
            self.action.clone()
        } else {
            HookAction::Pass
        }
    }
}

fn send(world: &str, text: &str) -> Command {
    Command::Send {
        world: world_name(world),
        text: text.to_owned(),
    }
}

fn emit(text: &str) -> Envelope {
    Envelope {
        command: Command::Emit {
            world: world_name("alpha/aria"),
            text: text.to_owned(),
        },
        origin: Origin::Script,
        depth: 0,
    }
}

fn count_lines(lines: &[String], text: &str) -> usize {
    lines.iter().filter(|line| *line == text).count()
}

#[tokio::test(start_paused = true)]
async fn hook_gags_game_line() {
    let (aria, game) = world("alpha/aria", PW);
    let portal = started(vec![aria.with_hook(Arc::new(game_gag("spam")))]).await;
    assert!(game.say("buy spam now"));
    assert!(game.say("hello"));
    wait_event(&portal, |event| {
        event.kind == EventKind::Line && event.text == "hello"
    })
    .await;
    assert!(
        events(&portal)
            .iter()
            .all(|event| !event.text.contains("spam"))
    );
}

#[tokio::test(start_paused = true)]
async fn hook_replaces_player_line() {
    let hook = PlayerHook {
        from: "hi",
        action: HookAction::Change {
            text: Some("say hi".to_owned()),
            streams: None,
        },
    };
    let (aria, game) = world("alpha/aria", PW);
    let portal = started(vec![aria.with_hook(Arc::new(hook))]).await;
    let seq = portal
        .send(&world_name("alpha/aria"), "hi")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(game.wait_for_lines(2).await[1], "say hi");
    let event = wait_event(&portal, |event| event.seq == seq).await;
    assert_eq!(
        (event.kind, event.text.as_str()),
        (EventKind::Input, "say hi")
    );
}

#[tokio::test(start_paused = true)]
async fn hook_gags_player_line() {
    let hook = PlayerHook {
        from: "secret plan",
        action: HookAction::Gag,
    };
    let (aria, game) = world("alpha/aria", PW);
    let portal = started(vec![aria.with_hook(Arc::new(hook))]).await;
    assert_eq!(
        portal.send(&world_name("alpha/aria"), "secret plan").await,
        Ok(None)
    );
    idle(&portal).await;
    assert_eq!(game.lines().len(), 1);
    assert!(
        events(&portal)
            .iter()
            .all(|event| !event.text.contains("secret plan"))
    );
}

#[tokio::test(start_paused = true)]
async fn handler_answers_line() {
    let handler = on(|event| {
        if event.kind == EventKind::Line && event.text == "Hello?" {
            vec![send("alpha/aria", "wave")]
        } else {
            Vec::new()
        }
    });
    let (aria, game) = world("alpha/aria", PW);
    let portal = started(vec![aria.with_handler(handler)]).await;
    assert!(game.say("Hello?"));
    assert_eq!(game.wait_for_lines(2).await[1], "wave");
    let event = wait_event(&portal, |event| event.kind == EventKind::Input).await;
    assert_eq!(
        (event.text.as_str(), event.source),
        ("wave", Source::Script)
    );
}

/// A portal whose server handler emits each custom event again, so that a loop runs to the
/// depth limit.
fn echo_custom_loop() -> Portal {
    let echo_custom = on(|event| {
        if event.kind == EventKind::Custom {
            vec![Command::Emit {
                world: event.world.clone(),
                text: event.text.clone(),
            }]
        } else {
            Vec::new()
        }
    });
    let (aria, _) = world("alpha/aria", PW);
    portal(vec![aria], vec![echo_custom])
}

#[tokio::test(start_paused = true)]
async fn handler_loop_stops_at_depth_limit() {
    let portal = echo_custom_loop();
    portal.submit(emit("ping")).await.unwrap();
    let error = wait_event(&portal, |event| event.kind == EventKind::ScriptError).await;
    idle(&portal).await;
    assert_eq!(of_kind(&portal, EventKind::Custom).len(), 1 + DEPTH);
    let errors = of_kind(&portal, EventKind::ScriptError);
    assert_eq!(errors.len(), 1);
    assert!(error.text.contains("depth limit"));
}

#[tokio::test(start_paused = true)]
async fn handler_on_every_event_stops() {
    let answer_all = on(|event| {
        vec![Command::Emit {
            world: event.world.clone(),
            text: "again".to_owned(),
        }]
    });
    let (aria, _) = world("alpha/aria", PW);
    let portal = portal(vec![aria], vec![answer_all]);
    portal.submit(emit("ping")).await.unwrap();
    let error = wait_event(&portal, |event| event.kind == EventKind::ScriptError).await;
    idle(&portal).await;
    assert_eq!(of_kind(&portal, EventKind::ScriptError).len(), 1);
    assert_eq!(portal.journal().last(), error.seq);
}

/// A world whose handler sends `again` for each echo of the game.
fn again_loop() -> (mu_core::WorldSetup, mu_fake_server::FakeGame) {
    let handler = on(|event| {
        if event.kind == EventKind::Line && event.text.starts_with("You say") {
            vec![send("alpha/aria", "again")]
        } else {
            Vec::new()
        }
    });
    let (aria, game) = world("alpha/aria", PW);
    (aria.with_handler(handler), game)
}

#[tokio::test(start_paused = true)]
async fn handler_loop_through_game_is_rate_limited() {
    let (aria, game) = again_loop();
    let portal = started(vec![aria]).await;
    let start = tokio::time::Instant::now();
    portal
        .send(&world_name("alpha/aria"), "start")
        .await
        .unwrap();
    wait_event(&portal, |event| event.kind == EventKind::ScriptError).await;
    assert!(start.elapsed() < Duration::from_secs(1));
    idle(&portal).await;
    assert_eq!(count_lines(&game.lines(), "again"), RATE);
    assert_eq!(of_kind(&portal, EventKind::ScriptError).len(), 1);
}

#[tokio::test(start_paused = true)]
async fn rate_limit_refills() {
    let (aria, game) = again_loop();
    let portal = started(vec![aria]).await;
    portal
        .send(&world_name("alpha/aria"), "start")
        .await
        .unwrap();
    wait_event(&portal, |event| event.kind == EventKind::ScriptError).await;
    let mut right_after = emit("dropped");
    right_after.command = send("alpha/aria", "again");
    assert_eq!(portal.submit(right_after).await, Ok(None));
    assert_eq!(count_lines(&game.lines(), "again"), RATE);

    tokio::time::advance(Duration::from_millis(50)).await;
    portal
        .send(&world_name("alpha/aria"), "start")
        .await
        .unwrap();
    // The login, `start`, the burst, the second `start` and one `again` from the new budget.
    game.wait_for_lines(RATE + 4).await;
    idle(&portal).await;
    assert_eq!(count_lines(&game.lines(), "again"), RATE + 1);
}

#[tokio::test(start_paused = true)]
async fn two_drops_give_one_script_error() {
    let burst = on(move |event| {
        if event.kind == EventKind::Line && event.text == "go" {
            (0..22).map(|_| send("alpha/aria", "x")).collect()
        } else {
            Vec::new()
        }
    });
    let (aria, game) = world("alpha/aria", PW);
    let portal = started(vec![aria.with_handler(burst)]).await;
    assert!(game.say("go"));
    wait_event(&portal, |event| event.kind == EventKind::ScriptError).await;
    idle(&portal).await;
    assert_eq!(count_lines(&game.lines(), "x"), RATE);
    assert_eq!(of_kind(&portal, EventKind::ScriptError).len(), 1);
}

#[tokio::test(start_paused = true)]
async fn world_handler_skips_script_error() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let counter = {
        let seen = Arc::clone(&seen);
        on(move |event| {
            seen.lock().unwrap().push(event.kind);
            Vec::new()
        })
    };
    let (aria, _) = world("alpha/aria", PW);
    let portal = portal(vec![aria.with_handler(counter)], Vec::new());
    let mut too_deep = emit("deep");
    too_deep.depth = DEPTH_LIMIT + 1;
    portal.submit(too_deep).await.unwrap();
    portal.submit(emit("shallow")).await.unwrap();
    assert_eq!(of_kind(&portal, EventKind::ScriptError).len(), 1);
    assert_eq!(*seen.lock().unwrap(), [EventKind::Custom]);
}

#[tokio::test(start_paused = true)]
async fn handler_connect_has_source_system() {
    let reconnect = on(|event| {
        if event.kind == EventKind::Disconnected {
            vec![Command::Connect {
                world: event.world.clone(),
            }]
        } else {
            Vec::new()
        }
    });
    let (aria, _) = world("alpha/aria", PW);
    let portal = started(vec![aria.with_handler(reconnect)]).await;
    portal
        .send(&world_name("alpha/aria"), "@drop")
        .await
        .unwrap();
    let gone = wait_event(&portal, |event| event.kind == EventKind::Disconnected).await;
    let back = wait_event(&portal, |event| {
        event.seq > gone.seq && event.kind == EventKind::Connected
    })
    .await;
    assert_eq!(back.source, Source::System);
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Connected).await;
}

async fn line_break_from_hook(text: &str) {
    let hook = PlayerHook {
        from: "hi",
        action: HookAction::Change {
            text: Some(text.to_owned()),
            streams: None,
        },
    };
    let (aria, game) = world("alpha/aria", PW);
    let portal = started(vec![aria.with_hook(Arc::new(hook))]).await;
    assert_eq!(portal.send(&world_name("alpha/aria"), "hi").await, Ok(None));
    idle(&portal).await;
    assert_eq!(game.lines().len(), 1, "only the login reached the game");
    assert_eq!(of_kind(&portal, EventKind::ScriptError).len(), 1);
    assert_eq!(of_kind(&portal, EventKind::Input), []);
}

#[tokio::test(start_paused = true)]
async fn hook_line_break_is_dropped() {
    line_break_from_hook("say hi\nsay bye").await;
    line_break_from_hook("say hi\rsay bye").await;
}

/// A hook that keeps each player line that it gets.
struct Recorder(Arc<Mutex<Vec<String>>>);

impl Hook for Recorder {
    fn on_player_line(&self, line: PlayerLine<'_>, _notes: &mut Vec<Note>) -> HookAction {
        self.0.lock().unwrap().push(line.text.to_owned());
        HookAction::Pass
    }
}

#[tokio::test(start_paused = true)]
async fn hook_sees_the_joined_line() {
    let lines = Arc::new(Mutex::new(Vec::new()));
    let (aria, _) = world_joining("alpha/aria", PW, "%r");
    let hook = Recorder(Arc::clone(&lines));
    let portal = started(vec![aria.with_hook(Arc::new(hook))]).await;
    portal
        .send(&world_name("alpha/aria"), "one\ntwo")
        .await
        .unwrap();
    assert_eq!(*lines.lock().unwrap(), ["one%rtwo"]);
}

/// A line framer that sends each line in capitals.
struct Shout(LineFramer);

impl Framer for Shout {
    fn feed(&mut self, bytes: &[u8]) -> Vec<Inbound> {
        self.0.feed(bytes)
    }

    fn encode(&self, line: &str) -> Vec<u8> {
        self.0.encode(&line.to_uppercase())
    }
}

#[tokio::test(start_paused = true)]
async fn world_uses_its_framer() {
    let (aria, game) = world("alpha/aria", PW);
    let made = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&made);
    let aria = aria.with_framer(Arc::new(move || {
        count.fetch_add(1, Ordering::Relaxed);
        Box::new(Shout(LineFramer::new()))
    }));
    let portal = portal(vec![aria], Vec::new());
    portal.connect_at_start().await;
    let login = format!("CONNECT ARIA {}", PW.to_uppercase());
    assert_eq!(game.wait_for_lines(1).await[0], login);
    // A new connection gets a new framer from the same factory.
    portal.disconnect(&world_name("alpha/aria")).await.unwrap();
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Disconnected).await;
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    assert_eq!(game.wait_for_lines(2).await, [login.clone(), login]);
    assert_eq!(made.load(Ordering::Relaxed), 2);
}

/// A server handler that records each event it sees.
fn recorder() -> (Arc<dyn Handler>, Arc<Mutex<Vec<Event>>>) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let handler = {
        let seen = Arc::clone(&seen);
        on(move |event| {
            seen.lock().unwrap().push(event.clone());
            Vec::new()
        })
    };
    (handler, seen)
}

fn seqs(events: &[Event]) -> Vec<u64> {
    events.iter().map(|event| event.seq.0).collect()
}

#[tokio::test(start_paused = true)]
async fn server_handler_sees_every_world() {
    let (handler, seen) = recorder();
    let (aria, _) = world("alpha/aria", PW);
    let (bryn, _) = world("beta/bryn", PW);
    let portal = portal(vec![aria, bryn], vec![handler]);
    portal.connect_at_start().await;
    for greeting in ["Welcome, aria.", "Welcome, bryn."] {
        wait_event(&portal, |event| event.text == greeting).await;
    }
    idle(&portal).await;
    let seen = seen.lock().unwrap().clone();
    assert_eq!(seqs(&seen), seqs(&events(&portal)));
    for world in ["alpha/aria", "beta/bryn"] {
        assert!(
            seen.iter().any(|event| event.world == world_name(world)),
            "{world}"
        );
    }
}

#[tokio::test(start_paused = true)]
async fn server_handler_resumes_after_lag() {
    // A world handler answers one event with ten, all before the server handler runs, so
    // the server handler falls behind a live channel of four events.
    let burst = on(|event| {
        if event.kind == EventKind::Custom && event.text == "burst" {
            (0..10)
                .map(|n| Command::Emit {
                    world: event.world.clone(),
                    text: n.to_string(),
                })
                .collect()
        } else {
            Vec::new()
        }
    });
    let (handler, seen) = recorder();
    let (aria, _) = world("alpha/aria", PW);
    let portal = Portal::start(
        Arc::new(MemoryJournal::new(4).unwrap()),
        vec![aria.with_handler(burst)],
        vec![handler],
    );
    portal.submit(emit("burst")).await.unwrap();
    idle(&portal).await;
    let seen = seqs(&seen.lock().unwrap());
    assert_eq!(
        seen,
        (1..=11).collect::<Vec<_>>(),
        "each event once, in order"
    );
}

#[tokio::test(start_paused = true)]
async fn handler_cannot_connect_after_stop() {
    let (aria, _) = world("alpha/aria", PW);
    let reconnect = on(|event| {
        if event.kind == EventKind::Disconnected {
            vec![Command::Connect {
                world: event.world.clone(),
            }]
        } else {
            Vec::new()
        }
    });
    let portal = started(vec![aria.with_handler(reconnect)]).await;
    portal.stop().await;
    idle(&portal).await;
    let connects = of_kind(&portal, EventKind::Connected).len();
    assert_eq!(connects, 1, "the handler brought the world back up");
    assert_eq!(
        portal.worlds(),
        [(
            world_name("alpha/aria"),
            WorldStatus::of(WorldState::Disconnected)
        )]
    );
}

#[tokio::test(start_paused = true)]
async fn stray_mark_is_ignored() {
    let (aria, game) = world("alpha/aria", PW);
    let aria = aria.with_framer(on_line("mark", || Inbound::Mark));
    let portal = started(vec![aria]).await;
    assert!(game.say("mark"));
    assert!(game.say("after"));
    wait_event(&portal, |event| {
        event.kind == EventKind::Line && event.text == "after"
    })
    .await;
    assert_eq!(
        portal.worlds(),
        [(
            world_name("alpha/aria"),
            WorldStatus::of(WorldState::Connected)
        )]
    );
}

/// A line framer that gives `becomes` for the game line `trigger`.
struct OnLine {
    inner: LineFramer,
    trigger: &'static str,
    becomes: fn() -> Inbound,
}

impl Framer for OnLine {
    fn feed(&mut self, bytes: &[u8]) -> Vec<Inbound> {
        self.inner
            .feed(bytes)
            .into_iter()
            .map(|inbound| match inbound {
                Inbound::Line(line) if line == self.trigger => (self.becomes)(),
                other => other,
            })
            .collect()
    }

    fn encode(&self, line: &str) -> Vec<u8> {
        self.inner.encode(line)
    }

    fn mark(&self) -> Vec<u8> {
        self.inner.mark()
    }
}

fn on_line(trigger: &'static str, becomes: fn() -> Inbound) -> mu_core::NewFramer {
    Arc::new(move || {
        Box::new(OnLine {
            inner: LineFramer::new(),
            trigger,
            becomes,
        })
    })
}

fn reply_on_ask() -> mu_core::NewFramer {
    on_line("ask", || Inbound::Reply(b"reply\n".to_vec()))
}

#[tokio::test(start_paused = true)]
async fn reply_of_the_framer_reaches_the_game() {
    let (aria, game) = world("alpha/aria", PW);
    let portal = started(vec![aria.with_framer(reply_on_ask())]).await;
    assert!(game.say("ask"));
    assert_eq!(game.wait_for_lines(2).await[1], "reply");
    idle(&portal).await;
    assert!(events(&portal).iter().all(|event| event.text != "ask"));
    assert_eq!(
        portal.worlds(),
        [(
            world_name("alpha/aria"),
            WorldStatus::of(WorldState::Connected)
        )]
    );
}

#[tokio::test(start_paused = true)]
async fn failed_reply_write_ends_the_connection() {
    // The write of the mark gets through. Then the game says `ask` and `after` in one read, and
    // the write of the reply fails. The line after the reply still counts, before the drop.
    let transport = BrokenTransport::after_writes(1, b"ask\nafter\n");
    let (portal, _) = broken_world(bare_world(transport).with_framer(reply_on_ask())).await;
    assert_eq!(try_idle(&portal).await, Ok(()));
    let tail: Vec<(EventKind, String)> = events(&portal)
        .into_iter()
        .filter(|event| matches!(event.kind, EventKind::Line | EventKind::Disconnected))
        .map(|event| (event.kind, event.text))
        .collect();
    assert_eq!(
        tail,
        [
            (EventKind::Line, "after".to_owned()),
            (
                EventKind::Disconnected,
                "the connection failed: broken pipe".to_owned()
            )
        ]
    );
    assert_eq!(
        portal.worlds(),
        [(
            world_name("alpha/aria"),
            WorldStatus::of(WorldState::Disconnected)
        )]
    );
}

#[tokio::test(start_paused = true)]
async fn wait_covers_server_handler_loop() {
    let portal = echo_custom_loop();
    as_task(async move {
        portal.submit(emit("ping")).await.unwrap();
        idle(&portal).await;
        assert_eq!(of_kind(&portal, EventKind::Custom).len(), 1 + DEPTH);
        assert_eq!(of_kind(&portal, EventKind::ScriptError).len(), 1);
    })
    .await;
}

/// A hook that gives `action` to each game line that contains `on`.
fn streams(names: &[&str]) -> mu_config::stream::Streams {
    mu_config::stream::Streams::new(
        names
            .iter()
            .map(|name| mu_config::stream::StreamName::stored(name).unwrap()),
    )
    .unwrap()
}

fn set_streams(names: &[&str]) -> HookAction {
    HookAction::Change {
        text: None,
        streams: Some(streams(names)),
    }
}

/// The game line `text` of `alpha/aria`, once the portal records it.
async fn game_line(portal: &Portal, text: &str) -> Event {
    wait_event(portal, |event| {
        event.kind == EventKind::Line && event.text == text
    })
    .await
}

const WHO_RULE: &str = r#"
[rules.who]
pattern = '^You say, "WHO'
until = 'End"$'
stream = "who"
"#;

#[tokio::test(start_paused = true)]
async fn a_wider_cut_in_the_session() {
    let rules = "match_kib = 32\n[rules.end]\npattern = 'b\"$'\nstream = \"x\"\n";
    let (aria, _game) = world_with_rules("alpha/aria", PW, rules);
    let portal = started(vec![aria]).await;
    let text = format!("{}b", "a".repeat(9000));
    portal.send(&world_name("alpha/aria"), &text).await.unwrap();
    let event = game_line(&portal, &format!("You say, \"{text}\"")).await;
    assert_eq!(event.streams, streams(&["x"]));
}

#[tokio::test(start_paused = true)]
async fn a_hook_sets_the_streams() {
    let rule = "[rules.chat]\npattern = 'hi'\nstream = \"chat\"\n";
    let (aria, _game) = world_with_rules("alpha/aria", PW, rule);
    let hook = GameHook {
        on: "hi",
        action: set_streams(&["pages"]),
    };
    let portal = started(vec![aria.with_hook(Arc::new(hook))]).await;
    portal.send(&world_name("alpha/aria"), "hi").await.unwrap();
    let event = game_line(&portal, "You say, \"hi\"").await;
    assert_eq!(event.streams, streams(&["pages"]));
}

/// Runs a hook that gives each game line with `hi` the streams `names`, on two lines. Asserts
/// that both lines go to `main`, and that the one script error names `reserved`.
async fn refuses_the_stream_of_a_hook(names: &[&str], reserved: &str) {
    let (aria, _game) = world_with_rules("alpha/aria", PW, "");
    let hook = GameHook {
        on: "hi",
        action: set_streams(names),
    };
    let portal = started(vec![aria.with_hook(Arc::new(hook))]).await;
    portal
        .send(&world_name("alpha/aria"), "hi one")
        .await
        .unwrap();
    portal
        .send(&world_name("alpha/aria"), "hi two")
        .await
        .unwrap();
    let first = game_line(&portal, "You say, \"hi one\"").await;
    let second = game_line(&portal, "You say, \"hi two\"").await;
    assert_eq!(
        (first.streams, second.streams),
        (streams(&["main"]), streams(&["main"]))
    );
    let errors = of_kind(&portal, EventKind::ScriptError);
    assert!(
        errors.len() == 1 && errors[0].text.contains(reserved),
        "{errors:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_hook_cannot_name_the_notices() {
    refuses_the_stream_of_a_hook(&["notices", "pages"], "notices").await;
}

#[tokio::test(start_paused = true)]
async fn a_hook_cannot_name_sent() {
    refuses_the_stream_of_a_hook(&["pages", "sent"], "sent").await;
}

#[tokio::test(start_paused = true)]
async fn a_hook_cannot_name_an_internal_stream() {
    refuses_the_stream_of_a_hook(&["pages", "__player_names"], "__player_names").await;
}

#[tokio::test(start_paused = true)]
async fn a_capture_cannot_name_an_internal_stream() {
    let rule = "[rules.hid]\npattern = '^You say, \"in (\\S+)\"'\nstream = \"$1\"\n";
    let (aria, _game) = world_with_rules("alpha/aria", PW, rule);
    let portal = started(vec![aria]).await;
    portal
        .send(&world_name("alpha/aria"), "in __player_names")
        .await
        .unwrap();
    let event = game_line(&portal, "You say, \"in __player_names\"").await;
    assert_eq!(
        (
            event.streams,
            of_kind(&portal, EventKind::ScriptError).len()
        ),
        (streams(&["main"]), 1)
    );
}

#[tokio::test(start_paused = true)]
async fn a_rule_never_puts_the_password_in_a_stream() {
    let rule = "[rules.pw]\npattern = '^You say, \"pw (\\S+)\"'\nstream = \"$1\"\n";
    let (aria, _game) = world_with_rules("alpha/aria", PW, rule);
    let portal = started(vec![aria]).await;
    portal
        .send(&world_name("alpha/aria"), "pw s3cret-pw")
        .await
        .unwrap();
    let event = game_line(&portal, "You say, \"pw ****\"").await;
    let leaked = events(&portal).iter().any(|event| {
        event.text.contains(PW) || event.streams.names().iter().any(|name| name.as_str() == PW)
    });
    assert_eq!((event.streams, leaked), (streams(&["main"]), false));
}

#[tokio::test(start_paused = true)]
async fn a_hook_rewrites_and_sets_the_streams() {
    let (aria, _game) = world("alpha/aria", PW);
    let hook = GameHook {
        on: "hi",
        action: HookAction::Change {
            text: Some("HI".to_owned()),
            streams: Some(streams(&["pages", "main"])),
        },
    };
    let portal = started(vec![aria.with_hook(Arc::new(hook))]).await;
    portal.send(&world_name("alpha/aria"), "hi").await.unwrap();
    let event = game_line(&portal, "HI").await;
    assert_eq!(event.streams, streams(&["pages", "main"]));
}

#[tokio::test(start_paused = true)]
async fn a_player_hook_with_streams_keeps_main() {
    let (aria, _game) = world("alpha/aria", PW);
    let hook = PlayerHook {
        from: "hi",
        action: set_streams(&["pages"]),
    };
    let portal = started(vec![aria.with_hook(Arc::new(hook))]).await;
    let seq = portal
        .send(&world_name("alpha/aria"), "hi")
        .await
        .unwrap()
        .unwrap();
    let event = wait_event(&portal, |event| event.seq == seq).await;
    assert_eq!(
        (event.kind, event.streams),
        (EventKind::Input, mu_config::stream::Streams::main())
    );
}

#[tokio::test(start_paused = true)]
async fn a_hook_during_a_capture_keeps_its_streams() {
    let (aria, _game) = world_with_rules("alpha/aria", PW, WHO_RULE);
    let hook = GameHook {
        on: "mid",
        action: set_streams(&["pages"]),
    };
    let portal = started(vec![aria.with_hook(Arc::new(hook))]).await;
    for text in ["WHO", "mid", "after"] {
        portal.send(&world_name("alpha/aria"), text).await.unwrap();
    }
    let after = game_line(&portal, "You say, \"after\"").await;
    let mid = game_line(&portal, "You say, \"mid\"").await;
    assert_eq!(
        (mid.streams, after.streams),
        (streams(&["pages"]), streams(&["who"]))
    );
}

#[tokio::test(start_paused = true)]
async fn a_gagged_line_ends_a_capture() {
    let (aria, _game) = world_with_rules("alpha/aria", PW, WHO_RULE);
    let portal = started(vec![aria.with_hook(Arc::new(game_gag("End")))]).await;
    for text in ["WHO", "End", "after"] {
        portal.send(&world_name("alpha/aria"), text).await.unwrap();
    }
    let after = game_line(&portal, "You say, \"after\"").await;
    let ended = events(&portal)
        .iter()
        .any(|event| event.kind == EventKind::Line && event.text.contains("End"));
    assert_eq!(
        (after.streams, ended),
        (mu_config::stream::Streams::main(), false)
    );
}

fn refuse(text: &str) -> HookAction {
    HookAction::Refuse {
        text: text.to_owned(),
    }
}

/// The kinds of the events of `portal` that a line of input can make.
fn input_kinds(portal: &Portal) -> Vec<EventKind> {
    let of_input = [EventKind::Input, EventKind::Echo, EventKind::ScriptError];
    events(portal)
        .into_iter()
        .map(|event| event.kind)
        .filter(|kind| of_input.contains(kind))
        .collect()
}

#[tokio::test(start_paused = true)]
async fn a_hook_refuses_a_player_line() {
    let hook = PlayerHook {
        from: "secret plan",
        action: refuse("not here"),
    };
    let (aria, game) = world("alpha/aria", PW);
    let portal = started(vec![aria.with_hook(Arc::new(hook))]).await;
    let reply = portal.send(&world_name("alpha/aria"), "secret plan").await;
    assert_eq!(reply, Ok(None));
    idle(&portal).await;
    assert_eq!(game.lines().len(), 1, "only the login reached the game");
    assert_eq!(input_kinds(&portal), [EventKind::Echo]);
    let echo = &of_kind(&portal, EventKind::Echo)[0];
    assert_eq!(
        (echo.text.as_str(), echo.source),
        ("not here: secret plan", Source::Script)
    );
}

#[tokio::test(start_paused = true)]
async fn a_hook_refuses_a_line_from_the_game() {
    let hook = GameHook {
        on: "spam",
        action: refuse("not here"),
    };
    let (aria, game) = world("alpha/aria", PW);
    let portal = started(vec![aria.with_hook(Arc::new(hook))]).await;
    assert!(game.say("buy spam now"));
    wait_event(&portal, |event| {
        event.kind == EventKind::Line && event.text == "buy spam now"
    })
    .await;
    assert_eq!(input_kinds(&portal), []);
}

/// The host of the Lua scripts `scripts`, each a name and a text, with the notes of its load.
fn lua_host(scripts: &[(&str, &str)]) -> (Arc<dyn Hook>, Vec<Note>) {
    let scripts = scripts.iter().map(|(name, text)| Script {
        name: (*name).to_owned(),
        origin: LayerOrigin::File(format!("scripts/global/{name}.lua")),
        text: text.as_bytes().to_vec(),
    });
    let world = ResolvedWorld {
        scripts: scripts.collect(),
        ..ResolvedWorld::new(world_name("alpha/aria"))
    };
    let (host, notes) = LuaHost::load(
        &world,
        &mu_core::IdCell::fixed(world.name.clone(), mu_core::Ulid::nil()),
    );
    (Arc::new(host), notes)
}

/// The world `alpha/aria` of [`world`] with the one Lua script `a`.
fn lua_world(script: &str) -> (WorldSetup, FakeGame) {
    let (aria, game) = world("alpha/aria", PW);
    let (host, notes) = lua_host(&[("a", script)]);
    (aria.with_hook(host).with_notes(notes), game)
}

/// The world of [`lua_world`], connected, whose script `a` has the input function body `body`.
async fn lua_started(body: &str) -> (Portal, FakeGame) {
    let script = format!("mu.on_input(function(line, origin) {body} end)");
    let (aria, game) = lua_world(&script);
    (started(vec![aria]).await, game)
}

/// Sends `text` to `alpha/aria`, and gives the reply after the world did all its work.
async fn sent(portal: &Portal, text: &str) -> Result<Option<mu_core::Seq>, mu_core::PortalError> {
    let reply = portal.send(&world_name("alpha/aria"), text).await;
    idle(portal).await;
    reply
}

#[tokio::test(start_paused = true)]
async fn a_refusal_in_a_session() {
    let body = "if line:sub(1, 2) == 'p ' then return mu.refuse('no pose in a page here') end";
    let (portal, game) = lua_started(body).await;
    assert_eq!(sent(&portal, "p Bob=;'s hat").await, Ok(None));
    assert_eq!(game.lines().len(), 1, "only the login reached the game");
    assert_eq!(input_kinds(&portal), [EventKind::Echo]);
    let echo = &of_kind(&portal, EventKind::Echo)[0];
    assert_eq!(echo.text, "no pose in a page here: p Bob=;'s hat");
}

#[tokio::test(start_paused = true)]
async fn an_error_in_a_session() {
    let (portal, game) = lua_started("if line == 'boom' then error('bad') end").await;
    assert_eq!(sent(&portal, "boom").await, Ok(None));
    assert_eq!(game.lines().len(), 1, "only the login reached the game");
    assert_eq!(input_kinds(&portal), [EventKind::ScriptError]);
    let error = &of_kind(&portal, EventKind::ScriptError)[0];
    assert_eq!(
        error.text,
        "script a: scripts/global/a.lua:1: bad, so the engine held the line: boom"
    );
}

#[tokio::test(start_paused = true)]
async fn a_function_that_returns_a_line_break() {
    let (portal, game) = lua_started("return 'say hi\\nsay bye'").await;
    assert_eq!(sent(&portal, "hi").await, Ok(None));
    assert_eq!(game.lines().len(), 1, "only the login reached the game");
    assert_eq!(input_kinds(&portal), [EventKind::ScriptError]);
}

#[tokio::test(start_paused = true)]
async fn a_warning_is_a_script_error() {
    let (portal, game) = lua_started("mu.log.warn('careful')").await;
    assert!(sent(&portal, "hi").await.unwrap().is_some());
    assert_eq!(game.lines()[1..], ["hi"]);
    assert_eq!(
        input_kinds(&portal),
        [EventKind::ScriptError, EventKind::Input]
    );
    let error = &of_kind(&portal, EventKind::ScriptError)[0];
    assert_eq!(error.text, "script a: careful");
}

#[tokio::test(start_paused = true)]
async fn an_info_line_makes_no_event() {
    let (portal, _game) = lua_started("print('seen') mu.log.debug('seen')").await;
    assert!(sent(&portal, "hi").await.unwrap().is_some());
    assert_eq!(input_kinds(&portal), [EventKind::Input]);
    assert_eq!(of_kind(&portal, EventKind::Input)[0].text, "hi");
}

#[tokio::test(start_paused = true)]
async fn an_info_line_goes_to_the_log_with_the_password_masked() {
    let (logs, _guard) = capture_logs_from(tracing::Level::DEBUG);
    let (portal, _game) = lua_started("print('got ' .. line) mu.log.debug('saw ' .. line)").await;
    assert!(
        sent(&portal, &format!("my word is {PW}"))
            .await
            .unwrap()
            .is_some()
    );
    let text = logs.text();
    assert!(text.contains("got my word is "), "{text}");
    assert!(text.contains("saw my word is "), "{text}");
    assert!(!text.contains(PW), "{text}");
}

#[tokio::test(start_paused = true)]
async fn many_warnings_on_one_line() {
    let (portal, _game) = lua_started("for i = 1, 25 do mu.log.warn('careful') end").await;
    assert!(sent(&portal, "hi").await.unwrap().is_some());
    let errors = of_kind(&portal, EventKind::ScriptError);
    let warnings = errors
        .iter()
        .filter(|event| event.text == "script a: careful");
    assert_eq!(warnings.count(), RATE);
    let rate = "a script wrote more than 20 warnings and errors in one second, so the engine dropped a log line";
    assert_eq!(errors.len(), RATE + 1);
    assert_eq!(errors[RATE].text, rate);
}

#[tokio::test(start_paused = true)]
async fn a_script_does_not_see_the_login_line() {
    let (portal, game) = lua_started("return mu.refuse('no')").await;
    idle(&portal).await;
    assert_eq!(game.lines(), [format!("connect aria {PW}")]);
    assert_eq!(input_kinds(&portal), []);
}

#[tokio::test(start_paused = true)]
async fn a_script_does_not_see_a_keepalive_line() {
    let game = ScriptedGame::new(mu_fake_server::Script::new());
    let world = ResolvedWorld {
        keepalive: Some(Keepalive::new(60).unwrap()),
        ..ResolvedWorld::new(world_name("alpha/aria"))
    };
    let (host, notes) = lua_host(&[("a", "mu.on_input(function() return mu.refuse('no') end)")]);
    assert_eq!(notes, []);
    let aria = WorldSetup::new(world, None, Arc::new(game.clone())).with_hook(host);
    let portal = portal(vec![aria], Vec::new());
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    // The NOPs at 60 and 120 reach the game, and the input functions see neither.
    let two = game.wait_reads(|reads| read_bytes(reads).len() >= 4);
    tokio::time::timeout(Duration::from_secs(3_600), two)
        .await
        .unwrap();
    assert_eq!(read_bytes(&game.reads()), [IAC, NOP, IAC, NOP]);
    assert_eq!(input_kinds(&portal), []);
}

/// Each byte that the scripted game read, in order.
fn read_bytes(reads: &[Vec<(tokio::time::Instant, Vec<u8>)>]) -> Vec<u8> {
    reads
        .iter()
        .flatten()
        .flat_map(|(_, bytes)| bytes.iter().copied())
        .collect()
}

/// `alpha/aria` with a login, no keepalive, the anti-idle line `@@` after 60 seconds, the line
/// break `line_break` and the Lua scripts of `scripts`, connected and logged in.
async fn anti_idle_started(
    scripts: &[(&str, &str)],
    line_break: Option<&str>,
) -> (Portal, FakeGame) {
    let transport = FakeTransport::new("aria", PW);
    let game = transport.game();
    let resolved = ResolvedWorld {
        autoconnect: true,
        reconnect: Reconnect::Off,
        keepalive: None,
        anti_idle: AntiIdle::new(AntiIdleMode::Idle, Some("@@".to_owned()), 60).unwrap(),
        line_break: line_break.map(|text| LineBreak::new(text).unwrap()),
        ..ResolvedWorld::with_default_login(world_name("alpha/aria"), "env:PW".parse().unwrap())
    };
    let (host, notes) = lua_host(scripts);
    assert_eq!(notes, []);
    let secret = Some(Secret::new(PW.to_owned()));
    let aria = WorldSetup::new(resolved, secret, Arc::new(transport)).with_hook(host);
    (started(vec![aria]).await, game)
}

/// Moves the clock to `seconds` after `start`, and waits until the world did its work. The
/// caller must choose `seconds` so that at most one anti-idle deadline ends in the move.
async fn run_to(portal: &Portal, start: tokio::time::Instant, seconds: u64) {
    let to = start + Duration::from_secs(seconds);
    tokio::time::advance(to - tokio::time::Instant::now()).await;
    idle(portal).await;
}

/// The lines that the game got after the login.
fn after_login(game: &FakeGame) -> Vec<String> {
    game.lines().into_iter().skip(1).collect()
}

/// The texts of the input events of the source `system`.
fn system_inputs(portal: &Portal) -> Vec<String> {
    of_kind(portal, EventKind::Input)
        .into_iter()
        .filter(|event| event.source == Source::System)
        .map(|event| event.text)
        .collect()
}

#[tokio::test(start_paused = true)]
async fn a_script_does_not_see_an_anti_idle_line() {
    let refuse = "mu.on_input(function() return mu.refuse('no') end)";
    let (portal, game) = anti_idle_started(&[("a", refuse)], None).await;
    let start = tokio::time::Instant::now();
    run_to(&portal, start, 61).await;
    assert_eq!(after_login(&game), ["@@"]);
    assert_eq!(input_kinds(&portal), [EventKind::Input]);
    assert_eq!(system_inputs(&portal), ["@@"]);
}

#[tokio::test(start_paused = true)]
async fn an_idle_function_skips_a_deadline() {
    let skip_once = "local calls = 0
        mu.on_idle(function()
            calls = calls + 1
            if calls == 1 then return false end
        end)";
    let (portal, game) = anti_idle_started(&[("a", skip_once)], None).await;
    let start = tokio::time::Instant::now();
    run_to(&portal, start, 61).await;
    assert_eq!(after_login(&game), Vec::<String>::new());
    // The deadline at 60 starts the time again, so the next one is at 120.
    run_to(&portal, start, 119).await;
    assert_eq!(after_login(&game), Vec::<String>::new());
    run_to(&portal, start, 121).await;
    assert_eq!(after_login(&game), ["@@"]);
    run_to(&portal, start, 150).await;
    assert_eq!(after_login(&game), ["@@"]);
    assert_eq!(system_inputs(&portal), ["@@"]);
}

#[tokio::test(start_paused = true)]
async fn an_error_at_one_idle_deadline() {
    let fail_once = "local calls = 0
        mu.on_idle(function(line)
            calls = calls + 1
            if calls == 1 then error('bad') end
            return line .. ' ok'
        end)";
    let (portal, game) = anti_idle_started(&[("a", fail_once)], None).await;
    let start = tokio::time::Instant::now();
    run_to(&portal, start, 61).await;
    assert_eq!(after_login(&game), Vec::<String>::new());
    // The deadline at 60 starts the time again, so the next one is at 120.
    run_to(&portal, start, 119).await;
    assert_eq!(after_login(&game), Vec::<String>::new());
    run_to(&portal, start, 121).await;
    assert_eq!(after_login(&game), ["@@ ok"]);
    run_to(&portal, start, 150).await;
    assert_eq!(after_login(&game), ["@@ ok"]);
    let errors = of_kind(&portal, EventKind::ScriptError);
    assert_eq!(errors.len(), 1, "{errors:#?}");
    assert!(
        errors[0].text.starts_with("script a: ") && errors[0].text.contains("bad"),
        "{}",
        errors[0].text
    );
}

#[tokio::test(start_paused = true)]
async fn an_idle_function_returns_a_line_break() {
    let script = "mu.on_idle(function() return 'a\\nb' end)";
    let (portal, game) = anti_idle_started(&[("a", script)], Some("%r")).await;
    let start = tokio::time::Instant::now();
    run_to(&portal, start, 90).await;
    assert_eq!(after_login(&game), Vec::<String>::new());
    assert_eq!(input_kinds(&portal), [EventKind::ScriptError]);
    assert_eq!(
        of_kind(&portal, EventKind::ScriptError)[0].text,
        IDLE_LINE_BREAK_ERROR
    );
}

#[tokio::test(start_paused = true)]
async fn an_idle_function_does_not_see_a_player_line() {
    let (aria, game) = lua_world("mu.on_idle(function() mu.log.warn('idle ran') return 'x' end)");
    let portal = started(vec![aria]).await;
    assert!(sent(&portal, "hi").await.unwrap().is_some());
    assert_eq!(after_login(&game), ["hi"]);
    assert_eq!(input_kinds(&portal), [EventKind::Input]);
}

#[tokio::test(start_paused = true)]
async fn a_script_sees_the_origin_of_a_handler_line() {
    let reply = on(|event| {
        if event.kind == EventKind::Line && event.text == "go" {
            vec![send("alpha/aria", "x")]
        } else {
            Vec::new()
        }
    });
    let (aria, game) = lua_world("mu.on_input(function(line, origin) return origin end)");
    let portal = started(vec![aria.with_handler(reply)]).await;
    assert!(game.say("go"));
    assert_eq!(game.wait_for_lines(2).await[1], "script");
    assert_eq!(sent(&portal, "x").await.map(|seq| seq.is_some()), Ok(true));
    assert_eq!(game.lines()[2], "player");
}

#[tokio::test(start_paused = true)]
async fn a_connect_turns_the_script_on_again() {
    let (portal, game) = lua_started("if line == 'loop' then while true do end end").await;
    let over_the_limit = |portal: &Portal| {
        let errors = of_kind(portal, EventKind::ScriptError);
        let named = |event: &&Event| {
            event.text.starts_with("script a: ") && event.text.contains("step limit")
        };
        (errors.iter().filter(named).count(), errors.len())
    };
    assert_eq!(sent(&portal, "loop").await, Ok(None));
    assert_eq!(over_the_limit(&portal), (1, 1));
    // The script is off, so the line reaches the game.
    assert!(sent(&portal, "loop").await.unwrap().is_some());
    assert_eq!(over_the_limit(&portal), (1, 1));

    portal.disconnect(&world_name("alpha/aria")).await.unwrap();
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Disconnected).await;
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    // The first login, the line `loop`, and the second login.
    game.wait_for_lines(3).await;
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Connected).await;
    assert_eq!(sent(&portal, "loop").await, Ok(None));
    assert_eq!(over_the_limit(&portal), (2, 2));
}

#[tokio::test(start_paused = true)]
async fn a_load_note_is_a_script_error_at_the_start() {
    let (aria, game) = world("alpha/aria", PW);
    let scripts = [
        ("bad", "mu.on_input(function(line"),
        ("good", "mu.on_input(function(line) return line .. '!' end)"),
    ];
    let (host, notes) = lua_host(&scripts);
    let portal = started(vec![aria.with_hook(host).with_notes(notes)]).await;
    assert!(sent(&portal, "hi").await.unwrap().is_some());
    assert_eq!(game.lines()[1..], ["hi!"]);
    let errors = of_kind(&portal, EventKind::ScriptError);
    assert_eq!(errors.len(), 1);
    assert!(
        errors[0].text.starts_with("scripts/global/bad.lua:1: "),
        "{}",
        errors[0].text
    );
}

/// The setup of `alpha/aria` with the quit pattern `^quit$` in any case and a reconnect, on a
/// game that closes the connection after the line `last`.
fn quit_setup(greeting: &str, last: &str) -> WorldSetup {
    let game = ScriptedGame::new(
        mu_fake_server::Script::new()
            .send(greeting)
            .wait_for(format!("{last}\r\n"))
            .close(),
    );
    let world = ResolvedWorld {
        autoconnect: true,
        quit_pattern: Some(QuitPattern::new("(?i)^quit$").unwrap()),
        reconnect: Reconnect::Backoff(Backoff::new(1, 60, 30).unwrap()),
        ..ResolvedWorld::new(world_name("alpha/aria"))
    };
    WorldSetup::new(world, None, Arc::new(game))
}

/// The state of `alpha/aria` after its first disconnect event.
async fn state_after_drop(portal: &Portal) -> WorldState {
    wait_event(portal, |event| event.kind == EventKind::Disconnected).await;
    portal
        .state(&world_name("alpha/aria"))
        .unwrap()
        .borrow()
        .state
}

/// The state after the player types `typed` and the game closes the connection, with an input
/// function that changes `typed` to `last`.
async fn state_after_input(typed: &str, last: &str) -> WorldState {
    let script =
        format!("mu.on_input(function(line) if line == '{typed}' then return '{last}' end end)");
    let (host, notes) = lua_host(&[("a", &script)]);
    assert_eq!(notes, []);
    let (portal, _) = broken_world(quit_setup("", last).with_hook(host)).await;
    sent(&portal, typed).await.unwrap();
    state_after_drop(&portal).await
}

#[tokio::test(start_paused = true)]
async fn an_alias_quits() {
    assert_eq!(
        state_after_input("q", "QUIT").await,
        WorldState::Disconnected
    );
}

#[tokio::test(start_paused = true)]
async fn a_script_changes_the_quit_command() {
    assert_eq!(
        state_after_input("quit", "say bye").await,
        WorldState::Reconnecting
    );
}

#[tokio::test(start_paused = true)]
async fn a_handler_quits() {
    let quits = on(|event| {
        if event.kind == EventKind::Line && event.text == "Good night." {
            vec![send("alpha/aria", "QUIT")]
        } else {
            Vec::new()
        }
    });
    let setup = quit_setup("Good night.\r\n", "QUIT").with_handler(quits);
    let portal = portal(vec![setup], Vec::new());
    portal.connect_at_start().await;
    assert_eq!(state_after_drop(&portal).await, WorldState::Disconnected);
}
