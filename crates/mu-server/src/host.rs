//! The host of the server: the recipe of a configured world, and the builder that takes the
//! parts that vary from one server to another.

use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use mu_core::connection::Quiet;
use mu_core::rules::Rules;
use mu_core::tls::{Roots, TlsTransport, platform_verifier};
use mu_core::world::{ConfigError, DirSnapshot, Script, TlsSettings};
use mu_core::{
    Handler, Journal, Quote, ResolvedWorld, Secret, SecretSource, SecretStore, TcpTransport,
    TelnetFramer, TelnetSettings, Transport, WorldIds, WorldName, WorldSetup,
};
use mu_identity::endpoint::Sockets;
use thiserror::Error;

use crate::control::{Control, Ending};
use crate::devices::Devices;
use crate::listener::UnixSocket;
use crate::migrate::Step;
use crate::secrets::SecretRouter;
use crate::serve::{self, Parts, ServeError, server_journal};
use crate::service::Shown;
use crate::store::{NoticeSink, Opened, ServerCheck, Store, load_scripts, with_hooks};

/// The text that `GetServerStatus` reports for a journal in memory.
pub const MEMORY: &str = "memory";

/// A secret store that the recipe and the fake worlds of a host share.
pub type Secrets = Arc<dyn SecretStore>;

/// The setup of each configured world: the one recipe that the start, a reload and an add use.
#[derive(Clone)]
pub struct WorldRecipe {
    kind: Kind,
}

#[derive(Clone)]
enum Kind {
    /// TCP or TLS, and telnet.
    Network(Network),
    /// No transport, for an engine with no game.
    Offline,
}

#[derive(Clone)]
struct Network {
    /// The store of the secrets.
    secrets: Secrets,
    /// The roots of the system, loaded once.
    roots: Roots,
}

impl WorldRecipe {
    /// The recipe of a server: each world reads its secret from `secrets` at each connect. If
    /// the roots of the system do not load, the server logs a warning once, and each TLS world
    /// refuses its connect.
    #[must_use]
    pub fn new(secrets: Secrets) -> Self {
        let roots = platform_verifier();
        if let Err(error) = &roots {
            tracing::warn!("{error}: each TLS world refuses its connect");
        }
        Self {
            kind: Kind::Network(Network { secrets, roots }),
        }
    }

    /// A recipe that gives each world no transport, for an engine with no game.
    #[must_use]
    pub fn offline() -> Self {
        Self {
            kind: Kind::Offline,
        }
    }

    /// The setup of `world`: TCP, or TLS with the roots of the system and the pin of the world,
    /// telnet in its character set and window size, the login after a quiet second or after 10
    /// seconds at the latest, and its secret read from the store at each connect. Each world of
    /// [`WorldRecipe::offline`] gets no transport.
    #[must_use]
    pub fn setup(&self, world: ResolvedWorld) -> WorldSetup {
        let Kind::Network(network) = &self.kind else {
            return WorldSetup::without_transport(world);
        };
        let transport: Arc<dyn Transport> = match world.tls {
            TlsSettings::On { pin } => Arc::new(TlsTransport::new(
                world.host.clone(),
                world.port,
                network.roots.clone(),
                pin,
            )),
            TlsSettings::Off => Arc::new(TcpTransport::new(world.host.clone(), world.port)),
        };
        let transport = connect_step(transport);
        let settings = TelnetSettings {
            tune: world.tune(),
            ..TelnetSettings::default()
        };
        let secret = world
            .login
            .as_ref()
            .map(|login| SecretSource::Store(login.secret().clone(), Arc::clone(&network.secrets)));
        let setup = WorldSetup::new(world, None, transport)
            .with_framer(Arc::new(move || {
                Box::new(TelnetFramer::new(settings.clone()))
            }))
            .with_login_moment(Arc::new(Quiet::default()));
        match secret {
            Some(source) => setup.with_secret_source(source),
            None => setup,
        }
    }
}

/// The transport of a world, a fake world included. With the feature `slow-connect`, each connect
/// of it takes longer.
fn connect_step(transport: Arc<dyn Transport>) -> Arc<dyn Transport> {
    #[cfg(feature = "slow-connect")]
    let transport: Arc<dyn Transport> = Arc::new(crate::slow_connect::Slow(transport));
    transport
}

/// The parts of a server that vary from one host to another. Each part has a default, except
/// the configuration directory and its snapshot. [`HostBuilder::open`] opens the store and
/// gives the [`Host`].
pub struct HostBuilder {
    dir: Option<PathBuf>,
    snapshot: DirSnapshot,
    journal: Option<Arc<dyn Journal>>,
    handlers: Vec<Arc<dyn Handler>>,
    secrets: Option<Arc<SecretRouter>>,
    server_check: ServerCheck,
    notices: NoticeSink,
    shown_dir: Option<String>,
    fake_names: Vec<WorldName>,
    script_watch: bool,
    wait_for_restore: bool,
    picture_file: Option<PathBuf>,
    presence_file: Option<PathBuf>,
    devices: Arc<Devices>,
    steps: &'static [Step],
}

impl HostBuilder {
    /// A builder over `snapshot`, the snapshot of the configuration directory `dir`.
    #[must_use]
    pub fn new(dir: Option<&Path>, snapshot: DirSnapshot) -> Self {
        Self {
            dir: dir.map(Path::to_path_buf),
            snapshot,
            journal: None,
            handlers: Vec::new(),
            secrets: None,
            server_check: Box::new(|_| Ok(())),
            notices: Box::new(|notice| tracing::warn!("{notice}")),
            shown_dir: None,
            fake_names: Vec::new(),
            script_watch: false,
            wait_for_restore: false,
            picture_file: None,
            presence_file: None,
            devices: Arc::new(Devices::new(None, None, Sockets::default(), "")),
            steps: &[],
        }
    }

    /// The journal of the events. The default is the memory journal of the server.
    /// `GetServerStatus` reports the file of the journal, or `memory`.
    #[must_use]
    pub fn journal(mut self, journal: Arc<dyn Journal>) -> Self {
        self.journal = Some(journal);
        self
    }

    /// Adds a server handler. The handlers run in the order of the calls. The default is no
    /// handler.
    #[must_use]
    pub fn handler(mut self, handler: Arc<dyn Handler>) -> Self {
        self.handlers.push(handler);
        self
    }

    /// The store that the passwords of the configured worlds come from, and that keeps the
    /// passwords that the server gets. The default reads the environment and stores nothing.
    #[must_use]
    pub fn secrets(mut self, secrets: Arc<SecretRouter>) -> Self {
        self.secrets = Some(secrets);
        self
    }

    /// The check of `server.toml` at a reload. The default accepts each file.
    #[must_use]
    pub fn server_check(mut self, check: ServerCheck) -> Self {
        self.server_check = check;
        self
    }

    /// Where the notices of the store go. The default is a `tracing` warning for each one.
    #[must_use]
    pub fn notices(mut self, sink: NoticeSink) -> Self {
        self.notices = sink;
        self
    }

    /// The configuration directory that `ListWorlds` reports. The default is none.
    #[must_use]
    pub fn shown_dir(mut self, dir: String) -> Self {
        self.shown_dir = Some(dir);
        self
    }

    /// The names of the fake worlds that the caller adds with [`Host::add_world`]. `open` fails if
    /// a configured world has one of these names. After the start, a reload ignores a world file
    /// with one of them, and the store refuses a write to one. `add_world` refuses any other name.
    #[must_use]
    pub fn fake_names(mut self, worlds: impl IntoIterator<Item = WorldName>) -> Self {
        self.fake_names.extend(worlds);
        self
    }

    /// Whether the server watches `scripts/` of the configuration directory and applies a saved
    /// script with no reload. The default is no watcher.
    #[must_use]
    pub fn script_watch(mut self, on: bool) -> Self {
        self.script_watch = on;
        self
    }

    /// Whether the server waits for a restore of its journal before any world connects or
    /// records. The serve then refuses a journal that holds events. The default is no wait.
    #[must_use]
    pub fn wait_for_restore(mut self, on: bool) -> Self {
        self.wait_for_restore = on;
        self
    }

    /// The file where the server keeps the pictures of the games. The server makes it with the
    /// first picture. The default is none, and the server then keeps them in memory alone.
    #[must_use]
    pub fn picture_file(mut self, file: Option<PathBuf>) -> Self {
        self.picture_file = file;
        self
    }

    /// The file where the server keeps the presence of the devices and what the person saw. The
    /// server makes it at the first report of a client. The default is none, and the server then
    /// keeps the presence in memory alone.
    #[must_use]
    pub fn presence_file(mut self, file: Option<PathBuf>) -> Self {
        self.presence_file = file;
        self
    }

    /// The host and the devices on other machines. The default takes no other machine.
    #[must_use]
    pub fn devices(mut self, devices: Devices) -> Self {
        self.devices = Arc::new(devices);
        self
    }

    /// The steps of the migration of the configuration, whose old forms an error or a notice of
    /// a bad file names. The default is none.
    #[must_use]
    pub fn migration_steps(mut self, steps: &'static [Step]) -> Self {
        self.steps = steps;
        self
    }

    /// Opens the store and resolves the configured worlds.
    ///
    /// # Errors
    ///
    /// [`HostError::Config`] for a bad world, and [`HostError::FakeIsConfigured`] for a fake name
    /// that is also a configured world.
    pub fn open(self) -> Result<Host, HostError> {
        let Opened {
            mut store,
            worlds,
            global_rules,
            global_scripts,
            global_quote,
            ..
        } = Store::open_with_steps(
            self.dir.as_deref(),
            self.snapshot,
            self.server_check,
            Box::new({
                let devices = Arc::clone(&self.devices);
                move || devices.existing().ok()
            }),
            self.notices,
            self.steps,
        )?;
        if let Some(name) = self
            .fake_names
            .iter()
            .find(|name| worlds.iter().any(|world| world.name == **name))
        {
            return Err(HostError::FakeIsConfigured(name.clone()));
        }
        let declared: BTreeSet<WorldName> = self.fake_names.iter().cloned().collect();
        store.reserve(self.fake_names);
        let secrets = self
            .secrets
            .unwrap_or_else(|| Arc::new(SecretRouter::env_only()));
        Ok(Host {
            store,
            configured: worlds,
            declared,
            fakes: Vec::new(),
            global_rules,
            global_scripts,
            global_quote,
            recipe: Arc::new(WorldRecipe::new(Arc::clone(&secrets) as Secrets)),
            secrets,
            journal: self.journal,
            handlers: self.handlers,
            shown_dir: self.shown_dir,
            record: BTreeMap::new(),
            script_watch: self.script_watch,
            wait_for_restore: self.wait_for_restore,
            picture_file: self.picture_file,
            presence_file: self.presence_file,
            devices: self.devices,
        })
    }
}

/// A start of the host that failed.
#[derive(Debug, Error)]
pub enum HostError {
    /// A bad world in the configuration directory.
    #[error(transparent)]
    Config(#[from] ConfigError),
    /// A fake world whose name is also a configured world.
    #[error("{0}: the name is both a fake world and a configured world")]
    FakeIsConfigured(WorldName),
    /// A fake world whose name the builder did not get through [`HostBuilder::fake_names`].
    #[error("{0}: the fake world was not given to the builder as the name of a fake world")]
    UndeclaredFake(WorldName),
    /// A second fake world with the same name.
    #[error("{0}: the host already has a fake world with this name")]
    FakeAddedTwice(WorldName),
}

/// A fake world that waits for [`Host::serve`].
struct Fake {
    world: ResolvedWorld,
    password: Option<Secret>,
    transport: Arc<dyn Transport>,
}

/// An opened host: the store and the configured worlds, ready to serve.
pub struct Host {
    store: Store,
    configured: Vec<ResolvedWorld>,
    /// The names that the builder got as fake names.
    declared: BTreeSet<WorldName>,
    fakes: Vec<Fake>,
    global_rules: Rules,
    global_scripts: Vec<Script>,
    global_quote: Quote,
    recipe: Arc<WorldRecipe>,
    secrets: Arc<SecretRouter>,
    journal: Option<Arc<dyn Journal>>,
    handlers: Vec<Arc<dyn Handler>>,
    shown_dir: Option<String>,
    record: BTreeMap<WorldName, bool>,
    script_watch: bool,
    wait_for_restore: bool,
    picture_file: Option<PathBuf>,
    presence_file: Option<PathBuf>,
    devices: Arc<Devices>,
}

impl Host {
    /// The line rules of `global.toml` alone, which a fake world takes.
    #[must_use]
    pub fn global_rules(&self) -> &Rules {
        &self.global_rules
    }

    /// The scripts of `scripts/global` alone, which a fake world takes.
    #[must_use]
    pub fn global_scripts(&self) -> &[Script] {
        &self.global_scripts
    }

    /// The table `quote` of `global.toml` alone, which a fake world takes.
    #[must_use]
    pub fn global_quote(&self) -> &Quote {
        &self.global_quote
    }

    /// The secret store of the host.
    #[must_use]
    pub fn secrets(&self) -> &Arc<SecretRouter> {
        &self.secrets
    }

    /// The record of a restart: for each world in it, whether it connects at this start. A
    /// world that it does not name follows its own autoconnect.
    pub fn autoconnect(&mut self, record: BTreeMap<WorldName, bool>) {
        self.record = record;
    }

    /// Adds a fake world, which connects through `transport` with `password`. Its name must be
    /// one that the builder got through [`HostBuilder::fake_names`], so that `open` checked it
    /// against the configured worlds and the store protects it.
    ///
    /// # Errors
    ///
    /// [`HostError::UndeclaredFake`] for a name that the builder did not get, and
    /// [`HostError::FakeAddedTwice`] for a name that the host already has.
    pub fn add_world(
        &mut self,
        world: ResolvedWorld,
        password: Option<Secret>,
        transport: Arc<dyn Transport>,
    ) -> Result<(), HostError> {
        if !self.declared.contains(&world.name) {
            return Err(HostError::UndeclaredFake(world.name));
        }
        if self.fakes.iter().any(|fake| fake.world.name == world.name) {
            return Err(HostError::FakeAddedTwice(world.name));
        }
        self.fakes.push(Fake {
            world,
            password,
            transport,
        });
        Ok(())
    }

    /// Applies the record of a restart to each world, and serves on `socket` until `shutdown`
    /// resolves or the API accepts a stop or a restart through `control`. It connects the worlds
    /// and serves the API. At the end it stops each world and removes the socket file.
    ///
    /// # Errors
    ///
    /// [`ServeError::NoRestore`] if the server is to wait for a restore and its journal cannot take
    /// one, [`ServeError::WorldId`] if the journal cannot store the id of a world, and
    /// [`ServeError::Io`] with the path for an I/O error.
    pub async fn serve(
        self,
        socket: UnixSocket,
        control: Control,
        shutdown: impl Future<Output = ()> + Send + 'static,
    ) -> Result<Ending, ServeError> {
        let record = self.record;
        let as_before = |world: &mut ResolvedWorld| {
            if let Some(up) = record.get(&world.name) {
                world.autoconnect = *up;
            }
        };
        let journal = self.journal.unwrap_or_else(|| Arc::new(server_journal()));
        if self.wait_for_restore {
            serve::check_restore(journal.as_ref())?;
        }
        // Each world gets its id before a script loads, because a script reads the id.
        let ids = Arc::new(WorldIds::new(Arc::clone(&journal)));
        let id_of = |world: &WorldName| {
            ids.cell(world).map_err(|source| ServeError::WorldId {
                world: world.clone(),
                source,
            })
        };
        let configured = self
            .configured
            .into_iter()
            .map(|world| Ok((id_of(&world.name)?, world)))
            .collect::<Result<Vec<_>, ServeError>>()?;
        let fakes = self
            .fakes
            .into_iter()
            .map(|fake| Ok((id_of(&fake.world.name)?, fake)))
            .collect::<Result<Vec<_>, ServeError>>()?;
        let mut worlds: Vec<WorldSetup> = configured
            .into_iter()
            .map(|(id, mut world)| {
                as_before(&mut world);
                // The session records each script that does not load.
                self.store.setup_new(&self.recipe, world, id).0
            })
            .collect();
        worlds.extend(fakes.into_iter().map(|(id, mut fake)| {
            as_before(&mut fake.world);
            let load = load_scripts(&fake.world, &id);
            let transport = connect_step(fake.transport);
            let setup = WorldSetup::new(fake.world, fake.password, transport).with_id(id);
            with_hooks(setup, load.hooks, load.notes)
        }));
        let shown_journal = journal
            .file()
            .map_or_else(|| MEMORY.to_owned(), |file| file.display().to_string());
        let parts = Parts {
            worlds,
            store: Arc::new(self.store),
            recipe: self.recipe,
            ids,
            handlers: self.handlers,
            shown: Shown {
                config_dir: self.shown_dir,
                journal: shown_journal,
            },
            script_watch: self.script_watch,
            secrets: self.secrets,
            wait_for_restore: self.wait_for_restore,
            picture_file: self.picture_file,
            presence_file: self.presence_file,
            devices: self.devices,
        };
        serve::serve(socket, parts, Arc::new(control), shutdown).await
    }
}
