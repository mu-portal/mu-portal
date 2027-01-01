//! The verb `mu world`: the configured worlds, read from the files with no server, and the
//! add and the remove of a world through the server.

use mu_proto::__buffa::oneof::new_login::Password as LoginPassword;
use std::fmt::Write as _;
use std::io::Read as _;
use std::process::ExitCode;
use std::sync::Arc;

use clap::{Args, Subcommand};
use mu_core::rules::{Route, RuleState};
use mu_core::world::{Entry, FIELD_PATHS, LayerOrigin, Script};
use mu_core::{
    Found, Framer as _, Hook, IDLE_LINE_BREAK_ERROR, IdleSend, Inbound, KeepaliveMode,
    LINE_BREAK_ERROR, LineFramer, LuaHost, NameFinder, Note, NoteKind, Origin, PlayerLine,
    PlayerSend, Reconnect, ReconnectMode, ResolvedWorld, run_idle_hooks, run_player_hooks,
};

use clap::CommandFactory as _;
use mu_config::ansi::plain;
use mu_config::line_style::{Span, StyleFinder};
use mu_config::{PlayerName, STORE, WorldName, filter};
use mu_core::secret::SecretRef;
use mu_proto as proto;

use crate::bootstrap::BootstrapArgs;
use crate::config::ConfigArgs;
use crate::config_verb::world_lines;
use crate::password::{self, PromptError};
use crate::reached::{Reached, reached};
use crate::world_import::{self, ImportArgs};

/// Arguments of `mu world`.
#[derive(Clone, Debug, Args)]
pub struct WorldArgs {
    #[command(subcommand)]
    command: WorldCommand,
}

/// The commands of `mu world`.
#[derive(Clone, Debug, Subcommand)]
enum WorldCommand {
    /// Print the name of each configured world
    List {
        /// Ask the running server, and print what it holds for each world as a JSON array
        #[arg(long)]
        json: bool,
        #[command(flatten)]
        config: ConfigArgs,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Print a resolved world as TOML, with the source of each field
    Show {
        /// The name of the world, `<game>/<character>`
        #[arg(value_name = "WORLD")]
        world: String,
        #[command(flatten)]
        config: ConfigArgs,
    },
    /// Read lines from stdin as lines from the game of a world, and print the streams of each
    Match {
        /// The name of the world, `<game>/<character>`
        #[arg(value_name = "WORLD")]
        world: String,
        /// Run no line rule: print the name of the player that `names.patterns` or a row of `names.who`
        /// finds in each line
        #[arg(long)]
        names: bool,
        /// Run no line rule: print the other persons of a page that `names.pages` finds in each
        /// line, joined by `+`
        #[arg(long, conflicts_with = "names")]
        pages: bool,
        /// Print the texts of each line that a line rule styles, not its streams: the name of the
        /// rule, the start and the end of the text, and the style.
        #[arg(long, conflicts_with_all = ["names", "pages"])]
        styles: bool,
        /// Print the ways of `notify` for each line, not its streams
        #[arg(long, conflicts_with_all = ["names", "pages", "styles"])]
        notify: bool,
        #[command(flatten)]
        config: ConfigArgs,
    },
    /// Read lines from stdin as lines of input for a world, run its scripts on each, and print
    /// what the game gets. A terminal shows each control character but a tab as U+FFFD
    Input {
        /// The name of the world, `<game>/<character>`
        #[arg(value_name = "WORLD")]
        world: String,
        /// Read no stdin: run the idle functions once on `anti_idle.command`, and print the
        /// anti-idle line that the game gets
        #[arg(long)]
        idle: bool,
        #[command(flatten)]
        config: ConfigArgs,
    },
    /// Ask the server to write a new world, and its game if the game is new
    Add(AddArgs),
    /// Add the worlds of the configuration of another client
    Import(ImportArgs),
    /// Ask for a new password of a world, and ask the server to write it over the item that it
    /// made for the world
    PasswordSet {
        /// The name of the world, `<game>/<character>`
        #[arg(value_name = "WORLD")]
        world: WorldName,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Ask the server to delete the character file of a world, the scripts of its character, and
    /// the item of the password that the server made for it
    Remove {
        /// The name of the world, `<game>/<character>`
        #[arg(value_name = "WORLD")]
        world: WorldName,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Ask the server to give a disconnected world a new name. The world keeps its scripts, the
    /// item of its password that the server made, its layout entries, the key bindings that
    /// name it, its place in the lists `worlds` of the layout files, and its history
    Rename {
        /// The name of the world, `<game>/<character>`
        old: WorldName,
        /// The new name of the world, `<game>/<character>`
        new: WorldName,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
}

/// Arguments of `mu world add`.
#[derive(Clone, Debug, Args)]
struct AddArgs {
    /// The name of the world, `<game>/<character>`
    #[arg(value_name = "WORLD")]
    world: WorldName,
    /// The host of a new game. For a game that exists, it must equal the host of the world
    #[arg(long)]
    host: Option<String>,
    /// The port of a new game. For a game that exists, it must equal the port of the world
    #[arg(long)]
    port: Option<u16>,
    /// Connect with TLS, or not with `--tls=false`. For a game that exists, it must equal the
    /// value of the world
    #[arg(long, num_args = 0..=1, require_equals = true, default_missing_value = "true", value_name = "BOOL")]
    tls: Option<bool>,
    /// The type that a new game extends: a built-in type or a file of `types/`. For a game that
    /// exists, it must equal the `extends` of the game file
    #[arg(long = "type", value_name = "TYPE", value_parser = clap::builder::NonEmptyStringValueParser::new())]
    kind: Option<String>,
    /// The login name of the character. Without --secret, the add asks for the password, and
    /// the server stores it
    #[arg(long, value_name = "NAME")]
    login_name: Option<String>,
    /// Where the password is: `env:<NAME>`, `keychain:<service>/<account>` or
    /// `op://<vault>/<item>/<field>`, never the password itself. The add then asks nothing
    #[arg(
        long,
        value_name = "REF",
        requires = "login_name",
        allow_hyphen_values = true
    )]
    secret: Option<String>,
    #[command(flatten)]
    bootstrap: BootstrapArgs,
}

fn fail(error: &dyn std::fmt::Display) -> ExitCode {
    crate::fail("world", error)
}

/// The worlds of the running server as one JSON array, in the order of the names. Each entry
/// holds the name, the id and the state of a world.
fn listed_as_json(bootstrap: &BootstrapArgs) -> Result<String, String> {
    let server = bootstrap.server()?;
    let mut worlds =
        crate::remote::call(&server, |client| async move { client.list_worlds().await })?;
    worlds.sort_by(|a, b| a.name.cmp(&b.name));
    let entries = worlds
        .iter()
        .map(listed_entry)
        .collect::<Result<Vec<serde_json::Value>, String>>()?;
    let mut text = serde_json::to_string_pretty(&entries).map_err(|error| error.to_string())?;
    text.push('\n');
    Ok(text)
}

/// The entry of `world` in the JSON list. A server of an older version of mu gives no id, and a
/// list with an empty id is of no use to a reader, so that is an error.
fn listed_entry(world: &mu_proto::World) -> Result<serde_json::Value, String> {
    let state = world
        .state
        .as_known()
        .and_then(mu_server::convert::state_of);
    let state = state.ok_or_else(|| {
        format!(
            "{}: the server gave a state that this version of mu does not know",
            filter(&world.name, &STORE)
        )
    })?;
    if world.id.is_empty() {
        return Err(format!(
            "{}: the server gave no id, {}",
            filter(&world.name, &STORE),
            mu_client::NO_ID
        ));
    }
    Ok(serde_json::json!({
        "name": world.name,
        "id": world.id,
        "state": state.name(),
    }))
}

/// Runs `mu world`.
pub fn run(args: &WorldArgs) -> ExitCode {
    match &args.command {
        WorldCommand::List {
            json: true,
            bootstrap,
            ..
        } => match listed_as_json(bootstrap) {
            Ok(text) => crate::print("world", &text),
            Err(error) => fail(&error),
        },
        // With no flag, the verb reads the files and calls no server.
        WorldCommand::List { config, .. } => match config.worlds("world") {
            Ok(worlds) => crate::print(
                "world",
                &worlds.iter().fold(String::new(), |mut text, world| {
                    let _ = writeln!(text, "{}", world.name);
                    text
                }),
            ),
            Err(error) => fail(&error),
        },
        WorldCommand::Show {
            world: world_name,
            config,
        } => match world_of(config, world_name).map(|world| render(&world)) {
            Ok(Ok(text)) => crate::print("world", &text),
            Ok(Err(error)) => fail(&error),
            Err(code) => code,
        },
        WorldCommand::Match {
            world: world_name,
            names,
            pages,
            styles,
            notify,
            config,
        } => match world_of(config, world_name) {
            Ok(world) if *names => run_match_names(&world, |found| {
                found
                    .names
                    .first()
                    .or_else(|| found.listed.first())
                    .map_or_else(String::new, |name| name.as_str().to_owned())
            }),
            Ok(world) if *pages => {
                // The server leaves out the login name too.
                let login = world.login_name().map(|name| name.key());
                run_match_names(&world, |found| {
                    let names: Vec<&str> = found
                        .pages
                        .iter()
                        .filter(|name| Some(name.key()) != login)
                        .map(PlayerName::as_str)
                        .collect();
                    names.join("+")
                })
            }
            Ok(world) if *styles => run_match_styles(&world),
            Ok(world) if *notify => run_match(&world, |route| route.ways.to_string()),
            Ok(world) => run_match(&world, |route| route.streams.to_string()),
            Err(code) => code,
        },
        WorldCommand::Input {
            world: world_name,
            idle,
            config,
        } => match world_of(config, world_name) {
            Ok(world) if *idle => run_idle_input(&world),
            Ok(world) => run_input(&world),
            Err(code) => code,
        },
        WorldCommand::Add(args) => add(args),
        WorldCommand::Import(args) => world_import::run(args),
        WorldCommand::PasswordSet { world, bootstrap } => password(world, bootstrap),
        WorldCommand::Remove { world, bootstrap } => remove(world, bootstrap),
        WorldCommand::Rename {
            old,
            new,
            bootstrap,
        } => rename(old, new, bootstrap),
    }
}

/// The usage error `message` of `mu world add`, with its usage. It holds no value of a secret.
fn add_usage(message: &str) -> ExitCode {
    let mut cli = crate::Cli::command();
    cli.build();
    let command = cli
        .find_subcommand_mut("world")
        .and_then(|world| world.find_subcommand_mut("add"))
        .expect("mu world add is a verb");
    let error = command.error(clap::error::ErrorKind::ValueValidation, message);
    // A failed print of the error leaves the exit status, as for any usage error of clap.
    let _ = error.print();
    ExitCode::from(2)
}

fn add(args: &AddArgs) -> ExitCode {
    if let Some(secret) = &args.secret
        && secret.parse::<SecretRef>().is_err()
    {
        return add_usage(
            "--secret takes only a secret reference: env:<NAME>, keychain:<service>/<account> or op://<vault>/<item>/<field>, never a password",
        );
    }
    let mut request = proto::AddWorldRequest {
        world: args.world.to_string(),
        host: args.host.clone(),
        port: args.port.map(u32::from),
        tls: args.tls,
        extends: args.kind.clone(),
        ..Default::default()
    };
    let Some(name) = args.login_name.clone() else {
        return added(reached(&args.bootstrap, async |client| {
            client.add_world(request).await
        }));
    };
    if let Some(secret) = args.secret.clone() {
        request.login = Some(new_login(name, LoginPassword::Secret(secret))).into();
        return added(reached(&args.bootstrap, async |client| {
            client.add_world(request).await
        }));
    }
    // The server says whether it can store a password before the verb asks for one.
    let (server, store) = match Reached::first(&args.bootstrap, async |client| {
        client.get_secret_store(None).await
    }) {
        Ok(reached) => reached,
        Err(error) => return fail(&error),
    };
    if let Some(reason) = cannot_store(&store) {
        return fail(&format!(
            "{reason}; give --secret with a secret reference instead"
        ));
    }
    let password = match password::ask("password", args.world.as_str()) {
        Ok(password) => password,
        Err(PromptError::Empty(_)) => {
            return add_usage(
                "stdin gave no password: give the password on stdin, or --secret with a secret reference",
            );
        }
        Err(error) => return fail(&error),
    };
    request.login = Some(new_login(name, LoginPassword::Given(password))).into();
    added(server.store_call(async |client| client.add_world(request).await))
}

fn new_login(name: String, password: LoginPassword) -> proto::NewLogin {
    proto::NewLogin {
        name,
        password: Some(password),
        ..Default::default()
    }
}

fn password(name: &WorldName, bootstrap: &BootstrapArgs) -> ExitCode {
    let (server, world) = match Reached::world(bootstrap, name) {
        Ok(reached) => reached,
        Err(error) => return fail(&error),
    };
    // The server reads the item of the world to answer, so the answer waits as a store call.
    let store = match server.store_call(async |client| client.get_secret_store(Some(&world)).await)
    {
        Ok(store) => store,
        Err(error) => return fail(&error),
    };
    if store.store.is_none() {
        return fail(&format!("{name}: {}", store.reason.unwrap_or_default()));
    }
    let password = match password::ask("password", name.as_str()) {
        Ok(password) => password,
        Err(error) => return fail(&error),
    };
    match server.store_call(async |client| client.set_world_password(&world, password).await) {
        Ok(_) => crate::print("world", &format!("{name}: password changed\n")),
        Err(error) => fail(&error),
    }
}

/// Why a server with the store `store` cannot store a password, or none if it can.
pub(crate) fn cannot_store(store: &proto::GetSecretStoreResponse) -> Option<String> {
    store.store.is_none().then(|| {
        format!(
            "the server cannot store a password: {}",
            store.reason.as_deref().unwrap_or_default()
        )
    })
}

/// Writes each notice of a write that the server made to stderr, as a warning.
pub(crate) fn warn_notices(notices: &[proto::Notice]) {
    for notice in notices {
        crate::warn("world", &notice.text);
    }
}

/// The exit code of an add that answered `reply`, after its lines are printed.
fn added(reply: Result<proto::AddWorldResponse, String>) -> ExitCode {
    match reply {
        Ok(reply) => {
            warn_notices(&reply.failures);
            let mut lines = reply.written.iter().fold(String::new(), |mut text, path| {
                let _ = writeln!(text, "{}", filter(path, &STORE));
                text
            });
            lines.push_str(&world_lines(
                reply.world.as_option().map_or(&[], std::slice::from_ref),
            ));
            finished(crate::print("world", &lines), &reply.failures)
        }
        Err(error) => fail(&error),
    }
}

fn remove(name: &WorldName, bootstrap: &BootstrapArgs) -> ExitCode {
    let (server, world) = match Reached::world(bootstrap, name) {
        Ok(reached) => reached,
        Err(error) => return fail(&error),
    };
    match server.store_call(async |client| client.remove_world(&world).await) {
        Ok(reply) => {
            warn_notices(&reply.failures);
            finished(
                crate::print(
                    "world",
                    &world_lines(reply.world.as_option().map_or(&[], std::slice::from_ref)),
                ),
                &reply.failures,
            )
        }
        Err(error) => fail(&error),
    }
}

fn rename(old: &WorldName, new: &WorldName, bootstrap: &BootstrapArgs) -> ExitCode {
    let (server, world) = match Reached::world(bootstrap, old) {
        Ok(reached) => reached,
        Err(error) => return fail(&error),
    };
    let reply = server.store_call(async |client| client.rename_world(&world, new.as_str()).await);
    match reply {
        Ok(reply) => {
            warn_notices(&reply.unmatched);
            warn_notices(&reply.failures);
            let mut lines = reply.written.iter().fold(String::new(), |mut text, path| {
                let _ = writeln!(text, "{}", filter(path, &STORE));
                text
            });
            if let Some(change) = reply.world.as_option() {
                let _ = writeln!(lines, "{old}: renamed to {}", filter(&change.world, &STORE));
            }
            finished(crate::print("world", &lines), &reply.failures)
        }
        Err(error) => fail(&error),
    }
}

/// The exit code of a verb that printed with `printed`: 1 if the server sent a failure.
fn finished(printed: ExitCode, failures: &[proto::Notice]) -> ExitCode {
    if failures.is_empty() {
        printed
    } else {
        ExitCode::from(1)
    }
}

/// The configured world `name`, or the exit code after the failure is reported.
fn world_of(config: &ConfigArgs, name: &str) -> Result<ResolvedWorld, ExitCode> {
    let worlds = config.worlds("world").map_err(|error| fail(&error))?;
    worlds
        .into_iter()
        .find(|world| world.name.as_str() == name)
        .ok_or_else(|| fail(&format!("{name}: no configured world has this name")))
}

/// The lines of the whole of stdin, or the exit code after the failure is reported. The last
/// line needs no line break.
fn stdin_lines() -> Result<Vec<String>, ExitCode> {
    let mut input = Vec::new();
    if let Err(error) = std::io::stdin().read_to_end(&mut input) {
        return Err(fail(&format!("stdin: {error}")));
    }
    if !input.is_empty() && !input.ends_with(b"\n") {
        input.push(b'\n');
    }
    let lines = LineFramer::new().feed(&input).into_iter();
    Ok(lines
        .filter_map(|inbound| match inbound {
            Inbound::Line(line) => Some(line),
            _ => None,
        })
        .collect())
}

/// Reports `notes` on stderr, and tells whether one of them is a script that did not load.
fn report_notes(notes: Vec<Note>) -> bool {
    let mut failed_load = false;
    for note in notes {
        match note {
            Note::Error { kind, text } => {
                failed_load |= kind == NoteKind::Load;
                crate::warn("world", &text);
            }
            Note::Log {
                script,
                level,
                text,
            } => crate::warn(
                "world",
                &format!("script {script}: {}: {text}", level.name()),
            ),
        }
    }
    failed_load
}

/// Loads the scripts of `world` for a verb that asks no server. Only the journal of a server
/// gives the id of a world, so `mu.world.id` holds the id of no world there, which is 26 zeros.
fn load_with_no_server(world: &ResolvedWorld) -> (LuaHost, Vec<Note>) {
    LuaHost::load(
        world,
        &mu_core::IdCell::fixed(world.name.clone(), mu_core::Ulid::nil()),
    )
}

/// Runs `mu world input`: one Lua state for the whole of stdin, and the origin `player`.
fn run_input(world: &ResolvedWorld) -> ExitCode {
    let lines = match stdin_lines() {
        Ok(lines) => lines,
        Err(code) => return code,
    };
    let (host, notes) = load_with_no_server(world);
    let failed_load = report_notes(notes);
    let hooks: [Arc<dyn Hook>; 1] = [Arc::new(host)];
    let mut text = String::new();
    for line in &lines {
        let line = PlayerLine {
            text: line,
            origin: Origin::Player,
        };
        let mut notes = Vec::new();
        let send = run_player_hooks(&hooks, line, &mut notes);
        report_notes(notes);
        match send {
            PlayerSend::Line(line) => {
                let _ = writeln!(text, "{line}");
            }
            PlayerSend::Gagged => {}
            PlayerSend::Refused { reason, line } => {
                crate::warn("world", &format!("{reason}: {line}"));
            }
            PlayerSend::LineBreak => crate::warn("world", &LINE_BREAK_ERROR),
        }
    }
    let printed = crate::print_filtered("world", &text);
    if failed_load {
        ExitCode::from(1)
    } else {
        printed
    }
}

/// Runs `mu world input --idle`: the idle functions once on `anti_idle.command`, whatever the
/// mode of `anti_idle`. A skip prints nothing.
fn run_idle_input(world: &ResolvedWorld) -> ExitCode {
    let Some(command) = world.anti_idle.command() else {
        crate::warn(
            "world",
            &format_args!("{}: anti_idle.command: no layer sets it", world.name),
        );
        return ExitCode::from(1);
    };
    let (host, notes) = load_with_no_server(world);
    let failed_load = report_notes(notes);
    let hooks: [Arc<dyn Hook>; 1] = [Arc::new(host)];
    let mut notes = Vec::new();
    let send = run_idle_hooks(&hooks, command, &mut notes);
    report_notes(notes);
    let text = match send {
        IdleSend::Line(line) => format!("{line}\n"),
        IdleSend::Skip => String::new(),
        IdleSend::LineBreak => {
            crate::warn("world", &IDLE_LINE_BREAK_ERROR);
            String::new()
        }
    };
    let printed = crate::print_filtered("world", &text);
    if failed_load {
        ExitCode::from(1)
    } else {
        printed
    }
}

/// Runs `mu world match`, also with `--notify`: one state of the rules for the whole of stdin.
/// `field` gives the first field of each line from its route.
fn run_match(world: &ResolvedWorld, field: impl Fn(&Route) -> String) -> ExitCode {
    let lines = match stdin_lines() {
        Ok(lines) => lines,
        Err(code) => return code,
    };
    let mut state = RuleState::default();
    let mut text = String::new();
    for line in lines {
        let route = state.route(&world.rules, &line, world.match_kib);
        for error in &route.errors {
            crate::warn("world", error);
        }
        let _ = writeln!(text, "{}\t{line}", field(&route));
    }
    crate::print("world", &text)
}

/// Runs `mu world match --names` or `--pages`: one state of the patterns for the whole of stdin.
/// `field` gives the first field of each line from what the patterns found. `--names` prints a
/// name of the own character too.
fn run_match_names(world: &ResolvedWorld, field: impl Fn(&Found) -> String) -> ExitCode {
    let lines = match stdin_lines() {
        Ok(lines) => lines,
        Err(code) => return code,
    };
    let mut finder = NameFinder::default();
    let mut text = String::new();
    for line in lines {
        let found = finder.line(&world.name, &world.names, world.match_kib, &line);
        for error in &found.errors {
            crate::warn("world", error);
        }
        let _ = writeln!(text, "{}\t{line}", field(&found));
    }
    crate::print_filtered("world", &text)
}

/// Runs `mu world match --styles`: one finder of the styles for the whole of stdin. Each line is a
/// pass of its own, so the times of two lines do not add up.
fn run_match_styles(world: &ResolvedWorld) -> ExitCode {
    let lines = match stdin_lines() {
        Ok(lines) => lines,
        Err(code) => return code,
    };
    let mut finder = StyleFinder::new(
        world.rules.styles(world.match_kib),
        "for the rest of this call",
    );
    let mut text = String::new();
    for line in lines {
        let plain = plain(&line);
        finder.start_pass();
        let spans = finder.line(&plain);
        for error in finder.take_errors() {
            crate::warn("world", &error);
        }
        let _ = writeln!(text, "{}\t{line}", styles_field(&finder, &plain, &spans));
    }
    crate::print_filtered("world", &text)
}

/// The first field of a line of `mu world match --styles`: each of `spans` as the name of its rule,
/// its place in the characters of `plain`, and its style.
fn styles_field(finder: &StyleFinder, plain: &str, spans: &[Span]) -> String {
    let place = |byte: usize| plain[..byte].chars().count();
    spans
        .iter()
        .filter_map(|span| {
            let rule = finder.rules().rules.get(span.rule)?;
            let style = rule.style.as_ref()?;
            let (start, end) = (place(span.bytes.start), place(span.bytes.end));
            Some(format!("{} {start}-{end} {style}", rule.name))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The world as TOML. Each field ends with a comment that names its source, and each rule
/// and each script has a comment line with its source above it. The fields come in the order
/// of [`FIELD_PATHS`], the rules in the order of the check, and the scripts in their run order. A
/// field with no recorded source has the comment `unknown`.
///
/// # Errors
///
/// The name of a rule or a script that does not serialize as TOML, and why.
pub fn render(world: &ResolvedWorld) -> Result<String, String> {
    let mut text = String::new();
    let mut table = "";
    for path in FIELD_PATHS {
        let Some(value) = value_of(world, path) else {
            continue;
        };
        let (head, key) = path.split_once('.').unwrap_or(("", path));
        if head != table {
            let _ = write!(text, "\n[{head}]\n");
            table = head;
        }
        let source = world
            .sources
            .get(*path)
            .map_or_else(|| "unknown".to_owned(), ToString::to_string);
        let _ = writeln!(text, "{key} = {value} # {source}");
    }
    for entry in world.rules.entries() {
        text.push_str(&render_rule(entry)?);
    }
    for script in &world.scripts {
        text.push_str(&render_script(script)?);
    }
    Ok(text)
}

/// The value of the field at `path`, or `None` when the world does not have its table.
fn value_of(world: &ResolvedWorld, path: &str) -> Option<toml::Value> {
    let login = world.login.as_ref();
    let keepalive = world.keepalive.as_ref();
    let backoff = match &world.reconnect {
        Reconnect::Backoff(backoff) => Some(backoff),
        Reconnect::Off => None,
    };
    Some(match path {
        "host" => world.host.clone().into(),
        "port" => i64::from(world.port).into(),
        "tls.enabled" => world.tls.enabled().into(),
        "tls.pin" => world.tls.pin()?.to_string().into(),
        "autoconnect" => world.autoconnect.into(),
        "charset" => world.charset.name().to_ascii_lowercase().into(),
        "columns" => i64::from(world.columns).into(),
        "rows" => i64::from(world.rows).into(),
        "match_kib" => i64::from(world.match_kib.kib()).into(),
        "line_break" => world.line_break.as_ref()?.as_str().into(),
        "quit_pattern" => world.quit_pattern.as_ref()?.regex().as_str().into(),
        "login.template" => login?.template().into(),
        "login.name" => login?.name().into(),
        "login.secret" => login?.secret().to_string().into(),
        "keepalive.mode" => toml::Value::try_from(if keepalive.is_some() {
            KeepaliveMode::Idle
        } else {
            KeepaliveMode::Off
        })
        .ok()?,
        "keepalive.seconds" => i64::from(keepalive?.seconds()).into(),
        "anti_idle.mode" => toml::Value::try_from(world.anti_idle.mode()).ok()?,
        "anti_idle.command" => world.anti_idle.command()?.into(),
        "anti_idle.seconds" => i64::from(world.anti_idle.seconds()).into(),
        "reconnect.mode" => toml::Value::try_from(match world.reconnect {
            Reconnect::Backoff(_) => ReconnectMode::Backoff,
            Reconnect::Off => ReconnectMode::Off,
        })
        .ok()?,
        "reconnect.initial" => i64::from(backoff?.initial()).into(),
        "reconnect.max" => i64::from(backoff?.max()).into(),
        "reconnect.attempts" => i64::from(backoff?.attempts()).into(),
        "reconnect.secret_factor" => i64::from(backoff?.secret_factor()).into(),
        "reconnect.secret_max" => i64::from(backoff?.secret_max()).into(),
        "names.commands" => world.names.commands().to_vec().into(),
        "names.patterns" => world
            .names
            .patterns()
            .iter()
            .map(|pattern| pattern.as_str().to_owned())
            .collect::<Vec<_>>()
            .into(),
        "names.reply" => world.names.reply().as_str().into(),
        "names.pages" => world
            .names
            .pages()
            .iter()
            .map(|pattern| pattern.as_str().to_owned())
            .collect::<Vec<_>>()
            .into(),
        "names.who.command" => world.names.who()?.command().into(),
        "names.who.first" => world.names.who()?.first().as_str().into(),
        "names.who.row" => world.names.who()?.row().as_str().into(),
        "names.who.last" => world.names.who()?.last().as_str().into(),
        "names.who.auto" => world.names.who()?.auto().into(),
        "images.mode" => toml::Value::try_from(world.images).ok()?,
        "quote.prefix" => world.quote.prefix().into(),
        "quote.escape" => world
            .quote
            .escape()
            .iter()
            .map(|(character, text)| (character.to_string(), text.clone().into()))
            .collect::<toml::Table>()
            .into(),
        "quote.max_bytes" => i64::from(world.quote.max_bytes()).into(),
        "quote.wait_ms" => i64::from(world.quote.wait_ms()).into(),
        "quote.header" => world.quote.header().into(),
        "quote.footer" => world.quote.footer().into(),
        "quote.exclude" => world
            .quote
            .exclude()
            .iter()
            .map(|pattern| pattern.as_str().to_owned())
            .collect::<Vec<_>>()
            .into(),
        "ic.commands" => world.ic.commands().to_vec().into(),
        "ic.answer_ms" => i64::from(world.ic.answer_ms()).into(),
        "ic.login_ms" => i64::from(world.ic.login_ms()).into(),
        _ => return None,
    })
}

/// The rule of `entry` as the table `[rules.<name>]`.
fn render_rule(entry: &Entry) -> Result<String, String> {
    let rule = toml::Table::from_iter([(entry.name.clone(), entry.table.clone().into())]);
    render_entry("rules", &entry.name, rule.into(), &entry.origin)
}

/// The name of `script` as an entry of the array `[[scripts]]`.
fn render_script(script: &Script) -> Result<String, String> {
    let entry = toml::Table::from_iter([("name".to_owned(), script.name.clone().into())]);
    render_entry("scripts", &script.name, vec![entry].into(), &script.origin)
}

/// `value` under the key `kind` as its own document, under a comment with its source.
fn render_entry(
    kind: &str,
    name: &str,
    value: toml::Value,
    origin: &LayerOrigin,
) -> Result<String, String> {
    let document = toml::Table::from_iter([(kind.to_owned(), value)]);
    let body = toml::to_string(&document).map_err(|error| format!("{kind} {name}: {error}"))?;
    Ok(format!("\n# {origin}\n{body}"))
}

#[cfg(test)]
mod tests {
    use mu_core::{
        AntiIdle, AntiIdleMode, Keepalive, LineBreak, Login, Names, QuitPattern, TlsSettings,
        WhoFields,
    };

    use super::*;

    #[test]
    fn an_entry_of_a_server_that_gives_no_id() {
        let listed = |id: &str| mu_proto::World {
            name: "alpha/aria".to_owned(),
            id: id.to_owned(),
            state: mu_proto::WorldState::WORLD_STATE_DISCONNECTED.into(),
            ..Default::default()
        };
        let id = "01ARZ3NDEKTSV4RRFFQ69G5FAV";
        let entry = listed_entry(&listed(id)).unwrap();
        assert_eq!(entry["id"], id);
        let error = listed_entry(&listed("")).unwrap_err();
        assert!(
            error.starts_with("alpha/aria: the server gave no id"),
            "{error}"
        );
    }

    #[test]
    fn each_field_path_has_a_value() {
        let world = ResolvedWorld {
            login: Some(
                Login::new(
                    "connect {login} {password}",
                    "Aria",
                    "env:ARIA_PW".parse().unwrap(),
                )
                .unwrap(),
            ),
            keepalive: Some(Keepalive::new(60).unwrap()),
            anti_idle: AntiIdle::new(AntiIdleMode::Idle, Some("@@".to_owned()), 600).unwrap(),
            line_break: Some(LineBreak::new("%r").unwrap()),
            quit_pattern: Some(QuitPattern::new("^quit$").unwrap()),
            names: Names::new(
                Vec::new(),
                &[],
                &WhoFields {
                    command: Some("WHO".to_owned()),
                    first: Some("^a".to_owned()),
                    row: Some("^(a)".to_owned()),
                    last: Some("^a".to_owned()),
                    auto: None,
                },
            )
            .unwrap(),
            tls: TlsSettings::On {
                pin: Some(vec!["AB"; 32].join(":").parse().unwrap()),
            },
            ..ResolvedWorld::new("alpha/aria".parse().unwrap())
        };
        for path in FIELD_PATHS {
            assert!(value_of(&world, path).is_some(), "{path}");
        }
    }
}
