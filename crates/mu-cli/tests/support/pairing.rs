//! A server that devices pair with, the devices of a test, and the two verbs of a pairing.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};
use std::sync::Arc;

use mu_client::PortalClient;
use mu_config::DeviceName;
use mu_identity::key::{KeyHash, PrivateKey};
use mu_identity::link::START;
use mu_identity::relays::{Reach, RelayChoice};
use mu_remote::store::{JoinedServer, PairingFile};
use mu_remote::transport::RemoteTransport;
use mu_server::devices::store::DeviceFile;
use tempfile::TempDir;
use tokio::io::{
    AsyncBufReadExt as _, AsyncRead, AsyncReadExt as _, AsyncWriteExt as _, BufReader,
};
use tokio::sync::watch;

use super::process::{
    Answers, BOUND, PtyClient, ServerBuilder, ServerProcess, private_tempdir, server_url,
    wait_until,
};
use super::{
    ConfigDir, apply_env, apply_test_env, host_device, mode, mu_async, reload, stderr, stdout,
    succeeded,
};

/// A `server.toml` with no relay, so that no test leaves the machine.
pub const NO_RELAYS: &str = "[iroh]\nrelays = []\n";

/// The configuration directory of a server of [`host`] in the directory `dir`.
pub fn config_in(dir: &Path) -> ConfigDir {
    ConfigDir::at(dir, "conf")
}

/// A server with `text` as its `server.toml`, and with the journal `j.db` in its own directory.
pub fn host_with(text: &str) -> ServerBuilder {
    on_host_dir(ServerBuilder::new(), text)
}

/// A server of [`host_with`] with [`NO_RELAYS`].
pub fn host() -> ServerBuilder {
    host_with(NO_RELAYS)
}

/// A server of [`host`] whose host is the device `desk`.
pub fn desk() -> ServerBuilder {
    let builder = host();
    host_device(&builder.dir().join("j.db"), "desk");
    builder
}

/// `builder` with the journal and the configuration in its own directory. Its links hold the name
/// `test-host`, unless the directory has a device file already.
pub fn on_host_dir(builder: ServerBuilder, text: &str) -> ServerBuilder {
    let dir = builder.dir().to_owned();
    let devices = dir.join("j.db.devices");
    if !devices.exists() {
        let file = DeviceFile::open_or_create(&devices).unwrap();
        file.set_name(&DeviceName::new("test-host").unwrap())
            .unwrap();
    }
    let config = config_in(&dir).file("server.toml", text);
    builder.arg("--config").arg(config.path()).journal_in(&dir)
}

/// The file with the devices of a server of [`host`].
pub fn device_file(server: &ServerProcess) -> PathBuf {
    server.dir().path().join("j.db.devices")
}

/// Runs `mu <args> --server <url of server>` to its exit.
pub async fn on(server: &ServerProcess, args: &[&str]) -> Output {
    let url = format!("{}?connect_wait=20", server_url(server.socket()));
    mu_async(&[args, &["--server", &url]].concat(), &[]).await
}

/// The stdout of `mu device list` on `server`.
pub async fn devices(server: &ServerProcess) -> String {
    let output = on(server, &["device", "list"]).await;
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    stdout(&output)
}

/// The path of the settings of the device `name` of `server`, from the configuration directory.
pub async fn settings_of(server: &ServerProcess, name: &str) -> String {
    let devices = server.client().list_devices().await.unwrap();
    let device = devices.iter().find(|device| device.name == name);
    format!("clients/devices/{}.toml", device.expect("a device").id)
}

/// Writes `text` as the settings of the device `name` of `server`, which then reloads them. Gives
/// the path of the file.
pub async fn give_settings(server: &ServerProcess, name: &str, text: &str) -> PathBuf {
    let file = settings_of(server, name).await;
    let config = config_in(server.dir().path()).file(&file, text);
    succeeded(&reload(server.socket()).await);
    config.path().join(file)
}

/// The entries of `mu device list --json` on `server`.
pub async fn entries(server: &ServerProcess) -> Vec<serde_json::Value> {
    let output = on(server, &["device", "list", "--json"]).await;
    succeeded(&output);
    serde_json::from_str(&stdout(&output)).unwrap()
}

/// The value of the line `iroh:` of `mu server status` on `server`.
pub async fn iroh_of(server: &ServerProcess) -> String {
    let text = stdout(&on(server, &["server", "status"]).await);
    let line = text.lines().find_map(|line| line.strip_prefix("iroh:"));
    line.expect("a line of iroh").trim().to_owned()
}

/// Waits until `mu server status` on `server` has `value` in the line `iroh:`.
pub async fn iroh_becomes(server: &ServerProcess, value: &str) {
    wait_until(BOUND, format_args!("iroh: {value}"), async {
        while iroh_of(server).await != value {}
    })
    .await;
}

/// Another machine: a data directory and a runtime directory of its own.
pub struct Device {
    /// The data directory.
    pub data: TempDir,
    /// The runtime directory.
    pub run: TempDir,
}

impl Device {
    /// A device that joined no server.
    pub fn new() -> Self {
        Self {
            data: private_tempdir(),
            run: private_tempdir(),
        }
    }

    /// A device that joined a server with each of `names`, and none of them runs.
    pub fn joined(names: &[&str]) -> Self {
        let device = Self::new();
        let file = PairingFile::open_or_create(&device.file()).unwrap();
        for name in names {
            let key = PrivateKey::generate().unwrap().public().hash();
            file.put(&nowhere(name, key)).unwrap();
        }
        device
    }

    /// The path of the pairing file.
    pub fn file(&self) -> PathBuf {
        self.data.path().join("mu/pairing.db")
    }

    /// The environment of the device.
    pub fn env(&self) -> [(&str, Option<&str>); 2] {
        [
            ("XDG_DATA_HOME", self.data.path().to_str()),
            ("XDG_RUNTIME_DIR", self.run.path().to_str()),
        ]
    }

    /// Runs `mu <args>` on the device to its exit.
    pub async fn mu(&self, args: &[&str]) -> Output {
        self.mu_env(args, &[]).await
    }

    /// Runs `mu <args>` on the device to its exit, with `more` in its environment.
    pub async fn mu_env(&self, args: &[&str], more: &[(&str, Option<&str>)]) -> Output {
        let env = [&self.env(), more].concat();
        let run = mu_async(args, &env);
        wait_until(BOUND, format_args!("exit of mu {args:?}"), run).await
    }

    /// The servers in the pairing file.
    pub fn servers(&self) -> Vec<JoinedServer> {
        PairingFile::open(&self.file())
            .unwrap()
            .map_or_else(Vec::new, |file| file.servers().unwrap())
    }

    /// The names of the servers in the pairing file.
    pub fn server_names(&self) -> Vec<String> {
        let servers = self.servers();
        servers.iter().map(|each| each.name.to_string()).collect()
    }

    /// A client of the first joined server, over iroh.
    pub fn client(&self) -> PortalClient {
        let file = PairingFile::open(&self.file()).unwrap().unwrap();
        let server = self.servers().remove(0);
        PortalClient::over(RemoteTransport::new(&file, server, BOUND).unwrap())
    }
}

/// A joined server with the name `name` and the key `key`, at an address where nothing runs.
pub fn nowhere(name: &str, key: KeyHash) -> JoinedServer {
    let endpoint = "bc310f7ca4385653047807ca8832c84800b43189bfd81418c49643fd11eec930";
    JoinedServer {
        name: DeviceName::new(name).unwrap(),
        key,
        reach: Reach {
            endpoint: endpoint.parse().unwrap(),
            choice: RelayChoice::Named,
            relays: Vec::new(),
            addresses: vec!["127.0.0.1:9".parse().unwrap()],
        },
    }
}

/// The lines of one stream, and whether it closed.
type Lines = Arc<watch::Sender<(Vec<String>, bool)>>;

fn lines_of(stream: impl AsyncRead + Send + Unpin + 'static) -> Lines {
    let lines = Lines::default();
    let sender = Arc::clone(&lines);
    tokio::spawn(async move {
        let mut reader = BufReader::new(stream).lines();
        while let Ok(Some(line)) = reader.next_line().await {
            sender.send_modify(|(lines, _)| lines.push(line));
        }
        sender.send_modify(|(_, closed)| *closed = true);
    });
    lines
}

/// The first line that holds `text`, or a failed test.
async fn line_with(lines: &Lines, text: &str) -> String {
    let mut receiver = lines.subscribe();
    let find = |lines: &[String]| lines.iter().find(|line| line.contains(text)).cloned();
    let found = wait_until(
        BOUND,
        format_args!("line with {text:?}"),
        receiver.wait_for(|(lines, closed)| *closed || find(lines).is_some()),
    )
    .await
    .unwrap();
    find(&found.0).unwrap_or_else(|| panic!("no line with {text:?}: {:?}", found.0))
}

/// A running verb with a pipe on each stream.
pub struct Verb {
    child: tokio::process::Child,
    stdin: Option<tokio::process::ChildStdin>,
    out: Lines,
    err: Lines,
}

impl Verb {
    /// Starts `mu <args>` with the environment of the tests, and then `env`.
    pub fn start(args: &[&str], env: &[(&str, Option<&str>)]) -> Self {
        let mut command = tokio::process::Command::new(env!("CARGO_BIN_EXE_mu"));
        command.args(args);
        apply_test_env(command.as_std_mut());
        apply_env::<_, &OsStr>(
            command.as_std_mut(),
            &env.iter()
                .map(|(name, value)| (*name, value.map(OsStr::new)))
                .collect::<Vec<_>>(),
        );
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        Self {
            stdin: child.stdin.take(),
            out: lines_of(child.stdout.take().unwrap()),
            err: lines_of(child.stderr.take().unwrap()),
            child,
        }
    }

    /// Writes `line` and a line end to stdin.
    pub async fn answer(&mut self, line: &str) {
        let stdin = self.stdin.as_mut().expect("stdin is open");
        stdin
            .write_all(format!("{line}\n").as_bytes())
            .await
            .unwrap();
    }

    /// Ends stdin.
    pub fn end_stdin(&mut self) {
        self.stdin = None;
    }

    /// Waits for the first line of stdout that holds `text`.
    pub async fn out(&self, text: &str) -> String {
        line_with(&self.out, text).await
    }

    /// Waits for the first line of stderr that holds `text`.
    pub async fn err(&self, text: &str) -> String {
        line_with(&self.err, text).await
    }

    /// The lines of stdout so far.
    pub fn out_lines(&self) -> Vec<String> {
        self.out.borrow().0.clone()
    }

    /// The lines of stderr so far.
    pub fn err_lines(&self) -> Vec<String> {
        self.err.borrow().0.clone()
    }

    /// Sends `signal`.
    pub fn signal(&self, signal: rustix::process::Signal) {
        let id = self.child.id().expect("the verb runs");
        let id = rustix::process::Pid::from_raw(id.try_into().unwrap()).unwrap();
        rustix::process::kill_process(id, signal).unwrap();
    }

    /// Waits for the exit. Gives the exit code, or none after a signal, and the whole stderr.
    pub async fn exit(&mut self) -> (Option<i32>, String) {
        let status = wait_until(BOUND, "exit of the verb", self.child.wait()).await;
        for lines in [&self.out, &self.err] {
            let mut receiver = lines.subscribe();
            let closed = receiver.wait_for(|(_, closed)| *closed);
            wait_until(BOUND, "end of the streams", closed)
                .await
                .unwrap();
        }
        let text = self.err.borrow().0.join("\n");
        (status.unwrap().code(), text)
    }

    /// Waits for the exit, and asserts the status 0.
    pub async fn succeeds(&mut self) {
        let (code, text) = self.exit().await;
        assert_eq!(code, Some(0), "{text}");
    }

    /// Waits for the exit, asserts the status 1, and gives the whole stderr.
    pub async fn fails(&mut self) -> String {
        let (code, text) = self.exit().await;
        assert_eq!(code, Some(1), "{text}");
        text
    }
}

/// Runs `mu <verb> <args>` on `server`, which asks a question. It runs `mu <verb>` with each of
/// `renames` while the question waits, and then answers with a yes.
pub async fn yes_after(server: &ServerProcess, verb: &str, args: &[&str], renames: &[[&str; 3]]) {
    let url = server_url(server.socket());
    let args = [&[verb], args, &["--server", &url]].concat();
    let mut asking = tokio::process::Command::from(super::mu_command(&args, &[]))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    // No line end follows the question.
    let mut asked = Vec::new();
    let mut error = asking.stderr.take().unwrap();
    let question = async {
        while !asked.ends_with(b"[y/N] ") {
            asked.push(error.read_u8().await.unwrap());
        }
    };
    wait_until(BOUND, "the question", question).await;
    for rename in renames {
        succeeded(&on(server, &[&[verb], &rename[..]].concat()).await);
    }
    let mut answer = asking.stdin.take().unwrap();
    answer.write_all(b"y\n").await.unwrap();
    let status = wait_until(BOUND, "the end of the verb", asking.wait()).await;
    assert_eq!(status.unwrap().code(), Some(0));
}

/// Starts `mu pair <args>` on `server`, and gives it with its link.
pub async fn open_pairing(server: &ServerProcess, args: &[&str]) -> (Verb, String) {
    let url = server_url(server.socket());
    let verb = Verb::start(&[&["pair", "--server", &url], args].concat(), &[]);
    let link = verb.out(START).await;
    (verb, link)
}

/// Starts `mu join <args>` on `device`, and gives it `link`. With no name in `args`, the name of
/// the device is `test-device`.
pub async fn join(device: &Device, link: &str, args: &[&str]) -> Verb {
    let name: &[&str] = if args.contains(&"--device") {
        &[]
    } else {
        &["--device", "test-device"]
    };
    let mut verb = Verb::start(&[&["join"], args, name].concat(), &device.env());
    verb.answer(link).await;
    verb
}

/// The six digits in `line`.
pub fn digits(line: &str) -> String {
    let code = line
        .split(|each: char| !each.is_ascii_digit())
        .find(|part| part.len() == 6);
    code.unwrap_or_else(|| panic!("no code: {line}")).to_owned()
}

/// Waits until both verbs show the code, asserts that it is the same, and answers `y` on the
/// host. Both verbs then end with the status 0.
pub async fn agree(pair: &mut Verb, join: &mut Verb) {
    let there = digits(&join.err("the code is").await);
    let here = digits(&pair.err("its code must be").await);
    assert_eq!(here, there);
    pair.answer("y").await;
    pair.succeeds().await;
    join.succeeds().await;
}

/// Pairs `device` with `server`: the device gets the name `name`, the server the name `desk`,
/// and `mu pair` the arguments `args`.
pub async fn paired_with(server: &ServerProcess, device: &Device, name: &str, args: &[&str]) {
    let (mut pair, link) = open_pairing(server, &[&["--device", "desk"], args].concat()).await;
    let mut join = join(device, &link, &["--device", name]).await;
    agree(&mut pair, &mut join).await;
}

/// A server of [`host`], and a device `laptop` that joined it as `desk`.
pub async fn joined_host(args: &[&str]) -> (ServerProcess, Device) {
    let server = host().start().await;
    let device = Device::new();
    paired_with(&server, &device, "laptop", args).await;
    (server, device)
}

/// A server of [`desk`], and a device `laptop` that joined it as `desk`.
pub async fn desk_and_laptop(args: &[&str]) -> (ServerProcess, Device) {
    let server = desk().start().await;
    let device = Device::new();
    paired_with(&server, &device, "laptop", args).await;
    (server, device)
}

/// `mu client` on `device`, after it showed the greeting of the world.
pub async fn client_on(device: &Device) -> PtyClient {
    let env = device
        .env()
        .map(|(name, value)| (name, value.map(OsStr::new)));
    let cwd = device.data.path();
    let client = PtyClient::start_url("mu://desk", cwd, Answers::Default, &[], &env);
    client.wait_greeting().await;
    client
}

/// Asserts that `path` has the mode `expected`.
#[track_caller]
pub fn has_mode(path: &Path, expected: u32) {
    assert_eq!(mode(path), expected, "{}", path.display());
}
