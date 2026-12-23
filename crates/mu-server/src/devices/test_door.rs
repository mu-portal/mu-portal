//! A door over streams in memory, and the device side of a connection, for the unit tests.

use std::io;
use std::sync::{Arc, Mutex};

use iroh::SecretKey;
use mu_config::DeviceName;
use mu_identity::code::{Code, agree_as_device};
use mu_identity::endpoint::Close;
use mu_identity::key::PrivateKey;
use mu_identity::message::{self, FromDevice, FromServer, Hello};
use mu_identity::relays::{Reach, RelayChoice};
use mu_identity::tls::{
    self, DeviceStream as Tls, Protocol, api_config, client_config, pairing_config,
};
use mu_identity::token::Token;
use tempfile::TempDir;
use tokio::io::DuplexStream;
use tokio::sync::{Notify, Semaphore, mpsc};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

use super::listener::{DeviceStream, Door, HANDSHAKES_MAX, Outcome, other_error};
use super::pairing::Pairings;
use super::registry::{Closer, Registry};
use super::store::Device;
use crate::access::{Caller, Scope};

/// The reasons that a server gave to one connection.
#[derive(Clone, Default)]
pub(crate) struct Closes(Arc<Mutex<Vec<Close>>>);

impl Closes {
    pub(crate) fn closer(&self) -> Closer {
        let closes = self.clone();
        Box::new(move |reason| closes.0.lock().unwrap().push(reason))
    }

    pub(crate) fn seen(&self) -> Vec<Close> {
        self.0.lock().unwrap().clone()
    }
}

/// A registry in a file of the test, and a door before it.
pub(crate) struct TestDoor {
    pub(crate) registry: Arc<Registry>,
    pub(crate) pairings: Arc<Pairings>,
    pub(crate) door: Arc<Door<DuplexStream>>,
    pub(crate) ready: mpsc::Receiver<(DeviceStream<DuplexStream>, Caller)>,
    server: PrivateKey,
    dir: TempDir,
}

/// A connection before its TLS.
pub(crate) struct Knock {
    pub(crate) stream: DuplexStream,
    pub(crate) closes: Closes,
    pub(crate) task: JoinHandle<Outcome>,
}

impl TestDoor {
    pub(crate) fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let registry = Arc::new(Registry::new(Some(dir.path().join("j.devices"))));
        let server = registry
            .write(|file| Ok(file.keys().key.clone()))
            .unwrap()
            .unwrap();
        let pairings = Arc::new(Pairings::new(
            Arc::clone(&registry),
            Arc::new(Notify::new()),
        ));
        let known = Arc::clone(&registry);
        let endpoint = SecretKey::generate().public();
        let (sender, ready) = mpsc::channel(1);
        let door = Door {
            registry: Arc::clone(&registry),
            pairings: Arc::clone(&pairings),
            api: Arc::new(
                api_config(&server, move |hash| known.knows(hash).map_err(other_error)).unwrap(),
            ),
            pairing: Arc::new(pairing_config(&server).unwrap()),
            handshakes: Arc::new(Semaphore::new(HANDSHAKES_MAX)),
            closing: CancellationToken::new(),
            hello: Box::new(move || Hello {
                reach: Reach {
                    endpoint,
                    choice: RelayChoice::Off,
                    relays: Vec::new(),
                    addresses: Vec::new(),
                },
            }),
            ready: sender,
            warnings: Arc::default(),
        };
        Self {
            registry,
            pairings,
            door: Arc::new(door),
            ready,
            server,
            dir,
        }
    }

    /// Stores a device with a new key.
    pub(crate) fn paired(&self, name: &str, scope: Scope) -> (PrivateKey, Device) {
        let key = PrivateKey::generate().unwrap();
        let device = Device {
            name: DeviceName::new(name).unwrap(),
            key: key.public().clone(),
            scope,
            paired_ms: 1,
        };
        self.registry.write(|file| file.put(&device)).unwrap();
        (key, device)
    }

    /// Gives the row of the device `name` a scope that this build does not know.
    pub(crate) fn damage(&self, name: &str) {
        let conn = rusqlite::Connection::open(self.dir.path().join("j.devices")).unwrap();
        let change = "UPDATE devices SET scope = 'x' WHERE name = ?1";
        assert_eq!(conn.execute(change, [name]).unwrap(), 1);
    }

    /// The names and the scopes of the stored devices.
    pub(crate) fn stored(&self) -> Vec<(String, Scope)> {
        let devices = self.registry.devices().unwrap();
        devices
            .into_iter()
            .map(|(device, _)| (device.name.to_string(), device.scope))
            .collect()
    }

    /// Opens a connection that sent no byte yet.
    pub(crate) fn knock(&self) -> Knock {
        let (stream, far) = tokio::io::duplex(64 * 1024);
        let closes = Closes::default();
        let opening = futures::future::ready(Ok((far, closes.closer())));
        let door = Arc::clone(&self.door);
        let task = tokio::spawn(async move { door.admit(opening).await });
        Knock {
            stream,
            closes,
            task,
        }
    }

    /// Connects the device with `key` for `protocol`.
    pub(crate) async fn connect(
        &self,
        key: &PrivateKey,
        protocol: Protocol,
    ) -> io::Result<(Tls<DuplexStream>, Closes, JoinHandle<Outcome>)> {
        let Knock {
            stream,
            closes,
            task,
        } = self.knock();
        let config = client_config(key, protocol, self.server.public().hash()).unwrap();
        let stream = tls::connect(stream, Arc::new(config)).await?;
        Ok((stream, closes, task))
    }

    /// Connects a new device that asks for a pairing with `token` and `name`.
    pub(crate) async fn join(&self, token: &Token, name: &str) -> Joining {
        let key = PrivateKey::generate().unwrap();
        let (mut stream, _, task) = self.connect(&key, Protocol::Pairing).await.unwrap();
        let first = FromDevice::Join {
            token: token.clone(),
            name: name.to_owned(),
        };
        message::write(&mut stream, &first).await.unwrap();
        Joining { stream, task }
    }
}

/// The device side of a pairing.
pub(crate) struct Joining {
    pub(crate) stream: Tls<DuplexStream>,
    pub(crate) task: JoinHandle<Outcome>,
}

impl Joining {
    pub(crate) async fn read(&mut self) -> FromServer {
        message::read(&mut self.stream).await.unwrap()
    }

    /// Asks for another name.
    pub(crate) async fn rename(&mut self, name: &str) {
        let name = name.to_owned();
        message::write(&mut self.stream, &FromDevice::Name { name })
            .await
            .unwrap();
    }

    /// The code, after the server accepted the name.
    pub(crate) async fn code(&mut self) -> Code {
        let FromServer::Commit { hash } = self.read().await else {
            panic!("the server did not accept the name");
        };
        agree_as_device(&mut self.stream, hash).await.unwrap()
    }
}
