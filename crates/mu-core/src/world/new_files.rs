//! The files of a new world: their paths, and the text of a new game file and of a new
//! character file.

use toml::{Table, Value};

use super::FieldError;
use super::check::{check_anti_idle, check_login};
use super::snapshot::SCRIPTS_DIR;
use crate::framer::Charset;
use crate::secret::SecretRef;
use crate::tls::Fingerprint;
use crate::world_name::{PART_RULE, WorldName, is_part};

/// The path of the game file of the world `world`, relative to the configuration directory.
#[must_use]
pub fn game_path(world: &WorldName) -> String {
    format!("games/{}.toml", world.game())
}

/// The path of the character file of `world`, relative to the configuration directory.
#[must_use]
pub fn character_path(world: &WorldName) -> String {
    format!("characters/{}/{}.toml", world.game(), world.character())
}

/// The path of the directory of the scripts of the character `world`, relative to the
/// configuration directory.
#[must_use]
pub fn character_scripts_path(world: &WorldName) -> String {
    format!(
        "{SCRIPTS_DIR}/characters/{}/{}",
        world.game(),
        world.character()
    )
}

/// The fields of a new game file. A value is left out of the file when it is none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewGame {
    host: Option<String>,
    port: Option<u16>,
    tls: Option<bool>,
    extends: String,
    pin: Option<Fingerprint>,
    charset: Option<Charset>,
}

impl NewGame {
    /// The fields of a new game that extends the type `extends`.
    ///
    /// # Errors
    ///
    /// A [`FieldError`] when `extends` is not the name of a type, `host` is empty, or `port`
    /// is 0.
    pub fn new(
        extends: String,
        host: Option<String>,
        port: Option<u16>,
        tls: Option<bool>,
    ) -> Result<Self, FieldError> {
        if extends.is_empty() {
            return Err(FieldError::new("extends", "must name a type"));
        }
        if !is_part(&extends) {
            return Err(FieldError::new("extends", format!("the name {PART_RULE}")));
        }
        if host.as_deref() == Some("") {
            return Err(FieldError::new("host", "must not be empty"));
        }
        if port == Some(0) {
            return Err(FieldError::new("port", "must be from 1 to 65535"));
        }
        Ok(Self {
            host,
            port,
            tls,
            extends,
            pin: None,
            charset: None,
        })
    }

    /// The same game, with the certificate pin `pin`.
    #[must_use]
    pub fn with_pin(mut self, pin: Option<Fingerprint>) -> Self {
        self.pin = pin;
        self
    }

    /// The same game, with the character set `charset`.
    #[must_use]
    pub fn with_charset(mut self, charset: Option<Charset>) -> Self {
        self.charset = charset;
        self
    }

    /// The text of the game file.
    #[must_use]
    pub fn text(&self) -> String {
        let mut table = Table::new();
        table.insert("extends".to_owned(), Value::String(self.extends.clone()));
        if let Some(host) = &self.host {
            table.insert("host".to_owned(), Value::String(host.clone()));
        }
        if let Some(port) = self.port {
            table.insert("port".to_owned(), Value::Integer(i64::from(port)));
        }
        if let Some(charset) = self.charset {
            table.insert(
                "charset".to_owned(),
                Value::String(charset.name().to_ascii_lowercase()),
            );
        }
        if self.tls.is_some() || self.pin.is_some() {
            let mut tls = Table::new();
            if let Some(enabled) = self.tls {
                tls.insert("enabled".to_owned(), Value::Boolean(enabled));
            }
            if let Some(pin) = self.pin {
                tls.insert("pin".to_owned(), Value::String(pin.to_string()));
            }
            table.insert("tls".to_owned(), Value::Table(tls));
        }
        table.to_string()
    }
}

/// The login of a new character file: a name and a secret reference.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewLogin {
    name: String,
    secret: SecretRef,
    template: Option<String>,
}

impl NewLogin {
    /// The login with the name `name` and the password at `secret`.
    ///
    /// # Errors
    ///
    /// A [`FieldError`] of `login.name` when `name` is empty or holds a CR or an LF.
    pub fn new(name: String, secret: SecretRef) -> Result<Self, FieldError> {
        if name.is_empty() {
            return Err(FieldError::new("login.name", "must not be empty"));
        }
        check_login(Some(&name), None)?;
        Ok(Self {
            name,
            secret,
            template: None,
        })
    }

    /// The same login, with the login template `template`.
    ///
    /// # Errors
    ///
    /// A [`FieldError`] of `login.template` when it holds a CR or an LF, or no `{password}`.
    pub fn with_template(mut self, template: String) -> Result<Self, FieldError> {
        check_login(None, Some(&template))?;
        self.template = Some(template);
        Ok(self)
    }

    /// The same login, with the password at `secret`.
    #[must_use]
    pub fn with_secret(mut self, secret: SecretRef) -> Self {
        self.secret = secret;
        self
    }

    /// The login name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// The settings of a new character file besides its login.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CharacterSettings {
    autoconnect: bool,
    anti_idle: Option<(String, u32)>,
}

impl CharacterSettings {
    /// Whether the world connects at the start of the server, and the anti-idle line with its
    /// idle time in seconds.
    ///
    /// # Errors
    ///
    /// A [`FieldError`] when the line is empty or holds a CR or an LF, or the seconds are not
    /// from 1 to 86400.
    pub fn new(autoconnect: bool, anti_idle: Option<(String, u32)>) -> Result<Self, FieldError> {
        if let Some((command, seconds)) = &anti_idle {
            check_anti_idle(Some(command), Some(*seconds))?;
        }
        Ok(Self {
            autoconnect,
            anti_idle,
        })
    }
}

/// The text of a new character file: `settings`, and `[login]` for a world that does not log in
/// by hand. With no setting and no login, the file is empty.
#[must_use]
pub fn character_text(login: Option<&NewLogin>, settings: &CharacterSettings) -> String {
    let mut table = Table::new();
    if settings.autoconnect {
        table.insert("autoconnect".to_owned(), Value::Boolean(true));
    }
    if let Some(login) = login {
        let mut fields = Table::new();
        fields.insert("name".to_owned(), Value::String(login.name.clone()));
        fields.insert("secret".to_owned(), Value::String(login.secret.to_string()));
        if let Some(template) = &login.template {
            fields.insert("template".to_owned(), Value::String(template.clone()));
        }
        table.insert("login".to_owned(), Value::Table(fields));
    }
    if let Some((command, seconds)) = &settings.anti_idle {
        let mut fields = Table::new();
        fields.insert("mode".to_owned(), Value::String("idle".to_owned()));
        fields.insert("command".to_owned(), Value::String(command.clone()));
        fields.insert("seconds".to_owned(), Value::Integer(i64::from(*seconds)));
        table.insert("anti_idle".to_owned(), Value::Table(fields));
    }
    table.to_string()
}
