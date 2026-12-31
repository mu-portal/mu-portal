//! The scenarios of the client-bootstrap capability that `mu config show` runs, on the built
//! binary.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::Output;

use support::pairing::{
    Device, NO_RELAYS, config_in, devices, give_settings, joined_host, on, on_host_dir, settings_of,
};
use support::process::{
    Answers, BOUND, PtyClient, PtyVerb, ServerBuilder, ServerProcess, private_tempdir, server_url,
    wait_until,
};
use support::{ConfigDir, HOST_FILE, fails_naming, mu_async, stderr, stdout};
use tokio::net::UnixListener;

mod support;

/// Runs `mu config show` with `args` after `show`, and `env`.
async fn show(args: &[&str], env: &[(&str, Option<&str>)]) -> Output {
    let mut all = vec!["config", "show"];
    all.extend_from_slice(args);
    mu_async(&all, env).await
}

/// Asserts that `mu config show --server <url>` is refused with the text that
/// names `url` and `reason`.
async fn refused_url(url: &str, reason: &str) {
    fails_naming(
        &show(&["--server", url], &[]).await,
        &[&format!("{url}: {reason}")],
    );
}

/// Asserts the exit status 0.
fn succeeds(output: &Output) {
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}\n{}",
        stderr(output),
        support::ended(output)
    );
}

/// Asserts that stdout holds the echo `hide` of the settings `file`.
fn hides_by(output: &Output, file: &str) {
    let line = format!("echo = \"hide\" # {file}");
    assert!(
        stdout(output).lines().any(|each| each == line),
        "{}{}",
        stdout(output),
        stderr(output)
    );
}

#[tokio::test]
async fn the_server_flag_wins() {
    let server = ServerBuilder::new().start().await;
    let other = server.dir().path().join("env.sock");
    let output = show(
        &["--server", &server_url(server.socket())],
        &[("MU_SERVER", Some(&server_url(&other)))],
    )
    .await;
    succeeds(&output);
}

#[tokio::test]
async fn the_server_variable() {
    let server = ServerBuilder::new().start().await;
    let output = show(&[], &[("MU_SERVER", Some(&server_url(server.socket())))]).await;
    succeeds(&output);
}

/// A server on the default socket of the runtime directory `run`.
async fn default_server(run: &Path) -> ServerProcess {
    ServerBuilder::new()
        .socket_flag(None)
        .env("XDG_RUNTIME_DIR", Some(run))
        .start()
        .await
}

#[tokio::test]
async fn an_empty_server_variable() {
    let run = private_tempdir();
    let _server = default_server(run.path()).await;
    let run = run.path().to_str().unwrap();
    let output = show(
        &[],
        &[("XDG_RUNTIME_DIR", Some(run)), ("MU_SERVER", Some(""))],
    )
    .await;
    succeeds(&output);
}

#[tokio::test]
async fn the_default() {
    let run = private_tempdir();
    let _server = default_server(run.path()).await;
    let run = run.path().to_str().unwrap();
    let output = show(&[], &[("XDG_RUNTIME_DIR", Some(run))]).await;
    succeeds(&output);
}

#[tokio::test]
async fn mu_socket_does_not_count() {
    let server = ServerBuilder::new().start().await;
    let run = server.dir().path().join("run");
    let output = show(
        &[],
        &[
            ("XDG_RUNTIME_DIR", Some(run.to_str().unwrap())),
            ("MU_SOCKET", Some(server.socket().to_str().unwrap())),
        ],
    )
    .await;
    let default = run.join("mu/server.sock");
    fails_naming(&output, &[default.to_str().unwrap()]);
}

#[tokio::test]
async fn a_path_with_a_space() {
    let dir = private_tempdir();
    let socket = dir.path().join("a b/s.sock");
    let server = ServerBuilder::new()
        .socket_flag(Some(socket.clone()))
        .start()
        .await;
    succeeds(&show(&["--server", &server_url(server.socket())], &[]).await);
}

#[tokio::test]
async fn another_scheme() {
    refused_url(
        "https://example.com",
        "the scheme is https: a server URL is unix:// and the path of a socket",
    )
    .await;
}

#[tokio::test]
async fn a_host() {
    refused_url("unix://host/tmp/s.sock", "a server URL has no host").await;
}

#[tokio::test]
async fn a_user() {
    refused_url("unix://me@/tmp/s.sock", "empty host").await;
}

#[tokio::test]
async fn a_password() {
    refused_url("unix://me:pw@/tmp/s.sock", "empty host").await;
}

#[tokio::test]
async fn a_fragment() {
    let server = ServerBuilder::new().start().await;
    refused_url(
        &format!("{}#x", server_url(server.socket())),
        "a server URL has no fragment",
    )
    .await;
}

#[tokio::test]
async fn no_double_slash() {
    refused_url("unix:/tmp/s.sock", "write unix:// and an absolute path").await;
}

#[tokio::test]
async fn a_relative_path() {
    refused_url("unix:s.sock", "write unix:// and an absolute path").await;
}

/// Asserts that the URL of a socket in a new directory with `query` is refused with `reason`.
async fn refused_query(query: &str, reason: &str) {
    let dir = private_tempdir();
    refused_url(
        &format!("{}?{query}", server_url(&dir.path().join("s.sock"))),
        reason,
    )
    .await;
}

/// The reason that refuses the wait `shown`.
fn bad_wait(shown: &str) -> String {
    format!("connect_wait: {shown} is not a finite number of seconds of 1 ns or more")
}

#[tokio::test]
async fn a_wait_of_zero() {
    refused_query("connect_wait=0", &bad_wait("0")).await;
}

#[tokio::test]
async fn a_negative_wait() {
    refused_query("connect_wait=-1", &bad_wait("-1")).await;
}

#[tokio::test]
async fn a_wait_that_is_not_a_number() {
    refused_query("connect_wait=nan", &bad_wait("NaN")).await;
}

#[tokio::test]
async fn an_infinite_wait() {
    refused_query("connect_wait=inf", &bad_wait("inf")).await;
}

#[tokio::test]
async fn a_wait_under_one_nanosecond() {
    refused_query("connect_wait=1e-10", &bad_wait("0.0000000001")).await;
}

#[tokio::test]
async fn an_unknown_option() {
    refused_query(
        "colour=red",
        "colour is no option: the only option is connect_wait",
    )
    .await;
}

#[tokio::test]
async fn an_option_twice() {
    refused_query(
        "connect_wait=1&connect_wait=2",
        "connect_wait is there twice",
    )
    .await;
}

#[tokio::test]
async fn a_short_wait() {
    let dir = private_tempdir();
    let socket = dir.path().join("s.sock");
    let listener = UnixListener::bind(&socket).unwrap();
    let held = tokio::spawn(async move {
        let mut open = Vec::new();
        while let Ok((stream, _)) = listener.accept().await {
            open.push(stream);
        }
    });
    let output = show(
        &[
            "--server",
            &format!("{}?connect_wait=0.2", server_url(&socket)),
        ],
        &[],
    )
    .await;
    held.abort();
    fails_naming(&output, &[socket.to_str().unwrap(), "0.2"]);
}

/// A server over `config` whose host is `desk`.
async fn serve_desk(config: &ConfigDir) -> ServerProcess {
    let builder = ServerBuilder::new().host_device("desk");
    builder.arg("--config").arg(config.path()).start().await
}

/// `mu config show` with `args` on `server`.
async fn show_of(server: &ServerProcess, args: &[&str]) -> Output {
    let url = server_url(server.socket());
    show(&[args, &["--server", &url]].concat(), &[]).await
}

/// Asserts that stdout of `output` holds the echo `value` from `source`.
fn has_echo(output: &Output, value: &str, source: &str) {
    let line = format!("echo = \"{value}\" # {source}");
    let text = stdout(output);
    assert!(text.lines().any(|each| each == line), "{text}");
}

/// The lines of the stderr of `server` that hold `text`.
fn lines_with(server: &ServerProcess, text: &str) -> Vec<String> {
    let lines = server.stderr().into_iter();
    lines.filter(|line| line.contains(text)).collect()
}

#[tokio::test]
async fn the_settings_of_the_host() {
    let config = ConfigDir::empty()
        .file("clients/global.toml", "echo = \"show\"\n")
        .file(HOST_FILE, "echo = \"hide\"\n");
    let server = serve_desk(&config).await;
    hides_by(&show_of(&server, &[]).await, HOST_FILE);
}

#[tokio::test]
async fn the_settings_of_a_paired_device() {
    let (server, device) = joined_host(&[]).await;
    give_settings(&server, "laptop", "echo = \"hide\"\n").await;
    let file = settings_of(&server, "laptop").await;
    hides_by(&show_on(&device, &[]).await, &file);
}

/// Asserts that `mu config show --device <name>` on `server` gives one notice about `file`, which
/// holds `name` and `cause`.
async fn notice_names(server: &ServerProcess, name: &str, file: &str, cause: &str) {
    let output = on(server, &["config", "show", "--device", name]).await;
    let text = stderr(&output);
    let lines: Vec<&str> = text.lines().filter(|line| line.contains(file)).collect();
    assert!(
        lines.len() == 1 && lines[0].contains(name) && lines[0].contains(cause),
        "{text}"
    );
}

#[tokio::test]
async fn a_missing_layout_in_the_settings_names_the_device() {
    let (server, _device) = joined_host(&[]).await;
    let file = settings_of(&server, "laptop").await;
    give_settings(&server, "laptop", "layout = \"gone\"\n").await;
    notice_names(&server, "laptop", &file, "gone").await;
}

#[tokio::test]
async fn bad_settings_name_the_device_after_a_rename() {
    let (server, _device) = joined_host(&[]).await;
    let file = settings_of(&server, "laptop").await;
    config_in(server.dir().path()).file(&file, "echo = \"loud\"\n");
    let reloaded = stderr(&support::reload(server.socket()).await);
    assert!(
        reloaded.contains(&file) && reloaded.contains("laptop"),
        "{reloaded}"
    );
    support::succeeded(&on(&server, &["device", "rename", "laptop", "tablet"]).await);
    notice_names(&server, "tablet", &file, "echo").await;
}

#[tokio::test]
async fn bad_settings_name_the_device() {
    let (mut server, _device) = joined_host(&[]).await;
    let file = settings_of(&server, "laptop").await;
    config_in(server.dir().path()).file(&file, "echo = \"loud\"\n");
    server.signal(rustix::process::Signal::TERM);
    server.wait_exit().await;
    let next = ServerBuilder::new().in_dir(server.dir());
    let next = on_host_dir(next, NO_RELAYS).start().await;
    let lines = lines_with(&next, &file);
    assert!(
        lines.len() == 1 && lines[0].contains("laptop") && lines[0].contains("echo"),
        "{lines:?}"
    );
}

/// The settings file of the device `desk` from an older build.
const OLD_FILE: &str = "clients/devices/desk.toml";

#[tokio::test]
async fn a_settings_file_with_a_name() {
    let config = ConfigDir::empty().file(OLD_FILE, "echo = \"hide\"\n");
    let server = serve_desk(&config).await;
    let lines = lines_with(&server, OLD_FILE);
    assert!(
        lines.len() == 1 && lines[0].contains(HOST_FILE),
        "{lines:?}"
    );
    has_echo(&show_of(&server, &[]).await, "dim", "default");
}

#[tokio::test]
async fn a_reload_names_the_devices_that_the_server_has_then() {
    let unknown = "clients/devices/01JG3ZK0A1B2C3D4E5F6G7H8JZ.toml";
    let (server, _device) = joined_host(&[]).await;
    let new = settings_of(&server, "laptop").await;
    config_in(server.dir().path())
        .file("clients/devices/laptop.toml", "echo = \"hide\"\n")
        .file(unknown, "echo = \"hide\"\n");
    let text = stderr(&support::reload(server.socket()).await);
    let has = |file: &str, part: &str| {
        let mut lines = text.lines();
        lines.any(|line| line.contains(file) && line.contains(part))
    };
    assert!(has("clients/devices/laptop.toml", &new), "{text}");
    assert!(has(unknown, "no device has this id"), "{text}");
}

#[tokio::test]
async fn a_moved_settings_file_applies() {
    let config = ConfigDir::empty().file(OLD_FILE, "echo = \"hide\"\n");
    let server = serve_desk(&config).await;
    fs::rename(config.path().join(OLD_FILE), config.path().join(HOST_FILE)).unwrap();
    let reloaded = support::reload(server.socket()).await;
    succeeds(&reloaded);
    assert_eq!(stderr(&reloaded), "");
    hides_by(&show_of(&server, &[]).await, HOST_FILE);
}

#[tokio::test]
async fn a_settings_file_with_an_unknown_id() {
    let file = "clients/devices/01ARZ3NDEKTSV4RRFFQ69G5FAV.toml";
    let config = ConfigDir::empty().file(file, "echo = \"hide\"\n");
    let server = serve_desk(&config).await;
    assert_eq!(lines_with(&server, file).len(), 1, "{:?}", server.stderr());
    has_echo(&show_of(&server, &[]).await, "dim", "default");
}

#[tokio::test]
async fn config_show_of_another_device() {
    let (server, _device) = joined_host(&[]).await;
    give_settings(&server, "laptop", "echo = \"hide\"\n").await;
    let file = settings_of(&server, "laptop").await;
    hides_by(&show_of(&server, &["--device", "laptop"]).await, &file);
}

#[tokio::test]
async fn config_show_of_an_unknown_name() {
    let config = ConfigDir::empty().file("clients/global.toml", "echo = \"show\"\n");
    let server = serve_desk(&config).await;
    let output = show_of(&server, &["--device", "attic"]).await;
    succeeds(&output);
    has_echo(&output, "show", "clients/global.toml");
    let error = stderr(&output);
    assert!(
        error.lines().count() == 1 && error.contains("attic"),
        "{error}"
    );
}

#[test]
fn client_has_no_device_flag() {
    let output = support::mu(&["client", "--device", "side"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("--device"), "{}", stderr(&output));
}

#[tokio::test]
async fn the_old_device_variable_does_nothing() {
    let builder = ServerBuilder::new().host_device("desk");
    let server = builder.fake_worlds(&["alpha/aria"]).start().await;
    let client = PtyClient::start_args(
        server.socket(),
        server.dir().path(),
        Answers::Default,
        &[],
        &[("MU_DEVICE", Some("side".as_ref()))],
    );
    client.wait_greeting().await;
    let list = async {
        loop {
            let text = devices(&server).await;
            if text.contains("attached") && !text.contains("not attached") {
                return text;
            }
        }
    };
    let text = wait_until(BOUND, "the client in the list", list).await;
    assert!(
        text.lines().count() == 1 && text.starts_with("desk "),
        "{text}"
    );
}

#[tokio::test]
async fn a_bad_name() {
    let dir = private_tempdir();
    let output = show(
        &[
            "--server",
            &server_url(&dir.path().join("s.sock")),
            "--device",
            "my laptop",
        ],
        &[],
    )
    .await;
    fails_naming(&output, &["my laptop"]);
}

#[tokio::test]
async fn a_name_of_65_characters() {
    let dir = private_tempdir();
    let name = "a".repeat(65);
    let output = show(
        &[
            "--server",
            &server_url(&dir.path().join("s.sock")),
            "--device",
            &name,
        ],
        &[],
    )
    .await;
    fails_naming(&output, &[&name]);
}

#[tokio::test]
async fn an_empty_device_flag() {
    let dir = private_tempdir();
    let output = show(
        &[
            "--server",
            &server_url(&dir.path().join("s.sock")),
            "--device",
            "",
        ],
        &[],
    )
    .await;
    fails_naming(&output, &["device"]);
}

/// Runs `mu config show` and `args` on `machine`.
async fn show_on(machine: &Device, args: &[&str]) -> Output {
    machine.mu(&[&["config", "show"], args].concat()).await
}

#[tokio::test]
async fn an_unknown_joined_server() {
    let device = Device::joined(&["desk"]);
    let output = show_on(&device, &["--server", "mu://attic"]).await;
    fails_naming(&output, &["mu://attic", "desk"]);
}

#[tokio::test]
async fn a_joined_url_with_a_port() {
    let device = Device::joined(&["desk"]);
    for (url, reason) in [
        ("mu://desk:6874", "no port"),
        ("mu://me@desk", "no user"),
        ("mu://me:pw@desk", "no password"),
        ("mu://desk/path", "no path"),
        ("mu://desk#x", "no fragment"),
    ] {
        let output = show_on(&device, &["--server", url]).await;
        fails_naming(&output, &[url, reason]);
    }
}

#[tokio::test]
async fn a_link_as_the_server() {
    let link = "mu://pair/1/hello-7d1c";
    let output = show_on(&Device::new(), &["--server", link]).await;
    fails_naming(&output, &["mu join"]);
    assert!(!stderr(&output).contains("7d1c"), "{}", stderr(&output));
}

#[tokio::test]
async fn one_joined_server_is_the_default() {
    let (server, device) = joined_host(&[]).await;
    let file = settings_of(&server, "laptop").await;
    config_in(server.dir().path()).file(&file, "echo = \"hide\"\n");
    succeeds(&support::reload(server.socket()).await);
    let _local = default_server(device.run.path()).await;
    hides_by(&show_on(&device, &[]).await, &file);
}

#[tokio::test]
async fn two_joined_servers_need_the_flag() {
    let device = Device::joined(&["desk", "attic"]);
    let mut client = PtyVerb::start_sized(&[], &device.env(), (24, 80));
    assert_eq!(client.exit_code().await, 1);
    let output = String::from_utf8(client.output()).unwrap();
    for part in ["desk", "attic", "--server"] {
        assert!(output.contains(part), "{output}");
    }
}

#[tokio::test]
async fn the_local_server_of_a_joined_device() {
    let device = Device::joined(&["desk"]);
    let config = ConfigDir::empty().file(HOST_FILE, "echo = \"hide\"\n");
    let server = ServerBuilder::new()
        .host_device("attic")
        .arg("--config")
        .arg(config.path())
        .start()
        .await;
    let url = server_url(server.socket());
    hides_by(&show_on(&device, &["--server", &url]).await, HOST_FILE);
}

#[tokio::test]
async fn the_wait_of_a_joined_server() {
    let device = Device::joined(&["desk"]);
    let short = show_on(&device, &["--server", "mu://desk?connect_wait=0.3"]);
    let default = show_on(&device, &["--server", "mu://desk"]);
    let (short, default) = tokio::join!(short, default);
    fails_naming(&short, &["mu://desk", "within 0.3 s"]);
    fails_naming(&default, &["mu://desk", "within 15 s"]);
}

#[tokio::test]
async fn a_pairing_file_that_others_can_read() {
    let device = Device::joined(&["desk"]);
    let _local = default_server(device.run.path()).await;
    fs::set_permissions(device.file(), fs::Permissions::from_mode(0o644)).unwrap();
    fails_naming(&show_on(&device, &[]).await, &["pairing.db", "0644"]);
}
