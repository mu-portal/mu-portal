//! The layers of the configuration, and the seam that gives them to the resolver.

use std::collections::BTreeMap;
use std::fmt;
use std::marker::PhantomData;

use serde::de::{MapAccess, Visitor, value::MapAccessDeserializer};
use serde::{Deserialize, Deserializer, Serialize};

use crate::world_name::WorldName;

use super::error::ConfigError;
use super::{AntiIdleMode, ImagesMode, KeepaliveMode, ReconnectMode};

/// What a layer configures.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LayerKey {
    /// `global.toml`, which reaches each world.
    Global,
    /// A type, built in or from `types/<name>.toml`.
    Type(String),
    /// A game, from `games/<game>.toml`.
    Game(String),
    /// A character, which makes one world.
    Character(WorldName),
    /// A layer of a plugin, which sits between the game and the character.
    Plugin(String),
}

/// How far the resolver trusts a layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trust {
    /// A layer of the owner, which sets any field.
    Owner,
    /// A layer of a shared plugin, which cannot set the connection, the login, the list of players, the
    /// anti-idle line or the mode of the images.
    SharedPlugin,
}

/// Where a layer, or a field of a resolved world, comes from.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LayerOrigin {
    /// A file, by its path relative to the configuration directory, with `/` between parts.
    File(String),
    /// A built-in type, by its name.
    BuiltIn(String),
    /// A plugin, by its name.
    Plugin(String),
    /// The defaults of a world.
    Default,
    /// More than one layer, each of which gave a part of the value, in the order of the merge.
    Several(Vec<LayerOrigin>),
}

impl fmt::Display for LayerOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File(path) => f.write_str(path),
            Self::BuiltIn(name) => write!(f, "built-in {name}"),
            Self::Plugin(name) => write!(f, "plugin {name}"),
            Self::Default => f.write_str("default"),
            Self::Several(origins) => {
                for (place, origin) in origins.iter().enumerate() {
                    if place > 0 {
                        f.write_str(", ")?;
                    }
                    origin.fmt(f)?;
                }
                Ok(())
            }
        }
    }
}

/// One layer of the configuration.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    /// What the layer configures.
    pub key: LayerKey,
    /// Where the layer comes from.
    pub origin: LayerOrigin,
    /// How far the resolver trusts the layer.
    pub trust: Trust,
    /// The type that a game or a type extends.
    pub extends: Option<String>,
    /// The fields that the layer sets.
    pub fields: LayerFields,
}

/// A source of layers, such as a directory of TOML files.
pub trait LayerSource {
    /// The layers of the source.
    ///
    /// # Errors
    ///
    /// An error that names the file and the field that the source cannot read.
    fn layers(&self) -> Result<Vec<Layer>, ConfigError>;
}

/// One Lua script of a layer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScriptFile {
    /// The name: the name of the file without `.lua`.
    pub name: String,
    /// The path of the file, relative to the configuration directory, with `/` between parts.
    /// A script of a built-in type has no file, and its path is empty.
    pub path: String,
    /// The bytes of the file. A script that is not UTF-8 text fails at its load.
    pub text: Vec<u8>,
}

/// The fields of one layer. A field that the layer does not set is `None`.
///
/// The merge serializes the fields, and a `None` field is left out, so it keeps the value of
/// an earlier layer. The rules, the scripts, `disable` and `ic.commands` stay out of the merge.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LayerFields {
    /// The host of the game.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// The port of the game.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    /// The table `tls`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tls: Option<TlsFields>,
    /// Whether the world connects at the start of the server.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub autoconnect: Option<bool>,
    /// The name of the character set, such as `iso-8859-1`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub charset: Option<String>,
    /// The width of the window.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub columns: Option<u16>,
    /// The height of the window.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rows: Option<u16>,
    /// The text that the game reads as a line break inside one command, such as `%r`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_break: Option<String>,
    /// The pattern of the line that asks the game to close the connection. Empty means none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quit_pattern: Option<String>,
    /// The count of KiB of a line that a line rule or a name pattern sees.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub match_kib: Option<u16>,
    /// The table `login`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub login: Option<LoginFields>,
    /// The table `keepalive`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keepalive: Option<KeepaliveFields>,
    /// The table `anti_idle`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anti_idle: Option<AntiIdleFields>,
    /// The table `reconnect`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reconnect: Option<ReconnectFields>,
    /// The table `names`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub names: Option<NamesFields>,
    /// The table `images`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub images: Option<ImagesFields>,
    /// The table `quote`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote: Option<QuoteFields>,
    /// The table `ic`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ic: Option<IcFields>,
    /// The table `rules`: the table of each rule by its name, in the order of the file.
    #[serde(skip)]
    pub rules: toml::Table,
    /// The Lua scripts of the layer, which are no field of the TOML text.
    #[serde(skip)]
    pub scripts: Vec<ScriptFile>,
    /// The table `disable`.
    #[serde(skip)]
    pub disable: DisableFields,
}

/// The fields of the table `disable`: the names of the inherited entries that the layer removes.
/// The global layer inherits nothing, so its lists name entries of the built-in types.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DisableFields {
    /// The names of the rules.
    #[serde(default)]
    pub rules: Vec<String>,
    /// The names of the scripts.
    #[serde(default)]
    pub scripts: Vec<String>,
}

/// The fields of the table `login`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoginFields {
    /// The line to send, with `{login}` and `{password}` in it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    /// The login name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The secret reference of the password, such as `env:ARIA_PW`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secret: Option<String>,
}

/// The fields of the table `tls`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TlsFields {
    /// Whether the connection uses TLS.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// The SHA-256 fingerprint of the one certificate that the world trusts, as text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pin: Option<String>,
}

/// The fields of the table `keepalive`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeepaliveFields {
    /// Whether the keepalive runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<KeepaliveMode>,
    /// The seconds with no write before a NOP.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seconds: Option<u32>,
}

/// The fields of the table `anti_idle`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AntiIdleFields {
    /// Whether the anti-idle line goes out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<AntiIdleMode>,
    /// The line to send.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// The seconds with no line before the anti-idle line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seconds: Option<u32>,
}

/// The fields of the table `reconnect`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReconnectFields {
    /// Whether the world reconnects.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<ReconnectMode>,
    /// The first wait, in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub initial: Option<u32>,
    /// The cap of each wait after a drop or a failed connect, in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<u32>,
    /// The number of failed attempts in a row before the world stops, or 0 for no limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attempts: Option<u32>,
    /// The factor between two waits after failed reads of the secret.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secret_factor: Option<u32>,
    /// The cap of each wait after a failed read of the secret, in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secret_max: Option<u32>,
}

/// The fields of the table `names`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NamesFields {
    /// The commands that take the names of players.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commands: Option<Vec<String>>,
    /// The patterns whose group 1 is the sender of a line from the game.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patterns: Option<Vec<String>>,
    /// The table `names.who`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub who: Option<WhoFields>,
    /// The page form of the world, such as `page {names}={text}`. Empty means no page form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply: Option<String>,
    /// The patterns whose groups are the other persons of a page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pages: Option<Vec<String>>,
}

/// The fields of the table `images`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImagesFields {
    /// Whether the server fetches the pictures that the lines name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<ImagesMode>,
}

/// The fields of the table `quote`: how a world takes a quote of lines of its log.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuoteFields {
    /// The text before each text of a quote, such as `@emit `.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    /// The table `quote.escape`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub escape: Option<EscapeFields>,
    /// The most bytes of one text of a quote, or 0 for one text for each line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_bytes: Option<u32>,
    /// The wait between two texts of a quote, in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait_ms: Option<u32>,
    /// The text that goes before the lines of a quote, or an empty text for none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub header: Option<String>,
    /// The text that goes after the lines of a quote, or an empty text for none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub footer: Option<String>,
    /// The patterns of the lines that are no IC lines.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exclude: Option<Vec<String>>,
}

/// The fields of the table `ic`: what counts as an IC line.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IcFields {
    /// The scene commands. The merge replaces a list, and the lists of the layers add up, so the
    /// list stays out of the merge.
    #[serde(default, skip_serializing)]
    pub commands: Option<Vec<String>>,
    /// The time after a sent line in which a line of the game is its answer, in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer_ms: Option<u32>,
    /// The time after a login in which a line of the game is text of the login, in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub login_ms: Option<u32>,
}

/// The table `quote.escape`: the text that replaces each character of a quoted line.
///
/// The merge joins two tables key by key, and a later layer must replace the whole table. So
/// the table serializes as a list of pairs, which the merge replaces.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Vec<(String, String)>", into = "Vec<(String, String)>")]
pub struct EscapeFields(pub BTreeMap<String, String>);

impl From<Vec<(String, String)>> for EscapeFields {
    fn from(pairs: Vec<(String, String)>) -> Self {
        Self(pairs.into_iter().collect())
    }
}

impl From<EscapeFields> for Vec<(String, String)> {
    fn from(escape: EscapeFields) -> Self {
        escape.0.into_iter().collect()
    }
}

/// The table `quote` of a file. Its `escape` is a table there, and no list of pairs.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct QuoteFile {
    prefix: Option<String>,
    #[serde(default, deserialize_with = "table")]
    escape: Option<BTreeMap<String, String>>,
    max_bytes: Option<u32>,
    wait_ms: Option<u32>,
    header: Option<String>,
    footer: Option<String>,
    exclude: Option<Vec<String>>,
}

impl From<QuoteFile> for QuoteFields {
    fn from(file: QuoteFile) -> Self {
        Self {
            prefix: file.prefix,
            escape: file.escape.map(EscapeFields),
            max_bytes: file.max_bytes,
            wait_ms: file.wait_ms,
            header: file.header,
            footer: file.footer,
            exclude: file.exclude,
        }
    }
}

/// The fields of the table `names.who`: the list of the players of a game.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WhoFields {
    /// The line that asks the game for the list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// The pattern of the first line of the reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first: Option<String>,
    /// The pattern of a row of the reply, whose group 1 is a name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub row: Option<String>,
    /// The pattern of the last line of the reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last: Option<String>,
    /// Whether mu sends the command after a login.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto: Option<bool>,
}

/// One file of the configuration directory, as the parse reads it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LayerFile {
    extends: Option<String>,
    host: Option<String>,
    port: Option<u16>,
    #[serde(default, deserialize_with = "table")]
    tls: Option<TlsFields>,
    autoconnect: Option<bool>,
    charset: Option<String>,
    columns: Option<u16>,
    rows: Option<u16>,
    line_break: Option<String>,
    quit_pattern: Option<String>,
    match_kib: Option<u16>,
    #[serde(default, deserialize_with = "table")]
    login: Option<LoginFields>,
    #[serde(default, deserialize_with = "table")]
    keepalive: Option<KeepaliveFields>,
    #[serde(default, deserialize_with = "table")]
    anti_idle: Option<AntiIdleFields>,
    #[serde(default, deserialize_with = "table")]
    reconnect: Option<ReconnectFields>,
    #[serde(default, deserialize_with = "table")]
    names: Option<NamesFields>,
    #[serde(default, deserialize_with = "table")]
    images: Option<ImagesFields>,
    #[serde(default, deserialize_with = "table")]
    quote: Option<QuoteFile>,
    #[serde(default, deserialize_with = "table")]
    ic: Option<IcFields>,
    #[serde(default)]
    rules: toml::Table,
    #[serde(default, deserialize_with = "table")]
    disable: Option<DisableFields>,
}

impl LayerFile {
    /// The `extends` of the file, and its fields.
    pub(crate) fn split(self) -> (Option<String>, LayerFields) {
        let fields = LayerFields {
            host: self.host,
            port: self.port,
            tls: self.tls,
            autoconnect: self.autoconnect,
            charset: self.charset,
            columns: self.columns,
            rows: self.rows,
            line_break: self.line_break,
            quit_pattern: self.quit_pattern,
            match_kib: self.match_kib,
            login: self.login,
            keepalive: self.keepalive,
            anti_idle: self.anti_idle,
            reconnect: self.reconnect,
            names: self.names,
            images: self.images,
            quote: self.quote.map(QuoteFields::from),
            ic: self.ic,
            rules: self.rules,
            scripts: Vec::new(),
            disable: self.disable.unwrap_or_default(),
        };
        (self.extends, fields)
    }
}

/// A built-in type, which sets only quirks and line rules, and can extend another built-in type.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Quirks {
    extends: Option<String>,
    charset: Option<String>,
    line_break: Option<String>,
    quit_pattern: Option<String>,
    #[serde(default, deserialize_with = "table")]
    login: Option<QuirkLogin>,
    #[serde(default, deserialize_with = "table")]
    anti_idle: Option<QuirkAntiIdle>,
    #[serde(default, deserialize_with = "table")]
    names: Option<NamesFields>,
    #[serde(default, deserialize_with = "table")]
    quote: Option<QuirkQuote>,
    #[serde(default, deserialize_with = "table")]
    ic: Option<QuirkIc>,
    #[serde(default)]
    rules: toml::Table,
}

/// The table `quote` of a built-in type. A wait, a header, a footer and an exclude pattern are a
/// choice of the player, so a type sets none of them.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct QuirkQuote {
    prefix: Option<String>,
    #[serde(default, deserialize_with = "table")]
    escape: Option<BTreeMap<String, String>>,
    max_bytes: Option<u32>,
}

/// The table `login` of a built-in type.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct QuirkLogin {
    template: Option<String>,
}

/// The table `anti_idle` of a built-in type: its command alone.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct QuirkAntiIdle {
    command: Option<String>,
}

/// The table `ic` of a built-in type: its scene commands alone.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct QuirkIc {
    commands: Option<Vec<String>>,
}

impl Quirks {
    /// The `extends` of the type, and its fields.
    pub(crate) fn split(self) -> (Option<String>, LayerFields) {
        let fields = LayerFields {
            charset: self.charset,
            line_break: self.line_break,
            quit_pattern: self.quit_pattern,
            login: self.login.map(|login| LoginFields {
                template: login.template,
                ..LoginFields::default()
            }),
            anti_idle: self.anti_idle.map(|anti_idle| AntiIdleFields {
                command: anti_idle.command,
                ..AntiIdleFields::default()
            }),
            names: self.names,
            quote: self.quote.map(|quote| QuoteFields {
                prefix: quote.prefix,
                escape: quote.escape.map(EscapeFields),
                max_bytes: quote.max_bytes,
                ..QuoteFields::default()
            }),
            ic: self.ic.map(|ic| IcFields {
                commands: ic.commands,
                ..IcFields::default()
            }),
            rules: self.rules,
            ..LayerFields::default()
        };
        (self.extends, fields)
    }
}

/// Reads a table field as `T`, and refuses any other value. The derived `Deserialize` of a
/// struct also reads an array, by the order of the fields, and drops extra elements.
fn table<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    struct Table<T>(PhantomData<T>);

    impl<'de, T: Deserialize<'de>> Visitor<'de> for Table<T> {
        type Value = T;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a table")
        }

        fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<T, A::Error> {
            T::deserialize(MapAccessDeserializer::new(map))
        }
    }

    deserializer.deserialize_map(Table(PhantomData)).map(Some)
}
