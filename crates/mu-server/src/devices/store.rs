//! The file of the server for its keys, its devices, the host included, and the surfaces of each
//! device: `<journal>.devices`.

use std::path::{Path, PathBuf};

use iroh::SecretKey;
use mu_config::{DeviceName, SurfaceName};
use mu_identity::key::{KeyHash, KeyKind, PrivateKey, PublicKey};
use mu_identity::private_file::{self, CopiesStay, Kind, PrivateFileError};
use rusqlite::{Connection, OptionalExtension as _, Row, Transaction, params};
use rusqlite_migration::{HookResult, M, Migrations};

use super::id::DeviceId;
use super::surface::{Surface, SurfaceId};
use crate::access::Scope;

/// The schema of the format 1.
const FORMAT_1: &str = "
CREATE TABLE IF NOT EXISTS server (
    id INTEGER PRIMARY KEY NOT NULL CHECK (id = 1),
    kind TEXT NOT NULL,
    private_key BLOB NOT NULL,
    iroh_key BLOB NOT NULL,
    port INTEGER,
    name TEXT
) STRICT;
CREATE TABLE IF NOT EXISTS devices (
    key_hash BLOB PRIMARY KEY NOT NULL,
    kind TEXT NOT NULL,
    public_key BLOB NOT NULL,
    name TEXT NOT NULL UNIQUE,
    scope TEXT NOT NULL,
    paired_ms INTEGER NOT NULL
) STRICT;
";

/// The format 2, which gives each device an id and holds the host. A row is the host, or it has a
/// key. [`to_ids`] moves the rows.
const FORMAT_2: &str = "
ALTER TABLE devices RENAME TO devices_1;
CREATE TABLE devices (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL UNIQUE,
    host INTEGER UNIQUE CHECK (host = 1),
    key_hash BLOB UNIQUE,
    kind TEXT,
    public_key BLOB,
    scope TEXT,
    paired_ms INTEGER,
    CHECK ((host IS NULL) = (key_hash IS NOT NULL)),
    CHECK ((host IS NULL) = (kind IS NOT NULL)),
    CHECK ((host IS NULL) = (public_key IS NOT NULL)),
    CHECK ((host IS NULL) = (scope IS NOT NULL)),
    CHECK ((host IS NULL) = (paired_ms IS NOT NULL))
) STRICT;
";

/// Moves the rows of the format 1 to the format 2, in the transaction of the migration. Each device
/// gets a new id.
fn to_ids(tx: &Transaction<'_>) -> HookResult {
    let hashes: Vec<Vec<u8>> = tx
        .prepare("SELECT key_hash FROM devices_1 ORDER BY paired_ms, name")?
        .query_map([], |row| row.get("key_hash"))?
        .collect::<Result<_, _>>()?;
    for hash in hashes {
        tx.execute(
            "INSERT INTO devices (id, name, key_hash, kind, public_key, scope, paired_ms)
             SELECT ?1, name, key_hash, kind, public_key, scope, paired_ms
             FROM devices_1 WHERE key_hash = ?2",
            params![DeviceId::generate().to_string(), hash],
        )?;
    }
    tx.execute_batch("DROP TABLE devices_1;")?;
    Ok(())
}

/// The format 3, which adds the surfaces of each device.
const FORMAT_3: &str = "
CREATE TABLE surfaces (
    id TEXT PRIMARY KEY NOT NULL,
    device_id TEXT NOT NULL,
    name TEXT NOT NULL,
    UNIQUE (device_id, name)
) STRICT;
";

/// The `application_id` of the file: the bytes `mudv`.
const APPLICATION_ID: i32 = 0x6d75_6476;

/// One migration for each format.
fn migrations() -> [M<'static>; 3] {
    [
        M::up(FORMAT_1),
        M::up_with_hook(FORMAT_2, to_ids),
        M::up(FORMAT_3),
    ]
}

/// The kind of the file, with `migrations`.
const fn kind<'m>(migrations: &'m [M<'m>]) -> Kind<'m> {
    Kind {
        application_id: APPLICATION_ID,
        migrations,
        busy_time: private_file::BUSY_TIME,
    }
}

/// The columns of a paired device, which [`DeviceFile::device_of`] reads.
const COLUMNS: &str = "id, kind, public_key, name, scope, paired_ms, key_hash";

/// A device at its pairing. The file gives it an id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewDevice {
    /// The name, which no other device of the server has.
    pub name: DeviceName,
    /// The public key, which proves the device.
    pub key: PublicKey,
    /// What the device can do.
    pub scope: Scope,
    /// The time of the pairing, in milliseconds since the Unix epoch.
    pub paired_ms: i64,
}

/// A paired device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    /// The id, which stays for the life of the device.
    pub id: DeviceId,
    /// The name, which no other device of the server has.
    pub name: DeviceName,
    /// The public key, which proves the device.
    pub key: PublicKey,
    /// What the device can do.
    pub scope: Scope,
    /// The time of the pairing, in milliseconds since the Unix epoch.
    pub paired_ms: i64,
}

/// The host of the server: the device of each client on the Unix socket.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Host {
    /// The id, which stays for the life of the file.
    pub id: DeviceId,
    /// The name, which no other device of the server has.
    pub name: DeviceName,
}

/// The keys of the server.
#[derive(Clone, Debug)]
pub struct ServerKeys {
    /// The key that proves the server.
    pub key: PrivateKey,
    /// The key that iroh finds the server by.
    pub iroh: SecretKey,
}

/// The open file. The functions block.
#[derive(Debug)]
pub struct DeviceFile {
    path: PathBuf,
    conn: Connection,
    keys: ServerKeys,
}

impl DeviceFile {
    /// Opens the file at `path`. A missing file, or one with no key yet, gives none.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names `path`. The file keeps its bytes.
    pub fn open(path: &Path) -> Result<Option<Self>, PrivateFileError> {
        let Some(conn) = private_file::open(path, &kind(&migrations()))? else {
            return Ok(None);
        };
        Ok(read_keys(path, &conn)?.map(|keys| Self {
            path: path.to_owned(),
            conn,
            keys,
        }))
    }

    /// Opens the file at `path`, and makes it with new keys if it has none.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names `path`.
    pub fn open_or_create(path: &Path) -> Result<Self, PrivateFileError> {
        if let Some(file) = Self::open(path)? {
            return Ok(file);
        }
        let conn = private_file::open_or_create(path, &kind(&migrations()))?;
        Self::with_new_keys(path, conn)
    }

    /// The same tables in memory, for a server with its journal in memory.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] if SQLite or the new key fails.
    pub(crate) fn in_memory() -> Result<Self, PrivateFileError> {
        let path = Path::new(":memory:");
        let mut conn = Connection::open_in_memory().map_err(at(path))?;
        Migrations::from_slice(&migrations())
            .to_latest(&mut conn)
            .map_err(|_| PrivateFileError::OtherKind(path.to_owned()))?;
        Self::with_new_keys(path, conn)
    }

    fn with_new_keys(path: &Path, conn: Connection) -> Result<Self, PrivateFileError> {
        let key = PrivateKey::generate().map_err(|_| PrivateFileError::NoKey(path.to_owned()))?;
        let iroh = SecretKey::generate();
        conn.execute(
            "INSERT INTO server (id, kind, private_key, iroh_key) VALUES (1, ?1, ?2, ?3)",
            params![key.kind().name(), key.pkcs8(), iroh.to_bytes()],
        )
        .map_err(at(path))?;
        Ok(Self {
            path: path.to_owned(),
            conn,
            keys: ServerKeys { key, iroh },
        })
    }

    /// The keys of the server.
    #[must_use]
    pub const fn keys(&self) -> &ServerKeys {
        &self.keys
    }

    /// The last UDP port of the server.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file.
    pub fn port(&self) -> Result<Option<u16>, PrivateFileError> {
        self.conn
            .query_row("SELECT port FROM server", [], |row| row.get(0))
            .map_err(at(&self.path))
    }

    /// Stores the UDP port of the server.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file.
    pub fn set_port(&self, port: u16) -> Result<(), PrivateFileError> {
        self.conn
            .execute("UPDATE server SET port = ?1", [port])
            .map(drop)
            .map_err(at(&self.path))
    }

    /// The name for the links of the server that a person gave before the host was a device.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file.
    pub fn name(&self) -> Result<Option<DeviceName>, PrivateFileError> {
        let name: Option<String> = self
            .conn
            .query_row("SELECT name FROM server", [], |row| row.get(0))
            .map_err(at(&self.path))?;
        name.map(|name| DeviceName::new(&name).map_err(|_| self.damaged()))
            .transpose()
    }

    /// Stores the name for the links of the server, for the time before the host is a device.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file.
    pub fn set_name(&self, name: &DeviceName) -> Result<(), PrivateFileError> {
        self.conn
            .execute("UPDATE server SET name = ?1", [name.as_str()])
            .map(drop)
            .map_err(at(&self.path))
    }

    /// The host, or none before its first use.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file.
    pub fn host(&self) -> Result<Option<Host>, PrivateFileError> {
        let row: Option<(String, String)> = self
            .conn
            .query_row("SELECT id, name FROM devices WHERE host = 1", [], |row| {
                Ok((row.get("id")?, row.get("name")?))
            })
            .optional()
            .map_err(at(&self.path))?;
        row.map(|(id, name)| {
            DeviceId::parse(&id)
                .zip(DeviceName::new(&name).ok())
                .map(|(id, name)| Host { id, name })
                .ok_or_else(|| self.damaged())
        })
        .transpose()
    }

    /// Makes `host` the host of the server. Its id is a new one, which no other device had.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file, also if the host is a device already or another
    /// device has the name.
    pub fn add_host(&self, host: &Host) -> Result<(), PrivateFileError> {
        self.conn
            .execute(
                "INSERT INTO devices (id, name, host) VALUES (?1, ?2, 1)",
                [host.id.to_string().as_str(), host.name.as_str()],
            )
            .map_err(at(&self.path))?;
        Ok(())
    }

    /// Whether `id` is the id of a device, the host included.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file.
    pub fn has(&self, id: DeviceId) -> Result<bool, PrivateFileError> {
        self.conn
            .query_row(
                "SELECT count(*) FROM devices WHERE id = ?1",
                [id.to_string()],
                |row| row.get::<_, i64>(0),
            )
            .map(|count| count > 0)
            .map_err(at(&self.path))
    }

    /// The id of the device with the name `name`, the host included.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file.
    pub fn id_of(&self, name: &str) -> Result<Option<DeviceId>, PrivateFileError> {
        let id: Option<String> = self
            .conn
            .query_row("SELECT id FROM devices WHERE name = ?1", [name], |row| {
                row.get("id")
            })
            .optional()
            .map_err(at(&self.path))?;
        id.map(|id| DeviceId::parse(&id).ok_or_else(|| self.damaged()))
            .transpose()
    }

    /// Gives the device `id` the name `name`. It gives false if no device has the id.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file, also if another device has the name.
    pub fn rename(&self, id: DeviceId, name: &DeviceName) -> Result<bool, PrivateFileError> {
        self.conn
            .execute(
                "UPDATE devices SET name = ?1 WHERE id = ?2",
                [name.as_str(), id.to_string().as_str()],
            )
            .map(|count| count > 0)
            .map_err(at(&self.path))
    }

    /// The device with the key hash `hash`.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file.
    pub fn device(&self, hash: &KeyHash) -> Result<Option<Device>, PrivateFileError> {
        self.one("key_hash = ?1", params![hash.as_bytes()])
    }

    /// The paired device `id`.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file.
    pub fn paired(&self, id: DeviceId) -> Result<Option<Device>, PrivateFileError> {
        self.one("id = ?1 AND host IS NULL", params![id.to_string()])
    }

    fn one(
        &self,
        condition: &str,
        values: &[&dyn rusqlite::ToSql],
    ) -> Result<Option<Device>, PrivateFileError> {
        let query = format!("SELECT {COLUMNS} FROM devices WHERE {condition}");
        self.conn
            .query_row(&query, values, |row| self.device_of(row))
            .optional()
            .map_err(at(&self.path))?
            .transpose()
    }

    /// Each paired device, in the order of the names.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file.
    pub fn devices(&self) -> Result<Vec<Device>, PrivateFileError> {
        let query = format!("SELECT {COLUMNS} FROM devices WHERE host IS NULL ORDER BY name");
        let mut statement = self.conn.prepare(&query).map_err(at(&self.path))?;
        let rows = statement
            .query_map([], |row| self.device_of(row))
            .map_err(at(&self.path))?;
        rows.map(|row| row.map_err(at(&self.path))?).collect()
    }

    /// Stores `device`. A device with the same key keeps its id, and loses its old name, scope and
    /// time.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file, also if another device has the name.
    pub fn put(&self, device: &NewDevice) -> Result<Device, PrivateFileError> {
        let query = format!(
            "INSERT INTO devices (id, key_hash, kind, public_key, name, scope, paired_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT (key_hash) DO UPDATE
             SET name = excluded.name, scope = excluded.scope, paired_ms = excluded.paired_ms
             RETURNING {COLUMNS}"
        );
        let (id, hash) = (DeviceId::generate().to_string(), device.key.hash());
        let values = params![
            id,
            hash.as_bytes(),
            KeyKind::MlDsa65.name(),
            device.key.der(),
            device.name.as_str(),
            device.scope.as_str(),
            device.paired_ms,
        ];
        // `query_row` drops the error of a commit, so the commit is a step of its own.
        let change = self.conn.unchecked_transaction().map_err(at(&self.path))?;
        let device = change
            .query_row(&query, values, |row| self.device_of(row))
            .map_err(at(&self.path))??;
        change.commit().map_err(at(&self.path))?;
        Ok(device)
    }

    /// Removes the device with the key hash `hash` and each of its surfaces.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file.
    pub fn remove(&self, hash: &KeyHash) -> Result<(), PrivateFileError> {
        let remove = || {
            let change = self.conn.unchecked_transaction()?;
            change.execute(
                "DELETE FROM surfaces
                 WHERE device_id IN (SELECT id FROM devices WHERE key_hash = ?1)",
                [hash.as_bytes()],
            )?;
            change.execute("DELETE FROM devices WHERE key_hash = ?1", [hash.as_bytes()])?;
            change.commit()
        };
        remove().map_err(at(&self.path))
    }

    /// Each surface, in the order of the names of the devices and then of the surfaces.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file.
    pub fn surfaces(&self) -> Result<Vec<Surface>, PrivateFileError> {
        self.surfaces_with("TRUE", params![])
    }

    /// The surface `id`.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file.
    pub fn surface(&self, id: SurfaceId) -> Result<Option<Surface>, PrivateFileError> {
        let found = self.surfaces_with("surfaces.id = ?1", params![id.to_string()])?;
        Ok(found.into_iter().next())
    }

    /// The surface of the device `device` with the name `name`.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file.
    pub fn surface_named(
        &self,
        device: DeviceId,
        name: &SurfaceName,
    ) -> Result<Option<Surface>, PrivateFileError> {
        let found = self.surfaces_with(
            "surfaces.device_id = ?1 AND surfaces.name = ?2",
            params![device.to_string(), name.as_str()],
        )?;
        Ok(found.into_iter().next())
    }

    fn surfaces_with(
        &self,
        condition: &str,
        values: &[&dyn rusqlite::ToSql],
    ) -> Result<Vec<Surface>, PrivateFileError> {
        let query = format!(
            "SELECT surfaces.id AS id, surfaces.device_id AS device_id, surfaces.name AS name
             FROM surfaces JOIN devices ON devices.id = surfaces.device_id
             WHERE {condition} ORDER BY devices.name, surfaces.name"
        );
        let mut statement = self.conn.prepare(&query).map_err(at(&self.path))?;
        let rows = statement
            .query_map(values, |row| {
                let (id, device): (String, String) = (row.get("id")?, row.get("device_id")?);
                Ok((id, device, row.get::<_, String>("name")?))
            })
            .map_err(at(&self.path))?;
        rows.map(|row| {
            let (id, device, name) = row.map_err(at(&self.path))?;
            SurfaceId::parse(&id)
                .zip(DeviceId::parse(&device))
                .zip(SurfaceName::new(&name).ok())
                .map(|((id, device), name)| Surface { id, device, name })
                .ok_or_else(|| self.damaged())
        })
        .collect()
    }

    /// Stores the new surface `surface`.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file, also if the device has a surface with the name.
    pub fn add_surface(&self, surface: &Surface) -> Result<(), PrivateFileError> {
        self.conn
            .execute(
                "INSERT INTO surfaces (id, device_id, name) VALUES (?1, ?2, ?3)",
                params![
                    surface.id.to_string(),
                    surface.device.to_string(),
                    surface.name.as_str()
                ],
            )
            .map(drop)
            .map_err(at(&self.path))
    }

    /// Gives the surface `id` the name `name`.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file, also if the device has another surface with the
    /// name.
    pub fn rename_surface(
        &self,
        id: SurfaceId,
        name: &SurfaceName,
    ) -> Result<(), PrivateFileError> {
        self.conn
            .execute(
                "UPDATE surfaces SET name = ?1 WHERE id = ?2",
                [name.as_str(), id.to_string().as_str()],
            )
            .map(drop)
            .map_err(at(&self.path))
    }

    /// Removes the surface `id`.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file.
    pub fn remove_surface(&self, id: SurfaceId) -> Result<(), PrivateFileError> {
        self.conn
            .execute("DELETE FROM surfaces WHERE id = ?1", [id.to_string()])
            .map(drop)
            .map_err(at(&self.path))
    }

    /// Deletes each copy of the file that a move to a later format left.
    ///
    /// # Errors
    ///
    /// [`CopiesStay`] names each copy that stays.
    pub fn delete_copies(&self) -> Result<(), CopiesStay> {
        private_file::delete_copies(&self.path, APPLICATION_ID)
    }

    /// The device in `row`, or the error of a value that this build does not write.
    fn device_of(&self, row: &Row<'_>) -> rusqlite::Result<Result<Device, PrivateFileError>> {
        let (id, kind): (String, String) = (row.get("id")?, row.get("kind")?);
        let key: Vec<u8> = row.get("public_key")?;
        let (name, scope): (String, String) = (row.get("name")?, row.get("scope")?);
        let paired_ms = row.get("paired_ms")?;
        let key = PublicKey::new(&key);
        // A revoke finds the row by the hash of the key.
        let is_whole = row.get::<_, [u8; 32]>("key_hash")? == *key.hash().as_bytes();
        let device = KeyKind::of_name(&kind)
            .filter(|_| is_whole)
            .zip(DeviceName::new(&name).ok())
            .zip(Scope::of_name(&scope))
            .zip(DeviceId::parse(&id))
            .map(|(((_, name), scope), id)| Device {
                id,
                name,
                key,
                scope,
                paired_ms,
            });
        Ok(device.ok_or_else(|| self.damaged()))
    }

    fn damaged(&self) -> PrivateFileError {
        PrivateFileError::OtherKind(self.path.clone())
    }
}

/// The keys in the file, or none before the first write.
fn read_keys(path: &Path, conn: &Connection) -> Result<Option<ServerKeys>, PrivateFileError> {
    let row: Option<(String, Vec<u8>, [u8; 32])> = conn
        .query_row(
            "SELECT kind, private_key, iroh_key FROM server",
            [],
            |row| {
                Ok((
                    row.get("kind")?,
                    row.get("private_key")?,
                    row.get("iroh_key")?,
                ))
            },
        )
        .optional()
        .map_err(at(path))?;
    row.map(|(kind, key, iroh)| {
        KeyKind::of_name(&kind)
            .and_then(|_| PrivateKey::from_pkcs8(&key).ok())
            .map(|key| ServerKeys {
                key,
                iroh: SecretKey::from_bytes(&iroh),
            })
            .ok_or_else(|| PrivateFileError::OtherKind(path.to_owned()))
    })
    .transpose()
}

fn at(path: &Path) -> impl Fn(rusqlite::Error) -> PrivateFileError + '_ {
    |source| PrivateFileError::Sqlite {
        path: path.to_owned(),
        source,
    }
}

#[cfg(test)]
mod tests {
    fn new_host(name: &str) -> Host {
        Host {
            id: DeviceId::generate(),
            name: DeviceName::new(name).unwrap(),
        }
    }

    use std::fs;
    use std::os::unix::fs::PermissionsExt as _;

    use super::*;

    fn device(name: &str, scope: Scope) -> NewDevice {
        NewDevice {
            name: DeviceName::new(name).unwrap(),
            key: PrivateKey::generate().unwrap().public().clone(),
            scope,
            paired_ms: 1_797_811_200_000,
        }
    }

    #[test]
    fn a_device_comes_back_after_an_open() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("journal.db.devices");
        assert!(DeviceFile::open(&path).unwrap().is_none());
        assert!(!path.exists());

        let file = DeviceFile::open_or_create(&path).unwrap();
        let (laptop, tablet) = (device("laptop", Scope::Play), device("tablet", Scope::Read));
        let tablet = file.put(&tablet).unwrap();
        let laptop = file.put(&laptop).unwrap();
        let desk = new_host("desk");
        file.add_host(&desk).unwrap();
        file.set_port(4711).unwrap();
        file.set_name(&laptop.name).unwrap();
        let keys = file.keys().clone();
        drop(file);

        let file = DeviceFile::open_or_create(&path).unwrap();
        assert_eq!(file.devices().unwrap(), [laptop.clone(), tablet]);
        assert_eq!(
            file.device(&laptop.key.hash()).unwrap().as_ref(),
            Some(&laptop)
        );
        assert_eq!(file.host().unwrap(), Some(desk));
        assert_eq!(file.port().unwrap(), Some(4711));
        assert_eq!(file.name().unwrap(), Some(laptop.name));
        assert_eq!(file.keys().key.public(), keys.key.public());
        assert_eq!(file.keys().iroh.public(), keys.iroh.public());
    }

    #[test]
    fn the_file_refuses_a_second_host_and_a_second_name() {
        let dir = tempfile::tempdir().unwrap();
        let file = DeviceFile::open_or_create(&dir.path().join("d")).unwrap();
        let laptop = file.put(&device("laptop", Scope::Play)).unwrap();
        file.add_host(&new_host("laptop")).unwrap_err();
        let desk = new_host("desk");
        file.add_host(&desk).unwrap();
        file.add_host(&new_host("attic")).unwrap_err();
        file.put(&device("laptop", Scope::Owner)).unwrap_err();
        file.put(&device("desk", Scope::Owner)).unwrap_err();
        file.rename(laptop.id, &desk.name).unwrap_err();
        assert_eq!(file.devices().unwrap(), [laptop]);
        assert_eq!(file.host().unwrap(), Some(desk));
    }

    #[test]
    fn the_same_key_keeps_its_id() {
        let dir = tempfile::tempdir().unwrap();
        let file = DeviceFile::open_or_create(&dir.path().join("d")).unwrap();
        let pairing = device("laptop", Scope::Play);
        let old = file.put(&pairing).unwrap();
        let new = NewDevice {
            name: DeviceName::new("notebook").unwrap(),
            scope: Scope::Read,
            paired_ms: old.paired_ms + 1,
            ..pairing
        };
        let stored = file.put(&new).unwrap();
        assert_eq!(
            (stored.id, &stored.name, stored.scope, stored.paired_ms),
            (old.id, &new.name, new.scope, new.paired_ms)
        );
        assert_eq!(file.devices().unwrap(), [stored]);
    }

    #[test]
    fn a_device_that_the_file_cannot_take_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("j.devices");
        let file = DeviceFile::open_or_create(&path).unwrap();
        file.conn.busy_timeout(std::time::Duration::ZERO).unwrap();
        // A read of another connection stops the commit, and not the statement before it.
        let reader = Connection::open(&path).unwrap();
        reader
            .execute_batch("BEGIN; SELECT count(*) FROM devices")
            .unwrap();
        let put = file.put(&device("laptop", Scope::Play));
        reader.execute_batch("COMMIT").unwrap();
        assert_eq!(file.devices().unwrap(), []);
        let error = put.unwrap_err().to_string();
        assert!(error.contains("j.devices"), "{error}");
    }

    #[test]
    fn a_pairing_after_a_removal_gives_a_new_id() {
        let dir = tempfile::tempdir().unwrap();
        let file = DeviceFile::open_or_create(&dir.path().join("d")).unwrap();
        let laptop = device("laptop", Scope::Play);
        let old = file.put(&laptop).unwrap();
        file.remove(&laptop.key.hash()).unwrap();
        assert_ne!(file.put(&laptop).unwrap().id, old.id);
    }

    #[test]
    fn a_row_with_the_key_of_another_device_is_damage() {
        let dir = tempfile::tempdir().unwrap();
        let file = DeviceFile::open_or_create(&dir.path().join("d")).unwrap();
        file.put(&device("laptop", Scope::Play)).unwrap();
        let other = device("tablet", Scope::Play).key;
        let change = "UPDATE devices SET public_key = ?1";
        assert_eq!(file.conn.execute(change, [other.der()]).unwrap(), 1);
        let error = file.devices().unwrap_err();
        assert!(matches!(error, PrivateFileError::OtherKind(_)), "{error}");
    }

    /// The file is of the first build with this format. It holds keys that only this test uses.
    /// Puts a device file with the content `bytes` into `dir`.
    fn old_file(dir: &Path, bytes: &[u8]) -> PathBuf {
        let path = dir.join("journal.db.devices");
        fs::write(&path, bytes).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        path
    }

    fn surface(device: DeviceId, name: &str) -> Surface {
        Surface {
            id: SurfaceId::generate(),
            device,
            name: SurfaceName::new(name).unwrap(),
        }
    }

    #[test]
    fn the_file_refuses_a_second_surface_with_one_name() {
        let file = DeviceFile::in_memory().unwrap();
        let desk = new_host("desk");
        file.add_host(&desk).unwrap();
        let laptop = file.put(&device("laptop", Scope::Play)).unwrap();
        let chat = surface(desk.id, "chat");
        file.add_surface(&chat).unwrap();
        file.add_surface(&surface(desk.id, "chat")).unwrap_err();
        // Another device can use the name.
        let other = surface(laptop.id, "chat");
        file.add_surface(&other).unwrap();
        assert_eq!(file.surfaces().unwrap(), [chat, other]);
    }

    #[test]
    fn a_removed_device_has_no_surfaces() {
        let file = DeviceFile::in_memory().unwrap();
        let laptop = file.put(&device("laptop", Scope::Play)).unwrap();
        let tablet = file.put(&device("tablet", Scope::Play)).unwrap();
        let kept = surface(tablet.id, "default");
        for surface in [&surface(laptop.id, "default"), &kept] {
            file.add_surface(surface).unwrap();
        }
        file.remove(&laptop.key.hash()).unwrap();
        let conn = &file.conn;
        let count: i64 = conn
            .query_row("SELECT count(*) FROM surfaces", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1);
        assert_eq!(file.surfaces().unwrap(), [kept]);
    }

    #[test]
    fn a_device_file_of_format_2_gets_the_surfaces() {
        let dir = tempfile::tempdir().unwrap();
        let bytes = include_bytes!("../../tests/data/devices-format-2.db");
        let path = old_file(dir.path(), bytes);

        let file = DeviceFile::open(&path).unwrap().unwrap();
        let host = file.host().unwrap().unwrap();
        assert_eq!(host.id.to_string(), "01MB70GRA45JB0C1BK6KY188RM");
        assert_eq!(host.name.as_str(), "desk");
        let devices = file.devices().unwrap();
        let [laptop] = devices.as_slice() else {
            panic!("{devices:?}");
        };
        assert_eq!(laptop.id.to_string(), "01MB70GR7CX8GAW3GSJP8A7HEH");
        assert_eq!(laptop.name.as_str(), "laptop");
        assert_eq!(
            (laptop.scope, laptop.paired_ms),
            (Scope::Play, 1_797_811_200_000)
        );
        assert_eq!(file.port().unwrap(), Some(64325));
        assert_eq!(file.surfaces().unwrap(), []);
        file.add_surface(&surface(host.id, "chat")).unwrap();
        let copy = dir.path().join("journal.db.devices.format-2");
        let mode = fs::metadata(copy).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[test]
    fn a_device_file_of_format_1_gets_ids() {
        let dir = tempfile::tempdir().unwrap();
        let bytes = include_bytes!("../../tests/data/devices-format-1.db");
        let path = old_file(dir.path(), bytes);

        let file = DeviceFile::open(&path).unwrap().unwrap();
        assert_eq!(file.host().unwrap(), None);
        let devices = file.devices().unwrap();
        assert_ne!(devices[0].id, devices[1].id);
        let again = DeviceFile::open(&path).unwrap().unwrap();
        assert_eq!(again.devices().unwrap(), devices);
        let copy = dir.path().join("journal.db.devices.format-1");
        let mode = fs::metadata(copy).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        let shown: Vec<_> = devices
            .iter()
            .map(|device| (device.name.as_str(), device.scope, device.paired_ms))
            .collect();
        assert_eq!(
            shown,
            [
                ("laptop", Scope::Play, 1_797_811_200_000),
                ("tablet", Scope::Read, 1_797_811_200_000),
            ]
        );
        assert_eq!(file.port().unwrap(), Some(4711));
        assert_eq!(file.name().unwrap().unwrap().as_str(), "desk");
        let hash = file.keys().key.public().hash().to_string();
        assert_eq!(
            hash,
            "2d7e4e9c177cd260236d567c2d83d50416ca48e3452525f8f9b69a74b8c3ffd5"
        );
        assert_eq!(
            file.keys().iroh.public().to_string(),
            "8539078fde8c8a33f9cdef86273278299f419b0714a475d14611e459352fdd47"
        );
        let hashes: Vec<String> = devices
            .iter()
            .map(|device| device.key.hash().to_string())
            .collect();
        assert_eq!(
            hashes,
            [
                "b3377a910e417e50674824e31cf188618dce63f001115a12a115594500cb4df9",
                "a7d7c3d7d6083d4ce27f2266ce8b0c4c916b8fdb1f23e54ab51718a6f863f3a9"
            ]
        );
    }
}
