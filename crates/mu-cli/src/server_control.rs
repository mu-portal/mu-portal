//! The verbs `mu server start`, `stop`, `restart` and `status`: calls to a server, and the
//! background start of one.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use clap::Subcommand;
use mu_client::PortalClient;
use mu_config::{STORE, filter};
use mu_identity::private_file::{current_uid, private_dir};
use mu_proto as proto;
use mu_server::{ServeError, listener::lock};

use crate::bootstrap::{BootstrapArgs, HostServer};
use crate::build_info::{binary_mark, version_line};
use crate::client::{Found, SERVER_LOG, answered, listener, shown, start_server};
use crate::env_path::{PathValue, parse_path};
use crate::remote;
use crate::socket::socket_dir;

const VERB: &str = "server";

/// The exit status of `status` with no server.
const NOT_RUNNING: u8 = 3;

/// The verbs of `mu server`.
#[derive(Clone, Debug, Subcommand)]
pub enum Action {
    /// Start a server in the background
    Start {
        /// The server to call
        #[command(flatten)]
        bootstrap: BootstrapArgs,
        /// The configuration directory of the new server
        #[arg(long, value_name = "DIR", value_parser = parse_path)]
        config: Option<PathValue>,
    },
    /// Stop the running server
    Stop {
        /// The server to call
        #[command(flatten)]
        bootstrap: BootstrapArgs,
        /// Stop even with worlds that are not disconnected
        #[arg(long)]
        force: bool,
    },
    /// Check the command of the running server, then run it again
    Restart {
        /// The server to call
        #[command(flatten)]
        bootstrap: BootstrapArgs,
        /// Restart even with worlds that are not disconnected
        #[arg(long)]
        force: bool,
    },
    /// Show whether a server runs, and what it is
    Status {
        /// The server to call
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
}

/// Runs one verb.
pub fn run(action: &Action) -> ExitCode {
    let result = match action {
        Action::Start { bootstrap, config } => {
            start(bootstrap, config.as_ref().and_then(PathValue::path))
        }
        Action::Stop { bootstrap, force } => stop(bootstrap, *force),
        Action::Restart { bootstrap, force } => restart(bootstrap, *force),
        Action::Status { bootstrap } => status(bootstrap),
    };
    result.unwrap_or_else(|error| crate::fail(VERB, &error))
}

fn say(text: &str, status: ExitCode) -> ExitCode {
    match crate::print(VERB, text) {
        code if code == ExitCode::SUCCESS => status,
        code => code,
    }
}

/// The status of the server on the socket of `host`, or `None` if nothing listens.
async fn probe(
    host: &HostServer,
    client: &PortalClient,
) -> Result<Option<proto::GetServerStatusResponse>, String> {
    match listener(&host.socket).await {
        Ok(Found::Nothing) => Ok(None),
        Ok(Found::Listener) => answered(&host.server, Box::pin(client.server_status()))
            .await
            .map(Some),
        Err(error) => Err(format!("{}: {error}", host.server.url)),
    }
}

/// Asks `done` again, with the backoff of the resume, until it gives a value. `None` means
/// that `wait` ended first.
async fn until<T>(wait: Duration, mut done: impl AsyncFnMut() -> Option<T>) -> Option<T> {
    let polls = async {
        let mut backoff = mu_client::backoff();
        loop {
            if let Some(value) = done().await {
                return value;
            }
            tokio::time::sleep(backoff.next().unwrap_or(wait)).await;
        }
    };
    tokio::time::timeout(wait, polls).await.ok()
}

fn start(bootstrap: &BootstrapArgs, config: Option<&Path>) -> Result<ExitCode, String> {
    let server = bootstrap.host_server()?;
    let dir = socket_dir(&server.socket).to_path_buf();
    private_dir(&dir, current_uid()).map_err(|error| error.to_string())?;
    let log = dir.join(SERVER_LOG);
    let socket = server.socket.display().to_string();
    let target = server.clone();
    remote::run(&server.server, async move |client| {
        if let Some(running) = probe(&target, &client).await? {
            let unused = if config.is_some() {
                "; --config was not applied"
            } else {
                ""
            };
            return Ok(say(
                &format!(
                    "a server is already running (process {}) on {socket}{unused}\n",
                    running.process_id
                ),
                ExitCode::SUCCESS,
            ));
        }
        let mut child = start_server(&target.socket, &log, config)?;
        let mut seen = None;
        let started = until(target.server.wait, async || {
            match probe(&target, &target.server.client()).await {
                Ok(Some(status)) => return Some(Ok(status)),
                Ok(None) => {}
                Err(error) => seen = Some(error),
            }
            // A child that exited serves nothing, so the wait ends.
            match child.try_wait() {
                Ok(Some(status)) => Some(Err(format!("the new server ended with {status}"))),
                Ok(None) => None,
                Err(error) => Some(Err(error.to_string())),
            }
        })
        .await
        .unwrap_or_else(|| {
            let late = target.server.no_answer();
            let last = seen.map_or_else(String::new, |error| format!("; {error}"));
            Err(format!("{late}; process {} still runs{last}", child.id()))
        })
        .map_err(|error| format!("{error}; read {}", log.display()))?;
        Ok(say(
            &format!("started (process {}) on {socket}\n", started.process_id),
            ExitCode::SUCCESS,
        ))
    })
}

/// The refusal of a stop or restart for the worlds `live`.
fn refused(live: &[String]) -> String {
    format!(
        "these worlds are not disconnected: {}. Use --force to end their sessions",
        live.join(", ")
    )
}

/// Whether the server released `socket`: the file is gone and the lock is free.
fn released(socket: &Path) -> Option<Result<(), String>> {
    if socket.exists() {
        return None;
    }
    match lock(socket) {
        Ok(_) => Some(Ok(())),
        Err(ServeError::Already(_)) => None,
        Err(error) => Some(Err(error.to_string())),
    }
}

fn stop(bootstrap: &BootstrapArgs, force: bool) -> Result<ExitCode, String> {
    let server = bootstrap.host_server()?;
    let target = server.clone();
    remote::run(&server.server, async move |client| {
        let socket = target.socket.display();
        let Some(running) = probe(&target, &client).await? else {
            return Ok(say(
                &format!("no server runs on {socket}\n"),
                ExitCode::SUCCESS,
            ));
        };
        let reply = answered(&target.server, Box::pin(client.stop_server(force))).await?;
        if !reply.live_worlds.is_empty() {
            return Err(refused(&reply.live_worlds));
        }
        // The server waits for open connections, this one included.
        drop(client);
        until(target.server.wait, async || released(&target.socket))
            .await
            .unwrap_or_else(|| {
                Err(format!(
                    "the server (process {}) did not stop within {}",
                    running.process_id,
                    shown(target.server.wait)
                ))
            })?;
        Ok(say(
            &format!("stopped (process {}) on {socket}\n", running.process_id),
            ExitCode::SUCCESS,
        ))
    })
}

fn restart(bootstrap: &BootstrapArgs, force: bool) -> Result<ExitCode, String> {
    let server = bootstrap.host_server()?;
    let target = server.clone();
    remote::run(&server.server, async move |client| {
        let socket = target.socket.display();
        let Some(old) = probe(&target, &client).await? else {
            return Err(format!("no server runs on {socket}. Use `mu server start`"));
        };
        let reply = answered(&target.server, Box::pin(client.restart_server(force))).await?;
        if !reply.live_worlds.is_empty() {
            return Err(refused(&reply.live_worlds));
        }
        if let Some(reason) = reply.check_failure {
            return Err(format!(
                "the check of the new run failed, so the server keeps running: {reason}"
            ));
        }
        drop(client);
        let mut seen = "no server answers".to_owned();
        let new = until(target.server.wait, async || {
            match probe(&target, &target.server.client()).await {
                Ok(Some(status)) if status.instance_id != old.instance_id => return Some(status),
                Ok(Some(_)) => "the old run still answers".clone_into(&mut seen),
                Ok(None) => "no server answers".clone_into(&mut seen),
                Err(error) => seen = error,
            }
            None
        })
        .await
        .ok_or_else(|| {
            format!(
                "the new run did not answer within {}: {seen}. Read the log of the server",
                shown(target.server.wait)
            )
        })?;
        Ok(say(
            &format!("restarted (process {}) on {socket}\n", new.process_id),
            ExitCode::SUCCESS,
        ))
    })
}

/// Whether a server runs the build of this binary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Build {
    /// The binary of the server has the size and the modification time of this one.
    Same,
    /// The binary of the server differs from this one.
    Different,
    /// The mark of one of the two binaries could not be read.
    Unknown,
}

/// The build of `server`, compared with `mark`, the size and modification time of this binary.
pub(crate) fn build_of(server: &proto::GetServerStatusResponse, mark: (u64, i64)) -> Build {
    let theirs = (server.binary_size, server.binary_modified_ns);
    // A mark of zeros is a file that could not be read.
    if theirs == (0, 0) || mark == (0, 0) {
        Build::Unknown
    } else if theirs == mark {
        Build::Same
    } else {
        Build::Different
    }
}

/// The state of iroh on `server`, with the counts of its devices.
fn iroh(server: &proto::GetServerStatusResponse) -> String {
    match server.iroh.as_known() {
        Some(proto::IrohState::Off) => "off".to_owned(),
        Some(proto::IrohState::Idle) => "idle".to_owned(),
        Some(proto::IrohState::Failed) => "failed".to_owned(),
        Some(proto::IrohState::On) => {
            let paired = server.paired_devices;
            let devices = if paired == 1 { "device" } else { "devices" };
            format!(
                "on, {paired} paired {devices}, {} connected",
                server.connected_devices
            )
        }
        Some(proto::IrohState::Unspecified) | None => "unknown".to_owned(),
    }
}

/// What `status` shows of a running server.
struct Running {
    server: proto::GetServerStatusResponse,
    socket: PathBuf,
    config_dir: Option<String>,
    connected: usize,
    worlds: usize,
}

impl Running {
    /// One line for each value, with no control character in a value. `mine` is the version
    /// line of this binary, and `mark` its size and modification time.
    fn lines(&self, mine: &str, mark: (u64, i64)) -> String {
        let one_line = |text: &str| filter(text, &STORE);
        let build = match build_of(&self.server, mark) {
            Build::Unknown => "unknown",
            Build::Same => "same",
            Build::Different => "different",
        };
        let config = self.config_dir.as_deref().unwrap_or("none");
        let mut text = format!(
            "running (process {}) on {}\n",
            self.server.process_id,
            one_line(&self.socket.display().to_string())
        );
        // A write to a String does not fail.
        let _ = writeln!(text, "version: {}", one_line(&self.server.version));
        let _ = writeln!(text, "this mu: {mine}");
        let _ = writeln!(text, "build:   {build}");
        let _ = writeln!(text, "config:  {}", one_line(config));
        let _ = writeln!(text, "journal: {}", one_line(&self.server.journal));
        let _ = writeln!(
            text,
            "worlds:  {} connected of {}",
            self.connected, self.worlds
        );
        let _ = writeln!(text, "iroh:    {}", iroh(&self.server));
        text
    }
}

fn status(bootstrap: &BootstrapArgs) -> Result<ExitCode, String> {
    let server = bootstrap.host_server()?;
    let target = server.clone();
    remote::run(&server.server, async move |client| {
        let Some(running) = probe(&target, &client).await? else {
            let socket = target.socket.display();
            return Ok(say(
                &format!("not running on {socket}\n"),
                ExitCode::from(NOT_RUNNING),
            ));
        };
        let worlds = answered(&target.server, Box::pin(client.list_worlds())).await?;
        let config_dir = answered(&target.server, Box::pin(client.config_dir())).await?;
        let connected = worlds
            .iter()
            .filter(|world| world.state == proto::WorldState::WORLD_STATE_CONNECTED)
            .count();
        let running = Running {
            server: running,
            socket: target.socket.clone(),
            config_dir,
            connected,
            worlds: worlds.len(),
        };
        Ok(say(
            &running.lines(version_line(), binary_mark()),
            ExitCode::SUCCESS,
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unreadable_mark_is_unknown() {
        let running = Running {
            server: proto::GetServerStatusResponse::default(),
            socket: PathBuf::from("/tmp/s.sock"),
            config_dir: None,
            connected: 0,
            worlds: 0,
        };
        let text = running.lines("mine", (0, 0));
        assert!(text.contains("build:   unknown"), "{text}");
    }

    #[test]
    fn status_filters_control_characters() {
        let running = Running {
            server: proto::GetServerStatusResponse {
                version: "1\x1b[2J\n2".to_owned(),
                ..Default::default()
            },
            socket: PathBuf::from("/tmp/a\rb.sock"),
            config_dir: Some("/tmp/c\td\ne".to_owned()),
            connected: 0,
            worlds: 0,
        };
        let text = running.lines("mine", (0, 0));
        assert_eq!(text.lines().count(), 8, "{text:?}");
        assert!(
            text.chars().all(|c| c == '\n' || !c.is_control()),
            "{text:?}"
        );
    }
}
