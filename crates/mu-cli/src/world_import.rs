//! `mu world import`: reads the configuration of another client, and asks the server to add one
//! world for each character. A password goes only to the server, and no output holds it.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::{self, BufRead};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Subcommand};
use mu_client::{ClientError, Refusal};
use mu_core::import::beipmu::{self, Left, Note, PlannedWorld};
use mu_core::import::{Filter, Filtered, Side};
use mu_core::tls::{
    CHECK_TIMEOUT, CertificateCheck, Fingerprint, check_certificate, host_port, platform_verifier,
};
use mu_core::world::{character_path, game_path};
use mu_proto as proto;
use mu_proto::__buffa::oneof::new_login::Password as LoginPassword;

use crate::bootstrap::BootstrapArgs;
use crate::password;
use crate::reached::Reached;
use crate::world::{cannot_store, warn_failures};

/// Arguments of `mu world import`.
#[derive(Clone, Debug, Args)]
pub struct ImportArgs {
    #[command(subcommand)]
    source: Source,
}

/// The clients whose configuration `mu` can read.
#[derive(Clone, Debug, Subcommand)]
enum Source {
    /// Add one world for each character of a `BeipMU` configuration, with its password in the
    /// store of the server
    Beipmu(BeipmuArgs),
}

/// Arguments of `mu world import beipmu`.
#[derive(Clone, Debug, Args)]
struct BeipmuArgs {
    /// The configuration file of `BeipMU`, such as `Config.txt`
    file: PathBuf,
    /// Print the worlds that the file gives. Reach no server, and write nothing
    #[arg(long)]
    dry_run: bool,
    /// The type that each new game extends: a built-in type or a file of `types/`
    #[arg(long = "type", value_name = "TYPE", default_value = "tinymux", value_parser = clap::builder::NonEmptyStringValueParser::new())]
    kind: String,
    /// Import only the worlds whose name, such as `alpha-mush/aria`, matches this regex, with no
    /// regard to case. More than one can be given: a world is taken when any of them matches
    #[arg(long, value_name = "REGEX")]
    include: Vec<String>,
    /// Import no world whose name matches this regex, with no regard to case. It wins over
    /// `--include`. More than one can be given: a world is left out when any of them matches
    #[arg(long, value_name = "REGEX")]
    exclude: Vec<String>,
    #[command(flatten)]
    bootstrap: BootstrapArgs,
}

fn fail(error: &dyn std::fmt::Display) -> ExitCode {
    crate::fail("world", error)
}

fn warn(text: &dyn std::fmt::Display) {
    crate::warn("world", text);
}

/// Runs `mu world import`.
pub fn run(args: &ImportArgs) -> ExitCode {
    let Source::Beipmu(args) = &args.source;
    // A bad pattern stops the command before it reads the file.
    let filter = match Filter::new(&args.include, &args.exclude) {
        Ok(filter) => filter,
        Err(error) => return fail(&format!("--{} {error}", error.side)),
    };
    let file = args.file.display();
    let bytes = match std::fs::read(&args.file) {
        Ok(bytes) => bytes,
        Err(error) => return fail(&format!("{file}: {error}")),
    };
    let mut plan = match beipmu::plan(&bytes) {
        Ok(plan) => plan,
        Err(error) => return fail(&format!("{file}: {error}")),
    };
    let filtered = plan.retain(&filter);
    report_filter(&filtered);
    if plan.worlds.is_empty() {
        report(&plan.notes, plan.left, &BTreeSet::new());
        if filtered.left_out == 0 {
            warn(&format!("{file}: the file holds no world to import"));
        }
        return ExitCode::SUCCESS;
    }
    if args.dry_run {
        report(&plan.notes, plan.left, &BTreeSet::new());
        return crate::print_filtered("world", &preview(&plan.worlds));
    }
    match import(args, plan.worlds, &plan.notes, plan.left) {
        Ok(code) => code,
        Err(error) => fail(&error),
    }
}

/// Reports the notes of each world that does not exist yet, and what the file holds that no
/// world takes. A note of a world of `skipped` says nothing about the run.
fn report(notes: &[Note], left: Left, skipped: &BTreeSet<String>) {
    for note in notes {
        if note
            .world()
            .is_none_or(|world| !skipped.contains(world.as_str()))
        {
            warn(note);
        }
    }
    let counts: Vec<String> = [
        (left.triggers, "trigger", "triggers"),
        (left.aliases, "alias", "aliases"),
        (left.macros, "keyboard macro", "keyboard macros"),
        (left.puppets, "puppet", "puppets"),
    ]
    .into_iter()
    .filter(|(count, ..)| *count > 0)
    .map(|(count, one, more)| format!("{count} {}", if count == 1 { one } else { more }))
    .collect();
    if !counts.is_empty() {
        warn(&format!("not imported: {}", counts.join(", ")));
    }
}

/// Reports the patterns that matched no world or failed, and the count of the worlds that the
/// filter left out.
fn report_filter(filtered: &Filtered) {
    for (side, pattern, error) in &filtered.failed {
        let counts = match side {
            Side::Include => "no match",
            Side::Exclude => "a match",
        };
        warn(&format!(
            "--{side} {pattern:?}: a match failed ({error}), so it counts as {counts}"
        ));
    }
    for (side, pattern) in &filtered.unmatched {
        warn(&format!("--{side} {pattern:?} matches no world"));
    }
    match filtered.left_out {
        0 => {}
        1 => warn(&"left out by the filter: 1 world"),
        count => warn(&format!("left out by the filter: {count} worlds")),
    }
}

/// The lines of `--dry-run`: one for each world, with no name, template or password of a login.
fn preview(worlds: &[PlannedWorld]) -> String {
    worlds.iter().fold(String::new(), |mut text, world| {
        let _ = writeln!(
            text,
            "{}: {}{}, {}, {}",
            world.name,
            host_port(&world.host, world.port),
            if world.tls { ", tls" } else { "" },
            world.charset,
            if world.login.is_some() {
                "login"
            } else {
                "no login"
            },
        );
        text
    })
}

fn import(
    args: &BeipmuArgs,
    worlds: Vec<PlannedWorld>,
    notes: &[Note],
    left: Left,
) -> Result<ExitCode, String> {
    let (server, (listed, config_dir, store)) = Reached::first(&args.bootstrap, async |client| {
        Ok((
            client.list_worlds().await?,
            client.config_dir().await?,
            client.get_secret_store(None).await?,
        ))
    })?;
    // The files of a server on this machine tell what exists too, such as a game with no
    // character.
    let is_joined = server.is_joined();
    let config_dir = config_dir.filter(|_| !is_joined).map(PathBuf::from);
    let there = |path: &str| {
        config_dir
            .as_deref()
            // A file that cannot be checked counts as there, so the import changes nothing of it.
            .is_some_and(|dir: &Path| dir.join(path).try_exists().unwrap_or(true))
    };
    let listed: BTreeSet<String> = listed.into_iter().map(|world| world.name).collect();
    let listed_games: BTreeSet<&str> = listed
        .iter()
        .filter_map(|name| name.split_once('/'))
        .map(|(game, _)| game)
        .collect();
    let (skipped, added) = split(worlds, &store, |world| {
        listed.contains(world.name.as_str()) || there(&character_path(&world.name))
    });
    let added = added?;
    report(notes, left, &skipped);
    let mut lines = skipped.iter().fold(String::new(), |mut text, name| {
        let _ = writeln!(text, "{name}: exists, not changed");
        text
    });
    let printed = crate::print_filtered("world", &lines);
    let new_game = |world: &PlannedWorld| {
        !listed_games.contains(world.name.game()) && !there(&game_path(&world.name))
    };
    let new: BTreeSet<String> = added
        .iter()
        .filter(|world| new_game(world))
        .map(|world| world.name.game().to_owned())
        .collect();
    let pins = pins(&added, &new)?;
    let mut failed = false;
    for world in added {
        let name = world.name.to_string();
        let new = new.contains(world.name.game());
        let pin = pins.get(world.name.game()).copied();
        let request = request(world, new.then_some(args.kind.as_str()), pin);
        let added = server.store_call(async |client| match client.add_world(request).await {
            Err(ClientError::Refused {
                refusal: Refusal::AlreadyExists,
                ..
            }) if is_joined => Ok(None),
            added => added.map(Some),
        });
        match added {
            Ok(None) => {
                lines = format!("{name}: exists, not changed\n");
                failed |= crate::print_filtered("world", &lines) != ExitCode::SUCCESS;
            }
            Ok(Some(reply)) => {
                failed |= !reply.failures.is_empty();
                warn_failures(&reply.failures);
                lines = format!("{name}: added\n");
                failed |= crate::print_filtered("world", &lines) != ExitCode::SUCCESS;
            }
            Err(error) => {
                failed = true;
                warn(&format!("{name}: {error}"));
            }
        }
    }
    Ok(if failed { ExitCode::from(1) } else { printed })
}

/// The names of the worlds that exist, and the worlds to add. It gives no world to add when one
/// of them has a password and the server cannot store it.
fn split(
    worlds: Vec<PlannedWorld>,
    store: &proto::GetSecretStoreResponse,
    exists: impl Fn(&PlannedWorld) -> bool,
) -> (BTreeSet<String>, Result<Vec<PlannedWorld>, String>) {
    let (skipped, added): (Vec<_>, Vec<_>) = worlds.into_iter().partition(|world| exists(world));
    let skipped = skipped.iter().map(|world| world.name.to_string()).collect();
    let refusal = cannot_store(store).filter(|_| added.iter().any(|world| world.login.is_some()));
    let added = match refusal {
        Some(reason) => Err(format!("{reason}; nothing is imported")),
        None => Ok(added),
    };
    (skipped, added)
}

/// The pins that the user accepts for the new TLS games of `added`.
fn pins(
    added: &[PlannedWorld],
    new: &BTreeSet<String>,
) -> Result<BTreeMap<String, Fingerprint>, String> {
    let games: BTreeMap<&str, (&str, u16)> = added
        .iter()
        .filter(|world| world.tls && new.contains(world.name.game()))
        .map(|world| (world.name.game(), (world.host.as_str(), world.port)))
        .collect();
    let mut pins = BTreeMap::new();
    if games.is_empty() {
        return Ok(pins);
    }
    let runtime = tokio::runtime::Runtime::new().map_err(|error| error.to_string())?;
    let roots = platform_verifier();
    let mut input = io::stdin().lock();
    for (game, (host, port)) in games {
        let found = runtime.block_on(check_certificate(host, port, roots.clone(), CHECK_TIMEOUT));
        let name = format!("{game} ({})", host_port(host, port));
        if let Some(pin) = pin_step(&name, found, &mut input, &mut |text| warn(&text)) {
            pins.insert(game.to_owned(), pin);
        }
    }
    Ok(pins)
}

/// The pin of the game `name` whose certificate check gave `found`. Only the line `y` or `yes`
/// of `input` pins. `say` shows each text to the user.
fn pin_step(
    name: &str,
    found: CertificateCheck,
    input: &mut impl BufRead,
    say: &mut impl FnMut(&str),
) -> Option<Fingerprint> {
    match found {
        CertificateCheck::Trusted => None,
        CertificateCheck::Pinnable { fingerprint, cause } => {
            say(&format!(
                "{name}: the roots of the system do not trust the certificate: {cause}"
            ));
            say(&format!(
                "{name}: its SHA-256 fingerprint is {fingerprint}. Compare it with the \
                 fingerprint that the owner of the game gives"
            ));
            say(&format!("{name}: pin this certificate? Type y or yes"));
            let yes = match password::first_line(input, "answer") {
                Ok(line) => password::is_yes(&line),
                Err(error @ password::PromptError::Read { .. }) => {
                    say(&format!("{name}: {error}"));
                    false
                }
                Err(_) => false,
            };
            if !yes {
                say(&format!(
                    "{name}: no pin, so its worlds cannot connect until you pin the certificate"
                ));
            }
            yes.then_some(fingerprint)
        }
        CertificateCheck::Refused(reason) => {
            say(&format!("{name}: its worlds cannot connect: {reason}"));
            None
        }
        CertificateCheck::Unreached(reason) => {
            say(&format!("{name}: the certificate is not checked: {reason}"));
            None
        }
    }
}

/// The request that adds `world`. `new` is the type of a new game, or none for a game that
/// exists, whose own type, character set and pin stay.
fn request(
    world: PlannedWorld,
    new: Option<&str>,
    pin: Option<Fingerprint>,
) -> proto::AddWorldRequest {
    proto::AddWorldRequest {
        world: world.name.to_string(),
        host: Some(world.host),
        port: Some(u32::from(world.port)),
        tls: Some(world.tls),
        extends: new.map(str::to_owned),
        charset: new.map(|_| world.charset.to_owned()),
        tls_pin: new.and(pin).map(|pin| pin.to_string()),
        autoconnect: world.autoconnect,
        anti_idle: world
            .anti_idle
            .map(|line| proto::NewAntiIdle {
                command: line.command,
                seconds: line.seconds,
                ..Default::default()
            })
            .into(),
        login: world
            .login
            .map(|login| proto::NewLogin {
                name: login.name,
                password: Some(LoginPassword::Given(login.password.expose().to_owned())),
                template: Some(login.template),
                ..Default::default()
            })
            .into(),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pin and the texts of [`pin_step`] for `found` with `input` on stdin.
    fn step(found: CertificateCheck, input: &str) -> (Option<Fingerprint>, Vec<String>) {
        let mut said = Vec::new();
        let pin = pin_step("alpha", found, &mut input.as_bytes(), &mut |text| {
            said.push(text.to_owned());
        });
        (pin, said)
    }

    fn pinnable() -> CertificateCheck {
        CertificateCheck::Pinnable {
            fingerprint: Fingerprint::from_bytes([0xAB; 32]),
            cause: "unknown issuer".to_owned(),
        }
    }

    #[test]
    fn only_y_or_yes_pins() {
        let pin = Some(Fingerprint::from_bytes([0xAB; 32]));
        for input in ["y", "yes", "y\n", "yes\r\n"] {
            assert_eq!(step(pinnable(), input).0, pin, "{input:?}");
        }
        for input in ["", "\n", "n\n", "Y\n", "YES\n", "ye\n", "yess\n", " yes\n"] {
            assert_eq!(step(pinnable(), input).0, None, "{input:?}");
        }
    }

    /// The binary test of this refusal runs only off macOS, which always has a store.
    #[test]
    fn a_server_with_no_store_takes_no_password() {
        let file = "Version=1\nConnections.Shortcuts.Alpha\n{\nHost=h:1\n\
                    Characters.Aria.Connect=\"connect Aria made-up-pw\"\n}\n";
        let worlds = || beipmu::plan(file.as_bytes()).expect("a plan").worlds;
        let none = proto::GetSecretStoreResponse {
            reason: Some("no store".to_owned()),
            ..Default::default()
        };
        let added = |store, exists: bool| split(worlds(), store, |_| exists).1;
        let refusal = added(&none, false).expect_err("a refusal");
        assert!(
            refusal.ends_with("no store; nothing is imported"),
            "{refusal}"
        );
        let some = proto::GetSecretStoreResponse {
            store: Some("keychain".to_owned()),
            ..Default::default()
        };
        assert_eq!(added(&some, false).map(|added| added.len()), Ok(1));
        // A world that exists needs no store.
        assert_eq!(added(&none, true).map(|added| added.len()), Ok(0));
    }

    #[test]
    fn a_trusted_game_asks_nothing() {
        let (pin, said) = step(CertificateCheck::Trusted, "y\n");
        assert_eq!((pin, said), (None, Vec::new()));
    }

    #[test]
    fn a_refused_certificate_asks_nothing() {
        for found in [
            CertificateCheck::Refused("another name".to_owned()),
            CertificateCheck::Unreached("no answer".to_owned()),
        ] {
            let (pin, said) = step(found, "y\n");
            assert_eq!((pin, said.len()), (None, 1), "{said:?}");
        }
    }
}
