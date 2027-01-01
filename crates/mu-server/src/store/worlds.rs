//! The writes of a world: an add writes its files, a remove deletes its character file and the
//! scripts of its character, and each one then applies that world alone.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, PoisonError};

use mu_core::tls::Fingerprint;
use mu_core::world::{
    BUILT_IN_TYPES, Changes, CharacterSettings, DirSnapshot, NewGame, NewLogin, WorldLoad,
    character_path, character_scripts_path, character_text, game_path,
};
use mu_core::{Charset, Portal, ResolvedWorld, Secret, Ulid, WorldIds, WorldName, WorldState};

use super::{
    Notice, Retry, Store, WorldChange, WorldEdit, WorldNotices, WriteError, settled, waiting,
};
use crate::host::WorldRecipe;
use crate::secrets::{self, ItemInfo, NewPassword, PasswordStore};
use crate::write;

/// A request to add a world. For a new game, the values are the fields of its game file. For a
/// game that exists, each value that is set must equal the value that the world gets from its
/// layers, and the type must equal the `extends` of the game file.
#[derive(Clone, Debug)]
pub struct AddWorld {
    name: WorldName,
    host: Option<String>,
    port: Option<u16>,
    tls: Option<bool>,
    extends: Option<String>,
    login: Option<NewLogin>,
    password: Option<Secret>,
    pin: Option<Fingerprint>,
    charset: Option<Charset>,
    settings: CharacterSettings,
    is_from_device: bool,
}

impl AddWorld {
    /// The request to add the world `world`. `extends` is the type that a new game extends, and
    /// `login` the login of the character, or none for a world that logs in by hand.
    ///
    /// # Errors
    ///
    /// A [`WriteError::Refused`] when `extends` is empty.
    pub fn new(
        world: WorldName,
        host: Option<String>,
        port: Option<u16>,
        tls: Option<bool>,
        extends: Option<String>,
        login: Option<NewLogin>,
    ) -> Result<Self, WriteError> {
        if extends.as_deref() == Some("") {
            return Err(WriteError::Refused(
                "extends: the type has no name".to_owned(),
            ));
        }
        Ok(Self {
            name: world,
            host,
            port,
            tls,
            extends,
            login,
            password: None,
            pin: None,
            charset: None,
            settings: CharacterSettings::default(),
            is_from_device: false,
        })
    }

    /// The same request, with the certificate pin and the character set of a new game. For a
    /// game that exists, each one that is set must equal the value of the world.
    #[must_use]
    pub fn with_game(mut self, pin: Option<Fingerprint>, charset: Option<Charset>) -> Self {
        self.pin = pin;
        self.charset = charset;
        self
    }

    /// The same request, with the settings of the character file.
    #[must_use]
    pub fn with_settings(mut self, settings: CharacterSettings) -> Self {
        self.settings = settings;
        self
    }

    /// The same request, with `password` for the login. The add stores it, and writes the
    /// reference that the store gives in place of the secret of the login.
    #[must_use]
    pub fn with_password(mut self, password: Secret) -> Self {
        self.password = Some(password);
        self
    }

    /// The same request, from a caller on another machine. Such an add makes no new
    /// game that gets a login or a character from the files of the server.
    #[must_use]
    pub fn from_device(mut self) -> Self {
        self.is_from_device = true;
        self
    }

    /// The name of the world.
    #[must_use]
    pub fn name(&self) -> &WorldName {
        &self.name
    }
}

/// The change of an add, as the files hold it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddChange {
    /// The world is new to the files. The engine has it with these values.
    Added,
    /// The engine has a connected world of the name from before the add, with other values.
    Changed(Changes),
}

/// The change of a remove, as the files hold it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemoveChange {
    /// The world is gone from the files and from the engine, also when the engine never had it.
    Removed,
    /// The world is gone from the files, and leaves the engine when it disconnects.
    RemovedAfterDisconnect,
}

impl From<AddChange> for WorldChange {
    fn from(change: AddChange) -> Self {
        match change {
            AddChange::Added => Self::Added,
            AddChange::Changed(changes) => Self::Changed(changes),
        }
    }
}

impl From<RemoveChange> for WorldChange {
    fn from(change: RemoveChange) -> Self {
        match change {
            RemoveChange::Removed => Self::Removed,
            RemoveChange::RemovedAfterDisconnect => Self::RemovedAfterDisconnect,
        }
    }
}

/// What an add did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldAdded {
    /// Each file that the add wrote, relative to the configuration directory.
    pub written: Vec<String>,
    /// The change of the world, or none when the server did not apply it.
    pub change: Option<AddChange>,
    /// The id of the world, or none when the server did not apply it. The add reads the id
    /// while it holds the lock of the store.
    pub id: Option<Ulid>,
    /// A notice for a connect that the world refused after the engine took it, for a directory
    /// that the server could not read again after the write, and for a world that the files hold
    /// but that does not resolve after the write.
    pub failures: Vec<Notice>,
}

/// What a remove did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldRemoved {
    /// The change of the world, or none when the engine could not retire it.
    pub change: Option<RemoveChange>,
    /// The id that the world had before the remove, or none for a world that the journal does
    /// not know. The remove reads the id while it holds the lock of the store.
    pub id: Option<Ulid>,
    /// A notice for a retire that failed, and for a directory that the server could not read
    /// again after the delete.
    pub failures: Vec<Notice>,
}

/// One file that an add writes: its path, relative to the configuration directory, and its text.
struct NewFile {
    path: String,
    text: String,
}

/// The files that an add writes, after its checks.
struct Plan {
    /// A new game file.
    game: Option<NewFile>,
    /// The directory of the character file, relative to the configuration directory.
    character_dir: String,
    /// The character file.
    character: NewFile,
    /// The world as the files resolve it after the add.
    world: ResolvedWorld,
}

impl Store {
    /// Adds the world of `request`: checks it, writes its files, and applies it in `portal`
    /// with `recipe`. The client part is read again at once. A change of another world waits
    /// for `mu config reload`.
    ///
    /// The lock, the writes and the apply run in a task of their own, as [`Store::apply`] does.
    ///
    /// # Errors
    ///
    /// A [`WriteError::Refused`] for a fake world, for a server with no configuration directory,
    /// or for a world that a check refuses. A [`WriteError::Exists`] for a world that exists.
    /// A [`WriteError::OnlyOnHost`] for a request from a device that only the host can make.
    /// Then no file is written and no directory is made. A [`WriteError::Failed`] for a failed read of the directory or of a path of the add before
    /// the checks end, and then nothing is written. Also a [`WriteError::Failed`] for a failed
    /// write, or for a file that is at a path of the add when it writes. Then the add deletes a
    /// new game file that it wrote, and the error says if that delete failed. A directory that
    /// the add made stays. A failed read of the directory after the write is a notice in
    /// [`WorldAdded::failures`], and the files stay.
    pub async fn add_world(
        self: &Arc<Self>,
        portal: Portal,
        recipe: Arc<WorldRecipe>,
        passwords: Arc<dyn PasswordStore>,
        mut request: AddWorld,
    ) -> Result<WorldAdded, WriteError> {
        let store = Arc::clone(self);
        let shown = request.name.clone();
        let ids = Arc::clone(portal.ids());
        tokio::spawn(async move {
            let mut applied = store.reload.lock().await;
            // One change of many worlds resets each client one time.
            let _versions = portal.journal().stream_versions().hold();
            let root = store.world_root(&request.name)?;
            let world = request.name.clone();
            let password = request.password.take();
            let login = request.login.clone();
            let settings = request.settings.clone();
            let checked = root.clone();
            let mut plan = blocking(move || {
                let snapshot = DirSnapshot::take(&checked)
                    .map_err(|error| WriteError::Failed(error.to_string()))?;
                plan_add(&checked, &snapshot, &request)
            })
            .await?;
            // The password goes to the store only after the checks, and the files name the
            // reference that the store gave.
            let stored = match (password, login) {
                (Some(password), Some(login)) => {
                    let reference =
                        store_password(passwords.as_ref(), &plan.world, &login, password).await?;
                    let login = login.with_secret(reference.clone());
                    plan.character.text = character_text(Some(&login), &settings);
                    Some(reference)
                }
                _ => None,
            };
            let written = match blocking(move || write_plan(&root, plan)).await {
                Ok(written) => written,
                Err(error) => {
                    let Some(reference) = stored else {
                        return Err(error);
                    };
                    return Err(match passwords.delete(&reference, &world).await {
                        Ok(()) => error,
                        Err(undo) => WriteError::Failed(format!(
                            "{error}; the server could not delete the item of {reference} that it stored: {undo}"
                        )),
                    });
                }
            };
            let (change, mut failures) = store
                .apply_added(&mut applied, &portal, &recipe, &world, WorldNotices::Keep)
                .await;
            failures.extend(settled(&portal).await);
            // The applied world is listed, and no other write of the store runs now.
            let id = change.and_then(|_| portal.ids().held(&world));
            Ok(WorldAdded {
                written,
                change,
                id,
                failures,
            })
        })
        .await
        .map_err(|error| task_failed(&ids, &shown, "add", &error))?
    }

    /// Deletes the character file of `name`, and applies the removal in `portal`. A link is
    /// deleted, and the file that it names stays. If the file is gone and the applied set has the
    /// world, as after a hand delete with no reload, the world leaves the engine. The notices of
    /// the deleted file leave the client part.
    ///
    /// With an `id`, the remove is for the world of that id, which the caller found under `name`.
    /// With none, it is for the name alone, also for a file that the server does not list.
    ///
    /// # Errors
    ///
    /// A [`WriteError::OtherWorld`] if `name` does not have the id `id` when the remove has the
    /// lock of the store. Then nothing changes.
    /// A [`WriteError::Refused`] for a fake world, for a server with no configuration directory,
    /// for a directory at the character path, or for a missing character file of a world that
    /// the applied set does not have, although the engine can still keep its session until it
    /// disconnects. A [`WriteError::Failed`] for a failed read of the path or a
    /// failed delete.
    pub async fn remove_world(
        self: &Arc<Self>,
        portal: Portal,
        recipe: Arc<WorldRecipe>,
        passwords: Arc<dyn PasswordStore>,
        name: WorldName,
        id: Option<Ulid>,
    ) -> Result<WorldRemoved, WriteError> {
        let store = Arc::clone(self);
        let task_name = name.clone();
        let ids = Arc::clone(portal.ids());
        tokio::spawn(async move {
            let mut applied = store.reload.lock().await;
            // One change of many worlds resets each client one time.
            let _versions = portal.journal().stream_versions().hold();
            if let Some(id) = id {
                still_named(&portal, &name, id)?;
            }
            let secret = applied
                .get(&name)
                .and_then(|world| world.login.as_ref())
                .map(|login| login.secret().clone());
            let root = store.world_root(&name)?;
            let path = character_path(&name);
            let applied_has = applied.contains_key(&name);
            let deleted = name.clone();
            blocking(move || delete_character(&root, &deleted, applied_has))
            .await?;
            // The client part reads the directory again, as after any write. The world leaves
            // the engine under the same lock as the delete, whatever the other files hold.
            let (reloaded, snapshot) = store.reload_locked(WorldNotices::KeepBut(&path)).await;
            let mut failures = Vec::new();
            // The name still has the id of this world: a listed world has its cell until it
            // leaves, and no rename moves an id of the journal now.
            let id = portal.ids().held(&name);
            let change = match applied.remove(&name) {
                Some(world) => {
                    let done = WorldEdit::Remove(name.clone())
                        .apply(&portal, &recipe, &store)
                        .await;
                    let change = done.change;
                    failures.extend(done.failure.map(|notice| {
                        Notice::new(
                            &notice.path,
                            &format!(
                                "{name}: the file is gone, but the engine could not remove the world: {}; run the remove again or mu config reload",
                                notice.text
                            ),
                        )
                    }));
                    let mut leaving = store.leaving.lock().unwrap_or_else(PoisonError::into_inner);
                    match &change {
                        // The engine still has the world, so a retry or a reload removes it.
                        None => {
                            applied.insert(name.clone(), world);
                        }
                        // A later add compares its values with the values of the session.
                        Some(WorldChange::RemovedAfterDisconnect) => {
                            leaving.insert(name.clone(), world);
                        }
                        Some(_) => {
                            leaving.remove(&name);
                        }
                    }
                    drop(leaving);
                    change.map(|change| match change {
                        WorldChange::Removed => RemoveChange::Removed,
                        WorldChange::RemovedAfterDisconnect => RemoveChange::RemovedAfterDisconnect,
                        WorldChange::Added
                        | WorldChange::Changed(_)
                        | WorldChange::ScriptsApplied
                        | WorldChange::Renamed => {
                            unreachable!("a remove of {name} gave {change:?}")
                        }
                    })
                }
                // A remove or a reload took the world out before, and the engine keeps its
                // session until it disconnects, such as after a hand recreate of the file.
                None if portal
                    .state(&name)
                    .is_ok_and(|status| status.borrow().state != WorldState::Disconnected) =>
                {
                    Some(RemoveChange::RemovedAfterDisconnect)
                }
                // The applied set does not have the world, and the engine keeps no session of it,
                // such as a hand-written file before a reload.
                None => Some(RemoveChange::Removed),
            };
            if snapshot.is_none() {
                failures.push(Notice::whole(
                    &name.to_string(),
                    &format!(
                        "{name}: the file is gone, but the server could not read the configuration directory again: {}",
                        reasons(&reloaded)
                    ),
                ));
            }
            failures.extend(settled(&portal).await);
            if let Some(reference) = secret {
                failures.extend(delete_made_item(passwords.as_ref(), &reference, &name).await);
            }
            Ok(WorldRemoved {
                change,
                id,
                failures,
            })
        })
        .await
        .map_err(|error| task_failed(&ids, &task_name, "remove", &error))?
    }

    /// The root of the configuration directory for a write of the world `world`. It refuses a fake
    /// world, and a server with no configuration directory.
    fn world_root(&self, world: &WorldName) -> Result<PathBuf, WriteError> {
        if self.fake_worlds.contains(world) {
            return Err(WriteError::Refused(format!(
                "{world}: a fake world has this name, so the server does not write it"
            )));
        }
        self.root.clone().ok_or_else(|| {
            WriteError::Refused("the server has no configuration directory".to_owned())
        })
    }

    /// Reads the directory again, as a write does, and applies the added world `name` alone. The
    /// applied set changes only for `name`. It gives the change, and a notice for each failure.
    /// `kept` says which notices of bad world files the client part has after the read.
    pub(super) async fn apply_added(
        &self,
        applied: &mut BTreeMap<WorldName, ResolvedWorld>,
        portal: &Portal,
        recipe: &WorldRecipe,
        name: &WorldName,
        kept: WorldNotices<'_>,
    ) -> (Option<AddChange>, Vec<Notice>) {
        let (reloaded, snapshot) = self.reload_locked(kept).await;
        let Some(snapshot) = snapshot else {
            // The files stay, and the world waits for the next reload.
            let notice = Notice::whole(
                &name.to_string(),
                &format!(
                    "{name}: the files hold the world, but the server could not read the configuration directory again: {}",
                    reasons(&reloaded)
                ),
            );
            return (None, vec![notice]);
        };
        let load = WorldLoad::of(&snapshot);
        let Some(world) = load.worlds().iter().find(|world| world.name == *name) else {
            // The check passed on a copy of the snapshot with the new files, so the files on the
            // disk differ from that copy, as after a hand edit between the read of the check and
            // this read.
            let reason = resolved(&snapshot, name, &[])
                .err()
                .map_or_else(String::new, |error| error.to_string());
            let notice = Notice::whole(
                &name.to_string(),
                &format!("{name}: the files hold the world, but it does not resolve: {reason}"),
            );
            return (None, vec![notice]);
        };
        // The engine can still have a connected world of the name, after a hand delete of its
        // character file with no reload, or after a remove that waits for its disconnect. That
        // world has its old values, so the add reports `Changed` if the new values differ from
        // them.
        let connected = portal
            .state(name)
            .is_ok_and(|status| status.borrow().state != WorldState::Disconnected);
        let leaving = self
            .leaving
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(name);
        let old = applied.insert(name.clone(), world.clone());
        // The store serves the scripts of the old world, which the session runs.
        let scripts = if old.is_some() {
            self.swap_scripts_of(world, portal, Retry::Again)
        } else {
            Vec::new()
        };
        let Some(edit) = WorldEdit::of(old.as_ref(), world) else {
            return (Some(AddChange::Added), scripts);
        };
        // Values that no one knows can differ in each way.
        let unknown = Changes {
            live: true,
            autoconnect: false,
            waits: ["host", "port", "tls", "login"].map(Some),
        };
        let changes = old
            .as_ref()
            .or(leaving.as_ref())
            .map_or(unknown, |old| world.changes_from(old));
        // A world with a change reports it, also when nothing of it waits.
        let differs = changes != Changes::default();
        let done = edit.apply(portal, recipe, self).await;
        let changes = waiting(changes, portal, name).await;
        if done.not_added {
            // The next reload finds the world as new, and tries the add again.
            applied.remove(name);
        }
        let change = done.change.map(|_| {
            if connected && differs {
                AddChange::Changed(changes)
            } else {
                AddChange::Added
            }
        });
        (
            change,
            done.failure
                .into_iter()
                .chain(done.scripts)
                .chain(scripts)
                .collect(),
        )
    }
}

/// Deletes the directory `scripts` of the scripts of a character under `root`, with each file
/// in it. A link is deleted, and the directory that it names stays.
fn remove_scripts(root: &Path, scripts: &str) -> Result<(), WriteError> {
    let target = root.join(scripts);
    let removed = match fs::symlink_metadata(&target) {
        Ok(found) if found.is_dir() => fs::remove_dir_all(&target),
        Ok(_) => fs::remove_file(&target),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    };
    removed.map_err(|error| WriteError::Failed(format!("{scripts}: {error}")))
}

/// Deletes the scripts of the character of `world` under `root`, then its character file. A
/// missing file is no error when `applied_has` is set, because the engine still has the world.
fn delete_character(root: &Path, world: &WorldName, applied_has: bool) -> Result<(), WriteError> {
    let deleted = character_path(world);
    let target = root.join(&deleted);
    let found = match fs::symlink_metadata(&target) {
        Ok(found) if found.is_dir() => {
            return Err(WriteError::Refused(format!(
                "{world}: {deleted} is a directory, not a character file"
            )));
        }
        Ok(_) => true,
        Err(error) if error.kind() != io::ErrorKind::NotFound => {
            return Err(WriteError::Failed(format!("{deleted}: {error}")));
        }
        Err(_) if applied_has => false,
        Err(_) => {
            return Err(WriteError::Refused(format!(
                "{world}: no configured world has this name: {deleted} does not exist"
            )));
        }
    };
    // The scripts go first: a script whose character has no file is an error of the
    // directory, and a character file with no script is not.
    remove_scripts(root, &character_scripts_path(world))?;
    if found {
        fs::remove_file(&target)
            .map_err(|error| WriteError::Failed(format!("{deleted}: {error}")))?;
    }
    Ok(())
}

/// Deletes the item of `reference` if the server made it for `world`. A notice if the delete
/// failed.
async fn delete_made_item(
    passwords: &dyn PasswordStore,
    reference: &mu_core::SecretRef,
    world: &WorldName,
) -> Option<Notice> {
    let deleted = match passwords.owns(reference, world).await {
        Ok(false) => Ok(()),
        Ok(true) => passwords.delete(reference, world).await,
        Err(error) => Err(error),
    };
    deleted.err().map(|error| {
        Notice::whole(
            &world.to_string(),
            &format!(
                "{world}: the file is gone, but the server could not delete the item of {reference}: {error}"
            ),
        )
    })
}

/// Stores `password` for the login `login` of `world`, and gives the reference of the item. A
/// bad password and a server with no store refuse the add.
async fn store_password(
    passwords: &dyn PasswordStore,
    world: &ResolvedWorld,
    login: &NewLogin,
    password: Secret,
) -> Result<mu_core::SecretRef, WriteError> {
    let item = ItemInfo {
        world: world.name.clone(),
        kind: world.types.first().cloned().unwrap_or_default(),
        login: login.name().to_owned(),
        host: world.host.clone(),
        port: world.port,
        tls: world.tls.enabled(),
    };
    passwords
        .store(&item, NewPassword::Given(password))
        .await
        .map_err(|error| match error {
            secrets::WriteError::Bad(_) | secrets::WriteError::NoStore => {
                WriteError::Refused(error.to_string())
            }
            _ => WriteError::Failed(error.to_string()),
        })
}

/// The texts of the notices of `reloaded`, joined.
fn reasons(reloaded: &super::Reloaded) -> String {
    let texts: Vec<&str> = reloaded
        .notices
        .iter()
        .map(|notice| notice.text.as_str())
        .collect();
    texts.join("; ")
}

/// Refuses a write for the world with the id `id` if `name` does not have that id now. The caller
/// found `name` for the id before the write had the lock of the store, and another write can have
/// run since then. Call this under the lock of the store, before the first check and the first
/// change of the write.
pub(super) fn still_named(portal: &Portal, name: &WorldName, id: Ulid) -> Result<(), WriteError> {
    if portal.ids().held(name) == Some(id) {
        Ok(())
    } else {
        Err(WriteError::OtherWorld(name.clone()))
    }
}

/// The error of an add or a remove of `world` whose task failed, such as by a panic. The files can
/// already hold the change, so the text says how to apply it. The line in the log holds the id of
/// a world that `ids` lists.
pub(super) fn task_failed(
    ids: &WorldIds,
    world: &WorldName,
    verb: &str,
    error: &tokio::task::JoinError,
) -> WriteError {
    let id = ids.get(world).map(tracing::field::display);
    tracing::error!(mu.world.name = %world, mu.world.id = id, "the {verb} failed: {error}");
    WriteError::Failed(format!(
        "{world}: the {verb} failed: {error}; the configuration directory can hold the change, and mu config reload applies it"
    ))
}

/// Runs `work` on a thread for blocking work. A panic of `work` is a [`WriteError::Failed`].
pub(super) async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, WriteError> + Send + 'static,
) -> Result<T, WriteError> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| WriteError::Failed(error.to_string()))?
}

/// The checks of an add, and the files that it writes. Besides `snapshot`, it asks the file system
/// whether the character path exists, so a name in another case counts on a file system that
/// ignores case. The snapshot holds no directories, so it also asks the file system whether each
/// directory of the add is a directory or missing. A game file name in another case is not found.
fn plan_add(root: &Path, snapshot: &DirSnapshot, request: &AddWorld) -> Result<Plan, WriteError> {
    let name = &request.name;
    let character = character_path(name);
    let character_dir = format!("characters/{}", name.game());
    for dir in ["games", "characters", character_dir.as_str()] {
        match fs::metadata(root.join(dir)) {
            Ok(found) if !found.is_dir() => {
                return Err(WriteError::Refused(format!("{dir} is not a directory")));
            }
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                return Err(WriteError::Failed(format!("{dir}: {error}")));
            }
            _ => {}
        }
    }
    let there = match fs::symlink_metadata(root.join(&character)) {
        Ok(_) => true,
        Err(error) if error.kind() == io::ErrorKind::NotFound => false,
        Err(error) => return Err(WriteError::Failed(format!("{character}: {error}"))),
    };
    if there || snapshot.get(&character).is_some() {
        return Err(WriteError::Exists(format!(
            "{name}: the world exists: {character} is there"
        )));
    }
    let character = NewFile {
        text: character_text(request.login.as_ref(), &request.settings),
        path: character,
    };
    let game = game_path(name);
    let with_character = |snapshot: &DirSnapshot| {
        snapshot.with_file(&character.path, character.text.clone().into_bytes())
    };
    let new_game = if snapshot.get(&game).is_some() {
        check_game_flags(snapshot, &with_character(snapshot), request, &game)?;
        None
    } else {
        let Some(extends) = request.extends.clone() else {
            let types: Vec<&str> = BUILT_IN_TYPES
                .iter()
                .map(|built_in| built_in.name)
                .collect();
            return Err(WriteError::Refused(format!(
                "{game}: a new game needs --type: a built-in type ({}) or a user type",
                types.join(", ")
            )));
        };
        let fields = NewGame::new(extends, request.host.clone(), request.port, request.tls)
            .map_err(|error| WriteError::Refused(format!("{game}: {error}")))?
            .with_pin(request.pin)
            .with_charset(request.charset);
        Some(NewFile {
            text: fields.text(),
            path: game.clone(),
        })
    };
    let mut full = with_character(snapshot);
    if let Some(file) = &new_game {
        full = full.with_file(&file.path, file.text.clone().into_bytes());
    }
    let type_file = request
        .extends
        .clone()
        .or_else(|| game_extends(snapshot, &game).ok().flatten())
        .map(|extends| format!("types/{extends}.toml"));
    let mut paths = vec![game.as_str(), character.path.as_str()];
    paths.extend(type_file.as_deref());
    let world = resolved(&full, name, &paths)?;
    if request.is_from_device && new_game.is_some() {
        only_character(&full, name)?;
        let bare = character_text(None, &request.settings).into_bytes();
        let bare = full.with_file(&character.path, bare);
        let load = WorldLoad::of(&bare);
        let mut worlds = load.worlds().iter();
        if !worlds.any(|world| world.name == *name && world.login.is_none()) {
            return Err(WriteError::OnlyOnHost(format!(
                "{game}: the type or global.toml sets a login for this new game: add the game on \
                 the host, because this works only on the host of the server"
            )));
        }
    }
    Ok(Plan {
        game: new_game,
        character_dir,
        character,
        world,
    })
}

/// Refuses the new game of `world` for a device if `snapshot` has another entry in the directory of
/// its characters. The device chose the host of the game, and that character could send its
/// secret there.
pub(super) fn only_character(snapshot: &DirSnapshot, world: &WorldName) -> Result<(), WriteError> {
    let dir = Path::new("characters").join(world.game());
    let character = character_path(world);
    let mut entries = snapshot.entries();
    match entries.find(|(path, _)| Path::new(path).starts_with(&dir) && *path != character) {
        None => Ok(()),
        Some((path, _)) => Err(WriteError::OnlyOnHost(format!(
            "{}: {path} is there and belongs to this new game: make the game on the host, because \
             this works only on the host of the server",
            game_path(world)
        ))),
    }
}

/// The world `name` of `snapshot`, or the errors that hold it back: each error of a file in
/// `paths`, of `global.toml`, or that names the world, and else each error.
pub(super) fn resolved(
    snapshot: &DirSnapshot,
    name: &WorldName,
    paths: &[&str],
) -> Result<ResolvedWorld, WriteError> {
    let load = WorldLoad::of(snapshot);
    if let Some(world) = load.worlds().iter().find(|world| world.name == *name) {
        return Ok(world.clone());
    }
    let shown = name.to_string();
    let errors: Vec<String> = load.errors().iter().map(ToString::to_string).collect();
    let near: Vec<&String> = load
        .errors()
        .iter()
        .zip(&errors)
        .filter(|(error, text)| {
            paths.contains(&error.path()) || error.path() == "global.toml" || names(text, &shown)
        })
        .map(|(_, text)| text)
        .collect();
    let reasons: Vec<&String> = if near.is_empty() {
        errors.iter().collect()
    } else {
        near
    };
    let reasons: Vec<&str> = reasons.iter().map(|text| text.as_str()).collect();
    Err(WriteError::Refused(if reasons.is_empty() {
        format!("{name}: the world does not resolve")
    } else {
        reasons.join("; ")
    }))
}

/// Whether `text` holds the world name `shown` as a whole name, and not as a part of a longer name.
fn names(text: &str, shown: &str) -> bool {
    let part = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '/';
    text.match_indices(shown).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + shown.len()..].chars().next();
        !before.is_some_and(part) && !after.is_some_and(part)
    })
}

/// Refuses a game flag that differs from the value that the world gets from its layers without
/// the flag. `extends` compares with the `extends` of the game file.
fn check_game_flags(
    snapshot: &DirSnapshot,
    with_character: &DirSnapshot,
    request: &AddWorld,
    game: &str,
) -> Result<(), WriteError> {
    let current = game_extends(snapshot, game);
    let type_file = current
        .as_ref()
        .ok()
        .and_then(Option::as_ref)
        .map(|extends| format!("types/{extends}.toml"));
    let mut paths = vec![game];
    paths.extend(type_file.as_deref());
    let world = resolved(with_character, &request.name, &paths)?;
    let differs = |field: &str, old: &dyn std::fmt::Display, new: &dyn std::fmt::Display| {
        WriteError::Refused(format!(
            "{game}: {field} is {old}, not {new}: edit the game file to change it"
        ))
    };
    if let Some(host) = &request.host
        && *host != world.host
    {
        return Err(differs(
            "host",
            &format!("{:?}", world.host),
            &format!("{host:?}"),
        ));
    }
    if let Some(port) = request.port
        && port != world.port
    {
        return Err(differs("port", &world.port, &port));
    }
    if let Some(tls) = request.tls
        && tls != world.tls.enabled()
    {
        return Err(differs("tls.enabled", &world.tls.enabled(), &tls));
    }
    if let Some(pin) = request.pin
        && Some(pin) != world.tls.pin()
    {
        let old = world
            .tls
            .pin()
            .map_or_else(|| "not set".to_owned(), |pin| pin.to_string());
        return Err(differs("tls.pin", &old, &pin));
    }
    if let Some(charset) = request.charset
        && charset != world.charset
    {
        return Err(differs("charset", &world.charset.name(), &charset.name()));
    }
    if let Some(extends) = &request.extends {
        let current = current?;
        if current.as_deref() != Some(extends.as_str()) {
            let old = current.map_or_else(|| "not set".to_owned(), |name| format!("{name:?}"));
            return Err(differs("extends", &old, &format!("{extends:?}")));
        }
    }
    Ok(())
}

/// The `extends` of the game file `game` of `snapshot`, or the reason that it cannot be read.
fn game_extends(snapshot: &DirSnapshot, game: &str) -> Result<Option<String>, WriteError> {
    let refused = |reason: &dyn std::fmt::Display| WriteError::Refused(format!("{game}: {reason}"));
    match snapshot.get(game).map(|entry| entry.text()) {
        Some(Ok(text)) => {
            let doc = text
                .parse::<toml_edit::DocumentMut>()
                .map_err(|error| refused(&error.message()))?;
            doc.get("extends")
                .map(|item| {
                    item.as_str()
                        .map(str::to_owned)
                        .ok_or_else(|| refused(&"extends is no string"))
                })
                .transpose()
        }
        Some(Err(reason)) => Err(refused(&reason)),
        None => Ok(None),
    }
}

/// Makes the directories of `plan` and writes its files as new files, so the add never replaces a
/// file. The checks of [`plan_add`] ran before, so each error here is a [`WriteError::Failed`]. If
/// a step after the game file fails, such as the character directory or the character file, it
/// deletes the game file that it wrote, and a failed delete joins the error. A directory that it
/// made stays.
fn write_plan(root: &Path, plan: Plan) -> Result<Vec<String>, WriteError> {
    let dir_failed = |error: write::DirError| match error {
        write::DirError::NotADirectory(text) | write::DirError::Failed(text) => {
            WriteError::Failed(text)
        }
    };
    let Plan {
        game,
        character_dir,
        character,
        world: _,
    } = plan;
    let mut written = Vec::new();
    write::ensure_dir(root, &root.display().to_string()).map_err(dir_failed)?;
    if let Some(game) = &game {
        write::ensure_dir(&root.join("games"), "games").map_err(dir_failed)?;
        write::write_new(&root.join(&game.path), &game.path, &game.text)
            .map_err(WriteError::Failed)?;
        written.push(game.path.clone());
    }
    let done = write::ensure_dir(&root.join(&character_dir), &character_dir)
        .map_err(|error| match dir_failed(error) {
            WriteError::Failed(text) | WriteError::Refused(text) => {
                WriteError::Failed(format!("{}: {text}", character.path))
            }
            other @ (WriteError::Exists(_)
            | WriteError::OnlyOnHost(_)
            | WriteError::Conflict(_)
            | WriteError::OtherWorld(_)
            | WriteError::UnknownDevice
            | WriteError::UnknownSurface
            | WriteError::State(_)) => other,
        })
        .and_then(|()| {
            write::write_new(
                &root.join(&character.path),
                &character.path,
                &character.text,
            )
            .map_err(WriteError::Failed)
        });
    if let Err(error) = done {
        if let Some(game) = &game
            && let Err(undo) = fs::remove_file(root.join(&game.path))
        {
            let path = &game.path;
            tracing::error!("an add left {path}: {undo}");
            return Err(WriteError::Failed(format!(
                "{error}; {path} stays, because its delete failed: {undo}"
            )));
        }
        return Err(error);
    }
    written.push(character.path);
    Ok(written)
}
