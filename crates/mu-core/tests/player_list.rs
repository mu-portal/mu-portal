//! The scenarios of the list of the players that run on the engine with a paused clock.

use std::fmt::Write as _;
use std::sync::Arc;
use std::time::Duration;

use mu_core::rules::Rules;
use mu_core::world::{Entry, LayerOrigin};
use mu_core::{
    Event, EventKind, Names, Portal, PortalError, Reconnect, ResolvedWorld, Secret, WhoFields,
    WorldSetup, WorldState,
};
use mu_fake_server::{Script, ScriptedGame};

use support::*;

mod support;

const PW: &str = "s3cret-pw";

/// The login line of `alpha/aria` with the default template, then the command of its list.
const LOGIN_AND_WHO: &[u8] = b"connect aria s3cret-pw\r\nWHO\r\n";

const REPLY: &str = "before\r\nfirst\r\nrow Bob\r\nlast\r\nafter\r\n";

/// The names of the world with a list whose command is `WHO`.
fn names(auto: bool) -> Names {
    let fields = WhoFields {
        command: Some("WHO".to_owned()),
        first: Some("^first$".to_owned()),
        row: Some("^row (\\w+)$".to_owned()),
        last: Some("^last$".to_owned()),
        auto: Some(auto),
    };
    Names::new(Vec::new(), &[], &fields).unwrap()
}

/// `alpha/aria` with `names`, with the default login when `login` says so.
fn resolved(login: bool, names: Names) -> ResolvedWorld {
    let aria = world_name("alpha/aria");
    let world = if login {
        ResolvedWorld::with_default_login(aria, "env:PW".parse().unwrap())
    } else {
        ResolvedWorld::new(aria)
    };
    ResolvedWorld {
        names,
        reconnect: Reconnect::Off,
        ..world
    }
}

/// A portal with `world` on `game`, connected.
async fn connected(world: ResolvedWorld, game: &ScriptedGame) -> Portal {
    let password = world.login.as_ref().map(|_| Secret::new(PW.to_owned()));
    let setup = WorldSetup::new(world, password, Arc::new(game.clone()));
    let portal = portal(vec![setup], Vec::new());
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    wait_state(&portal, &world_name("alpha/aria"), WorldState::Connected).await;
    portal
}

/// The line `text` from the game.
async fn line(portal: &Portal, text: &str) -> Event {
    wait_event(portal, |event| {
        event.kind == EventKind::Line && event.text == text
    })
    .await
}

/// The stream of each line `texts` from the game.
async fn streams_of(portal: &Portal, texts: &[&str]) -> Vec<String> {
    let mut streams = Vec::new();
    for text in texts {
        streams.push(line(portal, text).await.streams.to_string());
    }
    streams
}

/// The count of the commands `WHO` that the portal sent.
fn sent(portal: &Portal) -> usize {
    of_kind(portal, EventKind::Input)
        .iter()
        .filter(|event| event.text == "WHO")
        .count()
}

/// Everything that `game` read.
fn read(game: &ScriptedGame) -> Vec<u8> {
    game.written().concat()
}

fn refreshed_game() -> ScriptedGame {
    ScriptedGame::new(Script::new().wait_for("WHO\r\n").send(REPLY))
}

#[tokio::test(start_paused = true)]
async fn a_connect_with_a_login_sends_the_command_after_it() {
    let game = ScriptedGame::new(Script::new().wait_for(LOGIN_AND_WHO).send(REPLY));
    let portal = connected(resolved(true, names(true)), &game).await;
    line(&portal, "after").await;
    assert_eq!(read(&game), LOGIN_AND_WHO);
}

#[tokio::test(start_paused = true)]
async fn a_connect_with_no_login_sends_no_command() {
    let game = ScriptedGame::new(Script::new());
    let portal = connected(resolved(false, names(true)), &game).await;
    // The session takes this after the work of the connect.
    portal
        .send(&world_name("alpha/aria"), "look")
        .await
        .unwrap();
    assert_eq!(sent(&portal), 0);
}

#[tokio::test(start_paused = true)]
async fn a_list_with_auto_off_sends_no_command_on_connect() {
    let game = ScriptedGame::new(Script::new());
    let portal = connected(resolved(true, names(false)), &game).await;
    // The session takes this after the work of the connect.
    portal
        .send(&world_name("alpha/aria"), "look")
        .await
        .unwrap();
    assert_eq!(sent(&portal), 0);
}

#[tokio::test(start_paused = true)]
async fn a_hidden_reply_goes_to_its_stream() {
    let game = ScriptedGame::new(Script::new().wait_for(LOGIN_AND_WHO).send(REPLY));
    let portal = connected(resolved(true, names(true)), &game).await;
    assert_eq!(
        streams_of(&portal, &["before", "first", "row Bob", "last", "after"]).await,
        [
            "main",
            "__player_names",
            "__player_names",
            "__player_names",
            "main"
        ]
    );
}

#[tokio::test(start_paused = true)]
async fn a_rule_does_not_run_on_a_hidden_reply() {
    let rule = "pattern = \"Bob\"\nstream = \"friends\"\n";
    let mut world = resolved(true, names(true));
    world.rules = Rules::new(vec![Entry {
        name: "friend".to_owned(),
        table: rule.parse().unwrap(),
        origin: LayerOrigin::Default,
    }])
    .unwrap();
    let game = ScriptedGame::new(Script::new().wait_for(LOGIN_AND_WHO).send(REPLY));
    let portal = connected(world, &game).await;
    assert_eq!(streams_of(&portal, &["row Bob"]).await, ["__player_names"]);
}

#[tokio::test(start_paused = true)]
async fn a_typed_reply_after_the_hidden_one_shows() {
    let game = ScriptedGame::new(
        Script::new()
            .wait_for(LOGIN_AND_WHO)
            .send(REPLY)
            .wait_for("WHO\r\n")
            .send("first\r\nrow Cid\r\nlast\r\n"),
    );
    let portal = connected(resolved(true, names(true)), &game).await;
    line(&portal, "after").await;
    portal.send(&world_name("alpha/aria"), "WHO").await.unwrap();
    assert_eq!(streams_of(&portal, &["row Cid"]).await, ["main"]);
}

#[tokio::test(start_paused = true)]
async fn a_reply_with_no_last_line_holds_500_lines() {
    let mut reply = "first\r\n".to_owned();
    for n in 1..=600 {
        let _ = write!(reply, "o{n}\r\n");
    }
    let game = ScriptedGame::new(Script::new().wait_for("WHO\r\n").send(reply));
    let portal = connected(resolved(false, names(true)), &game).await;
    portal
        .refresh_player_names(&world_name("alpha/aria"))
        .await
        .unwrap();
    // The first line is line 1, so `o499` is line 500.
    assert_eq!(
        streams_of(&portal, &["o499", "o500"]).await,
        ["__player_names", "main"]
    );
}

#[tokio::test(start_paused = true)]
async fn a_late_reply_shows() {
    let game = ScriptedGame::new(
        Script::new()
            .wait_for("WHO\r\n")
            .silent_for(Duration::from_millis(10_001))
            .send(REPLY),
    );
    let portal = connected(resolved(false, names(true)), &game).await;
    portal
        .refresh_player_names(&world_name("alpha/aria"))
        .await
        .unwrap();
    assert_eq!(
        streams_of(&portal, &["first", "row Bob"]).await,
        ["main", "main"]
    );
}

#[tokio::test(start_paused = true)]
async fn a_request_hides_its_reply() {
    let game = refreshed_game();
    let portal = connected(resolved(false, names(false)), &game).await;
    portal
        .refresh_player_names(&world_name("alpha/aria"))
        .await
        .unwrap();
    assert_eq!(streams_of(&portal, &["row Bob"]).await, ["__player_names"]);
}

#[tokio::test(start_paused = true)]
async fn a_request_of_a_world_with_no_list_is_refused() {
    let game = ScriptedGame::new(Script::new());
    let portal = connected(resolved(false, Names::default()), &game).await;
    let refused = portal.refresh_player_names(&world_name("alpha/aria")).await;
    assert_eq!(
        (refused.map_err(|error| error.to_string()), read(&game)),
        (
            Err("alpha/aria has no list of players: set names.who for its game".to_owned()),
            Vec::new()
        )
    );
}

#[tokio::test(start_paused = true)]
async fn a_request_while_a_reply_is_pending_sends_nothing() {
    let game = ScriptedGame::new(Script::new());
    let portal = connected(resolved(false, names(true)), &game).await;
    let aria = world_name("alpha/aria");
    portal.refresh_player_names(&aria).await.unwrap();
    tokio::time::advance(Duration::from_secs(10)).await;
    portal.refresh_player_names(&aria).await.unwrap();
    assert_eq!(sent(&portal), 1);
}

#[tokio::test(start_paused = true)]
async fn a_request_after_a_silent_game_sends_the_command_again() {
    let game = ScriptedGame::new(Script::new());
    let portal = connected(resolved(false, names(true)), &game).await;
    let aria = world_name("alpha/aria");
    portal.refresh_player_names(&aria).await.unwrap();
    tokio::time::advance(Duration::from_millis(10_001)).await;
    portal.refresh_player_names(&aria).await.unwrap();
    assert_eq!(sent(&portal), 2);
}

#[tokio::test(start_paused = true)]
async fn a_drop_in_a_reply_ends_the_wait() {
    let game = ScriptedGame::new(
        Script::new()
            .send("row Early\r\n")
            .wait_for("WHO\r\n")
            .send("first\r\nrow Bob\r\n")
            .close(),
    );
    let portal = connected(resolved(false, names(true)), &game).await;
    let aria = world_name("alpha/aria");
    line(&portal, "row Early").await;
    portal.refresh_player_names(&aria).await.unwrap();
    wait_state(&portal, &aria, WorldState::Disconnected).await;
    portal.connect(&aria).await.unwrap();
    wait_state(&portal, &aria, WorldState::Connected).await;
    wait_event(&portal, |_| {
        of_kind(&portal, EventKind::Line)
            .iter()
            .filter(|event| event.text == "row Early")
            .count()
            == 2
    })
    .await;
    let early = of_kind(&portal, EventKind::Line)
        .into_iter()
        .filter(|event| event.text == "row Early")
        .map(|event| event.streams.to_string())
        .collect::<Vec<_>>();
    portal.refresh_player_names(&aria).await.unwrap();
    assert_eq!((early, sent(&portal)), (vec!["main".to_owned(); 2], 2));
}

#[tokio::test(start_paused = true)]
async fn a_request_of_a_world_that_is_not_connected_is_refused() {
    let setup = WorldSetup::new(
        resolved(false, names(true)),
        None,
        Arc::new(ScriptedGame::new(Script::new())),
    );
    let portal = portal(vec![setup], Vec::new());
    let refused = portal.refresh_player_names(&world_name("alpha/aria")).await;
    assert!(
        matches!(refused, Err(PortalError::NotConnected(_))),
        "{refused:?}"
    );
}

/// The script errors of the world.
fn script_errors(portal: &Portal) -> Vec<String> {
    of_kind(portal, EventKind::ScriptError)
        .into_iter()
        .map(|event| event.text)
        .collect()
}

#[tokio::test(start_paused = true)]
async fn a_reply_that_runs_out_of_time_is_named_once() {
    let late = Duration::from_millis(10_001);
    let game = ScriptedGame::new(
        Script::new()
            .wait_for("WHO\r\n")
            .send("first\r\n")
            .silent_for(late)
            .send("one\r\n")
            .wait_for("WHO\r\n")
            .send("first\r\n")
            .silent_for(late)
            .send("two\r\n"),
    );
    let portal = connected(resolved(false, names(true)), &game).await;
    let aria = world_name("alpha/aria");
    portal.refresh_player_names(&aria).await.unwrap();
    line(&portal, "one").await;
    portal.refresh_player_names(&aria).await.unwrap();
    line(&portal, "two").await;
    let errors = script_errors(&portal);
    assert!(
        errors.len() == 1 && errors[0].contains("names.who.last"),
        "{errors:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_reply_of_500_lines_is_named() {
    let mut reply = "first\r\n".to_owned();
    for n in 1..=500 {
        let _ = write!(reply, "o{n}\r\n");
    }
    let game = ScriptedGame::new(Script::new().wait_for("WHO\r\n").send(reply));
    let portal = connected(resolved(false, names(true)), &game).await;
    portal
        .refresh_player_names(&world_name("alpha/aria"))
        .await
        .unwrap();
    line(&portal, "o500").await;
    assert_eq!(script_errors(&portal).len(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_pattern_that_is_off_stays_off_for_the_next_request() {
    let fields = WhoFields {
        command: Some("WHO".to_owned()),
        // The match of many `a` with no `b` passes the backtrack limit.
        first: Some(r"^(a|aa)+\1b".to_owned()),
        row: Some("^row (\\w+)$".to_owned()),
        last: Some("^last$".to_owned()),
        auto: Some(false),
    };
    let slow = "a".repeat(100);
    let game = ScriptedGame::new(
        Script::new()
            .wait_for("WHO\r\n")
            .send(format!("{slow}\r\n"))
            .wait_for("look\r\n")
            .send(format!("{slow}\r\nend\r\n")),
    );
    let world = resolved(false, Names::new(Vec::new(), &[], &fields).unwrap());
    let portal = connected(world, &game).await;
    let aria = world_name("alpha/aria");
    portal.refresh_player_names(&aria).await.unwrap();
    line(&portal, &slow).await;
    tokio::time::advance(Duration::from_millis(10_001)).await;
    portal.refresh_player_names(&aria).await.unwrap();
    portal.send(&aria, "look").await.unwrap();
    line(&portal, "end").await;
    assert_eq!(script_errors(&portal).len(), 1);
}

/// The list of [`names`] whose pattern of the first line passes the backtrack limit on many `a`.
fn names_with_a_slow_first() -> Names {
    let fields = WhoFields {
        command: Some("WHO".to_owned()),
        first: Some(r"^(a|aa)+\1b".to_owned()),
        row: Some("^row (\\w+)$".to_owned()),
        last: Some("^last$".to_owned()),
        auto: Some(false),
    };
    Names::new(Vec::new(), &[], &fields).unwrap()
}

/// Gives the open connection of the world the list of [`names`], as a reload does.
fn repair(portal: &Portal) {
    reload(portal, names(false));
}

/// Gives the open connection of the world `names`, as a reload does.
fn reload(portal: &Portal, names: Names) {
    portal
        .replace(WorldSetup::new(
            resolved(false, names),
            None,
            Arc::new(ScriptedGame::new(Script::new())),
        ))
        .unwrap();
}

#[tokio::test(start_paused = true)]
async fn a_reload_of_a_pattern_that_is_off_turns_it_on() {
    let slow = "a".repeat(100);
    let game = ScriptedGame::new(
        Script::new()
            .wait_for("WHO\r\n")
            .send(format!("{slow}\r\n"))
            .wait_for("WHO\r\n")
            .send(REPLY),
    );
    let portal = connected(resolved(false, names_with_a_slow_first()), &game).await;
    let aria = world_name("alpha/aria");
    portal.refresh_player_names(&aria).await.unwrap();
    line(&portal, &slow).await;
    tokio::time::advance(Duration::from_millis(10_001)).await;
    repair(&portal);
    portal.refresh_player_names(&aria).await.unwrap();
    assert_eq!(
        streams_of(&portal, &["before", "first", "row Bob", "last", "after"]).await,
        [
            "main",
            "__player_names",
            "__player_names",
            "__player_names",
            "main"
        ]
    );
}

#[tokio::test(start_paused = true)]
async fn a_reload_during_a_wait_reads_the_reply_with_the_new_patterns() {
    let slow = "a".repeat(100);
    let game = ScriptedGame::new(
        Script::new()
            .wait_for("WHO\r\n")
            .send(format!("{slow}\r\n"))
            .wait_for("look\r\n")
            .send(format!("{slow}\r\n{REPLY}")),
    );
    let portal = connected(resolved(false, names_with_a_slow_first()), &game).await;
    let aria = world_name("alpha/aria");
    portal.refresh_player_names(&aria).await.unwrap();
    line(&portal, &slow).await;
    repair(&portal);
    portal.send(&aria, "look").await.unwrap();
    assert_eq!(
        streams_of(&portal, &["first", "row Bob", "last", "after"]).await,
        ["__player_names", "__player_names", "__player_names", "main"]
    );
    assert_eq!(script_errors(&portal).len(), 1);
}

/// The streams of the lines of a reply, with a reload that gives `names` after its first line.
async fn streams_of_a_reload_in_a_reply(names: Names) -> Vec<String> {
    let game = ScriptedGame::new(
        Script::new()
            .wait_for("WHO\r\n")
            .send("first\r\n")
            .wait_for("look\r\n")
            .send("row Bob\r\nlast\r\nafter\r\n"),
    );
    let portal = connected(resolved(false, names(true)), &game).await;
    let aria = world_name("alpha/aria");
    portal.refresh_player_names(&aria).await.unwrap();
    line(&portal, "first").await;
    reload(&portal, names);
    portal.send(&aria, "look").await.unwrap();
    streams_of(&portal, &["first", "row Bob", "last", "after"]).await
}

#[tokio::test(start_paused = true)]
async fn an_open_reply_goes_on_after_a_reload() {
    for new in [names(false), Names::default()] {
        assert_eq!(
            streams_of_a_reload_in_a_reply(new).await,
            ["__player_names", "__player_names", "__player_names", "main"]
        );
    }
}
