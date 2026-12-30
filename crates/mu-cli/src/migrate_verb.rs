//! The verb `mu migrate`: the pending migrations of the journal file and of the configuration
//! files. It lists them, and runs them only with `--apply`. It never starts a server. When a
//! server answers, the verb takes the paths of that server, and the server migrates its own
//! configuration directory.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Args;
use clap::parser::{ArgMatches, ValueSource};
use mu_config::format_copy::copy_path;
use mu_config::lock::{LockError, lock_file};
use mu_core::journal::migrate::{self as journal_migrate, State as JournalState};
use mu_core::world::DirSnapshot;
use mu_identity::private_file::{checked_dir, current_uid};
use mu_proto as proto;
use mu_server::migrate::{self, Outcome, STEPS};

use crate::bootstrap::{HostError, HostServer, SERVER_ENV, host_server_of};
use crate::client::{Found as Listening, answered, listener};
use crate::config::ConfigArgs;
use crate::journal::{JournalArgs, journal_path};
use crate::server_config;
use crate::socket::socket_dir;

const VERB: &str = "migrate";

/// Arguments of `mu migrate`.
#[derive(Clone, Debug, Args)]
pub struct MigrateArgs {
    #[arg(
        long,
        env = SERVER_ENV,
        value_name = "URL",
        help = "The URL of the server: unix:// and the path of its socket. The query option \
                connect_wait sets the seconds to wait for an answer"
    )]
    server: Option<String>,
    #[command(flatten)]
    config: ConfigArgs,
    #[command(flatten)]
    journal: JournalArgs,
    /// Write: run each pending migration, or with --restore put back each migrated file
    #[arg(long)]
    apply: bool,
    /// Put back each migrated configuration file from its copies `<file>.before-<step>`
    #[arg(long)]
    restore: bool,
}

/// An error of a verb that looks at the files of an installation.
#[derive(Debug)]
pub(crate) enum LookError {
    /// A usage error, with the exit status 2.
    Usage(String),
    /// Any other error, with the exit status 1.
    Failed(String),
}

/// What answers on the socket.
#[derive(Debug)]
pub(crate) enum Found {
    /// A server, with its status and its configuration directory.
    Server {
        /// The status of the server.
        status: Box<proto::GetServerStatusResponse>,
        /// The configuration directory of the server, if it has one.
        config_dir: Option<PathBuf>,
    },
    /// Nothing listens.
    Nothing,
    /// No good answer on the socket, with the reason.
    Silent(String),
}

/// The files that a verb looks at: those of the server that answers, else those of the flags
/// and the variables, as `mu server` chooses them.
#[derive(Debug)]
pub(crate) struct Looked {
    /// What answers on the socket.
    pub(crate) found: Found,
    /// The configuration directory, if there is one.
    pub(crate) config: Option<PathBuf>,
    /// The journal file, or none for a journal in memory.
    pub(crate) journal: Option<PathBuf>,
}

/// The server of the URL `url`, or of the default socket.
///
/// # Errors
///
/// A usage error for a bad URL, and a failure for the URL of a joined server.
pub(crate) fn target(url: Option<&str>) -> Result<HostServer, LookError> {
    host_server_of(url).map_err(|error| match error {
        HostError::Url(text) => LookError::Usage(text),
        HostError::Joined(text) => LookError::Failed(text),
    })
}

/// What answers on the socket of `target`. It never starts a server.
pub(crate) fn probe(target: &HostServer) -> Found {
    let runtime = match tokio::runtime::Runtime::new() {
        Ok(runtime) => runtime,
        Err(error) => return Found::Silent(error.to_string()),
    };
    runtime.block_on(async {
        match listener(&target.socket).await {
            Ok(Listening::Nothing) => Found::Nothing,
            Err(error) => Found::Silent(format!("{}: {error}", target.server.url)),
            Ok(Listening::Listener) => {
                let client = target.server.client();
                let status = answered(&target.server, Box::pin(client.server_status())).await;
                let dir = answered(&target.server, Box::pin(client.config_dir())).await;
                match (status, dir) {
                    (Ok(status), Ok(dir)) => Found::Server {
                        status: Box::new(status),
                        config_dir: dir.map(PathBuf::from),
                    },
                    (Err(error), _) | (_, Err(error)) => Found::Silent(error),
                }
            }
        }
    })
}

/// The files of `found`, with the flags of `config` and `journal`. `matches` tell a flag of the
/// command line from a variable: with a server, only a flag of the command line counts, and it
/// must name the path of the server.
///
/// # Errors
///
/// A usage error for a flag that names another path than the server uses, or for a journal file
/// with a memory journal. A failure for a default journal with no directory.
pub(crate) fn look(
    found: Found,
    config: &ConfigArgs,
    journal: &JournalArgs,
    matches: Option<&ArgMatches>,
) -> Result<Looked, LookError> {
    let from_line = |id: &str| {
        matches.and_then(|matches| matches.value_source(id)) == Some(ValueSource::CommandLine)
    };
    match found {
        Found::Server { status, config_dir } => {
            let journal_file = (status.journal != "memory").then(|| PathBuf::from(&status.journal));
            // With a server, only a flag of the command line counts, and no variable of a path.
            if from_line("config") {
                same_path("--config", config.named(), config_dir.as_deref())?;
            }
            if from_line("journal_file") {
                same_path("--journal-file", journal.file(), journal_file.as_deref())?;
            }
            Ok(Looked {
                found: Found::Server {
                    status,
                    config_dir: config_dir.clone(),
                },
                config: config_dir,
                journal: journal_file,
            })
        }
        found => {
            let choice = journal
                .choice()
                .map_err(|error| LookError::Usage(error.to_owned()))?;
            Ok(Looked {
                found,
                config: config.dir_from_env(),
                journal: journal_path(&choice).map_err(LookError::Failed)?,
            })
        }
    }
}

/// Refuses a flag `flag` whose path `named` is not `used`, the path of the server, after each
/// link is resolved.
fn same_path(flag: &str, named: Option<&Path>, used: Option<&Path>) -> Result<(), LookError> {
    let Some(named) = named else {
        return Ok(());
    };
    let shown = |path: Option<&Path>| {
        path.map_or_else(|| "none".to_owned(), |path| path.display().to_string())
    };
    if used.map(resolved) == Some(resolved(named)) {
        return Ok(());
    }
    Err(LookError::Usage(format!(
        "{flag} {} names another path than the running server uses: {}",
        named.display(),
        shown(used)
    )))
}

/// `path` with each link resolved. The part of a path that does not exist stays as it is.
pub(crate) fn resolved(path: &Path) -> PathBuf {
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    if let Ok(path) = fs::canonicalize(&absolute) {
        return path;
    }
    match (absolute.parent(), absolute.file_name()) {
        (Some(parent), Some(name)) => resolved(parent).join(name),
        _ => absolute,
    }
}

/// Runs `mu migrate`.
pub fn run(args: &MigrateArgs, matches: Option<&ArgMatches>) -> ExitCode {
    match migrate_verb(args, matches) {
        Ok(code) => code,
        Err(LookError::Usage(text)) => {
            crate::report(&format_args!("mu {VERB}: {text}"));
            ExitCode::from(2)
        }
        Err(LookError::Failed(text)) => crate::fail(VERB, &text),
    }
}

fn migrate_verb(args: &MigrateArgs, matches: Option<&ArgMatches>) -> Result<ExitCode, LookError> {
    let target = target(args.server.as_deref())?;
    let dir = socket_dir(&target.socket);
    if fs::symlink_metadata(dir).is_ok() {
        checked_dir(dir, current_uid()).map_err(|error| LookError::Failed(error.to_string()))?;
    }
    let looked = look(probe(&target), &args.config, &args.journal, matches)?;
    let mut run = Run::new(VERB);
    let done = if args.restore {
        restore(&target, &looked, args.apply, &mut run)
    } else {
        pending(&target, &looked, args.apply, &mut run)
    };
    // Each migration that ran before an error keeps its line.
    let printed = crate::print_filtered(VERB, &run.out);
    done?;
    Ok(if run.failed {
        ExitCode::from(1)
    } else {
        printed
    })
}

/// The output of a run, and whether a migration failed.
pub(crate) struct Run {
    /// The verb that prints the errors.
    verb: &'static str,
    /// The lines for stdout.
    pub(crate) out: String,
    /// Whether a migration failed. Its error is already on stderr.
    pub(crate) failed: bool,
}

impl Run {
    pub(crate) fn new(verb: &'static str) -> Self {
        Self {
            verb,
            out: String::new(),
            failed: false,
        }
    }

    pub(crate) fn line(&mut self, line: &str) {
        let _ = writeln!(self.out, "{line}");
    }

    fn failure(&mut self, error: &dyn std::fmt::Display) {
        crate::report(&format_args!("mu {}: {error}", self.verb));
        self.failed = true;
    }
}

/// A journal migration that waits: the file and its formats.
struct PendingJournal {
    path: PathBuf,
    from: i64,
    to: i64,
}

/// The pending journal migration of `looked`. A server that answers holds a current journal,
/// so the verb reads no journal of a server.
fn pending_journal(looked: &Looked) -> Result<Option<PendingJournal>, String> {
    if matches!(looked.found, Found::Server { .. }) {
        return Ok(None);
    }
    let Some(path) = looked.journal.clone() else {
        return Ok(None);
    };
    let shown = path.display();
    match journal_migrate::state(&path) {
        Ok(JournalState::Pending { from, to }) => Ok(Some(PendingJournal { path, from, to })),
        Ok(JournalState::Missing | JournalState::Current) => Ok(None),
        Ok(JournalState::TooNew { found, supported }) => Err(format!(
            "{shown}: format {found}, a later format than this build reads ({supported})"
        )),
        Ok(JournalState::NotAJournal) => Err(format!("{shown}: not a journal file of mu")),
        Err(error) => Err(error.to_string()),
    }
}

/// The snapshot of the configuration directory of `looked`, or none for no directory.
fn snapshot(looked: &Looked) -> Result<Option<(PathBuf, DirSnapshot)>, LookError> {
    let Some(dir) = looked
        .config
        .clone()
        .filter(|dir| !crate::doctor_verb::absent(dir))
    else {
        return Ok(None);
    };
    let snapshot = DirSnapshot::take(&dir).map_err(|error| LookError::Failed(error.to_string()))?;
    Ok(Some((dir, snapshot)))
}

/// The pending migrations of `looked`: listed, or run with `apply`.
///
/// # Errors
///
/// A failure to read the configuration directory, or a failed call of the server.
pub(crate) fn pending(
    target: &HostServer,
    looked: &Looked,
    apply: bool,
    run: &mut Run,
) -> Result<(), LookError> {
    // A journal that cannot be read is a failure, and the configuration still goes on.
    let journal = pending_journal(looked).unwrap_or_else(|error| {
        run.failure(&error);
        None
    });
    // A configuration directory that does not read stops no migration of the journal: the
    // journal goes first, and the error of the directory comes after it.
    let config = snapshot(looked);
    let planned = match &config {
        Ok(Some((_, snapshot))) => migrate::plan(snapshot, STEPS),
        _ => Vec::new(),
    };
    if journal.is_none() && planned.is_empty() {
        config?;
        if !run.failed {
            run.line("nothing to migrate");
        }
        return Ok(());
    }
    if !apply {
        if let Some(journal) = &journal {
            run.line(&format!(
                "{}: journal format {} to format {}",
                journal.path.display(),
                journal.from,
                journal.to
            ));
        }
        if let Ok(Some((dir, _))) = &config {
            for file in &planned {
                run.line(&format!(
                    "{}: configuration step {}",
                    dir.join(&file.path).display(),
                    file.steps.join(", ")
                ));
            }
        }
        run.line("nothing written: run mu migrate --apply to write");
        return config.map(drop);
    }
    if let Some(journal) = &journal {
        migrate_journal(journal, run);
    }
    if let Some((dir, snapshot)) = config?.filter(|_| !planned.is_empty()) {
        migrate_config(target, looked, &dir, &snapshot, run)?;
    }
    Ok(())
}

/// Runs the migration of the journal file, under its lock, as the open of the server does.
fn migrate_journal(journal: &PendingJournal, run: &mut Run) {
    let path = &journal.path;
    let mut lock_path = path.as_os_str().to_owned();
    lock_path.push(".lock");
    let lock_path = PathBuf::from(lock_path);
    let lock = match lock_file(&lock_path) {
        Ok(lock) => lock,
        Err(LockError::Held) => {
            run.failure(&format!(
                "{}: another process holds its lock {}, so the journal stays as it is",
                path.display(),
                lock_path.display()
            ));
            return;
        }
        Err(LockError::Io(error)) => {
            run.failure(&format!("{}: {error}", lock_path.display()));
            return;
        }
    };
    match journal_migrate::run(path, &lock) {
        Ok(Some(done)) => {
            let removed = if done.dropped_prompts == 0 {
                String::new()
            } else {
                let prompts = journal_migrate::empty_prompts(done.dropped_prompts);
                format!(", removed {prompts}")
            };
            run.line(&format!(
                "{}: journal format {} to format {}{removed}, copy {}",
                path.display(),
                done.from,
                done.to,
                copy_path(path, done.from).display()
            ));
        }
        Ok(None) => run.line(&format!(
            "{}: no migration ran, because the journal changed after the plan",
            path.display()
        )),
        Err(error) => run.failure(&error),
    }
}

/// Runs the migration of the configuration: through the server that answers, else in this
/// process.
fn migrate_config(
    target: &HostServer,
    looked: &Looked,
    dir: &Path,
    snapshot: &DirSnapshot,
    run: &mut Run,
) -> Result<(), LookError> {
    let outcome = match &looked.found {
        Found::Server { .. } => call(target, false)?,
        Found::Silent(reason) => {
            run.failure(&format!(
                "{reason}: something listens and does not answer, so mu cannot tell whether a \
                 server uses the configuration files, and changes none"
            ));
            return Ok(());
        }
        Found::Nothing => {
            let check = |entry: Option<&mu_core::world::SnapEntry>| {
                server_config::check(Some(dir), entry, STEPS, |name| std::env::var_os(name))
                    .map(drop)
                    .map_err(|error| error.to_string())
            };
            match migrate::run(dir, snapshot, STEPS, &check) {
                Ok(files) => Outcome::Migrated(files),
                Err(error) => {
                    run.failure(&format!("{}: {error}", dir.display()));
                    return Ok(());
                }
            }
        }
    };
    show(dir, &outcome, run);
    Ok(())
}

fn restore(
    target: &HostServer,
    looked: &Looked,
    apply: bool,
    run: &mut Run,
) -> Result<(), LookError> {
    let Some(dir) = looked
        .config
        .clone()
        .filter(|dir| !crate::doctor_verb::absent(dir))
    else {
        run.line("nothing to restore");
        return Ok(());
    };
    let found = migrate::restore(&dir, STEPS, false).map_err(LookError::Failed)?;
    if found.files.is_empty() && found.refused.is_empty() {
        run.line("nothing to restore");
        return Ok(());
    }
    if !apply {
        for path in &found.files {
            run.line(&format!(
                "{}: can be restored from its copies",
                dir.join(path).display()
            ));
        }
        for (path, reason) in &found.refused {
            crate::warn(VERB, &format!("{}: {reason}", dir.join(path).display()));
        }
        run.line("nothing written: run mu migrate --restore --apply to put the files back");
        return Ok(());
    }
    let outcome = match &looked.found {
        Found::Server { .. } => call(target, true)?,
        Found::Silent(reason) => {
            run.failure(&format!(
                "{reason}: something listens and does not answer, so mu cannot tell whether a \
                 server uses the configuration files, and changes none"
            ));
            return Ok(());
        }
        Found::Nothing => {
            Outcome::Restored(migrate::restore(&dir, STEPS, true).map_err(LookError::Failed)?)
        }
    };
    show(&dir, &outcome, run);
    Ok(())
}

/// The call `MigrateConfig` to the server of `target`, as an [`Outcome`].
/// The path and the reason of a file that a restore of the server left. The text of a notice
/// names its path, and the output names it once.
fn refused(notice: mu_proto::Notice) -> (String, String) {
    let reason = match notice.text.strip_prefix(&format!("{}: ", notice.path)) {
        Some(rest) => rest.to_owned(),
        None => notice.text,
    };
    (notice.path, reason)
}

fn call(target: &HostServer, restore: bool) -> Result<Outcome, LookError> {
    let reply = crate::remote::call(&target.server, |client| async move {
        client.migrate_config(restore).await
    })
    .map_err(LookError::Failed)?;
    if restore {
        Ok(Outcome::Restored(migrate::Restored {
            files: reply.files.into_iter().map(|file| file.path).collect(),
            refused: reply.refused.into_iter().map(refused).collect(),
        }))
    } else {
        Ok(Outcome::Migrated(
            reply
                .files
                .into_iter()
                .map(|file| migrate::Migrated {
                    path: file.path,
                    steps: file.steps,
                    copies: file.copies,
                })
                .collect(),
        ))
    }
}

/// One line for each file of `outcome`, and an error for each file that a restore left.
fn show(dir: &Path, outcome: &Outcome, run: &mut Run) {
    match outcome {
        Outcome::Migrated(files) if files.is_empty() => run.line("nothing to migrate"),
        Outcome::Migrated(files) => {
            for file in files {
                run.line(&format!(
                    "{}: configuration step {}, copy {}",
                    dir.join(&file.path).display(),
                    file.steps.join(", "),
                    file.copies.join(", ")
                ));
            }
        }
        Outcome::Restored(restored) => {
            if restored.files.is_empty() && restored.refused.is_empty() {
                run.line("nothing to restore");
            }
            for path in &restored.files {
                run.line(&format!("{}: restored", dir.join(path).display()));
            }
            for (path, reason) in &restored.refused {
                run.failure(&format!("{}: {reason}", dir.join(path).display()));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_file_of_the_server_names_its_path_once() {
        let notice = mu_proto::Notice {
            path: "clients/global.toml".to_owned(),
            text: "clients/global.toml: it no longer holds what the step wrote".to_owned(),
            ..Default::default()
        };
        assert_eq!(
            refused(notice),
            (
                "clients/global.toml".to_owned(),
                "it no longer holds what the step wrote".to_owned()
            )
        );
    }
}
