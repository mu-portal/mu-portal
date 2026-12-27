//! Reads a `BeipMU` configuration and plans one world of mu for each character.
//!
//! No text of a connect string leaves this module, apart from a login that it can separate into a
//! connect word, a name and a password, and a password is only in a [`Secret`].

mod tree;

#[cfg(test)]
mod tests;

use std::collections::HashSet;
use std::fmt;
use std::str::FromStr;

use mu_config::PART_MAX;

use self::tree::Scope;
use super::{Filter, Filtered};
use crate::secret::Secret;
use crate::world::check_login;
use crate::world_name::WorldName;

/// The connect words of a login of three words.
const CONNECT_WORDS: [&str; 6] = ["connect", "conn", "con", "co", "cd", "ch"];

/// The most minutes of an anti-idle time that a world of mu can have.
const IDLE_MINUTES_MAX: i64 = 1440;

/// The worlds that a file can give, and what it holds that they do not take.
#[derive(Debug)]
pub struct Plan {
    /// One world for each character, in the order of the file.
    pub worlds: Vec<PlannedWorld>,
    /// What the worlds do not take.
    pub notes: Vec<Note>,
    /// The parts of the file that a later import of rules can take.
    pub left: Left,
}

/// One world to add.
#[derive(Debug)]
pub struct PlannedWorld {
    /// The name, from the names of the server and of the character.
    pub name: WorldName,
    /// The host of the game.
    pub host: String,
    /// The port of the game.
    pub port: u16,
    /// Whether the connection uses TLS.
    pub tls: bool,
    /// `utf-8` or `iso-8859-1`.
    pub charset: &'static str,
    /// The login, or none for a world that logs in by hand.
    pub login: Option<PlannedLogin>,
    /// The anti-idle line.
    pub anti_idle: Option<PlannedAntiIdle>,
    /// Whether the world connects when the server starts.
    pub autoconnect: bool,
}

/// The login of a planned world.
#[derive(Debug)]
pub struct PlannedLogin {
    /// The login name.
    pub name: String,
    /// The template.
    pub template: String,
    /// The password.
    pub password: Secret,
}

/// The anti-idle line of a planned world.
#[derive(Debug, PartialEq, Eq)]
pub struct PlannedAntiIdle {
    /// The line.
    pub command: String,
    /// The idle time.
    pub seconds: u32,
}

/// The counts of what a file holds and the import does not take.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Left {
    /// The triggers.
    pub triggers: usize,
    /// The aliases.
    pub aliases: usize,
    /// The keyboard macros.
    pub macros: usize,
    /// The puppets.
    pub puppets: usize,
}

/// One thing that a world does not take. A note holds names of the file, and no text of a
/// connect string and no password.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Note {
    /// A server with no character gives no world.
    NoCharacters {
        /// The name of the server.
        server: String,
    },
    /// A server whose `Host` is no host and port gives no world.
    BadHost {
        /// The name of the server.
        server: String,
    },
    /// The character set of a server has no equal in mu.
    Charset {
        /// The name of the server.
        server: String,
        /// The name of the character set.
        name: String,
    },
    /// The world has no login, so it logs in by hand.
    NoLogin {
        /// The world.
        world: WorldName,
        /// Why the connect string gives no login.
        reason: NoLoginReason,
    },
    /// The delay before the login is not imported.
    Delay {
        /// The world.
        world: WorldName,
    },
    /// Lines of the connect string that are not the login.
    Lines {
        /// The world.
        world: WorldName,
        /// The count of the lines.
        count: usize,
    },
    /// The value of `TLS` is no flag.
    BadTls {
        /// The name of the server.
        server: String,
    },
    /// The anti-idle line is not imported.
    AntiIdle {
        /// The world.
        world: WorldName,
        /// Why the line is not imported.
        reason: AntiIdleReason,
    },
}

/// Why a connect string gives no login. It holds no text of the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoLoginReason {
    /// The connect string has no line.
    Empty,
    /// The connect string is a quoted value that the import cannot read.
    Unreadable,
    /// The character has no name.
    NoName,
    /// A line holds `%PASSWORD%`, and the character has no stored password.
    NoPassword,
    /// No line has a form that the import can take, or the guard of a login refuses it.
    Form,
}

impl fmt::Display for NoLoginReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Empty => "the connect string is empty",
            Self::Unreadable => "the connect string is not text that the import can read",
            Self::NoName => "the character has no name",
            Self::NoPassword => "the character has no stored password",
            Self::Form => "no line of the connect string has a form that mu can take",
        })
    }
}

/// Why an anti-idle line is not imported. It holds no text of the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AntiIdleReason {
    /// The line is empty or absent.
    Empty,
    /// The line is a quoted value that the import cannot read.
    Unreadable,
    /// The line has a line break.
    Lines,
    /// The line holds a password of the character.
    Password,
    /// The time is no number, or over 1440 minutes.
    Time,
}

impl fmt::Display for AntiIdleReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("it is empty"),
            Self::Unreadable => f.write_str("it is not text that the import can read"),
            Self::Lines => f.write_str("it has a line break"),
            Self::Password => f.write_str("it holds the password"),
            Self::Time => write!(
                f,
                "its time is no number or over {IDLE_MINUTES_MAX} minutes"
            ),
        }
    }
}

impl Note {
    /// The world of the note, or none for a note about a server.
    #[must_use]
    pub fn world(&self) -> Option<&WorldName> {
        match self {
            Self::NoLogin { world, .. }
            | Self::Delay { world }
            | Self::Lines { world, .. }
            | Self::AntiIdle { world, .. } => Some(world),
            Self::NoCharacters { .. }
            | Self::BadHost { .. }
            | Self::BadTls { .. }
            | Self::Charset { .. } => None,
        }
    }
}

impl Plan {
    /// Keeps the worlds that `filter` takes, and the notes of the worlds that stay. It keeps each
    /// note about a server, also of a server whose every world is left out, because such a note is
    /// about the file. The names do not change.
    pub fn retain(&mut self, filter: &Filter) -> Filtered {
        let before: Vec<WorldName> = self.worlds.iter().map(|world| world.name.clone()).collect();
        let filtered = filter.retain(&mut self.worlds, |world| world.name.to_string());
        let kept: HashSet<&WorldName> = self.worlds.iter().map(|world| &world.name).collect();
        let gone: HashSet<&WorldName> = before.iter().filter(|name| !kept.contains(name)).collect();
        self.notes
            .retain(|note| note.world().is_none_or(|world| !gone.contains(world)));
        filtered
    }
}

impl fmt::Display for Note {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoCharacters { server } => {
                write!(f, "server \"{server}\": no character, so no world")
            }
            Self::BadHost { server } => write!(
                f,
                "server \"{server}\": Host is not a host and a port, so no world"
            ),
            Self::BadTls { server } => write!(
                f,
                "server \"{server}\": TLS is not true or false, so no world"
            ),
            Self::Charset { server, name } => write!(
                f,
                "server \"{server}\": mu has no character set {name}, so it uses iso-8859-1"
            ),
            Self::NoLogin { world, reason } => {
                write!(f, "{world}: logs in by hand: {reason}")
            }
            Self::Delay { world } => write!(f, "{world}: the delay of the login is not imported"),
            Self::Lines { world, count } => write!(
                f,
                "{world}: {count} {} of the connect string {} not imported",
                if *count == 1 { "line" } else { "lines" },
                if *count == 1 { "is" } else { "are" },
            ),
            Self::AntiIdle { world, reason } => {
                write!(f, "{world}: the anti-idle line is not imported: {reason}")
            }
        }
    }
}

/// Why a file gives no plan. It holds no text of the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ImportError {
    /// The file is not UTF-8.
    #[error("the file is not UTF-8 text")]
    NotText,
    /// A line is not of the form of a `BeipMU` configuration.
    #[error("line {0} is not a line of a BeipMU configuration")]
    Line(usize),
    /// The file has no `Version`.
    #[error("the file is not a BeipMU configuration: it has no Version")]
    NotBeipMu,
}

/// The plan of the configuration `file`.
///
/// # Errors
///
/// An [`ImportError`] when the file is not a `BeipMU` configuration.
pub fn plan(file: &[u8]) -> Result<Plan, ImportError> {
    let source = std::str::from_utf8(file).map_err(|_| ImportError::NotText)?;
    let root = tree::parse(source.strip_prefix('\u{feff}').unwrap_or(source))
        .map_err(ImportError::Line)?;
    if root.raw("Version").is_none() {
        return Err(ImportError::NotBeipMu);
    }
    let mut plan = Plan {
        worlds: Vec::new(),
        notes: Vec::new(),
        left: Left::default(),
    };
    let Some(connections) = root.scope("Connections") else {
        return Ok(plan);
    };
    count(connections, &mut plan.left);
    let mut games = HashSet::new();
    let servers = connections.scope("Shortcuts");
    for (name, server) in servers.into_iter().flat_map(Scope::scopes) {
        plan.server(name, server, &mut games);
    }
    Ok(plan)
}

impl Plan {
    fn server(&mut self, name: &str, server: &Scope, games: &mut HashSet<String>) {
        count(server, &mut self.left);
        let characters: Vec<_> = server
            .scope("Characters")
            .into_iter()
            .flat_map(Scope::scopes)
            .collect();
        for (_, character) in &characters {
            count(character, &mut self.left);
            self.left.puppets += character
                .scope("Puppets")
                .map_or(0, |puppets| puppets.scopes().count());
        }
        if characters.is_empty() {
            self.notes.push(Note::NoCharacters {
                server: name.to_owned(),
            });
            return;
        }
        let Some((host, port)) = server
            .raw("Host")
            .and_then(tree::text)
            .and_then(|text| host_port(&text))
        else {
            self.notes.push(Note::BadHost {
                server: name.to_owned(),
            });
            return;
        };
        // A TLS value that is no flag gives no world, because plain TCP would send the password
        // in clear.
        let Some(tls) = flag_value(server, "TLS") else {
            self.notes.push(Note::BadTls {
                server: name.to_owned(),
            });
            return;
        };
        let charset = match server.raw("Encoding").and_then(tree::text).as_deref() {
            Some(set) if set.eq_ignore_ascii_case("UTF8") => "utf-8",
            Some(set) if !set.eq_ignore_ascii_case("CP1252") => {
                self.notes.push(Note::Charset {
                    server: name.to_owned(),
                    name: set.to_owned(),
                });
                "iso-8859-1"
            }
            _ => "iso-8859-1",
        };
        let game = part(name, "game", "g-", games);
        let mut taken = HashSet::new();
        for (character_name, character) in characters {
            let character_part = part(character_name, "character", "c-", &mut taken);
            // Each part follows the rule of a world name, so no character is lost here.
            let Ok(world) = WorldName::from_str(&format!("{game}/{character_part}")) else {
                continue;
            };
            let login = self.login(&world, character_name, character);
            let anti_idle = self.anti_idle(&world, character, login.as_ref());
            self.worlds.push(PlannedWorld {
                name: world,
                host: host.clone(),
                port,
                tls,
                charset,
                login,
                anti_idle,
                autoconnect: flag(character, "ConnectAtStartup"),
            });
        }
    }

    fn login(&mut self, world: &WorldName, name: &str, character: &Scope) -> Option<PlannedLogin> {
        let password = character
            .raw("Password")
            .and_then(tree::text)
            .filter(|password| !password.is_empty());
        let connect = character
            .raw("Connect")
            .and_then(tree::text)
            .unwrap_or_default();
        let lines: Vec<&str> = connect
            .split(['\r', '\n'])
            .filter(|line| !line.trim().is_empty())
            .collect();
        for line in &lines {
            let (line, delayed) = without_delay(line.trim());
            // A line with %PASSWORD% is never read as three words, so a line that the guard
            // refuses gives no login.
            let found = if line.contains("%PASSWORD%") {
                with_placeholders(&line, name, password.as_deref())
            } else {
                three_words(&line, name)
            };
            let Some(found) = found else {
                continue;
            };
            if found.name.is_empty()
                || check_login(Some(&found.name), Some(&found.template)).is_err()
            {
                continue;
            }
            if delayed {
                self.notes.push(Note::Delay {
                    world: world.clone(),
                });
            }
            if lines.len() > 1 {
                self.notes.push(Note::Lines {
                    world: world.clone(),
                    count: lines.len() - 1,
                });
            }
            // The character file always holds the template: a type or a game can have another
            // one, and the login of BeipMU must win.
            return Some(PlannedLogin {
                name: found.name,
                template: found.template,
                password: Secret::new(found.password),
            });
        }
        let unreadable = character
            .raw("Connect")
            .is_some_and(|raw| tree::text(raw).is_none());
        let reason = if unreadable {
            NoLoginReason::Unreadable
        } else if lines.is_empty() {
            NoLoginReason::Empty
        } else if name.trim().is_empty() {
            NoLoginReason::NoName
        } else if password.is_none() && lines.iter().any(|line| line.contains("%PASSWORD%")) {
            NoLoginReason::NoPassword
        } else {
            NoLoginReason::Form
        };
        self.notes.push(Note::NoLogin {
            world: world.clone(),
            reason,
        });
        None
    }

    fn anti_idle(
        &mut self,
        world: &WorldName,
        character: &Scope,
        login: Option<&PlannedLogin>,
    ) -> Option<PlannedAntiIdle> {
        if !flag(character, "IdleEnabled") {
            return None;
        }
        // The line goes into a file, so it must hold no password of this character.
        let stored = character.raw("Password").and_then(tree::text);
        let passwords = [
            stored.as_deref(),
            login.map(|login| login.password.expose()),
        ];
        let line = character
            .raw("IdleString")
            .and_then(tree::text)
            .unwrap_or_default();
        // BeipMU writes no timeout of 0, and waits one minute at least.
        let seconds = character
            .raw("IdleTimeout")
            .map_or(Ok(0), str::parse::<i64>)
            .ok()
            .map(|minutes| minutes.max(1))
            .filter(|minutes| *minutes <= IDLE_MINUTES_MAX)
            .and_then(|minutes| u32::try_from(minutes * 60).ok());
        let holds_password = passwords
            .iter()
            .flatten()
            .any(|password| !password.is_empty() && line.contains(*password));
        // The checks run in this order, and the first that fails gives the reason.
        let unreadable = character
            .raw("IdleString")
            .is_some_and(|raw| tree::text(raw).is_none());
        let reason = if unreadable {
            AntiIdleReason::Unreadable
        } else if line.is_empty() {
            AntiIdleReason::Empty
        } else if line.contains(['\r', '\n']) {
            AntiIdleReason::Lines
        } else if holds_password {
            AntiIdleReason::Password
        } else if let Some(seconds) = seconds {
            return Some(PlannedAntiIdle {
                command: line,
                seconds,
            });
        } else {
            AntiIdleReason::Time
        };
        self.notes.push(Note::AntiIdle {
            world: world.clone(),
            reason,
        });
        None
    }
}

/// Adds the triggers, the aliases and the keyboard macros of `scope` to `left`.
fn count(scope: &Scope, left: &mut Left) {
    left.triggers += entries(scope, "Triggers");
    left.aliases += entries(scope, "Aliases");
    left.macros += entries(scope, "KeyboardMacros2");
}

/// The count of the entries of the list `name` of `scope`, with the entries inside them.
fn entries(scope: &Scope, name: &str) -> usize {
    scope.scope(name).map_or(0, |list| {
        list.scopes()
            .filter(|(entry, _)| entry.is_empty())
            .map(|(_, entry)| 1 + entries(entry, name))
            .sum()
    })
}

fn flag(scope: &Scope, key: &str) -> bool {
    flag_value(scope, key).unwrap_or(false)
}

/// The flag `key` of `scope`: false when it is not there, and none for a value that is no flag.
fn flag_value(scope: &Scope, key: &str) -> Option<bool> {
    match scope.raw(key).and_then(tree::text).as_deref() {
        None => Some(false),
        Some(value) if value.eq_ignore_ascii_case("true") || value == "t" => Some(true),
        Some(value) if value.eq_ignore_ascii_case("false") || value == "f" => Some(false),
        Some(_) => None,
    }
}

/// The host and the port of `text`, which has the form `host:port` or `[address]:port`.
fn host_port(text: &str) -> Option<(String, u16)> {
    if text.contains("://") || text.contains(char::is_whitespace) {
        return None;
    }
    let (host, port) = text.rsplit_once(':')?;
    let port = port.parse::<u16>().ok().filter(|port| *port > 0)?;
    let host = match host.strip_prefix('[') {
        Some(inner) => inner.strip_suffix(']')?,
        // Only an address in brackets can hold a colon.
        None if host.contains([':', '[', ']']) => return None,
        None => host,
    };
    (!host.is_empty()).then(|| (host.to_owned(), port))
}

/// One part of a world name from `name`, which no earlier call with `taken` gave.
fn part(name: &str, empty: &str, prefix: &str, taken: &mut HashSet<String>) -> String {
    let words: Vec<String> = name
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    let mut slug = words.join("-");
    if slug.is_empty() {
        empty.clone_into(&mut slug);
    } else if !slug.starts_with(|c: char| c.is_ascii_lowercase()) {
        slug.insert_str(0, prefix);
    }
    let cut = |length: usize| slug[..slug.len().min(length)].trim_end_matches('-');
    let mut candidate = cut(PART_MAX).to_owned();
    let mut number = 1;
    while taken.contains(&candidate) {
        number += 1;
        let suffix = format!("-{number}");
        candidate = format!("{}{suffix}", cut(PART_MAX - suffix.len()));
    }
    taken.insert(candidate.clone());
    candidate
}

/// The line inside `/delay <time> "..."`, and whether there was a delay.
fn without_delay(line: &str) -> (String, bool) {
    let inner = line
        .strip_prefix("/delay ")
        .and_then(|rest| rest.trim_start().split_once(char::is_whitespace))
        .and_then(|(_, quoted)| quoted.trim().strip_prefix('"')?.strip_suffix('"'));
    match inner {
        Some(inner) => (inner.replace("\\\"", "\""), true),
        None => (line.to_owned(), false),
    }
}

/// A login that a line gives.
struct Found {
    name: String,
    template: String,
    password: String,
}

/// The login of a line that holds `%PASSWORD%`, with the password of the character.
fn with_placeholders(line: &str, name: &str, password: Option<&str>) -> Option<Found> {
    let password = password?;
    // Each word after the connect word is a placeholder, so no other text of the line, which can
    // hold another secret, goes into the file.
    let mut words = line.split_whitespace();
    let verb = words.next()?;
    let placeholders = ["%NAME%", "\"%NAME%\"", "%PASSWORD%", "\"%PASSWORD%\""];
    if !CONNECT_WORDS
        .iter()
        .any(|word| verb.eq_ignore_ascii_case(word))
        || !words.all(|word| placeholders.contains(&word))
    {
        return None;
    }
    let template = line
        .replace("%NAME%", "{login}")
        .replace("%PASSWORD%", "{password}");
    if holds_password(&template, password) {
        return None;
    }
    Some(Found {
        name: name.to_owned(),
        template,
        password: password.to_owned(),
    })
}

/// Whether the file text of `template` holds `password`. A match wholly inside a connect word
/// at the start counts not, because a short password can be a part of `connect`. Nor do the
/// placeholders, unless the password holds a brace. The text counts as one: a password can hold
/// a space, and a line can have other separators.
fn holds_password(template: &str, password: &str) -> bool {
    let letters = template
        .find(|c: char| !c.is_ascii_alphabetic())
        .unwrap_or(template.len());
    let verb = if CONNECT_WORDS
        .iter()
        .any(|word| template[..letters].eq_ignore_ascii_case(word))
    {
        letters
    } else {
        0
    };
    // The placeholders come after the connect word, so the change leaves its length.
    let text = if password.contains(['{', '}']) {
        template.to_owned()
    } else {
        // A line break joins no two parts, because no line of a template holds one.
        template
            .replace("{login}", "\n")
            .replace("{password}", "\n")
    };
    text.match_indices(password)
        .any(|(start, _)| start + password.len() > verb)
}

/// The login of a line of three words: a connect word, a name and a password.
fn three_words(line: &str, character: &str) -> Option<Found> {
    let (verb, rest) = line.split_once(char::is_whitespace)?;
    if !CONNECT_WORDS
        .iter()
        .any(|word| verb.eq_ignore_ascii_case(word))
    {
        return None;
    }
    let rest = rest.trim_start();
    let (name, password, quoted) = if let Some(quoted) = rest.strip_prefix('"') {
        let (name, password) = quoted.split_once('"')?;
        if !password.starts_with(char::is_whitespace) {
            return None;
        }
        (name, password.trim(), true)
    } else {
        let (name, password) = rest.split_once(char::is_whitespace)?;
        (name, password.trim(), false)
    };
    let placeholder = password.len() > 1 && password.starts_with('%') && password.ends_with('%');
    if name.is_empty()
        || password.is_empty()
        || placeholder
        || password.contains(char::is_whitespace)
        || (name != "%NAME%" && name.starts_with('%') && name.ends_with('%'))
        || (name != "%NAME%" && name.contains("%NAME%"))
        || password.contains("%NAME%")
    {
        return None;
    }
    let login = if quoted { "\"{login}\"" } else { "{login}" };
    Some(Found {
        name: if name == "%NAME%" { character } else { name }.to_owned(),
        template: format!("{verb} {login} {{password}}"),
        password: password.to_owned(),
    })
}
