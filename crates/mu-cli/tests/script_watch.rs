//! The watcher of the scripts of a running server, on the binary: a saved script applies with
//! no reload.

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use mu_fake_server::{Listening, ScriptedGame};
use mu_proto::{EventKind, Source};
use rustix::process::Signal;
use support::process::{BOUND, PW, ServerBuilder, ServerProcess, Session, named, wait_until};
use support::{ConfigDir, connected, game, game_gets, reload, reload_lines};

mod support;

use support::SendText as _;

const ARIA: &str = "alpha/aria";
const BEA: &str = "alpha/bea";
const A: &str = "scripts/global/a.lua";
const ON: &str = "autoconnect = true\n";

/// A script that adds the count of its calls to the end of each line of input.
const COUNTS: &str = "local count = 0
mu.on_input(function(line) count = count + 1 return line .. count end)";

/// A script with a syntax error on its line 2.
const BAD: &str = "local x = 1\nmu.on_input(function(line";

/// A script that adds `text` to the end of each line of input.
fn adds(text: &str) -> String {
    format!("mu.on_input(function(line) return line .. '{text}' end)")
}

/// A character file that connects at the start to the fake game on `127.0.0.1:port`.
fn character_on(port: u16) -> String {
    format!("{ON}port = {port}\n")
}

/// Writes `text` to `path` under `dir` through a rename, so that no pass reads half a file.
/// The temporary file lies outside `scripts/`.
fn save(dir: &ConfigDir, path: &str, text: &str) {
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    let target = dir.path().join(path);
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    let temporary = dir.path().join(format!(
        ".save-{}.tmp",
        COUNT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::write(&temporary, text).unwrap();
    fs::rename(&temporary, &target).unwrap();
}

/// A server of `--config <dir>` with the watcher on.
fn watching(dir: &Path) -> ServerBuilder {
    ServerBuilder::new()
        .arg("--config")
        .arg(dir)
        .arg("--script-watch")
        .arg("on")
}

/// Starts `builder`, and waits until the API serves, which is after the watcher started.
async fn started(builder: ServerBuilder) -> Session {
    let session = Session::start(builder).await;
    session.client.list_worlds().await.unwrap();
    session
}

/// Reads to the connect event of `world`. The session takes a line only after it.
async fn up(session: &mut Session, world: &str) {
    session
        .kind(world, EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
}

/// A connected `alpha/aria` on a fake game, with `scripts/global/a.lua` of `script`.
async fn aria_with(script: &str) -> (ScriptedGame, Listening, ConfigDir, Session) {
    let (game, listening) = game().await;
    let dir = ConfigDir::tcp_world(listening.addr().port(), ON).file(A, script);
    let mut session = started(watching(dir.path())).await;
    connected(&game, 1).await;
    up(&mut session, ARIA).await;
    (game, listening, dir, session)
}

fn is_system_line(event: &mu_proto::Event, world: &str) -> bool {
    event.world == world
        && event.kind == EventKind::EVENT_KIND_ECHO
        && event.source == Source::SOURCE_SYSTEM
        && event.text == mu_core::SCRIPTS_APPLIED
}

/// Reads to the system line of a swap of `world`.
async fn applied(session: &mut Session, world: &str) {
    session
        .until(&format!("the system line of {world}"), |event| {
            is_system_line(event, world)
        })
        .await;
}

/// Reads to the event of `world` with the text `text`.
async fn event_of(session: &mut Session, world: &str, text: &str) {
    session
        .until(&format!("{text:?} of {world}"), |event| {
            event.world == world && event.text == text
        })
        .await;
}

/// The count of the system lines of a swap of `world` that the stream gave so far.
fn system_lines(session: &Session, world: &str) -> usize {
    session
        .seen()
        .iter()
        .filter(|event| is_system_line(event, world))
        .count()
}

/// The texts of the script errors of `world` that the stream gave so far.
fn script_errors<'a>(session: &'a Session, world: &str) -> Vec<&'a str> {
    session
        .seen()
        .iter()
        .filter(|event| event.world == world && event.kind == EventKind::EVENT_KIND_SCRIPT_ERROR)
        .map(|event| event.text.as_str())
        .collect()
}

/// Reads to the first script error of `world`.
async fn script_error(session: &mut Session, world: &str) {
    session
        .until(&format!("a script error of {world}"), |event| {
            event.world == world && event.kind == EventKind::EVENT_KIND_SCRIPT_ERROR
        })
        .await;
}

/// The stdout line of `mu config reload` for a swap of the scripts of `world`.
fn applied_line(world: &str) -> String {
    format!("{world}: {}", mu_core::SCRIPTS_APPLIED)
}

/// Stops `server` and gives every line of its stderr.
async fn all_stderr(mut server: ServerProcess) -> Vec<String> {
    server.signal(Signal::TERM);
    wait_until(BOUND, "exit of the server", server.wait_exit()).await;
    wait_until(BOUND, "end of stderr", server.wait_stderr(|_| false)).await;
    server.stderr()
}

fn names_the_watcher(line: &str) -> bool {
    line.contains("the watcher of the scripts")
}

// A saved script applies with no reload.

#[tokio::test]
async fn a_saved_script_with_no_reconnect() {
    let (game, _listening, dir, mut session) = aria_with(&adds("!")).await;
    save(&dir, A, &adds("?"));
    applied(&mut session, ARIA).await;
    assert_eq!(game_gets(&session.client, &game, ARIA, "hi").await, "hi?");
    assert_eq!(game.connects(), 1);
    event_of(&mut session, ARIA, "hi?").await;
    assert_eq!(system_lines(&session, ARIA), 1);
}

#[tokio::test]
async fn a_new_script_and_a_removed_script() {
    let (game, _listening, dir, mut session) = aria_with(&adds("!")).await;
    fs::remove_file(dir.path().join(A)).unwrap();
    save(&dir, "scripts/global/b.lua", &adds("?"));
    applied(&mut session, ARIA).await;
    assert_eq!(game_gets(&session.client, &game, ARIA, "hi").await, "hi?");
}

#[tokio::test]
async fn a_saved_script_starts_with_a_new_state() {
    let (game, _listening, dir, mut session) = aria_with(COUNTS).await;
    assert_eq!(game_gets(&session.client, &game, ARIA, "x").await, "x1");
    save(&dir, A, &format!("-- a comment\n{COUNTS}"));
    applied(&mut session, ARIA).await;
    assert_eq!(game_gets(&session.client, &game, ARIA, "x").await, "x1");
}

/// `alpha/aria` and `alpha/bea` connected to two fake games, with the files `extra` too.
async fn aria_and_bea(
    extra: &[(&str, &str)],
) -> (
    ScriptedGame,
    ScriptedGame,
    [Listening; 2],
    ConfigDir,
    Session,
) {
    let (game_a, listening_a) = game().await;
    let (game_b, listening_b) = game().await;
    let mut dir = ConfigDir::tcp_world(listening_a.addr().port(), ON).file(
        "characters/alpha/bea.toml",
        &character_on(listening_b.addr().port()),
    );
    for (path, text) in extra {
        dir = dir.file(path, text);
    }
    let mut session = started(watching(dir.path())).await;
    connected(&game_a, 1).await;
    connected(&game_b, 1).await;
    up(&mut session, ARIA).await;
    up(&mut session, BEA).await;
    (game_a, game_b, [listening_a, listening_b], dir, session)
}

#[tokio::test]
async fn a_script_of_one_character() {
    let (game_a, game_b, _listening, dir, mut session) = aria_and_bea(&[]).await;
    save(&dir, "scripts/characters/alpha/aria/a.lua", &adds("?"));
    applied(&mut session, ARIA).await;
    assert_eq!(game_gets(&session.client, &game_a, ARIA, "hi").await, "hi?");
    assert_eq!(game_gets(&session.client, &game_b, BEA, "hi").await, "hi");
    event_of(&mut session, BEA, "hi").await;
    assert_eq!(system_lines(&session, BEA), 0);
}

#[tokio::test]
async fn a_world_that_is_not_connected() {
    let (game, listening) = game().await;
    let dir = ConfigDir::tcp_world(listening.addr().port(), "").file(A, &adds("!"));
    let mut session = started(watching(dir.path())).await;
    save(&dir, A, &adds("?"));
    applied(&mut session, ARIA).await;
    session
        .client
        .connect(&named(&session.client, ARIA).await)
        .await
        .unwrap();
    connected(&game, 1).await;
    up(&mut session, ARIA).await;
    assert_eq!(game_gets(&session.client, &game, ARIA, "hi").await, "hi?");
}

#[tokio::test]
async fn a_world_whose_scripts_did_not_change_keeps_its_state() {
    let aria_script = ("scripts/characters/alpha/aria/a.lua", COUNTS);
    let (game_a, _game_b, _listening, dir, mut session) = aria_and_bea(&[aria_script]).await;
    assert_eq!(game_gets(&session.client, &game_a, ARIA, "x").await, "x1");
    save(&dir, "scripts/characters/alpha/bea/b.lua", &adds("?"));
    applied(&mut session, BEA).await;
    assert_eq!(game_gets(&session.client, &game_a, ARIA, "x").await, "x2");
    event_of(&mut session, ARIA, "x2").await;
    assert_eq!(system_lines(&session, ARIA), 0);
}

#[tokio::test]
async fn a_configuration_directory_behind_a_link() {
    let (game, listening) = game().await;
    let dir = ConfigDir::tcp_world(listening.addr().port(), ON).file(A, &adds("!"));
    let links = tempfile::tempdir().unwrap();
    let link = links.path().join("config");
    std::os::unix::fs::symlink(dir.path(), &link).unwrap();
    let mut session = started(watching(&link)).await;
    connected(&game, 1).await;
    up(&mut session, ARIA).await;
    save(&dir, A, &adds("?"));
    applied(&mut session, ARIA).await;
    assert_eq!(game_gets(&session.client, &game, ARIA, "hi").await, "hi?");
}

#[tokio::test]
async fn a_reload_after_a_pass_finds_no_change_of_a_script() {
    let (_game, _listening, dir, mut session) = aria_with(&adds("!")).await;
    save(&dir, A, &adds("?"));
    applied(&mut session, ARIA).await;
    let lines = reload_lines(session.server.socket()).await;
    assert!(!lines.contains(&applied_line(ARIA)), "{lines:?}");
}

// A saved script that does not load keeps the old scripts.

/// The pass of a syntax error on line 2 of `scripts/global/a.lua`, read to its script error.
async fn bad_pass() -> (ScriptedGame, Listening, ConfigDir, Session) {
    let (game, listening, dir, mut session) = aria_with(&adds("!")).await;
    save(&dir, A, BAD);
    script_error(&mut session, ARIA).await;
    (game, listening, dir, session)
}

#[tokio::test]
async fn a_syntax_error_in_a_saved_script() {
    let (game, _listening, _dir, mut session) = bad_pass().await;
    assert_eq!(game_gets(&session.client, &game, ARIA, "hi").await, "hi!");
    event_of(&mut session, ARIA, "hi!").await;
    let errors = script_errors(&session, ARIA);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].starts_with("scripts/global/a.lua:2: "),
        "{errors:?}"
    );
    assert_eq!(system_lines(&session, ARIA), 0);
    let warning = session
        .server
        .wait_stderr(|line| line.contains(ARIA) && line.contains(A));
    assert!(wait_until(BOUND, "the warning", warning).await.is_some());
}

#[tokio::test]
async fn the_script_loads_after_a_fix() {
    let (game, _listening, dir, mut session) = bad_pass().await;
    save(&dir, A, &adds("?"));
    applied(&mut session, ARIA).await;
    assert_eq!(game_gets(&session.client, &game, ARIA, "hi").await, "hi?");
}

// A pass reports each error once.

#[tokio::test]
async fn a_save_of_the_script_of_another_world_records_no_error_again() {
    let (game_a, _game_b, _listening, dir, mut session) = aria_and_bea(&[]).await;
    save(&dir, "scripts/characters/alpha/aria/a.lua", BAD);
    script_error(&mut session, ARIA).await;
    save(&dir, "scripts/characters/alpha/bea/b.lua", &adds("?"));
    applied(&mut session, BEA).await;
    assert_eq!(game_gets(&session.client, &game_a, ARIA, "hi").await, "hi");
    event_of(&mut session, ARIA, "hi").await;
    let errors = script_errors(&session, ARIA);
    assert_eq!(errors.len(), 1, "{errors:?}");
}

#[tokio::test]
async fn a_script_with_a_name_that_is_not_valid() {
    let bad = "scripts/characters/alpha/aria/Greet.lua";
    let (_game_a, _game_b, _listening, dir, mut session) = aria_and_bea(&[]).await;
    save(&dir, bad, &adds("?"));
    let named = session.server.wait_stderr(|line| line.contains(bad));
    assert!(
        wait_until(BOUND, "the line of the bad name", named)
            .await
            .is_some()
    );
    save(&dir, "scripts/characters/alpha/bea/b.lua", &adds("?"));
    applied(&mut session, BEA).await;
    let stderr = all_stderr(session.server).await;
    let named: Vec<&String> = stderr.iter().filter(|line| line.contains(bad)).collect();
    assert_eq!(named.len(), 1, "{stderr:?}");
}

// A pass changes only the scripts.

#[tokio::test]
async fn a_changed_field_waits_for_the_reload() {
    let (_game, _listening, dir, mut session) = aria_with(&adds("!")).await;
    let dir = dir.file("characters/alpha/aria.toml", &format!("{ON}columns = 72\n"));
    save(&dir, A, &adds("?"));
    applied(&mut session, ARIA).await;
    let lines = reload_lines(session.server.socket()).await;
    assert_eq!(lines, ["alpha/aria: changed, applied"]);
}

#[tokio::test]
async fn a_new_world_waits_for_the_reload() {
    let (_game, _listening, dir, mut session) = aria_with(&adds("!")).await;
    let dir = dir
        .file("games/beta.toml", support::BASE_GAME)
        .file("characters/beta/ben.toml", "");
    save(&dir, A, &adds("?"));
    applied(&mut session, ARIA).await;
    let worlds = session.client.list_worlds().await.unwrap();
    let names: Vec<&str> = worlds.iter().map(|world| world.name.as_str()).collect();
    assert_eq!(names, [ARIA]);
}

#[tokio::test]
async fn a_disable_of_the_toml_file_applies_with_the_saved_script() {
    let (game, listening) = game().await;
    let dir = ConfigDir::tcp_world(listening.addr().port(), ON)
        .file(A, &adds("!"))
        .file("scripts/global/b.lua", &adds("."));
    let mut session = started(watching(dir.path())).await;
    connected(&game, 1).await;
    up(&mut session, ARIA).await;
    let dir = dir.file(
        "characters/alpha/aria.toml",
        &format!("{ON}disable.scripts = [\"a\"]\n"),
    );
    save(&dir, "scripts/global/b.lua", &adds("?"));
    applied(&mut session, ARIA).await;
    assert_eq!(game_gets(&session.client, &game, ARIA, "hi").await, "hi?");
}

// A world that does not resolve at a pass keeps its scripts.

/// The pass of a saved global script that adds `?` beside an unknown field in the file of
/// `alpha/aria`, read to the system line of `alpha/bea`.
async fn bad_file_pass() -> (
    ScriptedGame,
    ScriptedGame,
    [Listening; 2],
    ConfigDir,
    Session,
) {
    let (game_a, game_b, listening, dir, mut session) = aria_and_bea(&[(A, &adds("!"))]).await;
    let dir = dir.file("characters/alpha/aria.toml", &format!("{ON}bogus = 1\n"));
    save(&dir, A, &adds("?"));
    applied(&mut session, BEA).await;
    (game_a, game_b, listening, dir, session)
}

#[tokio::test]
async fn a_bad_character_file_beside_a_saved_global_script() {
    let (game_a, game_b, _listening, _dir, session) = bad_file_pass().await;
    assert_eq!(game_gets(&session.client, &game_a, ARIA, "hi").await, "hi!");
    assert_eq!(game_gets(&session.client, &game_b, BEA, "hi").await, "hi?");
    let config = session.client.client_config("tui", "linux", "laptop").await;
    let notices = config.unwrap().notices;
    assert!(
        !notices
            .iter()
            .any(|notice| notice.text.contains("characters/alpha/aria.toml")),
        "{notices:?}"
    );
    let stderr = all_stderr(session.server).await;
    let named: Vec<&String> = stderr
        .iter()
        .filter(|line| line.contains("characters/alpha/aria.toml"))
        .collect();
    assert!(named.is_empty(), "{stderr:?}");
}

#[tokio::test]
async fn a_world_that_did_not_resolve_takes_its_scripts_at_the_next_reload() {
    let (game_a, _game_b, _listening, dir, session) = bad_file_pass().await;
    let _dir = dir.file("characters/alpha/aria.toml", ON);
    reload(session.server.socket()).await;
    assert_eq!(game_gets(&session.client, &game_a, ARIA, "hi").await, "hi?");
}

#[tokio::test]
async fn a_reload_that_keeps_a_world_after_a_pass() {
    let (game, _listening, dir, mut session) = aria_with(&adds("!")).await;
    save(&dir, A, &adds("?"));
    applied(&mut session, ARIA).await;
    let _dir = dir.file("characters/alpha/aria.toml", &format!("{ON}bogus = 1\n"));
    let lines = reload_lines(session.server.socket()).await;
    assert!(!lines.contains(&applied_line(ARIA)), "{lines:?}");
    assert_eq!(game_gets(&session.client, &game, ARIA, "hi").await, "hi?");
}

// A pass leaves a fake world alone.

#[tokio::test]
async fn a_fake_world_beside_a_configured_world() {
    let fake = "beta/ben";
    let (game, listening) = game().await;
    let dir = ConfigDir::tcp_world(listening.addr().port(), ON).file(A, &adds("!"));
    let builder = watching(dir.path()).fake_world(fake, "BEN_PW", PW);
    let mut session = started(builder).await;
    session.welcome(fake).await;
    connected(&game, 1).await;
    up(&mut session, ARIA).await;
    save(&dir, A, &adds("?"));
    applied(&mut session, ARIA).await;
    session.client.send_text(fake, "hi").await.unwrap();
    session.line(fake, "You say, \"hi!\"").await;
}

// A server whose watcher cannot start runs on.

/// A configuration directory under a new temporary directory that does not exist yet.
fn missing() -> (tempfile::TempDir, std::path::PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("config");
    (root, path)
}

#[tokio::test]
async fn a_configuration_directory_that_does_not_exist() {
    let (_root, path) = missing();
    let session = started(watching(&path)).await;
    let stderr = all_stderr(session.server).await;
    let warnings: Vec<&String> = stderr
        .iter()
        .filter(|line| names_the_watcher(line))
        .collect();
    assert_eq!(warnings.len(), 1, "{stderr:?}");
}

/// The warnings about the watcher of a server whose directory `path` under the configuration
/// directory has `mode`.
async fn warnings_with_mode(path: &str, mode: u32) -> Vec<String> {
    let dir = ConfigDir::empty().file(A, &adds("!"));
    let path = dir.path().join(path);
    fs::set_permissions(&path, Permissions::from_mode(mode)).unwrap();
    let session = started(watching(dir.path())).await;
    let mut stderr = all_stderr(session.server).await;
    stderr.retain(|line| names_the_watcher(line));
    stderr
}

#[tokio::test]
async fn a_configuration_directory_that_others_can_write() {
    let warnings = warnings_with_mode("", 0o777).await;
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains("0777"), "{warnings:?}");
}

#[tokio::test]
async fn a_scripts_directory_that_the_group_can_write() {
    let warnings = warnings_with_mode("scripts", 0o775).await;
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(
        warnings[0].contains("scripts has the mode 0775"),
        "{warnings:?}"
    );
}

#[tokio::test]
async fn a_scripts_directory_that_others_can_only_read() {
    assert_eq!(warnings_with_mode("scripts", 0o755).await, [""; 0]);
}

#[tokio::test]
async fn a_reload_still_applies_a_script_with_no_watcher() {
    let (root, path) = missing();
    let session = started(watching(&path)).await;
    let dir = ConfigDir::at(root.path(), "config")
        .with_base()
        .file(A, &adds("!"));
    reload(session.server.socket()).await;
    let _dir = dir.file(A, &adds("?"));
    let lines = reload_lines(session.server.socket()).await;
    assert_eq!(lines, [applied_line(ARIA)]);
}

// The watcher of the scripts has a setting.

/// The stderr of a server of `builder` over a configuration directory that does not exist,
/// after it served `ListWorlds`.
async fn stderr_of(builder: impl FnOnce(&Path) -> ServerBuilder) -> Vec<String> {
    let (_root, path) = missing();
    let session = started(builder(&path)).await;
    all_stderr(session.server).await
}

#[tokio::test]
async fn the_setting_off_starts_no_watcher() {
    let stderr = stderr_of(|path| {
        ServerBuilder::new()
            .arg("--config")
            .arg(path)
            .arg("--script-watch")
            .arg("off")
            .env("MU_SCRIPT_WATCH", None::<&str>)
    })
    .await;
    assert!(
        !stderr.iter().any(|line| names_the_watcher(line)),
        "{stderr:?}"
    );
}

#[tokio::test]
async fn the_variable_turns_the_watcher_off() {
    let stderr = stderr_of(|path| {
        ServerBuilder::new()
            .arg("--config")
            .arg(path)
            .env("MU_SCRIPT_WATCH", Some("off"))
    })
    .await;
    assert!(
        !stderr.iter().any(|line| names_the_watcher(line)),
        "{stderr:?}"
    );
}

#[tokio::test]
async fn the_flag_wins_over_the_variable() {
    let stderr = stderr_of(|path| watching(path).env("MU_SCRIPT_WATCH", Some("off"))).await;
    let warnings = stderr.iter().filter(|line| names_the_watcher(line)).count();
    assert_eq!(warnings, 1, "{stderr:?}");
}

#[tokio::test]
async fn a_bad_value_of_the_setting() {
    let output = ServerBuilder::new()
        .arg("--script-watch")
        .arg("maybe")
        .output()
        .await;
    assert_eq!(output.status.code(), Some(2), "{}", support::ended(&output));
}
