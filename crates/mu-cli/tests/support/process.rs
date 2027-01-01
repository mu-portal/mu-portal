//! Helpers that run the built binary as a server, relay its socket, or give it a
//! pseudo-terminal on one stream.

use std::ffi::{OsStr, OsString};
use std::fmt::Display;
use std::fs::File;
use std::future::Future;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::{ExitStatus, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use connectrpc::client::{ClientConfig, Http2Connection, SharedHttp2Connection};
use connectrpc::{ConnectError, ErrorCode};
use mu_client::{NamedWorld, PortalClient, WorldId};
use mu_proto::WorldState;
use tempfile::TempDir;
use tokio::io::{AsyncBufReadExt as _, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::watch;
use tokio::task::JoinSet;

/// The bound of each wait in the tests of the binary.
pub const BOUND: Duration = Duration::from_secs(20);

pub use mu_server::SERVING;

/// An id that no server of a test lists and that no journal of a test knows.
pub const UNLISTED_ID: &str = "01JG3ZK0A1B2C3D4E5F6G7H8J9";

/// The world that the server of `client` lists under exactly the name `name`, with the id that
/// the server gave. A request holds that id.
pub async fn named(client: &PortalClient, name: &str) -> NamedWorld {
    let world = client.world_named(name).await;
    world
        .expect("the server lists its worlds")
        .unwrap_or_else(|| panic!("the server lists no world {name}"))
}

/// The world `name` with [`UNLISTED_ID`], for a call that the server refuses, and for a client
/// that holds a world before the server gave its list.
pub fn unlisted(name: &str) -> NamedWorld {
    let id = WorldId::parse(UNLISTED_ID).expect("the text of a ULID");
    NamedWorld::new(id, name)
}

/// The clients of `mu-proto` on a socket, for a request that the client library cannot build: one
/// with no id of a world, or with another text in the place of the id.
pub struct Raw {
    /// The calls that read.
    pub view: mu_proto::ViewServiceClient<SharedHttp2Connection>,
    /// The calls of a world that plays.
    pub play: mu_proto::PlayServiceClient<SharedHttp2Connection>,
    /// The calls that add, remove and rename a world.
    pub world: mu_proto::WorldServiceClient<SharedHttp2Connection>,
    /// The calls of the secret store.
    pub secret: mu_proto::SecretServiceClient<SharedHttp2Connection>,
}

impl Raw {
    /// The clients on `socket`.
    pub fn on(socket: &Path) -> Self {
        let authority = http::Uri::from_static("http://localhost");
        let connection = Http2Connection::lazy_unix(socket, authority.clone()).shared(1);
        let config = ClientConfig::new(authority);
        Self {
            view: mu_proto::ViewServiceClient::new(connection.clone(), config.clone()),
            play: mu_proto::PlayServiceClient::new(connection.clone(), config.clone()),
            world: mu_proto::WorldServiceClient::new(connection.clone(), config.clone()),
            secret: mu_proto::SecretServiceClient::new(connection, config),
        }
    }
}

/// The code and the message of the refusal of a raw call that gave `answer`.
pub fn refusal<T>(answer: Result<T, ConnectError>) -> (ErrorCode, String) {
    match answer {
        Ok(_) => panic!("the server took the call"),
        Err(error) => (error.code, error.message.unwrap_or_default()),
    }
}

/// The line that the fake game sends after the login of `world`.
pub fn greeting(world: &str) -> String {
    let world: mu_core::WorldName = world.parse().unwrap();
    format!("Welcome, {}.", world.character())
}

/// The password of each fake world in the tests.
pub const PW: &str = "s3cret-pw";

/// The fake worlds `alpha/aria` and `beta/bryn`, each with [`PW`].
pub const TWO_WORLDS: &[&str] = &["alpha/aria", "beta/bryn"];

/// A time past the first attempt of the default reconnect, which comes 1 second after a drop,
/// plus at most 5 percent.
pub const PAST_FIRST_WAIT: Duration = Duration::from_secs(3);

/// The socket path and the process id of a serving line.
pub fn served(line: &str) -> Option<(PathBuf, u32)> {
    let rest = line.strip_prefix(SERVING)?.strip_prefix(' ')?;
    let (path, process) = rest.rsplit_once(" (process ")?;
    Some((
        PathBuf::from(path),
        process.strip_suffix(')')?.parse().ok()?,
    ))
}

/// Sends SIGTERM on drop to each server that a client started, as `server.log` names it.
pub struct Reaper(pub PathBuf);

impl Drop for Reaper {
    fn drop(&mut self) {
        let log = std::fs::read_to_string(&self.0).unwrap_or_default();
        for (_, pid) in log.lines().filter_map(served) {
            if let Some(pid) = rustix::process::Pid::from_raw(pid.try_into().unwrap()) {
                // A server that stopped already is not an error here.
                let _ = rustix::process::kill_process(pid, rustix::process::Signal::TERM);
            }
        }
    }
}

/// Reads `events` to the first event that `check` accepts, and adds each event it reads to `seen`.
pub async fn read_until(
    mut events: impl futures::Stream<Item = mu_proto::Event> + Unpin,
    what: &str,
    check: impl Fn(&mu_proto::Event) -> bool,
    seen: &mut Vec<mu_proto::Event>,
) -> mu_proto::Event {
    wait_until(BOUND, what, async {
        while let Some(event) = futures::StreamExt::next(&mut events).await {
            seen.push(event.clone());
            if check(&event) {
                return event;
            }
        }
        panic!("the events ended before {what}")
    })
    .await
}

/// The one bounded wait: `future`, or a failed test at `bound` that names `what`.
pub async fn wait_until<T>(
    bound: Duration,
    what: impl Display,
    future: impl Future<Output = T>,
) -> T {
    tokio::time::timeout(bound, future)
        .await
        .unwrap_or_else(|elapsed| panic!("no {what} within {bound:?}: {elapsed}"))
}

/// Reads `stream` from its start to the game line `text`, and gives every event it read.
pub async fn read_to(stream: &mut mu_client::EventStream, text: &str) -> Vec<mu_proto::Event> {
    let messages = futures::stream::unfold(stream, |stream| async move {
        let message = stream.next().await.unwrap()?;
        Some((message, stream))
    });
    let events = futures::StreamExt::filter_map(messages, |message| {
        std::future::ready(match message.message {
            Some(mu_proto::__buffa::oneof::subscribe_response::Message::Event(event)) => {
                Some(*event)
            }
            _ => None,
        })
    });
    let mut read = Vec::new();
    read_until(
        std::pin::pin!(events),
        text,
        |event| event.kind == mu_proto::EventKind::EVENT_KIND_LINE && event.text == text,
        &mut read,
    )
    .await;
    read
}

/// A temporary directory with mode 0700, which a socket can go in.
pub fn private_tempdir() -> TempDir {
    use std::os::unix::fs::PermissionsExt as _;
    tempfile::Builder::new()
        .permissions(std::fs::Permissions::from_mode(0o700))
        .tempdir()
        .unwrap()
}

/// The lines of stderr, and whether stderr closed.
#[derive(Default)]
struct Stderr {
    lines: Vec<String>,
    closed: bool,
}

/// The arguments and the environment of a `mu server` to start.
pub struct ServerBuilder {
    dir: Arc<TempDir>,
    socket_flag: Option<PathBuf>,
    current_dir: Option<PathBuf>,
    program: PathBuf,
    args: Vec<OsString>,
    env: Vec<(OsString, Option<OsString>)>,
}

impl ServerBuilder {
    /// A server with `--socket <dir>/s.sock` in a new temporary directory, with
    /// [`super::test_env`].
    pub fn new() -> Self {
        let dir = Arc::new(private_tempdir());
        let socket_flag = Some(dir.path().join("s.sock"));
        Self {
            dir,
            socket_flag,
            current_dir: None,
            program: env!("CARGO_BIN_EXE_mu").into(),
            args: Vec::new(),
            env: super::test_env(),
        }
    }

    /// The same server in the directory of another server.
    pub fn in_dir(mut self, dir: &Arc<TempDir>) -> Self {
        self.dir = Arc::clone(dir);
        self.socket_flag = Some(dir.path().join("s.sock"));
        self
    }

    /// The flag `--socket` with `path`, or no flag.
    pub fn socket_flag(mut self, path: Option<PathBuf>) -> Self {
        self.socket_flag = path;
        self
    }

    /// Runs the server in `dir`.
    pub fn current_dir(mut self, dir: &Path) -> Self {
        self.current_dir = Some(dir.to_owned());
        self
    }

    /// Runs the binary at `program`, which is also the command name of the server.
    pub fn program(mut self, program: &Path) -> Self {
        program.clone_into(&mut self.program);
        self
    }

    /// Adds one argument after `server`.
    pub fn arg(mut self, arg: impl Into<OsString>) -> Self {
        self.args.push(arg.into());
        self
    }

    /// Adds `--fake-world <world>=env:<variable>` and sets the variable to `password`.
    pub fn fake_world(self, name: &str, variable: &str, password: &str) -> Self {
        self.arg("--fake-world")
            .arg(format!("{name}=env:{variable}"))
            .env(variable, Some(password))
    }

    /// Adds each name as a fake world with the password [`PW`], in the variables `PW_0`, `PW_1`
    /// and so on.
    pub fn fake_worlds(self, worlds: &[&str]) -> Self {
        worlds.iter().enumerate().fold(self, |builder, (n, world)| {
            builder.fake_world(world, &format!("PW_{n}"), PW)
        })
    }

    /// Sets a variable, or removes it with `None`.
    pub fn env(mut self, name: impl Into<OsString>, value: Option<impl Into<OsString>>) -> Self {
        self.env.push((name.into(), value.map(Into::into)));
        self
    }

    /// Keeps the journal in the file `j.db` of `dir`, with no `MU_JOURNAL_KIND`.
    pub fn journal_in(self, dir: &Path) -> Self {
        self.journal_file(&dir.join("j.db"))
    }

    /// Keeps the journal in the file `path`, with no `MU_JOURNAL_KIND`.
    pub fn journal_file(self, path: &Path) -> Self {
        self.arg("--journal-file")
            .arg(path)
            .env("MU_JOURNAL_KIND", None::<OsString>)
    }

    /// Keeps the journal in the directory of the server, and makes the host a device with the name
    /// `name` and the settings [`super::HOST_FILE`].
    pub fn host_device(self, name: &str) -> Self {
        let dir = self.dir().to_owned();
        super::host_device(&dir.join("j.db"), name);
        self.journal_in(&dir)
    }

    /// The temporary directory of the server.
    pub fn dir(&self) -> &Path {
        self.dir.path()
    }

    fn command(&self) -> tokio::process::Command {
        let mut command = tokio::process::Command::new(&self.program);
        command.arg("server");
        if let Some(socket) = &self.socket_flag {
            command.arg("--socket").arg(socket);
        }
        command.args(&self.args);
        if let Some(dir) = &self.current_dir {
            command.current_dir(dir);
        }
        super::apply_env(command.as_std_mut(), &self.env);
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        command.kill_on_drop(true);
        command
    }

    /// Starts the server and waits until it serves.
    pub async fn start(self) -> ServerProcess {
        let mut process = self.spawn();
        // Not `wait_until`: its panic would lose the status and the stderr of the server.
        let serving =
            tokio::time::timeout(BOUND, process.wait_stderr(|line| line.starts_with(SERVING)))
                .await;
        let line = match serving {
            Ok(Some(line)) => line,
            Ok(None) => {
                let ended = tokio::time::timeout(BOUND, process.child.wait()).await;
                let status = match ended {
                    Ok(Ok(status)) => status.to_string(),
                    other => format!("no exit status: {other:?}"),
                };
                panic!(
                    "the server closed its stderr, {status}: {:?}",
                    process.stderr()
                );
            }
            Err(tokio::time::error::Elapsed { .. }) => panic!(
                "no serving line within {BOUND:?}, status {:?}: {:?}",
                process.child.try_wait(),
                process.stderr()
            ),
        };
        let socket = served(&line).expect("a serving line").0;
        ServerProcess { socket, ..process }
    }

    /// Runs the server to its exit, for a server that refuses to start. A server that still
    /// runs after [`BOUND`] fails the test.
    pub async fn output(self) -> Output {
        wait_until(BOUND, "exit of the server", self.command().output())
            .await
            .expect("the mu binary runs")
    }

    /// Starts the server and does not wait.
    pub fn spawn(self) -> ServerProcess {
        let mut child = self.command().spawn().expect("the mu binary runs");
        let (lines, _) = watch::channel(Stderr::default());
        let lines = Arc::new(lines);
        let stderr = child.stderr.take().unwrap();
        let sender = Arc::clone(&lines);
        tokio::spawn(async move {
            let mut reader = BufReader::new(stderr).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                sender.send_modify(|stderr| stderr.lines.push(line));
            }
            sender.send_modify(|stderr| stderr.closed = true);
        });
        ServerProcess {
            child,
            dir: self.dir,
            socket: PathBuf::new(),
            lines,
        }
    }
}

impl ServerBuilder {
    /// Starts the server in a pseudo-terminal that is its controlling terminal, as a person
    /// starts it in a shell, and waits until it serves.
    pub async fn start_on_pty(self) -> PtyServer {
        use portable_pty::{CommandBuilder, PtySize, native_pty_system};

        let pair = native_pty_system()
            .openpty(PtySize {
                rows: 24,
                cols: 80,
                pixel_width: 0,
                pixel_height: 0,
            })
            .unwrap();
        let mut command = CommandBuilder::new(&self.program);
        command.arg("server");
        if let Some(socket) = &self.socket_flag {
            command.arg("--socket");
            command.arg(socket);
        }
        command.args(&self.args);
        if let Some(dir) = &self.current_dir {
            command.cwd(dir);
        }
        for (name, value) in &self.env {
            match value {
                Some(value) => command.env(name, value),
                None => command.env_remove(name),
            }
        }
        let mut child = pair.slave.spawn_command(command).unwrap();
        drop(pair.slave);
        let (output, mut receiver) = watch::channel(Vec::new());
        let mut reader = pair.master.try_clone_reader().unwrap();
        // The thread holds the one sender, so the wait below ends at the end of the output.
        std::thread::spawn(move || {
            let mut buffer = [0_u8; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buffer) {
                output.send_modify(|all| all.extend_from_slice(&buffer[..n]));
            }
        });
        let serving = |all: &[u8]| {
            String::from_utf8_lossy(all)
                .split('\n')
                .find_map(|line| served(line.trim_end_matches('\r')))
        };
        let found = tokio::time::timeout(BOUND, receiver.wait_for(|all| serving(all).is_some()))
            .await
            .map(|found| found.ok().and_then(|all| serving(&all)));
        let Ok(Some((socket, ..))) = found else {
            // An end of the output means that the server ends. A timeout means that it runs.
            let status = match found {
                Ok(_) => format!("{:?}", child.wait()),
                Err(_elapsed) => format!("{:?}", child.try_wait()),
            };
            panic!(
                "no serving line, status {status}: {}",
                String::from_utf8_lossy(&receiver.borrow())
            );
        };
        PtyServer {
            socket,
            child,
            _dir: self.dir,
            _master: pair.master,
        }
    }
}

/// A `mu server` in a pseudo-terminal that is its controlling terminal. The drop stops it.
pub struct PtyServer {
    socket: PathBuf,
    child: Box<dyn portable_pty::Child + Send + Sync>,
    _dir: Arc<TempDir>,
    // The pseudo-terminal must stay open while the server runs.
    _master: Box<dyn portable_pty::MasterPty + Send>,
}

impl PtyServer {
    /// The socket that the server named.
    pub fn socket(&self) -> &Path {
        &self.socket
    }
}

impl Drop for PtyServer {
    fn drop(&mut self) {
        // A server that already exited cannot be stopped again.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Default for ServerBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// A running `mu server`. The drop kills it.
pub struct ServerProcess {
    child: tokio::process::Child,
    dir: Arc<TempDir>,
    socket: PathBuf,
    lines: Arc<watch::Sender<Stderr>>,
}

impl ServerProcess {
    /// The socket that the server named on stderr.
    pub fn socket(&self) -> &Path {
        &self.socket
    }

    /// The temporary directory of the server.
    pub fn dir(&self) -> &Arc<TempDir> {
        &self.dir
    }

    /// A client of the server.
    pub fn client(&self) -> PortalClient {
        PortalClient::unix(&self.socket)
    }

    /// The world that the server lists under the name `name`.
    pub async fn named(&self, name: &str) -> NamedWorld {
        named(&self.client(), name).await
    }

    /// Waits until the server has `world` as connected. The session takes a line only then, and
    /// a game sees the connection earlier.
    pub async fn up(&self, world: &str) {
        let client = self.client();
        wait_until(BOUND, format_args!("connect of {world}"), async {
            while !client.list_worlds().await.unwrap().iter().any(|entry| {
                entry.name == world && entry.state == WorldState::WORLD_STATE_CONNECTED
            }) {
                tokio::task::yield_now().await;
            }
        })
        .await;
    }

    /// The lines of stderr so far.
    pub fn stderr(&self) -> Vec<String> {
        self.lines.borrow().lines.clone()
    }

    /// Waits for the first line of stderr that `check` accepts. None means that stderr
    /// closed with no such line.
    pub async fn wait_stderr(&self, check: impl Fn(&str) -> bool) -> Option<String> {
        let mut receiver = self.lines.subscribe();
        let stderr = receiver
            .wait_for(|stderr| stderr.closed || stderr.lines.iter().any(|line| check(line)))
            .await
            .unwrap();
        stderr.lines.iter().find(|line| check(line)).cloned()
    }

    /// Sends `signal` to the server.
    pub fn signal(&self, signal: rustix::process::Signal) {
        let pid = self
            .child
            .id()
            .and_then(|id| rustix::process::Pid::from_raw(id.try_into().unwrap()));
        rustix::process::kill_process(pid.expect("the server runs"), signal).unwrap();
    }

    /// Waits for the exit of the server.
    pub async fn wait_exit(&mut self) -> ExitStatus {
        wait_until(BOUND, "exit of the server", self.child.wait())
            .await
            .unwrap()
    }
}

/// A relay of a Unix socket. It can cut each open connection, hold, which refuses each new
/// connection until the test releases it, and stall, which forwards no byte until the test ends
/// the stall.
#[derive(Clone)]
pub struct Relay {
    front: PathBuf,
    live: Arc<Mutex<JoinSet<()>>>,
    held: Arc<watch::Sender<bool>>,
    stalled: Arc<watch::Sender<bool>>,
    /// The text of the server that starts a stall.
    stall_text: Arc<Mutex<Option<Vec<u8>>>>,
}

impl Relay {
    /// A relay on `front` to `back`.
    pub fn start(front: &Path, back: &Path) -> Self {
        let listener = UnixListener::bind(front).unwrap();
        let relay = Self {
            front: front.to_owned(),
            live: Arc::default(),
            held: Arc::new(watch::channel(false).0),
            stalled: Arc::new(watch::channel(false).0),
            stall_text: Arc::default(),
        };
        let back = back.to_owned();
        let task = relay.clone();
        tokio::spawn(async move {
            while let Ok((client, _)) = listener.accept().await {
                if *task.held.borrow() {
                    continue;
                }
                let back = back.clone();
                let relay = task.clone();
                task.live.lock().unwrap().spawn(async move {
                    let Ok(server) = UnixStream::connect(&back).await else {
                        return;
                    };
                    let (client_read, client_write) = client.into_split();
                    let (server_read, server_write) = server.into_split();
                    tokio::join!(
                        relay.forward(client_read, server_write, false),
                        relay.forward(server_read, client_write, true),
                    );
                });
            }
        });
        relay
    }

    /// A relay on `relay.sock` in the directory of `server`, in front of its socket.
    pub fn before(server: &ServerProcess) -> Self {
        Self::start(&server.dir().path().join("relay.sock"), server.socket())
    }

    /// The socket of the relay.
    pub fn socket(&self) -> &Path {
        &self.front
    }

    /// Closes each open connection and returns how many there were.
    pub fn cut(&self) -> usize {
        let mut live = self.live.lock().unwrap();
        let count = live.len();
        live.abort_all();
        count
    }

    /// Refuses each new connection until [`Relay::release`].
    pub fn hold(&self) {
        self.held.send_replace(true);
    }

    /// Lets new connections through again.
    pub fn release(&self) {
        self.held.send_replace(false);
    }

    /// Forwards no byte on any connection until [`Relay::end_stall`]. A call through the relay
    /// then gets no answer.
    pub fn stall(&self) {
        self.stalled.send_replace(true);
    }

    /// Stalls as [`Relay::stall`] does, at the first `text` that the server sends. The client
    /// gets each byte before `text`, and never the whole `text`.
    pub fn stall_at(&self, text: &str) {
        *self.stall_text.lock().unwrap() = Some(text.as_bytes().to_vec());
    }

    /// Forwards the bytes again.
    pub fn end_stall(&self) {
        self.stalled.send_replace(false);
    }

    /// Copies `from` to `to` until either one closes. Each write waits for the end of a stall.
    /// With `from_server`, the text of [`Relay::stall_at`] starts one.
    async fn forward(
        &self,
        mut from: impl tokio::io::AsyncRead + Unpin,
        mut to: impl tokio::io::AsyncWrite + Unpin,
        from_server: bool,
    ) {
        use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
        let mut stalled = self.stalled.subscribe();
        let mut buffer = vec![0; 8192];
        // The last bytes that the relay wrote. They can end with the start of the text of a
        // stall, and the next read can hold the rest.
        let mut sent = Vec::new();
        loop {
            let read = match from.read(&mut buffer).await {
                Ok(0) | Err(_) => break,
                Ok(read) => read,
            };
            let mut waiting = &buffer[..read];
            loop {
                if stalled.wait_for(|stalled| !*stalled).await.is_err() {
                    return;
                }
                let (ready, stalls) = if from_server {
                    self.before_stall(&sent, waiting)
                } else {
                    (waiting.len(), false)
                };
                if to.write_all(&waiting[..ready]).await.is_err() {
                    return;
                }
                sent.extend_from_slice(&waiting[..ready]);
                sent.drain(..sent.len().saturating_sub(buffer.len()));
                waiting = &waiting[ready..];
                if !stalls {
                    break;
                }
            }
        }
        let _ = to.shutdown().await;
    }

    /// The count of the bytes of `bytes` to write before a stall, and whether the text of a stall
    /// ends in `bytes`. The text can start in `sent`, the bytes before `bytes`. The whole text
    /// starts the stall.
    fn before_stall(&self, sent: &[u8], bytes: &[u8]) -> (usize, bool) {
        let mut stall_text = self.stall_text.lock().unwrap();
        let Some(text) = stall_text.as_deref() else {
            return (bytes.len(), false);
        };
        let sent = &sent[(sent.len() + 1).saturating_sub(text.len())..];
        let all = [sent, bytes].concat();
        let Some(at) = all.windows(text.len()).position(|part| part == text) else {
            return (bytes.len(), false);
        };
        let ready = at.saturating_sub(sent.len());
        *stall_text = None;
        self.stall();
        (ready, true)
    }
}

/// The one stream of [`mu_on_pty`] that gets the pseudo-terminal.
#[derive(Clone, Copy, Debug)]
pub enum PtyOn {
    /// A terminal on stdin and a pipe on stdout.
    Stdin,
    /// A terminal on stdout and a pipe on stdin.
    Stdout,
}

/// Runs the built binary with a pseudo-terminal on one stream only, and stderr in a pipe.
pub fn mu_on_pty(args: &[&str], on: PtyOn, cwd: &Path) -> Output {
    use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};

    let master = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY).unwrap();
    grantpt(&master).unwrap();
    unlockpt(&master).unwrap();
    let name = ptsname(&master, Vec::new()).unwrap();
    let terminal = File::options()
        .read(true)
        .write(true)
        .open(name.to_str().unwrap())
        .unwrap();
    let mut command = super::mu_command(args, &[]);
    command.current_dir(cwd).stderr(Stdio::piped());
    match on {
        PtyOn::Stdin => command.stdin(terminal).stdout(Stdio::piped()),
        PtyOn::Stdout => command.stdout(terminal).stdin(Stdio::piped()),
    };
    let output = command.output().expect("the mu binary runs");
    drop(master);
    output
}

/// The server URL of `socket`, with each byte that a URL path cannot hold as a percent escape.
pub fn server_url(socket: &Path) -> String {
    let url = url::Url::from_file_path(socket).expect("the socket path is absolute");
    format!("unix://{}", url.path())
}

/// Checks, within [`BOUND`], that the server at `socket` answers `ListWorlds` with no world.
pub async fn lists_no_world(socket: &Path) {
    let worlds = wait_until(
        BOUND,
        "ListWorlds reply",
        PortalClient::unix(socket).list_worlds(),
    )
    .await;
    assert_eq!(
        worlds.map(|worlds| worlds.len()),
        Ok(0),
        "ListWorlds on {}",
        socket.display()
    );
}

/// Runs `mu server restart --force` on the server at `socket`, and waits until the new run
/// serves.
pub async fn restart(socket: &Path) {
    let url = server_url(socket);
    let command = super::mu_command(&["server", "restart", "--force", "--server", &url], &[]);
    let output = wait_until(
        BOUND,
        "the restart",
        tokio::process::Command::from(command).output(),
    )
    .await
    .expect("the mu binary runs");
    super::succeeded(&output);
}

/// A server with its client and one open event stream, and every item the stream gave.
pub struct Session {
    /// The server.
    pub server: ServerProcess,
    /// A client of the server.
    pub client: PortalClient,
    events: std::pin::Pin<Box<dyn futures::Stream<Item = mu_client::ClientEvent> + Send>>,
    seen: Vec<mu_proto::Event>,
    items: Vec<mu_client::ClientEvent>,
}

impl Session {
    /// Starts the server of `builder` and opens a stream from the first event.
    pub async fn start(builder: ServerBuilder) -> Self {
        Self::on(builder.start().await)
    }

    /// A new stream from the first event on the running `server`.
    pub fn on(server: ServerProcess) -> Self {
        let client = server.client();
        let events = Box::pin(client.events(None));
        Self::with_stream(server, client, events)
    }

    /// A new stream from the first event through `socket`, such as the socket of a relay.
    /// [`Self::client`] still calls `server`.
    pub fn through(server: ServerProcess, socket: &Path) -> Self {
        let client = server.client();
        let events = Box::pin(PortalClient::unix(socket).events(None));
        Self::with_stream(server, client, events)
    }

    fn with_stream(
        server: ServerProcess,
        client: PortalClient,
        events: std::pin::Pin<Box<dyn futures::Stream<Item = mu_client::ClientEvent> + Send>>,
    ) -> Self {
        Self {
            server,
            client,
            events,
            seen: Vec::new(),
            items: Vec::new(),
        }
    }

    /// Reads the stream to the next item of any kind that `check` accepts, not only an event.
    /// Unlike [`Self::until`], it does not look at what the stream gave before.
    pub async fn next_item(
        &mut self,
        what: &str,
        check: impl Fn(&mu_client::ClientEvent) -> bool,
    ) -> mu_client::ClientEvent {
        wait_until(BOUND, what, async {
            loop {
                let item = futures::StreamExt::next(&mut self.events)
                    .await
                    .expect("the stream has no end");
                match &item {
                    mu_client::ClientEvent::Event(event) => self.seen.push(event.clone()),
                    // The stream starts again from its first event.
                    mu_client::ClientEvent::Reset { .. } => self.seen.clear(),
                    _ => {}
                }
                self.items.push(item.clone());
                if check(&item) {
                    return item;
                }
            }
        })
        .await
    }

    /// Every item that the stream gave so far.
    pub fn items(&self) -> &[mu_client::ClientEvent] {
        &self.items
    }

    /// Starts a server with these fake worlds and waits for the greeting of each.
    pub async fn with_worlds(worlds: &[&str]) -> Self {
        let mut session = Self::start(ServerBuilder::new().fake_worlds(worlds)).await;
        for world in worlds {
            session.welcome(world).await;
        }
        session
    }

    /// The world that the server lists under the name `name`.
    pub async fn named(&self, name: &str) -> NamedWorld {
        named(&self.client, name).await
    }

    /// Reads the stream to the first event, from the start, that `check` accepts.
    pub async fn until(
        &mut self,
        what: &str,
        check: impl Fn(&mu_proto::Event) -> bool,
    ) -> mu_proto::Event {
        if let Some(event) = self.seen.iter().find(|event| check(event)) {
            return event.clone();
        }
        let found = self
            .next_item(
                what,
                |item| matches!(item, mu_client::ClientEvent::Event(event) if check(event)),
            )
            .await;
        match found {
            mu_client::ClientEvent::Event(event) => event,
            other => panic!("{other:?} is no event"),
        }
    }

    /// Reads to the game line `text` of `world`.
    pub async fn line(&mut self, world: &str, text: &str) -> mu_proto::Event {
        self.until(&format!("line {text:?} of {world}"), |event| {
            event.world == world
                && event.kind == mu_proto::EventKind::EVENT_KIND_LINE
                && event.text == text
        })
        .await
    }

    /// Reads to the event of `kind` of `world` after the number `after`.
    pub async fn kind(
        &mut self,
        world: &str,
        kind: mu_proto::EventKind,
        after: u64,
    ) -> mu_proto::Event {
        self.until(&format!("{kind:?} of {world} after {after}"), |event| {
            event.world == world && event.kind == kind && event.seq > after
        })
        .await
    }

    /// Reads to the greeting of `world`, which follows its login.
    pub async fn welcome(&mut self, world: &str) -> mu_proto::Event {
        self.line(world, &greeting(world)).await
    }

    /// Every event that the stream gave since its last Reset.
    pub fn seen(&self) -> &[mu_proto::Event] {
        &self.seen
    }

    /// Checks that the stream gives no connect event of `world` after the number `after`
    /// within [`PAST_FIRST_WAIT`].
    pub async fn no_connect_after(&mut self, world: &str, after: u64) {
        let connect = self.kind(world, mu_proto::EventKind::EVENT_KIND_CONNECTED, after);
        let found = tokio::time::timeout(PAST_FIRST_WAIT, connect).await;
        assert!(found.is_err(), "{world} connected again: {:?}", found.ok());
    }
}

/// How the pseudo-terminal answers the startup probe of the client. No answer covers the kitty
/// graphics query, because `vt100` has no kitty graphics.
#[derive(Clone, Copy, Debug)]
pub enum Answers {
    /// DA1 at once, each cursor position from the screen, and mode 2027 as known and reset.
    Default,
    /// The default answers, with mode 2027 as set.
    GraphemeModeSet,
    /// The default answers, with this width for each grapheme that holds a ZWJ.
    ZwjWidth(u16),
    /// No answer to any query.
    None,
    /// The default answers, and a kitty graphics reply before DA1, after the first frame.
    Late,
    /// The answers of [`Self::Late`], with mode 2027 as set.
    LateGraphemeModeSet,
    /// The default answers, and the kitty keyboard flags as 0.
    Kitty,
    /// The answers of [`Self::Late`], and the kitty keyboard flags as 0.
    LateKitty,
    /// The default answers, and the answer of a terminal that knows the notification OSC 99.
    Osc99,
}

impl Answers {
    /// True if the answers go out only after the first frame.
    const fn late(self) -> bool {
        matches!(
            self,
            Self::Late | Self::LateGraphemeModeSet | Self::LateKitty
        )
    }
}

/// The queries of the probe that the pseudo-terminal answers.
const QUERIES: [&[u8]; 5] = [
    b"\x1b[6n",
    b"\x1b[c",
    b"\x1b[?2027$p",
    b"\x1b[?u",
    OSC_99_QUERY,
];

/// The query for the notification OSC 99.
const OSC_99_QUERY: &[u8] = b"\x1b]99;i=mu:p=?;\x1b\\";

// The client draws each frame as one synchronized update, mode 2026. As a terminal with the mode
// does, the pseudo-terminal shows no byte of an update before its end, so a test that waits on
// the screen never reads half a frame.

/// The begin of a synchronized update.
const SYNC_BEGIN: &[u8] = b"\x1b[?2026h";
/// The end of a synchronized update.
const SYNC_END: &[u8] = b"\x1b[?2026l";

/// The length of the part of `bytes` that the screen shows now: all of it, or the part before a
/// synchronized update that has no end in `bytes` yet.
fn shown(bytes: &[u8]) -> usize {
    let last = |needle: &[u8]| {
        bytes
            .windows(needle.len())
            .rposition(|window| window == needle)
    };
    match (last(SYNC_BEGIN), last(SYNC_END)) {
        (Some(begin), end) if end.is_none_or(|end| end < begin) => begin,
        _ => bytes.len(),
    }
}

/// The rows of a 24 by 80 screen that got `reads` from a client, one read each, before the
/// client ended: `shown` is the screen after the last read, and `last` after the end.
pub fn screen_after_reads(reads: &[&[u8]]) -> (Vec<String>, Vec<String>) {
    let mut parser = vt100::Parser::new(
        std::num::NonZeroU16::new(24).unwrap(),
        std::num::NonZeroU16::new(80).unwrap(),
        0,
    );
    let mut answerer = Answerer::new(Answers::None);
    for read in reads {
        answerer.feed(read, &mut parser);
    }
    let shown = parser.screen().rows(0, 80).collect();
    answerer.finish(&mut parser);
    (shown, parser.screen().rows(0, 80).collect())
}

/// Answers the queries in the bytes of the client, from the `vt100` screen at each query.
struct Answerer {
    answers: Answers,
    /// Bytes that the screen does not show yet: the start of a query or of the begin or the end
    /// of an update, which the next read can complete, and a synchronized update with no end yet.
    pending: Vec<u8>,
    /// The late answers, held until the first frame.
    held: Vec<u8>,
    /// True after DA1, the last query of the probe, which erases its row before DA1.
    probed: bool,
}

impl Answerer {
    const fn new(answers: Answers) -> Self {
        Self {
            answers,
            pending: Vec::new(),
            held: Vec::new(),
            probed: false,
        }
    }

    /// Gives each held byte to `parser`, as a terminal shows the rest when the client hangs up.
    fn finish(&mut self, parser: &mut vt100::Parser) {
        parser.process(&self.pending);
        self.pending.clear();
    }

    /// Gives `bytes` to `parser`, and returns the answers to write now.
    fn feed(&mut self, bytes: &[u8], parser: &mut vt100::Parser) -> Vec<u8> {
        self.pending.extend_from_slice(bytes);
        let mut out = Vec::new();
        loop {
            let found = QUERIES
                .iter()
                .filter_map(|query| {
                    let at = self
                        .pending
                        .windows(query.len())
                        .position(|window| window == *query)?;
                    Some((at, *query))
                })
                .min_by_key(|(at, _)| *at);
            let Some((at, query)) = found else {
                break;
            };
            self.probed |= query == b"\x1b[c";
            let end = at + query.len();
            // The client asks its queries before its first frame, so no update is open here.
            parser.process(&self.pending[..end]);
            let answer = self.answer(query, &self.pending[..at], parser.screen());
            self.pending.drain(..end);
            out.extend(answer);
        }
        // An escape near the end can start a query, or the begin or the end of an update, that
        // the next read completes. A query can hold a second escape, so the first escape that fits
        // counts. A whole sequence is no start: the loop above took each whole query, and `shown`
        // reads each whole begin and end.
        let keep = (0..self.pending.len())
            .find(|&at| {
                let tail = &self.pending[at..];
                QUERIES
                    .iter()
                    .chain([&SYNC_BEGIN, &SYNC_END])
                    .any(|sequence| sequence.len() > tail.len() && sequence.starts_with(tail))
            })
            .unwrap_or(self.pending.len());
        let keep = shown(&self.pending[..keep]);
        parser.process(&self.pending[..keep]);
        self.pending.drain(..keep);
        if self.answers.late() {
            self.held.append(&mut out);
            let drawn = self.probed
                && parser
                    .screen()
                    .rows(0, 80)
                    .next()
                    .is_some_and(|top| !top.trim().is_empty());
            if drawn {
                out = std::mem::take(&mut self.held);
            }
        }
        out
    }

    /// The answer to `query`. `before` holds the bytes before the query, for the grapheme of a
    /// cursor position query.
    fn answer(&self, query: &[u8], before: &[u8], screen: &vt100::Screen) -> Vec<u8> {
        if let Answers::None = self.answers {
            return Vec::new();
        }
        match query {
            b"\x1b[6n" => {
                let (row, col) = screen.cursor_position();
                let col = match self.answers {
                    Answers::ZwjWidth(width) if grapheme(before).contains('\u{200D}') => width,
                    _ => col,
                };
                format!("\x1b[{};{}R", row + 1, col + 1).into_bytes()
            }
            b"\x1b[c" if self.answers.late() => b"\x1b_Gi=31;OK\x1b\\\x1b[?62;22c".to_vec(),
            b"\x1b[?u" => match self.answers {
                Answers::Kitty | Answers::LateKitty => b"\x1b[?0u".to_vec(),
                _ => Vec::new(),
            },
            OSC_99_QUERY => match self.answers {
                Answers::Osc99 => b"\x1b]99;i=mu:p=?;p=title,body\x1b\\".to_vec(),
                _ => Vec::new(),
            },
            b"\x1b[c" => b"\x1b[?62;22c".to_vec(),
            _ => {
                let value =
                    if let Answers::GraphemeModeSet | Answers::LateGraphemeModeSet = self.answers {
                        1
                    } else {
                        2
                    };
                format!("\x1b[?2027;{value}$y").into_bytes()
            }
        }
    }
}

/// The grapheme that the probe wrote before a cursor position query: the text after the last
/// erase of the line.
fn grapheme(before: &[u8]) -> String {
    let erase = b"\x1b[2K";
    let start = before
        .windows(erase.len())
        .rposition(|window| window == erase)
        .map_or(0, |at| at + erase.len());
    String::from_utf8_lossy(&before[start..]).into_owned()
}

/// `mu client` in a pseudo-terminal, 80 by 24 unless it starts with another size, with its
/// screen read by `vt100`.
pub struct PtyClient {
    screen: Arc<watch::Sender<vt100::Parser>>,
    /// Every byte that the client wrote, in order.
    output: Arc<watch::Sender<Vec<u8>>>,
    writer: Arc<Mutex<Box<dyn std::io::Write + Send>>>,
    killer: Box<dyn portable_pty::ChildKiller + Send + Sync>,
    exit: Option<tokio::sync::oneshot::Receiver<portable_pty::ExitStatus>>,
    // The pseudo-terminal must stay open while the client runs.
    master: Box<dyn portable_pty::MasterPty + Send>,
    pid: rustix::process::Pid,
    /// The data directory of the client, unless its test names another one.
    _data: TempDir,
}

impl PtyClient {
    /// Starts `mu client` with `--server` and the URL of `socket` in `cwd`, with
    /// [`super::test_env`] and the default answers to the probe.
    pub fn start(socket: &Path, cwd: &Path) -> Self {
        Self::start_with(socket, cwd, Answers::Default)
    }

    /// Starts `mu client` as [`Self::start`] does, with `answers` to the probe.
    pub fn start_with(socket: &Path, cwd: &Path, answers: Answers) -> Self {
        Self::start_sized(socket, cwd, answers, (24, 80))
    }

    /// Starts `mu client` as [`Self::start_with`] does, in a pseudo-terminal of `rows` by
    /// `cols`, with no `LINES` or `COLUMNS` in its environment. The screen that `vt100` reads
    /// stays 80 by 24.
    pub fn start_sized(
        socket: &Path,
        cwd: &Path,
        answers: Answers,
        (rows, cols): (u16, u16),
    ) -> Self {
        Self::spawn(socket, cwd, answers, (rows, cols), &[], &[])
    }

    /// Starts `mu client` as [`Self::start_with`] does, with `args` after the socket, and with
    /// `env` after [`super::test_env`]. A `None` value removes the variable.
    pub fn start_args(
        socket: &Path,
        cwd: &Path,
        answers: Answers,
        args: &[&OsStr],
        env: &[(&str, Option<&OsStr>)],
    ) -> Self {
        Self::spawn(socket, cwd, answers, (24, 80), args, env)
    }

    /// Starts `mu client --server <url>` as [`Self::start_args`] does.
    pub fn start_url(
        url: &str,
        cwd: &Path,
        answers: Answers,
        args: &[&OsStr],
        env: &[(&str, Option<&OsStr>)],
    ) -> Self {
        Self::spawn_url(url, cwd, answers, (24, 80), args, env)
    }

    fn spawn(
        socket: &Path,
        cwd: &Path,
        answers: Answers,
        size: (u16, u16),
        args: &[&OsStr],
        env: &[(&str, Option<&OsStr>)],
    ) -> Self {
        Self::spawn_url(&server_url(socket), cwd, answers, size, args, env)
    }

    fn spawn_url(
        url: &str,
        cwd: &Path,
        answers: Answers,
        (rows, cols): (u16, u16),
        args: &[&OsStr],
        env: &[(&str, Option<&OsStr>)],
    ) -> Self {
        use portable_pty::{CommandBuilder, PtySize, native_pty_system};

        let pair = native_pty_system()
            .openpty(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .unwrap();
        let mut command = CommandBuilder::new(env!("CARGO_BIN_EXE_mu"));
        command.args(["client", "--server", url]);
        command.args(args);
        command.cwd(cwd);
        // No two clients share a file of the drafts, unless `env` names one directory for both.
        let data = private_tempdir();
        let own_data = ("XDG_DATA_HOME".into(), Some(data.path().into()));
        let changes = super::test_env().into_iter().chain([own_data]).chain(
            env.iter()
                .map(|(name, value)| ((*name).into(), value.map(OsStr::to_owned))),
        );
        for (name, value) in changes {
            match value {
                Some(value) => command.env(name, value),
                None => command.env_remove(name),
            }
        }
        command.env("TERM", "xterm-256color");
        command.env_remove("LINES");
        command.env_remove("COLUMNS");
        let child = pair.slave.spawn_command(command).unwrap();
        let killer = child.clone_killer();
        let pid = child.process_id().and_then(|id| i32::try_from(id).ok());
        let pid = pid.and_then(rustix::process::Pid::from_raw).unwrap();
        let screen = Arc::new(
            watch::channel(vt100::Parser::new(
                std::num::NonZeroU16::new(24).unwrap(),
                std::num::NonZeroU16::new(80).unwrap(),
                0,
            ))
            .0,
        );
        let output = Arc::new(watch::channel(Vec::new()).0);
        let mut reader = pair.master.try_clone_reader().unwrap();
        let writer = Arc::new(Mutex::new(pair.master.take_writer().unwrap()));
        let sender = Arc::clone(&screen);
        let bytes = Arc::clone(&output);
        let answer_to = Arc::clone(&writer);
        let reading = std::thread::spawn(move || {
            let mut answerer = Answerer::new(answers);
            let mut buffer = [0_u8; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buffer) {
                bytes.send_modify(|all| all.extend_from_slice(&buffer[..n]));
                // The answers go out before a wait on the screen wakes.
                sender.send_modify(|parser| {
                    let answer = answerer.feed(&buffer[..n], parser);
                    if !answer.is_empty() {
                        let mut out = answer_to.lock().unwrap();
                        out.write_all(&answer).unwrap();
                        out.flush().unwrap();
                    }
                });
            }
            sender.send_modify(|parser| answerer.finish(parser));
        });
        Self {
            screen,
            output,
            writer,
            killer,
            exit: Some(exit_after(child, pair.slave, reading)),
            master: pair.master,
            pid,
            _data: data,
        }
    }

    /// The rows of the screen now.
    pub fn rows(&self) -> Vec<String> {
        self.screen.borrow().screen().rows(0, 80).collect()
    }

    /// The dim flag of each cell of the first row that starts with `text`, one for each char of
    /// `text`.
    pub fn dims(&self, text: &str) -> Vec<bool> {
        self.cells_of(text, vt100::Cell::dim)
    }

    /// The dim flag of each cell of `text`, in the first row whose pane right of the divider `│`
    /// starts with `text` after its status column. A blank cell reads as a space.
    pub fn dims_right_of_the_divider(&self, text: &str) -> Vec<bool> {
        let parser = self.screen.borrow();
        let screen = parser.screen();
        let width = u16::try_from(text.chars().count()).unwrap();
        let (rows, columns) = screen.size();
        let (rows, columns) = (rows.get(), columns.get());
        for row in 0..rows {
            let Some(divider) = (0..columns).find(|&col| {
                screen
                    .cell(row, col)
                    .is_some_and(|cell| cell.contents() == "│")
            }) else {
                continue;
            };
            let cells: Vec<&vt100::Cell> = (divider + 2..divider + 2 + width)
                .filter_map(|col| screen.cell(row, col))
                .collect();
            let shown: String = cells
                .iter()
                .map(|cell| match cell.contents() {
                    "" => " ",
                    contents => contents,
                })
                .collect();
            if shown == text {
                return cells.iter().map(|cell| cell.dim()).collect();
            }
        }
        panic!("no row right of the divider starts with {text:?}");
    }

    /// The foreground color and the bold flag of each cell of the first row that starts with
    /// `text`, one for each char of `text`.
    pub fn looks(&self, text: &str) -> Vec<(vt100::Color, bool)> {
        self.cells_of(text, |cell| (cell.fgcolor(), cell.bold()))
    }

    /// The look of each cell of the first place on the screen that holds `text`, one for each
    /// char of `text`. The rows before it are read first.
    pub fn look_of(&self, text: &str) -> Vec<Look> {
        look_on(self.screen.borrow().screen(), text)
            .unwrap_or_else(|| panic!("no row holds {text:?}"))
    }

    /// Waits until the look of the first place on the screen that holds `text` passes `check`.
    /// A failure prints the screen.
    pub async fn wait_look(&self, what: &str, text: &str, check: impl Fn(&[Look]) -> bool) {
        self.wait_screen(what, |screen| {
            look_on(screen, text).is_some_and(|looks| check(&looks))
        })
        .await;
    }

    /// The text and the look of each cell of row `row`, from 0.
    pub fn row_looks(&self, row: u16) -> Vec<(String, Look)> {
        let parser = self.screen.borrow();
        let screen = parser.screen();
        (0..80)
            .filter_map(|col| screen.cell(row, col))
            .map(|cell| (cell.contents().to_owned(), Look::of(cell)))
            .collect()
    }

    /// `read` of each cell of the first row of an output pane that starts with `text` after its
    /// status column, one for each char of `text`.
    fn cells_of<T>(&self, text: &str, read: impl Fn(&vt100::Cell) -> T) -> Vec<T> {
        let parser = self.screen.borrow();
        let screen = parser.screen();
        let row = screen
            .rows(0, 80)
            .position(|row| super::pane_text(&row).starts_with(text))
            .unwrap_or_else(|| panic!("no row starts with {text:?}"));
        let row = u16::try_from(row).unwrap();
        (1..=u16::try_from(text.chars().count()).unwrap())
            .map(|col| read(screen.cell(row, col).unwrap()))
            .collect()
    }

    /// Every byte that the client wrote so far.
    pub fn output(&self) -> Vec<u8> {
        self.output.borrow().clone()
    }

    /// Waits until the bytes that the client wrote hold `needle`. A failure prints the screen.
    pub async fn wait_output(&self, what: &str, needle: &[u8]) {
        self.wait_bytes(what, |all| find(all, needle).is_some())
            .await;
    }

    /// Waits until `check` holds for the bytes that the client wrote. A failure prints the
    /// screen.
    async fn wait_bytes(&self, what: &str, check: impl Fn(&[u8]) -> bool) {
        self.wait_on(what, &self.output, |all| check(all)).await;
    }

    /// Waits until the value of `channel` passes `check`. A failure prints the screen.
    async fn wait_on<T>(&self, what: &str, channel: &watch::Sender<T>, check: impl Fn(&T) -> bool) {
        let mut receiver = channel.subscribe();
        let note = ScreenNote {
            what,
            screen: &self.screen,
        };
        wait_until(BOUND, note, async {
            receiver.wait_for(check).await.is_ok()
        })
        .await;
    }

    /// Waits until the screen passes `check`. A failure prints the screen.
    pub async fn wait_screen(&self, what: &str, check: impl Fn(&vt100::Screen) -> bool) {
        self.wait_on(what, &self.screen, |parser| check(parser.screen()))
            .await;
    }

    /// The text of the screen now.
    pub fn contents(&self) -> String {
        self.screen.borrow().screen().contents()
    }

    /// Waits until the rows pass `check`. A failure prints the screen.
    pub async fn wait_rows(&self, what: &str, check: impl Fn(&[String]) -> bool) {
        self.wait_screen(what, |screen| {
            check(&screen.rows(0, 80).collect::<Vec<_>>())
        })
        .await;
    }

    /// Waits until a row shows the greeting of `alpha/aria`.
    pub async fn wait_greeting(&self) {
        self.wait_rows("the greeting", |rows| {
            rows.iter().any(|row| row.trim() == greeting("alpha/aria"))
        })
        .await;
    }

    /// Sends lines until the client shows the answer of the fake game and no echo of the line.
    pub async fn wait_no_echo(&mut self) {
        let has = |rows: &[String], text: &str| rows.iter().any(|row| row.contains(text));
        // The echo of a line comes before the answer of the game. The client can still show the
        // echo of a line that it sent before it took new settings.
        let hides = async {
            for count in 1.. {
                self.send(format!("line-{count}\r").as_bytes());
                let answer = format!("You say, \"line-{count}\"");
                self.wait_rows("the answer", |rows| has(rows, &answer))
                    .await;
                if !has(&self.rows(), &format!("> line-{count}")) {
                    break;
                }
            }
        };
        wait_until(BOUND, "a line with no echo", hides).await;
    }

    /// Waits until the top row passes `check`.
    pub async fn wait_top(&self, what: &str, check: impl Fn(&str) -> bool) {
        self.wait_rows(what, |rows| rows.first().is_some_and(|top| check(top)))
            .await;
    }

    /// Types `bytes` into the terminal.
    pub fn send(&mut self, bytes: &[u8]) {
        let mut writer = self.writer.lock().unwrap();
        writer.write_all(bytes).unwrap();
        writer.flush().unwrap();
    }

    /// Sets the size of the terminal of the client to `cols` by 24.
    pub fn resize(&self, cols: u16) {
        self.master
            .resize(portable_pty::PtySize {
                rows: 24,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .unwrap();
    }

    /// Sends the signal SIGKILL to the client.
    pub fn kill(&self) {
        rustix::process::kill_process(self.pid, rustix::process::Signal::KILL).unwrap();
    }

    /// Waits up to `bound` for the exit of the client. None means that it still runs. After the
    /// exit, the output and the screen are whole.
    pub async fn exit_within(&mut self, bound: Duration) -> Option<portable_pty::ExitStatus> {
        let exit = self.exit.as_mut()?;
        match tokio::time::timeout(bound, exit).await {
            Ok(status) => {
                self.exit = None;
                status.ok()
            }
            Err(_elapsed) => None,
        }
    }

    /// Waits until the client asks whether the user wants to leave, in a box or in one row.
    pub async fn wait_question(&self) {
        self.wait_rows("the question of a quit", asks_to_leave)
            .await;
    }

    /// Presses Ctrl+C, and Enter after the question of the quit shows. Then waits for the end of
    /// the client with the status 0.
    pub async fn quit(&mut self) {
        self.send(b"\x03");
        self.wait_question().await;
        self.send(b"\r");
        self.ends_well().await;
    }

    /// Waits for the end of the client with the status 0.
    pub async fn ends_well(&mut self) {
        let status = self.exit_within(BOUND).await.expect("the client exits");
        assert!(status.success(), "{status:?}");
    }
}

/// Whether `rows` show the question of a quit, in its box or in its short form.
pub fn asks_to_leave(rows: &[String]) -> bool {
    rows.iter()
        .any(|row| row.contains("leave the client?") || row.contains("leave? enter yes, esc no"))
}

/// The exit status of `child`, after `reading` read the terminal of `child` to its end. So a
/// test that saw the exit reads all the output, and the whole screen.
///
/// `terminal` is the end of the pseudo-terminal that `child` writes to, and it stays open until
/// `child` ended. With no other holder of that end, macOS drops the output that nobody read soon
/// after `child` exits. With the end held, `child` stays in its exit until the output is read.
fn exit_after(
    mut child: Box<dyn portable_pty::Child + Send + Sync>,
    terminal: Box<dyn portable_pty::SlavePty + Send>,
    reading: std::thread::JoinHandle<()>,
) -> tokio::sync::oneshot::Receiver<portable_pty::ExitStatus> {
    let (exited, exit) = tokio::sync::oneshot::channel();
    std::thread::spawn(move || {
        if let Ok(status) = child.wait() {
            // On Linux the reader gets the end of the output only after each holder closed it.
            drop(terminal);
            reading
                .join()
                .expect("the reader of the terminal does not panic");
            let _ = exited.send(status);
        }
    });
    exit
}

/// The place of the first `needle` in `all`.
fn find(all: &[u8], needle: &[u8]) -> Option<usize> {
    all.windows(needle.len())
        .position(|window| window == needle)
}

/// The name of a wait on the screen. It shows the screen as it is when the wait fails.
struct ScreenNote<'a> {
    what: &'a str,
    screen: &'a watch::Sender<vt100::Parser>,
}

impl Display for ScreenNote<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let contents = self.screen.borrow().screen().contents();
        write!(f, "{}; the screen is:\n{contents}", self.what)
    }
}

impl Drop for PtyClient {
    fn drop(&mut self) {
        // A client that exited already is not an error here.
        let _ = self.killer.kill();
    }
}

/// The colors and the attributes of one cell of the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    /// The foreground color.
    pub fg: vt100::Color,
    /// The background color.
    pub bg: vt100::Color,
    /// Bold.
    pub bold: bool,
    /// Italic.
    pub italic: bool,
    /// Underlined.
    pub underline: bool,
}

impl Look {
    /// The look of `cell`.
    pub fn of(cell: &vt100::Cell) -> Self {
        Self {
            fg: cell.fgcolor(),
            bg: cell.bgcolor(),
            bold: cell.bold(),
            italic: cell.italic(),
            underline: cell.underline(),
        }
    }
}

/// The look of each cell of the first place on `screen` that holds `text`, one for each char of
/// `text`, or none if no row holds it.
fn look_on(screen: &vt100::Screen, text: &str) -> Option<Vec<Look>> {
    let (row, col) = screen.rows(0, 80).enumerate().find_map(|(row, line)| {
        line.find(text)
            .map(|byte| (row, line[..byte].chars().count()))
    })?;
    let row = u16::try_from(row).ok()?;
    let col = u16::try_from(col).ok()?;
    (0..u16::try_from(text.chars().count()).ok()?)
        .map(|each| screen.cell(row, col + each).map(Look::of))
        .collect()
}

/// A verb of `mu`, or a shell script that runs one, in a pseudo-terminal that is its controlling
/// terminal, as a person runs it.
pub struct PtyVerb {
    output: Arc<watch::Sender<Vec<u8>>>,
    writer: Box<dyn std::io::Write + Send>,
    exit: Option<tokio::sync::oneshot::Receiver<portable_pty::ExitStatus>>,
    tty: PathBuf,
    // The pseudo-terminal must stay open while the verb runs.
    _master: Box<dyn portable_pty::MasterPty + Send>,
}

impl PtyVerb {
    /// Starts `mu <args>` with [`super::test_env`].
    pub fn start(args: &[&str]) -> Self {
        Self::start_sized(args, &[], (24, 80))
    }

    /// Starts `mu <args>` with [`super::test_env`] and then `env`, in a pseudo-terminal of
    /// `rows` by `cols`.
    pub fn start_sized(args: &[&str], env: &[(&str, Option<&str>)], size: (u16, u16)) -> Self {
        Self::start_program(env!("CARGO_BIN_EXE_mu"), args, env, size)
    }

    /// Starts the shell script `script` with [`super::test_env`], for a verb whose streams are
    /// not all the terminal. `$0` of the script is the `mu` binary, and `$1` is the first of
    /// `args`.
    pub fn start_shell(script: &str, args: &[&str]) -> Self {
        let start = ["-c", script, env!("CARGO_BIN_EXE_mu")];
        Self::start_program("sh", &[start.as_slice(), args].concat(), &[], (24, 80))
    }

    fn start_program(
        program: &str,
        args: &[&str],
        env: &[(&str, Option<&str>)],
        (rows, cols): (u16, u16),
    ) -> Self {
        use portable_pty::{CommandBuilder, PtySize, native_pty_system};

        let pair = native_pty_system()
            .openpty(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .unwrap();
        let mut command = CommandBuilder::new(program);
        command.args(args);
        let changes = super::test_env().into_iter().chain(
            env.iter()
                .map(|(name, value)| ((*name).into(), value.map(OsString::from))),
        );
        for (name, value) in changes {
            match value {
                Some(value) => command.env(name, value),
                None => command.env_remove(name),
            }
        }
        let child = pair.slave.spawn_command(command).unwrap();
        let output = Arc::new(watch::channel(Vec::new()).0);
        let mut reader = pair.master.try_clone_reader().unwrap();
        let bytes = Arc::clone(&output);
        let reading = std::thread::spawn(move || {
            let mut buffer = [0_u8; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buffer) {
                bytes.send_modify(|all| all.extend_from_slice(&buffer[..n]));
            }
        });
        Self {
            output,
            writer: pair.master.take_writer().unwrap(),
            exit: Some(exit_after(child, pair.slave, reading)),
            tty: pair
                .master
                .tty_name()
                .expect("the pseudo-terminal has a name"),
            _master: pair.master,
        }
    }

    /// Every byte that the terminal got so far: each stream of the verb that is the terminal, and
    /// the typed text while the echo is on.
    pub fn output(&self) -> Vec<u8> {
        self.output.borrow().clone()
    }

    /// Waits until the terminal shows `text`.
    pub async fn wait_text(&self, text: &str) {
        let mut receiver = self.output.subscribe();
        let needle = text.as_bytes();
        wait_until(BOUND, format!("the text {text:?}"), async {
            receiver
                .wait_for(|all| all.windows(needle.len()).any(|window| window == needle))
                .await
                .is_ok()
        })
        .await;
    }

    /// Waits until the terminal shows `prompt`, and then until the verb has turned off the
    /// echo, so that a typed line cannot show.
    async fn wait_prompt(&self, prompt: &str) {
        self.wait_text(prompt).await;
        let tty = rustix::fs::open(
            &self.tty,
            rustix::fs::OFlags::RDONLY | rustix::fs::OFlags::NOCTTY,
            rustix::fs::Mode::empty(),
        )
        .unwrap();
        wait_until(BOUND, "the echo of the terminal is off", async {
            while rustix::termios::tcgetattr(&tty)
                .unwrap()
                .local_modes
                .contains(rustix::termios::LocalModes::ECHO)
            {
                tokio::task::yield_now().await;
            }
        })
        .await;
    }

    /// Types `text` and a line end, after the output shows `prompt` and the echo is off.
    pub async fn answer(&mut self, prompt: &str, text: &str) {
        self.wait_prompt(prompt).await;
        self.type_text(&format!("{text}\n"));
    }

    /// Types `text` at once, with no wait for a prompt. If the echo is on, [`Self::output`] gets
    /// it too.
    pub fn type_text(&mut self, text: &str) {
        self.writer.write_all(text.as_bytes()).unwrap();
        self.writer.flush().unwrap();
    }

    /// The exit code of the verb. [`Self::output`] then holds all that the terminal got.
    pub async fn exit_code(&mut self) -> u32 {
        let exit = self.exit.take().expect("the verb has not been waited for");
        wait_until(BOUND, "the exit of the verb", exit)
            .await
            .expect("the verb exits")
            .exit_code()
    }
}
