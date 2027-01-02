//! The configuration store: the client resolution, the revision and the reload.

use mu_config::layout::LayoutFile;
use mu_proto::__buffa::oneof::new_login::Password;
use mu_server::secrets::keychain::{Keychain, KeychainError, MemoryKeychain, NewItem};
use mu_server::secrets::{OnePasswordSettings, PasswordStore, SecretRouter, StoreKind};
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::sync::{Arc, Mutex as StdMutex};
use std::time::{Duration, SystemTime};

use mu_config::{DeviceName, Echo, Field, Kind, Os, SurfaceName};
use mu_core::world::{DirSnapshot, SnapEntry};
use mu_identity::endpoint::Sockets;
use mu_identity::key::{PrivateKey, PublicKey};
use mu_server::Scope;
use mu_server::devices::Devices;
use mu_server::devices::id::DeviceId;
use mu_server::devices::store::{DeviceFile, NewDevice};
use mu_server::devices::surface::{Existing, Surface, SurfaceId, SurfaceKey};
use mu_server::service::add_request;
use mu_server::store::{
    AddChange, AddWorld, ClientConfig, ClientPart, ConflictKind, Content, FieldSaved, FileVersion,
    Notice, SaveFrom, SettingsId, SettingsOf, Store, WorldChange, WriteError, framed,
    settings_path,
};
use proptest::prelude::*;

mod support;

const LAPTOP: &str = "01JG3ZK0A1B2C3D4E5F6G7H8JB";
const LAPTOP_FILE: &str = "clients/devices/01JG3ZK0A1B2C3D4E5F6G7H8JB.toml";
const DESK: &str = "01JG3ZK0A1B2C3D4E5F6G7H8JA";
const DESK_FILE: &str = "clients/devices/01JG3ZK0A1B2C3D4E5F6G7H8JA.toml";

/// The paired device `laptop` with the id [`LAPTOP`].
struct Laptop {
    dir: tempfile::TempDir,
    devices: Arc<Devices>,
    key: PublicKey,
}

impl Laptop {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("j.devices");
        let key = PrivateKey::generate().unwrap().public().clone();
        let device = NewDevice {
            name: DeviceName::new("laptop").unwrap(),
            key: key.clone(),
            scope: Scope::Play,
            paired_ms: 1,
        };
        DeviceFile::open_or_create(&path)
            .unwrap()
            .put(&device)
            .unwrap();
        let file = rusqlite::Connection::open(&path).unwrap();
        file.execute("UPDATE devices SET id = ?1", [LAPTOP])
            .unwrap();
        let devices = Devices::new(Some(path), None, Sockets::Loopback, "desk");
        Self {
            dir,
            devices: Arc::new(devices),
            key,
        }
    }

    fn settings(&self) -> SettingsOf {
        SettingsOf::device(&self.devices, DeviceId::parse(LAPTOP).unwrap())
    }

    /// Gives the device the surface `name`.
    fn surface(&self, name: &str) -> SurfaceKey {
        let surface = Surface {
            id: SurfaceId::generate(),
            device: DeviceId::parse(LAPTOP).unwrap(),
            name: SurfaceName::new(name).unwrap(),
        };
        self.file().add_surface(&surface).unwrap();
        surface.key()
    }

    fn file(&self) -> DeviceFile {
        let path = self.dir.path().join("j.devices");
        DeviceFile::open(&path).unwrap().unwrap()
    }

    /// The store of `root` that knows the device and its surfaces now, with its notices.
    fn store(&self, root: &Path) -> (Arc<Store>, Vec<Notice>) {
        let surfaces = self.file().surfaces().unwrap().into_iter();
        let names = Existing {
            devices: [(
                DeviceId::parse(LAPTOP).unwrap(),
                DeviceName::new("laptop").unwrap(),
            )]
            .into(),
            surfaces: surfaces
                .map(|surface| (surface.key(), surface.name))
                .collect(),
        };
        let opened = Store::open_with_steps(
            Some(root),
            DirSnapshot::take(root).unwrap(),
            Box::new(|_| Ok(())),
            Box::new(move || Some(names.clone())),
            Box::new(|_| {}),
            &[],
        )
        .unwrap();
        (Arc::new(opened.store), opened.notices)
    }

    /// Removes the device from the device file, as a revoke does first.
    fn revoke(&self) {
        self.file().remove(&self.key.hash()).unwrap();
    }
}

fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn part(root: &Path) -> ClientPart {
    ClientPart::new(&DirSnapshot::take(root).unwrap())
}

/// The settings of the device with the id `device`, if that is an id.
fn device_settings(device: &str) -> Option<SettingsId> {
    DeviceId::parse(device).map(SettingsId::Device)
}

fn client(root: &Path, device: &str) -> ClientConfig {
    part(root).resolve(Kind::Tui, Os::Linux, device_settings(device))
}

fn revision(root: &Path, device: &str) -> String {
    client(root, device).revision
}

fn source<'a>(config: &'a ClientConfig, path: &str) -> &'a str {
    config.sources.get(path).map_or("", String::as_str)
}

fn binding<'a>(config: &'a ClientConfig, key: &str) -> Option<&'a str> {
    config
        .bindings
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, entry)| entry.as_str())
}

/// Sets the mode 000 on `path`, and fails the test if the mode does not keep this process out,
/// as for root.
fn lock(path: &Path) {
    fs::set_permissions(path, fs::Permissions::from_mode(0o000)).unwrap();
    let locked = if path.is_dir() {
        fs::read_dir(path).is_err()
    } else {
        fs::read(path).is_err()
    };
    if !locked {
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    assert!(
        locked,
        "the mode 000 does not keep this user out: run the tests as a user that is not root"
    );
}

#[test]
fn the_device_wins() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "clients/global.toml", "echo = \"show\"\n");
    write(dir.path(), LAPTOP_FILE, "echo = \"hide\"\n");
    let config = client(dir.path(), LAPTOP);
    assert_eq!(
        (config.echo, source(&config, "echo")),
        (Echo::Hide, LAPTOP_FILE)
    );
}

#[test]
fn an_unset_echo_keeps_the_earlier_echo() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "clients/global.toml", "echo = \"hide\"\n");
    write(
        dir.path(),
        LAPTOP_FILE,
        "[keys]\n\"alt+n\" = \"world-next\"\n",
    );
    let config = client(dir.path(), LAPTOP);
    assert_eq!(
        (config.echo, source(&config, "echo")),
        (Echo::Hide, "clients/global.toml")
    );
}

#[test]
fn the_defaults_are_the_source_without_a_layer() {
    let dir = tempfile::tempdir().unwrap();
    let config = client(dir.path(), LAPTOP);
    assert_eq!(
        (config.echo, source(&config, "echo")),
        (Echo::Dim, "default")
    );
}

#[test]
fn keys_merge_key_by_key() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "clients/global.toml",
        "[keys]\n\"alt+n\" = \"world-next\"\n\"alt+p\" = \"world-prev\"\n",
    );
    write(
        dir.path(),
        "clients/os/linux.toml",
        "[keys]\n\"alt+p\" = \"none\"\n",
    );
    let config = client(dir.path(), LAPTOP);
    assert_eq!(
        [
            (binding(&config, "alt+n"), source(&config, "keys.alt+n")),
            (binding(&config, "alt+p"), source(&config, "keys.alt+p")),
        ],
        [
            (Some("world-next"), "clients/global.toml"),
            (Some("none"), "clients/os/linux.toml"),
        ]
    );
}

#[test]
fn each_default_key_is_in_the_reply() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), LAPTOP_FILE, "[keys]\n\"ctrl+g x\" = \"none\"\n");
    let config = client(dir.path(), LAPTOP);
    assert_eq!(
        (
            binding(&config, "alt+right"),
            source(&config, "keys.alt+right")
        ),
        (Some("world-next"), "default")
    );
    // A default key that clashes with a key of a layer is no key of the client.
    assert_eq!(binding(&config, "ctrl+g"), None);
    assert_eq!(config.sources.get("keys.ctrl+g"), None);
    assert_eq!(config.shadowed_keys, ["ctrl+g"]);
}

#[test]
fn a_table_with_no_way_out_gives_its_default_keys() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        LAPTOP_FILE,
        "[keys]\nf9 = \"help-toggle\"\n[keys.confirm]\nesc = \"none\"\ny = \"modal-run\"\n",
    );
    let config = client(dir.path(), LAPTOP);
    let keys: Vec<&str> = config
        .confirm_bindings
        .iter()
        .map(|(key, _)| key.as_str())
        .collect();
    assert_eq!(keys, ["enter", "esc", "space"]);
    assert_eq!(source(&config, "keys.confirm.esc"), "default");
    assert_eq!(config.sources.get("keys.confirm.y"), None);
    // The other tables of the layer still apply.
    assert_eq!(binding(&config, "f9"), Some("help-toggle"));
    assert_eq!(config.notices.len(), 1);
    let text = &config.notices[0].text;
    assert!(
        text.contains("keys.confirm") && !text.contains(LAPTOP_FILE),
        "{text}"
    );
}

#[test]
fn the_confirm_keys_merge_key_by_key() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "clients/global.toml",
        "[keys.confirm]\n\"y\" = \"modal-run\"\n\"q\" = \"modal-close\"\n",
    );
    write(
        dir.path(),
        LAPTOP_FILE,
        "[keys.confirm]\n\"y\" = \"none\"\n",
    );
    let config = client(dir.path(), LAPTOP);
    let pair = |key: &str, entry: &str| (key.to_owned(), entry.to_owned());
    assert_eq!(
        config.confirm_bindings,
        [
            pair("enter", "modal-run"),
            pair("esc", "modal-close"),
            pair("q", "modal-close"),
            pair("space", "modal-run"),
            pair("y", "none"),
        ]
    );
    assert_eq!(
        ["keys.confirm.q", "keys.confirm.y"].map(|field| source(&config, field)),
        ["clients/global.toml", LAPTOP_FILE]
    );
}

#[test]
fn two_names_across_layers_are_one_key() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "clients/global.toml",
        "[keys]\n\"ctrl+shift+z\" = \"client-quit\"\n",
    );
    write(
        dir.path(),
        LAPTOP_FILE,
        "[keys]\n\"shift+ctrl+z\" = \"none\"\n",
    );
    let config = client(dir.path(), LAPTOP);
    assert_eq!(
        (
            binding(&config, "ctrl+shift+z"),
            binding(&config, "shift+ctrl+z"),
            source(&config, "keys.ctrl+shift+z")
        ),
        (Some("none"), None, LAPTOP_FILE)
    );
}

#[test]
fn the_key_period_merges_as_one_key() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "clients/global.toml",
        "[keys]\n\"alt+.\" = \"client-quit\"\n",
    );
    write(
        dir.path(),
        LAPTOP_FILE,
        "[keys]\n\"alt+period\" = \"none\"\n",
    );
    let config = client(dir.path(), LAPTOP);
    assert_eq!(
        (
            binding(&config, "alt+period"),
            binding(&config, "alt+."),
            source(&config, "keys.alt+period")
        ),
        (Some("none"), None, LAPTOP_FILE)
    );
}

#[test]
fn a_bad_layer_adds_nothing() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "clients/global.toml", "echo = \"show\"\n");
    write(
        dir.path(),
        LAPTOP_FILE,
        "echo = \"hide\"\n[keys]\n\"alt+n\" = \"fly\"\n",
    );
    let config = client(dir.path(), LAPTOP);
    assert_eq!(
        (
            config.echo,
            binding(&config, "alt+n"),
            config.notices.len(),
            config.notices[0].path.as_str()
        ),
        (Echo::Show, None, 1, LAPTOP_FILE)
    );
}

#[test]
fn a_bad_layer_of_another_device_gives_no_notice() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), LAPTOP_FILE, "echo = \"loud\"\n");
    assert_eq!(client(dir.path(), DESK).notices, []);
}

#[test]
fn a_notice_holds_no_control_character() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "clients/glo\u{1b}bal.toml", "echo = \"show\"\n");
    let notices = part(dir.path()).notices();
    assert!(
        notices.len() == 1 && !notices[0].text.chars().any(char::is_control),
        "{notices:?}"
    );
}

#[test]
fn a_device_file_with_a_bad_name_is_a_notice() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "clients/devices/Laptop.toml",
        "echo = \"show\"\n",
    );
    let notices = part(dir.path()).notices();
    assert_eq!(
        notices.iter().map(|n| n.path.as_str()).collect::<Vec<_>>(),
        ["clients/devices/Laptop.toml"]
    );
}

#[test]
fn the_revision_ignores_other_devices() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), LAPTOP_FILE, "echo = \"hide\"\n");
    let before = revision(dir.path(), LAPTOP);
    write(dir.path(), DESK_FILE, "echo = \"show\"\n");
    assert_eq!(revision(dir.path(), LAPTOP), before);
}

#[test]
fn a_changed_layer_changes_the_revision() {
    let dir = tempfile::tempdir().unwrap();
    let before = revision(dir.path(), LAPTOP);
    write(dir.path(), LAPTOP_FILE, "echo = \"hide\"\n");
    assert_ne!(revision(dir.path(), LAPTOP), before);
}

#[test]
fn a_bad_layer_changes_the_revision() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), LAPTOP_FILE, "echo = \"hide\"\n");
    let before = revision(dir.path(), LAPTOP);
    write(dir.path(), LAPTOP_FILE, "echo = \"loud\"\n");
    assert_ne!(revision(dir.path(), LAPTOP), before);
}

#[test]
fn a_layer_that_holds_the_next_entry_changes_the_revision() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "clients/global.toml", "echo = \"show\"\n");
    write(dir.path(), "clients/kinds/tui.toml", "[keys]\n");
    let before = revision(dir.path(), LAPTOP);
    write(
        dir.path(),
        "clients/global.toml",
        "echo = \"show\"\nclients/kinds/tui.toml\0[keys]\n",
    );
    fs::remove_file(dir.path().join("clients/kinds/tui.toml")).unwrap();
    assert_ne!(revision(dir.path(), LAPTOP), before);
}

#[test]
fn an_unreadable_layer_changes_the_revision() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), LAPTOP_FILE, "");
    let before = revision(dir.path(), LAPTOP);
    let path = dir.path().join(LAPTOP_FILE);
    lock(&path);
    let after = client(dir.path(), LAPTOP);
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(
        after.revision != before && after.notices.len() == 1,
        "{after:?}"
    );
}

#[test]
fn an_unlistable_clients_directory_changes_the_revision() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("clients")).unwrap();
    let before = revision(dir.path(), LAPTOP);
    let clients = dir.path().join("clients");
    lock(&clients);
    let after = client(dir.path(), LAPTOP);
    fs::set_permissions(&clients, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(
        after.revision != before && after.notices.iter().any(|notice| notice.path == "clients"),
        "{after:?}"
    );
}

#[test]
fn a_file_at_a_layer_directory_changes_the_revision() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("clients/devices")).unwrap();
    let before = revision(dir.path(), LAPTOP);
    fs::remove_dir(dir.path().join("clients/devices")).unwrap();
    write(dir.path(), "clients/devices", "");
    let after = client(dir.path(), LAPTOP);
    assert!(
        after.revision != before
            && after
                .notices
                .iter()
                .any(|notice| notice.path == "clients/devices"),
        "{after:?}"
    );
}

#[test]
fn the_same_files_give_the_same_revision_and_store_hash() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), LAPTOP_FILE, "echo = \"hide\"\n");
    let (first, second) = (client(dir.path(), LAPTOP), client(dir.path(), LAPTOP));
    assert_eq!(
        (first.revision, first.store_hash),
        (second.revision, second.store_hash)
    );
}

/// One entry of a generated list: a path with bytes, or with the kind of a read error. The
/// small alphabet, with the tag bytes in it, makes two lists with one concatenation likely.
fn entry() -> impl Strategy<Value = (String, Result<Vec<u8>, String>)> {
    (
        "[a\\x00]{0,2}",
        prop_oneof![
            proptest::collection::vec(prop_oneof![Just(0_u8), Just(b'a')], 0..3).prop_map(Ok),
            "[a\\x00]{0,2}".prop_map(Err),
        ],
    )
}

fn input(list: &[(String, Result<Vec<u8>, String>)]) -> Vec<u8> {
    framed(list.iter().map(|(path, content)| {
        (
            path.as_str(),
            match content {
                Ok(bytes) => Content::Read(bytes),
                Err(kind) => Content::Unreadable(kind),
            },
        )
    }))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4096))]

    #[test]
    fn two_layer_lists_give_two_inputs(
        first in proptest::collection::vec(entry(), 0..3),
        second in proptest::collection::vec(entry(), 0..3),
    ) {
        prop_assume!(first != second);
        prop_assert_ne!(input(&first), input(&second));
    }
}

/// A directory with the world `alpha/aria`.
fn world_dir() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "games/alpha.toml",
        "extends = \"tinymux\"\nhost = \"localhost\"\nport = 4201\n",
    );
    write(dir.path(), "characters/alpha/aria.toml", "");
    dir
}

/// The store of `root`, whose check of `server.toml` refuses a file that holds `bad`.
fn open(root: &Path) -> Arc<Store> {
    let check = Box::new(|entry: Option<&SnapEntry>| match entry {
        Some(SnapEntry::File(bytes)) if bytes.windows(3).any(|w| w == b"bad") => {
            Err("server.toml: telemetry: bad".to_owned())
        }
        _ => Ok(()),
    });
    let opened = Store::open(
        Some(root),
        DirSnapshot::take(root).unwrap(),
        check,
        Box::new(|_| {}),
    )
    .unwrap();
    Arc::new(opened.store)
}

fn laptop(store: &Store) -> ClientConfig {
    store
        .client()
        .resolve(Kind::Tui, Os::Linux, device_settings(LAPTOP))
}

#[test]
fn open_resolves_the_worlds_and_returns_the_notices() {
    let dir = world_dir();
    write(dir.path(), "clients/extra.toml", "echo = \"show\"\n");
    let reported = Arc::new(StdMutex::new(Vec::new()));
    let sink = Arc::clone(&reported);
    let opened = Store::open(
        Some(dir.path()),
        DirSnapshot::take(dir.path()).unwrap(),
        Box::new(|_| Ok(())),
        Box::new(move |notice| sink.lock().unwrap().push(notice.path.clone())),
    )
    .unwrap();
    assert_eq!(
        (
            opened.worlds.len(),
            opened
                .notices
                .iter()
                .map(|n| n.path.as_str())
                .collect::<Vec<_>>(),
            reported.lock().unwrap().clone()
        ),
        (
            1,
            vec!["clients/extra.toml"],
            vec!["clients/extra.toml".to_owned()]
        )
    );
}

#[test]
fn a_bad_world_stops_open() {
    let dir = world_dir();
    write(dir.path(), "characters/alpha/aria.toml", "port = 0\n");
    let opened = Store::open(
        Some(dir.path()),
        DirSnapshot::take(dir.path()).unwrap(),
        Box::new(|_| Ok(())),
        Box::new(|_| {}),
    );
    assert!(opened.is_err());
}

#[tokio::test]
async fn a_reload_swaps_the_client_layers() {
    let dir = world_dir();
    let store = open(dir.path());
    let watch = store.watch();
    let before = laptop(&store);
    write(dir.path(), "clients/global.toml", "echo = \"hide\"\n");
    let reloaded = store.reload().await;
    let after = laptop(&store);
    assert_eq!(
        (
            reloaded.notices.is_empty(),
            watch.has_changed().unwrap(),
            after.echo,
            after.store_hash != before.store_hash
        ),
        (true, true, Echo::Hide, true)
    );
}

#[tokio::test]
async fn a_reload_with_no_change_sends_no_value() {
    let dir = world_dir();
    let store = open(dir.path());
    let watch = store.watch();
    store.reload().await;
    assert!(!watch.has_changed().unwrap());
}

#[tokio::test]
async fn a_reload_with_no_engine_lists_no_world() {
    let dir = world_dir();
    let store = open(dir.path());
    write(
        dir.path(),
        "games/beta.toml",
        "extends = \"tinymux\"\nhost = \"localhost\"\nport = 4201\n",
    );
    write(dir.path(), "characters/beta/bryn.toml", "");
    let reloaded = store.reload().await;
    assert_eq!(
        (reloaded.notices.len(), reloaded.restart, reloaded.worlds),
        (0, vec![], vec![])
    );
}

#[tokio::test]
async fn a_reload_reports_a_bad_world_file() {
    let dir = world_dir();
    let store = open(dir.path());
    write(dir.path(), "characters/alpha/aria.toml", "port = 0\n");
    write(dir.path(), "clients/global.toml", "echo = \"hide\"\n");
    let reloaded = store.reload().await;
    assert_eq!(
        (
            reloaded
                .notices
                .iter()
                .map(|n| n.path.as_str())
                .collect::<Vec<_>>(),
            reloaded.notices[0].text.contains("port"),
            laptop(&store).echo
        ),
        (vec!["characters/alpha/aria.toml"], true, Echo::Hide)
    );
}

#[tokio::test]
async fn a_reload_reports_two_bad_world_files() {
    let dir = world_dir();
    write(dir.path(), "characters/alpha/ann.toml", "");
    let store = open(dir.path());
    write(dir.path(), "characters/alpha/aria.toml", "port = 0\n");
    write(dir.path(), "characters/alpha/ann.toml", "port = 0\n");
    let reloaded = store.reload().await;
    assert_eq!(
        reloaded
            .notices
            .iter()
            .map(|n| n.path.as_str())
            .collect::<Vec<_>>(),
        ["characters/alpha/ann.toml", "characters/alpha/aria.toml"]
    );
}

#[tokio::test]
async fn a_reload_reports_a_bad_game_once() {
    let dir = world_dir();
    write(dir.path(), "characters/alpha/ann.toml", "");
    let store = open(dir.path());
    write(
        dir.path(),
        "games/alpha.toml",
        "extends = \"tinymux\"\nport = 0\n",
    );
    let reloaded = store.reload().await;
    assert_eq!(
        reloaded
            .notices
            .iter()
            .map(|n| n.path.as_str())
            .collect::<Vec<_>>(),
        ["games/alpha.toml"]
    );
}

#[tokio::test]
async fn a_reload_reports_two_stray_files() {
    let dir = world_dir();
    let store = open(dir.path());
    write(dir.path(), "worlds.toml", "");
    write(dir.path(), "games/Beta.toml", "");
    let reloaded = store.reload().await;
    assert_eq!(
        reloaded
            .notices
            .iter()
            .map(|n| n.path.as_str())
            .collect::<Vec<_>>(),
        ["games/Beta.toml", "worlds.toml"]
    );
}

#[tokio::test]
async fn a_reload_reports_a_bad_server_file() {
    let dir = world_dir();
    let store = open(dir.path());
    write(dir.path(), "server.toml", "bad\n");
    let reloaded = store.reload().await;
    assert_eq!(
        reloaded
            .notices
            .iter()
            .map(|n| n.path.as_str())
            .collect::<Vec<_>>(),
        ["server.toml"]
    );
}

#[tokio::test]
async fn a_reload_lists_a_changed_server_file() {
    let dir = world_dir();
    write(dir.path(), "server.toml", "");
    let store = open(dir.path());
    write(dir.path(), "server.toml", "[telemetry]\n");
    assert_eq!(store.reload().await.restart, ["server.toml"]);
}

#[tokio::test]
async fn a_second_reload_lists_a_changed_server_file_again() {
    let dir = world_dir();
    write(dir.path(), "server.toml", "");
    let store = open(dir.path());
    write(dir.path(), "server.toml", "[telemetry]\n");
    write(dir.path(), "characters/alpha/aria.toml", "port = 4202\n");
    store.reload().await;
    assert_eq!(store.reload().await.restart, ["server.toml"]);
}

// The writes of the store.

use mu_server::write::edit_field;

#[tokio::test]
async fn a_write_that_makes_a_bad_layer_is_refused() {
    let dir = world_dir();
    write(dir.path(), LAPTOP_FILE, "echo = \"show\"\n");
    let store = open(dir.path());
    // The file changes after the server read it, and no reload ran. So the store still holds a
    // good layer, and the text on the disk is a bad one.
    write(
        dir.path(),
        LAPTOP_FILE,
        "[server]\nconnect_wait_seconds = 2\n",
    );
    let error = store
        .use_layout(Laptop::new().settings(), "default", None)
        .await
        .expect_err("the edited text is a bad layer")
        .to_string();
    assert!(error.contains(LAPTOP_FILE), "{error}");
    let text = fs::read_to_string(dir.path().join(LAPTOP_FILE)).unwrap();
    assert_eq!(text, "[server]\nconnect_wait_seconds = 2\n");
}

#[tokio::test]
async fn a_use_sets_the_layout_of_the_device() {
    let dir = world_dir();
    write(
        dir.path(),
        "clients/layouts/bare.toml",
        "place = [\"output\", \"editor below main\"]\n",
    );
    let store = open(dir.path());
    store
        .use_layout(Laptop::new().settings(), "bare", None)
        .await
        .expect("the use");
    assert_eq!(laptop(&store).layout_name, "bare");
}

/// One line of a device layer that the edit must keep.
fn kept_line() -> impl Strategy<Value = String> {
    prop_oneof![
        "# [a-z ]{0,20}",
        Just(String::new()),
        Just("echo = \"show\"".to_owned()),
        Just("echo = \"hide\" # quiet".to_owned()),
    ]
}

proptest! {
    #[test]
    fn a_device_write_keeps_each_other_line(
        top in prop::collection::vec(kept_line(), 0..6),
        keys in prop::collection::vec("\"alt\\+[a-z]\" = \"world-next\"", 0..3),
        entries in prop::collection::vec("[b-z][a-z]{0,6} = \"focus\"( # [a-z]{1,5})?", 0..3),
        key in prop_oneof![Just("alpha/aria"), Just("alpha")],
        set_layout in any::<bool>(),
    ) {
        let mut lines = top;
        if !keys.is_empty() {
            lines.push("[keys]".to_owned());
            lines.extend(keys);
        }
        if !entries.is_empty() {
            lines.push("[world-layouts]".to_owned());
            lines.extend(entries);
        }
        let mut text = lines.join("\n");
        text.push('\n');
        prop_assume!(text.parse::<toml_edit::DocumentMut>().is_ok());
        let path = if set_layout { "layout".to_owned() } else { format!("world-layouts.{key}") };
        let field: Field = path.parse().expect("a field");
        let set = edit_field(&text, &field, Some(&toml::Value::from("default")));
        prop_assert!(matches!(set, Ok(Some(_))), "{:?}", set);
        let set = set.expect("checked").expect("checked");
        // Each line of the old text is in the new text, in its order.
        let mut rest = set.lines();
        for line in text.lines() {
            prop_assert!(rest.any(|each| each == line), "{:?} is gone from {:?}", line, set);
        }
        // The removal gives the old lines back. The header of a new table stays.
        let removed = edit_field(&set, &field, None).expect("the removal").expect("a change");
        let mut wanted: Vec<&str> = text.lines().filter(|line| !line.is_empty()).collect();
        if !set_layout && !wanted.contains(&"[world-layouts]") {
            wanted.push("[world-layouts]");
        }
        let found: Vec<&str> = removed.lines().filter(|line| !line.is_empty()).collect();
        prop_assert_eq!(found, wanted);
    }
}

// A request is checked before the first write.

const BAD_LAYER: &str = "echo = ";

fn lines_of(lines: &[&str]) -> LayoutFile {
    LayoutFile {
        place: lines.iter().map(ToString::to_string).collect(),
        ..LayoutFile::default()
    }
}

#[tokio::test]
async fn a_refused_save_writes_no_layout_file() {
    let dir = world_dir();
    write(dir.path(), LAPTOP_FILE, BAD_LAYER);
    let store = open(dir.path());
    let error = store
        .save_layout(
            "mine",
            lines_of(&["output", "editor below main"]),
            None,
            Some(Laptop::new().settings()),
            None,
            SaveFrom::default(),
        )
        .await
        .expect_err("the device layer is bad")
        .to_string();
    assert!(error.contains(LAPTOP_FILE), "{error}");
    assert!(!dir.path().join("clients/layouts/mine.toml").exists());
}

#[tokio::test]
async fn a_refused_save_keeps_the_old_layout_file() {
    let text = "place = [\"editor\"]\n";
    let (dir, store, version) = with_mine(text).await;
    write(dir.path(), LAPTOP_FILE, BAD_LAYER);
    let plan = lines_of(&["output", "editor below main"]);
    let error = store
        .save_layout(
            "mine",
            plan,
            Some(version),
            Some(Laptop::new().settings()),
            None,
            SaveFrom::default(),
        )
        .await
        .expect_err("the device layer is bad")
        .to_string();
    assert!(error.contains(LAPTOP_FILE), "{error}");
    assert_eq!(mine_of(&dir), text);
}

#[tokio::test]
async fn an_edit_of_a_file_with_a_bad_name_gives_its_notice() {
    use mu_config::layout::{BlockName, Change};
    let dir = world_dir();
    write(
        dir.path(),
        "clients/layouts/Mine.toml",
        "place = [\"output\"]\n",
    );
    let notice = part(dir.path())
        .notices()
        .into_iter()
        .find(|notice| notice.path == "clients/layouts/Mine.toml")
        .expect("a notice of the file");
    let store = open(dir.path());
    let hide = Change::Hide(BlockName::new("tabs").expect("a name"));
    let error = store
        .edit_layout("Mine", hide, Laptop::new().settings(), None, false)
        .await
        .expect_err("Mine is no layout name")
        .to_string();
    assert!(error.contains(&notice.text), "{error}");
}

#[tokio::test]
async fn a_refused_edit_of_a_built_in_layout_writes_no_layout_file() {
    use mu_config::layout::{BlockName, Change};
    let dir = world_dir();
    write(dir.path(), LAPTOP_FILE, BAD_LAYER);
    let store = open(dir.path());
    let hide = Change::Hide(BlockName::new("tabs").expect("a name"));
    store
        .edit_layout("default", hide, Laptop::new().settings(), None, false)
        .await
        .expect_err("the device layer is bad");
    assert!(
        !dir.path()
            .join("clients/layouts")
            .join("laptop.toml")
            .exists()
    );
}

#[tokio::test]
async fn a_device_file_that_the_server_cannot_read_writes_no_layout_file() {
    let dir = world_dir();
    write(dir.path(), LAPTOP_FILE, "echo = \"show\"\n");
    let store = open(dir.path());
    // The device file becomes a directory after the server read it. The store reads the layer
    // before its first write, so the failure comes before the layout file.
    fs::remove_file(dir.path().join(LAPTOP_FILE)).unwrap();
    fs::create_dir(dir.path().join(LAPTOP_FILE)).unwrap();
    store
        .save_layout(
            "mine",
            lines_of(&["output", "editor below main"]),
            None,
            Some(Laptop::new().settings()),
            None,
            SaveFrom::default(),
        )
        .await
        .expect_err("the device file is a directory");
    assert!(!dir.path().join("clients/layouts/mine.toml").exists());
}

#[tokio::test]
async fn a_save_stores_the_lines_as_mu_writes_them() {
    let dir = world_dir();
    let store = open(dir.path());
    store
        .save_layout(
            "mine",
            lines_of(&["  output  ", "editor   below   main"]),
            None,
            None,
            None,
            SaveFrom::default(),
        )
        .await
        .expect("the save");
    let text = fs::read_to_string(dir.path().join("clients/layouts/mine.toml")).unwrap();
    assert!(text.contains("\"output\""), "{text}");
    assert!(text.contains("\"editor below main\""), "{text}");
}

#[tokio::test]
async fn a_line_over_256_characters_is_refused() {
    let dir = world_dir();
    let store = open(dir.path());
    let long = format!("editor{}", " ".repeat(251));
    assert_eq!(long.chars().count(), 257);
    let error = store
        .save_layout(
            "mine",
            lines_of(&[&long]),
            None,
            None,
            None,
            SaveFrom::default(),
        )
        .await
        .expect_err("a long line")
        .to_string();
    assert!(error.contains("256"), "{error}");
    assert!(!dir.path().join("clients/layouts/mine.toml").exists());
}

#[tokio::test]
async fn a_key_with_a_part_over_64_characters_is_refused() {
    let dir = world_dir();
    let store = open(dir.path());
    let key = format!("{}/{}", "a".repeat(64), "b".repeat(65));
    let error = store
        .use_layout(Laptop::new().settings(), "default", Some(&key))
        .await
        .expect_err("a long part")
        .to_string();
    assert!(error.contains("64"), "{error}");
    assert!(!dir.path().join(LAPTOP_FILE).exists());
}

#[tokio::test]
async fn a_removal_of_an_entry_that_is_not_there_is_refused() {
    let dir = world_dir();
    let store = open(dir.path());
    let error = store
        .use_layout(Laptop::new().settings(), "", Some("alpha/ari"))
        .await
        .expect_err("no such entry")
        .to_string();
    assert!(error.contains("alpha/ari"), "{error}");
    assert!(!dir.path().join(LAPTOP_FILE).exists());
}

#[tokio::test]
async fn a_use_of_a_bad_layout_file_says_what_is_wrong() {
    let dir = world_dir();
    write(
        dir.path(),
        "clients/layouts/mine.toml",
        "place = [\"output\"]\n",
    );
    let store = open(dir.path());
    let error = store
        .use_layout(Laptop::new().settings(), "mine", None)
        .await
        .expect_err("a plan with no editor")
        .to_string();
    assert!(error.contains("clients/layouts/mine.toml"), "{error}");
    assert!(error.contains("editor"), "{error}");
}

// A link and the permissions of a file.

#[tokio::test]
async fn a_write_to_a_linked_device_file_keeps_the_link() {
    let dir = world_dir();
    let outside = tempfile::tempdir().expect("a directory");
    let real = outside.path().join("laptop.toml");
    fs::write(&real, "# shared\necho = \"show\"\n").unwrap();
    fs::create_dir_all(dir.path().join("clients/devices")).unwrap();
    let link = dir.path().join(LAPTOP_FILE);
    std::os::unix::fs::symlink(&real, &link).expect("a link");
    let store = open(dir.path());
    store
        .use_layout(Laptop::new().settings(), "default", None)
        .await
        .expect("the write");
    assert!(link.is_symlink());
    let text = fs::read_to_string(&real).unwrap();
    assert!(text.contains("# shared"), "{text}");
    assert!(text.contains("layout = \"default\""), "{text}");
}

#[tokio::test]
async fn a_write_keeps_the_permissions_of_the_file() {
    let dir = world_dir();
    write(dir.path(), LAPTOP_FILE, "echo = \"show\"\n");
    let file = dir.path().join(LAPTOP_FILE);
    fs::set_permissions(&file, fs::Permissions::from_mode(0o640)).unwrap();
    let store = open(dir.path());
    store
        .use_layout(Laptop::new().settings(), "default", None)
        .await
        .expect("the write");
    assert_eq!(
        fs::metadata(&file).unwrap().permissions().mode() & 0o777,
        0o640
    );
}

#[test]
fn an_error_of_a_text_that_is_no_toml_holds_no_part_of_the_text() {
    let error = edit_field(
        "echo = \"show\"\npassword hunter2\n",
        &Field::Plain("layout"),
        Some(&toml::Value::from("default")),
    )
    .expect_err("no TOML");
    assert!(!error.contains("hunter2"), "{error}");
    assert!(error.contains("line 2"), "{error}");
}

// The later checks of a call, a link to something that is no file, and a call that goes away.

#[tokio::test]
async fn a_save_that_makes_a_good_layer_bad_writes_no_layout_file() {
    let dir = world_dir();
    write(dir.path(), LAPTOP_FILE, "echo = \"show\"\n");
    let store = open(dir.path());
    // The layer on the disk changes after the server read it. The edit of this text gives a
    // bad layer, which only the check after the edit finds.
    write(
        dir.path(),
        LAPTOP_FILE,
        "[server]\nconnect_wait_seconds = 2\n",
    );
    store
        .save_layout(
            "mine",
            lines_of(&["output", "editor below main"]),
            None,
            Some(Laptop::new().settings()),
            None,
            SaveFrom::default(),
        )
        .await
        .expect_err("the edited text is a bad layer");
    assert!(!dir.path().join("clients/layouts/mine.toml").exists());
}

#[tokio::test]
async fn a_save_to_settings_that_link_to_nothing_writes_no_layout_file() {
    let dir = world_dir();
    write(dir.path(), LAPTOP_FILE, "echo = \"show\"\n");
    let store = open(dir.path());
    // The file changes after the server read it, so only the read of the save finds the link.
    let settings = dir.path().join(LAPTOP_FILE);
    std::fs::remove_file(&settings).unwrap();
    std::os::unix::fs::symlink(dir.path().join("gone.toml"), &settings).unwrap();
    let error = store
        .save_layout(
            "mine",
            lines_of(&["output", "editor below main"]),
            None,
            Some(Laptop::new().settings()),
            None,
            SaveFrom::default(),
        )
        .await
        .expect_err("the settings are a link to nothing");
    assert!(error.to_string().contains(LAPTOP_FILE), "{error}");
    assert!(!dir.path().join("clients/layouts/mine.toml").exists());
}

#[tokio::test]
async fn a_refused_call_makes_no_directory() {
    let dir = world_dir();
    let store = open(dir.path());
    store
        .use_layout(Laptop::new().settings(), "", Some("alpha/ari"))
        .await
        .expect_err("no such entry");
    assert!(!dir.path().join("clients").exists());
}

#[tokio::test]
async fn a_save_with_no_directory_for_the_settings_makes_no_directory() {
    for name in ["a file", "a link to nothing"] {
        let dir = world_dir();
        std::fs::create_dir(dir.path().join("clients")).unwrap();
        let devices = dir.path().join("clients/devices");
        if name == "a file" {
            std::fs::write(&devices, "").unwrap();
        } else {
            std::os::unix::fs::symlink("gone", &devices).unwrap();
        }
        let store = open(dir.path());
        let error = store
            .save_layout(
                "mine",
                lines_of(&["output", "editor below main"]),
                None,
                None,
                None,
                SaveFrom::default(),
            )
            .await
            .expect_err(name);
        assert!(error.to_string().contains("clients/devices"), "{error}");
        assert!(!dir.path().join("clients/layouts").exists(), "{name}");
    }
}

#[tokio::test]
async fn a_removal_of_a_missing_entry_is_refused_for_each_form_of_the_file() {
    // The file has no final newline, CRLF line ends, or an empty table.
    for text in [
        "layout = \"default\"",
        "layout = \"default\"\r\necho = \"show\"\r\n",
        "layout = \"default\"\n\n[world-layouts]\n",
    ] {
        let dir = world_dir();
        write(dir.path(), LAPTOP_FILE, text);
        let store = open(dir.path());
        store
            .use_layout(Laptop::new().settings(), "", Some("alpha/aria"))
            .await
            .expect_err("no such entry");
        let after = fs::read_to_string(dir.path().join(LAPTOP_FILE)).unwrap();
        assert_eq!(after, text);
    }
}

#[tokio::test]
async fn a_link_to_a_directory_is_not_written() {
    let dir = world_dir();
    let outside = tempfile::tempdir().expect("a directory");
    fs::write(outside.path().join("keep.txt"), "keep").unwrap();
    fs::create_dir_all(dir.path().join("clients/layouts")).unwrap();
    let link = dir.path().join("clients/layouts/mine.toml");
    std::os::unix::fs::symlink(outside.path(), &link).expect("a link");
    let store = open(dir.path());
    let error = store
        .save_layout(
            "mine",
            lines_of(&["output", "editor below main"]),
            None,
            None,
            None,
            SaveFrom::default(),
        )
        .await
        .expect_err("a link to a directory")
        .to_string();
    assert!(error.contains("clients/layouts/mine.toml"), "{error}");
    assert!(error.contains("no regular file"), "{error}");
    // The error holds no path outside the configuration directory.
    assert!(
        !error.contains(&outside.path().display().to_string()),
        "{error}"
    );
    assert!(link.is_symlink());
    assert_eq!(
        fs::read_to_string(outside.path().join("keep.txt")).unwrap(),
        "keep"
    );
}

#[tokio::test]
async fn a_link_to_nothing_is_not_written() {
    let dir = world_dir();
    fs::create_dir_all(dir.path().join("clients/layouts")).unwrap();
    let link = dir.path().join("clients/layouts/mine.toml");
    std::os::unix::fs::symlink(dir.path().join("gone.toml"), &link).expect("a link");
    let store = open(dir.path());
    let error = store
        .save_layout(
            "mine",
            lines_of(&["output", "editor below main"]),
            None,
            None,
            None,
            SaveFrom::default(),
        )
        .await
        .expect_err("a link to nothing")
        .to_string();
    assert!(error.contains("a link to nothing"), "{error}");
    assert!(!dir.path().join("gone.toml").exists());
}

// The version that a save names.

const MINE: &str = "clients/layouts/mine.toml";
const TWO_LINES: &[&str] = &["output", "editor below main"];

/// Saves the layout `mine` with `lines` over the version `base`.
async fn save_mine(
    store: &Arc<Store>,
    lines: &[&str],
    base: Option<FileVersion>,
) -> Result<FileVersion, WriteError> {
    store
        .save_layout(
            "mine",
            lines_of(lines),
            base,
            None,
            None,
            SaveFrom::default(),
        )
        .await
}

/// The kind of the conflict that `result` holds.
fn conflict(result: Result<FileVersion, WriteError>) -> ConflictKind {
    match result {
        Err(WriteError::Conflict(conflict)) if conflict.name.as_str() == "mine" => conflict.kind,
        other => panic!("no conflict of mine: {other:?}"),
    }
}

fn mine_of(dir: &tempfile::TempDir) -> String {
    fs::read_to_string(dir.path().join(MINE)).expect("the layout file")
}

/// A store whose layout `mine` is the text `text`, and the version of it. The store can lack the
/// layout because the file is bad, so the version comes from a refused save.
async fn with_mine(text: &str) -> (tempfile::TempDir, Arc<Store>, FileVersion) {
    let dir = world_dir();
    write(dir.path(), MINE, text);
    let store = open(dir.path());
    let ConflictKind::Exists(version) = conflict(save_mine(&store, TWO_LINES, None).await) else {
        panic!("the file exists");
    };
    (dir, store, version)
}

#[tokio::test]
async fn a_save_with_the_last_version_lands() {
    let dir = world_dir();
    let store = open(dir.path());
    let first = save_mine(&store, TWO_LINES, None).await.expect("the first");
    save_mine(&store, &["output", "editor above main"], Some(first))
        .await
        .expect("the second");
    assert!(mine_of(&dir).contains("editor above main"));
}

#[tokio::test]
async fn a_save_from_an_older_version_is_refused() {
    let (dir, store, old) = with_mine("place = [\"editor\"]\n").await;
    let tabs = ["output", "editor below main", "tabs at top"];
    let newer = save_mine(&store, &tabs, Some(old.clone()))
        .await
        .expect("the first client");
    let refused = save_mine(&store, TWO_LINES, Some(old)).await;
    assert_eq!(conflict(refused), ConflictKind::Changed(newer));
    assert!(mine_of(&dir).contains("tabs at top"));
}

#[tokio::test]
async fn a_save_over_a_hand_edit_is_refused() {
    let text = "place = [\"output\", \"editor below main\"]\n";
    let (dir, store, version) = with_mine(text).await;
    let edited = "place = [\"output\", \"editor below main\", \"tabs at top\"]\n";
    write(dir.path(), MINE, edited);
    let refused = save_mine(&store, &["output", "editor above main"], Some(version)).await;
    assert!(matches!(conflict(refused), ConflictKind::Changed(_)));
    assert_eq!(mine_of(&dir), edited);
    // The refused save read the directory again.
    let (layouts, _) = store.client().layouts();
    let served = layouts.iter().find(|layout| layout.name == "mine");
    assert!(served.is_some_and(|mine| mine.plan.place.contains(&"tabs at top".to_owned())));
}

#[tokio::test]
async fn a_save_with_no_version_replaces_nothing() {
    let text = "place = [\"output\", \"editor above main\"]\n";
    let (dir, store, version) = with_mine(text).await;
    let refused = save_mine(&store, TWO_LINES, None).await;
    assert_eq!(conflict(refused), ConflictKind::Exists(version));
    assert_eq!(mine_of(&dir), text);
}

#[tokio::test]
async fn a_bad_file_has_a_version_too() {
    let (dir, store, version) = with_mine("place = ").await;
    assert_eq!(mine_of(&dir), "place = ");
    save_mine(&store, TWO_LINES, Some(version))
        .await
        .expect("a save that names the version");
    assert!(mine_of(&dir).contains("editor below main"));
}

#[tokio::test]
async fn a_save_of_a_gone_layout_is_refused() {
    let (dir, store, version) = with_mine("place = [\"editor\"]\n").await;
    fs::remove_file(dir.path().join(MINE)).expect("the file");
    let refused = save_mine(&store, TWO_LINES, Some(version)).await;
    assert_eq!(conflict(refused), ConflictKind::Gone);
    assert!(!dir.path().join(MINE).exists());
}

#[tokio::test]
async fn a_refused_version_leaves_the_device_file() {
    let (dir, store, _) = with_mine("place = [\"editor\"]\n").await;
    let refused = store
        .save_layout(
            "mine",
            lines_of(TWO_LINES),
            None,
            Some(Laptop::new().settings()),
            None,
            SaveFrom::default(),
        )
        .await;
    assert!(matches!(conflict(refused), ConflictKind::Exists(_)));
    assert!(!dir.path().join(LAPTOP_FILE).exists());
}

#[tokio::test]
async fn two_saves_at_the_same_time() {
    let (dir, store, version) = with_mine("place = [\"editor\"]\n").await;
    let contents = [
        ["output", "editor above main"],
        ["output", "editor below main"],
    ];
    let [first, second] = contents.each_ref().map(|lines| {
        let base = Some(version.clone());
        save_mine(&store, lines, base)
    });
    let (first, second) = tokio::join!(first, second);
    let landed = match (first, second) {
        (Ok(version), refused) | (refused, Ok(version)) => {
            assert_eq!(conflict(refused), ConflictKind::Changed(version.clone()));
            version
        }
        other => panic!("no save landed: {other:?}"),
    };
    let (layouts, _) = store.client().layouts();
    let served = layouts.iter().find(|layout| layout.name == "mine");
    assert_eq!(
        served.and_then(|mine| mine.version.clone()),
        Some(landed),
        "{}",
        mine_of(&dir)
    );
}

#[tokio::test]
async fn a_save_to_a_fifo_is_refused() {
    let dir = world_dir();
    fs::create_dir_all(dir.path().join("clients/layouts")).unwrap();
    let status = std::process::Command::new("mkfifo")
        .arg(dir.path().join(MINE))
        .status()
        .expect("mkfifo");
    assert!(status.success());
    let store = open(dir.path());
    let error = save_mine(&store, TWO_LINES, None)
        .await
        .expect_err("a FIFO")
        .to_string();
    assert!(
        error.contains(MINE) && error.contains("no regular file"),
        "{error}"
    );
}

#[tokio::test]
async fn a_save_to_a_socket_is_refused() {
    let dir = world_dir();
    fs::create_dir_all(dir.path().join("clients/layouts")).unwrap();
    // The path of a socket has a short limit, so the socket is made in a shorter place.
    let short = dir.path().join("s");
    let _socket = std::os::unix::net::UnixListener::bind(&short).expect("a socket");
    fs::rename(&short, dir.path().join(MINE)).unwrap();
    let store = open(dir.path());
    let error = save_mine(&store, TWO_LINES, None)
        .await
        .expect_err("a socket")
        .to_string();
    assert!(
        error.contains(MINE) && error.contains("no regular file"),
        "{error}"
    );
}

#[tokio::test]
async fn a_save_to_a_file_that_the_server_cannot_read_is_refused() {
    let dir = world_dir();
    let text = "place = [\"editor\"]\n";
    write(dir.path(), MINE, text);
    let path = dir.path().join(MINE);
    lock(&path);
    let store = open(dir.path());
    let result = save_mine(&store, TWO_LINES, None).await;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(
        matches!(&result, Err(WriteError::Failed(error)) if error.contains(MINE)),
        "{result:?}"
    );
    assert_eq!(mine_of(&dir), text);
}

#[tokio::test]
async fn a_write_whose_caller_goes_away_still_ends_with_a_reload() {
    let dir = world_dir();
    let store = open(dir.path());
    let mut watch = store.watch();
    let before = watch.borrow_and_update().store_hash().to_owned();
    {
        let save = store.save_layout(
            "mine",
            lines_of(&["output", "editor below main"]),
            None,
            None,
            None,
            SaveFrom::default(),
        );
        tokio::pin!(save);
        // One poll starts the write. The caller then drops the call, as a call with a
        // deadline that ends does.
        tokio::select! {
            biased;
            _ = &mut save => {}
            () = std::future::ready(()) => {}
        }
    }
    // The store still writes the file and reads the directory again.
    watch.changed().await.expect("the store lives");
    assert_ne!(watch.borrow().store_hash(), before);
    assert!(dir.path().join("clients/layouts/mine.toml").exists());
}

#[test]
fn the_reply_names_each_shadowed_key() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "clients/global.toml",
        "[keys]\n\"leader f\" = \"help-toggle\"\n",
    );
    write(
        dir.path(),
        LAPTOP_FILE,
        "[keys]\n\"leader f n\" = \"none\"\n",
    );
    let config = client(dir.path(), LAPTOP);
    assert_eq!(
        (
            config.shadowed_keys.as_slice(),
            binding(&config, "leader f"),
            binding(&config, "leader f n")
        ),
        (&["leader f".to_owned()][..], None, Some("none"))
    );
}

/// An engine with no world, and the setup of a world with no transport.
fn engine() -> (mu_core::Portal, Arc<mu_server::WorldRecipe>) {
    let journal = mu_core::MemoryJournal::new(64).unwrap();
    let portal = mu_core::Portal::start(Arc::new(journal), Vec::new(), Vec::new());
    (portal, Arc::new(mu_server::WorldRecipe::offline()))
}

/// A write side with no store, as on a server with no Keychain and no `[secrets]`.
fn no_store() -> Arc<dyn PasswordStore> {
    Arc::new(SecretRouter::env_only())
}

fn add_of(world: &str, extends: Option<&str>) -> AddWorld {
    AddWorld::new(
        world.parse().unwrap(),
        Some("localhost".to_owned()),
        Some(4201),
        None,
        extends.map(str::to_owned),
        None,
    )
    .unwrap()
}

#[test]
fn the_api_refuses_a_password_without_its_value() {
    let request = mu_proto::AddWorldRequest {
        world: "alpha/aria".to_owned(),
        login: Some(mu_proto::NewLogin {
            name: "Aria".to_owned(),
            password: Some(Password::Secret("hunter2-not-a-ref".to_owned())),
            ..Default::default()
        })
        .into(),
        ..Default::default()
    };
    let error = add_request(request).unwrap_err();
    let message = error.message.unwrap_or_default();
    assert_eq!(error.code, connectrpc::ErrorCode::InvalidArgument);
    assert!(message.contains("env:<NAME>"), "{message}");
    assert!(!message.contains("hunter2"), "{message}");
}

#[test]
fn the_api_refuses_an_empty_type() {
    let request = mu_proto::AddWorldRequest {
        world: "alpha/aria".to_owned(),
        extends: Some(String::new()),
        ..Default::default()
    };
    let error = add_request(request).unwrap_err();
    assert_eq!(
        (error.code, error.message.unwrap_or_default()),
        (
            connectrpc::ErrorCode::InvalidArgument,
            "extends: the type has no name".to_owned()
        )
    );
}

/// The request of an import for the world `alpha/bryn` on `localhost:4201`, with `change`.
fn import_of(change: impl FnOnce(&mut mu_proto::AddWorldRequest)) -> AddWorld {
    let mut request = mu_proto::AddWorldRequest {
        world: "alpha/bryn".to_owned(),
        host: Some("localhost".to_owned()),
        port: Some(4201),
        ..Default::default()
    };
    change(&mut request);
    add_request(request).unwrap()
}

/// The result of the add of `request` in `dir`.
async fn added(dir: &Path, request: AddWorld) -> Result<Vec<String>, WriteError> {
    let (portal, new_world) = engine();
    open(dir)
        .add_world(portal, new_world, no_store(), request)
        .await
        .map(|added| added.written)
}

const PIN: &str = "AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB";

#[tokio::test]
async fn an_add_writes_the_settings_of_a_new_game_and_its_character() {
    let dir = tempfile::tempdir().unwrap();
    let request = import_of(|request| {
        request.extends = Some("tinymux".to_owned());
        request.tls = Some(true);
        request.tls_pin = Some(PIN.to_owned());
        request.charset = Some("ISO-8859-1".to_owned());
        request.autoconnect = true;
        request.anti_idle = Some(mu_proto::NewAntiIdle {
            command: "@@".to_owned(),
            seconds: 900,
            ..Default::default()
        })
        .into();
        request.login = Some(mu_proto::NewLogin {
            name: "Bryn".to_owned(),
            password: Some(Password::Secret("env:BRYN_PW".to_owned())),
            template: Some("co \"{login}\" {password}".to_owned()),
            ..Default::default()
        })
        .into();
    });
    added(dir.path(), request).await.unwrap();
    let snapshot = DirSnapshot::take(dir.path()).unwrap();
    let load = mu_core::world::WorldLoad::of(&snapshot);
    let world = &load.worlds()[0];
    let login = world.login.as_ref().unwrap();
    assert_eq!(
        (
            world.tls.pin().map(|pin| pin.to_string()),
            world.charset.name(),
            world.autoconnect,
            login.template(),
            world.anti_idle.mode(),
            world.anti_idle.command(),
            world.anti_idle.seconds(),
        ),
        (
            Some(PIN.to_owned()),
            "ISO-8859-1",
            true,
            "co \"{login}\" {password}",
            mu_core::AntiIdleMode::Idle,
            Some("@@"),
            900,
        )
    );
}

#[tokio::test]
async fn an_add_to_a_game_compares_the_character_set_and_the_pin_that_it_gets() {
    // The game has no `charset`, so it is the `utf-8` of its type, and no pin.
    for (charset, pin, refused) in [
        (None, None, None),
        (Some("utf-8"), None, None),
        (Some("UTF-8"), None, None),
        (Some("iso-8859-1"), None, Some("charset")),
        (None, Some(PIN), Some("tls.pin")),
    ] {
        let dir = world_dir();
        let request = import_of(|request| {
            request.charset = charset.map(str::to_owned);
            request.tls_pin = pin.map(str::to_owned);
        });
        let result = added(dir.path(), request).await;
        match refused {
            None => assert!(result.is_ok(), "{charset:?}: {result:?}"),
            Some(field) => assert!(
                matches!(&result, Err(WriteError::Refused(text))
                    if text.starts_with(&format!("games/alpha.toml: {field} is "))),
                "{field}: {result:?}"
            ),
        }
    }
    // A game with a pin takes a request with none.
    let dir = world_dir();
    write(
        dir.path(),
        "games/alpha.toml",
        &format!(
            "extends = \"tinymux\"\nhost = \"localhost\"\nport = 4201\n[tls]\npin = \"{PIN}\"\n"
        ),
    );
    added(dir.path(), import_of(|_| {})).await.unwrap();
}

/// A change that makes a good `AddWorld` request bad.
type Spoil = Box<dyn Fn(&mut mu_proto::AddWorldRequest)>;

#[test]
fn the_api_refuses_a_setting_that_a_file_cannot_hold() {
    let login = |template: &str| {
        Some(mu_proto::NewLogin {
            name: "Bryn".to_owned(),
            password: Some(Password::Secret("env:BRYN_PW".to_owned())),
            template: Some(template.to_owned()),
            ..Default::default()
        })
    };
    let anti_idle = |command: &str, seconds: u32| {
        Some(mu_proto::NewAntiIdle {
            command: command.to_owned(),
            seconds,
            ..Default::default()
        })
    };
    let cases: [(&str, Spoil); 6] = [
        ("tls.pin", Box::new(|r| r.tls_pin = Some("AB".to_owned()))),
        (
            "charset",
            Box::new(|r| r.charset = Some("cp437".to_owned())),
        ),
        (
            "login.template",
            Box::new(move |r| r.login = login("connect {login}").into()),
        ),
        (
            "anti_idle.command",
            Box::new(move |r| r.anti_idle = anti_idle("", 60).into()),
        ),
        (
            "anti_idle.seconds",
            Box::new(move |r| r.anti_idle = anti_idle("@@", 0).into()),
        ),
        (
            "anti_idle.seconds",
            Box::new(move |r| r.anti_idle = anti_idle("@@", 86_401).into()),
        ),
    ];
    for (field, change) in cases {
        let mut request = mu_proto::AddWorldRequest {
            world: "alpha/bryn".to_owned(),
            ..Default::default()
        };
        change(&mut request);
        let error = add_request(request).unwrap_err();
        let message = error.message.unwrap_or_default();
        assert_eq!(error.code, connectrpc::ErrorCode::InvalidArgument);
        assert!(message.contains(field), "{field}: {message}");
    }
}

#[tokio::test]
async fn a_world_write_with_no_root_is_refused() {
    let opened = Store::open(
        None,
        DirSnapshot::default(),
        Box::new(|_| Ok(())),
        Box::new(|_| {}),
    )
    .unwrap();
    let store = Arc::new(opened.store);
    let (portal, new_world) = engine();
    let add = store
        .add_world(
            portal.clone(),
            Arc::clone(&new_world),
            no_store(),
            add_of("alpha/aria", Some("tinymux")),
        )
        .await
        .unwrap_err();
    let aria = "alpha/aria".parse().unwrap();
    let remove = store
        .remove_world(portal, new_world, no_store(), aria, None)
        .await
        .unwrap_err();
    for error in [add, remove] {
        assert_eq!(
            error,
            WriteError::Refused("the server has no configuration directory".to_owned())
        );
    }
}

#[tokio::test]
async fn a_character_write_that_fails_deletes_the_new_game() {
    let dir = world_dir();
    let store = open(dir.path());
    // A directory of the characters of `beta` that keeps a write out.
    let locked = dir.path().join("characters/beta");
    fs::create_dir_all(&locked).unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o500)).unwrap();
    assert!(
        fs::write(locked.join("probe"), "").is_err(),
        "mode 0500 keeps no write out, as for root"
    );
    let (portal, new_world) = engine();
    let error = store
        .add_world(
            portal.clone(),
            new_world,
            no_store(),
            add_of("beta/bryn", Some("tinymux")),
        )
        .await
        .unwrap_err();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(
        matches!(&error, WriteError::Failed(text) if text.starts_with("characters/beta/bryn.toml: ")),
        "{error:?}"
    );
    assert!(!dir.path().join("games/beta.toml").exists());
    assert_eq!(portal.worlds().len(), 0);
}

#[tokio::test]
async fn a_remove_drops_the_notice_of_its_file() {
    let dir = world_dir();
    let store = open(dir.path());
    let (portal, new_world) = engine();
    // Bad files written by hand after the start, then read by a reload.
    write(dir.path(), "characters/alpha/bad.toml", "port = 0\n");
    write(dir.path(), "characters/alpha/odd.toml", "port = 0\n");
    store.apply(portal.clone(), Arc::clone(&new_world)).await;
    let paths = |store: &Store| -> Vec<String> {
        laptop(store)
            .notices
            .iter()
            .map(|notice| notice.path.clone())
            .collect()
    };
    assert_eq!(
        paths(&store),
        ["characters/alpha/bad.toml", "characters/alpha/odd.toml"]
    );
    // The server does not list the world of this file, so the remove has no id.
    let bad = "alpha/bad".parse().unwrap();
    store
        .remove_world(portal, new_world, no_store(), bad, None)
        .await
        .unwrap();
    assert_eq!(paths(&store), ["characters/alpha/odd.toml"]);
}

/// A router with no Keychain and no store, as on a server with no `[secrets]`.
fn no_secrets() -> Arc<SecretRouter> {
    Arc::new(SecretRouter::env_only())
}

/// The path of each entry under `root`, with the bytes of each file.
fn tree(root: &Path) -> Vec<(String, Option<Vec<u8>>)> {
    fn walk(root: &Path, dir: &Path, entries: &mut Vec<(String, Option<Vec<u8>>)>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.strip_prefix(root).unwrap().display().to_string();
            if path.is_dir() {
                entries.push((name, None));
                walk(root, &path, entries);
            } else {
                entries.push((name, Some(fs::read(&path).unwrap())));
            }
        }
    }
    let mut entries = Vec::new();
    walk(root, root, &mut entries);
    entries.sort();
    entries
}

/// An engine on `journal`, with no world.
fn engine_on(journal: Arc<dyn mu_core::Journal>) -> (mu_core::Portal, Arc<mu_server::WorldRecipe>) {
    let portal = mu_core::Portal::start(journal, Vec::new(), Vec::new());
    (portal, Arc::new(mu_server::WorldRecipe::offline()))
}

/// Adds `world` of `store` to `portal`, as the start of the server does.
async fn list(
    store: &Store,
    portal: &mu_core::Portal,
    recipe: &mu_server::WorldRecipe,
    world: &mu_core::WorldName,
) {
    let applied = store.applied_world(world).await.unwrap();
    portal.add(recipe.setup(applied)).await.unwrap();
}

/// Renames `old` to `new` in `store`, on an engine with `journal` and the passwords of
/// `secrets`. The rename is for the id that `journal` gives the name `old`.
async fn renamed(
    store: &Arc<Store>,
    journal: Arc<dyn mu_core::Journal>,
    secrets: Arc<SecretRouter>,
    (old, new): (&str, &str),
) -> Result<mu_server::store::WorldRenamed, WriteError> {
    let old: mu_core::WorldName = old.parse().unwrap();
    let id = journal.world_id(&old).unwrap();
    let (portal, recipe) = engine_on(journal);
    store
        .rename_world(
            portal,
            recipe,
            secrets,
            (id, old, new.parse().unwrap()),
            false,
            || {},
        )
        .await
}

/// An event of `world`.
fn event_of(world: &str) -> mu_core::NewEvent {
    mu_core::NewEvent {
        world: world.parse().unwrap(),
        kind: mu_core::EventKind::Line,
        source: mu_core::Source::Game,
        text: "earlier".to_owned(),
        depth: 0,
        metadata: mu_core::Metadata::default(),
        streams: mu_config::stream::Streams::main(),
        ways: mu_config::Ways::NONE,
    }
}

/// One rename that the store refuses.
struct Refusal {
    /// The files that the store opens, after the files of [`world_dir`].
    opened: &'static [(&'static str, &'static str)],
    /// The files that the user writes after the open.
    late: &'static [(&'static str, &'static str)],
    worlds: (&'static str, &'static str),
    /// A part of the error.
    names: &'static str,
}

const MADE_ITEM: &str = "[login]\nname = \"Aria\"\nsecret = \"keychain:mu/alpha/aria\"\n";

const REFUSALS: &[Refusal] = &[
    Refusal {
        opened: &[],
        late: &[],
        worlds: ("alpha/nobody", "alpha/bryn"),
        names: "alpha/nobody",
    },
    Refusal {
        opened: &[],
        late: &[],
        worlds: ("alpha/aria", "alpha/aria"),
        names: "has this name already",
    },
    Refusal {
        opened: &[("characters/alpha/ann.toml", "")],
        late: &[],
        worlds: ("alpha/aria", "alpha/ann"),
        names: "alpha/ann: the world exists",
    },
    Refusal {
        opened: &[],
        late: &[("characters/alpha/bryn.toml", "")],
        worlds: ("alpha/aria", "alpha/bryn"),
        names: "characters/alpha/bryn.toml",
    },
    Refusal {
        opened: &[],
        late: &[("scripts/characters/alpha/bryn/a.lua", "")],
        worlds: ("alpha/aria", "alpha/bryn"),
        names: "scripts/characters/alpha/bryn",
    },
    Refusal {
        opened: &[(
            "games/beta.toml",
            "extends = \"tinymux\"\nhost = \"b.example.org\"\nport = 4201\n",
        )],
        late: &[],
        worlds: ("alpha/aria", "beta/aria"),
        names: "host",
    },
    Refusal {
        opened: &[],
        late: &[("clients/global.toml", "[world-layouts")],
        worlds: ("alpha/aria", "alpha/bryn"),
        names: "clients/global.toml",
    },
    Refusal {
        opened: &[],
        late: &[("clients/layouts/old.toml", "place = [\"banana\"]\n")],
        worlds: ("alpha/aria", "alpha/bryn"),
        names: "clients/layouts/old.toml",
    },
    Refusal {
        opened: &[("characters/alpha/aria.toml", MADE_ITEM)],
        late: &[],
        worlds: ("alpha/aria", "alpha/bryn"),
        names: "no store for passwords",
    },
    Refusal {
        opened: &[],
        late: &[],
        worlds: ("alpha/aria", "alpha/gil"),
        names: "history",
    },
];

#[tokio::test]
async fn a_refused_rename_changes_nothing() {
    for refusal in REFUSALS {
        let dir = world_dir();
        for (path, text) in refusal.opened {
            write(dir.path(), path, text);
        }
        let store = open(dir.path());
        for (path, text) in refusal.late {
            write(dir.path(), path, text);
        }
        // The journal holds the history of an earlier world `alpha/gil`.
        let journal = Arc::new(mu_core::MemoryJournal::new(64).unwrap());
        mu_core::Journal::append(&*journal, &event_of("alpha/gil")).unwrap();
        let before = tree(dir.path());
        let error = renamed(&store, journal, no_secrets(), refusal.worlds)
            .await
            .unwrap_err();
        let WriteError::Refused(text) = &error else {
            panic!("{:?}: {error:?}", refusal.worlds);
        };
        assert!(text.contains(refusal.names), "{:?}: {text}", refusal.worlds);
        assert_eq!(tree(dir.path()), before, "{:?}", refusal.worlds);
    }
}

/// A journal in memory that fails each rename. If `loses_ids` is set, it also fails each question
/// for the id of a world after the first rename, until it heals.
struct NoRename {
    journal: mu_core::MemoryJournal,
    loses_ids: bool,
    /// Runs in each read of the events of a world. A rename makes this read after it planned the
    /// edits of the files, and before it writes the first one.
    on_read: Box<dyn Fn() + Send + Sync>,
    /// Runs in each rename, which comes after the writes of the files.
    on_rename: Box<dyn Fn() + Send + Sync>,
    has_lost: std::sync::atomic::AtomicBool,
}

impl NoRename {
    fn new(loses_ids: bool) -> Arc<Self> {
        Self::with_hooks(loses_ids, || {}, || {})
    }

    fn with_hooks(
        loses_ids: bool,
        on_read: impl Fn() + Send + Sync + 'static,
        on_rename: impl Fn() + Send + Sync + 'static,
    ) -> Arc<Self> {
        Arc::new(Self {
            journal: mu_core::MemoryJournal::new(64).unwrap(),
            loses_ids,
            on_read: Box::new(on_read),
            on_rename: Box::new(on_rename),
            has_lost: std::sync::atomic::AtomicBool::new(false),
        })
    }

    /// Each question for an id works from now on.
    fn heal(&self) {
        self.has_lost
            .store(false, std::sync::atomic::Ordering::SeqCst);
    }

    fn disk_full() -> mu_core::JournalError {
        mu_core::JournalError::Failed(Box::new(std::io::Error::other("the disk is full")))
    }
}

impl mu_core::Journal for NoRename {
    fn append(&self, event: &mu_core::NewEvent) -> Result<mu_core::Event, mu_core::JournalError> {
        self.journal.append(event)
    }

    fn read(
        &self,
        from: mu_core::Seq,
        limit: usize,
    ) -> Result<mu_core::Page, mu_core::JournalError> {
        self.journal.read(from, limit)
    }

    fn read_world(
        &self,
        world: &mu_core::WorldName,
        from: mu_core::Seq,
        limit: usize,
    ) -> Result<Vec<mu_core::Event>, mu_core::JournalError> {
        (self.on_read)();
        self.journal.read_world(world, from, limit)
    }

    fn search(
        &self,
        request: &mu_core::SearchRequest,
    ) -> Result<mu_core::SearchPage, mu_core::JournalError> {
        self.journal.search(request)
    }

    fn rename_world(
        &self,
        _old: &mu_core::WorldName,
        _new: &mu_core::WorldName,
    ) -> Result<(), mu_core::JournalError> {
        (self.on_rename)();
        self.has_lost
            .store(self.loses_ids, std::sync::atomic::Ordering::SeqCst);
        Err(Self::disk_full())
    }

    fn world_id(&self, world: &mu_core::WorldName) -> Result<mu_core::Ulid, mu_core::JournalError> {
        if self.has_lost.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(Self::disk_full());
        }
        self.journal.world_id(world)
    }

    fn worlds(
        &self,
    ) -> Result<std::collections::BTreeMap<mu_core::Ulid, mu_core::WorldName>, mu_core::JournalError>
    {
        self.journal.worlds()
    }

    fn open(
        &self,
        from: mu_core::Seq,
        limit: usize,
    ) -> Result<mu_core::Opened, mu_core::JournalError> {
        self.journal.open(from, limit)
    }

    fn set_streams(
        &self,
        world: &mu_core::WorldName,
        change: &mu_core::StreamsChange,
    ) -> Result<(), mu_core::JournalError> {
        self.journal.set_streams(world, change)
    }

    fn stream_rules(
        &self,
        world: &mu_core::WorldName,
    ) -> Result<Option<mu_core::Fingerprint>, mu_core::JournalError> {
        self.journal.stream_rules(world)
    }

    fn stream_versions(&self) -> &mu_core::StreamVersions {
        self.journal.stream_versions()
    }

    fn last(&self) -> mu_core::Seq {
        self.journal.last()
    }

    fn journal_id(&self) -> mu_core::Ulid {
        self.journal.journal_id()
    }
}

#[tokio::test]
async fn a_rename_calls_back_before_the_new_world_is_there() {
    let dir = world_dir();
    let store = open(dir.path());
    let journal = Arc::new(mu_core::MemoryJournal::new(64).unwrap());
    let (old, new): (mu_core::WorldName, mu_core::WorldName) =
        ("alpha/aria".parse().unwrap(), "beta/bryn".parse().unwrap());
    let id = mu_core::Journal::world_id(journal.as_ref(), &old).unwrap();
    let (portal, recipe) = engine_on(journal);
    let (engine, world) = (portal.clone(), new.clone());
    let (tell, told) = tokio::sync::oneshot::channel();
    let renamed = move || tell.send(engine.state(&world).is_ok()).unwrap();
    store
        .rename_world(
            portal.clone(),
            recipe,
            no_secrets(),
            (id, old, new.clone()),
            false,
            renamed,
        )
        .await
        .unwrap();
    assert!(!told.await.unwrap());
    assert!(portal.state(&new).is_ok());
}

#[tokio::test]
async fn a_journal_that_refuses_the_rename_undoes_the_files() {
    let dir = world_dir();
    let store = open(dir.path());
    write(
        dir.path(),
        "scripts/characters/alpha/aria/a.lua",
        "-- of aria\n",
    );
    write(
        dir.path(),
        "clients/global.toml",
        "[world-layouts]\n\"alpha/aria\" = \"default\"\n",
    );
    write(dir.path(), "clients/layouts/two.toml", OF_ARIA);
    let before = tree(dir.path());
    let journal = NoRename::new(false);
    let error = renamed(&store, journal, no_secrets(), ("alpha/aria", "beta/bryn"))
        .await
        .unwrap_err();
    let WriteError::Failed(text) = &error else {
        panic!("{error:?}");
    };
    assert!(
        text.contains("the journal failed: the disk is full")
            && text.contains("the server undid each step before it"),
        "{text}"
    );
    assert_eq!(tree(dir.path()), before);
    let old = "alpha/aria".parse().unwrap();
    assert!(store.applied_world(&old).await.is_some());
}

/// A layout file whose output `comms` shows the world `alpha/aria`.
const OF_ARIA: &str = "place = [\"output\", \"editor below main\", \"output as comms right of main\"]\n\n[outputs.comms]\nworlds = [\"alpha/aria\"]\n";

#[tokio::test]
async fn a_hand_edit_during_the_rename_stays() {
    let dir = world_dir();
    let store = open(dir.path());
    write(dir.path(), "clients/layouts/two.toml", OF_ARIA);
    let edited = format!("# of a person\n{OF_ARIA}");
    let (path, text) = (dir.path().join("clients/layouts/two.toml"), edited.clone());
    let journal = NoRename::with_hooks(false, move || fs::write(&path, &text).unwrap(), || {});
    let error = renamed(&store, journal, no_secrets(), ("alpha/aria", "alpha/bryn"))
        .await
        .unwrap_err();
    let WriteError::Failed(text) = &error else {
        panic!("{error:?}");
    };
    assert!(
        text.contains("clients/layouts/two.toml: the file changed during the rename"),
        "{text}"
    );
    let read = |path: &str| fs::read_to_string(dir.path().join(path)).ok();
    assert_eq!(read("clients/layouts/two.toml"), Some(edited));
    assert_eq!(
        (
            read("characters/alpha/aria.toml"),
            read("characters/alpha/bryn.toml")
        ),
        (Some(String::new()), None)
    );
}

#[tokio::test]
async fn a_hand_edit_before_the_undo_stays() {
    let dir = world_dir();
    let store = open(dir.path());
    write(dir.path(), "clients/layouts/two.toml", OF_ARIA);
    let edited = "place = [\"output\"]\n";
    let path = dir.path().join("clients/layouts/two.toml");
    let journal = NoRename::with_hooks(false, || {}, move || fs::write(&path, edited).unwrap());
    let error = renamed(&store, journal, no_secrets(), ("alpha/aria", "alpha/bryn"))
        .await
        .unwrap_err();
    let WriteError::Failed(text) = &error else {
        panic!("{error:?}");
    };
    assert!(
        text.contains("the undo left clients/layouts/two.toml: the file changed after the rename"),
        "{text}"
    );
    let read = |path: &str| fs::read_to_string(dir.path().join(path)).ok();
    assert_eq!(
        (
            read("clients/layouts/two.toml").as_deref(),
            read("characters/alpha/aria.toml").as_deref(),
            read("characters/alpha/bryn.toml")
        ),
        (Some(edited), Some(""), None)
    );
}

#[tokio::test]
async fn a_locked_client_directory_refuses_the_rename() {
    let surfaces = format!("clients/surfaces/{LAPTOP}");
    let places = [
        "clients",
        "clients/devices",
        "clients/layouts",
        "clients/surfaces",
        &surfaces,
    ];
    for locked in places {
        let dir = world_dir();
        write(dir.path(), &format!("{surfaces}/{DESK}.toml"), "");
        write(dir.path(), "clients/layouts/two.toml", OF_ARIA);
        write(
            dir.path(),
            LAPTOP_FILE,
            "[world-layouts]\n\"alpha/aria\" = \"two\"\n",
        );
        let store = open(dir.path());
        let path = dir.path().join(locked);
        lock(&path);
        let journal = Arc::new(mu_core::MemoryJournal::new(64).unwrap());
        let result = renamed(&store, journal, no_secrets(), ("alpha/aria", "alpha/bryn")).await;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        let Err(WriteError::Refused(text)) = &result else {
            panic!("{locked}: {result:?}");
        };
        assert!(text.starts_with(&format!("{locked}: ")), "{text}");
        assert!(dir.path().join("characters/alpha/aria.toml").exists());
        assert!(!dir.path().join("characters/alpha/bryn.toml").exists());
    }
}

#[tokio::test]
async fn a_failed_rename_keeps_no_step() {
    let dir = world_dir();
    write(dir.path(), "clients/layouts/mine.toml", OF_ARIA);
    write(dir.path(), LAPTOP_FILE, "layout = \"mine\"\n");
    let store = open(dir.path());
    let journal = NoRename::new(false);
    renamed(&store, journal, no_secrets(), ("alpha/aria", "beta/bryn"))
        .await
        .unwrap_err();
    // The part of the clients takes the steps at a read of the directory.
    store.reload().await;
    let config = laptop(&store);
    assert_eq!(config.layout_name, "mine");
    assert_eq!(config.layout_steps, []);
}

#[tokio::test]
async fn an_undo_that_cannot_add_the_world_again() {
    let dir = world_dir();
    let store = open(dir.path());
    let journal = NoRename::new(true);
    let old: mu_core::WorldName = "alpha/aria".parse().unwrap();
    let id = mu_core::Journal::world_id(&*journal, &old).unwrap();
    let (portal, recipe) = engine_on(journal.clone());
    list(&store, &portal, &recipe, &old).await;
    let error = store
        .rename_world(
            portal.clone(),
            Arc::clone(&recipe),
            no_secrets(),
            (id, old.clone(), "beta/bryn".parse().unwrap()),
            false,
            || {},
        )
        .await
        .unwrap_err();
    let WriteError::Failed(text) = &error else {
        panic!("{error:?}");
    };
    assert!(
        text.contains(
            "the undo left the world alpha/aria out of the server until the next mu config \
             reload: the journal failed: the disk is full"
        ),
        "{text}"
    );
    assert!(portal.state(&old).is_err());

    journal.heal();
    store.apply(portal.clone(), recipe).await;
    assert_eq!(portal.ids().get(&old), Some(id));
}

/// A Keychain in memory that asks `ids` for the id of `world` in each write, as a call of the
/// API can do while a rename runs. For a world with no cell, `ids` keeps its read of the journal.
struct AsksIds {
    keychain: MemoryKeychain,
    ids: Arc<mu_core::WorldIds>,
    world: mu_core::WorldName,
    /// For each write, whether the world had a cell, and the id that `ids` gave.
    answers: StdMutex<Vec<(bool, Option<mu_core::Ulid>)>>,
}

impl Keychain for AsksIds {
    fn get(&self, service: &str, account: &str) -> Result<mu_core::Secret, KeychainError> {
        self.keychain.get(service, account)
    }

    fn set(&self, service: &str, account: &str, item: &NewItem<'_>) -> Result<(), KeychainError> {
        let has_cell = self.ids.known(&self.world).is_some();
        let answer = (has_cell, self.ids.held(&self.world));
        self.answers.lock().unwrap().push(answer);
        self.keychain.set(service, account, item)
    }

    fn delete(&self, service: &str, account: &str) -> Result<(), KeychainError> {
        self.keychain.delete(service, account)
    }

    fn names(&self, service: &str) -> Result<Vec<String>, KeychainError> {
        self.keychain.names(service)
    }
}

#[tokio::test]
async fn a_rename_ends_a_read_of_the_ids_from_before_the_move() {
    let dir = world_dir();
    write(
        dir.path(),
        "characters/alpha/aria.toml",
        "[login]\nname = \"Aria\"\nsecret = \"keychain:mu/alpha/aria\"\n",
    );
    let store = open(dir.path());
    let journal = Arc::new(mu_core::MemoryJournal::new(64).unwrap());
    let (old, new): (mu_core::WorldName, mu_core::WorldName) =
        ("alpha/aria".parse().unwrap(), "alpha/bryn".parse().unwrap());
    let id = mu_core::Journal::world_id(&*journal, &old).unwrap();
    let (portal, recipe) = engine_on(journal);
    list(&store, &portal, &recipe, &old).await;
    let keychain = MemoryKeychain::new();
    let item = NewItem {
        password: "made-up-pass",
        label: "aria",
        comment: "",
    };
    keychain.set("mu", "alpha/aria", &item).unwrap();
    let keychain = Arc::new(AsksIds {
        keychain,
        ids: Arc::clone(portal.ids()),
        world: old.clone(),
        answers: StdMutex::default(),
    });
    let secrets = SecretRouter::new(Some(keychain.clone()), OnePasswordSettings::default())
        .unwrap()
        .with_store(Some(StoreKind::Keychain));
    store
        .rename_world(
            portal.clone(),
            recipe,
            Arc::new(secrets),
            (id, old.clone(), new.clone()),
            false,
            || {},
        )
        .await
        .unwrap();
    // The registry read the journal after the world left the list and before the id moved.
    assert_eq!(*keychain.answers.lock().unwrap(), [(false, Some(id))]);
    assert_eq!(
        (portal.ids().held(&old), portal.ids().held(&new)),
        (None, Some(id))
    );
}

#[tokio::test]
async fn a_rename_keeps_a_keychain_item_of_the_user() {
    let dir = world_dir();
    write(
        dir.path(),
        "characters/alpha/aria.toml",
        "[login]\nname = \"Aria\"\nsecret = \"keychain:games/aria\"\n",
    );
    let store = open(dir.path());
    let keychain = Arc::new(MemoryKeychain::new());
    let item = NewItem {
        password: "made-up-pass",
        label: "aria",
        comment: "",
    };
    keychain.set("games", "aria", &item).unwrap();
    let held: Arc<dyn Keychain> = keychain.clone();
    let secrets = SecretRouter::new(Some(held), OnePasswordSettings::default())
        .unwrap()
        .with_store(Some(StoreKind::Keychain));
    let journal = Arc::new(mu_core::MemoryJournal::new(64).unwrap());
    renamed(
        &store,
        journal,
        Arc::new(secrets),
        ("alpha/aria", "alpha/bryn"),
    )
    .await
    .unwrap();
    assert_eq!(
        (
            keychain
                .get("games", "aria")
                .map(|secret| secret.expose().to_owned()),
            keychain.get("mu", "alpha/aria").is_err(),
            keychain.get("mu", "alpha/bryn").is_err(),
        ),
        (Ok("made-up-pass".to_owned()), true, true)
    );
}

use mu_server::write::{move_key, rename_in_keys, rename_in_worlds, secret_of, with_secret};

/// One line of a layout file that a rename of `alpha/aria` to `beta/bryn` keeps, and that can
/// stand before a table of an output or in it.
fn kept_layout_line() -> impl Strategy<Value = String> {
    prop_oneof![
        "# [a-z/ ]{0,20}",
        Just("# alpha/aria".to_owned()),
        Just(String::new()),
    ]
}

/// A pattern of a list `worlds`, as a layout file holds it.
fn pattern_text() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("alpha/aria".to_owned()),
        Just("Alpha/ARIA".to_owned()),
        Just("alpha/*".to_owned()),
        Just("alpha/ari?".to_owned()),
        "[a-z]{1,6}/[a-z]{1,6}",
    ]
}

/// The table of the output `name` with the list `patterns`, in one of the forms of a table. It
/// gives the lines, and the same lines after the rename of `alpha/aria` to `beta/bryn`.
fn output_lines(name: &str, form: u8, patterns: &[String]) -> [Vec<String>; 2] {
    let lines = |patterns: &[String]| match form {
        0 => vec![
            format!("[outputs.{name}]"),
            format!("worlds = [{}]  # alpha/aria", patterns.join(", ")),
        ],
        1 => {
            let mut lines = vec![format!("[outputs.{name}]"), "worlds = [".to_owned()];
            lines.extend(
                patterns
                    .iter()
                    .map(|each| format!("  {each}, # alpha/aria")),
            );
            lines.push("]".to_owned());
            lines
        }
        _ => vec![
            "[outputs]".to_owned(),
            format!("{name} = {{ worlds = [{}] }}", patterns.join(", ")),
        ],
    };
    let quoted = |each: &String| format!("\"{each}\"");
    let new = |each: &String| {
        if each.eq_ignore_ascii_case("alpha/aria") {
            "\"beta/bryn\"".to_owned()
        } else {
            quoted(each)
        }
    };
    let old: Vec<_> = patterns.iter().map(quoted).collect();
    let renamed: Vec<_> = patterns.iter().map(new).collect();
    [lines(&old), lines(&renamed)]
}

proptest! {
    #[test]
    fn a_rename_in_a_layout_keeps_each_other_line(
        top in prop::collection::vec(kept_layout_line(), 0..4),
        form in 0..3_u8,
        patterns in prop::collection::vec(pattern_text(), 1..5),
        end in prop::collection::vec(kept_layout_line(), 0..4),
    ) {
        let [old, new] = output_lines("comms", form, &patterns).map(|output| {
            let lines = [top.clone(), output, end.clone()].concat();
            format!("{}\n", lines.join("\n"))
        });
        let renamed = rename_in_worlds(&old, "alpha/aria", "beta/bryn").expect("a TOML text");
        prop_assert_eq!(&renamed, &(old != new).then_some(new));
        let again = rename_in_worlds(&renamed.unwrap_or(old), "alpha/aria", "beta/bryn");
        prop_assert_eq!(again, Ok(None));
    }
}

#[test]
fn each_form_of_a_table_gets_the_new_name() {
    let text = "place = [\"output\"]

[outputs]
inline = { worlds = [\"alpha/aria\", \"beta/*\"], show = [\"chat\"] } # one
dotted.worlds = [\"alpha/aria\"]

[outputs.unplaced]
# of Aria
worlds = [
  \"Alpha/Aria\", # the first
  \"alpha/ann\",
]
";
    let renamed = rename_in_worlds(text, "alpha/aria", "alpha/bryn").unwrap();
    let wanted = text
        .replace("\"alpha/aria\"", "\"alpha/bryn\"")
        .replace("\"Alpha/Aria\"", "\"alpha/bryn\"");
    assert_eq!(renamed, Some(wanted));
}

#[test]
fn a_text_that_does_not_name_the_world_is_not_changed() {
    for text in [
        "",
        "place = [\"output alpha/aria\"]\n",
        "worlds = [\"alpha/aria\"]\n",
        "[outputs.comms]\nworlds = [\"alpha/*\", \"alpha/ari?\", \"alpha/ann\"]\n",
        "[outputs.comms]\nshow = [\"alpha/aria\"]\n",
    ] {
        assert_eq!(
            rename_in_worlds(text, "alpha/aria", "alpha/bryn"),
            Ok(None),
            "{text}"
        );
    }
}

#[test]
fn each_binding_of_the_world_gets_the_new_name() {
    let text = "echo = \"on\" # alpha/aria

[keys]
# Aria
\"f8\" = \"world-switch alpha/aria\" # the first
'leader w a' = 'world-connect  alpha/aria '
f7 = \"world-disconnect alpha/aria\"
f6 = \"players-refresh alpha/aria\"
f5 = \"pane-tab-send alpha/aria\"

[keys.modal]
esc = \"modal-close\"
";
    let renamed = rename_in_keys(text, "alpha/aria", "beta/bryn").unwrap();
    let wanted = text
        .replace("world-switch alpha/aria", "world-switch beta/bryn")
        .replace(
            "'world-connect  alpha/aria '",
            "\"world-connect  beta/bryn \"",
        )
        .replace("world-disconnect alpha/aria", "world-disconnect beta/bryn")
        .replace("players-refresh alpha/aria", "players-refresh beta/bryn");
    assert_eq!(renamed, Some(wanted));
}

#[test]
fn a_binding_in_each_form_of_the_table_gets_the_new_name() {
    for text in [
        "keys = { f8 = \"world-switch alpha/aria\", f9 = \"world-next\" } # mine\n",
        "keys.f8 = \"world-switch alpha/aria\" # mine\nkeys.f9 = \"world-next\"\n",
    ] {
        let renamed = rename_in_keys(text, "alpha/aria", "beta/bryn").unwrap();
        assert_eq!(renamed, Some(text.replace("alpha/aria", "beta/bryn")));
    }
}

#[test]
fn a_binding_that_does_not_name_the_world_is_not_changed() {
    for text in [
        "",
        "keys = \"world-switch alpha/aria\"\n",
        "f8 = \"world-switch alpha/aria\"\n",
        "[keys]\nf8 = \"world-switch alpha/ariana\"\n",
        "[keys]\nf8 = \"world-switch alpha/aria now\"\n",
        "[keys]\nf8 = \"world-switch 1\"\n",
        "[keys]\nf8 = \"world-connect\"\n",
        "[keys]\nf8 = \"output-set main worlds alpha/aria\"\n",
        "[keys]\nf8 = \"pane-tab-send world-switch alpha/aria\"\n",
    ] {
        assert_eq!(
            rename_in_keys(text, "alpha/aria", "beta/bryn"),
            Ok(None),
            "{text}"
        );
    }
}

#[test]
fn a_moved_key_keeps_its_value_and_the_other_lines() {
    let text = "echo = \"on\"\n\n[world-layouts]\n# the first world\n\"alpha/aria\" = \"bare\" # wide\nalpha = \"side\"\n";
    let moved = move_key(text, "world-layouts", "alpha/aria", "beta/bryn").unwrap();
    assert_eq!(
        moved.as_deref(),
        Some(
            "echo = \"on\"\n\n[world-layouts]\nalpha = \"side\"\n# the first world\n\"beta/bryn\" = \"bare\" # wide\n"
        )
    );
}

#[test]
fn a_moved_key_replaces_an_entry_of_the_new_key() {
    let text =
        "[world-layouts]\n\"alpha/aria\" = \"bare\"\n# the laptop\n\"alpha/bryn\" = \"side\"\n";
    assert_eq!(
        move_key(text, "world-layouts", "alpha/aria", "alpha/bryn")
            .unwrap()
            .as_deref(),
        Some("[world-layouts]\n# the laptop\n\"alpha/bryn\" = \"bare\"\n")
    );
}

#[test]
fn a_removed_entry_leaves_the_comment_lines_above_it() {
    let text = "[world-layouts]\nalpha = \"side\" # one\n\n# the laptop\n\"alpha/bryn\" = \"wide\"\nbeta = \"low\"\n\n[keys]\n";
    assert_eq!(
        move_key(text, "world-layouts", "alpha/aria", "alpha/bryn")
            .unwrap()
            .as_deref(),
        Some("[world-layouts]\nalpha = \"side\" # one\n\n# the laptop\nbeta = \"low\"\n\n[keys]\n")
    );
}

#[test]
fn an_entry_of_the_new_key_alone_is_removed_and_its_table_stays() {
    let text =
        "echo = \"on\"\n# my layouts\n[world-layouts]\n# the laptop\n\"alpha/bryn\" = \"wide\"\n";
    assert_eq!(
        move_key(text, "world-layouts", "alpha/aria", "alpha/bryn")
            .unwrap()
            .as_deref(),
        Some("echo = \"on\"\n# my layouts\n[world-layouts]\n# the laptop\n")
    );
}

#[test]
fn a_moved_key_of_an_inline_table() {
    let text = "world-layouts = { \"alpha/aria\" = \"bare\", alpha = \"side\" }\n";
    let moved = move_key(text, "world-layouts", "alpha/aria", "beta/bryn")
        .unwrap()
        .unwrap();
    assert_eq!(
        moved,
        "world-layouts = { alpha = \"side\", \"beta/bryn\" = \"bare\" }\n"
    );
}

#[test]
fn a_text_with_neither_key_is_not_moved() {
    for text in [
        "",
        "[world-layouts]\nalpha = \"side\"\n",
        "[keys]\n\"alpha/aria\" = \"x\"\n",
    ] {
        assert_eq!(
            move_key(text, "world-layouts", "alpha/aria", "beta/bryn"),
            Ok(None),
            "{text}"
        );
    }
}

#[test]
fn a_moved_key_refuses_a_text_that_is_no_toml() {
    assert!(move_key("[world-layouts", "world-layouts", "alpha/aria", "beta/bryn").is_err());
    let value = move_key(
        "world-layouts = 3\n",
        "world-layouts",
        "alpha/aria",
        "beta/bryn",
    );
    assert_eq!(value, Err("world-layouts is not a table".to_owned()));
}

#[test]
fn a_new_secret_keeps_the_other_lines() {
    let text =
        "columns = 72\n[login]\nname = \"Aria\"\nsecret = \"keychain:mu/alpha/aria\" # made\n";
    assert_eq!(
        secret_of(text),
        Ok(Some("keychain:mu/alpha/aria".to_owned()))
    );
    assert_eq!(
        with_secret(text, "keychain:mu/beta/bryn").as_deref(),
        Ok("columns = 72\n[login]\nname = \"Aria\"\nsecret = \"keychain:mu/beta/bryn\" # made\n")
    );
}

#[test]
fn a_file_with_no_secret_gets_none() {
    assert_eq!(secret_of("columns = 72\n"), Ok(None));
    assert_eq!(
        with_secret("columns = 72\n", "keychain:mu/beta/bryn"),
        Err("login.secret is not set".to_owned())
    );
}

/// The text of each failure that names a failed journal.
fn journal_failures(failures: &[mu_server::store::Notice]) -> Vec<&str> {
    failures
        .iter()
        .map(|notice| notice.text.as_str())
        .filter(|text| text.contains("the journal failed: the disk is full"))
        .collect()
}

#[tokio::test]
async fn a_journal_that_fails_at_an_add() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(dir.path());
    let portal = mu_core::Portal::start(support::NoId::new(true), Vec::new(), Vec::new());
    let recipe = Arc::new(mu_server::WorldRecipe::offline());
    let added = store
        .add_world(
            portal.clone(),
            recipe,
            no_store(),
            add_of("alpha/aria", Some("tinymux")),
        )
        .await
        .unwrap();
    assert_eq!(added.change, None);
    assert_eq!(added.failures.len(), 1, "{:?}", added.failures);
    assert_eq!(
        journal_failures(&added.failures).len(),
        1,
        "{:?}",
        added.failures
    );
    assert_eq!(portal.worlds().len(), 0);
}

#[tokio::test]
async fn a_journal_that_works_again() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "games/alpha.toml",
        "extends = \"tinymux\"\nhost = \"localhost\"\nport = 4201\n",
    );
    let store = open(dir.path());
    let journal = support::NoId::new(true);
    let portal = mu_core::Portal::start(journal.clone(), Vec::new(), Vec::new());
    let recipe = Arc::new(mu_server::WorldRecipe::offline());
    let aria: mu_core::WorldName = "alpha/aria".parse().unwrap();
    write(dir.path(), "characters/alpha/aria.toml", "");
    let reloaded = store.apply(portal.clone(), Arc::clone(&recipe)).await;
    assert_eq!(reloaded.worlds.len(), 0, "{:?}", reloaded.worlds);
    assert_eq!(
        journal_failures(&reloaded.failures).len(),
        1,
        "{:?}",
        reloaded.failures
    );
    assert_eq!(portal.worlds().len(), 0);

    journal.heal();
    let reloaded = store.apply(portal.clone(), recipe).await;
    let changed: Vec<&mu_core::WorldName> = reloaded.worlds.iter().map(|(name, _)| name).collect();
    assert_eq!(changed, [&aria]);
    assert_eq!(reloaded.failures.len(), 0, "{:?}", reloaded.failures);
    let listed: Vec<mu_core::WorldName> =
        portal.worlds().into_iter().map(|(name, _)| name).collect();
    assert_eq!(listed, std::slice::from_ref(&aria));
    assert_eq!(portal.ids().get(&aria).unwrap().to_string().len(), 26);
}

/// A directory with the game `alpha` and its store, and an engine that has each world of
/// `names` from a reload.
async fn listed(
    names: &[&str],
) -> (
    tempfile::TempDir,
    Arc<Store>,
    mu_core::Portal,
    Arc<mu_server::WorldRecipe>,
) {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "games/alpha.toml",
        "extends = \"tinymux\"\nhost = \"localhost\"\nport = 4201\n",
    );
    let store = open(dir.path());
    let (portal, recipe) = engine();
    for name in names {
        write(dir.path(), &format!("characters/{name}.toml"), "");
    }
    store.apply(portal.clone(), Arc::clone(&recipe)).await;
    (dir, store, portal, recipe)
}

#[tokio::test]
async fn a_remove_gives_the_id_that_the_world_had() {
    let (_dir, store, portal, recipe) = listed(&["alpha/aria", "alpha/bryn"]).await;
    let [aria, bryn] = ["alpha/aria", "alpha/bryn"].map(|name| name.parse().unwrap());
    let aria_id = portal.ids().get(&aria).unwrap();
    let bryn_id = portal.ids().get(&bryn).unwrap();
    assert_ne!(aria_id, bryn_id);
    let removed = store
        .remove_world(
            portal.clone(),
            Arc::clone(&recipe),
            no_store(),
            bryn.clone(),
            Some(bryn_id),
        )
        .await
        .unwrap();
    // The name `alpha/bryn` now gets the id of the other world.
    store
        .rename_world(
            portal.clone(),
            recipe,
            no_secrets(),
            (aria_id, aria, bryn.clone()),
            false,
            || {},
        )
        .await
        .unwrap();
    assert_eq!(portal.ids().held(&bryn), Some(aria_id));
    assert_eq!(removed.id, Some(bryn_id));
}

#[tokio::test]
async fn a_remove_for_an_id_that_the_name_no_longer_has() {
    let (dir, store, portal, recipe) = listed(&["alpha/aria"]).await;
    let aria: mu_core::WorldName = "alpha/aria".parse().unwrap();
    let other = support::NO_WORLD.parse().unwrap();
    assert_ne!(portal.ids().get(&aria), Some(other));
    let error = store
        .remove_world(
            portal.clone(),
            recipe,
            no_store(),
            aria.clone(),
            Some(other),
        )
        .await
        .unwrap_err();
    assert_eq!(error, WriteError::OtherWorld(aria.clone()));
    assert!(dir.path().join("characters/alpha/aria.toml").exists());
    assert!(portal.state(&aria).is_ok());
}

#[tokio::test]
async fn a_rename_for_an_id_that_the_name_no_longer_has() {
    let (dir, store, portal, recipe) = listed(&["alpha/aria"]).await;
    let file = dir.path().join("characters/alpha/aria.toml");
    fs::write(&file, "columns = 72\n").unwrap();
    store.apply(portal.clone(), Arc::clone(&recipe)).await;
    let [aria, bryn]: [mu_core::WorldName; 2] =
        ["alpha/aria", "alpha/bryn"].map(|name| name.parse().unwrap());
    let other = support::NO_WORLD.parse().unwrap();
    assert_ne!(portal.ids().get(&aria), Some(other));
    let error = store
        .rename_world(
            portal.clone(),
            recipe,
            no_secrets(),
            (other, aria.clone(), bryn),
            false,
            || {},
        )
        .await
        .unwrap_err();
    assert_eq!(error, WriteError::OtherWorld(aria));
    assert_eq!(fs::read_to_string(file).unwrap(), "columns = 72\n");
    assert!(!dir.path().join("characters/alpha/bryn.toml").exists());
}

#[tokio::test]
async fn a_rename_gives_the_id_that_the_world_keeps() {
    let (_dir, store, portal, recipe) = listed(&["alpha/aria"]).await;
    let [aria, bryn, cass] =
        ["alpha/aria", "alpha/bryn", "alpha/cass"].map(|name| name.parse().unwrap());
    let id = portal.ids().get(&aria).unwrap();
    let first = store
        .rename_world(
            portal.clone(),
            Arc::clone(&recipe),
            no_secrets(),
            (id, aria, bryn.clone()),
            false,
            || {},
        )
        .await
        .unwrap();
    // The name `alpha/bryn` now has no id.
    let second = store
        .rename_world(
            portal.clone(),
            recipe,
            no_secrets(),
            (id, bryn.clone(), cass),
            false,
            || {},
        )
        .await
        .unwrap();
    assert_eq!(portal.ids().held(&bryn), None);
    assert_eq!(first.id, Some(id));
    assert_eq!(second.id, Some(id));
}

#[tokio::test]
async fn an_add_gives_the_id_of_the_new_world() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(dir.path());
    let (portal, recipe) = engine();
    let added = store
        .add_world(
            portal.clone(),
            recipe,
            no_store(),
            add_of("alpha/aria", Some("tinymux")),
        )
        .await
        .unwrap();
    assert_eq!(added.change, Some(AddChange::Added));
    let aria = "alpha/aria".parse().unwrap();
    assert_eq!(added.id, Some(portal.journal().world_id(&aria).unwrap()));
}

#[tokio::test]
async fn a_reload_gives_the_id_of_each_changed_world() {
    let (dir, store, portal, recipe) = listed(&["alpha/aria"]).await;
    let [aria, bryn]: [mu_core::WorldName; 2] =
        ["alpha/aria", "alpha/bryn"].map(|name| name.parse().unwrap());
    let aria_id = portal.ids().get(&aria).unwrap();
    fs::remove_file(dir.path().join("characters/alpha/aria.toml")).unwrap();
    write(dir.path(), "characters/alpha/bryn.toml", "");
    let reloaded = store.apply(portal.clone(), recipe).await;
    assert_eq!(
        reloaded.worlds,
        [
            (aria.clone(), WorldChange::Removed),
            (bryn.clone(), WorldChange::Added)
        ]
    );
    let bryn_id = portal.journal().world_id(&bryn).unwrap();
    assert_eq!(
        reloaded.ids,
        std::collections::BTreeMap::from([(aria, aria_id), (bryn, bryn_id)])
    );
}

/// A store whose read of a password never ends. It says when a read starts.
#[derive(Default)]
struct Endless {
    started: tokio::sync::Notify,
}

impl mu_core::SecretStore for Endless {
    fn get<'a>(
        &'a self,
        _reference: &'a mu_core::SecretRef,
    ) -> futures::future::BoxFuture<'a, Result<mu_core::Secret, mu_core::SecretError>> {
        self.started.notify_one();
        Box::pin(std::future::pending())
    }
}

// The session reads the password of a connect with the old port when the reload gives it the new
// one, and its state is still `Disconnected`.
#[tokio::test(start_paused = true)]
async fn a_reload_during_the_start_of_a_connect_says_that_the_port_waits() {
    let dir = tempfile::tempdir().unwrap();
    let game = |port: u16| format!("extends = \"tinymux\"\nhost = \"localhost\"\nport = {port}\n");
    write(dir.path(), "games/alpha.toml", &game(4201));
    let login = "[login]\nname = \"Aria\"\nsecret = \"env:PW\"\n";
    write(dir.path(), "characters/alpha/aria.toml", login);
    let store = open(dir.path());
    let (portal, _) = engine();
    let secrets = Arc::new(Endless::default());
    let recipe = Arc::new(mu_server::WorldRecipe::new(Arc::clone(&secrets) as _));
    let aria: mu_core::WorldName = "alpha/aria".parse().unwrap();
    list(&store, &portal, &recipe, &aria).await;
    let connect = tokio::spawn({
        let (portal, aria) = (portal.clone(), aria.clone());
        async move { portal.connect(&aria).await }
    });
    secrets.started.notified().await;
    write(dir.path(), "games/alpha.toml", &game(4202));
    let reloaded = store.apply(portal, recipe).await;
    let [(world, WorldChange::Changed(changes))] = &reloaded.worlds[..] else {
        panic!("{:?}", reloaded.worlds);
    };
    assert_eq!(*world, aria);
    let waits: Vec<_> = changes.waits.iter().flatten().copied().collect();
    assert_eq!(waits, ["port"]);
    connect.abort();
}

/// The worlds `alpha/aria` and `alpha/bryn` of the port 4201, with `alpha/aria` in the read of
/// the password of a connect that the store never answers.
async fn reading_aria() -> (
    tempfile::TempDir,
    Arc<Store>,
    mu_core::Portal,
    Arc<mu_server::WorldRecipe>,
) {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "games/alpha.toml",
        "extends = \"tinymux\"\nhost = \"localhost\"\nport = 4201\n",
    );
    let login = "[login]\nname = \"Aria\"\nsecret = \"env:PW\"\n";
    write(dir.path(), "characters/alpha/aria.toml", login);
    write(dir.path(), "characters/alpha/bryn.toml", "");
    let store = open(dir.path());
    let (portal, _) = engine();
    let secrets = Arc::new(Endless::default());
    let recipe = Arc::new(mu_server::WorldRecipe::new(Arc::clone(&secrets) as _));
    for name in ["alpha/aria", "alpha/bryn"] {
        list(&store, &portal, &recipe, &name.parse().unwrap()).await;
    }
    tokio::spawn({
        let portal = portal.clone();
        async move { portal.connect(&"alpha/aria".parse().unwrap()).await }
    });
    secrets.started.notified().await;
    (dir, store, portal, recipe)
}

#[tokio::test(start_paused = true)]
async fn a_reload_does_not_wait_for_the_read_of_a_password() {
    let (dir, store, portal, recipe) = reading_aria().await;
    write(
        dir.path(),
        "games/alpha.toml",
        "extends = \"tinymux\"\nhost = \"localhost\"\nport = 4202\n",
    );
    let start = tokio::time::Instant::now();
    let reloaded = store.apply(portal, recipe).await;
    assert_eq!(start.elapsed(), std::time::Duration::ZERO, "{reloaded:?}");
}

#[tokio::test(start_paused = true)]
async fn a_rename_does_not_wait_for_the_read_of_a_password_of_another_world() {
    let (_dir, store, portal, recipe) = reading_aria().await;
    let bryn: mu_core::WorldName = "alpha/bryn".parse().unwrap();
    let id = portal.ids().get(&bryn).unwrap();
    let start = tokio::time::Instant::now();
    let names = (id, bryn, "alpha/cal".parse().unwrap());
    store
        .rename_world(portal, recipe, no_secrets(), names, false, || {})
        .await
        .unwrap();
    assert_eq!(start.elapsed(), std::time::Duration::ZERO);
}

// The settings of a device.

/// A server on a machine with the name `desk`, where no client ran.
fn new_host() -> Arc<Devices> {
    Arc::new(Devices::new(None, None, Sockets::Loopback, "desk"))
}

fn hide_tabs() -> mu_config::layout::Change {
    mu_config::layout::Change::Hide(mu_config::layout::BlockName::new("tabs").unwrap())
}

#[tokio::test]
async fn a_refused_layout_call_makes_no_device() {
    let (dir, store, _) =
        with_mine("place = [\"output\", \"editor below main\", \"tabs at top\"]\n").await;
    let host = new_host();
    let settings = SettingsOf::host(&host);
    store
        .use_layout(settings.clone(), "gone", None)
        .await
        .unwrap_err();
    // A layout of the player keeps its name, so its edit writes no settings.
    store
        .edit_layout("mine", hide_tabs(), settings.clone(), None, false)
        .await
        .expect("the edit");
    assert_eq!(host.host().unwrap(), None);
    let mut settings_files = fs::read_dir(dir.path().join("clients/devices")).unwrap();
    assert!(settings_files.next().is_none());

    store
        .edit_layout("default", hide_tabs(), settings, None, false)
        .await
        .expect("the edit of a built-in layout");
    let id = host.host().unwrap().unwrap().id;
    let settings = settings_path(SettingsId::Device(id));
    let text = fs::read_to_string(dir.path().join(settings)).unwrap();
    assert_eq!(text, "layout = \"desk\"\n");
    assert!(dir.path().join("clients/layouts/desk.toml").exists());
}

#[tokio::test]
async fn a_layout_call_after_a_revoke_writes_nothing() {
    let dir = world_dir();
    let store = open(dir.path());
    let laptop = Laptop::new();
    laptop.revoke();
    let used = store.use_layout(laptop.settings(), "default", None).await;
    assert!(matches!(used, Err(WriteError::UnknownDevice)), "{used:?}");
    let plan = lines_of(TWO_LINES);
    let from = SaveFrom::default();
    let saved = store
        .save_layout("mine", plan, None, Some(laptop.settings()), None, from)
        .await;
    assert!(matches!(saved, Err(WriteError::UnknownDevice)), "{saved:?}");
    assert!(!dir.path().join("clients").exists());
}

#[tokio::test]
async fn each_layout_call_acts_on_the_device_of_the_caller() {
    let dir = world_dir();
    let store = open(dir.path());
    let laptop = Laptop::new();
    store
        .use_layout(laptop.settings(), "default", None)
        .await
        .expect("the use");
    let from = SaveFrom::default();
    let host = SettingsOf::host(&laptop.devices);
    store
        .save_layout("mine", lines_of(TWO_LINES), None, Some(host), None, from)
        .await
        .expect("the save");
    let id = laptop.devices.host().unwrap().unwrap().id;
    let read = |path: &str| fs::read_to_string(dir.path().join(path)).unwrap();
    assert_eq!(read(LAPTOP_FILE), "layout = \"default\"\n");
    assert_eq!(
        read(&settings_path(SettingsId::Device(id))),
        "layout = \"mine\"\n"
    );
}

#[tokio::test]
async fn a_save_of_settings_applies_at_once() {
    let dir = world_dir();
    let store = open(dir.path());
    let device = Laptop::new();
    let id = device_settings(LAPTOP).unwrap();
    assert_eq!(store.read_settings(id).await.unwrap(), None);
    let text = "# my laptop\necho = \"hide\"\n".to_owned();
    let version = store
        .save_settings(&device.devices, id, text.clone(), None)
        .await
        .expect("the save");
    assert_eq!(laptop(&store).echo, Echo::Hide);
    let read = store.read_settings(id).await.unwrap();
    assert_eq!(read, Some((text, version)));
}

#[tokio::test]
async fn a_refused_save_of_settings_writes_nothing() {
    let dir = world_dir();
    write(dir.path(), LAPTOP_FILE, "echo = \"hide\"\n");
    let store = open(dir.path());
    let device = Laptop::new();
    let id = device_settings(LAPTOP).unwrap();
    let (_, version) = store.read_settings(id).await.unwrap().unwrap();
    let save = |text: &str, base| store.save_settings(&device.devices, id, text.to_owned(), base);

    let bad = save("echo = \"loud\"\n", Some(version.clone())).await;
    assert!(
        matches!(&bad, Err(WriteError::Refused(text)) if text.contains("echo")),
        "{bad:?}"
    );
    // The settings exist, so a save of the first settings is out of date.
    let first = save("echo = \"show\"\n", None).await;
    assert!(matches!(first, Err(WriteError::State(_))), "{first:?}");
    let path = dir.path().join(LAPTOP_FILE);
    assert_eq!(fs::read_to_string(&path).unwrap(), "echo = \"hide\"\n");

    write(dir.path(), LAPTOP_FILE, "echo = \"show\"\n");
    let late = save("echo = \"dim\"\n", Some(version)).await;
    assert!(
        matches!(&late, Err(WriteError::State(text)) if text.contains("changed")),
        "{late:?}"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "echo = \"show\"\n");
}

#[tokio::test]
async fn a_save_after_a_revoke_writes_nothing() {
    let dir = world_dir();
    let store = open(dir.path());
    let device = Laptop::new();
    device.revoke();
    let text = "echo = \"hide\"\n".to_owned();
    let id = device_settings(LAPTOP).unwrap();
    let saved = store.save_settings(&device.devices, id, text, None).await;
    assert!(matches!(saved, Err(WriteError::UnknownDevice)), "{saved:?}");
    assert!(!dir.path().join("clients").exists());
}

#[tokio::test]
async fn settings_that_are_no_text_cannot_be_read() {
    let dir = world_dir();
    let path = dir.path().join(LAPTOP_FILE);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, [0xff, 0xfe]).unwrap();
    let store = open(dir.path());
    let read = store.read_settings(device_settings(LAPTOP).unwrap()).await;
    assert!(
        matches!(&read, Err(WriteError::State(text)) if text.contains(LAPTOP_FILE)),
        "{read:?}"
    );
}

// The change of one field.

/// Sets the field `path` in the settings of `id`, or removes it for no value.
async fn set(
    store: &Arc<Store>,
    laptop: &Laptop,
    id: SettingsId,
    path: &str,
    value: Option<&str>,
) -> Result<FieldSaved, WriteError> {
    let field = path.parse().unwrap();
    store.set_field(&laptop.devices, id, field, value).await
}

#[tokio::test]
async fn a_field_applies_at_once_and_keeps_the_rest() {
    let dir = world_dir();
    write(dir.path(), LAPTOP_FILE, "# quiet\ngame-blink = true\n");
    let store = open(dir.path());
    let device = Laptop::new();
    let id = device_settings(LAPTOP).unwrap();
    let saved = set(&store, &device, id, "echo", Some("hide"))
        .await
        .unwrap();
    assert!(saved.changed);
    assert_eq!(laptop(&store).echo, Echo::Hide);
    let text = fs::read_to_string(dir.path().join(LAPTOP_FILE)).unwrap();
    assert_eq!(text, "# quiet\ngame-blink = true\necho = \"hide\"\n");
}

#[tokio::test]
async fn a_refused_field_writes_nothing() {
    let dir = world_dir();
    let good = "echo = \"hide\"\n";
    write(dir.path(), LAPTOP_FILE, good);
    let store = open(dir.path());
    let device = Laptop::new();
    let id = device_settings(LAPTOP).unwrap();
    let chat = SettingsId::Surface(device.surface("chat"));
    for (path, value, named) in [
        ("echo", "loud", "echo"),
        ("seen.idle-minutes", "soon", "seen.idle-minutes"),
        ("keys.ctrl+t", "no-such-action", "ctrl+t"),
        ("layout", "gone", "gone"),
        ("world-layouts.alpha/aria", "gone", "gone"),
    ] {
        for id in [id, chat] {
            let refused = set(&store, &device, id, path, Some(value)).await;
            assert!(
                matches!(&refused, Err(WriteError::Refused(text)) if text.contains(named)),
                "{path}: {refused:?}"
            );
        }
    }
    let text = || fs::read_to_string(dir.path().join(LAPTOP_FILE)).unwrap();
    assert_eq!(text(), good);
    assert!(!dir.path().join("clients/surfaces").exists());

    let bad = "echo = \"loud\"\n";
    write(dir.path(), LAPTOP_FILE, bad);
    store.reload().await;
    for value in [Some("true"), None] {
        let refused = set(&store, &device, id, "game-blink", value).await;
        assert!(
            matches!(&refused, Err(WriteError::Refused(text)) if text.contains(LAPTOP_FILE)),
            "{refused:?}"
        );
    }
    assert_eq!(text(), bad);
}

#[tokio::test]
async fn a_field_change_checks_the_settings_as_they_are_now() {
    let dir = world_dir();
    write(dir.path(), LAPTOP_FILE, "echo = \"hide\"\n");
    let store = open(dir.path());
    let device = Laptop::new();
    let id = device_settings(LAPTOP).unwrap();
    // A person changes the file by hand, and no reload runs.
    let bad = "echo = \"loud\"\n";
    write(dir.path(), LAPTOP_FILE, bad);
    for value in [Some("show"), None] {
        let refused = set(&store, &device, id, "echo", value).await;
        assert!(
            matches!(&refused, Err(WriteError::Refused(text)) if text.contains(LAPTOP_FILE)),
            "{refused:?}"
        );
    }
    let text = || fs::read_to_string(dir.path().join(LAPTOP_FILE)).unwrap();
    assert_eq!(text(), bad);
    store.reload().await;
    write(dir.path(), LAPTOP_FILE, "echo = \"show\"\n");
    set(&store, &device, id, "echo", Some("dim")).await.unwrap();
    assert_eq!(text(), "echo = \"dim\"\n");
}

#[tokio::test]
async fn a_field_names_a_layout_that_exists_now() {
    let dir = world_dir();
    let file = "clients/layouts/mine.toml";
    write(
        dir.path(),
        file,
        "place = [\"output\", \"editor below main\"]\n",
    );
    let store = open(dir.path());
    let device = Laptop::new();
    let id = device_settings(LAPTOP).unwrap();
    // A person deletes the layout by hand, and no reload runs.
    fs::remove_file(dir.path().join(file)).unwrap();
    for path in ["layout", "world-layouts.alpha/aria"] {
        let refused = set(&store, &device, id, path, Some("mine")).await;
        assert!(
            matches!(&refused, Err(WriteError::Refused(text)) if text.contains("mine")),
            "{path}: {refused:?}"
        );
    }
    let refused = store.use_layout(device.settings(), "mine", None).await;
    assert!(
        matches!(&refused, Err(WriteError::Refused(text)) if text.contains("mine")),
        "{refused:?}"
    );
    assert!(!dir.path().join(LAPTOP_FILE).exists());
}

#[tokio::test]
async fn a_field_of_settings_that_are_no_text_is_refused() {
    let dir = world_dir();
    write(dir.path(), LAPTOP_FILE, "");
    let path = dir.path().join(LAPTOP_FILE);
    fs::write(&path, [0xff, 0xfe]).unwrap();
    let store = open(dir.path());
    let id = device_settings(LAPTOP).unwrap();
    let refused = set(&store, &Laptop::new(), id, "echo", Some("hide")).await;
    assert!(
        matches!(&refused, Err(WriteError::State(text)) if text.contains(LAPTOP_FILE)),
        "{refused:?}"
    );
    assert_eq!(fs::read(&path).unwrap(), [0xff, 0xfe]);
}

#[tokio::test]
async fn a_field_of_a_revoked_device_writes_nothing() {
    let dir = world_dir();
    let store = open(dir.path());
    let device = Laptop::new();
    device.revoke();
    let id = device_settings(LAPTOP).unwrap();
    let saved = set(&store, &device, id, "echo", Some("hide")).await;
    assert!(matches!(saved, Err(WriteError::UnknownDevice)), "{saved:?}");
    assert!(!dir.path().join("clients").exists());
}

#[tokio::test]
async fn a_field_of_a_removed_surface_writes_nothing() {
    let dir = world_dir();
    let store = open(dir.path());
    let device = Laptop::new();
    let chat = device.surface("chat");
    device.file().remove_surface(chat.1).unwrap();
    let saved = set(
        &store,
        &device,
        SettingsId::Surface(chat),
        "echo",
        Some("hide"),
    )
    .await;
    assert!(
        matches!(saved, Err(WriteError::UnknownSurface)),
        "{saved:?}"
    );
    assert!(!dir.path().join("clients").exists());
}

#[tokio::test]
async fn two_fields_at_the_same_time_both_stay() {
    let dir = world_dir();
    let store = open(dir.path());
    let device = Laptop::new();
    let id = device_settings(LAPTOP).unwrap();
    let (echo, blink) = tokio::join!(
        set(&store, &device, id, "echo", Some("hide")),
        set(&store, &device, id, "game-blink", Some("true")),
    );
    assert!(echo.unwrap().changed && blink.unwrap().changed);
    let text = fs::read_to_string(dir.path().join(LAPTOP_FILE)).unwrap();
    let mut lines: Vec<&str> = text.lines().collect();
    lines.sort_unstable();
    assert_eq!(lines, ["echo = \"hide\"", "game-blink = true"]);
}

#[tokio::test]
async fn a_change_of_nothing_writes_nothing() {
    let dir = world_dir();
    let store = open(dir.path());
    let device = Laptop::new();
    let id = device_settings(LAPTOP).unwrap();
    let saved = set(&store, &device, id, "echo", None).await.unwrap();
    assert!(!saved.changed);
    assert!(!dir.path().join("clients").exists());

    write(dir.path(), LAPTOP_FILE, "echo = 'hide'\n");
    let path = dir.path().join(LAPTOP_FILE);
    let old = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
    fs::File::open(&path).unwrap().set_modified(old).unwrap();
    let saved = set(&store, &device, id, "echo", Some("hide"))
        .await
        .unwrap();
    assert!(!saved.changed);
    assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), old);
    assert_eq!(fs::read_to_string(&path).unwrap(), "echo = 'hide'\n");
}

#[tokio::test]
async fn a_field_names_the_surfaces_that_keep_their_own_value() {
    let dir = world_dir();
    let store = open(dir.path());
    let device = Laptop::new();
    let [chat, side] = ["chat", "side"].map(|name| SettingsId::Surface(device.surface(name)));
    write(dir.path(), &settings_path(chat), "echo = \"show\"\n");
    write(dir.path(), &settings_path(side), "game-blink = true\n");
    let id = device_settings(LAPTOP).unwrap();
    let saved = set(&store, &device, id, "echo", Some("hide"))
        .await
        .unwrap();
    assert_eq!(saved.kept_by, [SurfaceName::new("chat").unwrap()]);
    let saved = set(&store, &device, chat, "echo", Some("hide"))
        .await
        .unwrap();
    assert_eq!(saved.kept_by, []);
}

// The settings of a surface.

#[test]
fn the_surface_wins_over_its_device() {
    let dir = tempfile::tempdir().unwrap();
    let laptop = Laptop::new();
    let chat = SettingsId::Surface(laptop.surface("chat"));
    let file = settings_path(chat);
    write(dir.path(), "clients/global.toml", "game_blink = false\n");
    write(
        dir.path(),
        LAPTOP_FILE,
        "echo = \"hide\"\n[tabs]\nlabel = \"device\"\n",
    );
    write(dir.path(), &file, "echo = \"show\"\n");
    let part = part(dir.path());
    let of_surface = part.resolve(Kind::Tui, Os::Linux, Some(chat));
    assert_eq!(
        (
            of_surface.echo,
            of_surface.tab_label.as_str(),
            of_surface.game_blink
        ),
        (Echo::Show, "device", false)
    );
    assert_eq!(source(&of_surface, "echo"), file);
    assert_eq!(source(&of_surface, "tabs.label"), LAPTOP_FILE);
    let main = SettingsId::Surface(laptop.surface("main"));
    for other in [device_settings(LAPTOP).unwrap(), main] {
        let config = part.resolve(Kind::Tui, Os::Linux, Some(other));
        assert_eq!(config.echo, Echo::Hide);
    }
}

#[test]
fn settings_with_an_id_that_no_surface_has() {
    let dir = world_dir();
    let laptop = Laptop::new();
    let chat = laptop.surface("chat");
    let good = settings_path(SettingsId::Surface(chat));
    let unused = [
        format!("clients/surfaces/{LAPTOP}/{DESK}.toml"),
        // A good id under the directory of another device.
        format!("clients/surfaces/{DESK}/{}.toml", chat.1),
        format!("clients/surfaces/{LAPTOP}/chat.toml"),
        format!("clients/surfaces/laptop/{}.toml", chat.1),
    ];
    for path in unused.iter().chain([&good]) {
        write(dir.path(), path, "echo = \"hide\"\n");
    }
    let (_, notices) = laptop.store(dir.path());
    let mut named: Vec<_> = notices.iter().map(|notice| notice.path.clone()).collect();
    named.sort();
    let mut expected = unused.to_vec();
    expected.sort();
    assert_eq!(named, expected);
}

#[tokio::test]
async fn a_world_rename_skips_the_settings_of_no_surface() {
    let dir = world_dir();
    let laptop = Laptop::new();
    let chat = laptop.surface("chat");
    let good = settings_path(SettingsId::Surface(chat));
    let of_nobody = format!("clients/surfaces/{DESK}/{}.toml", chat.1);
    let text = "[world-layouts]\n\"alpha/aria\" = \"bare\"\n";
    write(dir.path(), &good, text);
    write(dir.path(), &of_nobody, text);
    let (store, _) = laptop.store(dir.path());
    let journal = Arc::new(mu_core::MemoryJournal::new(64).unwrap());
    renamed(&store, journal, no_secrets(), ("alpha/aria", "alpha/bryn"))
        .await
        .expect("the rename");
    let read = |path: &str| fs::read_to_string(dir.path().join(path)).unwrap();
    assert_eq!(read(&good), "[world-layouts]\n\"alpha/bryn\" = \"bare\"\n");
    assert_eq!(read(&of_nobody), text);
}

#[tokio::test]
async fn use_layout_makes_the_settings_of_a_surface() {
    let dir = world_dir();
    let store = open(dir.path());
    let laptop = Laptop::new();
    let chat = laptop.surface("chat");
    store
        .use_layout(
            SettingsOf::surface(&laptop.devices, chat),
            "default",
            Some("alpha/aria"),
        )
        .await
        .expect("the use");
    let file = dir.path().join(settings_path(SettingsId::Surface(chat)));
    let text = fs::read_to_string(&file).unwrap();
    assert_eq!(text, "[world-layouts]\n\"alpha/aria\" = \"default\"\n");
    assert!(!dir.path().join(LAPTOP_FILE).exists());
}

#[tokio::test]
async fn an_edit_of_a_built_in_layout_for_a_surface() {
    let dir = world_dir();
    let store = open(dir.path());
    let laptop = Laptop::new();
    let chat = laptop.surface("chat");
    let edited = store
        .edit_layout(
            "default",
            hide_tabs(),
            SettingsOf::surface(&laptop.devices, chat),
            None,
            false,
        )
        .await
        .expect("the edit");
    assert_eq!(edited.name, "laptop-chat");
    let read = |path: &str| fs::read_to_string(dir.path().join(path)).unwrap();
    assert_eq!(
        read(&settings_path(SettingsId::Surface(chat))),
        "layout = \"laptop-chat\"\n"
    );
    let (layouts, _) = store.client().layouts();
    let served = layouts.iter().find(|layout| layout.name == "laptop-chat");
    assert_eq!(
        served.expect("the new layout").plan.place,
        ["output", "editor below main", "statusline below editor"]
    );
    assert!(!dir.path().join(LAPTOP_FILE).exists());
}

#[tokio::test]
async fn a_layout_call_after_a_remove_writes_nothing() {
    let dir = world_dir();
    let store = open(dir.path());
    let laptop = Laptop::new();
    let chat = laptop.surface("chat");
    laptop.file().remove_surface(chat.1).unwrap();
    let of_chat = SettingsOf::surface(&laptop.devices, chat);
    let used = store.use_layout(of_chat.clone(), "default", None).await;
    assert!(matches!(used, Err(WriteError::UnknownSurface)), "{used:?}");
    let edited = store
        .edit_layout("default", hide_tabs(), of_chat, None, false)
        .await
        .map(drop);
    assert!(
        matches!(edited, Err(WriteError::UnknownSurface)),
        "{edited:?}"
    );
    let text = "echo = \"hide\"\n".to_owned();
    let id = SettingsId::Surface(chat);
    let saved = store.save_settings(&laptop.devices, id, text, None).await;
    assert!(
        matches!(saved, Err(WriteError::UnknownSurface)),
        "{saved:?}"
    );
    assert!(!dir.path().join("clients").exists());
}

#[tokio::test]
async fn a_use_names_the_surfaces_that_keep_their_choice() {
    let dir = world_dir();
    let store = open(dir.path());
    let laptop = Laptop::new();
    let [chat, main] = ["chat", "main"].map(|name| laptop.surface(name));
    laptop.surface("plain");
    write(
        dir.path(),
        &settings_path(SettingsId::Surface(chat)),
        "layout = \"default\"\n[world-layouts]\n\"alpha/aria\" = \"default\"\n",
    );
    write(
        dir.path(),
        &settings_path(SettingsId::Surface(main)),
        "[world-layouts]\n\"alpha/aria\" = \"default\"\nbeta = \"default\"\n",
    );
    let kept_by = |of: SettingsOf, key: Option<&'static str>| {
        let store = &store;
        async move {
            let kept = store.use_layout(of, "default", key).await.expect("the use");
            kept.iter().map(ToString::to_string).collect::<Vec<_>>()
        }
    };
    assert_eq!(kept_by(laptop.settings(), None).await, ["chat"]);
    let aria = Some("alpha/aria");
    assert_eq!(kept_by(laptop.settings(), aria).await, ["chat", "main"]);
    // An entry of the game is another entry than the one of the world.
    assert_eq!(kept_by(laptop.settings(), Some("alpha")).await, [""; 0]);
    let of_main = SettingsOf::surface(&laptop.devices, main);
    assert_eq!(kept_by(of_main, aria).await, [""; 0]);
}

#[tokio::test]
async fn a_removal_from_a_surface_leaves_the_entry_of_the_device() {
    let dir = world_dir();
    let of_device = "[world-layouts]\n\"alpha/aria\" = \"default\"\n";
    write(dir.path(), LAPTOP_FILE, of_device);
    let store = open(dir.path());
    let laptop = Laptop::new();
    let chat = laptop.surface("chat");
    let forget = |key: &'static str| {
        let of = SettingsOf::surface(&laptop.devices, chat);
        let store = &store;
        async move {
            let refused = store.use_layout(of, "", Some(key)).await;
            refused.expect_err("no entry").to_string()
        }
    };
    let verb = "mu layout forget --world alpha/aria";
    let text = forget("alpha/aria").await;
    assert!(text.contains(verb), "{text}");
    let text = forget("alpha").await;
    assert!(!text.contains("mu layout forget"), "{text}");
    let left = fs::read_to_string(dir.path().join(LAPTOP_FILE)).unwrap();
    assert_eq!(left, of_device);
}
