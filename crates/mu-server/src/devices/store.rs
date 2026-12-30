//! The file of the server for its keys and its paired devices: `<journal>.devices`.

use std::path::{Path, PathBuf};

use iroh::SecretKey;
use mu_config::DeviceName;
use mu_identity::key::{KeyHash, KeyKind, PrivateKey, PublicKey};
use mu_identity::private_file::{self, CopiesStay, Kind, PrivateFileError};
use rusqlite::{Connection, OptionalExtension as _, Row, params};
use rusqlite_migration::M;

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

/// The kind of the file. Its `application_id` is the bytes `mudv`.
const KIND: Kind = Kind {
    application_id: 0x6d75_6476,
    migrations: &[M::up(FORMAT_1)],
    busy_time: private_file::BUSY_TIME,
};

/// The columns of a device, in the order of [`DeviceFile::device_of`].
const COLUMNS: &str = "kind, public_key, name, scope, paired_ms, key_hash";

/// A paired device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    /// The name, which no other device of the server has.
    pub name: DeviceName,
    /// The public key, which proves the device.
    pub key: PublicKey,
    /// What the device can do.
    pub scope: Scope,
    /// The time of the pairing, in milliseconds since the Unix epoch.
    pub paired_ms: i64,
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
        let Some(conn) = private_file::open(path, &KIND)? else {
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
        let conn = private_file::open_or_create(path, &KIND)?;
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

    /// The name of the server that the user took from an offer.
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

    /// Stores the name of the server for the next pairings.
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

    /// The device with the key hash `hash`.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file.
    pub fn device(&self, hash: &KeyHash) -> Result<Option<Device>, PrivateFileError> {
        self.one("key_hash = ?1", params![hash.as_bytes()])
    }

    /// The device with the name `name`.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file.
    pub fn device_named(&self, name: &str) -> Result<Option<Device>, PrivateFileError> {
        self.one("name = ?1", params![name])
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

    /// Each device, in the order of the names.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file.
    pub fn devices(&self) -> Result<Vec<Device>, PrivateFileError> {
        let query = format!("SELECT {COLUMNS} FROM devices ORDER BY name");
        let mut statement = self.conn.prepare(&query).map_err(at(&self.path))?;
        let rows = statement
            .query_map([], |row| self.device_of(row))
            .map_err(at(&self.path))?;
        rows.map(|row| row.map_err(at(&self.path))?).collect()
    }

    /// Stores `device`. A device with the same key loses its old name, scope and time.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file, also if another key has the name.
    pub fn put(&self, device: &Device) -> Result<(), PrivateFileError> {
        self.conn
            .execute(
                "INSERT INTO devices (key_hash, kind, public_key, name, scope, paired_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT (key_hash) DO UPDATE
                 SET name = excluded.name, scope = excluded.scope, paired_ms = excluded.paired_ms",
                params![
                    device.key.hash().as_bytes(),
                    KeyKind::MlDsa65.name(),
                    device.key.der(),
                    device.name.as_str(),
                    device.scope.as_str(),
                    device.paired_ms,
                ],
            )
            .map(drop)
            .map_err(at(&self.path))
    }

    /// Removes the device with the key hash `hash`.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file.
    pub fn remove(&self, hash: &KeyHash) -> Result<(), PrivateFileError> {
        self.conn
            .execute("DELETE FROM devices WHERE key_hash = ?1", [hash.as_bytes()])
            .map(drop)
            .map_err(at(&self.path))
    }

    /// Deletes each copy of the file that a move to a later format left.
    ///
    /// # Errors
    ///
    /// [`CopiesStay`] names each copy that stays.
    pub fn delete_copies(&self) -> Result<(), CopiesStay> {
        private_file::delete_copies(&self.path, KIND.application_id)
    }

    /// The device in `row`, or the error of a value that this build does not write.
    fn device_of(&self, row: &Row<'_>) -> rusqlite::Result<Result<Device, PrivateFileError>> {
        let (kind, key): (String, Vec<u8>) = (row.get("kind")?, row.get("public_key")?);
        let (name, scope): (String, String) = (row.get("name")?, row.get("scope")?);
        let paired_ms = row.get("paired_ms")?;
        let key = PublicKey::new(&key);
        // A revoke finds the row by the hash of the key.
        let is_whole = row.get::<_, [u8; 32]>("key_hash")? == *key.hash().as_bytes();
        let device = KeyKind::of_name(&kind)
            .filter(|_| is_whole)
            .zip(DeviceName::new(&name).ok())
            .zip(Scope::of_name(&scope))
            .map(|((_, name), scope)| Device {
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
    use std::fs;
    use std::os::unix::fs::PermissionsExt as _;

    use super::*;

    fn device(name: &str, scope: Scope) -> Device {
        Device {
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
        file.put(&tablet).unwrap();
        file.put(&laptop).unwrap();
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
        assert_eq!(file.port().unwrap(), Some(4711));
        assert_eq!(file.name().unwrap(), Some(laptop.name));
        assert_eq!(file.keys().key.public(), keys.key.public());
        assert_eq!(file.keys().iroh.public(), keys.iroh.public());
    }

    #[test]
    fn a_name_belongs_to_one_key() {
        let dir = tempfile::tempdir().unwrap();
        let file = DeviceFile::open_or_create(&dir.path().join("d")).unwrap();
        let (first, second) = (
            device("laptop", Scope::Play),
            device("laptop", Scope::Owner),
        );
        file.put(&first).unwrap();
        file.put(&second).unwrap_err();
        assert_eq!(file.devices().unwrap(), [first]);
    }

    #[test]
    fn the_same_key_replaces_its_row() {
        let dir = tempfile::tempdir().unwrap();
        let file = DeviceFile::open_or_create(&dir.path().join("d")).unwrap();
        let old = device("laptop", Scope::Play);
        file.put(&old).unwrap();
        let new = Device {
            name: DeviceName::new("notebook").unwrap(),
            scope: Scope::Read,
            paired_ms: old.paired_ms + 1,
            ..old
        };
        file.put(&new).unwrap();
        assert_eq!(file.devices().unwrap(), [new]);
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
    #[test]
    fn a_device_file_of_format_1_opens() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("journal.db.devices");
        fs::write(
            &path,
            include_bytes!("../../tests/data/devices-format-1.db"),
        )
        .unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();

        let file = DeviceFile::open(&path).unwrap().unwrap();
        let devices = file.devices().unwrap();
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
    }
}
