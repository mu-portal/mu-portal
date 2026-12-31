//! The configuration of the worlds: the layers, their merge, and the resolved world that the
//! sessions read.

use crate::rules::Rules;
use std::collections::BTreeMap;
use std::time::Duration;

use fancy_regex::Regex;
use serde::{Deserialize, Serialize};
use tokio::time::Instant;

use crate::framer::{Charset, TelnetSettings, Tune};
use crate::secret::SecretRef;
use crate::tls::Fingerprint;
use crate::world_name::WorldName;

mod builtin;
mod check;
mod dir;
mod error;
mod ic;
mod layer;
mod merge;
mod names;
mod new_files;
mod parse;
mod quote;
mod resolve;
mod snapshot;

pub use builtin::{BUILT_IN_TYPES, BuiltInType, built_in_layers, built_in_names, parse_quirks};
pub(crate) use check::check_login;
pub use dir::{SERVER_FILE, TomlDirSource, WorldLoad};
pub use error::{ConfigError, FieldError};
pub use ic::Ic;
pub use layer::{
    AntiIdleFields, EscapeFields, IcFields, ImagesFields, KeepaliveFields, Layer, LayerFields,
    LayerKey, LayerOrigin, LayerSource, LoginFields, NamesFields, QuoteFields, ReconnectFields,
    ScriptFile, TlsFields, Trust, WhoFields,
};
pub use merge::merge_layers;
pub use names::{Names, WhoList};
pub use new_files::{
    CharacterSettings, NewGame, NewLogin, character_path, character_scripts_path, character_text,
    game_path,
};
pub use parse::{Hidden, parse as parse_toml};
pub use quote::Quote;
pub use resolve::{FIELD_PATHS, GlobalLayer, resolve, resolve_with_global};
pub use snapshot::{
    CLIENTS_DIR, DirSnapshot, LINKED_DIRS_MAX, SCRIPTS_DIR, SnapEntry, is_lua_name,
    is_under_clients,
};

/// The login template of a world whose layers set none.
pub const DEFAULT_LOGIN_TEMPLATE: &str = "connect {login} {password}";

/// The defaults of a world, which the default layer of the merge holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldDefaults {
    /// The character set of the text.
    pub charset: Charset,
    /// The width of the window.
    pub columns: u16,
    /// The height of the window.
    pub rows: u16,
    /// The count of KiB of a line that a line rule or a name pattern sees.
    pub match_kib: MatchKib,
    /// Whether the connection uses TLS.
    pub tls: bool,
    /// The login template.
    pub login_template: &'static str,
    /// Whether the world connects at the start of the server.
    pub autoconnect: bool,
    /// The mode of the keepalive.
    pub keepalive_mode: KeepaliveMode,
    /// The seconds of the keepalive.
    pub keepalive_seconds: u32,
    /// The mode of the anti-idle line.
    pub anti_idle_mode: AntiIdleMode,
    /// The seconds of the anti-idle line.
    pub anti_idle_seconds: u32,
    /// The waits of the reconnect, whose mode is [`ReconnectMode::Backoff`].
    pub reconnect: Backoff,
    /// The mode of the images.
    pub images_mode: ImagesMode,
}

impl Default for WorldDefaults {
    /// The settings of [`TelnetSettings::default`], no TLS, [`DEFAULT_LOGIN_TEMPLATE`], no
    /// autoconnect, a keepalive after 60 seconds, the anti-idle mode `off` with 600 seconds, a
    /// reconnect from 1 to 60 seconds that stops after 30 attempts, and the images mode `off`.
    fn default() -> Self {
        let telnet = TelnetSettings::default();
        Self {
            charset: telnet.tune.charset,
            columns: telnet.tune.columns,
            rows: telnet.tune.rows,
            match_kib: MatchKib::DEFAULT,
            tls: false,
            login_template: DEFAULT_LOGIN_TEMPLATE,
            autoconnect: false,
            keepalive_mode: KeepaliveMode::Idle,
            keepalive_seconds: 60,
            anti_idle_mode: AntiIdleMode::Off,
            anti_idle_seconds: 600,
            reconnect: Backoff {
                initial: 1,
                max: 60,
                attempts: 30,
                secret_factor: Backoff::SECRET_FACTOR,
                secret_max: Backoff::SECRET_MAX,
            },
            images_mode: ImagesMode::Off,
        }
    }
}

/// How a world logs in. Its template holds `{password}`, and neither the template nor the name
/// holds a CR or an LF, so the login is one line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Login {
    template: String,
    name: String,
    secret: SecretRef,
}

impl Login {
    /// A login that sends `template`, with `{login}` and `{password}` in it, as `name`, with
    /// the password from `secret`.
    ///
    /// # Errors
    ///
    /// A [`FieldError`] when `template` holds no `{password}`, or `template` or `name` holds a
    /// CR or an LF.
    pub fn new(
        template: impl Into<String>,
        name: impl Into<String>,
        secret: SecretRef,
    ) -> Result<Self, FieldError> {
        let (template, name) = (template.into(), name.into());
        check::check_login(Some(&name), Some(&template))?;
        Ok(Self {
            template,
            name,
            secret,
        })
    }

    /// The line to send, with `{login}` and `{password}` in it.
    #[must_use]
    pub fn template(&self) -> &str {
        &self.template
    }

    /// The login name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Where the password comes from.
    #[must_use]
    pub fn secret(&self) -> &SecretRef {
        &self.secret
    }

    /// The login line for `password`.
    #[must_use]
    pub fn line(&self, password: &str) -> String {
        self.template
            .replace("{login}", &self.name)
            .replace("{password}", password)
    }
}

/// The text that a game reads as a line break inside one command, such as `%r`. It holds 1 to
/// 16 characters and no control character, so a text joined with it stays one line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineBreak(String);

impl LineBreak {
    /// A line break of the text `text`.
    ///
    /// # Errors
    ///
    /// A [`FieldError`] when `text` is empty, holds more than 16 characters, or holds a control
    /// character.
    pub fn new(text: impl Into<String>) -> Result<Self, FieldError> {
        let text = text.into();
        check::check_line_break(&text)?;
        Ok(Self(text))
    }

    /// The text of the line break.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The count of KiB of a line that a line rule or a name pattern sees: from [`Self::MIN`] to
/// [`Self::MAX`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MatchKib(u16);

impl MatchKib {
    /// The lowest value.
    pub const MIN: u16 = 8;
    /// The highest value.
    pub const MAX: u16 = 32;
    /// The value of a world whose layers set none: 8 KiB, the lowest value on purpose.
    pub const DEFAULT: Self = Self(8);

    /// A count of `kib` KiB.
    ///
    /// # Errors
    ///
    /// A [`FieldError`] when `kib` is outside [`Self::MIN`] to [`Self::MAX`].
    pub fn new(kib: u16) -> Result<Self, FieldError> {
        check::check_match_kib(kib)?;
        Ok(Self(kib))
    }

    /// The count of KiB.
    #[must_use]
    pub fn kib(self) -> u16 {
        self.0
    }

    /// The count of bytes.
    #[must_use]
    pub fn bytes(self) -> usize {
        usize::from(self.0) * 1024
    }
}

impl Default for MatchKib {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Whether the keepalive runs: the value of `keepalive.mode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KeepaliveMode {
    /// After the set seconds with no write to the game.
    #[default]
    Idle,
    /// Never.
    Off,
}

/// The time of the next deadline of an idle timer: `seconds` after the latest of `connected`
/// and each time of `lasts`.
#[must_use]
pub(crate) fn idle_deadline(
    connected: Instant,
    lasts: impl IntoIterator<Item = Option<Instant>>,
    seconds: u32,
) -> Instant {
    let start = lasts.into_iter().flatten().fold(connected, Instant::max);
    start + Duration::from_secs(u64::from(seconds))
}

/// The keepalive of a world: the seconds with no write before it sends `IAC NOP`, from 1 to
/// 86400.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Keepalive {
    seconds: u32,
}

impl Keepalive {
    /// A keepalive that sends `IAC NOP` after `seconds` with no write.
    ///
    /// # Errors
    ///
    /// A [`FieldError`] when `seconds` is not from 1 to 86400.
    pub fn new(seconds: u32) -> Result<Self, FieldError> {
        check::check_keepalive(Some(seconds))?;
        Ok(Self { seconds })
    }

    /// The seconds with no write before a NOP.
    #[must_use]
    pub fn seconds(&self) -> u32 {
        self.seconds
    }

    /// The time of the next NOP, from the move of the world to `connected`, the last line
    /// written to the game and the last NOP.
    #[must_use]
    pub fn deadline(
        &self,
        connected: Instant,
        last_write: Option<Instant>,
        last_keepalive: Option<Instant>,
    ) -> Instant {
        idle_deadline(connected, [last_write, last_keepalive], self.seconds)
    }
}

/// Whether the anti-idle line goes out: the value of `anti_idle.mode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AntiIdleMode {
    /// Never.
    #[default]
    Off,
    /// After the set seconds with no line to the game.
    Idle,
}

/// Whether the server gives the pictures that the lines of a world name: the value of
/// `images.mode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImagesMode {
    /// Never. No event names a picture, and the server asks no host.
    #[default]
    Off,
    /// The server fetches a picture when a client asks for it.
    Fetch,
}

/// The anti-idle of a world: its mode, its command and its seconds, from 1 to 86400. The
/// command is not empty and holds no CR and no LF. The mode [`AntiIdleMode::Idle`] always has a
/// command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AntiIdle {
    mode: AntiIdleMode,
    command: Option<String>,
    seconds: u32,
}

impl AntiIdle {
    /// An anti-idle with `mode`, `command` and `seconds`.
    ///
    /// # Errors
    ///
    /// A [`FieldError`] when `command` is empty or holds a CR or an LF, `seconds` is not from 1
    /// to 86400, or the mode is [`AntiIdleMode::Idle`] with no command.
    pub fn new(
        mode: AntiIdleMode,
        command: Option<String>,
        seconds: u32,
    ) -> Result<Self, FieldError> {
        check::check_anti_idle(command.as_deref(), Some(seconds))?;
        if mode == AntiIdleMode::Idle && command.is_none() {
            return Err(FieldError::new(
                "anti_idle.command",
                "it is not set, and anti_idle.mode is \"idle\"",
            ));
        }
        Ok(Self {
            mode,
            command,
            seconds,
        })
    }

    /// The mode.
    #[must_use]
    pub fn mode(&self) -> AntiIdleMode {
        self.mode
    }

    /// The command, or none for a world that sets none.
    #[must_use]
    pub fn command(&self) -> Option<&str> {
        self.command.as_deref()
    }

    /// The seconds with no line before the anti-idle line.
    #[must_use]
    pub fn seconds(&self) -> u32 {
        self.seconds
    }

    /// The command and the seconds of the mode [`AntiIdleMode::Idle`], or none for the mode
    /// [`AntiIdleMode::Off`].
    #[must_use]
    pub fn active(&self) -> Option<(&str, u32)> {
        match (self.mode, &self.command) {
            (AntiIdleMode::Idle, Some(command)) => Some((command, self.seconds)),
            // `new` refuses the mode `idle` with no command.
            (AntiIdleMode::Idle, None) | (AntiIdleMode::Off, _) => None,
        }
    }
}

impl Default for AntiIdle {
    /// The mode `off`, no command, and the seconds of [`WorldDefaults`].
    fn default() -> Self {
        let defaults = WorldDefaults::default();
        Self {
            mode: defaults.anti_idle_mode,
            command: None,
            seconds: defaults.anti_idle_seconds,
        }
    }
}

/// The pattern of the line that asks the game to close the connection. A clone is cheap.
#[derive(Clone, Debug)]
pub struct QuitPattern(Regex);

impl QuitPattern {
    /// The pattern `text`, with the syntax and the limits of the pattern of a line rule. An empty
    /// text gives a pattern that matches each line, so the caller drops an empty text first.
    ///
    /// # Errors
    ///
    /// A [`FieldError`] for a text that does not compile.
    pub fn new(text: &str) -> Result<Self, FieldError> {
        check::name_pattern("quit_pattern", text, false).map(Self)
    }

    /// The regex.
    #[must_use]
    pub fn regex(&self) -> &Regex {
        &self.0
    }
}

impl PartialEq for QuitPattern {
    fn eq(&self, other: &Self) -> bool {
        self.0.as_str() == other.0.as_str()
    }
}

/// The value of `reconnect.mode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReconnectMode {
    /// Waits longer before each attempt.
    #[default]
    Backoff,
    /// Never reconnects.
    Off,
}

/// A wait that grows by a factor with each attempt up to a cap, with an extra time that grows
/// with the attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Exponential {
    first: Duration,
    cap: Duration,
    factor: u32,
}

impl Exponential {
    /// A wait whose base starts at `first`, doubles with each attempt, and never passes `cap`,
    /// before the extra time of [`Exponential::wait`].
    #[must_use]
    pub const fn new(first: Duration, cap: Duration) -> Self {
        Self {
            first,
            cap,
            factor: 2,
        }
    }

    /// The same wait, with a base that grows by `factor` with each attempt.
    #[must_use]
    const fn with_factor(self, factor: u32) -> Self {
        Self { factor, ..self }
    }

    /// The wait before the attempt `attempt`, from 1: `min(first * factor^(attempt-1), cap)`, plus an
    /// extra time. `draw` sets the extra time, from 0 for none to `u32::MAX` for
    /// `min(0.05 * attempt, 0.20)` times the wait. Attempt 0 counts as attempt 1.
    #[must_use]
    pub fn wait(&self, attempt: u32, draw: u32) -> Duration {
        let base = self
            .factor
            .checked_pow(attempt.saturating_sub(1))
            .and_then(|power| self.first.checked_mul(power))
            .map_or(self.cap, |wait| wait.min(self.cap));
        let share = (0.05 * f64::from(attempt.max(1))).min(0.20);
        let extra = share * f64::from(draw) / f64::from(u32::MAX);
        base.mul_f64(1.0 + extra)
    }
}

/// The waits of a reconnect: the first wait and the cap, in seconds, and the number of failed
/// attempts in a row before the world stops. The first wait is from 1 to 3600 and not greater
/// than the cap, the cap is from 1 to 86400, and the attempts are from 0 to 10000. With 0
/// attempts, the world never stops. The waits after failed reads of the secret start at the first
/// wait too, but have their own factor, from 1 to 10, and their own cap, from 1 to 86400.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Backoff {
    initial: u32,
    max: u32,
    attempts: u32,
    secret_factor: u32,
    secret_max: u32,
}

impl Backoff {
    /// The default of `reconnect.secret_factor`.
    const SECRET_FACTOR: u32 = 4;

    /// The default of `reconnect.secret_max`, in seconds.
    const SECRET_MAX: u32 = 600;

    /// A backoff from `initial` seconds up to `max` seconds, which stops after `attempts`. The
    /// waits after a failed read of the secret have the default factor and the default cap.
    ///
    /// # Errors
    ///
    /// A [`FieldError`] when a value is out of its range, or `initial` is greater than `max`.
    pub fn new(initial: u32, max: u32, attempts: u32) -> Result<Self, FieldError> {
        check::check_reconnect(&ReconnectFields {
            initial: Some(initial),
            max: Some(max),
            attempts: Some(attempts),
            ..ReconnectFields::default()
        })?;
        check::check_first_wait(initial, max)?;
        Ok(Self {
            initial,
            max,
            attempts,
            secret_factor: Self::SECRET_FACTOR,
            secret_max: Self::SECRET_MAX,
        })
    }

    /// The same backoff, whose waits after failed reads of the secret grow by `factor` up to
    /// `max` seconds. The cap can be less than the first wait, and each wait is then the cap plus
    /// the extra time.
    ///
    /// # Errors
    ///
    /// A [`FieldError`] when a value is out of its range.
    pub fn with_secret(self, factor: u32, max: u32) -> Result<Self, FieldError> {
        check::check_reconnect(&ReconnectFields {
            secret_factor: Some(factor),
            secret_max: Some(max),
            ..ReconnectFields::default()
        })?;
        Ok(Self {
            secret_factor: factor,
            secret_max: max,
            ..self
        })
    }

    /// The first wait, in seconds.
    #[must_use]
    pub fn initial(&self) -> u32 {
        self.initial
    }

    /// The cap of each wait after a drop or a failed connect, in seconds.
    #[must_use]
    pub fn max(&self) -> u32 {
        self.max
    }

    /// The number of failed attempts in a row before the world stops, or 0 for no limit.
    #[must_use]
    pub fn attempts(&self) -> u32 {
        self.attempts
    }

    /// The factor between two waits after failed reads of the secret.
    #[must_use]
    pub fn secret_factor(&self) -> u32 {
        self.secret_factor
    }

    /// The cap of each wait after a failed read of the secret, in seconds.
    #[must_use]
    pub fn secret_max(&self) -> u32 {
        self.secret_max
    }

    /// The wait after the drop or the failed connect `failures` in a row, from 1: see
    /// [`Exponential::wait`].
    #[must_use]
    pub fn wait(&self, failures: u32, draw: u32) -> Duration {
        self.waits(self.max).wait(failures, draw)
    }

    /// The wait after the failed read `reads` of the secret in a row, from 1: see
    /// [`Exponential::wait`].
    #[must_use]
    pub fn secret_wait(&self, reads: u32, draw: u32) -> Duration {
        self.waits(self.secret_max)
            .with_factor(self.secret_factor)
            .wait(reads, draw)
    }

    /// The waits from the first wait up to `cap` seconds.
    fn waits(&self, cap: u32) -> Exponential {
        Exponential::new(
            Duration::from_secs(u64::from(self.initial)),
            Duration::from_secs(u64::from(cap)),
        )
    }

    /// Whether a connection that stayed up for `up` starts the count of attempts again.
    #[must_use]
    pub fn resets(&self, up: Duration) -> bool {
        up >= Duration::from_secs(u64::from(self.max))
    }

    /// Whether the world stops after `failed` failed attempts in a row.
    #[must_use]
    pub fn stops(&self, failed: u32) -> bool {
        self.attempts != 0 && failed >= self.attempts
    }
}

/// Whether a world reconnects after a drop that the player did not ask for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reconnect {
    /// It reconnects with these waits.
    Backoff(Backoff),
    /// It does not reconnect.
    Off,
}

impl Reconnect {
    /// The wait after the drop or the failed connect `failures` in a row, as [`Backoff::wait`]
    /// gives it, or none with no reconnect.
    #[must_use]
    pub fn wait(&self, failures: u32, draw: u32) -> Option<Duration> {
        match self {
            Self::Backoff(backoff) => Some(backoff.wait(failures, draw)),
            Self::Off => None,
        }
    }
}

/// One rule: its name, its table, and the layer that added it.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// The name, unique among the rules of a world.
    pub name: String,
    /// The table of the rule, without its name.
    pub table: toml::Table,
    /// The layer that added the entry.
    pub origin: LayerOrigin,
}

/// One Lua script of a world.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Script {
    /// The name, unique among the scripts of a world.
    pub name: String,
    /// The origin of the layer that holds the script: its file, a built-in type or a plugin.
    pub origin: LayerOrigin,
    /// The bytes of the script. A script that is not UTF-8 text fails at its load.
    pub text: Vec<u8>,
}

/// The TLS of a world. A pin cannot go with a plain TCP connection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TlsSettings {
    /// A plain TCP connection.
    #[default]
    Off,
    /// A connection with TLS.
    On {
        /// The fingerprint of the one certificate that the world trusts. With none, the world
        /// trusts the certificates that the roots of the system accept.
        pin: Option<Fingerprint>,
    },
}

impl TlsSettings {
    /// Whether the connection uses TLS.
    #[must_use]
    pub const fn enabled(self) -> bool {
        matches!(self, Self::On { .. })
    }

    /// The pin, if the world has one.
    #[must_use]
    pub const fn pin(self) -> Option<Fingerprint> {
        match self {
            Self::Off => None,
            Self::On { pin } => pin,
        }
    }
}

/// What differs between two readings of one world.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    /// A setting that an open connection takes at once differs.
    pub live: bool,
    /// `autoconnect` differs, which is no setting of a connection.
    pub autoconnect: bool,
    /// The name of each setting that waits for the next connect and differs.
    pub waits: [Option<&'static str>; 4],
}

/// One world after the merge of its configuration layers.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedWorld {
    /// The name of the world.
    pub name: WorldName,
    /// The host of the game. The resolver never gives an empty host, but
    /// [`ResolvedWorld::new`] does.
    pub host: String,
    /// The port of the game. The resolver never gives port 0, but [`ResolvedWorld::new`] does.
    pub port: u16,
    /// The TLS of the connection.
    pub tls: TlsSettings,
    /// Whether the world connects at the start of the server.
    pub autoconnect: bool,
    /// The character set of the text.
    pub charset: Charset,
    /// The width of the window.
    pub columns: u16,
    /// The height of the window.
    pub rows: u16,
    /// The count of KiB of a line that a line rule or a name pattern sees.
    pub match_kib: MatchKib,
    /// The text that the game reads as a line break inside one command, or none for a world
    /// that takes only a text of one line.
    pub line_break: Option<LineBreak>,
    /// The pattern of the line that asks the game to close the connection, or none for a world
    /// with no quit command.
    pub quit_pattern: Option<QuitPattern>,
    /// The login, or none for a world that logs in by hand.
    pub login: Option<Login>,
    /// The keepalive, or none for the mode `off`.
    pub keepalive: Option<Keepalive>,
    /// The anti-idle line, whatever its mode.
    pub anti_idle: AntiIdle,
    /// Whether the world reconnects after a drop.
    pub reconnect: Reconnect,
    /// The commands that take names, and the patterns that find a sender.
    pub names: Names,
    /// Whether the server gives the pictures that the lines name.
    pub images: ImagesMode,
    /// How the world takes a quote of lines of its log.
    pub quote: Quote,
    /// What counts as an IC line of the world.
    pub ic: Ic,
    /// The rules, in the order of the check: the character, a plugin, the game, the user types
    /// from the type of the game, the global layer, and then the built-in types. The rules of
    /// one layer are in the order of its file. A rule that replaces an inherited rule has the
    /// place of its own layer.
    pub rules: Rules,
    /// The scripts, in their run order: the character, a plugin, the game, the global layer,
    /// and then each type from the type of the game to the last type. Inside a layer, they are
    /// in the byte order of their file names. A script that replaces an inherited script runs
    /// in the place of the layer that first held its name.
    pub scripts: Vec<Script>,
    /// The names of the type chain, from the type of the game to the last type.
    pub types: Vec<String>,
    /// The source of each field that the world has, by its path such as `login.name`.
    pub sources: BTreeMap<String, LayerOrigin>,
}

impl ResolvedWorld {
    /// The login name as a name of a player, or none for a world with no login. The names of
    /// players leave it out, as they leave out the character part of the world name.
    #[must_use]
    pub fn login_name(&self) -> Option<mu_config::PlayerName> {
        self.login
            .as_ref()
            // A login line can need double quotes around a name with a space.
            .and_then(|login| mu_config::PlayerName::new(login.name().trim().trim_matches('"')))
    }

    /// A world with the values of [`WorldDefaults`], no host, no login, no keepalive and no
    /// source.
    #[must_use]
    pub fn new(world: WorldName) -> Self {
        let defaults = WorldDefaults::default();
        Self {
            name: world,
            host: String::new(),
            port: 0,
            tls: if defaults.tls {
                TlsSettings::On { pin: None }
            } else {
                TlsSettings::Off
            },
            autoconnect: defaults.autoconnect,
            charset: defaults.charset,
            columns: defaults.columns,
            rows: defaults.rows,
            match_kib: defaults.match_kib,
            line_break: None,
            quit_pattern: None,
            login: None,
            keepalive: None,
            anti_idle: AntiIdle::default(),
            reconnect: Reconnect::Backoff(defaults.reconnect),
            names: Names::default(),
            images: defaults.images_mode,
            quote: Quote::default(),
            ic: Ic::default(),
            rules: Rules::default(),
            scripts: Vec::new(),
            types: Vec::new(),
            sources: BTreeMap::new(),
        }
    }

    /// The character set and the window size, which the framer of a connection takes.
    #[must_use]
    pub fn tune(&self) -> Tune {
        Tune {
            charset: self.charset,
            columns: self.columns,
            rows: self.rows,
        }
    }

    /// What differs from `old` to this world, sorted by what a reload does with it. It counts
    /// no difference of the name, the scripts, the type chain or the source of a value, and none of
    /// the layer of a rule.
    #[must_use]
    pub fn changes_from(&self, old: &Self) -> Changes {
        // Each field is named, so a new one cannot be left out.
        let Self {
            name: _,
            host,
            port,
            tls,
            autoconnect,
            charset,
            columns,
            rows,
            match_kib,
            line_break,
            quit_pattern,
            login,
            keepalive,
            anti_idle,
            reconnect,
            names,
            images,
            quote,
            ic,
            rules,
            scripts: _,
            types: _,
            sources: _,
        } = self;
        let live = *charset != old.charset
            || *columns != old.columns
            || *rows != old.rows
            || *match_kib != old.match_kib
            || *line_break != old.line_break
            || *quit_pattern != old.quit_pattern
            || *keepalive != old.keepalive
            || *anti_idle != old.anti_idle
            || *reconnect != old.reconnect
            || *names != old.names
            || *images != old.images
            || *quote != old.quote
            || *ic != old.ic
            || !rules.same_tables(&old.rules);
        Changes {
            live,
            autoconnect: *autoconnect != old.autoconnect,
            waits: [
                (*host != old.host).then_some("host"),
                (*port != old.port).then_some("port"),
                (*tls != old.tls).then_some("tls"),
                (*login != old.login).then_some("login"),
            ],
        }
    }

    /// Whether the scripts of `other` are the same and see the same world: the names and the
    /// texts in the run order, the type chain and the login name. The file of a script does
    /// not count. Two worlds with no script are the same.
    #[must_use]
    pub fn same_scripts(&self, other: &Self) -> bool {
        fn texts(world: &ResolvedWorld) -> impl Iterator<Item = (&str, &[u8])> {
            world
                .scripts
                .iter()
                .map(|script| (script.name.as_str(), script.text.as_slice()))
        }
        let login = |world: &Self| world.login.as_ref().map(|login| login.name().to_owned());
        if self.scripts.is_empty() && other.scripts.is_empty() {
            return true;
        }
        texts(self).eq(texts(other)) && self.types == other.types && login(self) == login(other)
    }

    /// A world that logs in with the default template and its character part as the name.
    #[must_use]
    pub fn with_default_login(world: WorldName, secret: SecretRef) -> Self {
        // The default template and the rule of a world name pass the checks of `Login::new`.
        let login = Login {
            template: WorldDefaults::default().login_template.to_owned(),
            name: world.character().to_owned(),
            secret,
        };
        Self {
            login: Some(login),
            ..Self::new(world)
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn secs(seconds: u64) -> Duration {
        Duration::from_secs(seconds)
    }

    #[test]
    fn idle_deadlines() {
        let t0 = Instant::now();
        let idle = Keepalive::new(60).unwrap();
        for (last_write, last_keepalive, next) in [
            (None, None, 60),
            (Some(30), None, 90),
            (Some(30), Some(90), 150),
            (Some(100), Some(90), 160),
        ] {
            let at = |seconds: Option<u64>| seconds.map(|seconds| t0 + secs(seconds));
            assert_eq!(
                idle.deadline(t0, at(last_write), at(last_keepalive)),
                t0 + secs(next),
                "{last_write:?} {last_keepalive:?}"
            );
        }
    }

    proptest! {
        #[test]
        fn keepalive_deadline_is_one_period_after_the_latest_time(
            seconds in 1..=86_400_u32,
            connected in 0..=200_000_u64,
            last_write in proptest::option::of(0..=200_000_u64),
            last_keepalive in proptest::option::of(0..=200_000_u64),
        ) {
            let t0 = Instant::now();
            let at = |offset| t0 + secs(offset);
            let deadline = Keepalive::new(seconds).unwrap().deadline(
                at(connected),
                last_write.map(at),
                last_keepalive.map(at),
            );
            let ends: Vec<Instant> = [Some(connected), last_write, last_keepalive]
                .into_iter()
                .flatten()
                .map(|time| at(time) + secs(u64::from(seconds)))
                .collect();
            prop_assert!(ends.iter().all(|end| deadline >= *end), "before a period ended");
            prop_assert!(ends.contains(&deadline), "not at the end of a period");
        }
    }

    /// A source that gives fixed layers.
    struct Layers(Vec<Layer>);

    impl LayerSource for Layers {
        fn layers(&self) -> Result<Vec<Layer>, ConfigError> {
            Ok(self.0.clone())
        }
    }

    /// The world `alpha/aria` of a game that extends no type, with the fields `character` of its
    /// character.
    fn with_character(character: LayerFields) -> ResolvedWorld {
        let layer = |key, path: &str, fields| Layer {
            key,
            origin: LayerOrigin::File(path.to_owned()),
            trust: Trust::Owner,
            extends: None,
            fields,
        };
        let game = LayerFields {
            host: Some("mux.example.org".to_owned()),
            port: Some(4201),
            ..LayerFields::default()
        };
        let layers = Layers(vec![
            layer(LayerKey::Game("alpha".to_owned()), "games/alpha.toml", game),
            layer(
                LayerKey::Character("alpha/aria".parse().unwrap()),
                "characters/alpha/aria.toml",
                character,
            ),
        ]);
        resolve(&[&layers]).unwrap().remove(0)
    }

    /// The world of [`with_character`] with the table `quote` of its character.
    fn with_quote(quote: QuoteFields) -> ResolvedWorld {
        with_character(LayerFields {
            quote: Some(quote),
            ..LayerFields::default()
        })
    }

    #[test]
    fn a_change_of_each_ic_field_is_live() {
        let with_ic = |ic: IcFields| {
            with_character(LayerFields {
                ic: Some(ic),
                ..LayerFields::default()
            })
        };
        let old = with_ic(IcFields::default());
        let equal = with_ic(IcFields::default());
        assert_eq!(equal.changes_from(&old), Changes::default());
        for (field, ic) in [
            (
                "commands",
                IcFields {
                    commands: Some(vec!["say".to_owned()]),
                    ..IcFields::default()
                },
            ),
            (
                "answer_ms",
                IcFields {
                    answer_ms: Some(500),
                    ..IcFields::default()
                },
            ),
            (
                "login_ms",
                IcFields {
                    login_ms: Some(500),
                    ..IcFields::default()
                },
            ),
        ] {
            assert!(with_ic(ic).changes_from(&old).live, "{field}");
        }
    }

    #[test]
    fn a_change_of_each_quote_field_is_live() {
        let old = with_quote(QuoteFields::default());
        let equal = with_quote(QuoteFields::default());
        assert_eq!(equal.changes_from(&old), Changes::default());
        let escape = EscapeFields([("%".to_owned(), "%%".to_owned())].into());
        for (field, quote) in [
            (
                "prefix",
                QuoteFields {
                    prefix: Some("say ".to_owned()),
                    ..QuoteFields::default()
                },
            ),
            (
                "escape",
                QuoteFields {
                    escape: Some(escape),
                    ..QuoteFields::default()
                },
            ),
            (
                "max_bytes",
                QuoteFields {
                    max_bytes: Some(100),
                    ..QuoteFields::default()
                },
            ),
            (
                "wait_ms",
                QuoteFields {
                    wait_ms: Some(500),
                    ..QuoteFields::default()
                },
            ),
            (
                "header",
                QuoteFields {
                    header: Some("replay starts".to_owned()),
                    ..QuoteFields::default()
                },
            ),
            (
                "footer",
                QuoteFields {
                    footer: Some("replay ends".to_owned()),
                    ..QuoteFields::default()
                },
            ),
            (
                "exclude",
                QuoteFields {
                    exclude: Some(vec!["^OOC".to_owned()]),
                    ..QuoteFields::default()
                },
            ),
        ] {
            let changes = with_quote(quote).changes_from(&old);
            assert!(changes.live, "{field}");
        }
    }

    fn backoff(initial: u32, max: u32) -> Backoff {
        Backoff::new(initial, max, 30).unwrap()
    }

    /// `min(initial * 2^(attempt-1), max)` in seconds, computed apart from [`Backoff::wait`].
    fn base_wait(initial: u32, max: u32, attempt: u32) -> f64 {
        let shift = attempt - 1;
        let wait = if shift >= 64 {
            u128::from(max)
        } else {
            (u128::from(initial) << shift).min(u128::from(max))
        };
        #[expect(
            clippy::cast_precision_loss,
            reason = "the wait is at most 86400 seconds"
        )]
        let wait = wait as f64;
        wait
    }

    #[test]
    fn waits_double_up_to_the_cap() {
        let waits: Vec<u64> = (1..=8)
            .map(|attempt| backoff(1, 60).wait(attempt, 0).as_secs())
            .collect();
        assert_eq!(waits, [1, 2, 4, 8, 16, 32, 60, 60]);
    }

    #[test]
    fn the_retry_schedule() {
        let retry = Exponential::new(Duration::from_millis(100), Duration::from_secs(10));
        let waits: Vec<u128> = (1..=9)
            .map(|attempt| retry.wait(attempt, 0).as_millis())
            .collect();
        assert_eq!(
            waits,
            [100, 200, 400, 800, 1600, 3200, 6400, 10_000, 10_000]
        );
    }

    #[test]
    fn largest_extra_time_of_each_attempt() {
        for (attempt, share) in [(1, 0.05), (2, 0.10), (3, 0.15), (4, 0.20), (5, 0.20)] {
            let base = base_wait(1, 60, attempt);
            let wait = backoff(1, 60).wait(attempt, u32::MAX).as_secs_f64();
            assert!(
                (wait - base * (1.0 + share)).abs() < 1e-9,
                "attempt {attempt}: {wait}"
            );
        }
    }

    #[test]
    fn stable_connection_resets_the_count() {
        assert!(backoff(1, 60).resets(secs(60)));
    }

    #[test]
    fn short_connection_does_not_reset_the_count() {
        assert!(!backoff(1, 60).resets(secs(59)));
    }

    #[test]
    fn stops_after_the_last_attempt() {
        let three = Backoff::new(1, 60, 3).unwrap();
        assert_eq!([2, 3].map(|failed| three.stops(failed)), [false, true]);
        let no_limit = Backoff::new(1, 60, 0).unwrap();
        assert!(!no_limit.stops(u32::MAX));
    }

    #[test]
    fn reconnect_off_has_no_wait() {
        assert_eq!(Reconnect::Off.wait(1, 0), None);
    }

    /// `min(initial * factor^(reads-1), cap)` in seconds, computed apart from
    /// [`Backoff::secret_wait`].
    fn secret_base(initial: u32, factor: u32, cap: u32, reads: u32) -> u128 {
        let mut base = u128::from(initial);
        // With a factor of 2 or more, 32 steps pass each cap.
        for _ in 1..reads.min(32) {
            base = (base * u128::from(factor)).min(u128::from(cap));
        }
        base.min(u128::from(cap))
    }

    #[test]
    fn the_first_secret_wait_over_the_cap() {
        let backoff = Backoff::new(3_600, 3_600, 30).unwrap();
        assert_eq!(
            [0, u32::MAX].map(|draw| backoff.secret_wait(1, draw).as_secs()),
            [600, 630]
        );
    }

    #[test]
    fn the_largest_secret_waits() {
        let backoff = Backoff::new(3_600, 86_400, 0)
            .and_then(|backoff| backoff.with_secret(10, 86_400))
            .unwrap();
        for reads in (1..=100).chain([u32::MAX]) {
            let wait = backoff.secret_wait(reads, u32::MAX).as_secs_f64();
            assert!(wait <= 86_400.0 * 1.2 + 1e-6, "{reads}: {wait}");
        }
    }

    proptest::proptest! {
        #[test]
        fn each_secret_wait_is_in_its_bounds(
            initial in 1_u32..=3_600,
            factor in 1_u32..=10,
            cap in 1_u32..=86_400,
            reads in proptest::prop_oneof![
                proptest::strategy::Just(1_u32),
                proptest::strategy::Just(u32::MAX),
                1_u32..=40,
            ],
            draw in proptest::arbitrary::any::<u32>(),
        ) {
            for factor in [1, factor] {
                let backoff = Backoff::new(initial, 3_600, 0)
                    .and_then(|backoff| backoff.with_secret(factor, cap))
                    .unwrap();
                let base = secret_base(initial, factor, cap, reads);
                let wait = backoff.secret_wait(reads, draw).as_nanos();
                let base = base * 1_000_000_000;
                proptest::prop_assert!(wait >= base, "{wait} < {base}");
                proptest::prop_assert!(wait <= base * 12 / 10 + 1_000, "{wait} > 1.2 * {base}");
            }
        }

        #[test]
        fn extra_time_reaches_its_cap(
            attempt in proptest::prop_oneof![
                proptest::strategy::Just(4_u32),
                proptest::strategy::Just(u32::MAX),
                4_u32..=u32::MAX,
            ],
            draws in proptest::collection::vec(proptest::arbitrary::any::<u32>(), 1000),
        ) {
            for (initial, max) in [(1, 60), (3_600, 86_400)] {
                let base = base_wait(initial, max, attempt);
                let mut top = 0.0_f64;
                for &draw in &draws {
                    let wait = backoff(initial, max).wait(attempt, draw).as_secs_f64();
                    proptest::prop_assert!(wait >= base, "{wait} < {base}");
                    proptest::prop_assert!(wait <= base * 1.20 + 1e-6, "{wait} > 1.2 * {base}");
                    top = top.max(wait / base - 1.0);
                }
                proptest::prop_assert!(top > 0.15, "the extra time reached only {top}");
            }
        }
    }

    #[test]
    fn anti_idle_is_active_only_in_the_mode_idle() {
        let command = || Some("@@".to_owned());
        let off = AntiIdle::new(AntiIdleMode::Off, command(), 600).unwrap();
        let idle = AntiIdle::new(AntiIdleMode::Idle, command(), 600).unwrap();
        assert_eq!((off.active(), idle.active()), (None, Some(("@@", 600))));
    }

    #[test]
    fn anti_idle_refuses_the_mode_idle_with_no_command() {
        let error = AntiIdle::new(AntiIdleMode::Idle, None, 600).unwrap_err();
        assert_eq!(error.field(), "anti_idle.command");
    }

    #[test]
    fn default_login_uses_the_character_part() {
        let world = ResolvedWorld::with_default_login(
            "alpha/aria".parse().unwrap(),
            "env:ALPHA_PW".parse().unwrap(),
        );
        assert_eq!(world.login.unwrap().line("pw"), "connect aria pw");
    }

    #[test]
    fn login_refuses_a_bad_template_or_name() {
        let secret = || "env:PW".parse::<SecretRef>().unwrap();
        for (template, name, field) in [
            ("connect {login}", "aria", "login.template"),
            ("connect {login} {password}\nlook", "aria", "login.template"),
            ("connect {login} {password}", "aria\r", "login.name"),
        ] {
            let error = Login::new(template, name, secret()).unwrap_err();
            assert_eq!(error.field(), field, "{template:?} {name:?}");
        }
        assert!(Login::new("connect {login} {password}", "aria", secret()).is_ok());
    }

    #[test]
    fn keepalive_takes_1_to_86400_seconds() {
        let results = [0, 1, 86_400, 86_401].map(|seconds| Keepalive::new(seconds).is_ok());
        assert_eq!(results, [false, true, true, false]);
    }

    #[test]
    fn match_kib_new_takes_8_to_32() {
        let taken = [7, 8, 32, 33].map(|kib| MatchKib::new(kib).is_ok());
        assert_eq!(taken, [false, true, true, false]);
    }
}
