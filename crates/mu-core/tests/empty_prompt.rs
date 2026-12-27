//! The scenarios of the event-journal capability about a prompt with no visible text.

use std::sync::Arc;

use mu_core::telnet::{DO, GA, IAC, WONT};
use mu_core::{EventKind, Portal, ResolvedWorld, TelnetFramer, TelnetSettings, WorldSetup};
use mu_fake_server::{Script, ScriptedGame};

use support::*;

mod support;

const RESET: &[u8] = b"\x1b[0m";

/// Two options that no client knows.
const FIRST: u8 = 98;
const SECOND: u8 = 99;

/// `script`, and then two requests of the game that the session refuses. The refusal of the
/// second one says that the session took each byte before it: a refusal can go out before the
/// session records the prompt of the same read.
fn then_answered(script: Script) -> Script {
    [FIRST, SECOND].into_iter().fold(script, |script, option| {
        script.send([IAC, DO, option]).wait_for([IAC, WONT, option])
    })
}

/// Runs `script` on `alpha/aria` until the session took each of its bytes, and gives the portal.
/// `script` ends with [`then_answered`], and it calls that function `answers` times in all.
async fn played(script: Script, answers: usize) -> Portal {
    let game = ScriptedGame::new(script);
    let setup = WorldSetup::new(
        ResolvedWorld::new(world_name("alpha/aria")),
        None,
        Arc::new(game.clone()),
    )
    .with_framer(Arc::new(|| {
        Box::new(TelnetFramer::new(TelnetSettings::default()))
    }));
    let portal = portal(vec![setup], Vec::new());
    portal.connect(&world_name("alpha/aria")).await.unwrap();
    game.wait_reads(|connections| {
        connections.iter().any(|reads| {
            let bytes: Vec<u8> = reads.iter().flat_map(|(_, read)| read.clone()).collect();
            let refusals = bytes.windows(3).filter(|part| *part == [IAC, WONT, SECOND]);
            refusals.count() == answers
        })
    })
    .await;
    portal
}

/// The kind and the text of each event of the game.
fn from_the_game(portal: &Portal) -> Vec<(EventKind, String)> {
    events(portal)
        .into_iter()
        .filter(|event| matches!(event.kind, EventKind::Line | EventKind::Prompt))
        .map(|event| (event.kind, event.text))
        .collect()
}

#[tokio::test(start_paused = true)]
async fn a_keepalive_of_only_a_color_code_gives_no_event() {
    let keepalive = then_answered(Script::new().send("Bryn waves.\r\n").send(RESET));
    let portal = played(then_answered(keepalive.send("Cato nods.\r\n")), 2).await;
    assert_eq!(
        from_the_game(&portal),
        [
            (EventKind::Line, "Bryn waves.".to_owned()),
            (EventKind::Line, "\u{1b}[0mCato nods.".to_owned()),
        ]
    );
}

#[tokio::test(start_paused = true)]
async fn a_prompt_of_only_spaces_gives_no_event() {
    let portal = played(then_answered(Script::new().send([b' ', b' ', IAC, GA])), 1).await;
    assert_eq!(from_the_game(&portal), []);
}

#[tokio::test(start_paused = true)]
async fn a_part_of_an_escape_sequence_gives_no_event() {
    let portal = played(then_answered(Script::new().send(b"\x1b[3")), 1).await;
    assert_eq!(from_the_game(&portal), []);
}

#[tokio::test(start_paused = true)]
async fn visible_text_after_a_keepalive_gives_one_prompt() {
    let keepalive = then_answered(Script::new().send(RESET));
    let portal = played(then_answered(keepalive.send("Name: ")), 2).await;
    assert_eq!(
        from_the_game(&portal),
        [(EventKind::Prompt, "\u{1b}[0mName: ".to_owned())]
    );
}

#[tokio::test(start_paused = true)]
async fn a_prompt_of_a_control_character_gives_an_event() {
    let portal = played(then_answered(Script::new().send([7, IAC, GA])), 1).await;
    assert_eq!(
        from_the_game(&portal),
        [(EventKind::Prompt, "\u{7}".to_owned())]
    );
}
