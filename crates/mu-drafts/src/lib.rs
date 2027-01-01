//! The drafts of a device: the unsent text of each editor of a client, in the private file
//! `drafts.db` of the data directory.
//!
//! Each running client holds its own drafts. It locks a file in the directory `drafts.locks`
//! beside the drafts, and the system frees the lock at each end of the process. So a draft whose
//! holder ended is free, and another client can take it.

use std::fmt;
use std::fs;
use std::hash::{Hash, Hasher};
use std::io;
use std::path::{Path, PathBuf};

use mu_client::{WorldId, written_ulid};
use mu_config::layout::BlockName;
use mu_config::lock::{FileLock, LockError, lock_file};
use mu_identity::private_file::{self, Kind, PrivateFileError, PrivatePathError};
use rusqlite::{Connection, OptionalExtension as _, Transaction, TransactionBehavior, params};
use rusqlite_migration::M;
use serde_json::Value;
use thiserror::Error;
use ulid::Ulid;

/// The name of the file in the data directory.
pub const DRAFTS_FILE: &str = "drafts.db";

/// The name of the directory of the lock files, in the data directory.
pub const LOCKS_DIR: &str = "drafts.locks";

/// The schema of the format 1.
const FORMAT_1: &str = "
CREATE TABLE IF NOT EXISTS drafts (
    id TEXT PRIMARY KEY NOT NULL,
    world_id TEXT NOT NULL,
    editor TEXT NOT NULL,
    text TEXT NOT NULL,
    changed_ms INTEGER NOT NULL,
    holder TEXT
) STRICT;
";

/// The step to the format 2: the target of the draft of a bound editor. NULL is an editor with
/// no binding.
const FORMAT_2: &str = "ALTER TABLE drafts ADD COLUMN target TEXT;";

/// The written form of [`DraftTarget::Missing`].
const NO_TARGET: &str = "none";

/// The kind of the file. Its `application_id` is the bytes `mudr`.
const KIND: Kind = Kind {
    application_id: 0x6d75_6472,
    migrations: &[M::up(FORMAT_1), M::up(FORMAT_2)],
    busy_time: private_file::BUSY_TIME,
};

/// The id of a draft: a ULID. An edit, a rename and a move to another world keep it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DraftId(Ulid);

impl DraftId {
    /// A new id.
    #[must_use]
    pub fn generate() -> Self {
        Self(Ulid::generate())
    }
}

impl fmt::Display for DraftId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// The target of the draft of a bound editor. Two targets with the same persons are equal, also
/// with other capitals or another order.
#[derive(Clone, Debug)]
pub enum DraftTarget {
    /// The editor had no target.
    Missing,
    /// The persons of the tab, as the tab spelled them. No person is the tab `all`.
    Persons(Vec<String>),
}

impl DraftTarget {
    /// The text of the column `target`.
    fn written(&self) -> String {
        match self {
            Self::Missing => Value::from(NO_TARGET),
            Self::Persons(names) => Value::from(names.clone()),
        }
        .to_string()
    }

    /// The target of the text of the column `target`, or none for another text.
    fn read(text: &str) -> Option<Self> {
        match serde_json::from_str(text).ok()? {
            Value::String(word) => (word == NO_TARGET).then_some(Self::Missing),
            Value::Array(names) => names
                .into_iter()
                .map(|name| name.as_str().map(str::to_owned))
                .collect::<Option<_>>()
                .map(Self::Persons),
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::Object(_) => None,
        }
    }
}

impl PartialEq for DraftTarget {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Missing, Self::Missing) => true,
            (Self::Persons(names), Self::Persons(others)) => folded(names) == folded(others),
            (Self::Missing | Self::Persons(_), _) => false,
        }
    }
}

impl Eq for DraftTarget {}

impl Hash for DraftTarget {
    fn hash<H: Hasher>(&self, state: &mut H) {
        match self {
            Self::Missing => None,
            Self::Persons(names) => Some(folded(names)),
        }
        .hash(state);
    }
}

/// The names of the persons of a conversation, as two lists of them compare: in lower case and in
/// order.
#[must_use]
pub fn folded(names: &[String]) -> Vec<String> {
    let mut names: Vec<String> = names.iter().map(|name| name.to_lowercase()).collect();
    names.sort_unstable();
    names
}

/// A draft that a client took.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    /// The id.
    pub id: DraftId,
    /// The text.
    pub text: String,
}

/// Which running client holds a draft.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftHolder {
    /// No running client. Each client can take the draft.
    Nobody,
    /// The client that asks.
    ThisClient,
    /// Another running client.
    Another,
}

/// A draft of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedDraft {
    /// The id.
    pub id: DraftId,
    /// The world.
    pub world: WorldId,
    /// The name of the editor.
    pub editor: BlockName,
    /// The target of the draft of a bound editor.
    pub target: Option<DraftTarget>,
    /// The text.
    pub text: String,
    /// The time of the last change, in milliseconds since the Unix epoch.
    pub changed_ms: i64,
    /// Who holds the draft.
    pub holder: DraftHolder,
}

/// Why a client cannot get or remove a draft that the list showed. The file did not change.
#[derive(Debug, Error)]
pub enum TakeError {
    /// Another running client holds the draft.
    #[error("another client uses this draft")]
    InUse,
    /// The file does not hold the draft any more.
    #[error("this draft is gone")]
    Gone,
    /// The text of the draft is not the one that the list showed. Only a remove gives it.
    #[error("another client changed this draft")]
    Changed,
    /// The draft is of this target, and the editor that wants it has another target or another
    /// world. Only a pull gives it.
    #[error("this draft belongs to another editor target")]
    OtherTarget(DraftTarget),
    /// The file did not work.
    #[error(transparent)]
    Failed(#[from] DraftsError),
}

/// Why the store cannot open or change the drafts. The file keeps its bytes.
#[derive(Debug, Error)]
pub enum DraftsError {
    /// The file does not open.
    #[error(transparent)]
    File(#[from] PrivateFileError),
    /// A directory is not private, or a read of it failed.
    #[error(transparent)]
    Dir(#[from] PrivatePathError),
    /// SQLite cannot read or change the file.
    #[error("{}: {source}", path.display())]
    Sqlite {
        /// The file.
        path: PathBuf,
        /// The error.
        source: rusqlite::Error,
    },
    /// A lock file cannot be made, read or deleted.
    #[error("{}: {source}", path.display())]
    Lock {
        /// The lock file or its directory.
        path: PathBuf,
        /// The error.
        source: LockError,
    },
    /// Another running client holds the draft.
    #[error("{}: another client holds the draft", .0.display())]
    Held(PathBuf),
    /// This client does not hold the draft that it wants to store or to leave.
    #[error("{}: this client does not hold the draft of the editor", .0.display())]
    NotHeld(PathBuf),
    /// The file holds an id of a draft that this build does not write.
    #[error("{} holds a draft with the wrong id {id:?}", path.display())]
    WrongId {
        /// The file.
        path: PathBuf,
        /// The id.
        id: String,
    },
    /// The file holds an id of a world that this build does not write.
    #[error("{} holds the draft {draft} with the wrong id of its world {world:?}", path.display())]
    WrongWorld {
        /// The file.
        path: PathBuf,
        /// The draft.
        draft: DraftId,
        /// The id of the world.
        world: String,
    },
    /// The file holds a target that this build does not write.
    #[error("{} holds the draft {draft} with a wrong target {target:?}", path.display())]
    WrongTarget {
        /// The file.
        path: PathBuf,
        /// The draft.
        draft: String,
        /// The target.
        target: String,
    },
    /// The file holds a name of an editor that this build does not write.
    #[error("{} holds the draft {draft} with a wrong name of its editor: {reason}", path.display())]
    WrongEditor {
        /// The file.
        path: PathBuf,
        /// The draft.
        draft: DraftId,
        /// What is wrong with the name.
        reason: &'static str,
    },
}

/// The open file, for one running client. The functions block.
#[derive(Debug)]
pub struct DraftStore {
    path: PathBuf,
    conn: Connection,
    locks: Locks,
}

impl DraftStore {
    /// Opens the file in the data directory `dir`, or makes it with the mode 0600, and frees the
    /// drafts of each client that ended.
    ///
    /// # Errors
    ///
    /// A [`DraftsError`] that names the path.
    pub fn open(dir: &Path) -> Result<Self, DraftsError> {
        let owner = private_file::current_uid();
        private_file::private_dir(dir, owner)?;
        let path = dir.join(DRAFTS_FILE);
        let mut conn = private_file::open_or_create(&path, &KIND)?;
        let locks_dir = dir.join(LOCKS_DIR);
        private_file::private_dir(&locks_dir, owner)?;
        // Each client makes and checks the lock files in such a transaction, so none of them sees
        // a lock file that is made and not locked yet.
        let transaction = exclusive(&mut conn, &path)?;
        let locks = Locks::new(locks_dir)?;
        for ended in locks.ended()? {
            transaction
                .execute(
                    "UPDATE drafts SET holder = NULL WHERE holder = ?1",
                    [&ended],
                )
                .map_err(at(&path))?;
            locks.delete(&ended)?;
        }
        transaction.commit().map_err(at(&path))?;
        Ok(Self { path, conn, locks })
    }

    /// Takes the newest free draft of the editor `editor` of `world` with the target `target`, and
    /// holds it from then on. An editor with no binding has no target.
    ///
    /// # Errors
    ///
    /// A [`DraftsError`] that names the path.
    pub fn take(
        &mut self,
        world: WorldId,
        editor: &BlockName,
        target: Option<&DraftTarget>,
    ) -> Result<Option<Draft>, DraftsError> {
        let sqlite = at(&self.path);
        let transaction = exclusive(&mut self.conn, &self.path)?;
        let slot = (world, editor, target);
        let Some(id) = newest_free(&transaction, &self.path, &self.locks, slot)? else {
            return Ok(None);
        };
        let text = transaction
            .query_row(
                "UPDATE drafts SET holder = ?2 WHERE id = ?1 RETURNING text",
                params![id, self.locks.own],
                |row| row.get("text"),
            )
            .map_err(&sqlite)?;
        let id = parse_id(&id, &self.path)?;
        transaction.commit().map_err(&sqlite)?;
        Ok(Some(Draft { id, text }))
    }

    /// Reads each draft, the newest first. Of two drafts with one time, the higher id is first.
    ///
    /// # Errors
    ///
    /// A [`DraftsError`] that names the path.
    pub fn list(&mut self) -> Result<Vec<ListedDraft>, DraftsError> {
        let sqlite = at(&self.path);
        // No other client makes or checks a lock file during this transaction.
        let transaction = exclusive(&mut self.conn, &self.path)?;
        let mut statement = transaction
            .prepare(
                "SELECT id, world_id, editor, target, text, changed_ms, holder FROM drafts
                 ORDER BY changed_ms DESC, id DESC",
            )
            .map_err(&sqlite)?;
        let mut rows = statement.query([]).map_err(&sqlite)?;
        let mut drafts = Vec::new();
        while let Some(row) = rows.next().map_err(&sqlite)? {
            let id: String = row.get("id").map_err(&sqlite)?;
            let world: String = row.get("world_id").map_err(&sqlite)?;
            let editor: String = row.get("editor").map_err(&sqlite)?;
            let holder: Option<String> = row.get("holder").map_err(&sqlite)?;
            let target: Option<String> = row.get("target").map_err(&sqlite)?;
            let target = parse_target(target, &id, &self.path)?;
            let id = parse_id(&id, &self.path)?;
            drafts.push(ListedDraft {
                target,
                id,
                world: WorldId::parse(&world).ok_or_else(|| DraftsError::WrongWorld {
                    path: self.path.clone(),
                    draft: id,
                    world,
                })?,
                editor: BlockName::new(&editor).map_err(|reason| DraftsError::WrongEditor {
                    path: self.path.clone(),
                    draft: id,
                    reason,
                })?,
                text: row.get("text").map_err(&sqlite)?,
                changed_ms: row.get("changed_ms").map_err(&sqlite)?,
                holder: self.locks.holder(holder.as_deref())?,
            });
        }
        Ok(drafts)
    }

    /// Gives the draft `id` to the editor `editor` of `world` with the target `target` of this
    /// client, and frees the draft `leave`, which this editor held. The draft is then the newest
    /// one of that world and editor, also if the clock at `now_ms` went back.
    ///
    /// # Errors
    ///
    /// A [`TakeError`]. The file then keeps each draft as it was.
    pub fn pull(
        &mut self,
        id: DraftId,
        world: WorldId,
        editor: &BlockName,
        target: Option<&DraftTarget>,
        leave: Option<DraftId>,
        now_ms: i64,
    ) -> Result<Draft, TakeError> {
        let sqlite = at(&self.path);
        let transaction = exclusive(&mut self.conn, &self.path)?;
        check_holder(&transaction, &self.path, &self.locks, id)?;
        check_target(&transaction, &self.path, id, world, target)?;
        if let Some(leave) = leave {
            let freed = transaction
                .execute(
                    "UPDATE drafts SET holder = NULL WHERE id = ?1 AND holder = ?2",
                    params![leave.to_string(), self.locks.own],
                )
                .map_err(&sqlite)?;
            if freed == 0 {
                return Err(DraftsError::NotHeld(self.path.clone()).into());
            }
        }
        let text = transaction
            .query_row(
                "UPDATE drafts
                 SET world_id = ?2, editor = ?3, target = ?7, holder = ?4,
                     changed_ms = MAX(?5, (
                         SELECT COALESCE(MIN(MAX(changed_ms), ?6) + 1, ?5) FROM drafts
                         WHERE world_id = ?2 AND editor = ?3 AND id <> ?1
                     ))
                 WHERE id = ?1 RETURNING text",
                params![
                    id.to_string(),
                    world.to_string(),
                    editor.as_ref(),
                    self.locks.own,
                    now_ms,
                    i64::MAX - 1,
                    target.map(DraftTarget::written),
                ],
                |row| row.get("text"),
            )
            .map_err(&sqlite)?;
        transaction.commit().map_err(&sqlite)?;
        Ok(Draft { id, text })
    }

    /// Removes the draft `id`, which no client or this client holds. `shown` is the text of the
    /// draft in the list. If no client holds the draft, its text has to be that one.
    ///
    /// # Errors
    ///
    /// A [`TakeError`]. The file then keeps each draft as it was.
    pub fn remove(&mut self, id: DraftId, shown: &str) -> Result<(), TakeError> {
        let sqlite = at(&self.path);
        let transaction = exclusive(&mut self.conn, &self.path)?;
        let is_own = check_holder(&transaction, &self.path, &self.locks, id)?;
        if !is_own {
            let text: String = transaction
                .query_row(
                    "SELECT text FROM drafts WHERE id = ?1",
                    [id.to_string()],
                    |row| row.get("text"),
                )
                .map_err(&sqlite)?;
            if text != shown {
                return Err(TakeError::Changed);
            }
        }
        transaction
            .execute("DELETE FROM drafts WHERE id = ?1", [id.to_string()])
            .map_err(&sqlite)?;
        transaction.commit().map_err(&sqlite)?;
        Ok(())
    }

    /// Stores `text` as the draft `id` of the editor `editor` of `world` with the target
    /// `target`. `changed_ms` is in milliseconds since the Unix epoch. A draft keeps a later time
    /// that it has. This client holds the draft.
    ///
    /// # Errors
    ///
    /// A [`DraftsError`] that names the path, also if the file has the draft and this client does
    /// not hold it.
    pub fn put(
        &self,
        id: DraftId,
        world: WorldId,
        editor: &BlockName,
        target: Option<&DraftTarget>,
        text: &str,
        changed_ms: i64,
    ) -> Result<(), DraftsError> {
        let changed = self
            .conn
            .execute(
                "INSERT INTO drafts (id, world_id, editor, text, changed_ms, holder, target)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT (id) DO UPDATE
                 SET world_id = excluded.world_id, editor = excluded.editor,
                     target = excluded.target, text = excluded.text,
                     changed_ms = MAX(drafts.changed_ms, excluded.changed_ms)
                 WHERE holder = excluded.holder",
                params![
                    id.to_string(),
                    world.to_string(),
                    editor.as_ref(),
                    text,
                    changed_ms,
                    self.locks.own,
                    target.map(DraftTarget::written),
                ],
            )
            .map_err(at(&self.path))?;
        if changed == 0 {
            return Err(
                match check_holder(&self.conn, &self.path, &self.locks, id) {
                    Err(TakeError::InUse) => DraftsError::Held(self.path.clone()),
                    Err(TakeError::Failed(error)) => error,
                    Ok(_)
                    | Err(TakeError::Gone | TakeError::Changed | TakeError::OtherTarget(_)) => {
                        DraftsError::NotHeld(self.path.clone())
                    }
                },
            );
        }
        Ok(())
    }

    /// Removes the draft `id`, if this client holds it. Gives whether the file held that draft.
    ///
    /// # Errors
    ///
    /// A [`DraftsError`] that names the path.
    pub fn end(&self, id: DraftId) -> Result<bool, DraftsError> {
        self.conn
            .execute(
                "DELETE FROM drafts WHERE id = ?1 AND holder = ?2",
                params![id.to_string(), self.locks.own],
            )
            .map(|removed| removed > 0)
            .map_err(at(&self.path))
    }
}

/// The id of the newest draft of the editor of `slot`, its world, block and target, that no
/// running client holds.
fn newest_free(
    transaction: &Transaction<'_>,
    path: &Path,
    locks: &Locks,
    (world, editor, wanted): (WorldId, &BlockName, Option<&DraftTarget>),
) -> Result<Option<String>, DraftsError> {
    let sqlite = at(path);
    let mut statement = transaction
        .prepare(
            "SELECT id, holder, target FROM drafts WHERE world_id = ?1 AND editor = ?2
             ORDER BY changed_ms DESC, id DESC",
        )
        .map_err(&sqlite)?;
    let mut rows = statement
        .query(params![world.to_string(), editor.as_ref()])
        .map_err(&sqlite)?;
    while let Some(row) = rows.next().map_err(&sqlite)? {
        let holder: Option<String> = row.get("holder").map_err(&sqlite)?;
        let id: String = row.get("id").map_err(&sqlite)?;
        let target = parse_target(row.get("target").map_err(&sqlite)?, &id, path)?;
        if target.as_ref() == wanted && locks.holder(holder.as_deref())? == DraftHolder::Nobody {
            return Ok(Some(id));
        }
    }
    Ok(None)
}

/// Refuses the draft `id` if the file does not hold it or another running client does. Gives
/// whether this client holds it.
fn check_holder(
    conn: &Connection,
    path: &Path,
    locks: &Locks,
    id: DraftId,
) -> Result<bool, TakeError> {
    let holder: Option<String> = conn
        .query_row(
            "SELECT holder FROM drafts WHERE id = ?1",
            [id.to_string()],
            |row| row.get("holder"),
        )
        .optional()
        .map_err(at(path))?
        .ok_or(TakeError::Gone)?;
    match locks.holder(holder.as_deref())? {
        DraftHolder::Nobody => Ok(false),
        DraftHolder::ThisClient => Ok(true),
        DraftHolder::Another => Err(TakeError::InUse),
    }
}

/// Refuses the draft `id` for an editor of `world` with the target `target` if the draft has a
/// target, and it or its world is not that of the editor. A list that a client read before can
/// show the draft with no target, because another client gave it one after that.
fn check_target(
    conn: &Connection,
    path: &Path,
    id: DraftId,
    world: WorldId,
    target: Option<&DraftTarget>,
) -> Result<(), TakeError> {
    let (of, theirs): (String, Option<String>) = conn
        .query_row(
            "SELECT world_id, target FROM drafts WHERE id = ?1",
            [id.to_string()],
            |row| Ok((row.get("world_id")?, row.get("target")?)),
        )
        .map_err(at(path))?;
    match parse_target(theirs, &id.to_string(), path)? {
        Some(theirs) if of != world.to_string() || Some(&theirs) != target => {
            Err(TakeError::OtherTarget(theirs))
        }
        _ => Ok(()),
    }
}

fn parse_id(id: &str, path: &Path) -> Result<DraftId, DraftsError> {
    written_ulid(id)
        .map(DraftId)
        .ok_or_else(|| DraftsError::WrongId {
            path: path.to_owned(),
            id: id.to_owned(),
        })
}

/// The target of the column `target` of the draft `draft`.
fn parse_target(
    target: Option<String>,
    draft: &str,
    path: &Path,
) -> Result<Option<DraftTarget>, DraftsError> {
    let Some(target) = target else {
        return Ok(None);
    };
    let read = DraftTarget::read(&target);
    read.map(Some).ok_or_else(|| DraftsError::WrongTarget {
        path: path.to_owned(),
        draft: draft.to_owned(),
        target,
    })
}

fn exclusive<'a>(conn: &'a mut Connection, path: &Path) -> Result<Transaction<'a>, DraftsError> {
    conn.transaction_with_behavior(TransactionBehavior::Exclusive)
        .map_err(at(path))
}

fn at(path: &Path) -> impl Fn(rusqlite::Error) -> DraftsError + use<> {
    let path = path.to_owned();
    move |source| DraftsError::Sqlite {
        path: path.clone(),
        source,
    }
}

fn lock_error(path: &Path, source: io::Error) -> DraftsError {
    DraftsError::Lock {
        path: path.to_owned(),
        source: source.into(),
    }
}

/// The lock files of the running clients. The name of each one is the id of the run.
#[derive(Debug)]
struct Locks {
    dir: PathBuf,
    /// The id of this run.
    own: String,
    _lock: FileLock,
}

impl Locks {
    /// Makes and locks the file of a new run in `dir`.
    fn new(dir: PathBuf) -> Result<Self, DraftsError> {
        let own = Ulid::generate().to_string();
        let path = dir.join(&own);
        let lock = lock_file(&path).map_err(|source| DraftsError::Lock { path, source })?;
        Ok(Self {
            dir,
            own,
            _lock: lock,
        })
    }

    /// The id of each run with a lock file whose process ended.
    fn ended(&self) -> Result<Vec<String>, DraftsError> {
        let failed = |source| lock_error(&self.dir, source);
        let mut ended = Vec::new();
        for entry in fs::read_dir(&self.dir).map_err(failed)? {
            let name = entry.map_err(failed)?.file_name();
            let Some(run) = name.to_str().filter(|name| Ulid::from_string(name).is_ok()) else {
                continue;
            };
            if !self.runs(run)? {
                ended.push(run.to_owned());
            }
        }
        Ok(ended)
    }

    /// Who holds a draft whose row names the run `run`.
    fn holder(&self, run: Option<&str>) -> Result<DraftHolder, DraftsError> {
        Ok(match run {
            Some(run) if run == self.own => DraftHolder::ThisClient,
            Some(run) if self.runs(run)? => DraftHolder::Another,
            _ => DraftHolder::Nobody,
        })
    }

    /// Whether the client of the run `run` runs. A run with no lock file ended, and so did a run
    /// whose id is no ULID, because the id is the name of its lock file.
    fn runs(&self, run: &str) -> Result<bool, DraftsError> {
        if run == self.own {
            return Ok(true);
        }
        if Ulid::from_string(run).is_err() {
            return Ok(false);
        }
        let path = self.dir.join(run);
        if !path
            .try_exists()
            .map_err(|source| lock_error(&path, source))?
        {
            return Ok(false);
        }
        match lock_file(&path) {
            Ok(_) => Ok(false),
            Err(LockError::Held) => Ok(true),
            Err(source) => Err(DraftsError::Lock { path, source }),
        }
    }

    /// Deletes the lock file of the run `run`.
    fn delete(&self, run: &str) -> Result<(), DraftsError> {
        let path = self.dir.join(run);
        fs::remove_file(&path).map_err(|source| lock_error(&path, source))
    }
}
