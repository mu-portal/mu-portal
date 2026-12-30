//! The pairing file of a device, `mu/pairing.db`: its key and the servers that it joined.

use std::path::{Path, PathBuf};

use iroh::EndpointId;
use mu_config::DeviceName;
use mu_identity::key::{KeyHash, KeyKind, PrivateKey};
use mu_identity::private_file::{self, Kind, PrivateFileError};
use mu_identity::relays::{Reach, RelayChoice, https_relays};
use rusqlite::{Connection, OptionalExtension as _, Row, params};
use rusqlite_migration::M;
use serde::Serialize;
use serde::de::DeserializeOwned;

/// The schema of the format 1. The relays and the addresses are JSON lists of text.
const FORMAT_1: &str = "
CREATE TABLE IF NOT EXISTS device (
    id INTEGER PRIMARY KEY NOT NULL CHECK (id = 1),
    kind TEXT NOT NULL,
    private_key BLOB NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS servers (
    key_hash BLOB PRIMARY KEY NOT NULL,
    name TEXT NOT NULL UNIQUE,
    iroh_key BLOB NOT NULL,
    relay_choice TEXT NOT NULL,
    relays TEXT NOT NULL,
    addresses TEXT NOT NULL
) STRICT;
";

/// The kind of the file. Its `application_id` is the bytes `mupr`.
const KIND: Kind = Kind {
    application_id: 0x6d75_7072,
    migrations: &[M::up(FORMAT_1)],
    busy_time: private_file::BUSY_TIME,
};

/// The columns of a server, in the order of [`PairingFile::server_of`].
const COLUMNS: &str = "key_hash, name, iroh_key, relay_choice, relays, addresses";

/// A server that the device joined.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JoinedServer {
    /// The name on this device, which no other joined server has.
    pub name: DeviceName,
    /// The hash of the key that proves the server.
    pub key: KeyHash,
    /// How the device reaches the server.
    pub reach: Reach,
}

/// The open file. The functions block.
#[derive(Debug)]
pub struct PairingFile {
    path: PathBuf,
    conn: Connection,
    key: PrivateKey,
}

impl PairingFile {
    /// Opens the file at `path`. A missing file, or one with no key yet, gives none.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names `path`. The file keeps its bytes.
    pub fn open(path: &Path) -> Result<Option<Self>, PrivateFileError> {
        let Some(conn) = private_file::open(path, &KIND)? else {
            return Ok(None);
        };
        Ok(read_key(path, &conn)?.map(|key| Self {
            path: path.to_owned(),
            conn,
            key,
        }))
    }

    /// Opens the file at `path`. If it is missing, makes it with a new key, and makes its
    /// directory with the mode 0700.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names `path` or its directory.
    pub fn open_or_create(path: &Path) -> Result<Self, PrivateFileError> {
        if let Some(file) = Self::open(path)? {
            return Ok(file);
        }
        if let Some(dir) = path.parent() {
            private_file::private_dir(dir, private_file::current_uid())?;
        }
        let conn = private_file::open_or_create(path, &KIND)?;
        let no_key = || PrivateFileError::NoKey(path.to_owned());
        let key = PrivateKey::generate().map_err(|_| no_key())?;
        // Another process can store its key first. Both then use that one.
        conn.execute(
            "INSERT INTO device (id, kind, private_key) VALUES (1, ?1, ?2) ON CONFLICT DO NOTHING",
            params![key.kind().name(), key.pkcs8()],
        )
        .map_err(at(path))?;
        let key = read_key(path, &conn)?.ok_or_else(no_key)?;
        Ok(Self {
            path: path.to_owned(),
            conn,
            key,
        })
    }

    /// The key of the device, which is the same for each server.
    #[must_use]
    pub const fn key(&self) -> &PrivateKey {
        &self.key
    }

    /// The path of the file.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Each joined server, in the order of the names.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file.
    pub fn servers(&self) -> Result<Vec<JoinedServer>, PrivateFileError> {
        let query = format!("SELECT {COLUMNS} FROM servers ORDER BY name");
        let mut statement = self.conn.prepare(&query).map_err(at(&self.path))?;
        let rows = statement
            .query_map([], |row| self.server_of(row))
            .map_err(at(&self.path))?;
        rows.map(|row| row.map_err(at(&self.path))?).collect()
    }

    /// Stores `server`. A server with the same key loses its old name and its old ways to reach
    /// it.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file, also if another server has the name.
    pub fn put(&self, server: &JoinedServer) -> Result<(), PrivateFileError> {
        let reach = &server.reach;
        self.conn
            .execute(
                "INSERT INTO servers (key_hash, name, iroh_key, relay_choice, relays, addresses)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT (key_hash) DO UPDATE
                 SET name = excluded.name, iroh_key = excluded.iroh_key,
                     relay_choice = excluded.relay_choice, relays = excluded.relays,
                     addresses = excluded.addresses",
                params![
                    server.key.as_bytes(),
                    server.name.as_str(),
                    reach.endpoint.as_bytes(),
                    reach.choice.name(),
                    json(&reach.relays).map_err(at(&self.path))?,
                    json(&reach.addresses).map_err(at(&self.path))?,
                ],
            )
            .map(drop)
            .map_err(at(&self.path))
    }

    /// Stores how the device reaches the server with the key hash `key`. A server that the user
    /// left meanwhile stays away.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file.
    pub fn set_reach(&self, key: &KeyHash, reach: &Reach) -> Result<(), PrivateFileError> {
        self.conn
            .execute(
                "UPDATE servers
                 SET iroh_key = ?2, relay_choice = ?3, relays = ?4, addresses = ?5
                 WHERE key_hash = ?1",
                params![
                    key.as_bytes(),
                    reach.endpoint.as_bytes(),
                    reach.choice.name(),
                    json(&reach.relays).map_err(at(&self.path))?,
                    json(&reach.addresses).map_err(at(&self.path))?,
                ],
            )
            .map(drop)
            .map_err(at(&self.path))
    }

    /// Removes the server with the name `name`. Gives false if no server has it.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file.
    pub fn remove(&self, name: &str) -> Result<bool, PrivateFileError> {
        self.conn
            .execute("DELETE FROM servers WHERE name = ?1", [name])
            .map(|removed| removed > 0)
            .map_err(at(&self.path))
    }

    /// The server in `row`, or the error of a value that this build does not write.
    fn server_of(&self, row: &Row<'_>) -> rusqlite::Result<Result<JoinedServer, PrivateFileError>> {
        let key = KeyHash::new(row.get("key_hash")?);
        let (name, iroh, choice): (String, [u8; 32], String) = (
            row.get("name")?,
            row.get("iroh_key")?,
            row.get("relay_choice")?,
        );
        let (relays, addresses): (String, String) = (row.get("relays")?, row.get("addresses")?);
        let server = || {
            Some(JoinedServer {
                name: DeviceName::new(&name).ok()?,
                key,
                reach: Reach {
                    endpoint: EndpointId::from_bytes(&iroh).ok()?,
                    choice: RelayChoice::of_name(&choice)?,
                    relays: https_relays(&mut serde_json::Deserializer::from_str(&relays)).ok()?,
                    addresses: list(&addresses)?,
                },
            })
        };
        Ok(server().ok_or_else(|| PrivateFileError::OtherKind(self.path.clone())))
    }
}

/// The JSON of a list of the file.
fn json(list: &impl Serialize) -> rusqlite::Result<String> {
    serde_json::to_string(list)
        .map_err(|error| rusqlite::Error::ToSqlConversionFailure(error.into()))
}

/// The list in the JSON `text`, or none for another text.
fn list<T: DeserializeOwned>(text: &str) -> Option<Vec<T>> {
    serde_json::from_str(text).ok()
}

/// The key in the file, or none before the first write.
fn read_key(path: &Path, conn: &Connection) -> Result<Option<PrivateKey>, PrivateFileError> {
    let row: Option<(String, Vec<u8>)> = conn
        .query_row("SELECT kind, private_key FROM device", [], |row| {
            Ok((row.get("kind")?, row.get("private_key")?))
        })
        .optional()
        .map_err(at(path))?;
    row.map(|(kind, key)| {
        KeyKind::of_name(&kind)
            .and_then(|_| PrivateKey::from_pkcs8(&key).ok())
            .ok_or_else(|| PrivateFileError::OtherKind(path.to_owned()))
    })
    .transpose()
}

/// The error of SQLite for the file at `path`.
fn at(path: &Path) -> impl Fn(rusqlite::Error) -> PrivateFileError {
    move |source| PrivateFileError::Sqlite {
        path: path.to_owned(),
        source,
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt as _;

    use iroh::SecretKey;

    use super::*;

    fn server(name: &str) -> JoinedServer {
        JoinedServer {
            name: DeviceName::new(name).unwrap(),
            key: PrivateKey::generate().unwrap().public().hash(),
            reach: Reach {
                endpoint: SecretKey::generate().public(),
                choice: RelayChoice::Named,
                relays: vec!["https://relay.example.org".parse().unwrap()],
                addresses: vec!["192.0.2.7:4000".parse().unwrap()],
            },
        }
    }

    fn mode(path: &Path) -> u32 {
        fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    #[test]
    fn the_key_stays_the_same_for_two_servers() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("mu/pairing.db");
        assert!(PairingFile::open(&path).unwrap().is_none());
        assert!(!path.exists());

        let file = PairingFile::open_or_create(&path).unwrap();
        assert_eq!((mode(&dir.path().join("mu")), mode(&path)), (0o700, 0o600));
        let key = file.key().public().clone();
        let (desk, attic) = (server("desk"), server("attic"));
        file.put(&desk).unwrap();
        drop(file);

        let file = PairingFile::open_or_create(&path).unwrap();
        file.put(&attic).unwrap();
        assert_eq!(file.key().public(), &key);
        assert_eq!(file.servers().unwrap(), [attic, desk.clone()]);
        assert!(file.remove("attic").unwrap());
        assert!(!file.remove("attic").unwrap());
        assert_eq!(file.servers().unwrap(), [desk]);
    }

    #[test]
    fn a_taken_server_name_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let file = PairingFile::open_or_create(&dir.path().join("mu/pairing.db")).unwrap();
        let first = server("desk");
        file.put(&first).unwrap();
        file.put(&server("desk")).unwrap_err();
        assert_eq!(file.servers().unwrap(), [first]);
    }

    #[test]
    fn the_same_server_replaces_its_entry() {
        let dir = tempfile::tempdir().unwrap();
        let file = PairingFile::open_or_create(&dir.path().join("mu/pairing.db")).unwrap();
        let old = server("desk");
        file.put(&old).unwrap();
        let mut new = JoinedServer {
            key: old.key,
            ..server("office")
        };
        file.put(&new).unwrap();
        assert_eq!(file.servers().unwrap(), [new.clone()]);

        new.reach = server("office").reach;
        file.set_reach(&new.key, &new.reach).unwrap();
        file.set_reach(&server("attic").key, &old.reach).unwrap();
        assert_eq!(file.servers().unwrap(), [new]);
    }

    #[test]
    fn a_relay_that_is_no_https_url_is_damage() {
        let dir = tempfile::tempdir().unwrap();
        let file = PairingFile::open_or_create(&dir.path().join("mu/pairing.db")).unwrap();
        let mut desk = server("desk");
        desk.reach.relays = vec!["http://relay.example.org".parse().unwrap()];
        file.put(&desk).unwrap();
        let error = file.servers().unwrap_err();
        assert!(matches!(error, PrivateFileError::OtherKind(_)), "{error}");
    }

    #[test]
    fn two_processes_can_write() {
        const WRITES: usize = 40;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("mu/pairing.db");
        // Each connection stands for a process, because SQLite locks the file for each one.
        let write = |writer: &str| {
            let file = PairingFile::open_or_create(&path).unwrap();
            for number in 0..WRITES {
                file.put(&server(&format!("{writer}-{number}"))).unwrap();
            }
            file.key().public().clone()
        };
        let (one, two) = std::thread::scope(|scope| {
            let one = scope.spawn(|| write("one"));
            let two = scope.spawn(|| write("two"));
            (one.join().unwrap(), two.join().unwrap())
        });
        assert_eq!(one, two);
        let file = PairingFile::open(&path).unwrap().unwrap();
        assert_eq!(file.servers().unwrap().len(), 2 * WRITES);
    }

    /// The file is of the first build with this format. It holds a key that only this test uses.
    #[test]
    fn a_pairing_file_of_format_1_opens() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("pairing.db");
        fs::write(&path, include_bytes!("../tests/data/pairing-format-1.db")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();

        let file = PairingFile::open(&path).unwrap().unwrap();
        assert_eq!(
            file.key().public().hash().to_string(),
            "15e3eac6b9b4cc33fccf04e7e88d019327ea2ef83e39a269d31d8999ff296a2c"
        );
        let servers = file.servers().unwrap();
        let shown: Vec<_> = servers
            .iter()
            .map(|server| (server.name.as_str(), server.key.to_string(), &server.reach))
            .collect();
        let reach = |endpoint: &str, choice, relays| Reach {
            endpoint: endpoint.parse().unwrap(),
            choice,
            relays,
            addresses: vec!["192.0.2.7:4000".parse().unwrap()],
        };
        let attic = reach(
            "f70a8132dd9897b8db92b04f8a22348371c5e72662f86ae0954ccf9907c11ae8",
            RelayChoice::Off,
            Vec::new(),
        );
        let desk = reach(
            "bc310f7ca4385653047807ca8832c84800b43189bfd81418c49643fd11eec930",
            RelayChoice::Named,
            vec!["https://relay.example.org".parse().unwrap()],
        );
        assert_eq!(
            shown,
            [
                (
                    "attic",
                    "02a264b2d7db1603dbcd958b041efdcb4371b0338c6944add94b3ab476711b9b".to_owned(),
                    &attic
                ),
                (
                    "desk",
                    "d9fabbdd6009b980955b47121e98f60dcec1fd51d3707a8cf5fc03cba587d684".to_owned(),
                    &desk
                ),
            ]
        );
    }
}
