//! The surfaces of the devices of a server, on the built binary: `mu client --surface`, the verbs of
//! `mu surface`, and the settings of a surface.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use rustix::process::Signal;
use serde_json::Value;
use support::pairing::{
    Device, Verb, client_on, config_in, desk, entries, has_mode, host, joined_host, on,
    paired_with, yes_after,
};
use support::presence::{
    Attached, attach_surface, position, wait_free, wait_tabs, wait_text, wait_world,
};
use support::process::{
    Answers, BOUND, PtyClient, PtyVerb, Relay, ServerBuilder, ServerProcess, Session, TWO_WORLDS,
    named, private_tempdir, restart, server_url, wait_until,
};
use support::{
    BARE, ConfigDir, HOST_FILE, HOST_ID, ended, fails_naming, files_under, layout_file, mu,
    mu_async, place_of, reload, stderr, stdout, succeeded,
};

mod support;

use support::SendText as _;

/// The message for a surface that another client runs, after the name of the surface.
const IN_USE: &str = "is in use on this device. Start another one with mu client --surface <name>";

/// The one fake world of most tests.
const ARIA: &[&str] = &["alpha/aria"];

/// The top row of a client with [`ARIA`].
const ARIA_TAB: &str = "[alpha/aria]";

const HIDE: &str = "echo = \"hide\"\n";

/// The words of `mu client` for the surface `name`, or for none.
fn flags(name: Option<&str>) -> Vec<&OsStr> {
    name.map_or_else(Vec::new, |name| {
        vec![OsStr::new("--surface"), OsStr::new(name)]
    })
}

/// Starts `mu client --surface <name>` on the socket `socket` of `server`.
fn start_on(server: &ServerProcess, socket: &Path, name: Option<&str>) -> PtyClient {
    let cwd = server.dir().path();
    PtyClient::start_args(socket, cwd, Answers::Default, &flags(name), &[])
}

/// Starts `mu client --surface <name>` on `server`.
fn start(server: &ServerProcess, name: Option<&str>) -> PtyClient {
    start_on(server, server.socket(), name)
}

/// The output of `mu client --surface <name>` on `server`, which ends with the status 1.
async fn refused(server: &ServerProcess, name: Option<&str>) -> String {
    let url = server_url(server.socket());
    let mut args = vec!["client", "--server", &url];
    args.extend(name.into_iter().flat_map(|name| ["--surface", name]));
    refused_with(&args, &[]).await
}

async fn refused_with(args: &[&str], env: &[(&str, Option<&str>)]) -> String {
    let mut client = PtyVerb::start_sized(args, env, (24, 80));
    let code = client.exit_code().await;
    let text = String::from_utf8_lossy(&client.output()).into_owned();
    assert_eq!(code, 1, "{text}");
    text
}

/// The stdout of `mu surface <args>` on `server`, which ends with the status 0.
async fn surface(server: &ServerProcess, args: &[&str]) -> String {
    let output = on(server, &[&["surface"], args].concat()).await;
    assert_eq!(output.status.code(), Some(0), "{}", ended(&output));
    stdout(&output)
}

/// One line of `mu surface list`.
#[derive(Debug)]
struct Row {
    name: String,
    presence: String,
    world: String,
}

impl Row {
    /// The columns of `line`, which must be exactly the columns of a row.
    fn of(line: &str) -> Self {
        let cells = line.split("  ").map(|cell| cell.trim().to_owned());
        let cells: Vec<String> = cells.filter(|cell| !cell.is_empty()).collect();
        let Ok([name, presence, world]) = <[String; 3]>::try_from(cells) else {
            panic!("not the columns of a surface: {line}");
        };
        Self {
            name,
            presence,
            world,
        }
    }
}

/// Each line of `mu surface list` on `server`.
async fn rows(server: &ServerProcess) -> Vec<Row> {
    let list = surface(server, &["list"]).await;
    list.lines().map(Row::of).collect()
}

/// The entries of `mu surface list --json` on `server`.
async fn listed(server: &ServerProcess) -> Vec<Value> {
    serde_json::from_str(&surface(server, &["list", "--json"]).await).unwrap()
}

/// The entry of the surface `name` of the host in [`listed`].
async fn entry(server: &ServerProcess, name: &str) -> Value {
    let entries = listed(server).await;
    let mut found = entries.iter().filter(|entry| entry["name"] == name);
    let entry = found
        .next()
        .unwrap_or_else(|| panic!("no {name} in {entries:?}"));
    assert!(found.next().is_none(), "{entries:?}");
    entry.clone()
}

/// Each surface that `mu surface list` shows, as `<device>#<surface>`.
async fn names(server: &ServerProcess) -> Vec<String> {
    let entries = listed(server).await;
    let text = |entry: &Value, key: &str| entry[key].as_str().unwrap().to_owned();
    let name = |entry| format!("{}#{}", text(entry, "device"), text(entry, "name"));
    entries.iter().map(name).collect()
}

/// Waits until `mu surface list` shows that a client runs the surface `name`, or that none does.
async fn wait_runs(server: &ServerProcess, name: &str, runs: bool) {
    let client = server.client();
    wait_until(BOUND, format_args!("{name} runs: {runs}"), async {
        loop {
            let surfaces = client.list_surfaces().await.unwrap().surfaces;
            let mut found = surfaces.iter().filter(|surface| surface.name == name);
            if found.any(|surface| surface.attached == runs) {
                return;
            }
            tokio::task::yield_now().await;
        }
    })
    .await;
}

/// A client of the host of `server` that runs the surface `name` with the current world `world`.
/// The server must list `alpha/aria`.
async fn runs_in(server: &ServerProcess, name: &str, world: &str) -> Attached {
    let client = server.client();
    let attached = attach_surface(&client, name).await;
    let id = named(&client, world).await.id();
    attached
        .states
        .send_modify(|state| state.current_world = Some(id));
    wait_world(&client, attached.surface, id).await;
    attached
}

/// Makes the surface `name` of the host of `server`, whose client then ends with the current world
/// `world`. The server must list `alpha/aria`.
async fn ended_in(server: &ServerProcess, name: &str, world: &str) {
    drop(runs_in(server, name, world).await);
    wait_runs(server, name, false).await;
}

/// Makes the surface `name` of the host of `server`, which no client runs then.
async fn made(server: &ServerProcess, name: &str) {
    drop(server.client().open_surface(name).await.unwrap());
    wait_runs(server, name, false).await;
}

/// The path of the settings of the surface of `entry`, from the configuration directory.
fn file_of(entry: &Value) -> String {
    let id = |key: &str| entry[key].as_str().unwrap().to_owned();
    format!("clients/surfaces/{}/{}.toml", id("device_id"), id("id"))
}

/// Writes `text` as the settings of the surface `name` of the host of `server`, which then reads
/// its directory again. Gives the path of the file.
async fn give(server: &ServerProcess, name: &str, text: &str) -> PathBuf {
    let file = file_of(&entry(server, name).await);
    let config = config_in(server.dir().path()).file(&file, text);
    succeeded(&reload(server.socket()).await);
    config.path().join(file)
}

/// `builder` with the layout `bare`, which has no world tabs, in its configuration.
fn with_bare(builder: ServerBuilder) -> ServerBuilder {
    config_in(builder.dir()).file("clients/layouts/bare.toml", &layout_file(BARE));
    builder
}

/// Waits until `client` shows the greeting of `alpha/aria` and no world tab.
async fn wait_no_tab(client: &PtyClient) {
    client
        .wait_rows("a screen with no world tab", |rows| {
            let has = |text: &str| rows.iter().any(|row| row.contains(text));
            has("Welcome") && !has(ARIA_TAB)
        })
        .await;
}

#[tokio::test]
async fn three_terminals_run_three_surfaces() {
    let server = desk().fake_worlds(ARIA).start().await;
    let clients = [None, Some("chat"), Some("main-only")].map(|name| start(&server, name));
    for client in &clients {
        wait_tabs(client, ARIA_TAB).await;
    }
    let rows = rows(&server).await;
    let shown: Vec<_> = rows
        .iter()
        .map(|row| (row.name.as_str(), row.presence.as_str()))
        .collect();
    let expected = ["desk#chat", "desk#default", "desk#main-only"];
    assert_eq!(shown, expected.map(|name| (name, "attached")));
}

#[tokio::test]
async fn the_first_start_makes_a_surface() {
    let server = desk().fake_worlds(ARIA).start().await;
    let mut first = start(&server, Some("chat"));
    wait_text(&first, "new surface chat").await;
    first.quit().await;
    wait_free(&server.client(), "chat").await;
    let second = start(&server, Some("chat"));
    second.wait_greeting().await;
    assert!(!second.contents().contains("new surface"));
    assert_eq!(names(&server).await, ["desk#chat"]);
}

#[tokio::test]
async fn the_surface_default_gives_no_notice() {
    let server = host().fake_worlds(ARIA).start().await;
    let client = start(&server, None);
    client.wait_greeting().await;
    assert!(!client.contents().contains("new surface"));
    let list = surface(&server, &["list"]).await;
    assert_eq!(list.lines().count(), 1, "{list}");
    assert!(list.contains("#default"), "{list}");
}

#[tokio::test]
async fn a_client_with_a_bad_surface_name() {
    let server = desk().start().await;
    let text = refused(&server, Some("My Chat")).await;
    assert!(text.contains("My Chat"), "{text}");
    assert_eq!(surface(&server, &["list"]).await, "no surfaces\n");
}

#[test]
fn the_client_checks_the_surface_name_before_any_call() {
    // Without a terminal, a client with a good name ends with the text about the terminal.
    let output = mu(&["client", "--surface", "My Chat"]);
    assert_eq!(output.status.code(), Some(1));
    fails_naming(&output, &["My Chat"]);
}

/// Starts `mu client <args>` on `device`, which joined `desk`.
fn start_there(device: &Device, args: &[&OsStr]) -> PtyClient {
    let env = device
        .env()
        .map(|(name, value)| (name, value.map(OsStr::new)));
    let cwd = device.data.path();
    PtyClient::start_url("mu://desk", cwd, Answers::Default, args, &env)
}

#[tokio::test]
async fn one_surface_name_on_two_devices() {
    let server = desk().fake_worlds(ARIA).start().await;
    let laptop = Device::new();
    paired_with(&server, &laptop, "laptop", &["--scope", "play"]).await;
    let here = start(&server, Some("chat"));
    let there = start_there(&laptop, &flags(Some("chat")));
    for client in [&here, &there] {
        wait_tabs(client, ARIA_TAB).await;
    }
    assert_eq!(names(&server).await, ["desk#chat", "laptop#chat"]);
}

#[tokio::test]
async fn a_surface_keeps_its_id() {
    let server = desk().fake_worlds(ARIA).start().await;
    made(&server, "chat").await;
    let id = entry(&server, "chat").await["id"].clone();
    surface(&server, &["rename", "chat", "pages"]).await;
    restart(server.socket()).await;
    assert_eq!(entry(&server, "pages").await["id"], id);
}

#[tokio::test]
async fn a_surface_that_is_made_again_has_a_new_id() {
    let server = desk().fake_worlds(ARIA).start().await;
    made(&server, "chat").await;
    let file = give(&server, "chat", HIDE).await;
    let id = entry(&server, "chat").await["id"].clone();
    surface(&server, &["remove", "chat", "--yes"]).await;
    made(&server, "chat").await;
    assert_ne!(entry(&server, "chat").await["id"], id);
    let shown = surface(&server, &["show", "chat"]).await;
    assert!(shown.contains("no settings"), "{shown}");
    assert!(!file.exists());
}

#[tokio::test]
async fn a_second_plain_start_fails() {
    let server = desk().fake_worlds(ARIA).start().await;
    let first = start(&server, None);
    wait_tabs(&first, ARIA_TAB).await;
    let text = refused(&server, None).await;
    let expected = format!("the surface default {IN_USE}");
    assert!(text.contains(&expected), "{text}");
    wait_tabs(&first, ARIA_TAB).await;
}

#[tokio::test]
async fn a_second_start_with_a_name_fails() {
    let server = desk().fake_worlds(ARIA).start().await;
    let first = start(&server, Some("chat"));
    wait_tabs(&first, ARIA_TAB).await;
    let text = refused(&server, Some("chat")).await;
    assert!(
        text.contains(&format!("the surface chat {IN_USE}")),
        "{text}"
    );
}

#[tokio::test]
async fn a_killed_client_frees_its_surface() {
    let server = desk().fake_worlds(ARIA).start().await;
    let first = start(&server, Some("chat"));
    wait_tabs(&first, ARIA_TAB).await;
    first.kill();
    wait_runs(&server, "chat", false).await;
    wait_tabs(&start(&server, Some("chat")), ARIA_TAB).await;
}

#[tokio::test]
async fn a_killed_server_frees_each_surface() {
    let mut server = desk().fake_worlds(ARIA).start().await;
    let first = start(&server, Some("chat"));
    wait_tabs(&first, ARIA_TAB).await;
    first.kill();
    server.signal(Signal::KILL);
    server.wait_exit().await;
    let again = desk_again(&server).start().await;
    wait_tabs(&start(&again, Some("chat")), ARIA_TAB).await;
}

/// A server with [`ARIA`] in the directory of `server`, which ended.
fn desk_again(server: &ServerProcess) -> ServerBuilder {
    let dir = server.dir();
    let config = config_in(dir.path());
    let builder = ServerBuilder::new().in_dir(dir);
    let builder = builder.arg("--config").arg(config.path());
    builder.journal_in(dir.path()).fake_worlds(ARIA)
}

#[tokio::test]
async fn a_client_that_lost_its_surface_ends() {
    let server = desk().fake_worlds(ARIA).start().await;
    let relay = Relay::before(&server);
    let data = private_tempdir();
    let start = |socket: &Path| {
        let env = [("XDG_DATA_HOME", Some(data.path().as_os_str()))];
        let args = flags(Some("chat"));
        PtyClient::start_args(socket, data.path(), Answers::Default, &args, &env)
    };
    let mut first = start(relay.socket());
    first.wait_greeting().await;
    // No hint and no help text on the screen holds this word.
    let draft = "zebra";
    first.send(draft.as_bytes());
    wait_text(&first, draft).await;
    relay.hold();
    assert!(relay.cut() >= 1, "no connection to cut");
    wait_runs(&server, "chat", false).await;
    let mut second = start(server.socket());
    second.wait_greeting().await;
    relay.release();
    let status = first.exit_within(BOUND).await.expect("the client ends");
    assert_eq!(status.exit_code(), 1);
    let text = String::from_utf8_lossy(&first.output()).into_owned();
    assert!(
        text.contains(&format!("the surface chat {IN_USE}")),
        "{text}"
    );
    second.send(b"/draft-list\r");
    wait_text(&second, draft).await;
}

/// Restarts `server`, and gives the entry of `chat` in the new run after its client came back.
async fn chat_after_a_restart(server: &ServerProcess) -> Value {
    restart(server.socket()).await;
    wait_runs(server, "chat", true).await;
    entry(server, "chat").await
}

#[tokio::test]
async fn a_client_keeps_its_surface_over_a_restart() {
    let server = desk().fake_worlds(ARIA).start().await;
    let client = start(&server, Some("chat"));
    wait_tabs(&client, ARIA_TAB).await;
    let id = entry(&server, "chat").await["id"].clone();
    assert_eq!(chat_after_a_restart(&server).await["id"], id);
}

#[tokio::test]
async fn a_client_makes_its_surface_again() {
    let server = ServerBuilder::new().fake_worlds(ARIA).start().await;
    let client = start(&server, Some("chat"));
    wait_tabs(&client, ARIA_TAB).await;
    assert_eq!(chat_after_a_restart(&server).await["attached"], true);
}

const ALT_RIGHT: &[u8] = b"\x1b[1;3C";

#[tokio::test]
async fn the_last_world_comes_back() {
    let server = desk().fake_worlds(TWO_WORLDS).start().await;
    let mut client = start(&server, Some("chat"));
    client.wait_greeting().await;
    client.send(ALT_RIGHT);
    client
        .wait_top("beta/bryn", |top| top.contains("[beta/bryn]"))
        .await;
    // No wait for a report: the client tells its last world at its end.
    client.quit().await;
    wait_free(&server.client(), "chat").await;
    let again = start(&server, Some("chat"));
    again
        .wait_top("beta/bryn", |top| top.contains("[beta/bryn]"))
        .await;
}

#[tokio::test]
async fn another_surface_starts_with_the_first_world() {
    let server = desk().fake_worlds(TWO_WORLDS).start().await;
    ended_in(&server, "chat", "beta/bryn").await;
    let client = start(&server, None);
    client
        .wait_top("a current world", |top| top.contains('['))
        .await;
    let rows = client.rows();
    assert!(rows[0].contains(ARIA_TAB), "{rows:?}");
}

#[tokio::test]
async fn a_last_world_that_is_gone() {
    let builder = desk();
    let game = support::game_file("127.0.0.1", 1, "");
    config_in(builder.dir())
        .file("games/alpha.toml", &game)
        .file("games/beta.toml", &game)
        .file("characters/alpha/aria.toml", "autoconnect = false\n")
        .file("characters/beta/bryn.toml", "autoconnect = false\n");
    let server = builder.start().await;
    ended_in(&server, "chat", "beta/bryn").await;
    succeeded(&on(&server, &["world", "remove", "beta/bryn"]).await);
    let client = start(&server, Some("chat"));
    client
        .wait_top("alpha/aria", |top| top.contains(ARIA_TAB))
        .await;
}

/// The stdout of `mu config show <args>` on `server`.
async fn config(server: &ServerProcess, args: &[&str]) -> String {
    let output = on(server, &[&["config", "show"], args].concat()).await;
    succeeded(&output);
    stdout(&output)
}

#[tokio::test]
async fn the_surface_wins_over_the_device() {
    let server = desk().start().await;
    made(&server, "chat").await;
    made(&server, "default").await;
    let conf = config_in(server.dir().path()).file(HOST_FILE, "echo = \"show\"\n");
    let file = give(&server, "chat", HIDE).await;
    let file = file.strip_prefix(conf.path());
    let of_chat = format!("echo = \"hide\" # {}", file.unwrap().display());
    let of_device = support::of_host("echo = \"show\"");
    for (name, line) in [("chat", of_chat), ("default", of_device)] {
        let shown = config(&server, &["--surface", name]).await;
        assert!(shown.lines().any(|each| each == line), "{line}\n{shown}");
    }
}

#[tokio::test]
async fn each_surface_shows_the_layout_of_the_device() {
    let builder = with_bare(desk()).fake_worlds(ARIA);
    config_in(builder.dir()).file(HOST_FILE, "layout = \"bare\"\n");
    let server = builder.start().await;
    for client in [None, Some("chat")].map(|name| start(&server, name)) {
        wait_no_tab(&client).await;
    }
}

/// A server that ended, whose host `desk` has the surface `chat`, and the path of the settings of
/// that surface in the configuration.
async fn ended_with_chat() -> (ServerProcess, String) {
    let mut server = desk().start().await;
    made(&server, "chat").await;
    let file = file_of(&entry(&server, "chat").await);
    server.signal(Signal::TERM);
    server.wait_exit().await;
    (server, file)
}

#[tokio::test]
async fn bad_settings_name_the_surface() {
    let (server, file) = ended_with_chat().await;
    config_in(server.dir().path()).file(&file, "echo = \"loud\"\n");
    let again = desk_again(&server).start().await;
    let names = [file.as_str(), "desk#chat", "echo"];
    let has_all = |line: &str| names.iter().all(|name| line.contains(name));
    let line = again.wait_stderr(has_all).await;
    assert!(line.is_some(), "{:?}", again.stderr());
}

#[tokio::test]
async fn a_settings_file_with_the_name_of_a_surface() {
    let (server, _) = ended_with_chat().await;
    let file = format!("clients/surfaces/{HOST_ID}/chat.toml");
    config_in(server.dir().path()).file(&file, HIDE);
    let again = desk_again(&server).start().await;
    let line = again.wait_stderr(|line| line.contains(&file)).await;
    assert!(line.is_some(), "{:?}", again.stderr());
    let shown = config(&again, &["--surface", "chat"]).await;
    let expected = "echo = \"dim\" # default";
    assert!(shown.lines().any(|line| line == expected), "{shown}");
}

#[tokio::test]
async fn a_world_rename_changes_the_settings_of_a_surface() {
    let builder = desk();
    config_in(builder.dir())
        .file("games/alpha.toml", &support::game_file("127.0.0.1", 1, ""))
        .file("characters/alpha/aria.toml", "autoconnect = false\n");
    let server = builder.start().await;
    made(&server, "chat").await;
    let text = "[world-layouts]\n\"alpha/aria\" = \"default\"\n";
    let file = give(&server, "chat", text).await;
    let output = on(&server, &["world", "rename", "alpha/aria", "alpha/bryn"]).await;
    succeeded(&output);
    let expected = "[world-layouts]\n\"alpha/bryn\" = \"default\"\n";
    assert_eq!(fs::read_to_string(file).unwrap(), expected);
}

#[tokio::test]
async fn doctor_checks_the_settings_of_a_surface() {
    let file = format!("clients/surfaces/{HOST_ID}/01ARZ3NDEKTSV4RRFFQ69G5FAV.toml");
    let dir = ConfigDir::empty().file(&file, "echo = \"loud\"\n");
    let run = private_tempdir();
    let url = server_url(&run.path().join("s.sock"));
    let config = dir.path().to_str().unwrap();
    let output = mu_async(&["doctor", "--config", config, "--server", &url], &[]).await;
    let shown = stdout(&output);
    // The name of the bad entry shows that the server reads the file as a layer.
    let has_all = |line: &str| {
        ["configuration", "problem", &file, "echo"]
            .iter()
            .all(|name| line.contains(name))
    };
    assert!(shown.lines().any(has_all), "{shown}");
}

/// The clients of the surfaces `default` and `chat` on a server with `builder`, which each show the
/// world tab of `alpha/aria`.
async fn two_surfaces(builder: ServerBuilder) -> (ServerProcess, PtyClient, PtyClient) {
    let server = builder.fake_worlds(ARIA).start().await;
    let [plain, chat] = [None, Some("chat")].map(|name| start(&server, name));
    for client in [&plain, &chat] {
        client.wait_greeting().await;
    }
    (server, plain, chat)
}

/// Whether the settings of the host `desk` of `server` exist.
fn has_host_file(server: &ServerProcess) -> bool {
    config_in(server.dir().path())
        .path()
        .join(HOST_FILE)
        .exists()
}

#[tokio::test]
async fn a_layout_command_writes_to_the_surface() {
    let (server, plain, mut chat) = two_surfaces(with_bare(desk())).await;
    chat.send(b"/layout-use bare\r");
    wait_no_tab(&chat).await;
    wait_tabs(&plain, ARIA_TAB).await;
    assert!(!has_host_file(&server));
}

#[tokio::test]
async fn the_layout_of_a_surface_comes_back() {
    let server = with_bare(desk()).fake_worlds(ARIA).start().await;
    let mut chat = start(&server, Some("chat"));
    chat.wait_greeting().await;
    chat.send(b"/layout-use bare\r");
    wait_no_tab(&chat).await;
    chat.quit().await;
    wait_free(&server.client(), "chat").await;
    wait_no_tab(&start(&server, Some("chat"))).await;
}

#[tokio::test]
async fn two_surfaces_share_a_layout_file() {
    let builder = desk();
    config_in(builder.dir())
        .file("clients/global.toml", "layout = \"mine\"\n")
        .file("clients/layouts/mine.toml", &layout_file(BARE));
    let server = builder.fake_worlds(ARIA).start().await;
    let [plain, mut chat] = [None, Some("chat")].map(|name| start(&server, name));
    for client in [&plain, &chat] {
        wait_no_tab(client).await;
    }
    chat.send(b"/block-place tabs at top\r");
    for client in [&plain, &chat] {
        wait_tabs(client, ARIA_TAB).await;
    }
}

#[tokio::test]
async fn a_new_layout_has_the_name_of_the_surface() {
    let (server, plain, mut chat) = two_surfaces(desk()).await;
    chat.send(b"/block-hide tabs\r");
    wait_no_tab(&chat).await;
    wait_tabs(&plain, ARIA_TAB).await;
    wait_runs(&server, "chat", true).await;
    let shown = wait_settings(&server, "chat").await;
    assert_eq!(shown, "layout = \"desk-chat\"\n");
    let config = config_in(server.dir().path());
    assert_eq!(
        place_of(config.path(), "desk-chat"),
        ["output", "editor below main", "statusline below editor"]
    );
    assert!(!config.path().join("clients/layouts/desk.toml").exists());
}

/// Waits until the surface `name` of `server` has settings, and gives them.
async fn wait_settings(server: &ServerProcess, name: &str) -> String {
    let config = config_in(server.dir().path());
    let path = config.path().join(file_of(&entry(server, name).await));
    wait_until(BOUND, format_args!("the settings of {name}"), async {
        loop {
            if let Ok(text) = fs::read_to_string(&path) {
                return text;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
}

#[tokio::test]
async fn layout_forget_leaves_an_entry_of_the_device() {
    let builder = with_bare(desk()).fake_worlds(ARIA);
    let text = "[world-layouts]\n\"alpha/aria\" = \"bare\"\n";
    config_in(builder.dir()).file(HOST_FILE, text);
    let server = builder.start().await;
    let mut chat = start(&server, Some("chat"));
    wait_no_tab(&chat).await;
    chat.send(b"/layout-forget\r");
    wait_text(&chat, "layout forget --world alpha/aria").await;
    wait_no_tab(&chat).await;
    let path = config_in(server.dir().path()).path().join(HOST_FILE);
    assert_eq!(fs::read_to_string(path).unwrap(), text);
}

#[tokio::test]
async fn layout_use_for_a_surface() {
    let (server, plain, chat) = two_surfaces(with_bare(desk())).await;
    let output = on(&server, &["layout", "use", "bare", "--surface", "chat"]).await;
    assert_eq!(output.status.code(), Some(0), "{}", ended(&output));
    wait_no_tab(&chat).await;
    wait_tabs(&plain, ARIA_TAB).await;
    assert!(!has_host_file(&server));
}

#[tokio::test]
async fn a_device_with_the_scope_play_sets_the_layout_of_its_surface() {
    let server = desk().start().await;
    let laptop = Device::new();
    paired_with(&server, &laptop, "laptop", &["--scope", "play"]).await;
    drop(laptop.client().open_surface("chat").await.unwrap());
    let choose = ["layout", "use", "default", "--surface", "chat"];
    succeeded(&laptop.mu(&choose).await);
    let shown = surface(&server, &["show", "laptop#chat"]).await;
    let settings = "settings:\nlayout = \"default\"\n";
    assert!(shown.ends_with(settings), "{shown}");
}

#[tokio::test]
async fn an_edit_for_a_surface_sets_its_layout() {
    let (server, plain, chat) = two_surfaces(desk()).await;
    let hide = [
        "layout",
        "block-hide",
        "default",
        "tabs",
        "--surface",
        "chat",
    ];
    succeeded(&on(&server, &hide).await);
    wait_no_tab(&chat).await;
    wait_tabs(&plain, ARIA_TAB).await;
    assert_eq!(
        place_of(config_in(server.dir().path()).path(), "desk-chat"),
        ["output", "editor below main", "statusline below editor"]
    );
}

#[tokio::test]
async fn layout_use_for_an_unknown_surface() {
    let server = desk().start().await;
    let output = on(&server, &["layout", "use", "default", "--surface", "attic"]).await;
    fails_naming(&output, &["attic"]);
    assert_eq!(surface(&server, &["list"]).await, "no surfaces\n");
    assert!(!has_host_file(&server));
}

#[tokio::test]
async fn layout_use_names_the_surfaces_that_keep_theirs() {
    let server = with_bare(desk()).start().await;
    made(&server, "chat").await;
    made(&server, "default").await;
    give(&server, "chat", "layout = \"default\"\n").await;
    let output = on(&server, &["layout", "use", "bare"]).await;
    succeeded(&output);
    assert_eq!(stdout(&output), "chat keeps its own layout\n");
}

#[tokio::test]
async fn config_show_of_a_surface_of_another_device() {
    let server = desk().fake_worlds(ARIA).start().await;
    let laptop = Device::new();
    paired_with(&server, &laptop, "laptop", &[]).await;
    drop(laptop.client().open_surface("chat").await.unwrap());
    let file = file_of(&entry(&server, "chat").await);
    config_in(server.dir().path()).file(&file, HIDE);
    succeeded(&reload(server.socket()).await);
    let shown = config(&server, &["--surface", "laptop#chat"]).await;
    assert!(shown.contains("echo = \"hide\""), "{shown}");
}

#[tokio::test]
async fn a_device_with_the_scope_read_shows_the_configuration_of_a_surface() {
    let server = desk().start().await;
    made(&server, "chat").await;
    give(&server, "chat", HIDE).await;
    let tablet = Device::new();
    paired_with(&server, &tablet, "tablet", &["--scope", "read"]).await;
    let output = tablet
        .mu(&["config", "show", "--surface", "desk#chat"])
        .await;
    succeeded(&output);
    assert!(stdout(&output).contains("echo = \"hide\""));
}

#[tokio::test]
async fn config_show_of_an_unknown_surface() {
    let server = desk().start().await;
    let output = on(&server, &["config", "show", "--surface", "attic"]).await;
    fails_naming(&output, &["attic"]);
    assert_eq!(stdout(&output), "");
}

#[test]
fn config_show_with_both_flags() {
    let output = mu(&["config", "show", "--device", "laptop", "--surface", "chat"]);
    assert_eq!(output.status.code(), Some(2));
}

#[tokio::test]
async fn a_rename_of_a_surface_of_another_device() {
    let server = desk().start().await;
    let laptop = Device::new();
    paired_with(&server, &laptop, "laptop", &[]).await;
    made(&server, "chat").await;
    drop(laptop.client().open_surface("chat").await.unwrap());
    let said = surface(&server, &["rename", "laptop#chat", "pages"]).await;
    assert_eq!(said, "laptop#chat: renamed to pages\n");
    assert_eq!(names(&server).await, ["desk#chat", "laptop#pages"]);
}

#[tokio::test]
async fn surface_show_of_an_unknown_name() {
    let server = desk().start().await;
    let output = on(&server, &["surface", "show", "attic"]).await;
    fails_naming(&output, &["attic"]);
    assert_eq!(stdout(&output), "");
}

#[tokio::test]
async fn surface_list_shows_each_surface() {
    let server = desk().fake_worlds(TWO_WORLDS).start().await;
    ended_in(&server, "chat", "beta/bryn").await;
    let _client = attach_surface(&server.client(), "default").await;
    let rows = rows(&server).await;
    let [chat, default] = &rows[..] else {
        panic!("two lines: {rows:?}");
    };
    assert_eq!((&*chat.name, &*chat.world), ("desk#chat", "beta/bryn"));
    assert!(chat.presence.starts_with("last used "), "{chat:?}");
    assert_eq!(
        (&*default.name, &*default.presence, &*default.world),
        ("desk#default", "attached", "alpha/aria")
    );
}

#[tokio::test]
async fn surface_list_with_no_surface() {
    let server = host().start().await;
    assert_eq!(surface(&server, &["list"]).await, "no surfaces\n");
}

#[tokio::test]
async fn surface_list_json() {
    let server = desk().fake_worlds(ARIA).start().await;
    let _client = attach_surface(&server.client(), "default").await;
    let entries_of = listed(&server).await;
    let [entry] = &entries_of[..] else {
        panic!("one entry: {entries_of:?}");
    };
    let mut keys: Vec<&str> = entry
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    let expected = [
        "attached",
        "current_world",
        "device",
        "device_id",
        "id",
        "last_used",
        "name",
    ];
    assert_eq!(keys, expected);
    assert_eq!(entry["device"], "desk");
    assert_eq!(entry["name"], "default");
    assert_eq!(entry["attached"], true);
    assert_eq!(entry["current_world"], "alpha/aria");
    assert_eq!(entry["id"].as_str().unwrap().len(), 26);
    let devices = entries(&server).await;
    assert_eq!(entry["device_id"], devices[0]["id"]);
}

#[tokio::test]
async fn surface_show_prints_the_settings() {
    let server = desk().start().await;
    made(&server, "chat").await;
    let text = "# side screen\necho = \"hide\"\n";
    give(&server, "chat", text).await;
    let shown = surface(&server, &["show", "chat"]).await;
    let line = shown.lines().next().unwrap();
    assert_eq!(Row::of(line).name, "desk#chat");
    assert!(shown.ends_with(&format!("settings:\n{text}")), "{shown}");
}

#[tokio::test]
async fn surface_show_with_no_settings() {
    let server = desk().start().await;
    made(&server, "chat").await;
    let shown = surface(&server, &["show", "chat"]).await;
    assert!(shown.ends_with("no settings\n"), "{shown}");
    let shown = surface(&server, &["show", "chat", "--json"]).await;
    let mut shown: Value = serde_json::from_str(&shown).unwrap();
    let settings = shown.as_object_mut().unwrap().remove("settings");
    assert_eq!(settings, Some(Value::Null));
    assert_eq!(shown, entry(&server, "chat").await);
}

#[tokio::test]
async fn a_rename_of_a_surface_that_runs() {
    let server = desk().fake_worlds(ARIA).start().await;
    let client = start(&server, Some("chat"));
    client.wait_greeting().await;
    let clients = config_in(server.dir().path())
        .file("clients/global.toml", HIDE)
        .path()
        .join("clients");
    let bytes = || -> Vec<(PathBuf, Vec<u8>)> {
        let files = files_under(&clients).into_iter();
        files
            .map(|path| (path.clone(), fs::read(path).unwrap()))
            .collect()
    };
    let before = bytes();
    let said = surface(&server, &["rename", "chat", "pages"]).await;
    assert_eq!(said, "chat: renamed to pages\n");
    let rows = rows(&server).await;
    let [pages] = &rows[..] else {
        panic!("one line: {rows:?}");
    };
    assert_eq!((&*pages.name, &*pages.presence), ("desk#pages", "attached"));
    assert_eq!(bytes(), before);
}

#[tokio::test]
async fn a_surface_rename_to_a_name_in_use() {
    let server = desk().start().await;
    made(&server, "chat").await;
    made(&server, "pages").await;
    let output = on(&server, &["surface", "rename", "chat", "pages"]).await;
    fails_naming(&output, &["pages", "in use"]);
    assert_eq!(names(&server).await, ["desk#chat", "desk#pages"]);
}

#[tokio::test]
async fn a_rename_of_default() {
    let server = desk().fake_worlds(ARIA).start().await;
    made(&server, "default").await;
    surface(&server, &["rename", "default", "main-only"]).await;
    let client = start(&server, None);
    wait_tabs(&client, ARIA_TAB).await;
    assert_eq!(names(&server).await, ["desk#default", "desk#main-only"]);
    assert_eq!(entry(&server, "default").await["attached"], true);
    assert_eq!(entry(&server, "main-only").await["attached"], false);
}

/// `mu surface edit chat` on `server` with the shell command `editor` as the editor, which gets the
/// path of its file as `$1`.
fn edit_command(server: &ServerProcess, editor: &str) -> Command {
    let url = server_url(server.socket());
    // The shell that runs the editor adds the path as the last word.
    let editor = format!("sh -c '{editor}' editor");
    support::mu_command(
        &["surface", "edit", "chat", "--server", &url],
        &[("VISUAL", None), ("EDITOR", Some(&editor))],
    )
}

/// Runs [`edit_command`] to its exit.
async fn edited(server: &ServerProcess, editor: &str) -> Output {
    support::output_with_stdin(edit_command(server, editor), b"").await
}

/// An editor that writes `echo = "hide"`.
const HIDES: &str = r#"echo "echo = \"hide\"" > "$1""#;

#[tokio::test]
async fn surface_edit_reaches_an_open_client() {
    let beside = layout_file(&[
        "output",
        "editor below main",
        "output as sent right of main",
    ]);
    let builder = desk();
    config_in(builder.dir())
        .file("clients/layouts/mine.toml", &beside)
        .file(
            "clients/global.toml",
            "echo = \"show\"\nlayout = \"mine\"\n",
        );
    let server = builder.fake_worlds(ARIA).start().await;
    let mut client = start(&server, Some("chat"));
    wait_text(&client, "Welcome, aria.").await;
    client.send(b"hello\r");
    wait_text(&client, "> hello").await;
    let output = edited(&server, HIDES).await;
    succeeded(&output);
    assert_eq!(stdout(&output), "chat: saved\n");
    client.wait_no_echo().await;
}

#[tokio::test]
async fn surface_edit_with_no_change() {
    let server = desk().start().await;
    made(&server, "chat").await;
    give(&server, "chat", HIDE).await;
    let output = edited(&server, "true").await;
    succeeded(&output);
    assert_eq!(stdout(&output), "chat: not changed\n");
}

#[tokio::test]
async fn surface_edit_keeps_a_refused_text() {
    let server = desk().start().await;
    made(&server, "chat").await;
    let file = give(&server, "chat", HIDE).await;
    let output = edited(&server, r#"echo "echo = \"loud\"" > "$1""#).await;
    fails_naming(&output, &["echo"]);
    let error = stderr(&output);
    let (_, kept) = error.trim_end().rsplit_once("Your text is in ").unwrap();
    let kept = Path::new(kept);
    has_mode(kept, 0o600);
    assert_eq!(fs::read_to_string(kept).unwrap(), "echo = \"loud\"\n");
    fs::remove_file(kept).unwrap();
    assert_eq!(fs::read_to_string(file).unwrap(), HIDE);
}

#[tokio::test]
async fn a_rename_during_a_surface_edit() {
    let server = desk().start().await;
    made(&server, "chat").await;
    let url = server_url(server.socket());
    let mu = env!("CARGO_BIN_EXE_mu");
    let editor = format!(r#""{mu}" surface rename chat pages --server "{url}" && {HIDES}"#);
    succeeded(&edited(&server, &editor).await);
    let shown = surface(&server, &["show", "pages"]).await;
    assert!(shown.ends_with(HIDE), "{shown}");
}

/// `mu surface remove chat` on `server`, after `answer` on its stdin.
async fn remove_with(server: &ServerProcess, answer: &str) -> Verb {
    let url = server_url(server.socket());
    let mut verb = Verb::start(&["surface", "remove", "chat", "--server", &url], &[]);
    verb.answer(answer).await;
    verb
}

#[tokio::test]
async fn surface_remove_with_a_yes() {
    let server = desk().start().await;
    made(&server, "chat").await;
    let file = give(&server, "chat", HIDE).await;
    let mut verb = remove_with(&server, "y").await;
    let (code, text) = verb.exit().await;
    assert_eq!(code, Some(0), "{text}");
    let question = "Remove chat and delete its settings? [y/N]";
    assert!(text.contains(question), "{text}");
    assert_eq!(verb.out_lines(), ["chat: removed"]);
    assert_eq!(surface(&server, &["list"]).await, "no surfaces\n");
    assert!(!file.exists());
}

#[tokio::test]
async fn surface_remove_with_settings_that_are_no_text() {
    let server = desk().start().await;
    made(&server, "chat").await;
    let file = give(&server, "chat", HIDE).await;
    std::fs::write(&file, [0xff]).unwrap();
    let mut verb = remove_with(&server, "y").await;
    let (code, text) = verb.exit().await;
    assert_eq!(code, Some(0), "{text}");
    let question = "Remove chat and delete its settings? [y/N]";
    assert!(text.contains(question), "{text}");
    assert!(!file.exists());
}

#[tokio::test]
async fn surface_remove_with_a_no() {
    let server = desk().start().await;
    made(&server, "chat").await;
    let text = remove_with(&server, "n").await.fails().await;
    assert!(text.contains("Remove chat? [y/N]"), "{text}");
    assert_eq!(names(&server).await, ["desk#chat"]);
}

#[tokio::test]
async fn a_remove_keeps_the_read_positions() {
    let mut session = Session::start(desk().fake_worlds(ARIA)).await;
    session.line("alpha/aria", "Welcome, aria.").await;
    let Session { server, client, .. } = session;
    // The server takes no position after the last event of its journal.
    while client.send_text("alpha/aria", "hello").await.unwrap() < Some(10) {}
    let attached = attach_surface(&client, "chat").await;
    attached.sees(&client, 10).await;
    drop(attached);
    wait_runs(&server, "chat", false).await;
    surface(&server, &["remove", "chat", "--yes"]).await;
    assert_eq!(position(&client, "alpha/aria", "main").await, 10);
}

#[tokio::test]
async fn a_remove_of_a_surface_that_runs() {
    let server = desk().fake_worlds(ARIA).start().await;
    let client = start(&server, Some("chat"));
    wait_tabs(&client, ARIA_TAB).await;
    let output = on(&server, &["surface", "remove", "chat", "--yes"]).await;
    fails_naming(&output, &["chat", "in use"]);
    wait_tabs(&client, ARIA_TAB).await;
    assert_eq!(entry(&server, "chat").await["attached"], true);
}

#[tokio::test]
async fn a_rename_during_the_question_of_a_remove() {
    let server = desk().start().await;
    made(&server, "chat").await;
    made(&server, "pages").await;
    let pages = entry(&server, "pages").await["id"].clone();
    let renames = [["rename", "chat", "old"], ["rename", "pages", "chat"]];
    yes_after(&server, "surface", &["remove", "chat"], &renames).await;
    assert_eq!(names(&server).await, ["desk#chat"]);
    assert_eq!(entry(&server, "chat").await["id"], pages);
}

/// A server of [`desk`] with [`ARIA`], and the device `tablet` with the scope `read`.
async fn desk_and_reader() -> (ServerProcess, Device) {
    let server = desk().fake_worlds(ARIA).start().await;
    let tablet = Device::new();
    paired_with(&server, &tablet, "tablet", &["--scope", "read"]).await;
    (server, tablet)
}

#[tokio::test]
async fn two_clients_with_the_scope_read() {
    let (server, tablet) = desk_and_reader().await;
    let clients = [client_on(&tablet).await, client_on(&tablet).await];
    for client in &clients {
        wait_tabs(client, ARIA_TAB).await;
    }
    assert_eq!(surface(&server, &["list"]).await, "no surfaces\n");
}

#[tokio::test]
async fn a_named_surface_with_the_scope_read() {
    let (_server, tablet) = desk_and_reader().await;
    let args = ["client", "--server", "mu://desk", "--surface", "chat"];
    let text = refused_with(&args, &tablet.env()).await;
    assert!(text.contains("read") && text.contains("play"), "{text}");
}

/// A server with a device file that it cannot read, and a client on it.
async fn with_a_damaged_file() -> (ServerProcess, PtyClient) {
    let builder = with_bare(host()).fake_worlds(ARIA);
    fs::write(builder.dir().join("j.db.devices"), "not a database").unwrap();
    let server = builder.start().await;
    let client = start(&server, None);
    client.wait_greeting().await;
    (server, client)
}

#[tokio::test]
async fn a_client_with_a_damaged_device_file() {
    let (server, client) = with_a_damaged_file().await;
    wait_tabs(&client, ARIA_TAB).await;
    let text = refused(&server, Some("chat")).await;
    assert!(text.contains("j.db.devices"), "{text}");
    let list = on(&server, &["surface", "list"]).await;
    fails_naming(&list, &["j.db.devices"]);
}

#[tokio::test]
async fn a_verb_for_a_surface_with_a_damaged_device_file() {
    let server = with_bare(desk()).start().await;
    drop(server.client().open_surface("chat").await.unwrap());
    // The server holds the old file until the restart.
    let file = server.dir().path().join("j.db.devices");
    fs::remove_file(&file).unwrap();
    fs::write(&file, "not a database").unwrap();
    restart(server.socket()).await;

    for args in [
        &["layout", "use", "bare", "--surface", "chat"][..],
        &["config", "show", "--surface", "chat"],
    ] {
        let output = on(&server, args).await;
        fails_naming(&output, &[file.to_str().unwrap()]);
        let error = stderr(&output);
        assert!(!error.contains("no surface has this name"), "{error}");
    }
}

#[tokio::test]
async fn a_layout_command_with_no_surface() {
    let (server, mut client) = with_a_damaged_file().await;
    fs::remove_file(server.dir().path().join("j.db.devices")).unwrap();
    client.send(b"/layout-use bare\r");
    wait_text(&client, "no surface").await;
    wait_tabs(&client, ARIA_TAB).await;
    let config = config_in(server.dir().path());
    let devices = config.path().join("clients/devices");
    let files = fs::read_dir(devices).map_or(0, Iterator::count);
    assert_eq!(files, 0);
}

#[tokio::test]
async fn the_question_of_a_revoke_names_the_settings_of_a_surface() {
    let (server, laptop) = joined_host(&[]).await;
    drop(laptop.client().open_surface("chat").await.unwrap());
    let file = give(&server, "chat", HIDE).await;
    let url = server_url(server.socket());
    let mut verb = Verb::start(&["device", "revoke", "laptop", "--server", &url], &[]);
    verb.answer("n").await;
    let text = verb.fails().await;
    let question = "Revoke laptop with its surfaces and delete its settings? [y/N]";
    assert!(text.contains(question), "{text}");
    assert!(file.exists());
}

#[tokio::test]
async fn a_revoke_deletes_the_surfaces() {
    let (server, laptop) = joined_host(&[]).await;
    let config = config_in(server.dir().path());
    let mut file = PathBuf::new();
    for name in ["default", "chat"] {
        drop(laptop.client().open_surface(name).await.unwrap());
        let path = file_of(&entry(&server, name).await);
        file = config_in(server.dir().path())
            .file(&path, HIDE)
            .path()
            .join(path);
    }
    succeeded(&reload(server.socket()).await);
    let output = on(&server, &["device", "revoke", "laptop", "--yes"]).await;
    succeeded(&output);
    assert_eq!(stdout(&output), "laptop: revoked\n");
    assert_eq!(surface(&server, &["list"]).await, "no surfaces\n");
    let dir = file.parent().unwrap();
    assert!(dir.starts_with(config.path()) && !dir.exists());
}

#[tokio::test]
async fn the_presence_holds_two_surfaces() {
    let server = desk().fake_worlds(TWO_WORLDS).start().await;
    let _chat = runs_in(&server, "chat", "beta/bryn").await;
    let _default = attach_surface(&server.client(), "default").await;
    let presence = server.client().presence_now().await.unwrap();
    let [record] = &presence.records[..] else {
        panic!("one record: {presence:?}");
    };
    let surfaces = record.surfaces.iter();
    let shown: Vec<_> = surfaces
        .map(|each| {
            (
                each.name.as_str(),
                each.attached,
                each.current_world.as_deref(),
            )
        })
        .collect();
    let expected = [
        ("chat", true, Some("beta/bryn")),
        ("default", true, Some("alpha/aria")),
    ];
    assert_eq!(shown, expected);
}

#[tokio::test]
async fn the_presence_keeps_a_surface_over_a_restart() {
    let server = desk().fake_worlds(TWO_WORLDS).start().await;
    ended_in(&server, "chat", "beta/bryn").await;
    let before = entry(&server, "chat").await;
    restart(server.socket()).await;
    assert_eq!(entry(&server, "chat").await, before);
}
