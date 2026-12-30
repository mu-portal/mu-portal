//! Helpers that the integration tests share.

#![allow(dead_code, reason = "each test binary uses a part of this module")]

use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::Arc;

use mu_client::{ClientError, NamedWorld, PortalClient, SendAnswer, Sends};
use mu_config::Kind;
use mu_fake_server::{Listening, Script, ScriptedGame};
use mu_model::{Change, Core, Listener, Setup};
use tempfile::TempDir;
use tokio::sync::mpsc;

pub mod old_journal;
pub mod pairing;
pub mod presence;
pub mod process;

/// The stdout line of `mu config reload` for a swap of the scripts of `world`.
pub fn applied_line(world: &str) -> String {
    format!("{world}: {}", mu_core::SCRIPTS_APPLIED)
}

/// A send of one text, with a queue of its own, for a test that needs no order of the sends.
pub trait SendText {
    /// Sends `text` to `world`, which the server lists. Gives the number of its event, or none
    /// if a hook gagged it.
    fn send_text(
        &self,
        world: &str,
        text: &str,
    ) -> impl Future<Output = Result<Option<u64>, ClientError>>;
}

impl SendText for PortalClient {
    async fn send_text(&self, world: &str, text: &str) -> Result<Option<u64>, ClientError> {
        send_to(self, &process::named(self, world).await, text).await
    }
}

/// Sends `text` to `world` with a queue of its own, also for a world that the server does not
/// list. Gives the number of its event, or none if a hook gagged it.
pub async fn send_to(
    client: &PortalClient,
    world: &NamedWorld,
    text: &str,
) -> Result<Option<u64>, ClientError> {
    let send = Sends::new()
        .add(world, [text.to_owned()])
        .expect("a new queue releases its first send");
    match client.send(&send).await {
        SendAnswer::Taken(seq) => Ok(seq),
        SendAnswer::Refused(error) => Err(error),
    }
}

/// A listener that gives each change to a channel.
struct Heard(mpsc::UnboundedSender<Change>);

impl Listener for Heard {
    fn changed(&self, change: Change) {
        let _ = self.0.send(change);
    }
}

/// A core with the world `alpha/aria` whose driver uses `client`, and the changes that its
/// listener gets. The world starts with the id of [`process::unlisted`], until the server gives
/// its id.
pub fn driven(client: PortalClient) -> (Core, mpsc::UnboundedReceiver<Change>) {
    let (core, port) = mu_model::core(Setup {
        worlds: Some(vec![process::unlisted("alpha/aria")]),
        ..Setup::new(Kind::Tui, "laptop".to_owned())
    });
    let (sender, receiver) = mpsc::unbounded_channel();
    tokio::spawn(mu_model::drive(port, client, Arc::new(Heard(sender))));
    (core, receiver)
}

/// The root of the repository.
pub fn repo_root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

/// The device of each `mu` that a test starts, unless the test sets another.
pub const TEST_DEVICE: &str = "test-device";

/// The variable that ties a server to the process whose end stops it.
pub const STOP_WITH_PID: &str = "MU_STOP_WITH_PID";

/// The changes to the environment of each `mu` that a test starts, in the shape
/// `(name, Some(value))` to set a variable and `(name, None)` to remove one. They remove
/// `MU_SOCKET` and `MU_SERVER`, set `MU_DEVICE` to [`TEST_DEVICE`] and point `MU_CONFIG` at an
/// empty directory, so that the socket, the server, the device and the configuration of the
/// developer never reach a test, and the host name of the machine is never the device. They also
/// remove each variable whose name starts with `OTEL_`, so that the telemetry of the developer
/// never reaches a test, and `COLORTERM`, so that each test of 24-bit colors sets it. They point
/// `XDG_CACHE_HOME` and `XDG_DATA_HOME` at directories of the tests. They set
/// [`STOP_WITH_PID`] to the id of the test process, so that each server stops when the test ends.
pub fn test_env() -> Vec<(OsString, Option<OsString>)> {
    let mut changes: Vec<(OsString, Option<OsString>)> = vec![
        ("MU_SOCKET".into(), None),
        ("MU_SERVER".into(), None),
        ("COLORTERM".into(), None),
        // No test writes to the journal of the developer. A test of the journal file names
        // its own file.
        ("MU_JOURNAL_FILE".into(), None),
        ("MU_JOURNAL_KIND".into(), Some("memory".into())),
        // A test that removes the kind, and names no file, gets the default file under this
        // directory. `mu migrate --apply` and `mu doctor --fix` write to that file.
        (
            "XDG_DATA_HOME".into(),
            Some(empty_data_dir().into_os_string()),
        ),
        ("MU_DEVICE".into(), Some(TEST_DEVICE.into())),
        // A test that writes a script and then reloads never races a pass of the watcher. The
        // tests of the watcher turn it on.
        ("MU_SCRIPT_WATCH".into(), Some("off".into())),
        // No test reads or writes the Keychain of the developer.
        ("MU_KEYCHAIN".into(), Some("memory".into())),
        // No server of a test takes a packet of the network, so no firewall asks the developer
        // about a test program.
        ("MU_IROH_SOCKETS".into(), Some("loopback".into())),
        (
            "MU_CONFIG".into(),
            Some(empty_config_dir().into_os_string()),
        ),
        // No test reads or writes the pictures of the developer.
        ("XDG_CACHE_HOME".into(), Some(cache_dir().into_os_string())),
        // Each server that a test starts, also through a client or `mu server start`, stops
        // when the test process ends, also when the test runner kills it.
        (
            STOP_WITH_PID.into(),
            Some(std::process::id().to_string().into()),
        ),
    ];
    changes.extend(
        std::env::vars_os()
            .map(|(name, _)| name)
            .filter(|name| name.as_encoded_bytes().starts_with(b"OTEL_"))
            .map(|name| (name, None)),
    );
    changes
}

/// A directory under the temporary directory of the target, for `XDG_CACHE_HOME`.
fn cache_dir() -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cache");
    fs::create_dir_all(&dir).expect("the cache directory is created");
    dir
}

/// An empty directory under the temporary directory of the target, for `MU_CONFIG`.
pub fn empty_config_dir() -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("empty-config");
    fs::create_dir_all(&dir).expect("the empty configuration directory is created");
    dir
}

/// The data directory of [`test_env`]. A test that makes a journal at the default path sets an
/// `XDG_DATA_HOME` of its own, so this directory stays empty.
fn empty_data_dir() -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("empty-data");
    fs::create_dir_all(&dir).expect("the empty data directory is created");
    dir
}

/// Runs the built binary with `args` to its exit.
pub fn mu(args: &[&str]) -> Output {
    mu_with(args, &[])
}

/// Runs the built binary with `args` to its exit, with [`test_env`], then `env`.
pub fn mu_with(args: &[&str], env: &[(&str, Option<&str>)]) -> Output {
    mu_command(args, env).output().expect("the mu binary runs")
}

/// The built binary with `args`, with [`test_env`], then `env`. Each `(name, Some(value))`
/// sets a variable and each `(name, None)` removes one.
pub fn mu_command(args: &[&str], env: &[(&str, Option<&str>)]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mu"));
    command.args(args);
    apply_test_env(&mut command);
    apply_env(&mut command, env);
    command
}

/// Runs the built binary as [`mu_command`] makes it, with stdin of exactly `input`.
pub fn mu_stdin(args: &[&str], env: &[(&str, Option<&str>)], input: &[u8]) -> Output {
    use std::io::Write as _;
    use std::process::Stdio;
    let mut command = mu_command(args, env);
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().expect("mu starts");
    let mut stdin = child.stdin.take().expect("stdin");
    took_stdin(stdin.write_all(input));
    drop(stdin);
    child.wait_with_output().expect("mu ends")
}

/// As [`mu_stdin`], for a test that must not block its runtime.
pub async fn output_with_stdin(command: Command, input: &[u8]) -> Output {
    use std::process::Stdio;
    use tokio::io::AsyncWriteExt as _;
    let mut command = tokio::process::Command::from(command);
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().expect("mu starts");
    let mut stdin = child.stdin.take().expect("stdin");
    took_stdin(stdin.write_all(input).await);
    drop(stdin);
    child.wait_with_output().await.expect("mu ends")
}

/// A command can end before it reads its stdin, and the write then finds a broken pipe. The
/// caller judges the command by its output, so only another error fails here.
fn took_stdin(written: std::io::Result<()>) {
    if let Err(error) = written {
        assert_eq!(
            error.kind(),
            std::io::ErrorKind::BrokenPipe,
            "stdin takes the input: {error}"
        );
    }
}

/// Applies [`test_env`] to `command`.
pub fn apply_test_env(command: &mut Command) {
    apply_env(command, &test_env());
}

/// Applies `changes` to the environment of `command`: `(name, Some(value))` sets a variable
/// and `(name, None)` removes one.
pub fn apply_env<K: AsRef<OsStr>, V: AsRef<OsStr>>(
    command: &mut Command,
    changes: &[(K, Option<V>)],
) {
    for (name, value) in changes {
        match value {
            Some(value) => command.env(name, value),
            None => command.env_remove(name),
        };
    }
}

/// Runs the built binary with `args` to its exit on the runtime of the test, with
/// [`test_env`], then `env`.
pub async fn mu_async(args: &[&str], env: &[(&str, Option<&str>)]) -> Output {
    let mut command = tokio::process::Command::new(env!("CARGO_BIN_EXE_mu"));
    command.args(args);
    apply_test_env(command.as_std_mut());
    apply_env(command.as_std_mut(), env);
    command.output().await.expect("the mu binary runs")
}

/// Runs `mu config reload` on the server of `socket`.
pub async fn reload(socket: &Path) -> Output {
    let url = process::server_url(socket);
    mu_async(&["config", "reload", "--server", &url], &[]).await
}

/// The stdout lines of `mu config reload` on the server of `socket`.
pub async fn reload_lines(socket: &Path) -> Vec<String> {
    stdout(&reload(socket).await)
        .lines()
        .map(str::to_owned)
        .collect()
}

/// A fake game on TCP that reads and says nothing.
pub async fn game() -> (ScriptedGame, Listening) {
    let game = ScriptedGame::new(Script::new());
    let listening = game.listen().await.unwrap();
    (game, listening)
}

/// Waits until `game` accepted `count` connections in all.
pub async fn connected(game: &ScriptedGame, count: usize) {
    let connects = game.wait_for_connects(count);
    process::wait_until(process::BOUND, "connect of the game", connects).await;
}

/// Each whole line that the game got, on each connection in turn.
pub fn lines_of(reads: &[Vec<(tokio::time::Instant, Vec<u8>)>]) -> Vec<String> {
    let mut lines = Vec::new();
    for connection in reads {
        let bytes: Vec<u8> = connection
            .iter()
            .flat_map(|(_, read)| read.clone())
            .collect();
        let text = String::from_utf8_lossy(&bytes);
        // The text after the last line break is no whole line.
        let mut parts: Vec<&str> = text.split('\n').collect();
        parts.pop();
        let whole = parts
            .iter()
            .map(|line| line.trim_end_matches('\r').to_owned());
        lines.extend(whole);
    }
    lines
}

/// Sends `text` to `world`, and gives the line that `game` gets for it.
pub async fn game_gets(
    client: &PortalClient,
    game: &ScriptedGame,
    world: &str,
    text: &str,
) -> String {
    let before = lines_of(&game.reads()).len();
    client.send_text(world, text).await.unwrap();
    let more = game.wait_reads(|reads| lines_of(reads).len() > before);
    process::wait_until(process::BOUND, "a line at the game", more).await;
    lines_of(&game.reads()).pop().unwrap()
}

/// The game file of a `tinymux` game on `host:port`, with the top-level lines and tables of
/// `more`.
pub fn game_file(host: &str, port: u16, more: &str) -> String {
    // So that mu sends no `WHO` after the login, and the game reads only what a test sends.
    format!(
        "extends = \"tinymux\"\nhost = \"{host}\"\nport = {port}\n{more}[names.who]\nauto = false\n"
    )
}

/// The game file of the base directory of the world-config spec.
pub const BASE_GAME: &str = "extends = \"tinymux\"\nhost = \"mux.example.org\"\nport = 4201\n";

/// Makes the missing directories to `dir`. Only the owner can write them, whatever the umask is,
/// because the watcher of the scripts refuses other directories.
pub fn make_dirs(dir: &Path) {
    use std::os::unix::fs::DirBuilderExt as _;
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o755)
        .create(dir)
        .unwrap();
}

/// A configuration directory of worlds that a test writes.
pub struct ConfigDir {
    path: PathBuf,
    _temp: Option<TempDir>,
}

impl ConfigDir {
    /// An empty directory in a new temporary directory.
    pub fn empty() -> Self {
        let temp = process::private_tempdir();
        Self {
            path: temp.path().to_path_buf(),
            _temp: Some(temp),
        }
    }

    /// The base directory of the spec in a new temporary directory.
    pub fn base() -> Self {
        Self::empty().with_base()
    }

    /// The directory `relative` under `root`, which the caller keeps.
    pub fn at(root: &Path, relative: &str) -> Self {
        let path = root.join(relative);
        fs::create_dir_all(&path).unwrap();
        Self { path, _temp: None }
    }

    /// A directory with the world `alpha/aria` of the type `tinymux` on `127.0.0.1:port`, and
    /// `character` as `characters/alpha/aria.toml`.
    pub fn tcp_world(port: u16, character: &str) -> Self {
        let game = game_file("127.0.0.1", port, "");
        Self::empty()
            .file("games/alpha.toml", &game)
            .file("characters/alpha/aria.toml", character)
    }

    /// Adds the base files: `games/alpha.toml` with [`BASE_GAME`], and an empty
    /// `characters/alpha/aria.toml`.
    pub fn with_base(self) -> Self {
        self.file("games/alpha.toml", BASE_GAME)
            .file("characters/alpha/aria.toml", "")
    }

    /// Writes `text` to the file at `path`, relative to the directory.
    pub fn file(self, path: &str, text: &str) -> Self {
        let path = self.path.join(path);
        make_dirs(path.parent().unwrap());
        fs::write(path, text).unwrap();
        self
    }

    /// The path of the directory.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// Links the fake `op` of the server tests into `dir` with the state `state`, and gives its path.
pub fn fake_op(dir: &Path, state: &str) -> PathBuf {
    let source = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../mu-server/tests/support/fake_op.py"
    );
    let program = dir.join("op");
    std::os::unix::fs::symlink(source, &program).unwrap();
    fs::write(dir.join("op-state.json"), state).unwrap();
    program
}

/// A line for the `more` of [`op_table`], which reads the token of the service account from the
/// variable `OP_TOKEN`.
pub const OP_TOKEN: &str = "service_account_token = \"env:OP_TOKEN\"\n";

/// The text of a `server.toml` whose 1Password store runs the program `op`, with the lines `more`
/// after that.
pub fn op_table(op: &Path, more: &str) -> String {
    let program = op.to_str().unwrap();
    format!("[secrets.onepassword]\nprogram = {program:?}\n{more}")
}

/// The standard output of a finished command, as text.
pub fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout is UTF-8")
}

/// The standard error of a finished command, as text.
pub fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr is UTF-8")
}

/// How a finished command ended, with both of its streams. A command that a signal ended can
/// print nothing, and only its status says so.
pub fn ended(output: &Output) -> String {
    format!(
        "{}\nstdout: {}\nstderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// Asserts that `output` succeeded. A failure prints how it ended.
#[track_caller]
pub fn succeeded(output: &Output) {
    assert!(output.status.success(), "{}", ended(output));
}

/// Asserts that `output` failed with status 1, and that stderr holds each of `names`.
#[track_caller]
pub fn fails_naming(output: &Output, names: &[&str]) {
    assert_eq!(output.status.code(), Some(1), "{}", ended(output));
    let error = stderr(output);
    for name in names {
        assert!(error.contains(name), "stderr names {name}: {error}");
    }
}

/// The code identity of `mu`, in a local build and in a released build. Another value takes the
/// access from each Keychain item that a signed build made.
pub const SIGNING_IDENTIFIER: &str = "io.github.mu-portal.mu-portal";

/// The identity of the installer package in the list of installed packages of macOS.
pub const PACKAGE_IDENTIFIER: &str = "io.github.mu-portal.mu-portal.pkg";

/// The script of a task of `mise.toml` whose `run` is one string.
pub fn task_script(task: &str) -> String {
    let mise: toml::Table = repo_file("mise.toml").parse().expect("mise.toml is TOML");
    mise["tasks"][task]["run"]
        .as_str()
        .expect("one script")
        .to_owned()
}

/// Each command of the run list of a task in `mise.toml`, or its one script.
pub fn task_run_list(task: &str) -> Vec<String> {
    let mise: toml::Table = repo_file("mise.toml").parse().expect("mise.toml is TOML");
    match &mise["tasks"][task]["run"] {
        toml::Value::String(script) => vec![script.clone()],
        toml::Value::Array(list) => list
            .iter()
            .map(|command| command.as_str().expect("a command is a string").to_owned())
            .collect(),
        other => panic!("the run of {task} is a string or a list, not {other}"),
    }
}

/// A word quoted for a POSIX shell. mise quotes the arguments of a task in an equivalent way.
pub fn shell_quoted(word: &str) -> String {
    format!("'{}'", word.replace('\'', r"'\''"))
}

/// A temporary directory with stand-ins for tools, and `bin` first on `PATH`. Each stand-in writes
/// the base name of its file and its arguments, joined by `|`, as one line of the file `calls`.
/// So an argument holds no `|` and no line break, and two stand-ins have two base names.
pub struct StandIns(TempDir);

impl StandIns {
    pub fn new() -> Self {
        let stand_ins = Self(tempfile::tempdir().expect("a directory"));
        fs::create_dir_all(stand_ins.path().join("bin")).expect("a directory");
        stand_ins
    }

    pub fn path(&self) -> &Path {
        self.0.path()
    }

    /// Puts a stand-in at `relative`, such as `bin/cargo`, that logs its call and runs `script`.
    pub fn file(&self, relative: &str, script: &str) {
        let path = self.path().join(relative);
        fs::create_dir_all(path.parent().expect("a parent")).expect("a directory");
        // A stand-in that cannot log its call fails, so no call goes unseen.
        let log = r#"{ printf '%s' "${0##*/}"; printf '|%s' "$@"; echo; } >> "$CALLS" || exit 97"#;
        fs::write(&path, format!("#!/bin/sh\n{log}\n{script}\n")).expect("a stand-in");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("a mode");
    }

    /// Runs `script` in the directory, with the stand-ins first on `PATH`, and `env`.
    pub fn run(&self, script: &str, env: &[(&str, &str)]) -> Output {
        let path = format!("{}:/usr/bin:/bin", self.path().join("bin").display());
        let calls = self.path().join("calls").display().to_string();
        let mut all = vec![("PATH", path.as_str()), ("CALLS", calls.as_str())];
        all.extend_from_slice(env);
        run_script(script, self.path(), &all)
    }

    /// The arguments of each call of the stand-in `name`.
    pub fn calls(&self, name: &str) -> Vec<Vec<String>> {
        let text = match fs::read_to_string(self.path().join("calls")) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(error) => panic!("the calls are readable: {error}"),
        };
        text.lines()
            .map(|line| line.split('|').map(str::to_owned).collect::<Vec<_>>())
            .filter(|call| call[0] == name)
            .map(|call| call[1..].to_vec())
            .collect()
    }
}

/// Runs `script` in `dir` with no environment but `env`. The shell gets no `errexit`, because
/// the settings of a user can take it away.
pub fn run_script<K: AsRef<OsStr>, V: AsRef<OsStr>>(
    script: &str,
    dir: &Path,
    env: &[(K, V)],
) -> Output {
    Command::new("/bin/sh")
        .args(["-c", script])
        .current_dir(dir)
        .env_clear()
        .envs(env.iter().map(|(name, value)| (name, value)))
        .output()
        .expect("the script runs")
}

/// The path of the file `name` of `crates/mu-cli/tests/fixtures`.
pub fn fixture_path(name: &str) -> PathBuf {
    repo_root().join("crates/mu-cli/tests/fixtures").join(name)
}

/// The bytes of the journal fixture `name`. The repository holds them as the text file
/// `<name>.hex`, with two hexadecimal digits for each byte.
pub fn journal_fixture(name: &str) -> Vec<u8> {
    let text = fs::read_to_string(fixture_path(&format!("{name}.hex"))).unwrap();
    let digits: String = text.split_whitespace().collect();
    hex::decode(digits).unwrap()
}

/// Writes the journal fixture `name` to the new file `path`.
pub fn write_journal_fixture(name: &str, path: &Path) {
    fs::write(path, journal_fixture(name)).unwrap();
}

/// The text of a file of the repository, by its path from the repository root.
pub fn repo_file(relative: &str) -> String {
    let path = repo_root().join(relative);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{relative} is readable: {error}"))
}

/// The metadata of the Cargo workspace of `manifest`, without its dependencies.
pub fn workspace_metadata(manifest: &Path) -> cargo_metadata::Metadata {
    cargo_metadata::MetadataCommand::new()
        .manifest_path(manifest)
        .no_deps()
        .exec()
        .expect("cargo metadata reads the workspace")
}

/// Every file under `dir`, at any depth.
pub fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() {
            files.extend(files_under(&entry.path()));
        } else {
            files.push(entry.path());
        }
    }
    files
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for file in files_under(from) {
        let target = to.join(file.strip_prefix(from).unwrap());
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::copy(&file, target).unwrap();
    }
}

/// A copy of a workspace in a temporary directory that a test can break in one place.
pub struct TreeCopy {
    dir: TempDir,
}

impl TreeCopy {
    /// Copies every file under `from`.
    pub fn of_dir(from: &Path) -> Self {
        let dir = TempDir::new().unwrap();
        copy_tree(from, dir.path());
        Self { dir }
    }

    /// Copies each file of `files`, a path relative to `from`.
    pub fn of_files<P: AsRef<Path>>(from: &Path, files: &[P]) -> Self {
        let dir = TempDir::new().unwrap();
        for file in files {
            // An absolute path would copy a file onto itself, which empties it.
            assert!(file.as_ref().is_relative(), "{}", file.as_ref().display());
            let target = dir.path().join(file);
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::copy(from.join(file), target).unwrap();
        }
        Self { dir }
    }

    /// The root of the copy.
    pub fn root(&self) -> &Path {
        self.dir.path()
    }

    fn manifest(member: &str) -> PathBuf {
        Path::new("crates").join(member).join("Cargo.toml")
    }

    /// Adds text to the end of the manifest of a member.
    pub fn append(self, member: &str, text: &str) -> Self {
        let manifest = Self::manifest(member);
        self.append_file(&manifest, text)
    }

    /// Replaces text in the manifest of a member. The text must be there.
    pub fn replace(self, member: &str, from: &str, to: &str) -> Self {
        let manifest = Self::manifest(member);
        self.replace_in_file(&manifest, from, to)
    }

    /// Adds text to the end of a file, which this creates if it is absent.
    pub fn append_file(self, relative: &Path, text: &str) -> Self {
        let path = self.root().join(relative);
        let mut content = fs::read_to_string(&path).unwrap_or_default();
        content.push_str(text);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
        self
    }

    /// Replaces text in a file. The text must be there.
    pub fn replace_in_file(self, relative: &Path, from: &str, to: &str) -> Self {
        let path = self.root().join(relative);
        let content = fs::read_to_string(&path).unwrap();
        assert!(
            content.contains(from),
            "{} holds {from:?}",
            relative.display()
        );
        fs::write(path, content.replace(from, to)).unwrap();
        self
    }

    /// Adds a crate at `relative` with the manifest of the member `mu-proto` and a new name.
    pub fn add_crate(self, relative: &str, name: &str) -> Self {
        let root = self.root().join(relative);
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("src/lib.rs"), "").unwrap();
        let manifest = fs::read_to_string(self.root().join(Self::manifest("mu-proto")))
            .unwrap()
            .replace("mu-proto", name);
        fs::write(root.join("Cargo.toml"), manifest).unwrap();
        self
    }
}

/// The permission bits of `path`.
pub fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

/// The TOML of one line rule with the name `name` and the fields `fields`.
pub fn rule(name: &str, fields: &str) -> String {
    format!("[rules.{name}]\n{fields}\n")
}

/// The lines of the layout file `bare` of the scenarios: an output and an editor.
pub const BARE: &[&str] = &["output", "editor below main"];

/// The content of a layout file with `lines`: the placement sentences, then the field `quiet`
/// and the tables as a layout file writes them.
pub fn layout_file<S: AsRef<str>>(lines: &[S]) -> String {
    let tail = lines
        .iter()
        .map(AsRef::as_ref)
        .position(|line| line.starts_with("quiet = ") || line.starts_with('['))
        .unwrap_or(lines.len());
    let (place, tables) = lines.split_at(tail);
    let quoted: Vec<String> = place
        .iter()
        .map(|line| format!("{:?}", line.as_ref()))
        .collect();
    let mut text = format!("place = [{}]\n", quoted.join(", "));
    for line in tables {
        text.push_str(line.as_ref());
        text.push('\n');
    }
    text
}

/// The lines of the layout file `name` under the configuration directory `dir`.
pub fn place_of(dir: &Path, name: &str) -> Vec<String> {
    let text = fs::read_to_string(dir.join(format!("clients/layouts/{name}.toml")))
        .unwrap_or_else(|error| panic!("the layout file {name}: {error}"));
    let file: toml::Table = text.parse().expect("the layout file is TOML");
    file["place"]
        .as_array()
        .expect("place is a list")
        .iter()
        .map(|line| line.as_str().expect("a line is text").to_owned())
        .collect()
}

/// The leader of an info line in the built-in theme, with the space after it.
pub const INFO: &str = "💬 ";
/// The leader of a warning line in the built-in theme, with the space after it.
pub const WARNING: &str = "🔶 ";
/// The leader of an error line in the built-in theme, with the space after it.
pub const ERROR: &str = "⛔ ";
/// The leader of a system line in the built-in theme, with the space after it.
pub const SYSTEM: &str = "🔌 ";

/// The info line `text` of the built-in theme.
pub fn info(text: &str) -> String {
    format!("{INFO}{text}")
}

/// The warning line `text` of the built-in theme.
pub fn warning(text: &str) -> String {
    format!("{WARNING}{text}")
}

/// The error line `text` of the built-in theme.
pub fn error(text: &str) -> String {
    format!("{ERROR}{text}")
}

/// The system line `text` of the built-in theme.
pub fn system(text: &str) -> String {
    format!("{SYSTEM}{text}")
}

/// The text of `row` of an output pane, right of its status column. A row that starts with no cell
/// of a status column, such as a title row, stays as it is.
pub fn pane_text(row: &str) -> &str {
    row.strip_prefix([' ', '▎', '\u{fffd}']).unwrap_or(row)
}

/// Whether `row` starts with the leader of a warning line of the built-in theme.
pub fn is_warning(row: &str) -> bool {
    row.starts_with(WARNING)
}

/// Whether `row` starts with the leader of an error line of the built-in theme.
pub fn is_error(row: &str) -> bool {
    row.starts_with(ERROR)
}

/// Whether `row` starts with the leader of an info line of the built-in theme.
pub fn is_info(row: &str) -> bool {
    row.starts_with(INFO)
}

/// Whether `row` starts with the leader of a notice line of the built-in theme.
pub fn is_notice(row: &str) -> bool {
    [INFO, WARNING, ERROR]
        .iter()
        .any(|leader| row.starts_with(leader))
}

/// A handler of the server that sends `x` to the world of each game line `go`.
pub struct Go;

impl mu_core::Handler for Go {
    fn on_event(&self, event: &mu_core::Event) -> Vec<mu_core::Command> {
        if event.kind != mu_core::EventKind::Line || event.text != "go" {
            return Vec::new();
        }
        vec![mu_core::Command::Send {
            world: event.world.clone(),
            text: "x".to_owned(),
        }]
    }
}

/// A script whose input function gives the value of `mu.world.id` for each line.
pub const ID_SCRIPT: &str = "mu.on_input(function() return mu.world.id end)";

/// A server that runs in the test, for a test that needs a handler. The built binary takes
/// none.
pub struct InTest {
    socket: PathBuf,
    _dir: tempfile::TempDir,
    task: tokio::task::JoinHandle<()>,
}

impl InTest {
    /// Opens the host of `builder`, and serves it on a socket in a private directory.
    pub fn start(builder: mu_server::HostBuilder) -> Self {
        let host = builder.open().unwrap();
        let dir = process::private_tempdir();
        let socket = dir.path().join("s.sock");
        let served = mu_server::UnixSocket::bind(&socket).unwrap();
        let identity = mu_server::Identity {
            version: "test".to_owned(),
            binary_size: 0,
            binary_modified_ns: 0,
        };
        let control = mu_server::Control::new(identity, Box::new(|| Box::pin(async { Ok(()) })));
        let task = tokio::spawn(async move {
            host.serve(served, control, std::future::pending())
                .await
                .expect("the server of the test serves");
        });
        Self {
            socket,
            _dir: dir,
            task,
        }
    }

    pub fn socket(&self) -> &Path {
        &self.socket
    }

    pub fn client(&self) -> PortalClient {
        PortalClient::unix(&self.socket)
    }
}

impl Drop for InTest {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// Waits until `game` got `count` whole lines, and gives each line that it got.
pub async fn lines_at(game: &ScriptedGame, count: usize) -> Vec<String> {
    let enough = game.wait_reads(|reads| lines_of(reads).len() >= count);
    process::wait_until(process::BOUND, "the lines at the game", enough).await;
    lines_of(&game.reads())
}
