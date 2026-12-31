//! The verb `mu server`: the secrets, the socket directory, then `mu-server`.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use clap::CommandFactory as _;
use clap::{Args, ValueEnum};
use mu_core::world::{DirSnapshot, built_in_names};
use mu_core::{LineBreak, Reconnect, ResolvedWorld, SecretRef, WorldName, load_password};
use mu_fake_server::FakeTransport;
use mu_identity::endpoint::Sockets;
use mu_identity::relays::Relays;
use mu_server::devices::Devices;
use mu_server::migrate::STEPS;
use mu_server::secrets::SecretRouter;
use mu_server::secrets::keychain::{Keychain, MemoryKeychain};
use mu_server::{Control, Ending, Host, HostBuilder, Identity, Preflight, ServerCheck, UnixSocket};
use tokio::runtime::Runtime;
use tokio::sync::watch;
use tracing_subscriber::util::SubscriberInitExt as _;
use waitpid_any::WaitHandle;

use crate::bootstrap::host_name;
use crate::build_info::{binary_mark, version_line};
use crate::config::{ConfigArgs, shown_dir};
use crate::journal::{
    Choice, JournalArgs, check_journal, default_pictures, journal_path, open_journal,
};
use crate::restart::{self, RESTART_ENV};
use crate::server_config::{self, SecretsSettings};
use crate::server_control::{self, Action};
use crate::socket::SocketArgs;
use crate::telemetry::{self, Export, Providers, STOP_BOUND, SdkDisabled};

/// Arguments of `mu server`.
#[derive(Clone, Debug, Default, Args)]
pub struct ServerArgs {
    /// With no verb, the server runs in the foreground.
    #[command(subcommand)]
    action: Option<Action>,

    #[command(flatten)]
    socket: SocketArgs,

    #[command(flatten)]
    config: ConfigArgs,

    #[command(flatten)]
    journal: JournalArgs,

    /// Whether the server applies a saved script under `scripts/` with no reload: `on` or `off`.
    #[arg(long, env = SCRIPT_WATCH_ENV, value_enum, default_value_t)]
    script_watch: ScriptWatch,

    /// Serve the API, but connect no world and record nothing until `mu journal restore` puts
    /// a backup in the place of the journal. The journal file must hold no event.
    #[arg(long)]
    wait_for_restore: bool,

    /// A fake world for tests: `<world>=env:<NAME>`. The flag can repeat.
    #[arg(long = "fake-world", hide = true, value_name = "WORLD=env:NAME", value_parser = parse_fake_world)]
    fake_worlds: Vec<FakeWorld>,

    /// Load the start, then exit: the check of a restart.
    #[arg(long, hide = true)]
    check: bool,
}

/// The variable that turns the watcher of the scripts on or off.
pub const SCRIPT_WATCH_ENV: &str = "MU_SCRIPT_WATCH";

/// Whether the server watches the scripts of its configuration directory.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum ScriptWatch {
    /// A saved script applies with no reload.
    #[default]
    On,
    /// A changed script applies at the next `mu config reload`.
    Off,
}

/// One `--fake-world` value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FakeWorld {
    name: WorldName,
    secret: SecretRef,
}

/// Parses `<world>=env:<NAME>`.
///
/// # Errors
///
/// A text that names the bad part.
pub fn parse_fake_world(value: &str) -> Result<FakeWorld, String> {
    let (name, secret) = value
        .split_once('=')
        .ok_or_else(|| format!("{value:?} has no `=`: write <world>=env:<NAME>"))?;
    Ok(FakeWorld {
        name: name.parse().map_err(|error| format!("{error}"))?,
        secret: secret.parse().map_err(|error| format!("{error}"))?,
    })
}

fn fail(error: &dyn std::fmt::Display) -> ExitCode {
    crate::fail("server", error)
}

/// The flag of the check of a restart.
const CHECK_FLAG: &str = "--check";

/// The variable that names the process whose end stops the server, for tests. It passes
/// through a client and `mu server start` to the server that they start.
const STOP_WITH_PID_ENV: &str = "MU_STOP_WITH_PID";

/// How long a restart waits for the tasks of the server to end, so that the journal closes
/// before the `exec`.
const CLOSE_BOUND: Duration = Duration::from_secs(5);

/// The usage error `reason` of `mu server`, with its usage.
fn usage_error(reason: &str) -> ExitCode {
    let mut cli = crate::Cli::command();
    cli.build();
    let command = cli
        .find_subcommand_mut("server")
        .expect("mu server is a verb");
    // A failed print of the error leaves the exit status, as for any usage error of clap.
    let _ = command
        .error(clap::error::ErrorKind::ArgumentConflict, reason)
        .print();
    ExitCode::from(2)
}

/// Runs a verb of `mu server`, or the server until a signal or the API stops it.
pub fn run(args: &ServerArgs) -> ExitCode {
    if let Some(action) = &args.action {
        return server_control::run(action);
    }
    let journal = match args.journal.choice() {
        Ok(journal) => journal,
        Err(reason) => return usage_error(reason),
    };
    // The mark of the file that this process started from, before an upgrade can change it.
    let (binary_size, binary_modified_ns) = binary_mark();
    let identity = Identity {
        version: version_line().to_owned(),
        binary_size,
        binary_modified_ns,
    };
    // The crypto provider of the process, for reqwest and tonic. A second call finds it installed.
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    if args.check {
        return match load(args, &journal, |_| Ok(())) {
            Ok(_) => ExitCode::SUCCESS,
            Err(error) => fail(&error),
        };
    }
    let owner = match stop_with(std::env::var_os(STOP_WITH_PID_ENV)) {
        Ok(owner) => owner,
        Err(reason) => return usage_error(&reason),
    };
    // The handle holds the process from here, so an end during the load still stops the
    // server once it serves.
    let owner = match owner.map(watch_owner).transpose() {
        Ok(owner) => owner,
        Err(error) => return fail(&error),
    };
    let mut providers = None;
    let loaded = load(args, &journal, |export| {
        let started = start_telemetry(export)?;
        providers = Some(started);
        Ok(())
    });
    let served = loaded.and_then(|loaded| serve_worlds(loaded, identity, owner));
    // The reason of a failed start reaches the log before the telemetry stops.
    let failed = served.as_ref().err().map(|error| fail(error));
    let ending = served.map(|served| {
        if matches!(served.ending, Ending::Restart(_)) {
            close(served.runtime);
        }
        (served.ending, served.signalled)
    });
    if let Some(providers) = providers {
        providers.shutdown(STOP_BOUND);
    }
    match ending {
        // The flag sees a signal at any time until here, also during the close and the stop
        // of the telemetry.
        Ok((ending, signalled)) => match next(ending, signalled.load(Ordering::SeqCst)) {
            Next::Exit => ExitCode::SUCCESS,
            Next::RunAgain(record) => run_again(&record),
        },
        Err(_) => failed.unwrap_or(ExitCode::FAILURE),
    }
}

/// The process id of `MU_STOP_WITH_PID`, or none for an unset or empty variable. A value that is
/// not a positive whole number is the reason of a usage error.
fn stop_with(value: Option<OsString>) -> Result<Option<i32>, String> {
    let Some(value) = value.filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    value
        .to_str()
        .and_then(|text| text.parse::<i32>().ok())
        .filter(|pid| *pid > 0)
        .map(Some)
        .ok_or_else(|| {
            // The escapes of `Debug` keep a control character of the value out of the terminal.
            let shown = value.to_string_lossy();
            format!("{STOP_WITH_PID_ENV}: {shown:?} is not a process id")
        })
}

/// The process `pid` of `MU_STOP_WITH_PID` and a handle on it.
struct Owner {
    pid: i32,
    handle: WaitHandle,
}

/// Opens a handle on the process `pid`. The reason of a failure names the variable and `pid`.
fn watch_owner(pid: i32) -> Result<Owner, String> {
    WaitHandle::open(pid)
        .map(|handle| Owner { pid, handle })
        .map_err(|error| format!("{STOP_WITH_PID_ENV}: the process {pid}: {error}"))
}

/// Sends SIGTERM to this process when the process of `owner` ends, so the server stops as on
/// the signal, and the flag of the signal refuses a restart. A wait that fails also stops the
/// server, so that it never runs on after its owner.
fn stop_with_owner(owner: Owner) -> Result<(), String> {
    let Owner { pid, mut handle } = owner;
    let watch = move || {
        loop {
            match handle.wait() {
                Ok(()) => {
                    tracing::info!(
                        pid,
                        "{STOP_WITH_PID_ENV}: the process ended, so the server stops"
                    );
                    break;
                }
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                Err(error) => {
                    tracing::error!(pid, %error, "{STOP_WITH_PID_ENV}: the wait for the process failed, so the server stops");
                    break;
                }
            }
        }
        if let Err(error) =
            rustix::process::kill_process(rustix::process::getpid(), rustix::process::Signal::TERM)
        {
            tracing::error!(%error, "{STOP_WITH_PID_ENV}: the stop signal failed, so the server exits now");
            std::process::exit(1);
        }
    };
    std::thread::Builder::new()
        .name("stop-with-owner".into())
        .spawn(watch)
        .map(drop)
        .map_err(|error| format!("{STOP_WITH_PID_ENV}: the thread of the wait: {error}"))
}

/// Ends the tasks of `runtime`. The tasks hold the journal, so their end closes it before the
/// `exec` of a restart. A close that takes [`CLOSE_BOUND`] gets a warning.
fn close(runtime: Runtime) {
    let started = Instant::now();
    runtime.shutdown_timeout(CLOSE_BOUND);
    if started.elapsed() >= CLOSE_BOUND {
        tracing::warn!(
            bound_s = CLOSE_BOUND.as_secs(),
            "the tasks of the server did not end in time, so the journal can close at the exec"
        );
    }
}

/// Starts the export of the traces and metrics, and the log.
fn start_telemetry(export: Option<&Export>) -> Result<Providers, String> {
    // With no export, the server writes no line about telemetry, so this warning too needs one.
    if export.is_some()
        && telemetry::sdk_disabled(|name| std::env::var_os(name)) == Ok(SdkDisabled::Ignored)
    {
        crate::warn(
            "server",
            &format_args!(
                "{}: the value is not true or false, so the server ignores it",
                telemetry::SDK_DISABLED
            ),
        );
    }
    let providers = match export.map(Providers::start).transpose() {
        Ok(providers) => providers.unwrap_or_else(Providers::none),
        Err(error) => return Err(error.to_string()),
    };
    // Only the server logs: the lines would break the screen of the client.
    // `try_init` also sends the records of the `log` crate to the subscriber.
    providers
        .subscriber()
        .try_init()
        .map_err(|error| format!("the log of the server: {error}"))?;
    Ok(providers)
}

/// What a start reads before it takes the socket.
struct Loaded {
    host: Host,
    /// The configuration directory, if it was there at this start.
    found_dir: Option<PathBuf>,
    socket: PathBuf,
}

/// The load of a start, which the check of a restart runs too: the snapshot, `server.toml`,
/// the store, the journal of `journal`, the worlds and the private socket directory.
/// `telemetry` runs once `server.toml` is read.
fn load(
    args: &ServerArgs,
    journal: &Choice,
    telemetry: impl FnOnce(Option<&Export>) -> Result<(), String>,
) -> Result<Loaded, String> {
    // `server.toml` and the variables decide the export before the socket opens. `telemetry`
    // runs here, outside the runtime of the engine, where it can build the HTTP exporters.
    // The snapshot comes first, so the check of `server.toml` and each later reload compare the
    // same bytes.
    let dir = args.config.dir_from_env();
    args.config.warn_missing("server");
    let snapshot = dir
        .as_deref()
        .map(DirSnapshot::take)
        .transpose()
        .map_err(|error| error.to_string())?
        .unwrap_or_default();
    let checked = server_config::check(dir.as_deref(), snapshot.server_file(), STEPS, |name| {
        std::env::var_os(name)
    })
    .map_err(|error| error.to_string())?;
    telemetry(checked.export.as_ref())?;
    let secrets = router(&checked.secrets)?;
    load_worlds(
        args,
        journal,
        dir.as_deref(),
        snapshot,
        secrets,
        checked.relays,
        checked.sockets,
    )
}

/// The store of the secrets of the server: the Keychain in memory with `MU_KEYCHAIN=memory`,
/// the login Keychain on macOS, and no Keychain elsewhere.
fn router(settings: &SecretsSettings) -> Result<Arc<SecretRouter>, String> {
    let keychain = if settings.memory_keychain {
        crate::warn(
            "server",
            &"MU_KEYCHAIN=memory: the Keychain is in memory, so each password that the server stores is gone when it stops",
        );
        Some(Arc::new(MemoryKeychain::new()) as Arc<dyn Keychain>)
    } else {
        system_keychain()?
    };
    let router = SecretRouter::new(keychain, settings.onepassword.clone())
        .map_err(|error| format!("{}: {error}", server_config::SERVER_FILE))?;
    Ok(Arc::new(router.with_store(settings.store)))
}

#[cfg(target_os = "macos")]
fn system_keychain() -> Result<Option<Arc<dyn Keychain>>, String> {
    let keychain = mu_server::secrets::keychain::AppleKeychain::new()
        .map_err(|error| format!("the Keychain: {error}"))?;
    Ok(Some(Arc::new(keychain)))
}

#[cfg(not(target_os = "macos"))]
#[expect(
    clippy::unnecessary_wraps,
    reason = "the same signature as the macOS function, whose Keychain can fail"
)]
fn system_keychain() -> Result<Option<Arc<dyn Keychain>>, String> {
    Ok(None)
}

/// Opens the journal of `journal` and the host over `snapshot`, the snapshot of `dir`, gives the
/// host the record of a restart and the fake worlds, and makes the socket directory private.
/// The check of a restart checks the directories and the header of a journal file, and takes
/// no lock: the running server holds it.
fn load_worlds(
    args: &ServerArgs,
    journal: &Choice,
    dir: Option<&Path>,
    snapshot: DirSnapshot,
    secrets: Arc<SecretRouter>,
    relays: Option<Relays>,
    sockets: Sockets,
) -> Result<Loaded, String> {
    // The worlds resolve in `open`, before the socket opens, so a bad world file stops the
    // start before the server serves. A journal file opens before them.
    let check_dir = dir.map(Path::to_path_buf);
    let check: ServerCheck = Box::new(move |entry| {
        server_config::check(check_dir.as_deref(), entry, STEPS, |name| {
            std::env::var_os(name)
        })
        .map(|_| ())
        .map_err(|error| error.to_string())
    });
    let mut builder = HostBuilder::new(dir, snapshot)
        .secrets(secrets)
        .server_check(check)
        .migration_steps(STEPS)
        .notices(Box::new(|notice| crate::warn("server", notice)))
        .fake_names(args.fake_worlds.iter().map(|fake| fake.name.clone()))
        .script_watch(args.script_watch == ScriptWatch::On)
        .picture_file(default_pictures(
            std::env::var_os("XDG_CACHE_HOME"),
            std::env::var_os("HOME"),
        ));
    // A restart after a restore keeps the flag, and its journal then holds events: the wait
    // was for the restore that already happened. If the journal still holds no event, the server
    // waits again.
    let mut wait_for_restore = args.wait_for_restore;
    if let Some(shown) = dir.map(shown_dir) {
        builder = builder.shown_dir(shown);
    }
    match journal_path(journal)? {
        Some(path) if args.check => check_journal(&path)?,
        Some(path) => {
            // When another server serves this socket, the error names the socket and not the
            // journal. So the socket lock is tried first, then released: `UnixSocket::bind` takes
            // it again.
            let socket = args
                .socket
                .private_socket()
                .map_err(|error| error.to_string())?;
            drop(mu_server::listener::lock(&socket).map_err(|error| error.to_string())?);
            let journal = open_journal(&path)?;
            if std::env::var_os(RESTART_ENV).is_some() && journal.last() > mu_core::Seq(0) {
                wait_for_restore = false;
            }
            builder = builder
                .journal(journal)
                .presence_file(Some(beside(&path, ".presence")))
                .devices(Devices::new(
                    Some(beside(&path, ".devices")),
                    relays,
                    sockets,
                    &host_name(),
                ));
        }
        None => builder = builder.devices(Devices::new(None, relays, sockets, &host_name())),
    }
    let mut host = builder
        .wait_for_restore(wait_for_restore)
        .open()
        .map_err(|error| error.to_string())?;
    // The record of a restart says which worlds connect at this start. A server that waits takes
    // none: a server of an older build that waited recorded each world as down.
    if !wait_for_restore {
        host.autoconnect(restart_record(std::env::var_os(RESTART_ENV)));
    }
    let line_break = LineBreak::new("%r").map_err(|error| error.to_string())?;
    // A fake game has no list of its players, so no connect asks a fake world for one.
    let names = built_in_names("tinymux")
        .map_err(|error| error.to_string())?
        .without_auto();
    // The worlds load before the runtime of `serve_worlds` starts, and a read of a store needs
    // the timer and the process driver of a runtime.
    let reads = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| error.to_string())?;
    for fake in &args.fake_worlds {
        let password = reads
            .block_on(load_password(host.secrets().as_ref(), &fake.secret))
            .map_err(|error| format!("{}: {error}", fake.name))?;
        let transport = FakeTransport::with_secret(fake.name.character(), &password);
        let world = ResolvedWorld {
            autoconnect: true,
            reconnect: Reconnect::Off,
            line_break: Some(line_break.clone()),
            names: names.clone(),
            quote: host.global_quote().clone(),
            rules: host.global_rules().clone(),
            scripts: host.global_scripts().to_vec(),
            ..ResolvedWorld::with_default_login(fake.name.clone(), fake.secret.clone())
        };
        host.add_world(world, Some(password), Arc::new(transport))
            .map_err(|error| error.to_string())?;
    }
    let socket = args
        .socket
        .private_socket()
        .map_err(|error| error.to_string())?;
    Ok(Loaded {
        host,
        found_dir: dir.filter(|dir| dir.is_dir()).map(Path::to_path_buf),
        socket,
    })
}

/// The file of the server beside its journal at `journal`, whose name goes on with `suffix`.
fn beside(journal: &Path, suffix: &str) -> PathBuf {
    let mut path = journal.as_os_str().to_owned();
    path.push(suffix);
    path.into()
}

/// The record in `value`, the variable of a restart. A value that does not parse is ignored
/// with a warning.
fn restart_record(value: Option<OsString>) -> BTreeMap<WorldName, bool> {
    let Some(value) = value else {
        return BTreeMap::new();
    };
    restart::decode(&value.to_string_lossy()).unwrap_or_else(|error| {
        crate::warn(
            "server",
            &format_args!("{RESTART_ENV}: {error}, so each world follows its autoconnect"),
        );
        BTreeMap::new()
    })
}

/// A server that stopped, with its runtime and the flag of a signal.
struct Served {
    ending: Ending,
    signalled: Arc<AtomicBool>,
    runtime: Runtime,
}

/// Opens the socket and serves until a signal or the API stops the server.
fn serve_worlds(
    loaded: Loaded,
    identity: Identity,
    owner: Option<Owner>,
) -> Result<Served, String> {
    let runtime = Runtime::new().map_err(|error| error.to_string())?;
    let (signal_sender, mut stop) = watch::channel(false);
    // Tokio keeps its handler for the life of the process, and it acts on a signal only while
    // the runtime runs. The flag also sees a signal after the runtime ended, before an exec.
    let signalled = Arc::new(AtomicBool::new(false));
    for signal in [signal_hook::consts::SIGTERM, signal_hook::consts::SIGINT] {
        signal_hook::flag::register(signal, Arc::clone(&signalled))
            .map_err(|error| format!("the handler of a signal: {error}"))?;
    }
    let ending = runtime.block_on(async {
        let signal = mu_server::signals().map_err(|error| error.to_string())?;
        // The handlers of the signals are in place, so the SIGTERM of the watch stops the
        // server.
        if let Some(owner) = owner {
            stop_with_owner(owner)?;
        }
        tokio::spawn(async move {
            signal.await;
            signal_sender.send_replace(true);
        });
        let shutdown = async move {
            // A sender that is gone also means stop.
            let _ = stop.wait_for(|signalled| *signalled).await;
        };
        let control = Control::new(identity, preflight(loaded.found_dir));
        let socket = UnixSocket::bind(&loaded.socket).map_err(|error| error.to_string())?;
        loaded
            .host
            .serve(socket, control, shutdown)
            .await
            .map_err(|error| error.to_string())
    })?;
    Ok(Served {
        ending,
        signalled,
        runtime,
    })
}

/// The command name and the arguments of this process.
fn command_line() -> (OsString, Vec<OsString>) {
    let mut args = std::env::args_os();
    let program = args.next().unwrap_or_else(|| OsString::from("mu"));
    (program, args.collect())
}

/// The check of a restart: the command of this server, run with [`CHECK_FLAG`]. Its status and
/// stderr are the reason of a failure. The check also fails if `found_dir`, the configuration
/// directory of the start, is gone: the new run would start with no worlds.
fn preflight(found_dir: Option<PathBuf>) -> Preflight {
    Box::new(move || {
        let found_dir = found_dir.clone();
        Box::pin(async move {
            if let Some(dir) = found_dir.filter(|dir| !dir.is_dir()) {
                return Err(format!(
                    "{}: the configuration directory of the running server is gone",
                    dir.display()
                ));
            }
            let (program, args) = command_line();
            let name = program.to_string_lossy().into_owned();
            let output = tokio::process::Command::new(program)
                .args(args)
                .arg(CHECK_FLAG)
                .env_remove(RESTART_ENV)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                // The bound of the check drops this future, which ends the child.
                .kill_on_drop(true)
                .output()
                .await
                .map_err(|error| format!("{name}: {error}"))?;
            if output.status.success() {
                return Ok(());
            }
            let reason = String::from_utf8_lossy(&output.stderr).trim().to_owned();
            Err(format!("{name} ended with {}: {reason}", output.status))
        })
    })
}

/// What the process does after the server stopped.
#[derive(Debug, PartialEq, Eq)]
enum Next {
    Exit,
    /// Run the command again, with this record of the worlds.
    RunAgain(String),
}

/// A signal wins over a restart.
fn next(ending: Ending, signalled: bool) -> Next {
    match ending {
        Ending::Restart(worlds) if !signalled => Next::RunAgain(restart::encode(&worlds)),
        Ending::Restart(_) | Ending::Exit => Next::Exit,
    }
}

/// Runs the command of this process again in its place. It returns only if that fails.
fn run_again(record: &str) -> ExitCode {
    let (program, args) = command_line();
    let error = Command::new(&program)
        .args(args)
        .env(RESTART_ENV, record)
        .exec();
    fail(&format!(
        "{}: the restart cannot run the command: {error}",
        program.to_string_lossy()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signal_beats_restart() {
        assert_eq!(next(Ending::Restart(Vec::new()), true), Next::Exit);
        assert_eq!(next(Ending::Exit, false), Next::Exit);
        assert_eq!(
            next(Ending::Restart(Vec::new()), false),
            Next::RunAgain(String::new())
        );
    }
}
