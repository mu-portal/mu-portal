//! Live tests of the telnet engine against real games in containers. Each test builds the image
//! of its family, starts it, and plays a short script through the world recipe of the server.
//! The tests need a Docker engine, so they are ignored by default. `mise run test:games` runs
//! them.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use mu_config::ansi::{SCREEN, Sink, walk};
use mu_config::stream::StreamName;
use mu_core::journal::DEFAULT_CAPACITY;
use mu_core::secret::EnvSecretStore;
use mu_core::world::{
    AntiIdleFields, ConfigError, Layer, LayerFields, LayerKey, LayerOrigin, LayerSource,
    LoginFields, Trust, resolve,
};
use mu_core::{
    AntiIdleMode, Event, EventKind, Framer as _, Inbound, LuaHost, MemoryJournal, NameFinder,
    Portal, Quote, Seq, Source, Subscription, TelnetFramer, TelnetSettings, WorldName,
};
use mu_server::{Secrets, WorldRecipe};
use testcontainers::bollard::models::PortBinding;
use testcontainers::core::{CmdWaitFor, ExecCommand, IntoContainerPort as _};
use testcontainers::runners::{AsyncBuilder as _, AsyncRunner as _};
use testcontainers::{ContainerAsync, GenericBuildableImage, GenericImage, ImageExt as _};
use tokio::io::AsyncReadExt as _;
use tokio::net::TcpStream;

/// The telnet port of each game image.
const PORT: u16 = 4201;
/// The bound of each wait for an event of the world.
const BOUND: Duration = Duration::from_secs(60);
/// The bound of the wait for the first banner of a game that starts.
const START_BOUND: Duration = Duration::from_secs(300);
/// The count of events that a failed wait prints.
const TAIL: usize = 50;
/// The variable that the secret reference of each world names.
const PASSWORD_VAR: &str = "MU_LIVE_PASSWORD";
/// The text that each script sends back to itself.
const TEXT: &str = "Plain text, then UTF-8: café ✓ 日本 😀";
/// The reason of a disconnect after the game closed the connection.
const CLOSED: &str = "the game closed the connection";

/// The text of the line after the anti-idle line, which no other line holds.
const IDLE_MARK: &str = "mux-idle-marker";

/// The script of one family.
struct Game {
    /// The built-in world type, and the directory of the image under `tests/games`.
    family: &'static str,
    /// A log line to wait for, when the banner alone does not show that the game is ready.
    ready_log: Option<ReadyLog>,
    /// The account that the image of the family creates.
    login: &'static str,
    password: &'static str,
    /// A part of the line that the game shows when the login succeeds.
    logged_in: &'static str,
    /// The commands between the login and `look`, each with a part of the line that ends its
    /// answer.
    before_look: &'static [(&'static str, &'static str)],
    /// A part of the line that names the start room.
    room: &'static str,
    /// The command that sends [`TEXT`] back.
    echo: &'static str,
    /// The part of the line that comes back.
    echoed: &'static str,
    /// The commands in their `TinyMUX` form, which the game answers after the scripts of the type
    /// run.
    commands: &'static [Command],
    /// The pages and the whispers of the account to itself, each with its mark. The patterns of
    /// the type find the account as the sender of a line that comes back.
    pages: &'static [(&'static str, &'static str)],
    /// A command that the scripts of the type refuse, and the command after it.
    refused: Option<Refused>,
    /// Whether the test sends the quote groups, which the quote values of the type build.
    quote: bool,
    quit: &'static str,
}

/// A line to send, and a part of the line from the game that answers it. Each line holds a mark
/// that no other line holds. A game can quote a line that it does not know, so the answer is a
/// line that does not hold the line as sent.
struct Command {
    line: &'static str,
    shows: &'static str,
}

/// A line that the scripts refuse, the text of the refusal, and a command after it.
struct Refused {
    line: &'static str,
    /// A part of `line`. No line from the game holds it if the game never got `line`.
    mark: &'static str,
    reason: &'static str,
    then: Command,
}

/// A file in the container and a line that the game writes to it when it is ready.
struct ReadyLog {
    path: &'static str,
    line: &'static str,
}

const TINYMUX: Game = Game {
    family: "tinymux",
    ready_log: None,
    login: "wizard",
    password: "potrzebie",
    logged_in: "Auxiliary Room(#11RF)",
    before_look: &[],
    room: "Auxiliary Room(#11RF)",
    echo: "think",
    echoed: "café ✓ 日本 😀",
    commands: &[
        Command {
            line: "emit mux-emit-1",
            shows: "mux-emit-1",
        },
        Command {
            line: "@emit mux-emit-2",
            shows: "mux-emit-2",
        },
        Command {
            line: ":mux-pose-3",
            shows: "mux-pose-3",
        },
    ],
    // The scripts of the type write a name with quotes, as the last two lines do.
    pages: &[
        ("p wizard=:mux-page-4", "mux-page-4"),
        ("p wizard=mux-page-5", "mux-page-5"),
        ("p \"wizard\"=mux-page-6", "mux-page-6"),
        ("w \"wizard\"=mux-whisper-7", "mux-whisper-7"),
    ],
    refused: None,
    quote: true,
    quit: "QUIT",
};

const ARESMUSH: Game = Game {
    family: "aresmush",
    ready_log: None,
    login: "Headwiz",
    password: "change_me!",
    // AresMUSH shows its terms of service at the login, and the room after `tos/agree`.
    logged_in: "tos/agree to agree to these terms of service",
    before_look: &[("tos/agree", "Welcome Room")],
    room: "Welcome Room",
    echo: "emit",
    echoed: "café ✓ 日本 😀",
    commands: &[
        Command {
            line: "emit mux-emit-1",
            shows: "mux-emit-1",
        },
        Command {
            line: "@emit mux-emit-2",
            shows: "mux-emit-2",
        },
        Command {
            line: ":mux-pose-3",
            shows: "mux-pose-3",
        },
        // AresMUSH refuses a page to the sender alone. It reads a list with commas as one name,
        // so this answer shows that the script joined the names with spaces.
        Command {
            line: "p Headwiz,Headwiz=:mux-page-4",
            shows: "You can't PM just yourself.",
        },
    ],
    pages: &[],
    refused: None,
    quote: false,
    quit: "quit",
};

const EVENNIA: Game = Game {
    family: "evennia",
    // At its first start Evennia restarts its server after the initial setup, and a session
    // that connects before the restart loses its login.
    ready_log: Some(ReadyLog {
        path: "/evennia/game/server/logs/server.log",
        line: "Evennia Server successfully restarted",
    }),
    login: "admin",
    password: "mu-live-admin",
    logged_in: "Limbo(#2)",
    before_look: &[],
    room: "Limbo(#2)",
    echo: "say",
    echoed: "café ✓ 日本 😀",
    commands: &[
        Command {
            line: "emit mux-emit-1",
            shows: "mux-emit-1",
        },
        Command {
            line: "@emit mux-emit-2",
            shows: "mux-emit-2",
        },
        // Evennia has no command `;` or `p`, so only the rewrites give the name before the text.
        Command {
            line: ";'s mux-pose-3",
            shows: "admin's mux-pose-3",
        },
        Command {
            line: "p admin=:mux-page-4",
            shows: "admin mux-page-4",
        },
        // Evennia puts a space after the name of a pose in a page.
        Command {
            line: "p admin=;'s mux-page-5",
            shows: "admin 's mux-page-5",
        },
        // With no name, the page goes to the last account paged.
        Command {
            line: "p ;'s mux-page-10",
            shows: "admin 's mux-page-10",
        },
    ],
    // Evennia shows a whisper to its sender, so a refused whisper that reached the game shows.
    pages: &[
        ("p admin=mux-page-6", "mux-page-6"),
        ("w admin=mux-whisper-7", "mux-whisper-7"),
    ],
    refused: Some(Refused {
        line: "w admin=:mux-refused-8",
        mark: "mux-refused-8",
        reason: "Evennia has no pose in a whisper.",
        then: Command {
            line: ":mux-pose-9",
            shows: "mux-pose-9",
        },
    }),
    quote: false,
    quit: "quit",
};

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs Docker: run mise run test:games"]
async fn tinymux() {
    play(&TINYMUX).await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs Docker: run mise run test:games"]
async fn aresmush() {
    play(&ARESMUSH).await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs Docker: run mise run test:games"]
async fn evennia() {
    play(&EVENNIA).await;
}

/// Starts the game of `game`, connects a world of its family, runs its script and checks the
/// login, the answer to `look`, the text, the anti-idle line, the close after the quit, and that
/// the telnet parser reported no protocol error.
async fn play(game: &Game) {
    let (container, port) = start(game.family).await;
    if let Some(log) = &game.ready_log {
        wait_until(&container, game.family, "the ready line in its log", || {
            logged(&container, game.family, log)
        })
        .await;
    }
    wait_until(&container, game.family, "a line of its banner", || {
        banner(port)
    })
    .await;

    let mut worlds = resolve(&[&Layers(layers(game, port))])
        .unwrap_or_else(|error| panic!("{}: the world does not resolve: {error}", game.family));
    assert_eq!(worlds.len(), 1, "{}: one world", game.family);
    let world = worlds.remove(0);
    let name = world.name.clone();
    let quote = world.quote.clone();
    let line_break = world.line_break.clone();
    let anti_idle = world
        .anti_idle
        .command()
        .unwrap_or_else(|| panic!("{}: the type sets no anti-idle command", game.family))
        .to_owned();
    let password = game.password;
    let secrets: Secrets = Arc::new(EnvSecretStore::with_lookup(move |variable: &str| {
        (variable == PASSWORD_VAR).then(|| OsString::from(password))
    }));
    let (host, notes) = LuaHost::load(
        &world,
        &mu_core::IdCell::fixed(world.name.clone(), mu_core::Ulid::nil()),
    );
    assert_eq!(notes, [], "{}: the scripts load", game.family);
    let setup = WorldRecipe::new(secrets)
        .setup(world)
        .with_hook(Arc::new(host))
        .with_notes(notes);
    let journal = Arc::new(MemoryJournal::new(DEFAULT_CAPACITY).expect("the capacity is valid"));
    let portal = Portal::start(journal, vec![setup], Vec::new());
    let mut watch = Watch::new(&portal, game.family, name.clone());
    portal
        .connect(&name)
        .await
        .unwrap_or_else(|error| panic!("{}: the world does not connect: {error}", game.family));

    let login = watch
        .wait("the login line sent", Seq(0), |event| {
            event.kind == EventKind::Login
        })
        .await;
    // A game can take a while to check the password, and it refuses commands until then. It can
    // also show the start room by itself. So each step waits for the end of its answer, and the
    // room line after `look` answers `look`.
    let shows = |part: &'static str| {
        move |event: &Event| event.kind == EventKind::Line && visible(&event.text).contains(part)
    };
    watch
        .wait("the answer to the login", login.seq, shows(game.logged_in))
        .await;
    for (command, reply) in game.before_look {
        let sent = send(&portal, game.family, &name, command).await;
        watch.wait(command, sent, shows(reply)).await;
    }
    let look = send(&portal, game.family, &name, "look").await;
    watch
        .wait("the start room after look", look, shows(game.room))
        .await;
    let line = format!("{} {TEXT}", game.echo);
    let echo = send(&portal, game.family, &name, &line).await;
    watch
        .wait("the text", echo, |event| {
            event.kind == EventKind::Line && visible(&event.text).contains(game.echoed)
        })
        .await;
    commands(&portal, &mut watch, game, &name).await;
    pages(&portal, &mut watch, game, &name).await;
    if game.quote {
        let line_break =
            line_break.unwrap_or_else(|| panic!("{}: the type sets no line break", game.family));
        let line_break = line_break.as_str();
        quote_groups(&portal, &mut watch, game, &name, &quote, line_break).await;
    }
    no_answer_to_anti_idle(&portal, &mut watch, game, &name, &anti_idle).await;
    let quit = send(&portal, game.family, &name, game.quit).await;
    watch
        .wait("the close after the quit", quit, |event| {
            event.kind == EventKind::Disconnected && event.text.starts_with(CLOSED)
        })
        .await;

    watch.read_rest();
    page_streams(game, &watch.seen);
    let telnet: Vec<&Event> = watch
        .seen
        .iter()
        .filter(|event| event.kind == EventKind::Message && event.text.starts_with("telnet "))
        .collect();
    assert!(
        telnet.is_empty(),
        "{}: the telnet parser reported protocol errors: {telnet:#?}",
        game.family
    );
    portal.stop().await;
}

/// Sends `text` to the world and gives the number of its input event.
async fn send(portal: &Portal, family: &str, world: &WorldName, text: &str) -> Seq {
    portal
        .send(world, text)
        .await
        .unwrap_or_else(|error| panic!("{family}: {text:?} is not sent: {error}"))
        .unwrap_or_else(|| panic!("{family}: {text:?} has no input event"))
}

/// Sends the commands of `game` and waits for the answer to each one. Then it sends the refused
/// line of `game` and the command after it, and checks that only the refusal answers that line.
async fn commands(portal: &Portal, watch: &mut Watch, game: &Game, world: &WorldName) {
    let answers = |command: &Command| {
        let (shows, line) = (command.shows, command.line);
        move |event: &Event| {
            let text = visible(&event.text);
            event.kind == EventKind::Line && text.contains(shows) && !text.contains(line)
        }
    };
    for command in game.commands {
        let sent = send(portal, game.family, world, command.line).await;
        watch.wait(command.line, sent, answers(command)).await;
    }
    if let Some(refused) = &game.refused {
        assert!(refused.line.contains(refused.mark), "{}", game.family);
        send_refused(portal, game.family, world, refused.line).await;
        let then = &refused.then;
        let sent = send(portal, game.family, world, then.line).await;
        let answer = watch.wait(then.line, sent, answers(then)).await;
        let before = watch.seen.iter().filter(|event| event.seq < answer.seq);
        let echoes = before
            .clone()
            .filter(|event| event.kind == EventKind::Echo && event.text.contains(refused.reason))
            .count();
        assert_eq!(echoes, 1, "{}: one refusal\n{}", game.family, watch.tail());
        assert!(
            !before
                .filter(|event| event.kind == EventKind::Line)
                .any(|event| visible(&event.text).contains(refused.mark)),
            "{}: the game got the refused line\n{}",
            game.family,
            watch.tail()
        );
    }
}

/// The first line of the first quote group. It holds each character of the escape table of
/// `tinymux`, and a function call that the game must not run.
const QUOTE_FIRST: &str = "50% \\ [add(1,2)] {x}; (y) ^ $ mux-quote-1";
/// The second line of the first quote group.
const QUOTE_SECOND: &str = "second mux-quote-2";
/// The count of characters of each line of the second quote group but the last one.
const QUOTE_LINE: usize = 70;

/// The text of a quote of `lines` with the values `quote`: the prefix, then each line after the
/// escape, with a line feed between two lines.
fn quote_text(quote: &Quote, lines: &[String]) -> String {
    let escaped: Vec<String> = lines
        .iter()
        .map(|line| {
            line.chars()
                .map(|c| {
                    let text = quote.escape().get(&c);
                    text.map_or_else(|| c.to_string(), String::clone)
                })
                .collect()
        })
        .collect();
    format!("{}{}", quote.prefix(), escaped.join("\n"))
}

/// Lines of letters, each with its number, whose quote has exactly `quote.max_bytes()` bytes
/// with `line_break` for each line feed. Each line but the last one has [`QUOTE_LINE`]
/// characters.
fn lines_of_the_limit(quote: &Quote, line_break: &str) -> Vec<String> {
    let line = |number: usize, len: usize| format!("{number:02}{}", "q".repeat(len - 2));
    let limit = usize::try_from(quote.max_bytes()).expect("the limit fits");
    let mut left = limit - quote.prefix().len();
    let mut lines = Vec::new();
    // The last line keeps room for its number.
    while left > QUOTE_LINE + line_break.len() + 2 {
        lines.push(line(lines.len() + 1, QUOTE_LINE));
        left -= QUOTE_LINE + line_break.len();
    }
    lines.push(line(lines.len() + 1, left));
    lines
}

/// Sends two quote groups that the quote values of the type build, and checks that each line
/// comes back from the game as it was before the escape. The second group has the size of the
/// limit of the type.
async fn quote_groups(
    portal: &Portal,
    watch: &mut Watch,
    game: &Game,
    world: &WorldName,
    quote: &Quote,
    line_break: &str,
) {
    let line = |event: &Event| event.kind == EventKind::Line;
    assert!(
        quote.escape().keys().all(|c| QUOTE_FIRST.contains(*c)),
        "{}: the first line holds each character of the escape table",
        game.family
    );
    let lines = [QUOTE_FIRST.to_owned(), QUOTE_SECOND.to_owned()];
    let sent = send(portal, game.family, world, &quote_text(quote, &lines)).await;
    let first = watch
        .wait("the first line of the quote", sent, |event| {
            line(event) && visible(&event.text).contains("mux-quote-1")
        })
        .await;
    let second = watch
        .wait(
            "the line after the first line of the quote",
            first.seq,
            line,
        )
        .await;
    assert_eq!(
        [visible(&first.text), visible(&second.text)],
        lines,
        "{}: the quote values of the type give other lines",
        game.family
    );

    let lines = lines_of_the_limit(quote, line_break);
    let text = quote_text(quote, &lines);
    assert_eq!(
        text.replace('\n', line_break).len(),
        usize::try_from(quote.max_bytes()).expect("the limit fits"),
        "{}: the group has the size of the limit",
        game.family
    );
    let mut after = send(portal, game.family, world, &text).await;
    for expected in &lines {
        let what = format!("the line {} of the group of the limit", &expected[..2]);
        let event = watch
            .wait(&what, after, |event| {
                line(event) && visible(&event.text) == *expected
            })
            .await;
        after = event.seq;
    }
}

/// Sends the pages of `game`, and waits for a line from the game with the mark of each one whose
/// sender is the account, by the patterns of the world.
async fn pages(portal: &Portal, watch: &mut Watch, game: &Game, world: &WorldName) {
    let settings = portal.names(world).expect("the portal holds the world");
    let from_the_account = |event: &Event| {
        let found =
            NameFinder::default().line(world, &settings.names, settings.match_kib, &event.text);
        found.names.len() == 1 && found.names[0].as_str().eq_ignore_ascii_case(game.login)
    };
    for (line, mark) in game.pages {
        let sent = send(portal, game.family, world, line).await;
        watch
            .wait(&format!("{line:?} with its sender"), sent, |event| {
                event.kind == EventKind::Line
                    && visible(&event.text).contains(mark)
                    && from_the_account(event)
            })
            .await;
    }
}

/// Asserts the streams of each line from the game with the mark of a page or of a whisper, by the
/// default rules of the type.
fn page_streams(game: &Game, seen: &[Event]) {
    let lines = seen.iter().filter(|event| event.kind == EventKind::Line);
    for event in lines {
        let text = visible(&event.text);
        let wanted: &[&str] = if text.contains("mux-page") {
            &["pages", "main"]
        } else if text.contains("mux-whisper") {
            &["main"]
        } else {
            continue;
        };
        let streams: Vec<&str> = event
            .streams
            .names()
            .iter()
            .map(StreamName::as_str)
            .collect();
        assert_eq!(streams, wanted, "{}: {text:?}", game.family);
    }
}

/// Waits for the next anti-idle line `command`, then sends a marker line and waits for its
/// answer. The game answers lines in order, so it must send no line with text between the two:
/// the anti-idle line has no answer.
async fn no_answer_to_anti_idle(
    portal: &Portal,
    watch: &mut Watch,
    game: &Game,
    world: &WorldName,
    command: &str,
) {
    let after = watch.seen.last().map_or(Seq(0), |event| event.seq);
    let line = watch
        .wait("the anti-idle line", after, |event| {
            event.kind == EventKind::Input
                && event.source == Source::System
                && event.text == command
        })
        .await;
    let sent = send(
        portal,
        game.family,
        world,
        &format!("{} {IDLE_MARK}", game.echo),
    )
    .await;
    let answer = watch
        .wait("the answer to the marker", sent, |event| {
            event.kind == EventKind::Line && visible(&event.text).contains(IDLE_MARK)
        })
        .await;
    let between: Vec<&Event> = watch
        .seen
        .iter()
        .filter(|event| {
            event.kind == EventKind::Line
                && event.seq > line.seq
                && event.seq < answer.seq
                // `AresMUSH` starts the answer to `emit` with a blank line.
                && !visible(&event.text).trim().is_empty()
        })
        .collect();
    assert!(
        between.is_empty(),
        "{}: the game answered the anti-idle line {command:?}: {between:?}\n{}",
        game.family,
        watch.tail()
    );
}

/// Sends `text` to the world, which the scripts of the world refuse, so it has no input event.
async fn send_refused(portal: &Portal, family: &str, world: &WorldName, text: &str) {
    let sent = portal
        .send(world, text)
        .await
        .unwrap_or_else(|error| panic!("{family}: {text:?} is not sent: {error}"));
    assert_eq!(sent, None, "{family}: {text:?} has an input event");
}

/// A source with the fixed layers of a test.
struct Layers(Vec<Layer>);

impl LayerSource for Layers {
    fn layers(&self) -> Result<Vec<Layer>, ConfigError> {
        Ok(self.0.clone())
    }
}

/// A game layer that extends the type of the family, on the port of its container, with the
/// anti-idle line of the type after 1 second, and a character layer with the account of the
/// family.
fn layers(game: &Game, port: u16) -> Vec<Layer> {
    let owner = |key, path: &str, extends: Option<&str>, fields| Layer {
        key,
        origin: LayerOrigin::File(path.to_owned()),
        trust: Trust::Owner,
        extends: extends.map(str::to_owned),
        fields,
    };
    vec![
        owner(
            LayerKey::Game("live".to_owned()),
            "games/live.toml",
            Some(game.family),
            LayerFields {
                host: Some("127.0.0.1".to_owned()),
                port: Some(port),
                anti_idle: Some(AntiIdleFields {
                    mode: Some(AntiIdleMode::Idle),
                    seconds: Some(1),
                    ..AntiIdleFields::default()
                }),
                ..LayerFields::default()
            },
        ),
        owner(
            LayerKey::Character("live/player".parse().expect("the name is valid")),
            "characters/live/player.toml",
            None,
            LayerFields {
                login: Some(LoginFields {
                    name: Some(game.login.to_owned()),
                    secret: Some(format!("env:{PASSWORD_VAR}")),
                    ..LoginFields::default()
                }),
                ..LayerFields::default()
            },
        ),
    ]
}

/// Builds the image of `family` from its directory and starts it, with its telnet port on a
/// free port of `127.0.0.1` only, because the game has a known wizard password.
async fn start(family: &str) -> (ContainerAsync<GenericImage>, u16) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/games")
        .join(family);
    // The `.invalid` name cannot resolve, so a pull of the name after a failed start fails.
    let mut image = GenericBuildableImage::new(format!("mu-live.invalid/{family}"), "test")
        .with_dockerfile(dir.join("Dockerfile"));
    let entries = fs::read_dir(&dir)
        .unwrap_or_else(|error| panic!("{family}: {} is not readable: {error}", dir.display()));
    for entry in entries {
        let name = entry
            .unwrap_or_else(|error| panic!("{family}: an entry is not readable: {error}"))
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name != "Dockerfile" {
            image = image.with_file(dir.join(&name), name);
        }
    }
    let image = image
        .build_image()
        .await
        .unwrap_or_else(|error| panic!("{family}: the image does not build: {error}"));
    let container = image
        .with_exposed_port(PORT.tcp())
        .with_host_config_modifier(|config| {
            config.publish_all_ports = Some(false);
            config.port_bindings = Some(HashMap::from([(
                format!("{PORT}/tcp"),
                Some(vec![PortBinding {
                    host_ip: Some("127.0.0.1".to_owned()),
                    host_port: Some(String::new()),
                }]),
            )]));
        })
        .start()
        .await
        .unwrap_or_else(|error| panic!("{family}: the container does not start: {error}"));
    let port = container
        .get_host_port_ipv4(PORT)
        .await
        .unwrap_or_else(|error| panic!("{family}: the port is not mapped: {error}"));
    (container, port)
}

/// Asks `check` about once a second until it gives true, for at most [`START_BOUND`]. If the
/// container stops or the bound ends, it panics with the output of the container.
async fn wait_until<F: Future<Output = bool>>(
    container: &ContainerAsync<GenericImage>,
    family: &str,
    what: &str,
    check: impl Fn() -> F,
) {
    let ready = tokio::time::timeout(START_BOUND, async {
        // The game is a separate process with no ready event, so the test polls it.
        let mut retry = tokio::time::interval(Duration::from_secs(1));
        loop {
            retry.tick().await;
            if check().await {
                return Ok(());
            }
            if !container.is_running().await.unwrap_or(false) {
                return Err("the container stopped");
            }
        }
    })
    .await;
    let failure = match ready {
        Ok(Ok(())) => return,
        Ok(Err(failure)) => failure,
        Err(_) => "the bound ended",
    };
    panic!(
        "{family}: the game gave no {what}: {failure} after at most {START_BOUND:?}.\n{}",
        output(container).await
    );
}

/// The last lines of the standard output and the standard error of the container.
async fn output(container: &ContainerAsync<GenericImage>) -> String {
    let last = |bytes: Result<Vec<u8>, _>| {
        let text = bytes.map_or_else(
            |error| format!("not readable: {error}"),
            |bytes| String::from_utf8_lossy(&bytes).into_owned(),
        );
        let lines: Vec<&str> = text.lines().collect();
        lines[lines.len().saturating_sub(TAIL)..].join("\n")
    };
    format!(
        "The standard output of the container:\n{}\nIts standard error:\n{}",
        last(container.stdout_to_vec().await),
        last(container.stderr_to_vec().await)
    )
}

/// True if the file of `log` in the container holds its line, and false if it does not yet. The
/// game creates the file when it starts, so a file that does not exist yet also gives false. An
/// exec that fails, or another exit code of `grep`, panics.
async fn logged(container: &ContainerAsync<GenericImage>, family: &str, log: &ReadyLog) -> bool {
    let command = ExecCommand::new(["grep", "-qF", "-e", log.line, log.path])
        .with_cmd_ready_condition(CmdWaitFor::exit());
    let code = match container.exec(command).await {
        Ok(result) => result.exit_code().await,
        Err(error) => panic!("{family}: grep does not run in the container: {error}"),
    };
    match code {
        Ok(Some(0)) => true,
        // grep exits 1 when no line matches, and 2 when the file does not exist yet.
        Ok(Some(1 | 2)) => false,
        other => panic!("{family}: grep of {} fails: {other:?}", log.path),
    }
}

/// True if a connect to `port` reads a line of the banner. The port proxy of Docker can take a
/// connect before the game listens and then close it, and the portal of Evennia sends its
/// telnet offers before its server answers. So a connect with no line of text gives false. The
/// test reads the bytes with the telnet framer of the engine, and the line must come within 5
/// seconds.
async fn banner(port: u16) -> bool {
    let Ok(mut stream) = TcpStream::connect(("127.0.0.1", port)).await else {
        return false;
    };
    let mut framer = TelnetFramer::new(TelnetSettings::default());
    let mut buffer = [0; 4096];
    let read = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            match stream.read(&mut buffer).await {
                Ok(0) | Err(_) => return false,
                Ok(count) => {
                    let text = framer.feed(&buffer[..count]).into_iter().any(|inbound| {
                        matches!(inbound, Inbound::Line(line) if !visible(&line).trim().is_empty())
                    });
                    if text {
                        return true;
                    }
                }
            }
        }
    })
    .await;
    read.unwrap_or(false)
}

/// The text of a line as the screen shows it, with no escape sequence.
fn visible(text: &str) -> String {
    struct Chars(String);
    impl Sink for Chars {
        fn char(&mut self, c: char) {
            self.0.push(c);
        }
        fn sgr(&mut self, _groups: &[&[u16]]) {}
    }
    let mut chars = Chars(String::new());
    walk(text, &SCREEN, &mut chars);
    chars.0
}

/// The events of one world, read in order, with each event that a wait read.
struct Watch {
    family: &'static str,
    world: WorldName,
    subscription: Subscription,
    seen: Vec<Event>,
}

impl Watch {
    fn new(portal: &Portal, family: &'static str, world: WorldName) -> Self {
        let subscription = portal
            .subscribe(Seq(1))
            .unwrap_or_else(|error| panic!("{family}: no subscription: {error}"));
        Self {
            family,
            world,
            subscription,
            seen: Vec::new(),
        }
    }

    /// Waits for an event of the world after `after` that passes `check`, for at most
    /// [`BOUND`]. On a failure it panics with the cause and the last [`TAIL`] events of the
    /// world.
    async fn wait(&mut self, what: &str, after: Seq, check: impl Fn(&Event) -> bool) -> Event {
        let found = tokio::time::timeout(BOUND, async {
            while let Some(item) = self.subscription.next().await {
                let event = match item {
                    Ok(event) => event,
                    Err(error) => return Err(format!("the subscription fails: {error}")),
                };
                if event.world != self.world {
                    continue;
                }
                self.seen.push(event.clone());
                if event.seq > after && check(&event) {
                    return Ok(event);
                }
            }
            Err("the subscription ended".to_owned())
        })
        .await;
        let failure = match found {
            Ok(Ok(event)) => return event,
            Ok(Err(failure)) => failure,
            Err(_) => format!("no event within {BOUND:?}"),
        };
        panic!(
            "{}: no event for {what}: {failure}. The last events:\n{}",
            self.family,
            self.tail()
        );
    }

    /// Reads each event that the journal already holds.
    fn read_rest(&mut self) {
        while let Some(item) = self.subscription.try_next() {
            let event = item.expect("the subscription keeps up");
            if event.world == self.world {
                self.seen.push(event);
            }
        }
    }

    fn tail(&self) -> String {
        let start = self.seen.len().saturating_sub(TAIL);
        self.seen[start..]
            .iter()
            .map(|event| format!("{} {:?} {:?}", event.seq.0, event.kind, event.text))
            .collect::<Vec<_>>()
            .join("\n")
    }
}
