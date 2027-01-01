//! The rename of a world. It checks the request before its first write, runs its steps in
//! order, and undoes each finished step when a later step fails. The rename of the journal is
//! the last step that can fail with an undo.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, PoisonError};

use mu_config::layout::{BlockKind, Layout};
use mu_core::secret::SecretRef;
use mu_core::tls::Fingerprint;
use mu_core::world::{
    DirSnapshot, SCRIPTS_DIR, SnapEntry, character_path, character_scripts_path, game_path,
};
use mu_core::{
    Portal, PortalError, ResolvedWorld, Secret, Seq, Ulid, WorldName, WorldState, load_password,
};

use super::device::is_of_nobody;
use super::edit::FileEdit;
use super::worlds::{blocking, only_character, resolved, still_named, task_failed};
use super::{
    EditDone, FileVersion, LAYOUTS_DIR, LayoutStep, Notice, SURFACES_DIR, Served, Store,
    WorldChange, WorldEdit, WorldNotices, WriteError, keep_step, layer_dirs, layer_rule,
    layout_file, layout_state, settled, with_note,
};
use crate::devices::surface::Existing;
use crate::host::WorldRecipe;
use crate::migrate;
use crate::secrets::{self, ItemInfo, NewPassword, PasswordStore as _, SecretRouter};
use crate::write;

/// The table of a client layer that holds one layout for each world or game.
const WORLD_LAYOUTS: &str = "world-layouts";

/// What a rename did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldRenamed {
    /// The game file that the rename wrote for a new game, relative to the configuration
    /// directory.
    pub written: Vec<String>,
    /// The id of the world, which it keeps under its new name, or none when the journal cannot
    /// give it. The rename reads the id while it holds the lock of the store.
    pub id: Option<Ulid>,
    /// One notice for each last step that failed after the journal took the new name: the delete
    /// of the old character file, the apply of the world, the read of the directory and the
    /// delete of the old item. The rename stays.
    pub failures: Vec<Notice>,
    /// One notice for each output that a line of a layout file places, and that showed the world
    /// under its old name and does not show it under the new one.
    pub unmatched: Vec<Notice>,
}

/// A file that the rename writes: its path, relative to the configuration directory, and its
/// text.
struct NewFile {
    path: String,
    text: String,
}

/// A directory that the rename moves or copies. Both paths are relative to the configuration
/// directory.
#[derive(Clone)]
struct Dirs {
    from: String,
    to: String,
}

/// What a rename changes in the files under `clients/`.
#[derive(Default)]
struct ClientEdits {
    /// The edit of each client layer with a key binding that names the old name, or with a layout
    /// entry of the old name or of the new name, and of
    /// each layout file with a list that holds the old name. Each path has at most one edit.
    files: Vec<FileEdit>,
    /// The notices of [`WorldRenamed::unmatched`].
    unmatched: Vec<Notice>,
}

/// What a rename writes, after its checks.
struct Plan {
    /// The character file of the old name.
    old_character: String,
    /// The character file of the new name, with the text of the old file.
    character: NewFile,
    /// The directory of the new character file.
    character_dir: String,
    /// The game file of a new game.
    game: Option<NewFile>,
    /// The scripts of the old game, for a new game.
    game_scripts: Option<Dirs>,
    /// The scripts of the character.
    scripts: Option<Dirs>,
    /// The changes of the files under `clients/`.
    clients: ClientEdits,
    /// The secret reference of the character file.
    secret: Option<SecretRef>,
    /// The world of the new name, as the files resolve it after the rename.
    world: ResolvedWorld,
}

/// The item of a password that the server made for the old name, and its password.
struct MadeItem {
    reference: SecretRef,
    password: Secret,
    login: String,
}

/// A step of a rename that can fail with an undo.
#[derive(Clone, Copy, Debug)]
enum Step {
    Item,
    Game,
    Character,
    Scripts,
    Clients,
    Journal,
}

impl Step {
    /// What the step does, after the words `the step that`.
    fn does(self) -> &'static str {
        match self {
            Self::Item => "stores the new item of the password",
            Self::Game => "copies the game",
            Self::Character => "writes the character file",
            Self::Scripts => "moves the scripts",
            Self::Clients => "writes the new name into the client files",
            Self::Journal => "gives the journal the new name",
        }
    }
}

/// A step that failed, and the reason.
type Stopped = (Step, String);

/// The undo of one finished step.
enum Undo {
    /// Add the world again, with no connect.
    World(Box<ResolvedWorld>),
    /// Delete the new item.
    Item(SecretRef),
    /// Delete the new file.
    File(String),
    /// Delete the directory that the rename made, if it is empty.
    Dir(String),
    /// Delete the copy of a directory.
    Copy(String),
    /// Move the directory back.
    Moved(Dirs),
    /// Write the old text of a file again.
    Edit(FileEdit),
}

/// The refusal of a world that is not disconnected.
fn busy(old: &WorldName) -> WriteError {
    WriteError::Refused(format!(
        "{old}: the world is not disconnected: disconnect it first"
    ))
}

/// The refusal of a rename whose world `old` connected after the checks. `back` is the add that
/// takes it back into the engine. The error says if the world stays out, or if it is back and the
/// server could not connect it.
fn kept(old: &WorldName, back: EditDone) -> WriteError {
    let Some(failure) = back.failure else {
        return busy(old);
    };
    let text = failure.text;
    WriteError::Failed(if back.not_added {
        format!(
            "{old}: the world connected during the rename, and the server could not take it back: \
             {text}, so the world stays out of the server until the next mu config reload"
        )
    } else {
        format!(
            "{old}: the world connected during the rename, so it keeps its name, and the server \
             could not connect it again: {text}"
        )
    })
}

impl Store {
    /// Gives the world `old` the name `new`. The rename is for the world with the id `id`, which
    /// the caller found under `old`. It moves the character file, the scripts of the
    /// character and each layout entry of the world, and writes the new name into the key
    /// bindings that name the world and into the lists of worlds of the layout files. The journal gives the history of the world the new name. An
    /// item of the password that the server made moves to a new item in the store of `secrets`. A
    /// new game gets a copy of the game file and of the scripts of the old game. The world then
    /// enters `portal` as an added world does. `is_from_device` says that the caller is on another
    /// machine.
    ///
    /// `renamed` runs after the journal took the new name and before the world enters `portal`. So
    /// what it moves is there before the first event of the world with the new name.
    ///
    /// The lock, the writes and the apply run in a task of their own, as [`Store::apply`] does.
    ///
    /// # Errors
    ///
    /// A [`WriteError::OtherWorld`] if `old` does not have the id `id` when the rename has the
    /// lock of the store. Then nothing changes.
    /// A [`WriteError::Refused`] for a request that a check refuses, and a
    /// [`WriteError::OnlyOnHost`] for one from a device that only the host can make. Then nothing
    /// is written.
    /// A [`WriteError::Failed`] for a step that failed. The rename then undoes each step
    /// before it, and the error names the step and each path or reference that the undo left. It
    /// also says if the undo could not add the world again. The next reload then adds it.
    /// A step that fails after the journal took the new name is a notice in
    /// [`WorldRenamed::failures`], and the rename stays.
    pub async fn rename_world(
        self: &Arc<Self>,
        portal: Portal,
        recipe: Arc<WorldRecipe>,
        secrets: Arc<SecretRouter>,
        (id, old, new): (Ulid, WorldName, WorldName),
        is_from_device: bool,
        renamed: impl FnOnce() + Send + 'static,
    ) -> Result<WorldRenamed, WriteError> {
        let store = Arc::clone(self);
        let shown = old.clone();
        let ids = Arc::clone(portal.ids());
        tokio::spawn(async move {
            let mut applied = store.reload.lock().await;
            // One change of many worlds resets each client one time.
            let _versions = portal.journal().stream_versions().hold();
            still_named(&portal, &old, id)?;
            let rename = Rename {
                store: &store,
                portal: &portal,
                recipe: &recipe,
                secrets: &secrets,
                old: &old,
                new: &new,
                is_from_device,
            };
            let (root, world, up) = rename.engine_checks(&applied)?;
            let plan = rename.plan(&root, world.clone(), up).await?;
            let item = rename.made_item(&plan).await?;
            if let Err(error) = rename.retire(&world).await {
                if portal.state(&old).is_err() {
                    // The next reload finds the world as new, and adds it again.
                    applied.remove(&old);
                }
                // The log holds a failure of the journal.
                settled(&portal).await;
                return Err(error);
            }
            let mut undo = vec![Undo::World(Box::new(world))];
            let old_item = match rename.steps(&root, &plan, item, &mut undo).await {
                Ok(old_item) => old_item,
                Err((step, reason)) => {
                    let left = rename.undo(&root, undo).await;
                    if portal.state(&old).is_err() {
                        // The next reload finds the world as new, and adds it again.
                        applied.remove(&old);
                    }
                    // The log holds a failure of the journal.
                    settled(&portal).await;
                    return Err(stopped(&old, step, &reason, &left));
                }
            };
            renamed();
            applied.remove(&old);
            store
                .leaving
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .remove(&old);
            store.keep_edits(&plan.clients.files);
            let mut failures = rename.finish(&root, &mut applied, &plan, old_item).await;
            failures.extend(settled(&portal).await);
            // The journal holds the id under the new name, and no other rename runs now.
            let id = portal.ids().held(&new);
            Ok(WorldRenamed {
                written: plan.game.into_iter().map(|game| game.path).collect(),
                id,
                failures,
                unmatched: plan.clients.unmatched,
            })
        })
        .await
        .map_err(|error| task_failed(&ids, &shown, "rename", &error))?
    }

    /// Keeps a step with no rename of a block for each layout file of `edits`, so that the steps
    /// of the layout have no gap. The caller holds the lock of the reloads. It calls this after the
    /// journal took the new name, because a rename that fails keeps no step, and before the read of
    /// the directory, which gives the steps to the clients.
    fn keep_edits(&self, edits: &[FileEdit]) {
        for edit in edits {
            let Some(name) = layout_file(&edit.path) else {
                continue;
            };
            let step = LayoutStep {
                started_from: name.to_owned(),
                before: Some(FileVersion::of(edit.old.as_bytes())),
                after: FileVersion::of(edit.new.as_bytes()),
                renames: Vec::new(),
            };
            keep_step(&self.layout_steps, name, step);
        }
    }
}

/// The error of a rename of `old` that stopped at `step` for `reason`, after an undo that
/// left `left`.
fn stopped(old: &WorldName, step: Step, reason: &str, left: &[String]) -> WriteError {
    let mut text = format!(
        "{old}: the rename failed at the step that {}: {reason}",
        step.does()
    );
    if left.is_empty() {
        text.push_str("; the server undid each step before it");
    } else {
        text.push_str("; the undo left ");
        text.push_str(&left.join("; "));
    }
    WriteError::Failed(text)
}

/// One rename, with what each of its parts needs.
struct Rename<'a> {
    store: &'a Store,
    portal: &'a Portal,
    recipe: &'a WorldRecipe,
    secrets: &'a Arc<SecretRouter>,
    old: &'a WorldName,
    new: &'a WorldName,
    is_from_device: bool,
}

impl Rename<'_> {
    /// The checks that ask the engine and the applied set. It gives the root of the
    /// configuration directory, the applied world of the old name, and whether that world is
    /// not disconnected.
    fn engine_checks(
        &self,
        applied: &BTreeMap<WorldName, ResolvedWorld>,
    ) -> Result<(PathBuf, ResolvedWorld, bool), WriteError> {
        let (old, new) = (self.old, self.new);
        let root = self.store.root.clone().ok_or_else(|| {
            WriteError::Refused("the server has no configuration directory".to_owned())
        })?;
        let up = |name: &WorldName| {
            self.portal
                .state(name)
                .is_ok_and(|status| status.borrow().state != WorldState::Disconnected)
        };
        let leaves = self
            .store
            .leaving
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .contains_key(old);
        if leaves && up(old) {
            return Err(busy(old));
        }
        if self.store.fake_worlds.contains(old) {
            return Err(WriteError::Refused(format!(
                "{old}: a fake world has this name, so the server does not rename it"
            )));
        }
        let world = applied.get(old).cloned().ok_or_else(|| {
            WriteError::Refused(format!("{old}: no configured world has this name"))
        })?;
        if new == old {
            return Err(WriteError::Refused(format!(
                "{new}: the world has this name already"
            )));
        }
        let taken = self.portal.state(new).is_ok()
            || applied.contains_key(new)
            || self.store.fake_worlds.contains(new);
        if taken {
            return Err(WriteError::Refused(format!("{new}: the world exists")));
        }
        Ok((root, world, up(old)))
    }

    /// The checks of the files and of the journal, and what the rename writes.
    async fn plan(&self, root: &Path, world: ResolvedWorld, up: bool) -> Result<Plan, WriteError> {
        let (checked, new) = (root.to_owned(), self.new.clone());
        let (is_from_device, steps) = (self.is_from_device, self.store.steps);
        let names = (self.store.names_of)();
        let plan = blocking(move || {
            let snapshot = DirSnapshot::take(&checked)
                .map_err(|error| WriteError::Failed(error.to_string()))?;
            let names = names.as_ref();
            let plan = plan_rename(&checked, &snapshot, steps, names, &world, &new, up)?;
            if is_from_device && plan.game.is_some() {
                only_character(&snapshot, &new)?;
            }
            Ok(plan)
        })
        .await?;
        let journal = Arc::clone(self.portal.journal());
        let new = self.new.clone();
        blocking(move || match journal.read_world(&new, Seq(1), 1) {
            Ok(events) if events.is_empty() => Ok(()),
            Ok(_) => Err(WriteError::Refused(format!(
                "{new}: the journal holds the history of an earlier world with this name, so \
                 no world can take the name"
            ))),
            Err(error) => Err(WriteError::Failed(format!(
                "the journal could not read the events of {new}: {error}"
            ))),
        })
        .await?;
        Ok(plan)
    }

    /// The item of the password of the old name, if the server made it. The check reads the
    /// password, so a store that cannot give it refuses the rename before the first write.
    async fn made_item(&self, plan: &Plan) -> Result<Option<MadeItem>, WriteError> {
        let (Some(reference), Some(login)) = (&plan.secret, &plan.world.login) else {
            return Ok(None);
        };
        let named = |error: &dyn std::fmt::Display| {
            let text = error.to_string();
            WriteError::Refused(if text.contains(&reference.to_string()) {
                text
            } else {
                format!("{reference}: {text}")
            })
        };
        if !self
            .secrets
            .owns(reference, self.old)
            .await
            .map_err(|error| named(&error))?
        {
            return Ok(None);
        }
        if self.secrets.store_kind().is_none() {
            return Err(WriteError::Refused(
                secrets::WriteError::NoStore.to_string(),
            ));
        }
        let password = load_password(self.secrets.as_ref(), reference)
            .await
            .map_err(|error| named(&error))?;
        Ok(Some(MadeItem {
            reference: reference.clone(),
            password,
            login: login.name().to_owned(),
        }))
    }

    /// Takes the world out of the engine, so no client connects it during the rename. A world
    /// that connected after the checks stays, and the rename is refused. If the server cannot take
    /// it back, the error says so.
    async fn retire(&self, world: &ResolvedWorld) -> Result<(), WriteError> {
        let done = WorldEdit::Remove(self.old.clone())
            .apply(self.portal, self.recipe, self.store)
            .await;
        match done.change {
            Some(WorldChange::Removed) => Ok(()),
            Some(_) => {
                let back = WorldEdit::Add(world.clone())
                    .apply(self.portal, self.recipe, self.store)
                    .await;
                Err(kept(self.old, back))
            }
            None => Err(WriteError::Failed(format!(
                "{}: the engine could not take the world out: {}",
                self.old,
                done.failure.map_or_default(|notice| notice.text)
            ))),
        }
    }

    /// The steps that write, up to the rename in the journal. Each finished step adds its
    /// undo to `undo`. It gives the reference of the old item, which the last step deletes.
    async fn steps(
        &self,
        root: &Path,
        plan: &Plan,
        item: Option<MadeItem>,
        undo: &mut Vec<Undo>,
    ) -> Result<Option<SecretRef>, Stopped> {
        let mut text = plan.character.text.clone();
        let mut old_item = None;
        if let Some(item) = item {
            let reference = self.store_item(plan, &item).await?;
            undo.push(Undo::Item(reference.clone()));
            text = write::with_secret(&text, &reference.to_string())
                .map_err(|error| (Step::Item, format!("{}: {error}", plan.character.path)))?;
            old_item = Some(item.reference);
        }
        if let Some(game) = &plan.game {
            let (target, path, text) =
                (root.join(&game.path), game.path.clone(), game.text.clone());
            let games = root.join("games");
            on_disk(Step::Game, move || {
                write::ensure_dir(&games, "games").map_err(dir_text)?;
                write::write_new(&target, &path, &text)
            })
            .await?;
            undo.push(Undo::File(game.path.clone()));
        }
        if let Some(dirs) = &plan.game_scripts {
            let (from, to, shown) = (root.join(&dirs.from), root.join(&dirs.to), dirs.to.clone());
            let (made, named) = (to.clone(), shown.clone());
            on_disk(Step::Game, move || {
                fs::create_dir(&made).map_err(|error| format!("{named}: {error}"))
            })
            .await?;
            // The undo removes the whole directory, so it is on the list only after the rename
            // made the directory. A copy that fails can leave a part of it, so the undo is
            // there before the copy.
            undo.push(Undo::Copy(dirs.to.clone()));
            on_disk(Step::Game, move || {
                copy_into(&from, &to).map_err(|error| format!("{shown}: {error}"))
            })
            .await?;
        }
        if new_dir(root, Step::Character, &plan.character_dir).await? {
            undo.push(Undo::Dir(plan.character_dir.clone()));
        }
        let (target, path) = (root.join(&plan.character.path), plan.character.path.clone());
        on_disk(Step::Character, move || {
            write::write_new(&target, &path, &text)
        })
        .await?;
        undo.push(Undo::File(plan.character.path.clone()));
        if let Some(dirs) = &plan.scripts {
            let parent = format!("{SCRIPTS_DIR}/characters/{}", self.new.game());
            if new_dir(root, Step::Scripts, &parent).await? {
                undo.push(Undo::Dir(parent));
            }
            let (from, to, shown) = (root.join(&dirs.from), root.join(&dirs.to), dirs.to.clone());
            on_disk(Step::Scripts, move || {
                fs::rename(&from, &to).map_err(|error| format!("{shown}: {error}"))
            })
            .await?;
            undo.push(Undo::Moved(dirs.clone()));
        }
        for edit in &plan.clients.files {
            let (root, planned) = (root.to_owned(), edit.clone());
            if on_disk(Step::Clients, move || planned.write(&root)).await? {
                undo.push(Undo::Edit(edit.clone()));
            }
        }
        let ids = Arc::clone(self.portal.ids());
        let (old, new) = (self.old.clone(), self.new.clone());
        on_disk(Step::Journal, move || {
            ids.rename(&old, &new).map_err(|error| {
                let cause = std::error::Error::source(&error);
                cause.map_or_else(|| error.to_string(), |cause| format!("{error}: {cause}"))
            })
        })
        .await?;
        Ok(old_item)
    }

    /// Stores the password of `item` in a new item for the new name, and gives its reference.
    async fn store_item(&self, plan: &Plan, item: &MadeItem) -> Result<SecretRef, Stopped> {
        let world = &plan.world;
        let info = ItemInfo {
            world: world.name.clone(),
            kind: world.types.first().cloned().unwrap_or_default(),
            login: item.login.clone(),
            host: world.host.clone(),
            port: world.port,
            tls: world.tls.enabled(),
        };
        self.secrets
            .store(&info, NewPassword::Given(item.password.clone()))
            .await
            .map_err(|error| (Step::Item, error.to_string()))
    }

    /// Runs `undo` in the reverse order. It gives the reason of each undo that failed, which
    /// names the path, the reference or the world that the rename left.
    async fn undo(&self, root: &Path, undo: Vec<Undo>) -> Vec<String> {
        let mut left = Vec::new();
        for step in undo.into_iter().rev() {
            let done = match step {
                Undo::World(world) => self.add_again(*world).await.map_err(|reason| {
                    format!(
                        "the world {} out of the server until the next mu config reload: {reason}",
                        self.old
                    )
                }),
                Undo::Item(reference) => self
                    .secrets
                    .delete(&reference, self.new)
                    .await
                    .map_err(|error| format!("the item of {reference}: {error}")),
                Undo::File(path) => {
                    let target = root.join(&path);
                    undone(move || fs::remove_file(target), path).await
                }
                Undo::Dir(path) => {
                    let target = root.join(&path);
                    undone(
                        move || match fs::remove_dir(target) {
                            // Another writer put a file in the directory, so it stays.
                            Err(error)
                                if !matches!(
                                    error.kind(),
                                    io::ErrorKind::NotFound | io::ErrorKind::DirectoryNotEmpty
                                ) =>
                            {
                                Err(error)
                            }
                            _ => Ok(()),
                        },
                        path,
                    )
                    .await
                }
                Undo::Copy(path) => {
                    let target = root.join(&path);
                    undone(
                        move || match fs::remove_dir_all(target) {
                            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
                            _ => Ok(()),
                        },
                        path,
                    )
                    .await
                }
                Undo::Moved(dirs) => {
                    let (from, to) = (root.join(&dirs.from), root.join(&dirs.to));
                    undone(move || fs::rename(to, from), dirs.to).await
                }
                Undo::Edit(edit) => {
                    let root = root.to_owned();
                    tokio::task::spawn_blocking(move || edit.undo(&root))
                        .await
                        .unwrap_or_else(|error| Err(error.to_string()))
                }
            };
            if let Err(reason) = done {
                tracing::error!(mu.world.name = %self.old, "the undo of a rename failed: {reason}");
                left.push(reason);
            }
        }
        left
    }

    /// Adds `world` to the engine again after a rename that stopped. The add connects
    /// nothing, also for a world with `autoconnect`. It gives the reason of an add that failed.
    async fn add_again(&self, world: ResolvedWorld) -> Result<(), String> {
        let quiet = ResolvedWorld {
            autoconnect: false,
            ..world.clone()
        };
        let id = self
            .portal
            .ids()
            .cell(&world.name)
            .map_err(|error| PortalError::Journal(error.cause()).to_string())?;
        let (setup, hooks, _) = self.store.setup_added(self.recipe, quiet, id);
        self.portal
            .add(setup)
            .await
            .map_err(|error| error.to_string())?;
        self.store
            .served()
            .insert(world.name.clone(), Served::new(world.clone(), hooks));
        // The world gets its own settings again. A listed world does not connect here.
        let _ = self
            .portal
            .replace(self.store.setup_served(self.recipe, world));
        Ok(())
    }

    /// The last steps, after the journal took the new name: the delete of the old character
    /// file, the apply of the new world and the delete of the old item. It gives one notice
    /// for each step that failed.
    async fn finish(
        &self,
        root: &Path,
        applied: &mut BTreeMap<WorldName, ResolvedWorld>,
        plan: &Plan,
        old_item: Option<SecretRef>,
    ) -> Vec<Notice> {
        let (old, new) = (self.old, self.new);
        let mut failures = Vec::new();
        let path = plan.old_character.clone();
        let target = root.join(&path);
        if let Err(reason) = undone(move || fs::remove_file(target), path).await {
            failures.push(Notice::whole(
                &new.to_string(),
                &format!(
                    "{new}: the rename is done, but the server could not delete the old \
                     character file: {reason}; delete it, or mu config reload adds {old} again"
                ),
            ));
        }
        let kept = WorldNotices::KeepBut(&plan.old_character);
        let (_, notices) = self
            .store
            .apply_added(applied, self.portal, self.recipe, new, kept)
            .await;
        failures.extend(notices);
        if let Some(reference) = old_item
            && let Err(error) = self.secrets.delete(&reference, old).await
        {
            failures.push(Notice::whole(
                &new.to_string(),
                &format!(
                    "{new}: the rename is done, but the server could not delete the old item of \
                     {reference}: {error}"
                ),
            ));
        }
        failures
    }
}

/// The text of the error of a directory that is not there for a write.
fn dir_text(error: write::DirError) -> String {
    match error {
        write::DirError::NotADirectory(text) | write::DirError::Failed(text) => text,
    }
}

/// Runs the file work of `step` on a thread for blocking work.
async fn on_disk<T: Send + 'static>(
    step: Step,
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, Stopped> {
    tokio::task::spawn_blocking(work)
        .await
        .unwrap_or_else(|error| Err(error.to_string()))
        .map_err(|reason| (step, reason))
}

/// Makes the directory `shown` under `root` for `step`, if it is not there. It says whether it
/// made the directory.
async fn new_dir(root: &Path, step: Step, shown: &str) -> Result<bool, Stopped> {
    let (dir, shown) = (root.join(shown), shown.to_owned());
    on_disk(step, move || {
        let made = !dir.exists();
        write::ensure_dir(&dir, &shown)
            .map_err(dir_text)
            .map(|()| made)
    })
    .await
}

/// Runs `work` on a thread for blocking work. The reason of a failure names `shown`.
async fn undone(
    work: impl FnOnce() -> io::Result<()> + Send + 'static,
    shown: String,
) -> Result<(), String> {
    match tokio::task::spawn_blocking(work).await {
        Ok(Ok(())) => Ok(()),
        Ok(Err(error)) => Err(format!("{shown}: {error}")),
        Err(error) => Err(format!("{shown}: {error}")),
    }
}

/// Copies each file and each directory of the directory `from` into the directory `to`.
fn copy_into(from: &Path, to: &Path) -> io::Result<()> {
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            fs::create_dir(&target)?;
            copy_into(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

/// Whether something is at `path` under `root`. A symbolic link there is refused, because the
/// rename moves or copies what is at the path.
fn moves(root: &Path, path: &str) -> Result<bool, WriteError> {
    match fs::symlink_metadata(root.join(path)) {
        Ok(found) if found.file_type().is_symlink() => Err(WriteError::Refused(format!(
            "{path} is a symbolic link, so the server does not move it"
        ))),
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(WriteError::Failed(format!("{path}: {error}"))),
    }
}

/// Refuses a `path` under `root` that holds something, because the rename writes there. The
/// lookup asks the file system, so a name in another case counts on a file system that ignores
/// case.
fn free(root: &Path, path: &str) -> Result<(), WriteError> {
    match fs::symlink_metadata(root.join(path)) {
        Ok(_) => Err(WriteError::Refused(format!(
            "{path}: something is at the path"
        ))),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(WriteError::Failed(format!("{path}: {error}"))),
    }
}

/// The directory of the scripts of the game of `world`, relative to the configuration directory.
fn game_scripts_path(world: &WorldName) -> String {
    format!("{SCRIPTS_DIR}/games/{}", world.game())
}

/// The paths that a rename moves and copies, after the checks of the links and of the paths
/// that it writes.
struct Places {
    game: Option<NewFile>,
    game_scripts: Option<Dirs>,
    scripts: Option<Dirs>,
    /// Whether the new name has another game, which has a game file.
    joins_game: bool,
}

/// Checks each path that the rename of `old` to `new` moves, copies or writes, and gives them.
fn places(
    root: &Path,
    snapshot: &DirSnapshot,
    old: &WorldName,
    new: &WorldName,
) -> Result<Places, WriteError> {
    let other_game = old.game() != new.game();
    let new_game = other_game && snapshot.get(&game_path(new)).is_none();
    let scripts = Dirs {
        from: character_scripts_path(old),
        to: character_scripts_path(new),
    };
    let game_scripts = Dirs {
        from: game_scripts_path(old),
        to: game_scripts_path(new),
    };
    moves(root, &character_path(old))?;
    let has_scripts = moves(root, &scripts.from)?;
    let (has_game, has_game_scripts) = if new_game {
        (
            moves(root, &game_path(old))?,
            moves(root, &game_scripts.from)?,
        )
    } else {
        (false, false)
    };
    free(root, &scripts.to)?;
    if new_game {
        free(root, &game_path(new))?;
        free(root, &game_scripts.to)?;
    }
    let character_dir = format!("characters/{}", new.game());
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
    let game = if has_game {
        let path = game_path(old);
        let text = snapshot
            .get(&path)
            .map(|entry| entry.text())
            .transpose()
            .map_err(|reason| WriteError::Refused(format!("{path}: {reason}")))?;
        text.map(|text| NewFile {
            path: game_path(new),
            text: text.to_owned(),
        })
    } else {
        None
    };
    Ok(Places {
        game,
        game_scripts: has_game_scripts.then_some(game_scripts),
        scripts: has_scripts.then_some(scripts),
        joins_game: other_game && !new_game,
    })
}

/// Refuses a world `new` that connects to another place than `old`: its game file gives
/// another host, another port or another TLS value.
fn same_connection(game: &str, old: &ResolvedWorld, new: &ResolvedWorld) -> Result<(), WriteError> {
    let differs = |field: &str, theirs: &dyn std::fmt::Display, ours: &dyn std::fmt::Display| {
        WriteError::Refused(format!(
            "{game}: {field} is {theirs}, and {} has {ours}: a rename keeps the connection of \
             the world",
            old.name
        ))
    };
    if new.host != old.host {
        return Err(differs(
            "host",
            &format!("{:?}", new.host),
            &format!("{:?}", old.host),
        ));
    }
    if new.port != old.port {
        return Err(differs("port", &new.port, &old.port));
    }
    if new.tls.enabled() != old.tls.enabled() {
        return Err(differs(
            "tls.enabled",
            &new.tls.enabled(),
            &old.tls.enabled(),
        ));
    }
    if new.tls.pin() != old.tls.pin() {
        let shown = |pin: Option<Fingerprint>| {
            pin.map_or_else(|| "not set".to_owned(), |pin| pin.to_string())
        };
        return Err(differs(
            "tls.pin",
            &shown(new.tls.pin()),
            &shown(old.tls.pin()),
        ));
    }
    Ok(())
}

/// What the rename of `old` to `new` changes in the files under `clients/` of `snapshot`: the
/// key of each layout entry of a client layer, each key binding that names the world, and each list
/// `worlds` of a layout file. In a layer, the layout entry of `old` replaces an entry of `new`.
///
/// It refuses a layer file that does not read as TOML, a layout file that does not load, and a
/// directory of the layers or of the layout files that the server cannot read. `steps` are the
/// steps of the migration, whose old forms the refusal of a layout file names. It skips each
/// settings file with an id that no device or no surface of `names` has. Without `names`, the server
/// cannot read its device file, and it skips no file.
fn client_edits(
    snapshot: &DirSnapshot,
    steps: &[migrate::Step],
    names: Option<&Existing>,
    old: &WorldName,
    new: &WorldName,
) -> Result<ClientEdits, WriteError> {
    let mut edits = ClientEdits::default();
    for (path, entry) in snapshot.clients() {
        if names.is_some_and(|names| is_of_nobody(path, names)) {
            continue;
        }
        let refused = |reason: String| WriteError::Refused(format!("{path}: {reason}"));
        let edited = if let Some(name) = layout_file(path) {
            let layout = layout_state(path, name, entry)
                .map_err(|bad| WriteError::Refused(with_note(steps, snapshot, bad).text))?;
            edits.unmatched.extend(unmatched(path, &layout, old, new));
            let text = entry.text().map_err(refused)?;
            write::rename_in_worlds(text, old.as_str(), new.as_str())
        } else if layer_rule(path).is_ok() {
            let text = entry.text().map_err(refused)?;
            renamed_layer(text, old.as_str(), new.as_str())
        } else if let SnapEntry::Error { text, .. } = entry
            && (layer_dirs().chain([LAYOUTS_DIR]).any(|dir| dir == path)
                || path
                    .rsplit_once('/')
                    .is_some_and(|(dir, _)| dir == SURFACES_DIR))
        {
            Err(text.clone())
        } else {
            continue;
        };
        if let Some(new) = edited.map_err(refused)? {
            edits.files.push(FileEdit {
                path: path.to_owned(),
                old: entry.text().map_err(refused)?.to_owned(),
                new,
            });
        }
    }
    Ok(edits)
}

/// The text of the client layer `text` after the rename of `old` to `new`: the key of its layout
/// entry, and each key binding that names the world. None when neither changes.
fn renamed_layer(text: &str, old: &str, new: &str) -> Result<Option<String>, String> {
    let moved = write::move_key(text, WORLD_LAYOUTS, old, new)?;
    let bound = write::rename_in_keys(moved.as_deref().unwrap_or(text), old, new)?;
    Ok(bound.or(moved))
}

/// One notice for each output that a line of `layout`, the layout file at `path`, places, and
/// that shows the world `old` but not the world `new`. The rename writes `new` over each pattern
/// that is `old`, so an output with such a pattern still shows the world.
fn unmatched(path: &str, layout: &Layout, old: &WorldName, new: &WorldName) -> Vec<Notice> {
    let placed = layout
        .outputs()
        .iter()
        .filter(|(block, _)| layout.holds(BlockKind::Output, block));
    placed
        .filter_map(|(block, table)| {
            let worlds = table.worlds.as_ref()?.as_slice();
            let matched: Vec<_> = worlds
                .iter()
                .filter(|pattern| pattern.matches(old.as_str()))
                .collect();
            let stays = worlds.iter().any(|pattern| pattern.matches(new.as_str()))
                || matched
                    .iter()
                    .any(|pattern| pattern.as_str() == old.as_str());
            if matched.is_empty() || stays {
                return None;
            }
            let shown: Vec<String> = matched.iter().map(|each| format!("\"{each}\"")).collect();
            Some(Notice::new(
                path,
                &format!(
                    "outputs.{block}.worlds: {old} matched {}, and {new} matches no pattern, so \
                     this output no longer shows the world",
                    mu_config::listed(&shown)
                ),
            ))
        })
        .collect()
}

/// The checks of the files for the rename of `world` to `new`, and what the rename writes. It
/// writes nothing. `up` says that the world is not disconnected.
fn plan_rename(
    root: &Path,
    snapshot: &DirSnapshot,
    steps: &[migrate::Step],
    names: Option<&Existing>,
    world: &ResolvedWorld,
    new: &WorldName,
    up: bool,
) -> Result<Plan, WriteError> {
    let old = &world.name;
    let old_character = character_path(old);
    let character = character_path(new);
    let there = |path: &str| match fs::symlink_metadata(root.join(path)) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(WriteError::Failed(format!("{path}: {error}"))),
    };
    if !there(&old_character)? {
        return Err(WriteError::Refused(format!(
            "{old}: {old_character} does not exist"
        )));
    }
    if there(&character)? || snapshot.get(&character).is_some() {
        return Err(WriteError::Refused(format!(
            "{new}: the world exists: {character} is there"
        )));
    }
    if up {
        return Err(busy(old));
    }
    let places = places(root, snapshot, old, new)?;
    let text = snapshot
        .get(&old_character)
        .ok_or_else(|| WriteError::Refused(format!("{old}: {old_character} does not exist")))?
        .text()
        .map_err(|reason| WriteError::Refused(format!("{old_character}: {reason}")))?
        .to_owned();
    let mut planned = snapshot
        .without(&old_character)
        .with_file(&character, text.clone().into_bytes());
    if let Some(game) = &places.game {
        planned = planned.with_file(&game.path, game.text.clone().into_bytes());
    }
    if let Some(dirs) = &places.game_scripts {
        planned = planned.with_dir(&dirs.from, &dirs.to, false);
    }
    if let Some(dirs) = &places.scripts {
        planned = planned.with_dir(&dirs.from, &dirs.to, true);
    }
    let game = game_path(new);
    let resolved = resolved(&planned, new, &[game.as_str(), character.as_str()])?;
    if places.joins_game {
        same_connection(&game, world, &resolved)?;
    }
    let clients = client_edits(snapshot, steps, names, old, new)?;
    let secret = write::secret_of(&text)
        .map_err(|reason| WriteError::Refused(format!("{old_character}: {reason}")))?
        .and_then(|secret| secret.parse().ok());
    Ok(Plan {
        old_character,
        character: NewFile {
            path: character,
            text,
        },
        character_dir: format!("characters/{}", new.game()),
        game: places.game,
        game_scripts: places.game_scripts,
        scripts: places.scripts,
        clients,
        secret,
        world: resolved,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add_back(failure: Option<&str>, not_added: bool) -> EditDone {
        EditDone {
            world: aria(),
            change: None,
            failure: failure.map(|reason| Notice::new("alpha/aria", reason)),
            scripts: Vec::new(),
            not_added,
        }
    }

    fn aria() -> WorldName {
        "alpha/aria".parse().unwrap()
    }

    #[test]
    fn a_world_that_connects_during_a_rename() {
        assert_eq!(
            kept(&aria(), add_back(None, false)).to_string(),
            busy(&aria()).to_string()
        );
    }

    #[test]
    fn a_world_that_the_server_cannot_take_back() {
        assert_eq!(
            kept(&aria(), add_back(Some("the disk is full"), true)).to_string(),
            "alpha/aria: the world connected during the rename, and the server could not take it \
             back: alpha/aria: the disk is full, so the world stays out of the server until the \
             next mu config reload"
        );
    }

    #[test]
    fn a_world_that_is_back_and_does_not_connect() {
        assert_eq!(
            kept(&aria(), add_back(Some("no password"), false)).to_string(),
            "alpha/aria: the world connected during the rename, so it keeps its name, and the \
             server could not connect it again: alpha/aria: no password"
        );
    }
}
