//! Command grammar of the `mu` binary.

pub mod backup_age;
pub mod backup_format;
pub mod bootstrap;
pub mod build_info;
pub mod client;
pub mod config;
pub mod config_file;
pub mod config_verb;
pub mod device_verb;
pub mod doctor_verb;
mod editor;
pub mod env_path;
mod field_verb;
pub mod join_verb;
pub mod joined;
pub mod journal;
pub mod journal_verb;
pub mod layout_verb;
pub mod migrate_verb;
pub mod name_offer;
pub mod pair_verb;
pub mod password;
mod print;
mod question;
pub mod reached;
pub mod remote;
pub mod restart;
pub mod secret_verb;
pub mod server;
pub mod server_config;
pub mod server_control;
pub mod socket;
mod surface_name;
pub mod surface_verb;
pub mod telemetry;
pub mod world;
pub mod world_import;

use std::io::{IsTerminal as _, Write};
use std::process::ExitCode;

use clap::{Args, CommandFactory, Parser, Subcommand};

pub use client::ClientArgs;
pub(crate) use mu_config::report;
pub use server::ServerArgs;

/// Writes `mu <verb>: <error>` to stderr and returns the status 1.
pub(crate) fn fail(verb: &str, error: &dyn std::fmt::Display) -> ExitCode {
    report(&format_args!("mu {verb}: {error}"));
    ExitCode::from(1)
}

/// Writes `mu <verb>: warning: <message>` to stderr.
pub(crate) fn warn(verb: &str, message: &dyn std::fmt::Display) {
    report(&format_args!("mu {verb}: warning: {message}"));
}

/// Writes `text` to stdout. A closed stdout is not an error of the verb, as it is not for
/// `--version`, but any other failed write fails the verb.
pub(crate) fn print(verb: &str, text: &str) -> ExitCode {
    print_to(&mut std::io::stdout(), verb, text)
}

/// Writes `text` to stdout as [`print`] does. If stdout is a terminal, each control character but
/// a line break and a tab becomes U+FFFD, as [`report`] writes it.
pub(crate) fn print_filtered(verb: &str, text: &str) -> ExitCode {
    if std::io::stdout().is_terminal() {
        print(verb, &mu_config::filter(text, &mu_config::REPORT))
    } else {
        print(verb, text)
    }
}

fn print_to(out: &mut impl Write, verb: &str, text: &str) -> ExitCode {
    match out.write_all(text.as_bytes()) {
        Err(error) if error.kind() != std::io::ErrorKind::BrokenPipe => fail(verb, &error),
        _ => ExitCode::SUCCESS,
    }
}

/// One server and many clients for MU* text games.
#[derive(Debug, Parser)]
#[command(
    name = "mu",
    version = build_info::version_line(),
    disable_help_subcommand = true,
    args_conflicts_with_subcommands = true
)]
pub struct Cli {
    /// The verb to run. `None` means the client.
    #[command(subcommand)]
    pub verb: Option<Verb>,

    /// Arguments of the client, for a command line with no verb.
    #[command(flatten)]
    pub client: ClientArgs,
}

/// The verbs of the `mu` binary.
#[derive(Debug, Subcommand)]
pub enum Verb {
    /// Start the terminal client (the default verb)
    Client(ClientArgs),
    /// Show the configuration of one client, or reload the directory, on a running server
    Config(config_verb::ConfigVerbArgs),
    /// List, show, rename, configure or revoke the devices of a server
    Device(device_verb::DeviceArgs),
    /// Pair this device with a server on another machine, with the link of mu pair
    Join(join_verb::JoinArgs),
    /// Back up the journal of a running server to a file, or restore a backup
    Journal(journal_verb::JournalVerbArgs),
    /// List, show, choose and change the layouts of a running server
    Layout(layout_verb::LayoutArgs),
    /// Forget a server that this device joined
    Leave(join_verb::LeaveArgs),
    /// Find what is wrong with the installation, and fix what mu can with --fix
    Doctor(doctor_verb::DoctorArgs),
    /// List the pending migrations of the journal and the configuration, and run them with --apply
    Migrate(migrate_verb::MigrateArgs),
    /// Pair a device on another machine with the server of this machine
    Pair(pair_verb::PairArgs),
    /// Set, list, remove and check the secrets of a running server
    Secret(secret_verb::SecretArgs),
    /// Run the server
    #[command(args_conflicts_with_subcommands = true)]
    Server(ServerArgs),
    /// List, show, rename, configure or remove the surfaces of the devices
    Surface(surface_verb::SurfaceArgs),
    /// Print the name and the version
    Version(VersionArgs),
    /// List, show, add and remove the configured worlds
    World(world::WorldArgs),
}

/// Arguments of `mu version`.
#[derive(Debug, Args)]
pub struct VersionArgs {
    /// Show the commit, the times and the compiler of the build
    #[arg(long)]
    verbose: bool,
}

/// Names of the verbs, read from the command definition.
#[must_use]
pub fn verb_names() -> Vec<String> {
    Cli::command()
        .get_subcommands()
        .map(|verb| verb.get_name().to_owned())
        .collect()
}

/// Runs the parsed command and returns the exit status of the process.
pub fn run(cli: Cli) -> ExitCode {
    run_with(cli, &clap::ArgMatches::default())
}

/// Runs the parsed command as [`run`] does. `matches` are the matches that `cli` came from, so a
/// verb can tell a value of the command line from one of a variable.
pub fn run_with(cli: Cli, matches: &clap::ArgMatches) -> ExitCode {
    match cli.verb {
        None => client::run(&cli.client),
        Some(Verb::Client(args)) => client::run(&args),
        Some(Verb::Config(args)) => config_verb::run(&args),
        Some(Verb::Device(args)) => device_verb::run(&args),
        Some(Verb::Join(args)) => join_verb::join(&args),
        Some(Verb::Leave(args)) => join_verb::leave(&args),
        Some(Verb::Pair(args)) => pair_verb::run(&args),
        Some(Verb::Journal(args)) => journal_verb::run(&args),
        Some(Verb::Layout(args)) => layout_verb::run(&args),
        Some(Verb::Doctor(args)) => doctor_verb::run(&args, matches.subcommand_matches("doctor")),
        Some(Verb::Migrate(args)) => {
            migrate_verb::run(&args, matches.subcommand_matches("migrate"))
        }
        Some(Verb::Secret(args)) => secret_verb::run(&args),
        Some(Verb::Server(args)) => server::run(&args),
        Some(Verb::Surface(args)) => surface_verb::run(&args),
        Some(Verb::World(args)) => world::run(&args),
        Some(Verb::Version(args)) if args.verbose => print("version", &build_info::verbose()),
        Some(Verb::Version(_)) => print("version", &Cli::command().render_long_version()),
    }
}

#[cfg(test)]
mod tests {
    use std::io::{self, ErrorKind};

    use super::*;

    /// A writer whose every write fails with `kind`.
    struct Failing(ErrorKind);

    impl Write for Failing {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(self.0.into())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn print_ignores_only_a_broken_pipe() {
        for (kind, status) in [
            (ErrorKind::BrokenPipe, ExitCode::SUCCESS),
            (ErrorKind::StorageFull, ExitCode::from(1)),
            (ErrorKind::PermissionDenied, ExitCode::from(1)),
        ] {
            assert_eq!(
                print_to(&mut Failing(kind), "test", "text"),
                status,
                "{kind}"
            );
        }
        assert_eq!(print_to(&mut Vec::new(), "test", "text"), ExitCode::SUCCESS);
    }
}
