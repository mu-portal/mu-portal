//! The stores of the secrets of the server: one router, with a backend for each form of a
//! reference.

pub mod keychain;
pub mod onepassword;

use std::ffi::OsString;
use std::future::Future;
use std::sync::Arc;

use futures::future::BoxFuture;
use mu_config::WorldName;
use mu_core::{
    BadPassword, EnvSecretStore, READ_LIMIT, Secret, SecretError, SecretRef, SecretStore,
    check_new_password, check_password,
};
use serde_json::{Value, json};
use thiserror::Error;

use self::keychain::{Keychain, KeychainError, NewItem};
use self::onepassword::OnePassword;

/// The Keychain service of the item of each world.
pub const WORLD_SERVICE: &str = "mu";

pub use mu_core::secret::SERVER_SERVICE;

/// The default reference of the token of the 1Password service account.
pub const DEFAULT_TOKEN: &str = "keychain:mu-server/op-service-account";

/// The settings of the table `[secrets.onepassword]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OnePasswordSettings {
    /// The vault of each item that the server writes.
    pub vault: Option<String>,
    /// The reference of the token of the service account: `env:` or `keychain:`.
    pub token: SecretRef,
    /// The program `op`.
    pub program: OsString,
}

impl Default for OnePasswordSettings {
    fn default() -> Self {
        Self {
            vault: None,
            token: DEFAULT_TOKEN.parse().unwrap_or(SecretRef::Keychain {
                service: SERVER_SERVICE.to_owned(),
                account: "op-service-account".to_owned(),
            }),
            program: OsString::from("op"),
        }
    }
}

/// The store of each password that the server gets through the API.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoreKind {
    /// The Keychain, under the service [`WORLD_SERVICE`].
    Keychain,
    /// 1Password, in the vault of [`OnePasswordSettings`].
    OnePassword,
}

impl StoreKind {
    /// The name of the store in `server.toml`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Keychain => "keychain",
            Self::OnePassword => "onepassword",
        }
    }

    /// The name of the store in an error.
    #[must_use]
    pub fn title(self) -> &'static str {
        match self {
            Self::Keychain => "the Keychain",
            Self::OnePassword => "1Password",
        }
    }
}

/// What the server knows of the world of a new password: the store writes it beside the
/// password, so that a person can find the item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemInfo {
    /// The name of the world.
    pub world: WorldName,
    /// The type that the game extends.
    pub kind: String,
    /// The login name.
    pub login: String,
    /// The host of the game.
    pub host: String,
    /// The port of the game.
    pub port: u16,
    /// Whether the game takes TLS.
    pub tls: bool,
}

impl ItemInfo {
    /// The URL of the game: `telnet://` or `telnets://`, the host and the port.
    #[must_use]
    pub fn url(&self) -> String {
        let scheme = if self.tls { "telnets" } else { "telnet" };
        if self.host.contains(':') {
            format!("{scheme}://[{}]:{}", self.host, self.port)
        } else {
            format!("{scheme}://{}:{}", self.host, self.port)
        }
    }
}

/// The password that a store keeps.
#[derive(Debug)]
pub enum NewPassword {
    /// A password that the user gave.
    Given(Secret),
}

/// A write to a store that failed. No error holds the password.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum WriteError {
    /// The server refuses the password.
    #[error(transparent)]
    Bad(#[from] BadPassword),
    /// `[secrets].store` names no store.
    #[error("the server has no store for passwords: [secrets].store in server.toml names none")]
    NoStore,
    /// The store failed.
    #[error("{store}: {cause}")]
    Store {
        /// The name of the store.
        store: &'static str,
        /// What failed.
        cause: String,
    },
    /// The store did not answer in [`READ_LIMIT`]. The write can still end in the store.
    #[error("{store}: the time ran out, and the store can still make the change")]
    TimedOut {
        /// The name of the store.
        store: &'static str,
    },
    /// The server did not make the item of the reference for this world.
    #[error("{0} is not an item that the server made for this world")]
    NotMade(SecretRef),
}

/// The write side of the stores: each password that the server gets goes to one of them.
pub trait PasswordStore: Send + Sync {
    /// Stores `password` for `item`, in the store of `[secrets].store`, and gives its reference.
    fn store<'a>(
        &'a self,
        item: &'a ItemInfo,
        password: NewPassword,
    ) -> BoxFuture<'a, Result<SecretRef, WriteError>>;

    /// Whether the server made the item of `reference` for `world`.
    fn owns<'a>(
        &'a self,
        reference: &'a SecretRef,
        world: &'a WorldName,
    ) -> BoxFuture<'a, Result<bool, WriteError>>;

    /// Writes `password` over the item of `reference`, which the server made for `item`. The
    /// reference does not change.
    fn replace<'a>(
        &'a self,
        reference: &'a SecretRef,
        item: &'a ItemInfo,
        password: NewPassword,
    ) -> BoxFuture<'a, Result<(), WriteError>>;

    /// Deletes the item of `reference`, which the server made for `world`.
    fn delete<'a>(
        &'a self,
        reference: &'a SecretRef,
        world: &'a WorldName,
    ) -> BoxFuture<'a, Result<(), WriteError>>;
}

/// Settings that the router refuses.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum RouterError {
    /// The token of the service account is in 1Password, which needs the token to read it.
    #[error(
        "[secrets.onepassword] service_account_token cannot be an op:// reference, because \
         1Password needs the token to read it"
    )]
    TokenInOnePassword,
}

/// The store of the server: it sends each reference to the backend of its form.
pub struct SecretRouter {
    env: Box<dyn SecretStore>,
    keychain: Option<Arc<dyn Keychain>>,
    onepassword: OnePassword,
    settings: OnePasswordSettings,
    store: Option<StoreKind>,
}

impl SecretRouter {
    /// A router with `keychain`, if the server has one, and the settings of 1Password.
    ///
    /// # Errors
    ///
    /// [`RouterError::TokenInOnePassword`] for an `op://` token.
    pub fn new(
        keychain: Option<Arc<dyn Keychain>>,
        settings: OnePasswordSettings,
    ) -> Result<Self, RouterError> {
        if matches!(settings.token, SecretRef::OnePassword(_)) {
            return Err(RouterError::TokenInOnePassword);
        }
        Ok(Self {
            env: Box::new(EnvSecretStore::new()),
            keychain,
            onepassword: OnePassword::new(settings.program.clone()),
            settings,
            store: None,
        })
    }

    /// A router that reads the environment of the process and nothing else, with no store.
    #[must_use]
    pub fn env_only() -> Self {
        Self {
            env: Box::new(EnvSecretStore::new()),
            keychain: None,
            onepassword: OnePassword::new(OnePasswordSettings::default().program),
            settings: OnePasswordSettings::default(),
            store: None,
        }
    }

    /// The same router, with `store` for each password that the server gets.
    #[must_use]
    pub fn with_store(mut self, store: Option<StoreKind>) -> Self {
        self.store = store;
        self
    }

    /// The store of each password that the server gets, if it has one.
    #[must_use]
    pub fn store_kind(&self) -> Option<StoreKind> {
        self.store
    }

    /// The same router, with `env` in place of the environment of the process.
    #[must_use]
    pub fn with_env(mut self, env: impl SecretStore + 'static) -> Self {
        self.env = Box::new(env);
        self
    }

    /// The Keychain of the server, if it has one.
    #[must_use]
    pub fn keychain(&self) -> Option<&Arc<dyn Keychain>> {
        self.keychain.as_ref()
    }

    /// The settings of 1Password.
    #[must_use]
    pub fn onepassword(&self) -> &OnePasswordSettings {
        &self.settings
    }

    async fn keychain_get(&self, reference: &SecretRef) -> Result<Secret, SecretError> {
        let SecretRef::Keychain { service, account } = reference else {
            return Err(store_error(reference, "not a Keychain reference"));
        };
        let Some(keychain) = self.keychain.clone() else {
            return Err(refused(reference, "the server has no Keychain"));
        };
        let (service, account) = (service.clone(), account.clone());
        let read = tokio::task::spawn_blocking(move || keychain.get(&service, &account))
            .await
            .map_err(|error| store_error(reference, &error.to_string()))?;
        read.map_err(|error| match error {
            KeychainError::Missing => SecretError::Missing(reference.clone()),
            KeychainError::NotUnicode => SecretError::NotUnicode(reference.clone()),
            KeychainError::NeedsPerson => refused(reference, &error.to_string()),
            KeychainError::Other(cause) => store_error(reference, &cause),
        })
    }

    /// The token of the service account, read with no run of `op`. The error names the reference
    /// of the token.
    async fn token(&self) -> Result<Secret, SecretError> {
        let reference = &self.settings.token;
        let token = match reference {
            SecretRef::Keychain { .. } => self.keychain_get(reference).await,
            _ => self.env.get(reference).await,
        }?;
        check_password(token.expose(), reference)?;
        Ok(token)
    }

    async fn read(&self, reference: &SecretRef) -> Result<Secret, SecretError> {
        match reference {
            SecretRef::Env(_) => self.env.get(reference).await,
            SecretRef::Keychain { .. } => self.keychain_get(reference).await,
            SecretRef::OnePassword(_) => {
                let token = self.token().await.map_err(|error| {
                    let cause = no_token(&error);
                    if error.needs_person() {
                        refused(reference, &cause)
                    } else {
                        store_error(reference, &cause)
                    }
                })?;
                self.onepassword.read(reference, &token).await
            }
        }
    }
}

impl SecretStore for SecretRouter {
    fn get<'a>(&'a self, reference: &'a SecretRef) -> BoxFuture<'a, Result<Secret, SecretError>> {
        Box::pin(self.read(reference))
    }
}

/// The parts of a reference of an item that the server made in 1Password: the vault and the id.
fn op_item(reference: &SecretRef) -> Option<(&str, &str)> {
    let SecretRef::OnePassword(text) = reference else {
        return None;
    };
    let mut parts = text.strip_prefix("op://")?.split('/');
    Some((parts.next()?, parts.next()?))
}

/// Whether the 1Password `item` has the tag `mu`, and `world` in the field `world` of its
/// section `mu`.
fn made_for(item: &Value, world: &WorldName) -> bool {
    let tagged = item["tags"]
        .as_array()
        .is_some_and(|tags| tags.iter().any(|tag| tag == WORLD_SERVICE));
    let field = item["fields"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|field| {
            let section = &field["section"];
            (section["label"] == WORLD_SERVICE || section["id"] == WORLD_SERVICE)
                && field["label"] == "world"
                && field["value"] == world.as_str()
        });
    tagged && field
}

/// The template of the 1Password Login item of `item`.
fn template(item: &ItemInfo, password: &Secret) -> Value {
    let section = json!({"id": WORLD_SERVICE, "label": WORLD_SERVICE});
    json!({
        "title": format!("mu {}", item.world),
        "category": "LOGIN",
        "tags": [WORLD_SERVICE],
        "urls": [{"label": "website", "primary": true, "href": item.url()}],
        "sections": [section],
        "fields": [
            {"id": "username", "type": "STRING", "purpose": "USERNAME", "label": "username",
             "value": item.login},
            {"id": "password", "type": "CONCEALED", "purpose": "PASSWORD", "label": "password",
             "value": password.expose()},
            {"id": "world", "type": "STRING", "label": "world", "value": item.world.as_str(),
             "section": section},
            {"id": "type", "type": "STRING", "label": "type", "value": item.kind,
             "section": section},
        ],
    })
}

/// Runs `write` in [`READ_LIMIT`], as a read runs.
async fn limited<T>(
    store: StoreKind,
    write: impl Future<Output = Result<T, WriteError>>,
) -> Result<T, WriteError> {
    tokio::time::timeout(READ_LIMIT, write)
        .await
        .unwrap_or(Err(WriteError::TimedOut {
            store: store.title(),
        }))
}

fn given(password: NewPassword) -> Result<Secret, WriteError> {
    let NewPassword::Given(password) = password;
    check_new_password(password.expose())?;
    Ok(password)
}

/// The store of the item of `reference`.
fn store_of(reference: &SecretRef) -> StoreKind {
    match reference {
        SecretRef::OnePassword(_) => StoreKind::OnePassword,
        _ => StoreKind::Keychain,
    }
}

impl SecretRouter {
    /// Runs `call` on the Keychain of the server, off the runtime, because its calls block.
    async fn keychain_call<T: Send + 'static>(
        &self,
        call: impl FnOnce(&dyn Keychain) -> Result<T, KeychainError> + Send + 'static,
    ) -> Result<T, WriteError> {
        let failed = |cause: String| WriteError::Store {
            store: StoreKind::Keychain.title(),
            cause,
        };
        let Some(keychain) = self.keychain.clone() else {
            return Err(failed("the server has no Keychain".to_owned()));
        };
        tokio::task::spawn_blocking(move || call(keychain.as_ref()))
            .await
            .map_err(|error| failed(error.to_string()))?
            .map_err(|error| failed(error.to_string()))
    }

    fn op_failed(cause: String) -> WriteError {
        WriteError::Store {
            store: StoreKind::OnePassword.title(),
            cause,
        }
    }

    async fn op_token(&self) -> Result<Secret, WriteError> {
        self.token()
            .await
            .map_err(|error| Self::op_failed(no_token(&error)))
    }

    async fn keychain_store(
        &self,
        item: &ItemInfo,
        password: Secret,
    ) -> Result<SecretRef, WriteError> {
        let account = item.world.to_string();
        let label = format!("mu: {account}");
        let comment = item.url();
        let written = account.clone();
        self.keychain_call(move |keychain| {
            let new = NewItem {
                password: password.expose(),
                label: &label,
                comment: &comment,
            };
            keychain.set(WORLD_SERVICE, &written, &new)
        })
        .await?;
        Ok(SecretRef::Keychain {
            service: WORLD_SERVICE.to_owned(),
            account,
        })
    }

    async fn onepassword_store(
        &self,
        item: &ItemInfo,
        password: Secret,
    ) -> Result<SecretRef, WriteError> {
        let Some(vault) = self.settings.vault.as_deref() else {
            return Err(Self::op_failed(
                "[secrets.onepassword] names no vault".to_owned(),
            ));
        };
        let token = self.op_token().await?;
        let id = self
            .onepassword
            .create(&token, vault, &template(item, &password), &password)
            .await
            .map_err(Self::op_failed)?;
        Ok(SecretRef::OnePassword(format!(
            "op://{vault}/{id}/password"
        )))
    }

    async fn owned(&self, reference: &SecretRef, world: &WorldName) -> Result<bool, WriteError> {
        match reference {
            SecretRef::Keychain { service, account } => {
                Ok(service == WORLD_SERVICE && account == world.as_str())
            }
            SecretRef::OnePassword(_) => {
                let Some((vault, id)) = op_item(reference) else {
                    return Ok(false);
                };
                let token = self.op_token().await?;
                let item = self
                    .onepassword
                    .item(&token, vault, id)
                    .await
                    .map_err(Self::op_failed)?;
                Ok(made_for(&item, world))
            }
            SecretRef::Env(_) => Ok(false),
        }
    }

    async fn replace_password(
        &self,
        reference: &SecretRef,
        item: &ItemInfo,
        password: Secret,
    ) -> Result<(), WriteError> {
        let not_made = || WriteError::NotMade(reference.clone());
        match reference {
            SecretRef::Keychain { .. } => {
                if !self.owned(reference, &item.world).await? {
                    return Err(not_made());
                }
                self.keychain_store(item, password).await.map(drop)
            }
            SecretRef::OnePassword(_) => {
                let (vault, id) = op_item(reference).ok_or_else(not_made)?;
                let token = self.op_token().await?;
                let mut held = self
                    .onepassword
                    .item(&token, vault, id)
                    .await
                    .map_err(Self::op_failed)?;
                if !made_for(&held, &item.world) {
                    return Err(not_made());
                }
                let field = held["fields"]
                    .as_array_mut()
                    .into_iter()
                    .flatten()
                    .find(|field| field["id"] == "password" || field["purpose"] == "PASSWORD")
                    .ok_or_else(|| Self::op_failed("the item has no password field".to_owned()))?;
                field["value"] = Value::from(password.expose());
                self.onepassword
                    .edit(&token, vault, id, &held, &password)
                    .await
                    .map_err(Self::op_failed)
            }
            SecretRef::Env(_) => Err(not_made()),
        }
    }

    async fn delete_item(
        &self,
        reference: &SecretRef,
        world: &WorldName,
    ) -> Result<(), WriteError> {
        let not_made = || WriteError::NotMade(reference.clone());
        if !self.owned(reference, world).await? {
            return Err(not_made());
        }
        match reference {
            SecretRef::Keychain { service, account } => {
                let (service, account) = (service.clone(), account.clone());
                self.keychain_call(move |keychain| match keychain.delete(&service, &account) {
                    Err(KeychainError::Missing) => Ok(()),
                    other => other,
                })
                .await
            }
            SecretRef::OnePassword(_) => {
                let (vault, id) = op_item(reference).ok_or_else(not_made)?;
                let token = self.op_token().await?;
                self.onepassword
                    .delete(&token, vault, id)
                    .await
                    .map_err(Self::op_failed)
            }
            SecretRef::Env(_) => Err(not_made()),
        }
    }
}

/// A name of a secret of the server that is not 1 to 64 letters, digits, `-` and `_`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[error("the name of a secret of the server has 1 to 64 letters, digits, - and _")]
pub struct BadSecretName;

/// Refuses a name of a secret of the server that is not 1 to 64 ASCII letters, digits, `-` and
/// `_`.
///
/// # Errors
///
/// [`BadSecretName`].
pub fn check_secret_name(name: &str) -> Result<(), BadSecretName> {
    let fits = (1..=64).contains(&name.len())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_');
    if fits { Ok(()) } else { Err(BadSecretName) }
}

impl SecretRouter {
    /// Stores `value` as the secret `name` of the server, in the Keychain item `mu-server` /
    /// `<name>`, in place of an item of that name. The caller checks the name.
    ///
    /// # Errors
    ///
    /// A [`WriteError`] for a bad value, a server with no Keychain, or a failed write.
    pub async fn set_server_secret(
        &self,
        name: &str,
        value: Secret,
    ) -> Result<SecretRef, WriteError> {
        check_new_password(value.expose())?;
        let account = name.to_owned();
        let label = format!("{SERVER_SERVICE}: {name}");
        limited(
            StoreKind::Keychain,
            self.keychain_call(move |keychain| {
                let new = NewItem {
                    password: value.expose(),
                    label: &label,
                    comment: "",
                };
                keychain.set(SERVER_SERVICE, &account, &new)
            }),
        )
        .await?;
        Ok(SecretRef::Keychain {
            service: SERVER_SERVICE.to_owned(),
            account: name.to_owned(),
        })
    }

    /// The names of the secrets of the server, in name order.
    ///
    /// # Errors
    ///
    /// A [`WriteError`] for a server with no Keychain, or a failed search.
    pub async fn server_secret_names(&self) -> Result<Vec<String>, WriteError> {
        limited(
            StoreKind::Keychain,
            self.keychain_call(|keychain| keychain.names(SERVER_SERVICE)),
        )
        .await
    }

    /// Deletes the secret `name` of the server. False if no item has the name.
    ///
    /// # Errors
    ///
    /// A [`WriteError`] for a server with no Keychain, or a failed delete.
    pub async fn remove_server_secret(&self, name: &str) -> Result<bool, WriteError> {
        let account = name.to_owned();
        limited(
            StoreKind::Keychain,
            self.keychain_call(
                move |keychain| match keychain.delete(SERVER_SERVICE, &account) {
                    Ok(()) => Ok(true),
                    Err(KeychainError::Missing) => Ok(false),
                    Err(error) => Err(error),
                },
            ),
        )
        .await
    }
}

/// The name of the store of the item of `reference`, as `server.toml` names it.
#[must_use]
pub fn store_name_of(reference: &SecretRef) -> &'static str {
    store_of(reference).name()
}

impl PasswordStore for SecretRouter {
    fn store<'a>(
        &'a self,
        item: &'a ItemInfo,
        password: NewPassword,
    ) -> BoxFuture<'a, Result<SecretRef, WriteError>> {
        Box::pin(async move {
            let password = given(password)?;
            let store = self.store.ok_or(WriteError::NoStore)?;
            limited(store, async move {
                match store {
                    StoreKind::Keychain => self.keychain_store(item, password).await,
                    StoreKind::OnePassword => self.onepassword_store(item, password).await,
                }
            })
            .await
        })
    }

    fn owns<'a>(
        &'a self,
        reference: &'a SecretRef,
        world: &'a WorldName,
    ) -> BoxFuture<'a, Result<bool, WriteError>> {
        Box::pin(limited(store_of(reference), self.owned(reference, world)))
    }

    fn replace<'a>(
        &'a self,
        reference: &'a SecretRef,
        item: &'a ItemInfo,
        password: NewPassword,
    ) -> BoxFuture<'a, Result<(), WriteError>> {
        Box::pin(async move {
            let password = given(password)?;
            limited(
                store_of(reference),
                self.replace_password(reference, item, password),
            )
            .await
        })
    }

    fn delete<'a>(
        &'a self,
        reference: &'a SecretRef,
        world: &'a WorldName,
    ) -> BoxFuture<'a, Result<(), WriteError>> {
        Box::pin(limited(
            store_of(reference),
            self.delete_item(reference, world),
        ))
    }
}

/// The cause of a read or a write of 1Password whose token gave `error`.
fn no_token(error: &SecretError) -> String {
    format!("[secrets.onepassword] cannot read the token of the service account: {error}")
}

/// The error of a store that refuses the read until a person changes something.
fn refused(reference: &SecretRef, cause: &str) -> SecretError {
    SecretError::Refused {
        reference: reference.clone(),
        cause: cause.to_owned(),
    }
}

fn store_error(reference: &SecretRef, cause: &str) -> SecretError {
    SecretError::Store {
        reference: reference.clone(),
        cause: cause.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::ffi::OsString;
    use std::fs;
    use std::process::Command;

    use mu_core::load_password;
    use mu_core::secret::contract::secret_store_contract;
    use serde_json::json;

    use super::keychain::{MemoryKeychain, NewItem};
    use super::onepassword::tests::FakeOp;
    use super::*;

    fn token_env() -> EnvSecretStore<impl Fn(&str) -> Option<OsString> + Send + Sync> {
        EnvSecretStore::with_lookup(|name: &str| {
            (name == "OP_TOKEN").then(|| OsString::from("tok"))
        })
    }

    fn router(fake: &FakeOp) -> SecretRouter {
        let settings = OnePasswordSettings {
            vault: Some("MUSH".to_owned()),
            token: "env:OP_TOKEN".parse().unwrap(),
            program: fake.program().into(),
        };
        SecretRouter::new(Some(Arc::new(MemoryKeychain::new())), settings)
            .unwrap()
            .with_env(token_env())
    }

    fn reference(text: &str) -> SecretRef {
        text.parse().unwrap()
    }

    #[tokio::test]
    async fn the_router_keeps_the_contract_with_the_memory_keychain() {
        let keychain = Arc::new(MemoryKeychain::new());
        let item = NewItem {
            password: "s3cret-pw",
            label: "mu alpha/aria",
            comment: "",
        };
        keychain.set(WORLD_SERVICE, "alpha/aria", &item).unwrap();
        let router = SecretRouter::new(Some(keychain), OnePasswordSettings::default()).unwrap();
        secret_store_contract(
            &router,
            &reference("keychain:mu/alpha/aria"),
            "s3cret-pw",
            &reference("keychain:mu/alpha/bea"),
        )
        .await;
    }

    #[tokio::test]
    async fn a_keychain_read_with_no_keychain_names_the_reference() {
        let router = SecretRouter::new(None, OnePasswordSettings::default()).unwrap();
        let error = load_password(&router, &reference("keychain:mu/alpha/aria"))
            .await
            .unwrap_err();
        assert!(
            error.to_string().contains("keychain:mu/alpha/aria"),
            "{error}"
        );
        assert!(error.to_string().contains("no Keychain"), "{error}");
    }

    #[tokio::test]
    async fn the_1password_store_keeps_the_contract() {
        let fake = FakeOp::new(&json!({"values": {"op://MUSH/aria/password": "s3cret-pw"}}));
        secret_store_contract(
            &router(&fake),
            &reference("op://MUSH/aria/password"),
            "s3cret-pw",
            &reference("op://MUSH/bea/password"),
        )
        .await;
        let runs = fake.runs();
        assert_eq!(runs[0]["args"], json!(["read", "op://MUSH/aria/password"]));
        for run in &runs {
            let names: BTreeSet<&str> = run["env"]
                .as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect();
            assert_eq!(
                names,
                BTreeSet::from([
                    "HOME",
                    "OP_BIOMETRIC_UNLOCK_ENABLED",
                    "OP_SERVICE_ACCOUNT_TOKEN",
                    "PATH"
                ])
            );
            assert_eq!(run["env"]["OP_SERVICE_ACCOUNT_TOKEN"], "tok");
            assert_eq!(run["env"]["OP_BIOMETRIC_UNLOCK_ENABLED"], "false");
            assert_eq!(run["stdin"], "");
        }
    }

    #[tokio::test]
    async fn an_error_of_op_names_the_reference_and_the_cause() {
        let fake = FakeOp::new(&json!({"mode": "fail", "stderr": "item not found\nmore\n"}));
        let error = load_password(&router(&fake), &reference("op://MUSH/aria/password"))
            .await
            .unwrap_err();
        let text = error.to_string();
        assert!(text.contains("op://MUSH/aria/password"), "{text}");
        assert!(text.contains("item not found"), "{text}");
        assert!(!text.contains("more"), "{text}");
    }

    #[tokio::test]
    async fn op_has_no_terminal() {
        let fake = FakeOp::new(&json!({"values": {"op://MUSH/aria/password": "s3cret-pw"}}));
        load_password(&router(&fake), &reference("op://MUSH/aria/password"))
            .await
            .unwrap();
        let run = &fake.runs()[0];
        assert_eq!(run["session_leader"], true, "{run}");
        assert_eq!(run["tty"], false, "{run}");
    }

    #[tokio::test]
    async fn with_no_token_op_never_runs() {
        let fake = FakeOp::new(&json!({"values": {"op://MUSH/aria/password": "s3cret-pw"}}));
        let settings = OnePasswordSettings {
            program: fake.program().into(),
            ..OnePasswordSettings::default()
        };
        let router = SecretRouter::new(Some(Arc::new(MemoryKeychain::new())), settings).unwrap();
        let error = load_password(&router, &reference("op://MUSH/aria/password"))
            .await
            .unwrap_err();
        let text = error.to_string();
        assert!(text.contains("[secrets.onepassword]"), "{text}");
        assert!(text.contains(DEFAULT_TOKEN), "{text}");
        assert_eq!(fake.runs(), Vec::<serde_json::Value>::new());
    }

    /// The error of a read of `op://MUSH/aria/password`, with `token` as the item of the token in
    /// the Keychain, and the count of the runs of `op`.
    async fn read_with_token(
        state: &serde_json::Value,
        token: Option<&str>,
    ) -> (SecretError, usize) {
        let fake = FakeOp::new(state);
        let settings = OnePasswordSettings {
            program: fake.program().into(),
            ..OnePasswordSettings::default()
        };
        let keychain = MemoryKeychain::new();
        if let Some(password) = token {
            let item = NewItem {
                password,
                label: "",
                comment: "",
            };
            keychain
                .set(SERVER_SERVICE, "op-service-account", &item)
                .unwrap();
        }
        let router = SecretRouter::new(Some(Arc::new(keychain)), settings).unwrap();
        let error = load_password(&router, &reference("op://MUSH/aria/password"))
            .await
            .unwrap_err();
        assert!(
            error.to_string().starts_with("op://MUSH/aria/password: "),
            "{error}"
        );
        (error, fake.runs().len())
    }

    #[tokio::test]
    async fn a_missing_token_needs_a_person() {
        let state = json!({"values": {"op://MUSH/aria/password": "s3cret-pw"}});
        let (error, runs) = read_with_token(&state, None).await;
        assert_eq!((error.needs_person(), runs), (true, 0), "{error}");
    }

    #[tokio::test]
    async fn no_keychain_needs_a_person() {
        let router = SecretRouter::new(None, OnePasswordSettings::default()).unwrap();
        for text in ["keychain:mu/alpha/aria", "op://MUSH/aria/password"] {
            let error = load_password(&router, &reference(text)).await.unwrap_err();
            assert!(error.needs_person(), "{error}");
        }
    }

    #[tokio::test]
    async fn a_token_that_cannot_be_used_needs_a_person() {
        let state = json!({"values": {"op://MUSH/aria/password": "s3cret-pw"}});
        for token in ["", "two\nlines", "****"] {
            let (error, runs) = read_with_token(&state, Some(token)).await;
            assert_eq!((error.needs_person(), runs), (true, 0), "{error}");
        }
    }

    #[tokio::test]
    async fn a_failed_op_needs_no_person() {
        let state = json!({"mode": "fail", "stderr": "item not found\n"});
        let (error, runs) = read_with_token(&state, Some("tok")).await;
        assert_eq!((error.needs_person(), runs), (false, 1), "{error}");
    }

    #[test]
    fn a_token_in_1password_is_refused() {
        let settings = OnePasswordSettings {
            token: reference("op://MUSH/token/credential"),
            ..OnePasswordSettings::default()
        };
        assert_eq!(
            SecretRouter::new(None, settings).err(),
            Some(RouterError::TokenInOnePassword)
        );
    }

    #[tokio::test]
    async fn a_1password_read_that_does_not_end() {
        let fake = FakeOp::new(&json!({"mode": "hang"}));
        let status = Command::new("mkfifo")
            .arg(fake.path().join("op.ready"))
            .status()
            .unwrap();
        assert!(status.success());
        let router = Arc::new(router(&fake));
        let mut read = tokio::spawn({
            let router = Arc::clone(&router);
            async move { load_password(router.as_ref(), &reference("op://MUSH/aria/password")).await }
        });
        // The FIFO opens when `op` runs and holds its lock, so the clock stops only then.
        let pid = fake.held(&mut read).await;
        assert_ne!(pid, "");
        tokio::time::pause();
        let error = read.await.unwrap().unwrap_err();
        assert_eq!(
            error,
            SecretError::TimedOut(reference("op://MUSH/aria/password"))
        );
        // The lock of `op` is free only when its process has ended. A process that runs on
        // keeps it, and the test runner ends the test.
        let lock = fs::File::open(fake.path().join("op.lock")).unwrap();
        rustix::fs::flock(&lock, rustix::fs::FlockOperation::LockExclusive).unwrap();
    }
}

#[cfg(test)]
mod write_tests {
    use std::fs;
    use std::process::Command;
    use std::sync::Arc;

    use mu_core::load_password;
    use serde_json::json;

    use super::keychain::MemoryKeychain;
    use super::onepassword::tests::FakeOp;
    use super::*;

    fn aria() -> ItemInfo {
        ItemInfo {
            world: "alpha/aria".parse().unwrap(),
            kind: "tinymux".to_owned(),
            login: "Aria".to_owned(),
            host: "mux.example.org".to_owned(),
            port: 4201,
            tls: true,
        }
    }

    fn given(text: &str) -> NewPassword {
        NewPassword::Given(Secret::new(text.to_owned()))
    }

    fn op_router(fake: &FakeOp) -> SecretRouter {
        let settings = OnePasswordSettings {
            vault: Some("MUSH".to_owned()),
            token: "env:OP_TOKEN".parse().unwrap(),
            program: fake.program().into(),
        };
        SecretRouter::new(None, settings)
            .unwrap()
            .with_env(EnvSecretStore::with_lookup(|name: &str| {
                (name == "OP_TOKEN").then(|| OsString::from("tok"))
            }))
            .with_store(Some(StoreKind::OnePassword))
    }

    /// Refuses each bad password, then stores, reads, owns, replaces and deletes an item.
    /// `after_refusals` checks that the refusals left no item. Gives the reference.
    async fn password_store_contract(
        router: &SecretRouter,
        after_refusals: impl FnOnce(),
    ) -> SecretRef {
        for (text, bad) in [
            ("", BadPassword::Empty),
            ("****", BadPassword::Unmaskable),
            ("a\nb", BadPassword::LineBreak),
            ("a\rb", BadPassword::LineBreak),
        ] {
            assert_eq!(
                router.store(&aria(), given(text)).await,
                Err(WriteError::Bad(bad)),
                "{text:?}"
            );
        }
        after_refusals();
        let reference = router.store(&aria(), given("*****")).await.unwrap();
        let read = load_password(router, &reference).await.unwrap();
        assert_eq!(read.expose(), "*****");
        let world = aria().world;
        let bea: WorldName = "alpha/bea".parse().unwrap();
        assert_eq!(router.owns(&reference, &world).await, Ok(true));
        assert_eq!(router.owns(&reference, &bea).await, Ok(false));
        router
            .replace(&reference, &aria(), given("new-pw"))
            .await
            .unwrap();
        let read = load_password(router, &reference).await.unwrap();
        assert_eq!(read.expose(), "new-pw");
        assert_eq!(
            router.delete(&reference, &bea).await,
            Err(WriteError::NotMade(reference.clone()))
        );
        router.delete(&reference, &world).await.unwrap();
        assert!(load_password(router, &reference).await.is_err());
        reference
    }

    #[tokio::test]
    async fn the_keychain_side_keeps_the_contract() {
        let keychain = Arc::new(MemoryKeychain::new());
        let router = SecretRouter::new(Some(keychain.clone()), OnePasswordSettings::default())
            .unwrap()
            .with_store(Some(StoreKind::Keychain));
        let reference = password_store_contract(&router, || {
            assert_eq!(keychain.names(WORLD_SERVICE).unwrap(), Vec::<String>::new());
        })
        .await;
        assert_eq!(reference.to_string(), "keychain:mu/alpha/aria");
    }

    #[tokio::test]
    async fn a_keychain_item_shows_its_world() {
        let keychain = Arc::new(MemoryKeychain::new());
        let router = SecretRouter::new(Some(keychain.clone()), OnePasswordSettings::default())
            .unwrap()
            .with_store(Some(StoreKind::Keychain));
        router.store(&aria(), given("old-pw")).await.unwrap();
        let reference = router.store(&aria(), given("s3cret-pw")).await.unwrap();
        assert_eq!(
            load_password(&router, &reference).await.unwrap().expose(),
            "s3cret-pw"
        );
        assert_eq!(
            keychain.shown(WORLD_SERVICE, "alpha/aria"),
            Some((
                "mu: alpha/aria".to_owned(),
                "telnets://mux.example.org:4201".to_owned()
            ))
        );
    }

    #[tokio::test]
    async fn the_keychain_side_needs_no_other_item() {
        let router = SecretRouter::new(
            Some(Arc::new(MemoryKeychain::new())),
            OnePasswordSettings::default(),
        )
        .unwrap()
        .with_store(Some(StoreKind::Keychain));
        let user = SecretRef::Keychain {
            service: "games".to_owned(),
            account: "aria".to_owned(),
        };
        assert_eq!(router.owns(&user, &aria().world).await, Ok(false));
        assert_eq!(
            router.replace(&user, &aria(), given("new-pw")).await,
            Err(WriteError::NotMade(user.clone()))
        );
    }

    #[tokio::test]
    async fn a_router_with_no_store_stores_nothing() {
        let router = SecretRouter::env_only();
        assert_eq!(
            router.store(&aria(), given("s3cret-pw")).await,
            Err(WriteError::NoStore)
        );
    }

    #[tokio::test]
    async fn the_1password_side_keeps_the_contract() {
        let fake = FakeOp::new(&json!({}));
        let router = op_router(&fake);
        let reference =
            password_store_contract(&router, || assert_eq!(fake.runs(), Vec::<Value>::new())).await;
        assert_eq!(reference.to_string(), "op://MUSH/item1/password");
        let runs = fake.runs();
        for run in &runs {
            for arg in run["args"].as_array().unwrap() {
                let arg = arg.as_str().unwrap();
                assert!(!arg.contains("*****") && !arg.contains("new-pw"), "{arg}");
            }
        }
        let create = &runs[0];
        assert_eq!(
            create["args"],
            json!(["item", "create", "--vault", "MUSH", "--format", "json", "-"])
        );
        let template: Value = serde_json::from_str(create["stdin"].as_str().unwrap()).unwrap();
        assert_eq!(template["category"], "LOGIN");
        assert_eq!(template["title"], "mu alpha/aria");
        assert_eq!(template["tags"], json!(["mu"]));
        assert_eq!(
            template["urls"][0]["href"],
            "telnets://mux.example.org:4201"
        );
        assert_eq!(template["urls"][0]["primary"], true);
        let value = |label: &str, section: Option<&str>| {
            template["fields"]
                .as_array()
                .unwrap()
                .iter()
                .find(|field| {
                    field["label"] == label && field["section"]["label"].as_str() == section
                })
                .map(|field| field["value"].clone())
        };
        assert_eq!(value("username", None), Some(json!("Aria")));
        assert_eq!(value("password", None), Some(json!("*****")));
        assert_eq!(value("world", Some("mu")), Some(json!("alpha/aria")));
        assert_eq!(value("type", Some("mu")), Some(json!("tinymux")));
    }

    #[tokio::test]
    async fn the_1password_side_keeps_an_item_of_the_user() {
        let user_item = json!({
            "id": "aria", "vault": {"id": "v1", "name": "MUSH"}, "tags": [],
            "fields": [{"id": "password", "label": "password", "value": "user-pw"}],
        });
        let fake = FakeOp::new(&json!({"items": {"aria": user_item}}));
        let router = op_router(&fake);
        let user = SecretRef::OnePassword("op://MUSH/aria/password".to_owned());
        assert_eq!(router.owns(&user, &aria().world).await, Ok(false));
        assert_eq!(
            router.delete(&user, &aria().world).await,
            Err(WriteError::NotMade(user.clone()))
        );
        let deletes = fake
            .runs()
            .into_iter()
            .filter(|run| run["args"][1] == "delete")
            .count();
        assert_eq!(deletes, 0);
    }

    #[tokio::test]
    async fn a_failed_write_does_not_print_the_password() {
        let fake = FakeOp::new(&json!({"mode": "echo-stdin"}));
        let error = op_router(&fake)
            .store(&aria(), given("s3cret-pw"))
            .await
            .unwrap_err();
        assert!(
            !format!("{error} {error:?}").contains("s3cret-pw"),
            "{error}"
        );
        assert!(error.to_string().starts_with("1Password: "), "{error}");
    }

    #[tokio::test]
    async fn a_1password_write_that_does_not_end() {
        let fake = FakeOp::new(&json!({"mode": "hang"}));
        let status = Command::new("mkfifo")
            .arg(fake.path().join("op.ready"))
            .status()
            .unwrap();
        assert!(status.success());
        let router = Arc::new(op_router(&fake));
        let mut write = tokio::spawn({
            let router = Arc::clone(&router);
            async move { router.store(&aria(), given("s3cret-pw")).await }
        });
        // The FIFO opens when `op` runs and holds its lock, so the clock stops only then.
        let pid = fake.held(&mut write).await;
        assert_ne!(pid, "");
        tokio::time::pause();
        let error = write.await.unwrap().unwrap_err();
        assert_eq!(error, WriteError::TimedOut { store: "1Password" });
        assert!(
            error.to_string().contains("can still make the change"),
            "{error}"
        );
        // The lock of `op` is free only when its process has ended.
        let lock = fs::File::open(fake.path().join("op.lock")).unwrap();
        rustix::fs::flock(&lock, rustix::fs::FlockOperation::LockExclusive).unwrap();
    }
}

#[cfg(test)]
mod server_secret_tests {
    use std::sync::Arc;

    use mu_core::load_password;

    use super::keychain::MemoryKeychain;
    use super::*;

    fn router() -> SecretRouter {
        SecretRouter::new(
            Some(Arc::new(MemoryKeychain::new())),
            OnePasswordSettings::default(),
        )
        .unwrap()
    }

    #[test]
    fn a_name_has_1_to_64_letters_digits_hyphens_and_underscores() {
        assert_eq!(check_secret_name(&"a".repeat(64)), Ok(()));
        assert_eq!(check_secret_name("op-service_account9"), Ok(()));
        for bad in ["", &"a".repeat(65), "a/b", "../tok", "a b", "é"] {
            assert_eq!(check_secret_name(bad), Err(BadSecretName), "{bad:?}");
        }
    }

    #[tokio::test]
    async fn a_server_secret_is_set_listed_and_removed() {
        let router = router();
        for name in ["b-tok", "a-tok"] {
            let value = Secret::new("t0ken".to_owned());
            let reference = router.set_server_secret(name, value).await.unwrap();
            assert_eq!(reference.to_string(), format!("keychain:mu-server/{name}"));
        }
        let read = load_password(&router, &"keychain:mu-server/a-tok".parse().unwrap())
            .await
            .unwrap();
        assert_eq!(read.expose(), "t0ken");
        assert_eq!(
            router.server_secret_names().await.unwrap(),
            ["a-tok", "b-tok"]
        );
        assert_eq!(router.remove_server_secret("a-tok").await, Ok(true));
        assert_eq!(router.remove_server_secret("a-tok").await, Ok(false));
        assert_eq!(router.server_secret_names().await.unwrap(), ["b-tok"]);
    }

    #[tokio::test]
    async fn an_empty_server_secret_is_refused() {
        let router = router();
        assert_eq!(
            router
                .set_server_secret("tok", Secret::new(String::new()))
                .await,
            Err(WriteError::Bad(BadPassword::Empty))
        );
        assert_eq!(
            router.server_secret_names().await.unwrap(),
            Vec::<String>::new()
        );
    }

    #[tokio::test]
    async fn a_world_of_the_game_server_is_no_server_secret() {
        let router = router().with_store(Some(StoreKind::Keychain));
        let token = Secret::new("t0ken".to_owned());
        router
            .set_server_secret("op-service-account", token)
            .await
            .unwrap();
        let item = ItemInfo {
            world: "server/op-service-account".parse().unwrap(),
            kind: "tinymux".to_owned(),
            login: "Aria".to_owned(),
            host: "mux.example.org".to_owned(),
            port: 4201,
            tls: false,
        };
        let password = NewPassword::Given(Secret::new("s3cret-pw".to_owned()));
        router.store(&item, password).await.unwrap();
        let read = load_password(&router, &DEFAULT_TOKEN.parse().unwrap())
            .await
            .unwrap();
        assert_eq!(read.expose(), "t0ken");
    }

    #[tokio::test]
    async fn no_keychain_stores_no_server_secret() {
        let router = SecretRouter::env_only();
        let error = router
            .set_server_secret("tok", Secret::new("t0ken".to_owned()))
            .await
            .unwrap_err();
        assert!(error.to_string().contains("no Keychain"), "{error}");
    }
}
