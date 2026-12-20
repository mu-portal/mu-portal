//! The `mu` binary.

use std::process::ExitCode;

use clap::{CommandFactory as _, FromArgMatches as _};

fn main() -> ExitCode {
    let matches = mu_cli::Cli::command().get_matches();
    let cli = mu_cli::Cli::from_arg_matches(&matches).unwrap_or_else(|error| error.exit());
    mu_cli::run_with(cli, &matches)
}
