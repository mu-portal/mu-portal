//! The scenarios of the device-pairing capability, on the built binary.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::process::Stdio;
use std::sync::Arc;

use data_encoding::{BASE32_NOPAD, BASE64_NOPAD, BASE64URL_NOPAD, HEXLOWER, HEXUPPER};
use futures::{Stream, StreamExt as _};
use iroh::Endpoint;
use iroh::endpoint::{Connection, RecvStream, SendStream};
use mu_client::ClientEvent;
use mu_identity::code::agree_as_device;
use mu_identity::endpoint::{self, ALPN};
use mu_identity::key::PrivateKey;
use mu_identity::link::Link;
use mu_identity::message::{self, FromDevice, FromServer, Hello};
use mu_identity::tls::{self, Protocol, client_config};
use mu_remote::join::Joining;
use mu_remote::store::{JoinedServer, PairingFile};
use mu_server::devices::store::DeviceFile;
use rustix::process::Signal;
use serde_json::json;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _, Join};

use collector::{Collector, Mode};
use support::pairing::{
    Device, NO_RELAYS, Verb, agree, config_in, desk, desk_and_laptop, device_file, devices, digits,
    entries, give_settings, has_mode, host, host_with, iroh_becomes, iroh_of, join, joined_host,
    on, on_host_dir, open_pairing, paired_with,
};
use support::presence::{attach, left};
use support::process::{
    BOUND, PtyClient, PtyVerb, Reaper, ServerBuilder, ServerProcess, restart, server_url,
    wait_until,
};
use support::{
    ConfigDir, HOST_FILE, HOST_ID, fails_naming, files_under, mu, mu_stdin, stderr, stdout,
};

#[path = "support/collector.rs"]
mod collector;
mod support;

const NO_DEVICES: &str = "no devices\n";

/// One line of `mu device list`.
#[derive(Debug)]
struct Row {
    name: String,
    scope: String,
    paired: String,
    presence: String,
    world: String,
    hash: String,
}

impl Row {
    /// The columns of `line`, which must be exactly the columns of a row.
    fn of(line: &str) -> Self {
        let cells = line.split("  ").map(|cell| cell.trim().to_owned());
        let cells: Vec<String> = cells.filter(|cell| !cell.is_empty()).collect();
        let Ok([name, scope, paired, presence, world, hash]) = <[String; 6]>::try_from(cells)
        else {
            panic!("not the columns of a device: {line}");
        };
        Self {
            name,
            scope,
            paired,
            presence,
            world,
            hash,
        }
    }
}

/// The line of `mu device list` for `name`.
async fn row(server: &ServerProcess, name: &str) -> Row {
    let text = devices(server).await;
    text.lines()
        .map(Row::of)
        .find(|row| row.name == name)
        .unwrap_or_else(|| panic!("no {name}: {text}"))
}

/// The name of the server in `link`.
fn name_in(link: &str) -> String {
    let link = Link::parse(&link.to_owned().into()).unwrap();
    link.name.to_string()
}

/// Asserts that `mu config show` works on the device with the arguments `args`.
async fn shows(device: &Device, args: &[&str]) {
    let output = device.mu(&[&["config", "show"], args].concat()).await;
    support::succeeded(&output);
}

/// The name that `verb` offers.
async fn offer(verb: &Verb) -> String {
    let line = verb.err("use the name ").await;
    let (_, rest) = line.split_once("use the name ").unwrap();
    rest.split_once('?').unwrap().0.to_owned()
}

#[tokio::test]
async fn a_pairing_from_start_to_end() {
    let (server, device) = joined_host(&[]).await;
    assert_eq!(row(&server, "laptop").await.scope, "play");
    has_mode(&device.file(), 0o600);
    has_mode(&device.data.path().join("mu"), 0o700);
    shows(&device, &[]).await;
}

#[tokio::test]
async fn two_pairings_at_once() {
    let server = host().start().await;
    let (_first, _) = open_pairing(&server, &[]).await;
    fails_naming(&on(&server, &["pair"]).await, &["a pairing is open"]);
}

#[tokio::test]
async fn mu_pair_starts_a_server() {
    let config = ConfigDir::empty().file("server.toml", NO_RELAYS);
    let machine = Device::new();
    let socket = machine.run.path().join("mu/server.sock");
    let _reaper = Reaper(machine.run.path().join("mu/server.log"));
    let env = [
        &machine.env()[..],
        &[
            ("MU_CONFIG", config.path().to_str()),
            ("MU_JOURNAL_KIND", None),
        ],
    ]
    .concat();
    let mut pair = Verb::start(&["pair", "--device", "desk"], &env);
    let link = pair.out("mu://pair/").await;
    assert!(socket.exists());
    let device = Device::new();
    let mut join = join(&device, &link, &[]).await;
    agree(&mut pair, &mut join).await;
    // No test helper made this file.
    has_mode(&machine.data.path().join("mu/journal.db.devices"), 0o600);
}

#[tokio::test]
async fn a_pairing_that_the_user_stops() {
    let server = host().start().await;
    let (mut pair, link) = open_pairing(&server, &[]).await;
    pair.signal(Signal::INT);
    pair.exit().await;
    iroh_becomes(&server, "idle").await;
    let error = join(&Device::new(), &link, &[]).await.fails().await;
    assert!(error.contains("too old or used"), "{error}");
    assert!(error.contains("mu pair"), "{error}");
    assert_eq!(devices(&server).await, NO_DEVICES);
}

#[tokio::test]
async fn a_relay_that_does_not_answer() {
    let port = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap().port()
    };
    let relay = format!("https://127.0.0.1:{port}/");
    let table = format!("[iroh]\nrelays = [\"{relay}\"]\n");
    let server = host_with(&table).start().await;
    let (mut pair, link) = open_pairing(&server, &[]).await;
    let warning = pair.err("warning").await;
    assert!(warning.contains(&relay), "{warning}");
    let device = Device::new();
    let mut join = join(&device, &link, &[]).await;
    agree(&mut pair, &mut join).await;
}

#[tokio::test]
async fn the_server_has_the_name_of_its_host() {
    let server = desk().start().await;
    let (mut pair, link) = open_pairing(&server, &[]).await;
    let device = Device::new();
    let mut join = join(&device, &link, &[]).await;
    agree(&mut pair, &mut join).await;
    assert_eq!(device.server_names(), ["desk"]);
}

#[tokio::test]
async fn an_offered_server_name_stays() {
    let builder = host();
    let file = DeviceFile::open_or_create(&builder.dir().join("j.db.devices")).unwrap();
    let name = mu_config::DeviceName::new("brave-otter").unwrap();
    file.set_name(&name).unwrap();
    drop(file);
    let server = builder.start().await;
    let (_pair, link) = open_pairing(&server, &[]).await;
    assert_eq!(name_in(&link), "brave-otter");
}

/// Asserts that `mu pair --device laptop` on `server` is refused, because a paired device has the
/// name.
async fn refuses_the_name_laptop(server: &ServerProcess) {
    let output = on(server, &["pair", "--device", "laptop"]).await;
    fails_naming(&output, &["laptop"]);
    assert_eq!(stdout(&output), "");
}

#[tokio::test]
async fn pair_with_the_name_of_a_paired_device() {
    let (server, _device) = joined_host(&[]).await;
    refuses_the_name_laptop(&server).await;
    left(&server.client()).await;
    refuses_the_name_laptop(&server).await;
    assert_eq!(row(&server, "desk").await.scope, "host");
}

#[tokio::test]
async fn a_pairing_with_the_name_of_the_host() {
    let server = desk().start().await;
    let (pair, link) = open_pairing(&server, &[]).await;
    let device = Device::new();
    let mut join = join(&device, &link, &["--device", "desk"]).await;
    join.err("has the name desk").await;
    offer(&join).await;
    // The server shows its code after an answer of the device, and the device gives none.
    join.end_stdin();
    let error = join.fails().await;
    assert!(!error.contains("the code is"), "{error}");
    assert!(!pair.err_lines().join("\n").contains("its code must be"));
}

#[tokio::test]
async fn a_pipe_gets_the_link_alone() {
    let server = host().start().await;
    let (mut pair, link) = open_pairing(&server, &[]).await;
    let device = Device::new();
    let mut join = join(&device, &link, &[]).await;
    agree(&mut pair, &mut join).await;
    assert_eq!(pair.out_lines(), [link]);
}

/// `mu pair` in a terminal of `rows` by `cols`, after it said what to do with the link, with
/// its screen.
async fn pair_on(server: &ServerProcess, rows: u16, cols: u16) -> vt100::Parser {
    let url = server_url(server.socket());
    let verb = PtyVerb::start_sized(&["pair", "--server", &url], &[], (rows, cols));
    verb.wait_text("five minutes").await;
    let mut parser = vt100::Parser::new(rows.try_into().unwrap(), cols.try_into().unwrap(), 0);
    parser.process(&verb.output());
    parser
}

/// The link on `screen`, which can go over more than one row.
fn link_on(screen: &vt100::Screen) -> String {
    let text = screen.contents();
    let start = text.find("mu://pair/").expect("a link");
    text[start..].lines().next().unwrap().to_owned()
}

/// The text of the QR code on `screen`, or none if there is no code.
fn code_on(screen: &vt100::Screen) -> Option<String> {
    const SCALE: usize = 4;
    let (rows, cols) = screen.size();
    let is_dark = |x: usize, y: usize| {
        let (x, y) = (x / SCALE, y / SCALE);
        let cell = screen.cell((y / 2).try_into().unwrap(), x.try_into().unwrap());
        cell.is_some_and(|cell| {
            let half = if y.is_multiple_of(2) { "▀" } else { "▄" };
            let light = vt100::Color::Idx(231);
            cell.bgcolor() == light && ["█", half].contains(&cell.contents())
        })
    };
    let (width, height) = (usize::from(cols.get()), usize::from(rows.get()) * 2);
    let mut image =
        rqrr::PreparedImage::prepare_from_bitmap(width * SCALE, height * SCALE, is_dark);
    let grids = image.detect_grids();
    grids.first().map(|grid| grid.decode().unwrap().1)
}

#[tokio::test]
async fn a_terminal_shows_the_code_of_the_link() {
    let server = host().start().await;
    let parser = pair_on(&server, 60, 100).await;
    let screen = parser.screen();
    assert_eq!(code_on(screen), Some(link_on(screen)));
}

#[tokio::test]
async fn a_narrow_terminal_shows_the_link() {
    let server = host().start().await;
    let parser = pair_on(&server, 60, 40).await;
    let screen = parser.screen();
    assert!(Link::parse(&link_on(screen).into()).is_ok());
    assert_eq!(code_on(screen), None);
    let text = screen.contents().replace('\n', "");
    assert!(text.contains("the terminal is too small"), "{text}");
}

/// `mu join` with `text` on stdin, on a new device.
fn join_with(text: &str) -> std::process::Output {
    let device = Device::new();
    let output = mu_stdin(&["join"], &device.env(), format!("{text}\n").as_bytes());
    assert_eq!(device.server_names(), [""; 0]);
    output
}

#[test]
fn a_text_that_is_no_link_is_not_shown() {
    let output = join_with("hello-7d1c");
    fails_naming(&output, &["the text is no link of mu pair"]);
    assert!(!stderr(&output).contains("7d1c"), "{}", stderr(&output));
}

#[test]
fn a_link_of_a_later_version_names_a_newer_mu() {
    fails_naming(&join_with("mu://pair/2/abc"), &["a newer mu"]);
}

#[test]
fn a_link_as_an_argument_is_a_usage_error() {
    assert_eq!(mu(&["join", "mu://pair/abc"]).status.code(), Some(2));
}

#[tokio::test]
async fn both_commands_show_the_same_code() {
    let server = host().start().await;
    let (pair, link) = open_pairing(&server, &[]).await;
    let device = Device::new();
    let join = join(&device, &link, &["--device", "laptop"]).await;
    let question = pair.err("its code must be").await;
    assert!(question.contains("laptop"), "{question}");
    assert!(question.contains("play"), "{question}");
    assert_eq!(digits(&question), digits(&join.err("the code is").await));
}

/// A pairing whose owner ends stdin, or answers with `answer`. The device gets no server and
/// the server no device. Gives the stderr of `mu join`.
async fn refused(answer: Option<&str>) -> String {
    let server = host().start().await;
    let (mut pair, link) = open_pairing(&server, &[]).await;
    let device = Device::new();
    let mut join = join(&device, &link, &["--device", "laptop"]).await;
    pair.err("its code must be").await;
    match answer {
        Some(answer) => pair.answer(answer).await,
        None => pair.end_stdin(),
    }
    pair.fails().await;
    let error = join.fails().await;
    assert_eq!(devices(&server).await, NO_DEVICES);
    assert_eq!(device.server_names(), [""; 0]);
    error
}

#[tokio::test]
async fn the_owner_says_no() {
    let error = refused(Some("n")).await;
    assert!(error.contains("the host refused this device"), "{error}");
}

#[tokio::test]
async fn an_empty_stdin_stores_nothing() {
    refused(None).await;
}

#[tokio::test]
async fn a_used_link() {
    let server = host().start().await;
    let (mut pair, link) = open_pairing(&server, &[]).await;
    let device = Device::new();
    let mut first = join(&device, &link, &["--device", "laptop"]).await;
    agree(&mut pair, &mut first).await;
    let error = join(&Device::new(), &link, &["--device", "tablet"])
        .await
        .fails()
        .await;
    assert!(error.contains("too old or used"), "{error}");
}

#[tokio::test]
async fn a_second_device_during_the_question() {
    let server = host().start().await;
    let (mut pair, link) = open_pairing(&server, &[]).await;
    let device = Device::new();
    let mut first = join(&device, &link, &["--device", "laptop"]).await;
    pair.err("its code must be").await;
    let error = join(&Device::new(), &link, &["--device", "tablet"])
        .await
        .fails()
        .await;
    assert!(error.contains("too old or used"), "{error}");
    agree(&mut pair, &mut first).await;
}

#[tokio::test]
async fn a_device_that_goes_away() {
    let server = host().start().await;
    let (mut pair, link) = open_pairing(&server, &[]).await;
    let key = PrivateKey::generate().unwrap();
    let name = mu_config::DeviceName::new("laptop").unwrap();
    let link = Link::parse(&link.into()).unwrap();
    let (joining, _) = Joining::start(&key, &link, &name, BOUND).await.unwrap();
    pair.err("its code must be").await;
    joining.close().await;
    let error = pair.fails().await;
    assert!(error.contains("laptop went away"), "{error}");
    assert_eq!(devices(&server).await, NO_DEVICES);
}

#[tokio::test]
async fn iroh_is_off() {
    let server = host_with("[iroh]\nenabled = false\n").start().await;
    let output = on(&server, &["pair"]).await;
    fails_naming(&output, &["iroh", "server.toml"]);
    assert_eq!(stdout(&output), "");
}

#[tokio::test]
async fn a_memory_journal_cannot_pair() {
    let server = ServerBuilder::new().start().await;
    let output = on(&server, &["pair"]).await;
    fails_naming(&output, &["journal"]);
    assert_eq!(stdout(&output), "");
}

#[tokio::test]
async fn a_taken_name_gets_an_offer() {
    let (server, _laptop) = joined_host(&[]).await;
    let (mut pair, link) = open_pairing(&server, &[]).await;
    let device = Device::new();
    let mut join = join(&device, &link, &["--device", "laptop"]).await;
    let offered = offer(&join).await;
    join.err("has the name laptop").await;
    join.answer("").await;
    agree(&mut pair, &mut join).await;
    row(&server, "laptop").await;
    row(&server, &offered).await;
}

#[tokio::test]
async fn a_taken_name_and_no_answer() {
    let (server, _laptop) = joined_host(&[]).await;
    let (_pair, link) = open_pairing(&server, &[]).await;
    let device = Device::new();
    let mut ended = join(&device, &link, &["--device", "laptop"]).await;
    offer(&ended).await;
    ended.end_stdin();
    let error = ended.fails().await;
    assert!(error.contains("--device"), "{error}");
}

#[tokio::test]
async fn the_same_device_gets_the_new_scope() {
    let (server, device) = joined_host(&[]).await;
    paired_with(&server, &device, "laptop", &["--scope", "read"]).await;
    assert_eq!(devices(&server).await.lines().count(), 1);
    assert_eq!(row(&server, "laptop").await.scope, "read");
    assert_eq!(device.server_names(), ["desk"]);
}

#[tokio::test]
async fn two_servers_with_one_name() {
    let (_first, device) = joined_host(&[]).await;
    let desk = device.servers().remove(0).key;
    let second = host().start().await;
    let (mut pair, link) = open_pairing(&second, &["--device", "desk"]).await;
    let mut join = join(&device, &link, &[]).await;
    let offered = offer(&join).await;
    join.answer("").await;
    agree(&mut pair, &mut join).await;
    let servers = device.servers();
    assert_eq!(servers.len(), 2);
    for server in servers {
        let expected = if server.key == desk { "desk" } else { &offered };
        assert_eq!(server.name.as_str(), expected);
    }
}

#[tokio::test]
async fn a_server_name_from_the_flag() {
    let server = host().start().await;
    let (mut pair, link) = open_pairing(&server, &["--device", "desk"]).await;
    let device = Device::new();
    let mut join = join(&device, &link, &["--name", "attic"]).await;
    agree(&mut pair, &mut join).await;
    shows(&device, &["--server", "mu://attic"]).await;
}

#[test]
fn an_unknown_scope() {
    assert_eq!(mu(&["pair", "--scope", "admin"]).status.code(), Some(2));
}

#[tokio::test]
async fn a_server_that_is_left() {
    let device = Device::joined(&["desk"]);
    let output = device.mu(&["leave", "desk"]).await;
    support::succeeded(&output);
    assert_eq!(stdout(&output), "desk: left\n");
    assert!(stderr(&output).contains("mu device revoke"));
    let _server = ServerBuilder::new()
        .socket_flag(None)
        .env("XDG_RUNTIME_DIR", Some(device.run.path()))
        .start()
        .await;
    shows(&device, &[]).await;
}

#[tokio::test]
async fn leave_names_the_known_servers() {
    let device = Device::joined(&["desk"]);
    fails_naming(&device.mu(&["leave", "attic"]).await, &["attic", "desk"]);
    assert_eq!(device.server_names(), ["desk"]);
}

#[tokio::test]
async fn device_list_shows_a_connected_device() {
    let server = host().fake_worlds(&["alpha/aria"]).start().await;
    let device = Device::new();
    paired_with(&server, &device, "laptop", &[]).await;
    let _attached = attach(device.client(), &server.client(), "laptop").await;
    let row = row(&server, "laptop").await;
    assert_eq!(row.scope, "play");
    let days: Vec<&str> = row.paired.split('-').collect();
    assert_eq!(days.len(), 3, "{row:?}");
    assert_eq!([&*row.presence, &*row.world], ["attached", "alpha/aria"]);
    assert_eq!(row.hash.len(), 16, "{row:?}");
}

#[tokio::test]
async fn a_list_shows_a_client_on_the_host() {
    let builder = ServerBuilder::new().host_device("desk");
    let server = builder.fake_worlds(&["alpha/aria"]).start().await;
    left(&server.client()).await;
    let row = row(&server, "desk").await;
    assert_eq!([&*row.scope, &*row.paired], ["host", "-"]);
    let last = row.presence.strip_prefix("last used ").expect("a last use");
    jiff::civil::DateTime::strptime("%Y-%m-%d %H:%M", last).expect("a date and a time");
    assert_eq!([&*row.world, &*row.hash], ["alpha/aria", "-"]);
}

#[tokio::test]
async fn a_device_that_never_attached() {
    let (server, device) = joined_host(&[]).await;
    let output = device.mu(&["world", "list"]).await;
    support::succeeded(&output);
    let row = row(&server, "laptop").await;
    assert_eq!([&*row.presence, &*row.world], ["not attached", "-"]);
}

#[tokio::test]
async fn device_list_with_no_device() {
    let server = host().start().await;
    assert_eq!(devices(&server).await, NO_DEVICES);
}

#[tokio::test]
async fn device_list_json() {
    let (server, _device) = desk_and_laptop(&[]).await;
    let entries = entries(&server).await;
    let id = entries[1]["id"].as_str().unwrap();
    assert_eq!(id.len(), 26, "{id}");
    let entry = |name, id, host, scope| {
        json!({
            "name": name, "id": id, "host": host, "scope": scope, "attached": false,
            "last_used": null, "current_world": null,
        })
    };
    assert_eq!(
        entries,
        [
            entry("desk", HOST_ID, true, "owner"),
            entry("laptop", id, false, "play"),
        ]
    );
}

#[tokio::test]
async fn device_list_prints_no_id() {
    let (server, _device) = joined_host(&[]).await;
    let entries = entries(&server).await;
    let text = devices(&server).await;
    assert!(text.contains("laptop"), "{text}");
    assert!(!text.contains(entries[0]["id"].as_str().unwrap()), "{text}");
}

#[tokio::test]
async fn device_show_prints_the_settings() {
    let (server, _device) = joined_host(&[]).await;
    let none = on(&server, &["device", "show", "laptop"]).await;
    assert!(
        stdout(&none).ends_with("\nno settings\n"),
        "{}",
        stdout(&none)
    );
    let settings = "# my laptop\necho = \"hide\"\n";
    give_settings(&server, "laptop", settings).await;
    let output = on(&server, &["device", "show", "laptop"]).await;
    support::succeeded(&output);
    for part in ["laptop", "play", settings] {
        assert!(stdout(&output).contains(part), "{}", stdout(&output));
    }
    let output = on(&server, &["device", "show", "laptop", "--json"]).await;
    let shown: serde_json::Value = serde_json::from_str(&stdout(&output)).unwrap();
    let mut entry = entries(&server).await.remove(0);
    entry["settings"] = json!(settings);
    assert_eq!(shown, entry);
}

#[tokio::test]
async fn device_show_of_an_unknown_name() {
    let (server, _device) = joined_host(&[]).await;
    let output = on(&server, &["device", "show", "attic"]).await;
    fails_naming(&output, &["attic"]);
    assert_eq!(stdout(&output), "");
}

#[tokio::test]
async fn device_has_no_verb_forget() {
    let server = desk().start().await;
    let output = on(&server, &["device", "forget", "desk"]).await;
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("forget"), "{}", stderr(&output));
    row(&server, "desk").await;
}

#[tokio::test]
async fn a_rename_of_the_host() {
    let builder = desk();
    let config = config_in(builder.dir()).file(HOST_FILE, "echo = \"hide\"\n");
    let server = builder.start().await;
    let files = || {
        let mut paths = files_under(&config.path().join("clients"));
        paths.sort();
        let read = |path: PathBuf| (fs::read(&path).unwrap(), path);
        paths.into_iter().map(read).collect::<Vec<_>>()
    };
    let before = files();
    let output = on(&server, &["device", "rename", "desk", "attic"]).await;
    support::succeeded(&output);
    assert_eq!(stdout(&output), "desk: renamed to attic\n");
    let shown = stdout(&on(&server, &["config", "show"]).await);
    assert!(shown.contains("echo = \"hide\""), "{shown}");
    assert_eq!(files(), before);
}

/// Asserts that `mu device rename laptop <new>` on `server` is refused with each of `parts`.
async fn refuses_the_rename(server: &ServerProcess, new: &str, parts: &[&str]) {
    let output = on(server, &["device", "rename", "laptop", new]).await;
    fails_naming(&output, parts);
    row(server, "laptop").await;
}

#[tokio::test]
async fn a_rename_to_a_name_in_use() {
    let (server, _device) = desk_and_laptop(&[]).await;
    refuses_the_rename(&server, "desk", &["desk", "in use"]).await;
}

#[tokio::test]
async fn a_rename_to_a_bad_name() {
    let (server, _device) = joined_host(&[]).await;
    refuses_the_rename(&server, "My Laptop", &["My Laptop"]).await;
}

#[tokio::test]
async fn a_device_name_of_65_characters() {
    let (server, _device) = joined_host(&[]).await;
    let name = "a".repeat(65);
    refuses_the_rename(&server, &name, &[&name]).await;
}

#[tokio::test]
async fn a_device_name_of_64_characters() {
    let (server, _device) = joined_host(&[]).await;
    let name = "a".repeat(64);
    support::succeeded(&on(&server, &["device", "rename", "laptop", &name]).await);
    row(&server, &name).await;
}

#[tokio::test]
async fn a_rename_keeps_the_id_over_a_restart() {
    let (server, _device) = joined_host(&[]).await;
    let before = entries(&server).await.remove(0);
    support::succeeded(&on(&server, &["device", "rename", "laptop", "tablet"]).await);
    restart(server.socket()).await;
    let after = entries(&server).await;
    let names: Vec<&str> = after
        .iter()
        .map(|entry| entry["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["tablet"]);
    assert_eq!(after[0]["id"], before["id"]);
}

#[tokio::test]
async fn a_rename_reaches_an_open_client() {
    let server = desk().fake_worlds(&["alpha/aria"]).start().await;
    let config = config_in(server.dir().path());
    let mut client = PtyClient::start(server.socket(), server.dir().path());
    client.wait_greeting().await;
    support::succeeded(&on(&server, &["device", "rename", "desk", "attic"]).await);
    // The client has the new name before it shows the notice of this later configuration.
    let config = config.file("clients/global.toml", "echo = \"loud\"\n");
    support::reload(server.socket()).await;
    client
        .wait_rows("the notice of the reload", |rows| {
            rows.iter().any(|row| row.contains("clients/global.toml"))
        })
        .await;
    client.send(b"/block-hide statusline\r");
    let layout = config.path().join("clients/layouts/attic.toml");
    wait_until(BOUND, "the saved layout", async {
        while !layout.exists() {
            tokio::task::yield_now().await;
        }
    })
    .await;
    assert!(!client.contents().contains("lost the server"));
}

/// Waits until `events` gives `name` as the name of the device.
async fn names_the_device(events: &mut (impl Stream<Item = ClientEvent> + Unpin), name: &str) {
    wait_until(BOUND, format_args!("the name {name}"), async {
        while events.next().await.unwrap() != ClientEvent::DeviceName(name.to_owned()) {}
    })
    .await;
}

#[tokio::test]
async fn a_rename_alone_sends_the_new_name() {
    let server = desk().start().await;
    let mut events = pin!(server.client().config_hashes());
    names_the_device(&mut events, "desk").await;
    support::succeeded(&on(&server, &["device", "rename", "desk", "attic"]).await);
    names_the_device(&mut events, "attic").await;
}

#[tokio::test]
async fn an_owner_device_revokes_another() {
    let (server, laptop) = joined_host(&[]).await;
    let tablet = Device::new();
    paired_with(&server, &tablet, "tablet", &["--scope", "owner"]).await;
    let output = tablet.mu(&["device", "revoke", "laptop", "--yes"]).await;
    support::succeeded(&output);
    assert_eq!(stdout(&output), "laptop: revoked\n");
    let output = laptop.mu(&["config", "show"]).await;
    fails_naming(&output, &["mu pair", "mu join"]);
}

#[tokio::test]
async fn a_play_device_renames_nothing() {
    let (server, laptop) = joined_host(&[]).await;
    let output = laptop.mu(&["device", "rename", "laptop", "attic"]).await;
    fails_naming(&output, &["scope owner"]);
    row(&server, "laptop").await;
}

/// Starts `mu device revoke laptop` on `server`, waits for its question, and answers `answer`.
async fn revoke_with(server: &ServerProcess, answer: &str) -> Verb {
    let url = server_url(server.socket());
    let mut verb = Verb::start(&["device", "revoke", "laptop", "--server", &url], &[]);
    verb.answer(answer).await;
    verb
}

/// The question of a revoke of the device `laptop`, which has settings.
const QUESTION: &str = "Revoke laptop and delete its settings? [y/N]";

#[tokio::test]
async fn device_revoke_with_a_yes() {
    let (server, _device) = joined_host(&[]).await;
    let file = give_settings(&server, "laptop", "echo = \"hide\"\n").await;
    let mut verb = revoke_with(&server, "y").await;
    let (code, text) = verb.exit().await;
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains(QUESTION), "{text}");
    assert_eq!(verb.out_lines(), ["laptop: revoked"]);
    assert!(!file.exists());
}

/// The id that `mu device list --json` on `server` shows for the device `name`, or none.
async fn shown_id(server: &ServerProcess, name: &str) -> Option<serde_json::Value> {
    let entries = entries(server).await;
    let entry = entries.iter().find(|entry| entry["name"] == name);
    entry.map(|entry| entry["id"].clone())
}

#[tokio::test]
async fn a_rename_during_the_question_of_a_revoke() {
    let (server, _laptop) = joined_host(&[]).await;
    paired_with(&server, &Device::new(), "tablet", &[]).await;
    let tablet = shown_id(&server, "tablet").await;
    let url = server_url(server.socket());
    let args = ["device", "revoke", "laptop", "--server", &url];
    let mut verb = tokio::process::Command::from(support::mu_command(&args, &[]))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let mut asked = Vec::new();
    let mut error = verb.stderr.take().unwrap();
    let question = async {
        while !asked.ends_with(b"[y/N] ") {
            asked.push(error.read_u8().await.unwrap());
        }
    };
    wait_until(BOUND, "the question", question).await;
    for (old, new) in [("laptop", "phone"), ("tablet", "laptop")] {
        support::succeeded(&on(&server, &["device", "rename", old, new]).await);
    }
    let mut answer = verb.stdin.take().unwrap();
    answer.write_all(b"y\n").await.unwrap();
    let status = wait_until(BOUND, "the end of the revoke", verb.wait()).await;
    assert_eq!(status.unwrap().code(), Some(0));
    assert_eq!(shown_id(&server, "phone").await, None);
    assert_eq!(shown_id(&server, "laptop").await, tablet);
}

#[tokio::test]
async fn a_rename_during_an_edit() {
    let (server, _laptop) = joined_host(&[]).await;
    let url = server_url(server.socket());
    let editor = format!(
        r#"sh -c '"{}" device rename laptop phone --server "{url}" && echo "echo = \"hide\"" > "$1"' editor"#,
        env!("CARGO_BIN_EXE_mu")
    );
    let args = ["device", "edit", "laptop", "--server", &url];
    let command = support::mu_command(&args, &[("VISUAL", None), ("EDITOR", Some(&editor))]);
    support::succeeded(&support::output_with_stdin(command, b"").await);
    let shown = on(&server, &["device", "show", "phone"]).await;
    support::succeeded(&shown);
    assert!(
        stdout(&shown).ends_with("echo = \"hide\"\n"),
        "{}",
        stdout(&shown)
    );
}

#[tokio::test]
async fn device_revoke_with_a_no() {
    let (server, _device) = joined_host(&[]).await;
    let file = give_settings(&server, "laptop", "echo = \"hide\"\n").await;
    let text = revoke_with(&server, "n").await.fails().await;
    assert!(text.contains(QUESTION), "{text}");
    row(&server, "laptop").await;
    assert!(file.exists());
}

#[tokio::test]
async fn the_end_of_stdin_revokes_nothing() {
    let (server, _device) = joined_host(&[]).await;
    let url = server_url(server.socket());
    let mut verb = Verb::start(&["device", "revoke", "laptop", "--server", &url], &[]);
    verb.end_stdin();
    let text = verb.fails().await;
    assert!(text.contains("Revoke laptop? [y/N]"), "{text}");
    row(&server, "laptop").await;
}

/// Revokes `laptop` while the directory of its settings has the mode `mode`, so that the server
/// cannot delete them. The error names the file, and the device is gone.
async fn revokes_with_settings_that_stay(mode: u32) {
    let (server, _device) = joined_host(&[]).await;
    let file = give_settings(&server, "laptop", "echo = \"hide\"\n").await;
    let dir = file.parent().unwrap();
    fs::set_permissions(dir, fs::Permissions::from_mode(mode)).unwrap();
    let text = revoke_with(&server, "y").await.fails().await;
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
    let name = file.file_name().unwrap().to_str().unwrap();
    assert!(text.contains(&format!("clients/devices/{name}")), "{text}");
    assert!(file.exists());
    assert_eq!(devices(&server).await, NO_DEVICES);
}

#[tokio::test]
async fn device_revoke_with_settings_that_stay() {
    revokes_with_settings_that_stay(0o500).await;
}

#[tokio::test]
async fn device_revoke_with_settings_that_the_server_cannot_look_for() {
    revokes_with_settings_that_stay(0o000).await;
}

#[tokio::test]
async fn device_revoke_refuses_the_host() {
    let server = desk().start().await;
    let output = on(&server, &["device", "revoke", "desk", "--yes"]).await;
    fails_naming(&output, &["desk", "host"]);
    row(&server, "desk").await;
}

#[tokio::test]
async fn device_revoke_refuses_the_device_itself() {
    let (server, laptop) = joined_host(&["--scope", "owner"]).await;
    let output = laptop.mu(&["device", "revoke", "laptop", "--yes"]).await;
    fails_naming(&output, &["mu leave"]);
    row(&server, "laptop").await;
}

#[tokio::test]
async fn a_revoked_device_cannot_connect() {
    let (server, device) = joined_host(&[]).await;
    // A second device keeps iroh running, so the server itself refuses the first one.
    paired_with(&server, &Device::new(), "tablet", &[]).await;
    shows(&device, &[]).await;
    let output = on(&server, &["device", "revoke", "laptop", "--yes"]).await;
    support::succeeded(&output);
    assert_eq!(stdout(&output), "laptop: revoked\n");
    let show = ["config", "show"];
    fails_naming(&device.mu(&show).await, &["mu pair", "mu join"]);
    restart(server.socket()).await;
    fails_naming(&device.mu(&show).await, &["mu pair", "mu join"]);
}

#[tokio::test]
async fn a_revoke_of_an_unknown_device() {
    let (server, _device) = joined_host(&[]).await;
    let output = on(&server, &["device", "revoke", "tablet", "--yes"]).await;
    fails_naming(&output, &["tablet"]);
    row(&server, "laptop").await;
}

/// The path of the file `name` beside the device file of `server`.
fn beside_devices(server: &ServerProcess, name: &str) -> PathBuf {
    let file = device_file(server);
    let own = file.file_name().unwrap().to_str().unwrap();
    file.with_file_name(format!("{own}.{name}"))
}

#[tokio::test]
async fn a_revoke_deletes_two_copies() {
    let (server, _device) = joined_host(&[]).await;
    let copies = ["format-1", "format-1.2"].map(|name| beside_devices(&server, name));
    for copy in &copies {
        drop(DeviceFile::open_or_create(copy).unwrap());
    }
    let output = on(&server, &["device", "revoke", "laptop", "--yes"]).await;
    support::succeeded(&output);
    assert_eq!(stdout(&output), "laptop: revoked\n");
    assert_eq!(copies.map(|copy| copy.exists()), [false, false]);
}

#[tokio::test]
async fn a_revoke_keeps_other_files() {
    let (server, _device) = joined_host(&[]).await;
    let text = beside_devices(&server, "format-1");
    fs::write(&text, "a text").unwrap();
    let old = beside_devices(&server, "old");
    drop(DeviceFile::open_or_create(&old).unwrap());
    let output = on(&server, &["device", "revoke", "laptop", "--yes"]).await;
    support::succeeded(&output);
    assert_eq!([text, old].map(|file| file.exists()), [true, true]);
}

/// Puts a copy of the device file of `server` that the server cannot read, and gives its path.
fn unreadable_copy(server: &ServerProcess) -> PathBuf {
    let copy = beside_devices(server, "format-1");
    drop(DeviceFile::open_or_create(&copy).unwrap());
    fs::set_permissions(&copy, fs::Permissions::from_mode(0o000)).unwrap();
    copy
}

#[tokio::test]
async fn a_revoke_with_a_copy_that_stays() {
    let (server, device) = joined_host(&[]).await;
    // A second device keeps iroh running, so the server itself refuses the first one.
    paired_with(&server, &Device::new(), "tablet", &[]).await;
    let copy = unreadable_copy(&server);
    let output = on(&server, &["device", "revoke", "laptop", "--yes"]).await;
    let copy = copy.to_str().unwrap();
    fails_naming(&output, &["laptop", "is revoked", copy]);
    let list = devices(&server).await;
    assert!(!list.contains("laptop"), "{list}");
    let show = ["config", "show"];
    fails_naming(&device.mu(&show).await, &["mu pair", "mu join"]);
}

#[tokio::test]
async fn a_failed_revoke_does_not_say_revoked() {
    let (server, device) = joined_host(&[]).await;
    unreadable_copy(&server);
    let conn = rusqlite::Connection::open(device_file(&server)).unwrap();
    conn.execute_batch(
        "CREATE TRIGGER no_removal BEFORE DELETE ON devices
         BEGIN SELECT RAISE(ABORT, 'no removal'); END",
    )
    .unwrap();
    let output = on(&server, &["device", "revoke", "laptop", "--yes"]).await;
    // With the colon, the name is not the start of the name of the copy.
    fails_naming(&output, &["j.db.devices: ", "no removal"]);
    assert!(!stderr(&output).contains("revoked"), "{}", stderr(&output));
    shows(&device, &[]).await;
}

#[tokio::test]
async fn the_status_from_the_pairing_to_the_revoke() {
    let server = host().start().await;
    assert_eq!(iroh_of(&server).await, "idle");
    paired_with(&server, &Device::new(), "laptop", &[]).await;
    assert_eq!(iroh_of(&server).await, "on, 1 paired device, 0 connected");
    on(&server, &["device", "revoke", "laptop", "--yes"]).await;
    iroh_becomes(&server, "idle").await;
}

#[tokio::test]
async fn the_status_after_a_pairing_with_no_device() {
    let server = host().start().await;
    let (mut pair, _link) = open_pairing(&server, &[]).await;
    assert_eq!(iroh_of(&server).await, "on, 0 paired devices, 0 connected");
    pair.signal(Signal::INT);
    pair.exit().await;
    iroh_becomes(&server, "idle").await;
}

#[tokio::test]
async fn the_status_with_a_memory_journal() {
    let server = ServerBuilder::new().start().await;
    assert_eq!(iroh_of(&server).await, "off");
}

/// A server whose device file is the one that `write` makes at the path that it gets.
async fn over_file(write: impl FnOnce(&Path)) -> (ServerProcess, PathBuf, Vec<u8>) {
    over_file_with(NO_RELAYS, write).await
}

/// A server of [`over_file`] with the `server.toml` text `table`.
async fn over_file_with(
    table: &str,
    write: impl FnOnce(&Path),
) -> (ServerProcess, PathBuf, Vec<u8>) {
    let builder = host_with(table).fake_worlds(&["alpha/aria"]);
    let path = builder.dir().join("j.db.devices");
    write(&path);
    let bytes = fs::read(&path).unwrap();
    (builder.start().await, path, bytes)
}

/// Waits for the warning that names the device file, and asserts that there is one.
async fn warns_once(server: &ServerProcess) {
    let names_file = |line: &str| line.contains("j.db.devices");
    let warning = server.wait_stderr(names_file);
    let warning = wait_until(BOUND, "the warning of the device file", warning).await;
    assert!(warning.unwrap().contains("WARN"));
    let lines = server.stderr();
    let count = lines.iter().filter(|line| names_file(line)).count();
    assert_eq!(count, 1, "{lines:?}");
}

/// Writes a device file with the mode 0644 at `path`.
fn open_to_others(path: &Path) {
    drop(DeviceFile::open_or_create(path).unwrap());
    fs::set_permissions(path, fs::Permissions::from_mode(0o644)).unwrap();
}

#[tokio::test]
async fn the_status_with_an_unusable_file() {
    let (server, ..) = over_file(open_to_others).await;
    assert_eq!(iroh_of(&server).await, "failed");
}

#[tokio::test]
async fn iroh_off_keeps_the_devices() {
    let (mut server, _device) = joined_host(&[]).await;
    server.signal(Signal::TERM);
    server.wait_exit().await;
    let off = format!("{NO_RELAYS}enabled = false\n");
    let builder = ServerBuilder::new().in_dir(server.dir());
    let server = on_host_dir(builder, &off).start().await;
    assert_eq!(iroh_of(&server).await, "off");
    row(&server, "laptop").await;
}

#[tokio::test]
async fn the_devices_after_a_restart() {
    let (server, device) = joined_host(&[]).await;
    restart(server.socket()).await;
    shows(&device, &[]).await;
}

#[tokio::test]
async fn a_device_file_of_a_later_format() {
    let (server, path, bytes) = over_file(|path| {
        drop(DeviceFile::open_or_create(path).unwrap());
        let conn = rusqlite::Connection::open(path).unwrap();
        conn.pragma_update(None, "user_version", 99).unwrap();
    })
    .await;
    server.up("alpha/aria").await;
    fails_naming(&on(&server, &["device", "list"]).await, &["j.db.devices"]);
    warns_once(&server).await;
    assert_eq!(fs::read(path).unwrap(), bytes);
}

#[tokio::test]
async fn an_unusable_device_file_with_iroh_off() {
    let off = format!("{NO_RELAYS}enabled = false\n");
    let (server, path, bytes) = over_file_with(&off, open_to_others).await;
    warns_once(&server).await;
    for verb in [
        "pair",
        "device list",
        "device show laptop",
        "device rename laptop attic",
        "device edit laptop",
        "device revoke laptop --yes",
    ] {
        let words: Vec<&str> = verb.split(' ').collect();
        fails_naming(&on(&server, &words).await, &["j.db.devices", "0644"]);
    }
    assert_eq!(fs::read(path).unwrap(), bytes);
}

#[tokio::test]
async fn a_device_file_that_others_can_read() {
    let (server, path, bytes) = over_file(open_to_others).await;
    let output = on(&server, &["device", "list"]).await;
    fails_naming(&output, &["j.db.devices", "0644"]);
    let output = on(&server, &["device", "revoke", "laptop", "--yes"]).await;
    fails_naming(&output, &["j.db.devices", "0644"]);
    assert_eq!(fs::read(path).unwrap(), bytes);
}

#[tokio::test]
async fn a_damaged_device_file() {
    let (server, path, bytes) = over_file(|path| {
        let noise: Vec<u8> = (0..4096_u32)
            .map(|at| at.wrapping_mul(2_654_435_761).to_be_bytes()[0])
            .collect();
        fs::write(path, noise).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
    })
    .await;
    fails_naming(&on(&server, &["pair"]).await, &["j.db.devices"]);
    assert_eq!(fs::read(path).unwrap(), bytes);
}

#[tokio::test]
async fn the_host_works_with_a_damaged_device_file() {
    let builder = host();
    config_in(builder.dir()).file("clients/global.toml", "echo = \"show\"\n");
    fs::write(builder.dir().join("j.db.devices"), "not a database").unwrap();
    let server = builder.start().await;
    let output = on(&server, &["config", "show"]).await;
    support::succeeded(&output);
    assert!(stdout(&output).contains("echo = \"show\""));
    fails_naming(&on(&server, &["device", "list"]).await, &["j.db.devices"]);
}

#[tokio::test]
async fn one_key_for_two_servers() {
    let (desk, device) = joined_host(&[]).await;
    let attic = host().start().await;
    let (mut pair, link) = open_pairing(&attic, &["--device", "attic"]).await;
    let mut join = join(&device, &link, &["--device", "laptop"]).await;
    agree(&mut pair, &mut join).await;
    let hash = row(&desk, "laptop").await.hash;
    assert_eq!(hash.len(), 16, "{hash}");
    assert_eq!(row(&attic, "laptop").await.hash, hash);
}

#[tokio::test]
async fn a_relay_that_is_no_https_url_stops_the_start() {
    let table = "[iroh]\nrelays = [\"http://relay.example.org\"]\n";
    let output = host_with(table).output().await;
    fails_naming(&output, &["iroh.relays"]);
}

#[tokio::test]
async fn a_link_of_a_server_on_the_loopback_address() {
    let server = host()
        .env("MU_IROH_SOCKETS", Some("loopback"))
        .start()
        .await;
    let (_pair, link) = open_pairing(&server, &[]).await;
    let link = Link::parse(&link.into()).unwrap();
    let addresses = link.reach.addresses;
    assert_ne!(addresses, []);
    assert!(
        addresses.iter().all(|address| address.ip().is_loopback()),
        "{addresses:?}"
    );
}

#[tokio::test]
async fn a_link_of_a_server_that_the_network_reaches() {
    let server = host().env("MU_IROH_SOCKETS", None::<&str>).start().await;
    let (_pair, link) = open_pairing(&server, &[]).await;
    let addresses = Link::parse(&link.into()).unwrap().reach.addresses;
    assert!(
        addresses.iter().any(|address| !address.ip().is_loopback()),
        "{addresses:?}"
    );
}

#[tokio::test]
async fn other_sockets_stop_the_start() {
    let output = host().env("MU_IROH_SOCKETS", Some("every")).output().await;
    fails_naming(&output, &["MU_IROH_SOCKETS"]);
}

#[test]
fn the_help_of_the_server_hides_the_sockets() {
    let help = stdout(&mu(&["server", "--help"]));
    assert!(help.contains("Usage"), "{help}");
    assert!(!help.contains("MU_IROH_SOCKETS"), "{help}");
}

/// `bytes` raw and as text: hex, base32 and base64, and the form of `Debug`.
fn forms(bytes: &[u8]) -> Vec<Vec<u8>> {
    let base32 = BASE32_NOPAD.encode(bytes);
    let texts = [
        HEXLOWER.encode(bytes),
        HEXUPPER.encode(bytes),
        base32.to_ascii_lowercase(),
        base32,
        BASE64_NOPAD.encode(bytes),
        BASE64URL_NOPAD.encode(bytes),
        format!("{bytes:?}"),
    ];
    let texts = texts.into_iter().map(String::into_bytes);
    [bytes.to_vec()].into_iter().chain(texts).collect()
}

/// The device `laptop` of a test. Its connection for the pairing runs in the test, so the test
/// knows its iroh key and its port.
struct Laptop {
    device: Device,
    file: PairingFile,
    endpoint: Endpoint,
    link: Link,
}

impl Laptop {
    async fn new(link: Link) -> Self {
        let device = Device::new();
        Self {
            file: PairingFile::open_or_create(&device.file()).unwrap(),
            endpoint: endpoint::dial(&link.reach).await.unwrap(),
            device,
            link,
        }
    }

    /// Connects for `protocol`. The connection ends with a drop of the first part.
    async fn connect(
        &self,
        protocol: Protocol,
    ) -> (Connection, tls::DeviceStream<Join<RecvStream, SendStream>>) {
        let config = client_config(self.file.key(), protocol, self.link.server).unwrap();
        let connecting = self.endpoint.connect(self.link.reach.address(), ALPN);
        let connection = wait_until(BOUND, "connection", connecting).await.unwrap();
        let (send, receive) = connection.open_bi().await.unwrap();
        let stream = tokio::io::join(receive, send);
        let stream = tls::connect(stream, Arc::new(config)).await.unwrap();
        (connection, stream)
    }

    /// Runs the pairing that `pair` opened, and stores the server. Gives the code.
    async fn pair(&self, pair: &mut Verb) -> String {
        let (_connection, mut stream) = self.connect(Protocol::Pairing).await;
        let first = FromDevice::Join {
            token: self.link.token.clone(),
            name: "laptop".to_owned(),
        };
        message::write(&mut stream, &first).await.unwrap();
        let FromServer::Commit { hash } = message::read(&mut stream).await.unwrap() else {
            panic!("the server did not take the name");
        };
        let code = agree_as_device(&mut stream, hash).await.unwrap();
        pair.err("its code must be").await;
        pair.answer("y").await;
        pair.succeeds().await;
        let server = JoinedServer {
            name: self.link.name.clone(),
            key: self.link.server,
            reach: self.link.reach.clone(),
        };
        self.file.put(&server).unwrap();
        code.to_string()
    }
}

#[tokio::test]
async fn a_pairing_leaves_no_secret_in_the_export() {
    let collector = Collector::start(Mode::Http).await;
    let table = format!(
        "{NO_RELAYS}[telemetry]\nendpoint = \"{}\"\n",
        collector.url()
    );
    let mut server = host_with(&table).start().await;

    let (mut pair, laptop_link) = open_pairing(&server, &["--device", "desk"]).await;
    let laptop = Laptop::new(Link::parse(&laptop_link.clone().into()).unwrap()).await;
    let laptop_code = laptop.pair(&mut pair).await;

    let tablet = Device::new();
    let (mut pair, tablet_link) = open_pairing(&server, &["--device", "desk"]).await;
    let mut joining = join(&tablet, &tablet_link, &["--device", "tablet"]).await;
    let tablet_code = digits(&joining.err("the code is").await);
    agree(&mut pair, &mut joining).await;

    shows(&laptop.device, &[]).await;
    let revoked = on(&server, &["device", "revoke", "laptop", "--yes"]).await;
    support::succeeded(&revoked);
    let refused = laptop.device.mu(&["config", "show"]).await;
    assert_eq!(
        refused.status.code(),
        Some(1),
        "{}",
        support::ended(&refused)
    );
    let (_connection, mut stream) = laptop.connect(Protocol::Api).await;
    let refused = wait_until(BOUND, "refusal", message::read::<Hello, _>(&mut stream)).await;
    refused.unwrap_err();

    let host = DeviceFile::open(&device_file(&server)).unwrap().unwrap();
    let keys = host.keys();
    let tablet_file = PairingFile::open(&tablet.file()).unwrap().unwrap();
    let port = endpoint::port(&laptop.endpoint).unwrap();
    let mut secrets = vec![
        ("port of the device", vec![format!(":{port}").into_bytes()]),
        ("code", vec![laptop_code.into_bytes()]),
        ("code", vec![tablet_code.into_bytes()]),
    ];
    for link in [laptop_link, tablet_link] {
        let token = Link::parse(&link.clone().into()).unwrap().token;
        let token = serde_json::to_value(&token).unwrap();
        let token: [u8; 16] = serde_json::from_value(token).unwrap();
        secrets.extend([("link", vec![link.into_bytes()]), ("token", forms(&token))]);
    }
    for (name, bytes) in [
        ("key of the server", keys.key.pkcs8()),
        ("key of laptop", laptop.file.key().pkcs8()),
        ("key of tablet", tablet_file.key().pkcs8()),
        ("private iroh key of the server", &keys.iroh.to_bytes()),
        (
            "private iroh key of laptop",
            &laptop.endpoint.secret_key().to_bytes(),
        ),
        ("iroh key of the server", keys.iroh.public().as_bytes()),
        ("iroh key of laptop", laptop.endpoint.id().as_bytes()),
    ] {
        secrets.push((name, forms(bytes)));
    }

    server.signal(Signal::TERM);
    server.wait_exit().await;
    server.wait_stderr(|_| false).await;
    let stderr = server.stderr().join("\n");
    assert!(stderr.contains("it is not paired"), "{stderr}");
    let requests = collector.requests();
    let holds = |text: &[u8], part: &[u8]| text.windows(part.len()).any(|each| each == part);
    for part in ["mu.pairing.outcome", "mu.handshake.outcome", "laptop"] {
        let mut bodies = requests.iter().map(|request| &request.body);
        assert!(bodies.any(|body| holds(body, part.as_bytes())), "no {part}");
    }
    for (name, forms) in secrets {
        for form in forms {
            assert!(!holds(stderr.as_bytes(), &form), "the {name}: {stderr}");
            for request in &requests {
                assert!(!holds(&request.body, &form), "the {name}: {}", request.path);
            }
        }
    }
    laptop.endpoint.close().await;
}
