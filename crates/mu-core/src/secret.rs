//! Secrets: the password of each world, and where it comes from.

use std::ffi::OsString;
use std::fmt;
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;

use futures::future::BoxFuture;
use secrecy::{ExposeSecret as _, SecretString};
use thiserror::Error;

#[cfg(any(test, feature = "contract"))]
pub mod contract;

/// The text that replaces a password in each event.
pub const MASK: &str = "****";

/// The longest time that one read of a secret takes before it fails.
pub const READ_LIMIT: Duration = Duration::from_secs(60);

/// Where a secret comes from.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SecretRef {
    /// `env:<NAME>`: the environment variable of this name.
    Env(String),
    /// `keychain:<service>/<account>`: an item of the macOS Keychain.
    Keychain {
        /// The text up to the first `/`.
        service: String,
        /// The text after the first `/`.
        account: String,
    },
    /// `op://<vault>/<item>[/<section>]/<field>`: a field of a 1Password item, as the whole text.
    OnePassword(String),
}

/// The Keychain service of each secret of the server itself. No world names an item of it.
pub const SERVER_SERVICE: &str = "mu-server";

/// A text that is not a secret reference. It does not hold the text, which can be a password
/// that the user pasted in the wrong place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[error(
    "not a secret reference: the forms are env:<NAME>, keychain:<service>/<account> and \
     op://<vault>/<item>/<field>"
)]
pub struct BadSecretRef;

fn is_part(text: &str) -> bool {
    !text.is_empty() && !text.chars().any(char::is_control)
}

impl SecretRef {
    /// Whether the reference names a secret of the server itself, under [`SERVER_SERVICE`].
    #[must_use]
    pub fn is_of_the_server(&self) -> bool {
        matches!(self, Self::Keychain { service, .. } if service == SERVER_SERVICE)
    }
}

impl FromStr for SecretRef {
    type Err = BadSecretRef;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if let Some(name) = text.strip_prefix("env:") {
            if is_part(name) && !name.contains('=') {
                return Ok(Self::Env(name.to_owned()));
            }
        } else if let Some(rest) = text.strip_prefix("keychain:") {
            if let Some((service, account)) = rest.split_once('/')
                && is_part(service)
                && is_part(account)
            {
                return Ok(Self::Keychain {
                    service: service.to_owned(),
                    account: account.to_owned(),
                });
            }
        } else if let Some(rest) = text.strip_prefix("op://") {
            let parts: Vec<&str> = rest.split('/').collect();
            if (3..=4).contains(&parts.len()) && parts.iter().all(|part| is_part(part)) {
                return Ok(Self::OnePassword(text.to_owned()));
            }
        }
        Err(BadSecretRef)
    }
}

impl fmt::Display for SecretRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Env(name) => write!(f, "env:{name}"),
            Self::Keychain { service, account } => write!(f, "keychain:{service}/{account}"),
            Self::OnePassword(text) => f.write_str(text),
        }
    }
}

/// A secret value. `Debug` prints no value, and the memory is zeroed on drop.
#[derive(Clone)]
pub struct Secret(SecretString);

impl Secret {
    /// Wraps a value.
    #[must_use]
    pub fn new(value: String) -> Self {
        Self(SecretString::from(value))
    }

    /// The value. Do not log it or write it into the journal.
    #[must_use]
    pub fn expose(&self) -> &str {
        self.0.expose_secret()
    }

    /// `text` with each occurrence of this secret replaced by [`MASK`].
    #[must_use]
    pub fn mask(&self, text: &str) -> String {
        mask(text, self.expose())
    }
}

/// Replaces each occurrence of `password` in `text` with [`MASK`]. If the result still holds
/// the password, the whole text becomes [`MASK`].
fn mask(text: &str, password: &str) -> String {
    if password.is_empty() {
        return text.to_owned();
    }
    let masked = text.replace(password, MASK);
    if masked.contains(password) {
        MASK.to_owned()
    } else {
        masked
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(****)")
    }
}

/// A secret that cannot be read or used. Each error names the reference, never the value.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum SecretError {
    /// The variable or the item does not exist.
    #[error("{0} is not set")]
    Missing(SecretRef),
    /// The value is empty.
    #[error("{0} is empty")]
    Empty(SecretRef),
    /// The value is not Unicode.
    #[error("{0} is not Unicode")]
    NotUnicode(SecretRef),
    /// The mask `****` holds the password, so a masked text can still hold it.
    #[error("the password in {0} is one to four stars, which the mask cannot hide")]
    Unmaskable(SecretRef),
    /// The password holds a CR or an LF, which splits the login line.
    #[error("the password in {0} holds a line break")]
    LineBreak(SecretRef),
    /// The read did not finish in [`READ_LIMIT`].
    #[error("the time ran out to read {0}")]
    TimedOut(SecretRef),
    /// The store failed. The cause is a text of the store that holds no value.
    #[error("{reference}: {cause}")]
    Store {
        /// The reference of the read.
        reference: SecretRef,
        /// What failed.
        cause: String,
    },
    /// The store refuses the read until a person changes something. The cause is a text of the
    /// store that holds no value.
    #[error("{reference}: {cause}")]
    Refused {
        /// The reference of the read.
        reference: SecretRef,
        /// Why the store refuses.
        cause: String,
    },
}

impl SecretError {
    /// Whether only a person can repair the cause, so a later read with no change fails too. False
    /// also for a cause that the store cannot tell apart, such as each failure of `op`.
    #[must_use]
    pub fn needs_person(&self) -> bool {
        match self {
            Self::Missing(_)
            | Self::Empty(_)
            | Self::NotUnicode(_)
            | Self::Unmaskable(_)
            | Self::LineBreak(_)
            | Self::Refused { .. } => true,
            Self::TimedOut(_) | Self::Store { .. } => false,
        }
    }
}

/// A password that the server must not store.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum BadPassword {
    /// The password is empty.
    #[error("the password is empty")]
    Empty,
    /// The password holds a CR or an LF, which splits the login line.
    #[error("the password holds a line break")]
    LineBreak,
    /// The mask `****` holds the password, so a masked text can still hold it.
    #[error("the password is one to four stars, which the mask cannot hide")]
    Unmaskable,
}

/// Refuses a password that is empty, that holds a line break, or that the mask cannot hide.
///
/// # Errors
///
/// The first [`BadPassword`] that applies, in that order.
pub fn check_new_password(password: &str) -> Result<(), BadPassword> {
    if password.is_empty() {
        return Err(BadPassword::Empty);
    }
    if crate::framer::has_line_break(password) {
        return Err(BadPassword::LineBreak);
    }
    if MASK.contains(password) {
        return Err(BadPassword::Unmaskable);
    }
    Ok(())
}

/// A source of secrets.
pub trait SecretStore: Send + Sync {
    /// The secret of `reference`. A store that cannot read the form of `reference` gives a
    /// [`SecretError::Store`].
    fn get<'a>(&'a self, reference: &'a SecretRef) -> BoxFuture<'a, Result<Secret, SecretError>>;
}

/// Reads `env:<NAME>` from the environment of the process.
pub struct EnvSecretStore<F = fn(&str) -> Option<OsString>> {
    lookup: F,
}

impl EnvSecretStore {
    /// A store that reads the environment of the process.
    #[must_use]
    pub fn new() -> Self {
        Self {
            lookup: |name| std::env::var_os(name),
        }
    }
}

impl Default for EnvSecretStore {
    fn default() -> Self {
        Self::new()
    }
}

impl<F: Fn(&str) -> Option<OsString>> EnvSecretStore<F> {
    /// A store that reads each variable through `lookup`.
    pub fn with_lookup(lookup: F) -> Self {
        Self { lookup }
    }

    /// The value of the variable of `reference`.
    ///
    /// # Errors
    ///
    /// A [`SecretError`] that names the reference.
    pub fn read(&self, reference: &SecretRef) -> Result<Secret, SecretError> {
        let SecretRef::Env(name) = reference else {
            return Err(SecretError::Store {
                reference: reference.clone(),
                cause: "this store reads only env: references".to_owned(),
            });
        };
        let value = (self.lookup)(name).ok_or_else(|| SecretError::Missing(reference.clone()))?;
        let value = value
            .into_string()
            .map_err(|_| SecretError::NotUnicode(reference.clone()))?;
        if value.is_empty() {
            return Err(SecretError::Empty(reference.clone()));
        }
        Ok(Secret::new(value))
    }
}

impl<F: Fn(&str) -> Option<OsString> + Send + Sync> SecretStore for EnvSecretStore<F> {
    fn get<'a>(&'a self, reference: &'a SecretRef) -> BoxFuture<'a, Result<Secret, SecretError>> {
        Box::pin(std::future::ready(self.read(reference)))
    }
}

/// The password of `reference`, refused if the mask cannot hide it or it splits the login line.
/// The read fails after [`READ_LIMIT`].
///
/// # Errors
///
/// A [`SecretError`] that names the reference.
pub async fn load_password(
    store: &dyn SecretStore,
    reference: &SecretRef,
) -> Result<Secret, SecretError> {
    let secret = tokio::time::timeout(READ_LIMIT, store.get(reference))
        .await
        .map_err(|_| SecretError::TimedOut(reference.clone()))??;
    check_password(secret.expose(), reference)?;
    Ok(secret)
}

/// Where a session reads the password of its login.
#[derive(Clone)]
pub enum SecretSource {
    /// A password read once, at the start of the server: a fake world.
    Fixed(Secret),
    /// A password read through [`load_password`] at each connect: a configured world.
    Store(SecretRef, Arc<dyn SecretStore>),
}

impl SecretSource {
    /// The password.
    ///
    /// # Errors
    ///
    /// A [`SecretError`] of [`load_password`] for [`SecretSource::Store`].
    pub async fn read(&self) -> Result<Secret, SecretError> {
        match self {
            Self::Fixed(secret) => Ok(secret.clone()),
            Self::Store(reference, store) => load_password(store.as_ref(), reference).await,
        }
    }
}

impl fmt::Debug for SecretSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fixed(secret) => f.debug_tuple("Fixed").field(secret).finish(),
            Self::Store(reference, _) => f.debug_tuple("Store").field(reference).finish(),
        }
    }
}

/// Refuses the value `password` of `reference` for the causes of [`check_new_password`].
///
/// # Errors
///
/// A [`SecretError`] that names the reference.
pub fn check_password(password: &str, reference: &SecretRef) -> Result<(), SecretError> {
    check_new_password(password).map_err(|bad| match bad {
        BadPassword::Empty => SecretError::Empty(reference.clone()),
        BadPassword::LineBreak => SecretError::LineBreak(reference.clone()),
        BadPassword::Unmaskable => SecretError::Unmaskable(reference.clone()),
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn env(pairs: &[(&str, &str)]) -> EnvSecretStore<impl Fn(&str) -> Option<OsString>> {
        let map: HashMap<String, OsString> = pairs
            .iter()
            .map(|(name, value)| ((*name).to_owned(), OsString::from(value)))
            .collect();
        EnvSecretStore::with_lookup(move |name| map.get(name).cloned())
    }

    fn pw() -> SecretRef {
        "env:ALPHA_PW".parse().unwrap()
    }

    #[tokio::test]
    async fn env_store_keeps_the_contract() {
        let store = env(&[("ALPHA_PW", "s3cret-pw")]);
        contract::secret_store_contract(
            &store,
            &pw(),
            "s3cret-pw",
            &"env:BETA_PW".parse().unwrap(),
        )
        .await;
    }

    #[test]
    fn missing_env_secret_names_the_variable() {
        let error = env(&[]).read(&pw()).unwrap_err();
        assert_eq!(error, SecretError::Missing(pw()));
        assert!(error.to_string().contains("env:ALPHA_PW"));
    }

    #[test]
    fn empty_env_secret_is_refused() {
        assert_eq!(
            env(&[("ALPHA_PW", "")]).read(&pw()).unwrap_err(),
            SecretError::Empty(pw())
        );
    }

    #[cfg(unix)]
    #[test]
    fn non_unicode_env_secret_is_refused() {
        use std::os::unix::ffi::OsStringExt as _;
        let store = EnvSecretStore::with_lookup(|_| Some(OsString::from_vec(vec![0x66, 0xff])));
        assert_eq!(
            store.read(&pw()).unwrap_err(),
            SecretError::NotUnicode(pw())
        );
    }

    #[test]
    fn env_store_names_a_form_that_it_cannot_read() {
        let reference: SecretRef = "keychain:mu/alpha/aria".parse().unwrap();
        let error = env(&[]).read(&reference).unwrap_err();
        assert!(matches!(error, SecretError::Store { .. }));
        assert!(error.to_string().contains("keychain:mu/alpha/aria"));
    }

    #[tokio::test]
    async fn store_source_reads_at_each_call() {
        let values = std::sync::Mutex::new(vec![None, Some(OsString::from("s3cret-pw"))]);
        let store = EnvSecretStore::with_lookup(move |_| values.lock().unwrap().pop().flatten());
        let source = SecretSource::Store(pw(), Arc::new(store));
        assert_eq!(source.read().await.unwrap().expose(), "s3cret-pw");
        assert_eq!(source.read().await.unwrap_err(), SecretError::Missing(pw()));
    }

    struct Leaky;

    impl SecretStore for Leaky {
        fn get<'a>(
            &'a self,
            reference: &'a SecretRef,
        ) -> BoxFuture<'a, Result<Secret, SecretError>> {
            let result = if *reference == pw() {
                Ok(Secret::new("s3cret-pw".to_owned()))
            } else {
                Err(SecretError::Store {
                    reference: reference.clone(),
                    cause: "near s3cret-pw".to_owned(),
                })
            };
            Box::pin(std::future::ready(result))
        }
    }

    #[tokio::test]
    async fn the_contract_refuses_a_value_in_an_error() {
        use futures::FutureExt as _;
        let (held, missing): (SecretRef, SecretRef) = (pw(), "env:BETA_PW".parse().unwrap());
        let run = contract::secret_store_contract(&Leaky, &held, "s3cret-pw", &missing);
        assert!(
            std::panic::AssertUnwindSafe(run)
                .catch_unwind()
                .await
                .is_err()
        );
    }

    struct Never;

    impl SecretStore for Never {
        fn get<'a>(&'a self, _: &'a SecretRef) -> BoxFuture<'a, Result<Secret, SecretError>> {
            Box::pin(std::future::pending())
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_read_that_does_not_end_times_out() {
        let started = tokio::time::Instant::now();
        let error = load_password(&Never, &pw()).await.unwrap_err();
        assert_eq!(error, SecretError::TimedOut(pw()));
        assert_eq!(started.elapsed(), READ_LIMIT);
        assert!(error.to_string().contains("env:ALPHA_PW"));
    }

    #[test]
    fn source_debug_hides_value() {
        let fixed = SecretSource::Fixed(Secret::new("s3cret-pw".to_owned()));
        let store = SecretSource::Store(pw(), Arc::new(env(&[("ALPHA_PW", "s3cret-pw")])));
        for source in [fixed, store] {
            assert!(!format!("{source:?}").contains("s3cret-pw"));
        }
    }

    #[test]
    fn secret_debug_hides_value() {
        let secret = Secret::new("s3cret-pw".to_owned());
        assert!(!format!("{secret:?}").contains("s3cret-pw"));
    }

    async fn load(value: &str) -> Result<Secret, SecretError> {
        load_password(&env(&[("ALPHA_PW", value)]), &pw()).await
    }

    #[tokio::test]
    async fn star_passwords_at_the_edge() {
        for refused in ["*", "**", "***", "****"] {
            assert_eq!(
                load(refused).await.unwrap_err(),
                SecretError::Unmaskable(pw()),
                "{refused}"
            );
        }
        assert!(load("*****").await.is_ok());
    }

    #[tokio::test]
    async fn password_with_cr_is_refused() {
        assert_eq!(
            load("a\rb").await.unwrap_err(),
            SecretError::LineBreak(pw())
        );
    }

    #[tokio::test]
    async fn password_with_lf_is_refused() {
        assert_eq!(
            load("a\nb").await.unwrap_err(),
            SecretError::LineBreak(pw())
        );
    }

    #[test]
    fn a_new_password_is_checked_in_order() {
        assert_eq!(check_new_password(""), Err(BadPassword::Empty));
        assert_eq!(check_new_password("a\nb"), Err(BadPassword::LineBreak));
        assert_eq!(check_new_password("*\r"), Err(BadPassword::LineBreak));
        assert_eq!(check_new_password("****"), Err(BadPassword::Unmaskable));
        assert_eq!(check_new_password("*****"), Ok(()));
        assert!(BadPassword::Empty.to_string().contains("empty"));
    }

    #[test]
    fn password_with_star_masks_whole_text() {
        assert_eq!(mask("aa*", "a*"), MASK);
        assert_eq!(mask("my pw is s3cret-pw", "s3cret-pw"), "my pw is ****");
    }

    proptest::proptest! {
        #[test]
        fn mask_never_leaves_the_password(
            text in ".{0,40}",
            password in "[a*\\-b]{1,6}|.{1,8}",
            noise in proptest::collection::vec(0_usize..41, 0..4),
        ) {
            proptest::prop_assume!(check_password(&password, &pw()).is_ok());
            let mut text: String = text;
            for at in noise {
                let at = text.char_indices().map(|(i, _)| i).chain([text.len()]).nth(at).unwrap_or(text.len());
                text.insert_str(at, &password);
            }
            proptest::prop_assert!(!mask(&text, &password).contains(&password));
        }
    }

    #[test]
    fn secret_refs_parse() {
        for text in [
            "env:ALPHA_PW",
            "keychain:mu/alpha/aria",
            "op://MUSH/aria/password",
            "op://MUSH/aria/login/password",
        ] {
            assert_eq!(text.parse::<SecretRef>().unwrap().to_string(), text);
        }
        assert_eq!(
            "keychain:mu/alpha/aria".parse::<SecretRef>().unwrap(),
            SecretRef::Keychain {
                service: "mu".to_owned(),
                account: "alpha/aria".to_owned()
            }
        );
        for bad in [
            "ALPHA_PW",
            "env:",
            "file:x",
            "env:A=B",
            "env:A\nB",
            "keychain:mu",
            "keychain:mu/",
            "keychain:/aria",
            "keychain:mu/al\u{7}ia",
            "op://MUSH/aria",
            "op://MUSH//password",
            "op://MUSH/aria/",
            "op:///aria/password",
            "op://a/b/c/d/e",
        ] {
            assert!(bad.parse::<SecretRef>().is_err(), "{bad:?}");
        }
    }

    #[test]
    fn a_bad_reference_does_not_print_its_text() {
        let error = "ops_hunter2".parse::<SecretRef>().unwrap_err();
        assert!(!error.to_string().contains("ops_hunter2"));
        assert!(!format!("{error:?}").contains("ops_hunter2"));
    }
}
