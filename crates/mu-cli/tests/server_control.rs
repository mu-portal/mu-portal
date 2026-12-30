//! The scenarios of the server verbs, run on the built binary.

use std::fs::{self, File};
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::os::unix::net::UnixListener as StdUnixListener;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};
use std::time::{Duration, UNIX_EPOCH};

use mu_client::PortalClient;
use mu_fake_server::RefusedPort;
use mu_proto::WorldState;
use rustix::fs::{Mode, OFlags};
use rustix::io::Errno;
use rustix::process::Signal;
use tokio::net::{TcpListener, UnixListener};
use tokio::sync::watch;

use support::pairing::{Device, host};
use support::process::{
    BOUND, Reaper, SERVING, ServerBuilder, ServerProcess, TWO_WORLDS, lists_no_world,
    private_tempdir, served, wait_until,
};
use support::{ConfigDir, STOP_WITH_PID, apply_test_env, mode, stderr, stdout};

mod support;

const MU: &str = env!("CARGO_BIN_EXE_mu");

/// The URL of `socket`, with a wait that a loaded machine can meet.
fn url(socket: &Path) -> String {
    format!("unix://{}?connect_wait=20", socket.display())
}

/// Runs the binary at `program` with `args` and `env` to its exit.
async fn run(program: &Path, args: &[&str], env: &[(&str, &Path)]) -> Output {
    let mut command = std::process::Command::new(program);
    command.args(args).stdin(Stdio::null());
    apply_test_env(&mut command);
    command.envs(env.iter().copied());
    let mut command = tokio::process::Command::from(command);
    command.kill_on_drop(true);
    wait_until(BOUND, format!("exit of mu {args:?}"), command.output())
        .await
        .unwrap()
}

/// Runs `mu server <verb> <flags> --server <socket>`.
async fn verb(socket: &Path, verb: &str, flags: &[&str]) -> Output {
    verb_of(Path::new(MU), socket, verb, flags).await
}

async fn verb_of(program: &Path, socket: &Path, verb: &str, flags: &[&str]) -> Output {
    let url = url(socket);
    let mut args = vec!["server", verb];
    args.extend_from_slice(flags);
    args.extend_from_slice(&["--server", &url]);
    run(program, &args, &[]).await
}

fn code(output: &Output) -> i32 {
    output.status.code().expect("an exit status")
}

/// The exit status is `expected`, with both streams in the message of a failure.
#[track_caller]
fn exits(output: &Output, expected: i32) {
    assert_eq!(
        code(output),
        expected,
        "stdout: {}\nstderr: {}",
        stdout(output),
        stderr(output)
    );
}

/// Waits until `done` is true. It asks again after each other task ran.
async fn eventually(what: &str, mut done: impl AsyncFnMut() -> bool) {
    wait_until(BOUND, what, async {
        while !done().await {
            tokio::task::yield_now().await;
        }
    })
    .await;
}

async fn state_of(socket: &Path, world: &str) -> Option<WorldState> {
    let worlds = PortalClient::unix(socket).list_worlds().await.ok()?;
    worlds
        .into_iter()
        .find(|entry| entry.name == world)
        .and_then(|entry| entry.state.as_known())
}

async fn reaches(socket: &Path, world: &str, state: WorldState) {
    eventually(&format!("{world} in {state:?}"), async || {
        state_of(socket, world).await == Some(state)
    })
    .await;
}

/// The instance id and the process id of the server on `socket`.
async fn instance(socket: &Path) -> (String, u32) {
    let status = wait_until(
        BOUND,
        "status of the server",
        PortalClient::unix(socket).server_status(),
    )
    .await
    .unwrap();
    (status.instance_id, status.process_id)
}

/// A game that accepts each connection and keeps it open.
struct Game {
    port: u16,
    accepted: watch::Receiver<usize>,
}

impl Game {
    async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let (count, accepted) = watch::channel(0);
        tokio::spawn(async move {
            let mut open = Vec::new();
            while let Ok((stream, _)) = listener.accept().await {
                open.push(stream);
                count.send_modify(|count| *count += 1);
            }
        });
        Self { port, accepted }
    }

    async fn accepts(&mut self, count: usize) {
        wait_until(
            BOUND,
            format!("{count} connections of the game"),
            self.accepted.wait_for(|accepted| *accepted >= count),
        )
        .await
        .unwrap();
    }
}

/// A server with the configuration `conf`.
async fn serve(conf: &ConfigDir) -> ServerProcess {
    ServerBuilder::new()
        .arg("--config")
        .arg(conf.path())
        .start()
        .await
}

/// A server with the connected fake world `alpha/aria`.
async fn serve_one_world() -> ServerProcess {
    let server = ServerBuilder::new()
        .fake_worlds(&["alpha/aria"])
        .start()
        .await;
    reaches(
        server.socket(),
        "alpha/aria",
        WorldState::WORLD_STATE_CONNECTED,
    )
    .await;
    server
}

/// A copy of `mu` at `<dir>/<name>`, last modified `hour` hours after the epoch.
fn copy_of_mu(dir: &Path, name: &str, hour: u64) -> PathBuf {
    let copy = dir.join(name);
    fs::copy(MU, &copy).unwrap();
    File::options()
        .write(true)
        .open(&copy)
        .unwrap()
        .set_modified(UNIX_EPOCH + Duration::from_secs(hour * 3600))
        .unwrap();
    copy
}

/// A shell script at `<dir>/<name>` with the body `body`.
fn script(dir: &Path, name: &str, body: &str) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
    path
}

/// Points the link at `link` to `target`.
fn point(link: &Path, target: &Path) {
    let _ = fs::remove_file(link);
    symlink(target, link).unwrap();
}

/// A server that runs from the link `<dir>/mu` to the built binary.
async fn serve_from_link() -> (ServerProcess, PathBuf) {
    let builder = ServerBuilder::new();
    let link = builder.dir().join("mu");
    point(&link, Path::new(MU));
    (builder.program(&link).start().await, link)
}

#[tokio::test]
async fn no_verb_serves_in_foreground() {
    let server = ServerBuilder::new().start().await;
    let output = verb(server.socket(), "status", &[]).await;
    exits(&output, 0);
}

#[tokio::test]
async fn server_flag_names_server() {
    let server = ServerBuilder::new().start().await;
    let output = verb(server.socket(), "status", &[]).await;
    exits(&output, 0);
    assert!(stdout(&output).contains(&server.socket().display().to_string()));
}

#[tokio::test]
async fn socket_variable_does_not_count() {
    let server = ServerBuilder::new().start().await;
    let runtime = private_tempdir();
    let output = run(
        Path::new(MU),
        &["server", "status"],
        &[
            ("XDG_RUNTIME_DIR", runtime.path()),
            ("MU_SOCKET", server.socket()),
        ],
    )
    .await;
    exits(&output, 3);
}

#[tokio::test]
async fn flag_before_verb() {
    let dir = private_tempdir();
    let socket = dir.path().join("s.sock");
    let socket_text = socket.display().to_string();
    let output = run(
        Path::new(MU),
        &["server", "--socket", &socket_text, "stop"],
        &[],
    )
    .await;
    exits(&output, 2);
    assert!(!socket.exists());
}

#[tokio::test]
async fn status_of_running_server() {
    let conf = ConfigDir::empty();
    let server = ServerBuilder::new()
        .fake_worlds(TWO_WORLDS)
        .arg("--config")
        .arg(conf.path())
        .start()
        .await;
    for world in TWO_WORLDS {
        reaches(server.socket(), world, WorldState::WORLD_STATE_CONNECTED).await;
    }
    let (_, process) = instance(server.socket()).await;
    let output = verb(server.socket(), "status", &[]).await;
    exits(&output, 0);
    let text = stdout(&output);
    let version = stdout(&run(Path::new(MU), &["version"], &[]).await);
    let version = version.trim().strip_prefix("mu ").unwrap();
    assert_eq!(text.matches(version).count(), 2, "{text}");
    let canonical = fs::canonicalize(conf.path()).unwrap();
    for part in [
        format!("running (process {process})"),
        server.socket().display().to_string(),
        canonical.display().to_string(),
        "2 connected of 2".to_owned(),
    ] {
        assert!(text.contains(&part), "{part} in {text}");
    }
}

/// The `journal` line of `mu server status` on `socket`.
async fn journal_line(socket: &Path) -> String {
    let output = verb(socket, "status", &[]).await;
    exits(&output, 0);
    let text = stdout(&output);
    text.lines()
        .find(|line| line.starts_with("journal:"))
        .unwrap_or_else(|| panic!("no journal line in {text}"))
        .to_owned()
}

#[tokio::test]
async fn status_reports_the_journal_file() {
    let builder = ServerBuilder::new();
    let dir = builder.dir().to_owned();
    let server = builder.journal_in(&dir).start().await;
    let line = journal_line(server.socket()).await;
    assert_eq!(line, format!("journal: {}", dir.join("j.db").display()));
}

#[tokio::test]
async fn status_reports_a_memory_journal() {
    let server = ServerBuilder::new()
        .arg("--journal-kind")
        .arg("memory")
        .start()
        .await;
    assert_eq!(journal_line(server.socket()).await, "journal: memory");
}

#[tokio::test]
async fn status_reports_a_relative_journal_as_absolute() {
    let builder = ServerBuilder::new();
    let dir = builder.dir().to_owned();
    let server = builder
        .current_dir(&dir)
        .arg("--journal-file")
        .arg("j.db")
        .env("MU_JOURNAL_KIND", None::<&str>)
        .start()
        .await;
    // The working directory of the server is the canonical path of `dir`.
    let absolute = fs::canonicalize(&dir).unwrap().join("j.db");
    let line = journal_line(server.socket()).await;
    assert_eq!(line, format!("journal: {}", absolute.display()));
}

#[tokio::test]
async fn status_with_no_server() {
    let dir = private_tempdir();
    let socket = dir.path().join("s.sock");
    let output = verb(&socket, "status", &[]).await;
    exits(&output, 3);
    let text = stdout(&output);
    assert!(text.contains("not running"), "{text}");
    assert!(text.contains(&socket.display().to_string()), "{text}");
}

#[tokio::test]
async fn status_with_stale_socket() {
    let dir = private_tempdir();
    let socket = dir.path().join("s.sock");
    drop(StdUnixListener::bind(&socket).unwrap());
    assert!(socket.exists());
    exits(&verb(&socket, "status", &[]).await, 3);
}

#[tokio::test]
async fn status_with_silent_listener() {
    let dir = private_tempdir();
    let socket = dir.path().join("s.sock");
    let listener = UnixListener::bind(&socket).unwrap();
    tokio::spawn(async move {
        let mut open = Vec::new();
        while let Ok((stream, _)) = listener.accept().await {
            open.push(stream);
        }
    });
    let url = format!("unix://{}?connect_wait=0.2", socket.display());
    let output = run(Path::new(MU), &["server", "status", "--server", &url], &[]).await;
    exits(&output, 1);
    assert!(stderr(&output).contains(&socket.display().to_string()));
}

#[tokio::test]
async fn status_same_build() {
    let server = ServerBuilder::new().start().await;
    let output = verb(server.socket(), "status", &[]).await;
    exits(&output, 0);
    assert!(
        stdout(&output).contains("build:   same"),
        "{}",
        stdout(&output)
    );
}

#[tokio::test]
async fn status_different_build() {
    let builder = ServerBuilder::new();
    let old = copy_of_mu(builder.dir(), "mu-old", 1);
    let new = copy_of_mu(builder.dir(), "mu-new", 2);
    let server = builder.program(&old).start().await;
    let output = verb_of(&new, server.socket(), "status", &[]).await;
    exits(&output, 0);
    assert!(
        stdout(&output).contains("build:   different"),
        "{}",
        stdout(&output)
    );
}

#[tokio::test]
async fn start_with_no_server() {
    let dir = private_tempdir();
    let socket = dir.path().join("run/s.sock");
    let log = dir.path().join("run/server.log");
    let _reaper = Reaper(log.clone());
    let output = verb(&socket, "start", &[]).await;
    exits(&output, 0);
    let (_, process) = instance(&socket).await;
    assert!(
        stdout(&output).contains(&format!("process {process}")),
        "{}",
        stdout(&output)
    );
    assert!(log.exists());
    assert_eq!(mode(&dir.path().join("run")), 0o700);
}

#[tokio::test]
async fn start_with_config_directory() {
    let refused = RefusedPort::new().unwrap();
    let conf = ConfigDir::tcp_world(refused.port(), "");
    let dir = private_tempdir();
    let socket = dir.path().join("run/s.sock");
    let _reaper = Reaper(dir.path().join("run/server.log"));
    let conf_text = conf.path().display().to_string();
    exits(&verb(&socket, "start", &["--config", &conf_text]).await, 0);
    assert!(state_of(&socket, "alpha/aria").await.is_some());
}

#[tokio::test]
async fn start_of_bad_server() {
    let conf = ConfigDir::tcp_world(1, "nonsense = 1\n");
    let dir = private_tempdir();
    let socket = dir.path().join("run/s.sock");
    let conf_text = conf.path().display().to_string();
    let output = verb(&socket, "start", &["--config", &conf_text]).await;
    exits(&output, 1);
    let log = dir.path().join("run/server.log");
    assert!(
        stderr(&output).contains(&log.display().to_string()),
        "{}",
        stderr(&output)
    );
}

#[tokio::test]
async fn start_when_running() {
    let server = ServerBuilder::new().start().await;
    let (_, process) = instance(server.socket()).await;
    let output = verb(server.socket(), "start", &[]).await;
    exits(&output, 0);
    let text = stdout(&output);
    assert!(text.contains("already running"), "{text}");
    assert!(text.contains(&format!("process {process}")), "{text}");
    assert!(!text.contains("--config"), "{text}");
}

#[tokio::test]
async fn start_flag_not_applied() {
    let server = ServerBuilder::new().start().await;
    let output = verb(server.socket(), "start", &["--config", "/nowhere"]).await;
    exits(&output, 0);
    let text = stdout(&output);
    assert!(text.contains("--config was not applied"), "{text}");
}

#[tokio::test]
async fn stop_running_server() {
    let mut server = ServerBuilder::new().start().await;
    let (_, process) = instance(server.socket()).await;
    let output = verb(server.socket(), "stop", &[]).await;
    exits(&output, 0);
    assert!(stdout(&output).contains(&format!("process {process}")));
    assert!(server.wait_exit().await.success());
    assert!(!server.socket().exists());
}

#[tokio::test]
async fn stop_with_no_server() {
    let dir = private_tempdir();
    let output = verb(&dir.path().join("s.sock"), "stop", &[]).await;
    exits(&output, 0);
    assert!(stdout(&output).contains("no server"));
}

#[tokio::test]
async fn stop_with_connected_world() {
    let server = serve_one_world().await;
    let output = verb(server.socket(), "stop", &[]).await;
    exits(&output, 1);
    let text = stderr(&output);
    assert!(
        text.contains("alpha/aria") && text.contains("--force"),
        "{text}"
    );
    assert_eq!(
        state_of(server.socket(), "alpha/aria").await,
        Some(WorldState::WORLD_STATE_CONNECTED)
    );
}

#[tokio::test]
async fn stop_with_waiting_world() {
    let refused = RefusedPort::new().unwrap();
    let conf = ConfigDir::tcp_world(refused.port(), "autoconnect = true\n");
    let server = serve(&conf).await;
    reaches(
        server.socket(),
        "alpha/aria",
        WorldState::WORLD_STATE_RECONNECTING,
    )
    .await;
    let output = verb(server.socket(), "stop", &[]).await;
    exits(&output, 1);
    assert!(stderr(&output).contains("alpha/aria"));
}

#[tokio::test]
async fn stop_with_force() {
    let server = serve_one_world().await;
    exits(&verb(server.socket(), "stop", &["--force"]).await, 0);
    assert!(!server.socket().exists());
}

#[tokio::test]
async fn check_opens_nothing() {
    let mut game = Game::start().await;
    let conf = ConfigDir::tcp_world(game.port, "autoconnect = true\n");
    let server = serve(&conf).await;
    game.accepts(1).await;
    let (before, _) = instance(server.socket()).await;
    let socket = server.socket().display().to_string();
    let conf_text = conf.path().display().to_string();
    let output = run(
        Path::new(MU),
        &[
            "server", "--socket", &socket, "--config", &conf_text, "--check",
        ],
        &[],
    )
    .await;
    exits(&output, 0);
    assert_eq!(*game.accepted.borrow(), 1);
    assert_eq!(instance(server.socket()).await.0, before);
}

#[tokio::test]
async fn bad_world_file_refuses_restart() {
    let refused = RefusedPort::new().unwrap();
    let conf = ConfigDir::tcp_world(refused.port(), "");
    let server = serve(&conf).await;
    let (before, _) = instance(server.socket()).await;
    let character = conf.path().join("characters/alpha/aria.toml");
    fs::write(&character, "nonsense = 1\n").unwrap();
    let output = verb(server.socket(), "restart", &["--force"]).await;
    exits(&output, 1);
    assert!(stderr(&output).contains("aria.toml"), "{}", stderr(&output));
    assert_eq!(instance(server.socket()).await.0, before);

    fs::write(&character, "").unwrap();
    exits(&verb(server.socket(), "restart", &[]).await, 0);
    assert_ne!(instance(server.socket()).await.0, before);
}

#[tokio::test]
async fn missing_config_directory_refuses_restart() {
    let refused = RefusedPort::new().unwrap();
    let conf = ConfigDir::tcp_world(refused.port(), "");
    let server = serve(&conf).await;
    let (before, _) = instance(server.socket()).await;
    let moved = conf.path().with_extension("moved");
    fs::rename(conf.path(), &moved).unwrap();
    let output = verb(server.socket(), "restart", &["--force"]).await;
    fs::rename(&moved, conf.path()).unwrap();
    exits(&output, 1);
    let text = stderr(&output);
    assert!(text.contains("is gone"), "{text}");
    assert_eq!(instance(server.socket()).await.0, before);
}

#[tokio::test]
async fn start_names_a_program_it_cannot_run() {
    let dir = private_tempdir();
    let url = url(&dir.path().join("run/s.sock"));
    let mut command = std::process::Command::new(MU);
    command
        .arg0("/nowhere/mu")
        .args(["server", "start", "--server", &url])
        .stdin(Stdio::null());
    apply_test_env(&mut command);
    let output = wait_until(
        BOUND,
        "exit of mu",
        tokio::process::Command::from(command).output(),
    )
    .await
    .unwrap();
    exits(&output, 1);
    let text = stderr(&output);
    assert!(text.contains("cannot run /nowhere/mu"), "{text}");
}

#[tokio::test]
async fn restart_reason_filters_control_characters() {
    let refused = RefusedPort::new().unwrap();
    let conf = ConfigDir::tcp_world(refused.port(), "");
    let server = serve(&conf).await;
    let character = conf.path().join("characters/alpha/aria.toml");
    fs::write(&character, "\"non\\u001b[2Jsense\" = 1\n").unwrap();
    let output = verb(server.socket(), "restart", &[]).await;
    exits(&output, 1);
    assert!(stderr(&output).contains("aria.toml"), "{}", stderr(&output));
    assert!(!output.stderr.contains(&0x1b), "{:?}", stderr(&output));
}

/// A restart of a server whose command is replaced by a script with `body` is refused, and
/// the server keeps serving.
async fn refused_by_script(body: &str) -> String {
    let (server, link) = serve_from_link().await;
    let (before, _) = instance(server.socket()).await;
    point(&link, &script(link.parent().unwrap(), "other", body));
    let output = verb(server.socket(), "restart", &[]).await;
    exits(&output, 1);
    assert_eq!(instance(server.socket()).await.0, before);
    stderr(&output)
}

#[tokio::test]
async fn bad_program_refuses_restart() {
    let text = refused_by_script("echo broken >&2\nexit 1").await;
    assert!(text.contains("broken"), "{text}");
}

#[tokio::test]
async fn hung_check_is_refused() {
    // The read of a pipe that no process writes to does not end.
    let text = refused_by_script("mkfifo \"$0.pipe\"\nread line < \"$0.pipe\"").await;
    assert!(text.contains("4 seconds"), "{text}");
}

#[tokio::test]
async fn restart_keeps_process_and_flags() {
    let server = serve_one_world().await;
    let (before, process) = instance(server.socket()).await;
    let output = verb(server.socket(), "restart", &["--force"]).await;
    exits(&output, 0);
    let (after, new_process) = instance(server.socket()).await;
    assert_ne!(after, before);
    assert_eq!(new_process, process);
    reaches(
        server.socket(),
        "alpha/aria",
        WorldState::WORLD_STATE_CONNECTED,
    )
    .await;
    eventually("a second serving line", async || {
        server
            .stderr()
            .iter()
            .filter(|line| line.starts_with(SERVING))
            .count()
            == 2
    })
    .await;
}

#[tokio::test]
async fn restart_reads_configuration() {
    let conf = ConfigDir::empty();
    let server = serve(&conf).await;
    let conf = conf.with_base();
    exits(&verb(server.socket(), "restart", &[]).await, 0);
    assert!(state_of(server.socket(), "alpha/aria").await.is_some());
    drop(conf);
}

#[tokio::test]
async fn restart_with_connected_world() {
    let server = serve_one_world().await;
    let (before, _) = instance(server.socket()).await;
    let output = verb(server.socket(), "restart", &[]).await;
    exits(&output, 1);
    let text = stderr(&output);
    assert!(
        text.contains("alpha/aria") && text.contains("--force"),
        "{text}"
    );
    assert_eq!(instance(server.socket()).await.0, before);
}

#[tokio::test]
async fn restart_with_no_server() {
    let dir = private_tempdir();
    let socket = dir.path().join("s.sock");
    let output = verb(&socket, "restart", &[]).await;
    exits(&output, 1);
    assert!(stderr(&output).contains("mu server start"));
    assert!(!socket.exists());
}

#[tokio::test]
async fn restart_follows_the_link_of_a_started_server() {
    let dir = private_tempdir();
    let socket = dir.path().join("run/s.sock");
    let _reaper = Reaper(dir.path().join("run/server.log"));
    let link = dir.path().join("mu");
    point(&link, &copy_of_mu(dir.path(), "mu-old", 1));
    exits(&verb_of(&link, &socket, "start", &[]).await, 0);

    let new = copy_of_mu(dir.path(), "mu-new", 2);
    point(&link, &new);
    exits(&verb_of(&link, &socket, "restart", &[]).await, 0);
    let output = verb_of(&new, &socket, "status", &[]).await;
    assert!(
        stdout(&output).contains("build:   same"),
        "{}",
        stdout(&output)
    );
}

/// A server whose stop takes seconds, because its telemetry goes to a collector that never
/// answers, from the link `<dir>/mu`. The restart is accepted, and the server has released
/// its socket.
async fn restarting() -> (ServerProcess, PathBuf, TcpListener) {
    let collector = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endpoint = format!("http://{}", collector.local_addr().unwrap());
    let builder = ServerBuilder::new();
    let link = builder.dir().join("mu");
    point(&link, Path::new(MU));
    let server = builder
        .program(&link)
        .env("OTEL_EXPORTER_OTLP_ENDPOINT", Some(endpoint))
        .start()
        .await;
    let reply = PortalClient::unix(server.socket())
        .restart_server(false)
        .await
        .unwrap();
    assert_eq!(reply.check_failure, None);
    eventually("the release of the socket", async || {
        !server.socket().exists()
    })
    .await;
    (server, link, collector)
}

/// The count of serving lines once the stderr of the server closed.
async fn serving_lines(server: &ServerProcess) -> usize {
    wait_until(BOUND, "end of stderr", server.wait_stderr(|_| false)).await;
    server
        .stderr()
        .iter()
        .filter_map(|line| served(line))
        .count()
}

#[tokio::test]
async fn signal_during_restart_exits() {
    let (mut server, _link, _collector) = restarting().await;
    server.signal(Signal::TERM);
    assert!(server.wait_exit().await.success());
    assert_eq!(serving_lines(&server).await, 1);
    assert!(!server.socket().exists());
}

#[tokio::test]
async fn missing_binary_after_check_exits() {
    let (mut server, link, _collector) = restarting().await;
    fs::remove_file(&link).unwrap();
    assert_eq!(server.wait_exit().await.code(), Some(1));
    assert_eq!(serving_lines(&server).await, 1);
    let name = link.display().to_string();
    assert!(
        server.stderr().iter().any(|line| line.contains(&name)),
        "{:?}",
        server.stderr()
    );
}

#[tokio::test]
async fn hand_connected_world_comes_back() {
    let mut game = Game::start().await;
    let conf = ConfigDir::tcp_world(game.port, "");
    let server = serve(&conf).await;
    let client = server.client();
    let aria = server.named("alpha/aria").await;
    client.connect(&aria).await.unwrap();
    game.accepts(1).await;
    exits(&verb(server.socket(), "restart", &["--force"]).await, 0);
    game.accepts(2).await;
}

/// Ends the wait of the fake `op` that reads the FIFO `go`. The open does not block, because a
/// thread that waits for a reader holds up the end of the test.
async fn end_wait(go: &Path) {
    eventually("a fake op that reads the FIFO", async || {
        let flags = OFlags::WRONLY | OFlags::NONBLOCK;
        match rustix::fs::open(go, flags, Mode::empty()) {
            Ok(_) => true,
            // No reader has the FIFO open yet.
            Err(Errno::NXIO) => false,
            Err(error) => panic!("{}: {error}", go.display()),
        }
    })
    .await;
}

#[tokio::test]
async fn a_restart_during_a_password_read_connects_the_world() {
    let game = Game::start().await;
    let bin = tempfile::tempdir().unwrap();
    let op = bin.path().join("op");
    let source = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../mu-server/tests/support/fake_op.py"
    );
    symlink(source, &op).unwrap();
    fs::write(
        bin.path().join("op-state.json"),
        r#"{"mode": "wait", "values": {"op://MUSH/aria/password": "pw"}}"#,
    )
    .unwrap();
    let go = bin.path().join("op.go");
    let made = std::process::Command::new("mkfifo").arg(&go).status();
    assert!(made.unwrap().success());
    let conf = ConfigDir::tcp_world(
        game.port,
        "autoconnect = true\n[login]\nname = \"Aria\"\nsecret = \"op://MUSH/aria/password\"\n",
    )
    .file(
        "server.toml",
        &format!(
            "[secrets.onepassword]\nservice_account_token = \"env:OP_TOKEN\"\nprogram = {:?}\n",
            op.to_str().unwrap()
        ),
    );
    let server = ServerBuilder::new()
        .arg("--config")
        .arg(conf.path())
        .env("OP_TOKEN", Some("tok"))
        .start()
        .await;
    let runs = bin.path().join("op-runs.jsonl");
    let reads = async |count: usize| {
        eventually(&format!("{count} reads of the password"), async || {
            fs::read_to_string(&runs).is_ok_and(|text| text.lines().count() == count)
        })
        .await;
    };
    reads(1).await;
    assert_eq!(
        state_of(server.socket(), "alpha/aria").await,
        Some(WorldState::WORLD_STATE_DISCONNECTED)
    );
    // The call returns when the server accepted the restart. `mu server restart` also waits for
    // the new server, which cannot start before this read ends.
    let reply = server.client().restart_server(false).await.unwrap();
    assert_eq!(reply.check_failure, None);
    end_wait(&go).await;
    // The second read is the one of the new server, so the old server answers no more.
    reads(2).await;
    end_wait(&go).await;
    reaches(
        server.socket(),
        "alpha/aria",
        WorldState::WORLD_STATE_CONNECTED,
    )
    .await;
}

#[tokio::test]
async fn disconnected_world_stays_down() {
    let mut game = Game::start().await;
    let conf = ConfigDir::tcp_world(game.port, "autoconnect = true\n");
    let server = serve(&conf).await;
    game.accepts(1).await;
    let client = server.client();
    let aria = server.named("alpha/aria").await;
    client.disconnect(&aria).await.unwrap();
    reaches(
        server.socket(),
        "alpha/aria",
        WorldState::WORLD_STATE_DISCONNECTED,
    )
    .await;
    exits(&verb(server.socket(), "restart", &[]).await, 0);
    // The record of the restart turns the autoconnect of the world off, so the new server sends
    // no connect for it, and the first answer of the API has the state.
    assert_eq!(
        state_of(server.socket(), "alpha/aria").await,
        Some(WorldState::WORLD_STATE_DISCONNECTED)
    );
}

#[tokio::test]
async fn new_world_follows_autoconnect() {
    let mut game = Game::start().await;
    let conf = ConfigDir::empty();
    let server = serve(&conf).await;
    let conf = conf
        .file(
            "games/alpha.toml",
            &format!(
                "extends = \"tinymux\"\nhost = \"127.0.0.1\"\nport = {}\n",
                game.port
            ),
        )
        .file("characters/alpha/aria.toml", "autoconnect = true\n");
    exits(&verb(server.socket(), "restart", &[]).await, 0);
    game.accepts(1).await;
    drop(conf);
}

#[tokio::test]
async fn removed_world_is_ignored() {
    let mut game = Game::start().await;
    let conf = ConfigDir::tcp_world(game.port, "autoconnect = true\n");
    let server = serve(&conf).await;
    game.accepts(1).await;
    fs::remove_file(conf.path().join("characters/alpha/aria.toml")).unwrap();
    exits(&verb(server.socket(), "restart", &["--force"]).await, 0);
    lists_no_world(server.socket()).await;
}

#[tokio::test]
async fn waiting_world_comes_back() {
    let refused = RefusedPort::new().unwrap();
    let conf = ConfigDir::tcp_world(refused.port(), "");
    let server = serve(&conf).await;
    let client = server.client();
    let aria = server.named("alpha/aria").await;
    client.connect(&aria).await.unwrap();
    reaches(
        server.socket(),
        "alpha/aria",
        WorldState::WORLD_STATE_RECONNECTING,
    )
    .await;
    exits(&verb(server.socket(), "restart", &["--force"]).await, 0);
    assert_ne!(
        state_of(server.socket(), "alpha/aria").await,
        Some(WorldState::WORLD_STATE_DISCONNECTED)
    );
}

#[tokio::test]
async fn a_restart_record_keeps_a_fake_world_down() {
    let server = ServerBuilder::new()
        .fake_worlds(&["alpha/aria"])
        .env("MU_RESTART_WORLDS", Some("alpha/aria=down\n"))
        .start()
        .await;
    // The API answers only after the start has connected its worlds, so the state is final.
    assert_eq!(
        state_of(server.socket(), "alpha/aria").await,
        Some(WorldState::WORLD_STATE_DISCONNECTED)
    );
}

#[tokio::test]
async fn bad_restart_record_warns() {
    let mut game = Game::start().await;
    let conf = ConfigDir::tcp_world(game.port, "autoconnect = true\n");
    let server = ServerBuilder::new()
        .arg("--config")
        .arg(conf.path())
        .env("MU_RESTART_WORLDS", Some("alpha/aria=sideways"))
        .start()
        .await;
    game.accepts(1).await;
    assert!(
        server
            .stderr()
            .iter()
            .any(|line| line.contains("MU_RESTART_WORLDS")),
        "{:?}",
        server.stderr()
    );
}

/// A process that the test ends, as the owner of `MU_STOP_WITH_PID`. A drop ends the process and
/// reaps it.
struct Owner(std::process::Child);

impl Owner {
    fn start() -> Self {
        let child = std::process::Command::new("cat")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        Self(child)
    }

    fn id(&self) -> String {
        self.0.id().to_string()
    }
}

impl Drop for Owner {
    fn drop(&mut self) {
        // A process that already ended cannot be killed, and the wait still reaps it.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A handle on the process `pid`, which is no child of the test. The process must still run, so
/// a test opens the handle before the step that ends the process.
fn handle_on(pid: u32) -> waitpid_any::WaitHandle {
    waitpid_any::WaitHandle::open(pid.try_into().unwrap()).unwrap()
}

/// Waits for the end of the process of `handle`.
async fn ends(mut handle: waitpid_any::WaitHandle) {
    let ended = tokio::task::spawn_blocking(move || handle.wait_timeout(BOUND))
        .await
        .unwrap()
        .unwrap();
    assert!(ended.is_some(), "the process runs after {BOUND:?}");
}

/// Waits for the exit of `server`, which must succeed.
async fn exits_cleanly(server: &mut ServerProcess) {
    let status = server.wait_exit().await;
    assert!(status.success(), "{status}: {:?}", server.stderr());
}

#[tokio::test]
async fn a_server_stops_when_its_owner_ends() {
    let owner = Owner::start();
    let mut server = ServerBuilder::new()
        .env(STOP_WITH_PID, Some(owner.id()))
        .start()
        .await;
    drop(owner);
    exits_cleanly(&mut server).await;
    assert!(!server.socket().exists());
}

#[tokio::test]
async fn a_background_server_stops_with_the_owner_of_its_verb() {
    let dir = private_tempdir();
    let socket = dir.path().join("run/s.sock");
    let _reaper = Reaper(dir.path().join("run/server.log"));
    let owner = Owner::start();
    let mut command = std::process::Command::new(MU);
    command
        .args(["server", "start", "--server", &url(&socket)])
        .stdin(Stdio::null());
    apply_test_env(&mut command);
    command.env(STOP_WITH_PID, owner.id());
    let output = wait_until(
        BOUND,
        "exit of mu server start",
        tokio::process::Command::from(command).output(),
    )
    .await
    .unwrap();
    exits(&output, 0);
    let (_, process) = instance(&socket).await;
    let server = handle_on(process);
    drop(owner);
    ends(server).await;
    assert!(!socket.exists());
}

#[tokio::test]
async fn a_restarted_server_still_stops_with_its_owner() {
    let owner = Owner::start();
    let mut server = ServerBuilder::new()
        .env(STOP_WITH_PID, Some(owner.id()))
        .start()
        .await;
    let (before, _) = instance(server.socket()).await;
    exits(&verb(server.socket(), "restart", &[]).await, 0);
    // The verb returns once the new run answers, so the new run watches the owner.
    let (after, _) = instance(server.socket()).await;
    assert_ne!(before, after);
    drop(owner);
    exits_cleanly(&mut server).await;
}

#[tokio::test]
async fn a_bad_owner_id_is_a_usage_error() {
    use std::os::unix::ffi::OsStrExt as _;
    let values = [
        "abc".into(),
        "0".into(),
        "-3".into(),
        "4294967296".into(),
        std::ffi::OsStr::from_bytes(b"\xff").to_owned(),
    ];
    for value in values {
        let output = ServerBuilder::new()
            .env(STOP_WITH_PID, Some(&value))
            .output()
            .await;
        exits(&output, 2);
        assert!(
            stderr(&output).contains(STOP_WITH_PID),
            "{value:?}: {}",
            stderr(&output)
        );
    }
}

#[tokio::test]
async fn an_owner_that_is_gone_stops_the_start() {
    let owner = Owner::start();
    let id = owner.id();
    drop(owner);
    let builder = ServerBuilder::new().env(STOP_WITH_PID, Some(&id));
    let socket = builder.dir().join("s.sock");
    let output = builder.output().await;
    exits(&output, 1);
    assert!(
        stderr(&output).contains(STOP_WITH_PID),
        "{}",
        stderr(&output)
    );
    assert!(!socket.exists());
}

#[tokio::test]
async fn an_empty_owner_id_is_unset() {
    let server = ServerBuilder::new()
        .env(STOP_WITH_PID, Some(""))
        .start()
        .await;
    assert!(server.socket().exists());
}

#[tokio::test]
async fn the_help_does_not_name_the_owner_variable() {
    let output = run(Path::new(MU), &["server", "--help"], &[]).await;
    exits(&output, 0);
    assert!(
        !stdout(&output).contains(STOP_WITH_PID),
        "{}",
        stdout(&output)
    );
}

/// One command of each verb that works only on the host of a server.
const HOST_VERBS: &[&[&str]] = &[
    &["server", "start"],
    &["server", "stop"],
    &["server", "restart"],
    &["server", "status"],
    &["doctor"],
    &["migrate"],
    &["pair"],
    &["device", "list"],
    &["device", "revoke", "laptop"],
    &["device", "forget", "laptop"],
];

#[tokio::test]
async fn the_host_verbs_refuse_a_joined_server() {
    let device = Device::joined(&["desk"]);
    for verb in HOST_VERBS {
        let with_flag = [verb, &["--server", "mu://desk"][..]].concat();
        let flag = device.mu(&with_flag);
        let variable = device.mu_env(verb, &[("MU_SERVER", Some("mu://desk"))]);
        for output in [flag.await, variable.await] {
            exits(&output, 1);
            let text = stderr(&output);
            assert!(text.contains("mu://desk"), "{verb:?}: {text}");
            assert!(text.contains("only on the host"), "{verb:?}: {text}");
        }
    }
    let made = fs::read_dir(device.run.path()).unwrap().count();
    assert_eq!(made, 0);
}

#[tokio::test]
async fn a_joined_server_does_not_change_the_host_verbs() {
    let device = Device::joined(&["desk"]);
    let socket = device.run.path().join("mu/server.sock");
    let socket_text = socket.display().to_string();
    let status = device.mu(&["server", "status"]).await;
    exits(&status, 3);
    assert!(
        stdout(&status).contains(&socket_text),
        "{}",
        stdout(&status)
    );

    let _server = host()
        .socket_flag(None)
        .env("XDG_RUNTIME_DIR", Some(device.run.path()))
        .start()
        .await;
    for (verb, text) in [
        (&["server", "status"][..], &*socket_text),
        (&["server", "start"], &socket_text),
        (&["doctor"], &socket_text),
        (&["device", "list"], "no devices"),
        (&["server", "restart"], &socket_text),
        (&["migrate"], ""),
        (&["server", "stop"], ""),
    ] {
        let output = device.mu(verb).await;
        let shown = format!("{}{}", stdout(&output), stderr(&output));
        assert_eq!(code(&output), 0, "{verb:?}: {shown}");
        assert!(shown.contains(text), "{verb:?}: {shown}");
    }
    assert!(!socket.exists());
    let revoke = device.mu(&["device", "revoke", "laptop"]).await;
    exits(&revoke, 1);
    assert!(
        stderr(&revoke).contains(&socket_text),
        "{}",
        stderr(&revoke)
    );
}
