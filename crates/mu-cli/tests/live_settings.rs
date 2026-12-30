//! A reload that changes the settings of an open connection, on the binary.

use std::fs;

use mu_core::SETTINGS_APPLIED;
use mu_core::telnet::{IAC, NOP};
use mu_fake_server::{Listening, RefusedPort, Script, ScriptedGame};
use mu_proto::{Event, EventKind, LineStyles, Source, WorldState};
use support::process::{BOUND, ServerBuilder, ServerProcess, Session, named, wait_until};
use support::{ConfigDir, connected, game, game_file, game_gets, reload};

mod support;

use support::SendText as _;

const ARIA: &str = "alpha/aria";
const CHARACTER: &str = "characters/alpha/aria.toml";
const ON: &str = "autoconnect = true\n";

/// The rule `who`, which starts a capture at `WHO`, and the rule `news`.
const CAPTURE: &str = "autoconnect = true
[rules.who]
pattern = '^WHO'
until = '^End'
stream = 'who'
[rules.news]
pattern = '^NEWS'
stream = 'news'
";

/// A connected `alpha/aria` on a fake game of `script`, with the character file `character`.
async fn aria_on(script: Script, character: &str) -> (ScriptedGame, Listening, ConfigDir, Session) {
    let game = ScriptedGame::new(script);
    let listening = game.listen().await.unwrap();
    let dir = ConfigDir::tcp_world(listening.addr().port(), character);
    let server = ServerBuilder::new()
        .arg("--config")
        .arg(dir.path())
        .start()
        .await;
    server.up(ARIA).await;
    connected(&game, 1).await;
    (game, listening, dir, Session::on(server))
}

/// A connected `alpha/aria` on a fake game that says nothing.
async fn aria(character: &str) -> (ScriptedGame, Listening, ConfigDir, Session) {
    aria_on(Script::new(), character).await
}

/// Writes `character` to the file of `alpha/aria`, and reloads.
async fn change(dir: ConfigDir, session: &Session, character: &str) -> ConfigDir {
    let dir = dir.file(CHARACTER, character);
    let output = reload(session.server.socket()).await;
    support::succeeded(&output);
    dir
}

fn is_applied(event: &Event) -> bool {
    event.world == ARIA
        && event.kind == EventKind::EVENT_KIND_ECHO
        && event.source == Source::SOURCE_SYSTEM
        && event.text == SETTINGS_APPLIED
}

/// The count of the system lines of the settings before the input line `barrier`, which this
/// sends.
async fn applied_before(session: &mut Session, barrier: &str) -> usize {
    session.client.send_text(ARIA, barrier).await.unwrap();
    session.until(barrier, |event| event.text == barrier).await;
    session
        .seen()
        .iter()
        .filter(|event| is_applied(event))
        .count()
}

/// The count of the script errors that name the rule `chan` and the bad name `chan-role.play`.
fn bad_names(session: &Session) -> usize {
    session
        .seen()
        .iter()
        .filter(|event| {
            event.kind == EventKind::EVENT_KIND_SCRIPT_ERROR
                && event.text.contains("rule chan:")
                && event.text.contains("chan-role.play")
        })
        .count()
}

/// The streams of the game line `text`.
async fn streams(session: &mut Session, text: &str) -> Vec<String> {
    session.line(ARIA, text).await.streams
}

async fn state(server: &ServerProcess) -> Option<WorldState> {
    server.client().list_worlds().await.unwrap()[0]
        .state
        .as_known()
}

/// The count of the changes of the list of the worlds, which a new watch starts with.
async fn list_changes(server: &ServerProcess) -> u64 {
    let mut watch = server.client().watch_config().await.unwrap();
    wait_until(BOUND, "message of the watch", watch.next())
        .await
        .unwrap()
        .expect("an open watch")
        .list_changes
}

/// The bytes that the game read on its first connection.
fn first_connection(game: &ScriptedGame) -> Vec<u8> {
    game.written().into_iter().next().unwrap_or_default()
}

/// Waits until the first connection of `game` read `needle`.
async fn game_reads(game: &ScriptedGame, needle: &[u8]) {
    let read = game.wait_reads(|reads| {
        let bytes: Vec<u8> = reads
            .first()
            .into_iter()
            .flatten()
            .flat_map(|(_, bytes)| bytes.clone())
            .collect();
        bytes.windows(needle.len()).any(|window| window == needle)
    });
    wait_until(BOUND, "bytes at the game", read).await;
}

#[tokio::test]
async fn a_connected_world_with_a_new_port() {
    let (game_a, _a, dir, mut session) = aria(ON).await;
    let (game_b, b) = game().await;
    let dir = dir.file(
        "games/alpha.toml",
        &game_file("127.0.0.1", b.addr().port(), ""),
    );
    reload(session.server.socket()).await;
    let open = game_gets(&session.client, &game_a, ARIA, "one").await;
    // A change of only the port records no line.
    let lines = applied_before(&mut session, "two").await;
    assert_eq!((open.as_str(), game_b.connects(), lines), ("one", 0, 0));
    session
        .client
        .disconnect(&named(&session.client, ARIA).await)
        .await
        .unwrap();
    session
        .client
        .connect(&named(&session.client, ARIA).await)
        .await
        .unwrap();
    connected(&game_b, 1).await;
    drop(dir);
}

#[tokio::test]
async fn an_automatic_reconnect_takes_the_new_port() {
    let script = Script::new().wait_for(b"bye").close();
    let (_game_a, _a, dir, session) = aria_on(script, ON).await;
    let (game_b, b) = game().await;
    let dir = dir.file(
        "games/alpha.toml",
        &game_file("127.0.0.1", b.addr().port(), ""),
    );
    reload(session.server.socket()).await;
    session.client.send_text(ARIA, "bye").await.unwrap();
    connected(&game_b, 1).await;
    drop(dir);
}

#[tokio::test]
async fn the_line_break_of_an_open_session() {
    let (game, _listening, dir, session) = aria("autoconnect = true\nline_break = \"%r\"\n").await;
    let mut watch = session.client.watch_config().await.unwrap();
    let mut changes = async || {
        wait_until(BOUND, "message of the watch", watch.next())
            .await
            .unwrap()
            .expect("an open watch")
            .list_changes
    };
    let start = changes().await;
    let dir = change(dir, &session, "autoconnect = true\nline_break = \"%n\"\n").await;
    let mut last = start;
    while last == start {
        last = changes().await;
    }
    let line = game_gets(&session.client, &game, ARIA, "a\nb").await;
    let listed = session.client.list_worlds().await.unwrap()[0]
        .line_break
        .clone();
    assert_eq!((line.as_str(), listed.as_deref()), ("a%nb", Some("%n")));
    drop(dir);
}

#[tokio::test]
async fn a_new_line_rule() {
    let script = Script::new().wait_for(b"go").send(b"WHO list\r\n");
    let (_game, _listening, dir, mut session) = aria_on(script, ON).await;
    let rule = "autoconnect = true\n[rules.who]\npattern = '^WHO'\nstream = 'who'\n";
    let dir = change(dir, &session, rule).await;
    let before = applied_before(&mut session, "go").await;
    assert_eq!(
        (streams(&mut session, "WHO list").await, before),
        (vec!["who".to_owned()], 1)
    );
    drop(dir);
}

/// A connected world whose rule `who` captures, which then takes `character`. The streams of
/// the next line of the list.
async fn captured_line_after(character: &str) -> Vec<String> {
    let script = Script::new()
        .wait_for(b"go")
        .send(b"WHO\r\n")
        .wait_for(b"more")
        .send(b"Alice\r\n");
    let (_game, _listening, dir, mut session) = aria_on(script, CAPTURE).await;
    session.client.send_text(ARIA, "go").await.unwrap();
    assert_eq!(streams(&mut session, "WHO").await, ["who"]);
    let dir = change(dir, &session, character).await;
    session.client.send_text(ARIA, "more").await.unwrap();
    let streams = streams(&mut session, "Alice").await;
    drop(dir);
    streams
}

#[tokio::test]
async fn a_rule_change_during_a_capture() {
    let changed = CAPTURE.replace("stream = 'news'", "stream = 'old-news'");
    assert_eq!(captured_line_after(&changed).await, ["main"]);
}

#[tokio::test]
async fn a_rule_change_reports_a_bad_name_again() {
    let chan =
        "autoconnect = true\n[rules.chan]\npattern = '^\\[([^\\]]+)\\] '\nstream = \"chan-$1\"\n";
    let script = Script::new()
        .wait_for(b"go")
        .send(b"[Role.Play] one\r\n")
        .wait_for(b"more")
        .send(b"[Role.Play] two\r\n");
    let (game, _listening, dir, mut session) = aria_on(script, chan).await;
    session.client.send_text(ARIA, "go").await.unwrap();
    session.line(ARIA, "[Role.Play] one").await;
    assert_eq!(bad_names(&session), 1, "{:?}", session.seen());
    let who = format!("{chan}[rules.who]\npattern = '^WHO'\nstream = \"who\"\n");
    let dir = change(dir, &session, &who).await;
    session.client.send_text(ARIA, "more").await.unwrap();
    session.line(ARIA, "[Role.Play] two").await;
    assert_eq!(
        (bad_names(&session), game.connects()),
        (2, 1),
        "{:?}",
        session.seen()
    );
    drop(dir);
}

#[tokio::test]
async fn another_setting_during_a_capture() {
    let changed = format!("line_break = \"%n\"\n{CAPTURE}");
    assert_eq!(captured_line_after(&changed).await, ["who"]);
}

#[tokio::test]
async fn a_new_keepalive() {
    let off = "autoconnect = true\n[keepalive]\nmode = \"off\"\n";
    let (game, _listening, dir, session) = aria(off).await;
    let on = "autoconnect = true\n[keepalive]\nmode = \"idle\"\nseconds = 1\n";
    let dir = change(dir, &session, on).await;
    game_reads(&game, &[IAC, NOP]).await;
    assert_eq!(game.connects(), 1);
    drop(dir);
}

#[tokio::test]
async fn a_new_character_set() {
    let (game, _listening, dir, session) = aria(ON).await;
    let latin1 = "autoconnect = true\ncharset = \"iso-8859-1\"\n";
    let dir = change(dir, &session, latin1).await;
    session.client.send_text(ARIA, "é").await.unwrap();
    game_reads(&game, b"\xe9\r\n").await;
    assert_eq!(game.connects(), 1, "{:?}", first_connection(&game));
    drop(dir);
}

#[tokio::test]
async fn a_new_login_records_no_line() {
    let login = |name: &str| {
        format!("autoconnect = true\n[login]\nname = \"{name}\"\nsecret = \"env:MU_TEST_PW\"\n")
    };
    let game = ScriptedGame::new(Script::new());
    let listening = game.listen().await.unwrap();
    let dir = ConfigDir::tcp_world(listening.addr().port(), &login("Aria"));
    let server = ServerBuilder::new()
        .arg("--config")
        .arg(dir.path())
        .env("MU_TEST_PW", Some(support::process::PW))
        .start()
        .await;
    server.up(ARIA).await;
    let mut session = Session::on(server);
    let start = list_changes(&session.server).await;
    let dir = change(dir, &session, &login("Ann")).await;
    // The session took the reload before it records this line.
    let lines = applied_before(&mut session, "one").await;
    assert_eq!((lines, list_changes(&session.server).await), (0, start));
    drop(dir);
}

#[tokio::test]
async fn a_changed_setting_of_a_disconnected_world() {
    let (_game, listening) = game().await;
    let dir = ConfigDir::tcp_world(listening.addr().port(), "");
    let server = ServerBuilder::new()
        .arg("--config")
        .arg(dir.path())
        .start()
        .await;
    let mut session = Session::on(server);
    let login = "[login]\nname = \"Ann\"\nsecret = \"env:MU_TEST_PW\"\n";
    let dir = change(dir, &session, login).await;
    let dir = change(dir, &session, &format!("columns = 72\n{login}")).await;
    fs::write(dir.path().join(CHARACTER), "columns = 72\n").unwrap();
    reload(session.server.socket()).await;
    session
        .client
        .connect(&named(&session.client, ARIA).await)
        .await
        .unwrap();
    session.kind(ARIA, EventKind::EVENT_KIND_CONNECTED, 0).await;
    let lines = session.seen().iter().filter(|event| is_applied(event));
    // The login alone and its removal record none, and the columns record one.
    assert_eq!(lines.count(), 1);
    drop(dir);
}

#[tokio::test]
async fn a_waiting_world_with_reconnect_turned_off() {
    let refused = RefusedPort::new().unwrap();
    let port = refused.port();
    // The next attempt is far away, so only the reload can end the wait in this test.
    let slow = "autoconnect = true\n[reconnect]\ninitial = 600\nmax = 600\n";
    let dir = ConfigDir::tcp_world(port, slow);
    let server = ServerBuilder::new()
        .arg("--config")
        .arg(dir.path())
        .start()
        .await;
    let waits = async {
        while state(&server).await != Some(WorldState::WORLD_STATE_RECONNECTING) {
            tokio::task::yield_now().await;
        }
    };
    wait_until(BOUND, "the wait to reconnect", waits).await;
    let session = Session::on(server);
    let off = "autoconnect = true\n[reconnect]\nmode = \"off\"\ninitial = 600\nmax = 600\n";
    let dir = change(dir, &session, off).await;
    let down = async {
        while state(&session.server).await != Some(WorldState::WORLD_STATE_DISCONNECTED) {
            tokio::task::yield_now().await;
        }
    };
    wait_until(BOUND, "the end of the wait", down).await;
    drop(dir);
}

#[tokio::test]
async fn a_new_quit_pattern() {
    let script = Script::new().wait_for("logout\r\n").close();
    let (_game, _listening, dir, mut session) = aria_on(script, ON).await;
    let pattern = format!("{ON}quit_pattern = \"^logout$\"\n");
    let dir = change(dir, &session, &pattern).await;
    session.client.send_text(ARIA, "logout").await.unwrap();
    session
        .kind(ARIA, EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    assert_eq!(
        state(&session.server).await,
        Some(WorldState::WORLD_STATE_DISCONNECTED)
    );
    drop(dir);
}

// The style rules of a world.

/// The character file with the rule `me`, whose style is the TOML value `style`, and the lines
/// `more` before it.
fn styled(more: &str, style: &str) -> String {
    format!("{more}[rules.me]\npattern = 'Aria'\nstyle = {style}\n")
}

/// The style rules of `alpha/aria`.
async fn line_styles(server: &ServerProcess) -> LineStyles {
    let listed = server.client().list_worlds().await.unwrap();
    listed[0].line_styles.as_option().cloned().unwrap()
}

/// The names of the style rules of `alpha/aria`.
async fn style_names(server: &ServerProcess) -> Vec<String> {
    let styles = line_styles(server).await;
    styles.rules.into_iter().map(|rule| rule.name).collect()
}

/// How far the count of the changes of the list rises when the character file of a connected world
/// goes from `old` to `new`. The session took the reload when this ends.
async fn rise(old: &str, new: &str) -> (u64, LineStyles, ConfigDir) {
    let (_game, _listening, dir, mut session) = aria(old).await;
    let start = list_changes(&session.server).await;
    let dir = change(dir, &session, new).await;
    applied_before(&mut session, "one").await;
    let end = list_changes(&session.server).await;
    (end - start, line_styles(&session.server).await, dir)
}

#[tokio::test]
async fn list_worlds_gives_the_style_rules() {
    let rules = "[rules.talk]\npattern = 't'\nstream = \"talk\"\n".to_owned()
        + "[rules.quiet]\npattern = 'q'\nstop = true\n"
        + &styled("", "{ fg = \"red\" }")
        + "[rules.last]\npattern = 'l'\nstop = true\n";
    let (_game, listening) = game().await;
    let dir = ConfigDir::tcp_world(listening.addr().port(), &rules).file(
        "global.toml",
        "[rules.chan]\npattern = 'c'\nstream = \"chat\"\n",
    );
    let server = ServerBuilder::new()
        .arg("--config")
        .arg(dir.path())
        .start()
        .await;
    let rules = line_styles(&server).await.rules;
    let rules: Vec<_> = rules
        .iter()
        .map(|rule| (rule.name.as_str(), rule.stop, rule.style.is_empty()))
        .collect();
    assert_eq!(rules, [("quiet", true, true), ("me", false, false)]);
}

#[tokio::test]
async fn list_worlds_of_a_world_with_no_style() {
    let (_game, listening) = game().await;
    let dir = ConfigDir::tcp_world(listening.addr().port(), "");
    let server = ServerBuilder::new()
        .arg("--config")
        .arg(dir.path())
        .start()
        .await;
    assert_eq!(style_names(&server).await, [""; 0]);
}

#[tokio::test]
async fn a_new_style_counts_in_the_watch() {
    let red = styled(ON, "{ fg = \"red\" }");
    let blue = styled(ON, "{ fg = \"blue\" }");
    let (rise, styles, _dir) = rise(&red, &blue).await;
    assert_eq!(
        (rise, styles.rules[0].style.get("fg").map(String::as_str)),
        (1, Some("\"blue\""))
    );
}

#[tokio::test]
async fn a_new_style_of_a_world_with_no_session() {
    let (_game, listening) = game().await;
    let dir = ConfigDir::tcp_world(listening.addr().port(), "");
    let server = ServerBuilder::new()
        .arg("--config")
        .arg(dir.path())
        .start()
        .await;
    let start = list_changes(&server).await;
    let dir = dir.file("global.toml", &styled("", "{ bold = true }"));
    let output = reload(server.socket()).await;
    assert!(output.status.success(), "{}", support::stderr(&output));
    let risen = async {
        while list_changes(&server).await == start {
            tokio::task::yield_now().await;
        }
    };
    wait_until(BOUND, "a change of the list", risen).await;
    assert_eq!(style_names(&server).await, ["me"]);
    drop(dir);
}

#[tokio::test]
async fn a_new_match_kib_of_a_style() {
    let old = styled(ON, "{ bold = true }");
    let (rise, styles, _dir) = rise(&old, &format!("match_kib = 16\n{old}")).await;
    assert_eq!((rise, styles.match_kib), (1, 16));
}

#[tokio::test]
async fn a_new_stream_does_not_count() {
    let with = |stream: &str| {
        styled(ON, "{ bold = true }")
            + &format!("[rules.chan]\npattern = 'c'\nstream = \"{stream}\"\n")
    };
    let (rise, _styles, _dir) = rise(&with("chat"), &with("talk")).await;
    assert_eq!(rise, 0);
}
