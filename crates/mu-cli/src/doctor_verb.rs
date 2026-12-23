//! The verb `mu doctor`: it finds what is wrong with an installation of mu and prints one line
//! for each finding. It starts no server, and without `--fix` it writes nothing. With `--fix` it
//! runs each fix that it can, then runs the checks again.

use std::fmt::Write as _;
use std::fs;
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
use std::path::Path;
use std::process::ExitCode;

use clap::Args;
use clap::parser::ArgMatches;
use mu_core::journal::file::FORMAT;
use mu_core::journal::migrate::{self as journal_migrate, State as JournalState};
use mu_core::world::{DirSnapshot, SnapEntry};
use mu_identity::private_file::{PrivatePathError, checked_dir, current_uid};
use mu_server::images::store::{self as pictures, FileState};
use mu_server::migrate::{self, STEPS, Step, old_form_text};
use mu_server::store::load_notices;

use crate::bootstrap::{HostServer, SERVER_ENV};
use crate::build_info::binary_mark;
use crate::config::ConfigArgs;
use crate::journal::{JournalArgs, default_pictures};
use crate::migrate_verb::{Found, LookError, Looked, Run, look, pending, probe, target};
use crate::server_config;
use crate::server_control::{Build, build_of};
use crate::socket::socket_dir;

const VERB: &str = "doctor";

/// The command that runs the migrations.
const MIGRATE: &str = "run mu migrate --apply";

/// Arguments of `mu doctor`.
#[derive(Clone, Debug, Args)]
pub struct DoctorArgs {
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
    /// Run each fix that mu can: the pending migrations, and the mode 0700 on the socket directory
    #[arg(long)]
    fix: bool,
}

/// The level of a finding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Level {
    Ok,
    Note,
    Problem,
}

impl Level {
    const fn word(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Note => "note",
            Self::Problem => "problem",
        }
    }
}

/// A fix that `--fix` can run for a finding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fix {
    /// The pending migrations, as `mu migrate --apply` runs them.
    Migrate,
    /// The mode 0700 on the socket directory.
    SocketMode,
}

/// One finding of one check.
#[derive(Debug)]
struct Finding {
    check: &'static str,
    level: Level,
    text: String,
    fix: Option<Fix>,
}

impl Finding {
    fn ok(check: &'static str, text: String) -> Self {
        Self {
            check,
            level: Level::Ok,
            text,
            fix: None,
        }
    }

    fn note(check: &'static str, text: String) -> Self {
        Self {
            check,
            level: Level::Note,
            text,
            fix: None,
        }
    }

    fn problem(check: &'static str, text: String, fix: Option<Fix>) -> Self {
        Self {
            check,
            level: Level::Problem,
            text,
            fix,
        }
    }
}

/// Runs `mu doctor`.
pub fn run(args: &DoctorArgs, matches: Option<&ArgMatches>) -> ExitCode {
    match doctor(args, matches) {
        Ok(code) => code,
        Err(LookError::Usage(text)) => {
            crate::report(&format_args!("mu {VERB}: {text}"));
            ExitCode::from(2)
        }
        Err(LookError::Failed(text)) => crate::fail(VERB, &text),
    }
}

fn doctor(args: &DoctorArgs, matches: Option<&ArgMatches>) -> Result<ExitCode, LookError> {
    let target = target(args.server.as_deref())?;
    let looked = look(probe(&target), &args.config, &args.journal, matches)?;
    let mut findings = checks(&target, &looked, STEPS);
    let mut out = String::new();
    if args.fix {
        let fixes: Vec<Fix> = findings.iter().filter_map(|finding| finding.fix).collect();
        // The mode goes first: a call of the server refuses a socket directory that is open.
        // A socket of another user can answer for the server, so no fix calls it. With no
        // server, the migrations call no socket and run.
        let foreign = fixes.contains(&Fix::SocketMode) && fix_socket_mode(&target, &mut out);
        let calls_server = matches!(looked.found, Found::Server { .. });
        if foreign && calls_server && fixes.contains(&Fix::Migrate) {
            crate::report(&format_args!(
                "mu {VERB}: the migrations wait, because another user owns the socket"
            ));
        } else if fixes.contains(&Fix::Migrate) {
            let mut run = Run::new(VERB);
            // A fix that fails prints its error, and the next fix still runs.
            if let Err(LookError::Usage(error) | LookError::Failed(error)) =
                pending(&target, &looked, true, &mut run)
            {
                crate::report(&format_args!("mu {VERB}: {error}"));
            }
            out.push_str(&mu_config::filter(&run.out, &mu_config::REPORT));
        }
        // A fix changes no path and starts or stops no server, so the second run looks at the
        // same files.
        findings = checks(&target, &looked, STEPS);
    }
    for finding in &findings {
        let text = mu_config::filter(&finding.text, &mu_config::STORE);
        let _ = writeln!(out, "{}: {}: {text}", finding.check, finding.level.word());
    }
    let printed = crate::print(VERB, &out);
    if findings
        .iter()
        .any(|finding| finding.level == Level::Problem)
    {
        Ok(ExitCode::from(1))
    } else {
        Ok(printed)
    }
}

/// Sets the mode 0700 on the socket directory of `target`. A socket in it that another user owns
/// was made while the directory was open, so the fix warns about it: the mode does not stop it.
/// It gives whether another user owns the socket.
fn fix_socket_mode(target: &HostServer, out: &mut String) -> bool {
    let dir = socket_dir(&target.socket);
    if let Err(error) = fs::set_permissions(dir, fs::Permissions::from_mode(0o700)) {
        crate::report(&format_args!("mu {VERB}: {}: {error}", dir.display()));
        return false;
    }
    let _ = writeln!(out, "{}: set the mode 0700", dir.display());
    if let Ok(metadata) = fs::symlink_metadata(&target.socket)
        && metadata.uid() != current_uid()
    {
        crate::report(&format_args!(
            "mu {VERB}: {}: user {} owns the socket, so another user can still answer on it: stop \
             the program that listens and remove the socket",
            target.socket.display(),
            metadata.uid()
        ));
        return true;
    }
    false
}

/// The findings of each check, in the order of the report.
fn checks(target: &HostServer, looked: &Looked, steps: &[Step]) -> Vec<Finding> {
    let mut findings = journal(looked);
    findings.push(pictures_file(default_pictures(
        std::env::var_os("XDG_CACHE_HOME"),
        std::env::var_os("HOME"),
    )));
    findings.extend(configuration(looked.config.as_deref(), steps));
    findings.push(socket(target));
    findings.push(server(target, &looked.found));
    findings
}

fn journal(looked: &Looked) -> Vec<Finding> {
    const CHECK: &str = "journal";
    let Some(path) = &looked.journal else {
        return vec![Finding::ok(CHECK, "a journal in memory".to_owned())];
    };
    let shown = path.display();
    let finding = match journal_migrate::state(path) {
        Ok(JournalState::Missing) => Finding::ok(
            CHECK,
            format!("{shown}: no journal yet, the server makes it in the format {FORMAT}"),
        ),
        Ok(JournalState::Current) => Finding::ok(CHECK, format!("{shown}: format {FORMAT}")),
        Ok(JournalState::Pending { from, to }) => Finding::problem(
            CHECK,
            format!("{shown}: format {from}, this build writes the format {to}: {MIGRATE}"),
            Some(Fix::Migrate),
        ),
        Ok(JournalState::TooNew { found, supported }) => Finding::problem(
            CHECK,
            format!(
                "{shown}: format {found}, a later format than this build reads ({supported}); no \
                 command fixes it: use a later build of mu"
            ),
            None,
        ),
        Ok(JournalState::NotAJournal) => Finding::problem(
            CHECK,
            format!("{shown}: not a journal file of mu; no command fixes it"),
            None,
        ),
        Err(error) => Finding::problem(CHECK, format!("{error}; no command fixes it"), None),
    };
    vec![finding]
}

fn pictures_file(path: Option<std::path::PathBuf>) -> Finding {
    const CHECK: &str = "pictures";
    let Some(path) = path else {
        return Finding::note(
            CHECK,
            "no cache directory: set XDG_CACHE_HOME or HOME to keep pictures".to_owned(),
        );
    };
    let shown = path.display();
    match pictures::state(&path) {
        Ok(FileState::Missing) => Finding::ok(
            CHECK,
            format!("{shown}: no file yet, the server makes it with the first picture"),
        ),
        Ok(FileState::Current) => Finding::ok(CHECK, format!("{shown}: current")),
        Ok(FileState::Older { found, supported }) => Finding::note(
            CHECK,
            format!("{shown}: format {found}, the server moves it to the format {supported}"),
        ),
        Ok(FileState::Later { found, supported }) => Finding::note(
            CHECK,
            format!(
                "{shown}: format {found}, a later format than this build reads ({supported}), so \
                 the server replaces it"
            ),
        ),
        Ok(FileState::NotAPicturesFile) => Finding::note(
            CHECK,
            format!("{shown}: not a pictures file, so the server replaces it"),
        ),
        Err(error) => Finding::note(CHECK, format!("{shown}: {error}")),
    }
}

/// The findings of the configuration directory `dir`: one for each bad file, with the text of
/// the server, and one for each file in an old form that still loads.
fn configuration(dir: Option<&Path>, steps: &[Step]) -> Vec<Finding> {
    const CHECK: &str = "configuration";
    // Only a path that does not exist counts as no directory. Any other path loads as the
    // server loads it, so a file or an error of the read is a problem.
    let Some(dir) = dir.filter(|dir| !absent(dir)) else {
        return vec![Finding::ok(
            CHECK,
            dir.map_or_else(
                || "no configuration directory".to_owned(),
                |dir| format!("{}: no directory", dir.display()),
            ),
        )];
    };
    let snapshot = match DirSnapshot::take(dir) {
        Ok(snapshot) => snapshot,
        Err(error) => {
            return vec![Finding::problem(
                CHECK,
                format!("{}: {error}; no command fixes it", dir.display()),
                None,
            )];
        }
    };
    let check = |entry: Option<&SnapEntry>| {
        server_config::check(Some(dir), entry, steps, |name| std::env::var_os(name))
            .map(drop)
            .map_err(|error| error.to_string())
    };
    let notices = load_notices(&snapshot, steps, &check);
    let planned = migrate::plan(&snapshot, steps);
    let mut findings: Vec<Finding> = notices
        .iter()
        .map(|notice| {
            let text = if notice.text.starts_with(&notice.path) {
                notice.text.clone()
            } else {
                format!("{}: {}", notice.path, notice.text)
            };
            // A file in an old form gets the fix, whatever the text of its notice says.
            if planned.iter().any(|file| file.path == notice.path) {
                Finding::problem(CHECK, text, Some(Fix::Migrate))
            } else {
                Finding::problem(
                    CHECK,
                    format!("{text}; no command fixes it: edit the file"),
                    None,
                )
            }
        })
        .collect();
    for file in planned {
        if !notices.iter().any(|notice| notice.path == file.path) {
            findings.push(Finding::problem(
                CHECK,
                format!("{}: {}", file.path, old_form_text(&file.steps)),
                Some(Fix::Migrate),
            ));
        }
    }
    if findings.is_empty() {
        findings.push(Finding::ok(
            CHECK,
            format!("{}: each file loads", dir.display()),
        ));
    }
    findings
}

fn socket(target: &HostServer) -> Finding {
    const CHECK: &str = "socket";
    let dir = socket_dir(&target.socket);
    let shown = dir.display();
    // The mode is only for the text: the rule is the one of checked_dir, as the server uses it.
    let mode = || {
        fs::symlink_metadata(dir).map_or_else(
            |_| "unknown".to_owned(),
            |metadata| format!("{:04o}", metadata.mode() & 0o7777),
        )
    };
    match checked_dir(dir, current_uid()) {
        Ok(()) => Finding::ok(CHECK, format!("{shown}: private, mode {}", mode())),
        Err(PrivatePathError::Io { source, .. })
            if source.kind() == std::io::ErrorKind::NotFound =>
        {
            Finding::ok(
                CHECK,
                format!("{shown}: no directory yet, the server makes it private"),
            )
        }
        Err(PrivatePathError::Io { source, .. }) => Finding::problem(
            CHECK,
            format!("{shown}: {source}; no command fixes it"),
            None,
        ),
        Err(PrivatePathError::NotADirectory(_)) => Finding::problem(
            CHECK,
            format!("{shown}: not a directory; no command fixes it"),
            None,
        ),
        Err(PrivatePathError::Owner { owner, .. }) => Finding::problem(
            CHECK,
            format!(
                "{shown}: user {owner} owns it, with the mode {}; no command fixes it: choose a \
                 socket in a directory of your own",
                mode()
            ),
            None,
        ),
        Err(PrivatePathError::Open { mode, .. }) => Finding::problem(
            CHECK,
            format!(
                "{shown}: the mode {mode:04o} gives access to other users: run mu doctor --fix"
            ),
            Some(Fix::SocketMode),
        ),
    }
}

/// Whether nothing is at `path`, through each link.
pub(crate) fn absent(path: &Path) -> bool {
    fs::metadata(path).is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound)
}

fn server(target: &HostServer, found: &Found) -> Finding {
    const CHECK: &str = "server";
    let socket = target.socket.display();
    match found {
        Found::Nothing => Finding::note(CHECK, format!("no server runs on {socket}")),
        Found::Silent(reason) => Finding::problem(
            CHECK,
            format!(
                "{reason}: something listens on {socket} and gives no good answer; no command \
                 fixes it: stop the program that listens"
            ),
            None,
        ),
        Found::Server { status, .. } => {
            let pid = status.process_id;
            match build_of(status, binary_mark()) {
                Build::Same => Finding::ok(
                    CHECK,
                    format!("process {pid} on {socket} runs the build of this mu"),
                ),
                Build::Different => Finding::problem(
                    CHECK,
                    format!(
                        "process {pid} on {socket} runs another build than this mu: run mu \
                         server restart"
                    ),
                    None,
                ),
                Build::Unknown => Finding::note(
                    CHECK,
                    format!(
                        "process {pid} on {socket}: mu cannot read one of the two binaries to \
                         compare the builds"
                    ),
                ),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use mu_server::migrate::FileKind;

    use super::*;

    const ECHO_MODE: Step = Step {
        name: "echo-mode",
        kind: FileKind::ClientLayer,
        find: |file| file.contains_key("echo_mode"),
        apply: |file| {
            if let Some(item) = file.remove("echo_mode") {
                file.insert("echo", item);
            }
        },
        sample: "echo_mode = \"hide\"\n",
    };

    #[test]
    fn a_file_in_an_old_form() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("clients")).unwrap();
        fs::write(
            dir.path().join("clients/global.toml"),
            "echo_mode = \"hide\"\n",
        )
        .unwrap();
        let findings = configuration(Some(dir.path()), &[ECHO_MODE]);
        let texts: Vec<&str> = findings
            .iter()
            .filter(|finding| finding.level == Level::Problem)
            .map(|finding| finding.text.as_str())
            .collect();
        assert!(
            texts.iter().any(|text| text.contains("clients/global.toml")
                && text.contains("echo-mode")
                && text.contains("mu migrate --apply")),
            "{texts:?}"
        );
    }
}
