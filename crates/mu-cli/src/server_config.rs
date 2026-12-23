//! `server.toml`, the configuration of the server in the configuration directory.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use mu_core::SecretRef;
pub use mu_core::world::SERVER_FILE;
use mu_core::world::{Hidden, SnapEntry, parse_toml};
use mu_identity::endpoint::Sockets;
use mu_identity::relays::{NoRelay, Relays};
use mu_server::migrate::{Step, old_form_text, old_forms};
use mu_server::secrets::{OnePasswordSettings, StoreKind};
use serde::Deserialize;

pub use crate::config_file::FileError as ServerFileError;
use crate::telemetry::{self, Export, SettingError};

/// The content of `server.toml`. A missing file is the default. An error of the file quotes no
/// value, because a value such as an endpoint URL can hold a password.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServerFile {
    /// The table `[telemetry]`. A missing table is the default, the same as an empty one.
    #[serde(default)]
    pub telemetry: TelemetryTable,
    /// The table `[secrets]`. A missing table is the default, the same as an empty one.
    #[serde(default)]
    pub secrets: SecretsTable,
    /// The table `[iroh]`. A missing table is the default, the same as an empty one.
    #[serde(default)]
    pub iroh: IrohTable,
}

/// The table `[iroh]`: how a device on another machine reaches the server.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IrohTable {
    /// Whether the server uses iroh. The default is true.
    pub enabled: Option<bool>,
    /// The `https` URL of each relay. With none, the server uses the default relays of its
    /// build, and an empty list is no relay.
    pub relays: Option<Vec<String>>,
}

/// A bad value of `[iroh]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{SERVER_FILE}: iroh.relays: {0}")]
pub struct IrohError(NoRelay);

/// The relays of `table`, or none for a server that does not use iroh.
///
/// # Errors
///
/// An [`IrohError`] that names the field.
pub fn relays(table: &IrohTable) -> Result<Option<Relays>, IrohError> {
    let relays = table
        .relays
        .as_deref()
        .map_or(Ok(Relays::BuiltIn), Relays::named)
        .map_err(IrohError)?;
    Ok(table.enabled.unwrap_or(true).then_some(relays))
}

/// The variable that keeps iroh on the loopback address, for tests.
pub const MU_IROH_SOCKETS: &str = "MU_IROH_SOCKETS";

/// A value of [`MU_IROH_SOCKETS`] other than `loopback`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{MU_IROH_SOCKETS}: the only value is loopback")]
pub struct SocketsError;

/// The sockets of iroh that `value`, the value of [`MU_IROH_SOCKETS`], selects.
///
/// # Errors
///
/// A [`SocketsError`] for a value other than `loopback`.
pub fn sockets(value: Option<OsString>) -> Result<Sockets, SocketsError> {
    match value {
        None => Ok(Sockets::Every),
        Some(value) if value == "loopback" => Ok(Sockets::Loopback),
        Some(_) => Err(SocketsError),
    }
}

/// The table `[secrets]`: the store of each password that the server gets through the API.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SecretsTable {
    /// `keychain` or `onepassword`.
    pub store: Option<String>,
    /// The table `[secrets.onepassword]`.
    #[serde(default)]
    pub onepassword: OnePasswordTable,
}

/// The table `[secrets.onepassword]`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OnePasswordTable {
    /// The vault of each item that the server writes.
    pub vault: Option<String>,
    /// The reference of the token of the service account: `env:` or `keychain:`.
    pub service_account_token: Option<String>,
    /// The program `op`.
    pub program: Option<PathBuf>,
}

/// The secrets of the server, as `server.toml` and `MU_KEYCHAIN` set them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecretsSettings {
    /// Whether the Keychain is in the memory of the server.
    pub memory_keychain: bool,
    /// The store of each password that the server gets, if it has one.
    pub store: Option<StoreKind>,
    /// The settings of 1Password.
    pub onepassword: OnePasswordSettings,
}

/// A bad value of `[secrets]`, or of `MU_KEYCHAIN`. The error quotes no value, because a value
/// can be a token that the user pasted in the wrong place.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SecretsError {
    /// A bad field of `[secrets]`.
    #[error("{SERVER_FILE}: secrets.{field}: {message}")]
    Field {
        /// The path of the field under `[secrets]`.
        field: &'static str,
        /// What is wrong.
        message: &'static str,
    },
    /// A value of `MU_KEYCHAIN` other than `memory`.
    #[error("{MU_KEYCHAIN}: the only value is memory")]
    Keychain,
}

/// The variable that puts the Keychain of the server in its memory, for tests.
pub const MU_KEYCHAIN: &str = "MU_KEYCHAIN";

/// The secrets of `table`, with the Keychain that `var` selects through [`MU_KEYCHAIN`].
///
/// # Errors
///
/// A [`SecretsError`] that names the field or the variable.
pub fn secrets(
    table: &SecretsTable,
    var: impl Fn(&str) -> Option<OsString>,
) -> Result<SecretsSettings, SecretsError> {
    let field = |field, message| SecretsError::Field { field, message };
    let memory_keychain = match var(MU_KEYCHAIN) {
        None => false,
        Some(value) if value == "memory" => true,
        Some(_) => return Err(SecretsError::Keychain),
    };
    let keychain = memory_keychain || cfg!(target_os = "macos");
    let store = match table.store.as_deref() {
        None => keychain.then_some(StoreKind::Keychain),
        Some("keychain") if keychain => Some(StoreKind::Keychain),
        Some("keychain") => return Err(field("store", "this server has no Keychain")),
        Some("onepassword") => Some(StoreKind::OnePassword),
        Some(_) => return Err(field("store", "the stores are keychain and onepassword")),
    };
    let table = &table.onepassword;
    let mut onepassword = OnePasswordSettings::default();
    if let Some(text) = &table.service_account_token {
        let token: SecretRef = text.parse().map_err(|_| {
            field(
                "onepassword.service_account_token",
                "not a reference of the form env:<NAME> or keychain:<service>/<account>",
            )
        })?;
        if matches!(token, SecretRef::OnePassword(_)) {
            return Err(field(
                "onepassword.service_account_token",
                "cannot be an op:// reference, because 1Password needs the token to read it",
            ));
        }
        onepassword.token = token;
    }
    if let Some(program) = &table.program {
        if !program.is_absolute() {
            return Err(field("onepassword.program", "must be an absolute path"));
        }
        onepassword.program = program.clone().into_os_string();
    }
    if let Some(vault) = &table.vault
        && (vault.is_empty() || vault.contains('/') || vault.chars().any(char::is_control))
    {
        return Err(field(
            "onepassword.vault",
            "must be a name with no / and no control character",
        ));
    }
    onepassword.vault.clone_from(&table.vault);
    if store == Some(StoreKind::OnePassword) && onepassword.vault.is_none() {
        return Err(field(
            "onepassword.vault",
            "the store onepassword needs the vault of the items that it writes",
        ));
    }
    Ok(SecretsSettings {
        memory_keychain,
        store,
        onepassword,
    })
}

/// The table `[telemetry]`. Its fields and their types are checked at each start, with the
/// export on or off. Its values are checked only when the export is on. `endpoint` and
/// `protocol` are checked even when a variable wins over them, but `certificate` only when
/// `OTEL_EXPORTER_OTLP_CERTIFICATE` is unset. The gRPC rule of no path and no query applies
/// only to the endpoint that a signal uses.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TelemetryTable {
    /// The base URL of the collector.
    pub endpoint: Option<String>,
    /// `http/protobuf` or `grpc`.
    pub protocol: Option<String>,
    /// A PEM file of the authorities to trust beside the roots of the system. In the file, a
    /// relative path starts at the configuration directory: [`read`] joins it to that directory.
    /// A path that is still relative after the join starts at the working directory, as the
    /// configuration directory does.
    pub certificate: Option<PathBuf>,
}

/// An error of `server.toml`: of the file, or of a value of `[telemetry]`.
#[derive(Debug, thiserror::Error)]
pub enum CheckError {
    /// The file cannot be read, or holds a bad table, field or value.
    #[error(transparent)]
    File(#[from] ServerFileError),
    /// A bad value of the telemetry.
    #[error(transparent)]
    Setting(#[from] SettingError),
    /// A bad value of the secrets.
    #[error(transparent)]
    Secrets(#[from] SecretsError),
    /// A bad value of the relays.
    #[error(transparent)]
    Iroh(#[from] IrohError),
    /// A bad value of the sockets of iroh.
    #[error(transparent)]
    Sockets(#[from] SocketsError),
    /// An error of a file in an old form, with the note that names the steps of its migration.
    #[error("{error}; {note}")]
    OldForm {
        /// The error of the file.
        error: Box<CheckError>,
        /// The note of the steps and the command.
        note: String,
    },
}

/// What [`check`] gives: the export of the telemetry, if it is on, the secrets, the relays and the
/// sockets.
#[derive(Debug)]
pub struct Checked {
    /// The export of the telemetry, if it is on.
    pub export: Option<Export>,
    /// The secrets of the server.
    pub secrets: SecretsSettings,
    /// The relays of the server, or none if it does not use iroh.
    pub relays: Option<Relays>,
    /// The sockets of iroh.
    pub sockets: Sockets,
}

/// Parses `entry`, the entry of `server.toml` in the snapshot of `dir`. With no entry, it is the
/// default. A relative `certificate` becomes a path under `dir`.
///
/// # Errors
///
/// A [`ServerFileError`] that names `server.toml`, and the field when there is one. An error of
/// the read names the path of the file, which holds the directory.
pub fn read(dir: Option<&Path>, entry: Option<&SnapEntry>) -> Result<ServerFile, ServerFileError> {
    let (Some(dir), Some(entry)) = (dir, entry) else {
        return Ok(ServerFile::default());
    };
    let unreadable = |text: &str| ServerFileError::Unreadable {
        path: dir.join(SERVER_FILE),
        text: text.to_owned(),
    };
    let text = entry.text().map_err(|reason| unreadable(&reason))?;
    let mut file: ServerFile = parse_toml(&SERVER_FILE, text, Hidden::All)?;
    if let Some(path) = file
        .telemetry
        .certificate
        .as_mut()
        .filter(|path| path.is_relative())
    {
        *path = dir.join(&*path);
    }
    Ok(file)
}

/// Checks `server.toml` as the start and each reload do: [`read`], then the values of the
/// export and of the secrets with the variables that `var` reads. The error of a file in an old
/// form names each step of `steps` that finds it.
///
/// # Errors
///
/// A [`CheckError`] that names the file or the variable.
pub fn check(
    dir: Option<&Path>,
    entry: Option<&SnapEntry>,
    steps: &[Step],
    var: impl Fn(&str) -> Option<OsString>,
) -> Result<Checked, CheckError> {
    checked(dir, entry, var).map_err(|error| {
        let names = entry
            .and_then(|entry| entry.text().ok())
            .map_or_else(Vec::new, |text| old_forms(steps, SERVER_FILE, text));
        if names.is_empty() {
            error
        } else {
            CheckError::OldForm {
                error: Box::new(error),
                note: old_form_text(&names),
            }
        }
    })
}

fn checked(
    dir: Option<&Path>,
    entry: Option<&SnapEntry>,
    var: impl Fn(&str) -> Option<OsString>,
) -> Result<Checked, CheckError> {
    let file = read(dir, entry)?;
    let secrets = secrets(&file.secrets, &var)?;
    let sockets = sockets(var(MU_IROH_SOCKETS))?;
    Ok(Checked {
        export: telemetry::export(var, &file.telemetry)?,
        secrets,
        relays: relays(&file.iroh)?,
        sockets,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(text: &str) -> SnapEntry {
        SnapEntry::File(text.as_bytes().to_vec())
    }

    fn read_text(text: &str) -> (PathBuf, ServerFile) {
        let dir = PathBuf::from("/etc/mu");
        let file = read(Some(&dir), Some(&entry(text))).unwrap();
        (dir, file)
    }

    #[test]
    fn an_old_server_toml_at_start() {
        const EXPORT_NAME: Step = Step {
            name: "export-name",
            kind: mu_server::migrate::FileKind::Server,
            find: |file| file.contains_key("exporter"),
            apply: |file| {
                if let Some(item) = file.remove("exporter") {
                    file.insert("export", item);
                }
            },
            sample: "exporter = \"none\"\n",
        };
        let error = check(
            Some(Path::new("/etc/mu")),
            Some(&entry("exporter = \"none\"\n")),
            &[EXPORT_NAME],
            |_| None,
        )
        .unwrap_err()
        .to_string();
        assert!(
            error.contains("server.toml")
                && error.contains("export-name")
                && error.contains("mu migrate --apply"),
            "{error}"
        );
    }

    fn certificate(file: &ServerFile) -> &Path {
        file.telemetry.certificate.as_deref().unwrap()
    }

    #[test]
    fn error_under_telemetry_holds_no_value() {
        let text = entry("telemetry = \"https://u:hunter2@h\"\n");
        let error = read(Some(Path::new("/etc/mu")), Some(&text))
            .unwrap_err()
            .to_string();
        assert!(!error.contains("hunter2"), "{error}");
        assert!(error.contains("telemetry"), "{error}");
    }

    #[test]
    fn read_error_names_the_path() {
        let unreadable = SnapEntry::Error {
            kind: "permission denied".to_owned(),
            text: "Permission denied (os error 13)".to_owned(),
        };
        let error = read(Some(Path::new("/etc/mu")), Some(&unreadable))
            .unwrap_err()
            .to_string();
        assert_eq!(
            error,
            "/etc/mu/server.toml: Permission denied (os error 13)"
        );
    }

    fn secrets_of(text: &str, keychain: Option<&str>) -> Result<SecretsSettings, SecretsError> {
        let (_dir, file) = read_text(text);
        secrets(&file.secrets, |name| {
            (name == MU_KEYCHAIN)
                .then(|| keychain.map(OsString::from))
                .flatten()
        })
    }

    #[test]
    fn the_default_store_is_the_keychain_when_there_is_one() {
        let settings = secrets_of("", Some("memory")).unwrap();
        assert_eq!(settings.store, Some(StoreKind::Keychain));
        assert!(settings.memory_keychain);
        assert_eq!(settings.onepassword, OnePasswordSettings::default());
        let expected = cfg!(target_os = "macos").then_some(StoreKind::Keychain);
        assert_eq!(secrets_of("", None).unwrap().store, expected);
    }

    #[test]
    fn the_onepassword_table_sets_each_field() {
        let settings = secrets_of(
            "[secrets]\nstore = \"onepassword\"\n[secrets.onepassword]\nvault = \"MUSH\"\n\
             service_account_token = \"env:OP_TOKEN\"\nprogram = \"/opt/op\"\n",
            None,
        )
        .unwrap();
        assert_eq!(settings.store, Some(StoreKind::OnePassword));
        assert_eq!(
            settings.onepassword,
            OnePasswordSettings {
                vault: Some("MUSH".to_owned()),
                token: "env:OP_TOKEN".parse().unwrap(),
                program: OsString::from("/opt/op"),
            }
        );
    }

    #[test]
    fn another_keychain_variable_is_refused() {
        assert_eq!(secrets_of("", Some("disk")), Err(SecretsError::Keychain));
    }

    #[test]
    fn an_unknown_field_under_secrets_is_refused() {
        let text = entry("[secrets.onepassword]\ntoken = \"env:X\"\n");
        let error = read(Some(Path::new("/etc/mu")), Some(&text))
            .unwrap_err()
            .to_string();
        assert!(error.contains("secrets.onepassword"), "{error}");
    }

    fn relays_of(text: &str) -> Result<Option<Relays>, String> {
        check(Some(Path::new("/etc/mu")), Some(&entry(text)), &[], |_| {
            None
        })
        .map(|checked| checked.relays)
        .map_err(|error| error.to_string())
    }

    #[test]
    fn the_sockets_of_iroh() {
        assert_eq!(sockets(None), Ok(Sockets::Every));
        assert_eq!(sockets(Some("loopback".into())), Ok(Sockets::Loopback));
        assert_eq!(sockets(Some("every".into())), Err(SocketsError));
    }

    #[test]
    fn the_relays_of_the_owner() {
        let relays = relays_of("[iroh]\nrelays = [\"https://relay.example.org\"]\n");
        let urls = relays.unwrap().unwrap().urls();
        let urls: Vec<_> = urls.iter().map(ToString::to_string).collect();
        assert_eq!(urls, ["https://relay.example.org/"]);
    }

    #[test]
    fn no_relays_is_the_default_of_the_build() {
        for text in ["", "[iroh]\n", "[iroh]\nenabled = true\n"] {
            assert_eq!(relays_of(text), Ok(Some(Relays::BuiltIn)), "{text:?}");
        }
        assert_eq!(relays_of("[iroh]\nenabled = false\n"), Ok(None));
    }

    #[test]
    fn an_empty_list_is_no_relay() {
        let relays = relays_of("[iroh]\nrelays = []\n");
        assert_eq!(relays, Ok(Some(Relays::Named(Vec::new()))));
    }

    #[test]
    fn a_relay_that_is_no_https_url() {
        for value in ["[\"http://relay.example.org\"]", "[\"relay\"]", "true"] {
            let error = relays_of(&format!("[iroh]\nrelays = {value}\n")).unwrap_err();
            assert!(error.contains("iroh.relays"), "{value}: {error}");
        }
    }

    #[test]
    fn relative_certificate_starts_at_the_directory() {
        let (dir, file) = read_text("[telemetry]\ncertificate = \"certs/ca.pem\"\n");
        assert_eq!(certificate(&file), dir.join("certs/ca.pem"));
    }

    #[test]
    fn absolute_certificate_is_kept() {
        let (_dir, file) = read_text("[telemetry]\ncertificate = \"/etc/mu/ca.pem\"\n");
        assert_eq!(certificate(&file), Path::new("/etc/mu/ca.pem"));
    }
}
