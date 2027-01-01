//! The configuration calls of the API over the store.

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};

use connectrpc::{ConnectError, ErrorCode};
use futures::{FutureExt as _, Stream, StreamExt as _};
use mu_config::{DeviceName, SurfaceName};
use mu_core::world::DirSnapshot;
use mu_proto::WatchConfigResponse;
use mu_server::devices::id::DeviceId;
use mu_server::devices::surface::{Existing, SurfaceId};
use mu_server::service::{client_config, watch_stream};
use mu_server::store::{SettingsId, Store, settings_path};
use tokio::sync::watch;

const LAPTOP: &str = "01JG3ZK0A1B2C3D4E5F6G7H8JB";

fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn open(root: &Path) -> Store {
    Store::open(
        Some(root),
        DirSnapshot::take(root).unwrap(),
        Box::new(|_| Ok(())),
        Box::new(|_| {}),
    )
    .unwrap()
    .store
}

/// The stream of a watcher whose device keeps the name `laptop`.
fn watch_of(
    instance_id: &str,
    store: &Store,
    lists: watch::Receiver<u64>,
    stopping: watch::Receiver<bool>,
) -> impl Stream<Item = Result<WatchConfigResponse, ConnectError>> + Unpin + use<> {
    let (names, devices) = watch::channel(());
    let name = move || {
        // The sender lives as long as the stream.
        let _ = &names;
        "laptop".to_owned()
    };
    let parts = store.watch();
    Box::pin(watch_stream(
        instance_id.to_owned(),
        parts,
        lists,
        devices,
        name,
        stopping,
    ))
}

/// The id of the device `laptop`.
fn laptop() -> DeviceId {
    DeviceId::parse(LAPTOP).unwrap()
}

fn refused(kind: &str, os: &str) -> (ErrorCode, String) {
    let dir = tempfile::tempdir().unwrap();
    let error = client_config(
        &open(dir.path()).client(),
        kind,
        os,
        None,
        None,
        None,
        "desk".to_owned(),
    )
    .unwrap_err();
    (error.code, error.message.unwrap_or_default())
}

#[test]
fn a_reply_carries_the_hash_of_its_layers() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "clients/global.toml", "echo = \"hide\"\n");
    let part = open(dir.path()).client();
    let reply = client_config(
        &part,
        "tui",
        "linux",
        None,
        Some(laptop()),
        None,
        "laptop".to_owned(),
    )
    .unwrap();
    assert_eq!(
        (reply.store_hash.as_str(), reply.echo.as_str()),
        (part.store_hash(), "hide")
    );
}

#[test]
fn a_reply_names_the_surface_and_its_bad_settings() {
    let dir = tempfile::tempdir().unwrap();
    let key = (
        DeviceId::parse(LAPTOP).unwrap(),
        SurfaceId::parse("01JG3ZK0A1B2C3D4E5F6G7H8JC").unwrap(),
    );
    let file = settings_path(SettingsId::Surface(key));
    write(dir.path(), &file, "echo = \"loud\"\n");
    let names = Existing {
        devices: HashMap::from([(key.0, DeviceName::new("laptop").unwrap())]),
        surfaces: HashMap::from([(key, SurfaceName::new("chat").unwrap())]),
    };
    let reply = client_config(
        &open(dir.path()).client(),
        "tui",
        "linux",
        Some(key.1),
        None,
        Some(&names),
        "laptop".to_owned(),
    )
    .unwrap();
    assert_eq!(reply.surface_name, "chat");
    let notices: Vec<_> = reply.notices.iter().map(|notice| &notice.text).collect();
    assert!(
        matches!(notices[..], [text] if text.contains("laptop#chat") && text.contains("echo")),
        "{notices:?}"
    );
}

#[test]
fn a_surface_that_is_gone_gives_the_settings_of_the_device() {
    let dir = tempfile::tempdir().unwrap();
    let key = (
        DeviceId::parse(LAPTOP).unwrap(),
        SurfaceId::parse("01JG3ZK0A1B2C3D4E5F6G7H8JC").unwrap(),
    );
    // A remove takes the surface from the device file first, and deletes its settings later.
    let file = settings_path(SettingsId::Surface(key));
    write(dir.path(), &file, "echo = \"hide\"\n");
    write(
        dir.path(),
        &settings_path(SettingsId::Device(laptop())),
        "echo = \"show\"\n",
    );
    let reply = client_config(
        &open(dir.path()).client(),
        "tui",
        "linux",
        Some(key.1),
        Some(laptop()),
        Some(&Existing::default()),
        "laptop".to_owned(),
    )
    .unwrap();
    assert_eq!(
        (reply.surface_name.as_str(), reply.echo.as_str()),
        ("", "show")
    );
}

#[test]
fn a_bad_kind_in_a_call() {
    let (code, message) = refused("gui", "linux");
    assert!(
        code == ErrorCode::InvalidArgument && message.contains("gui"),
        "{message}"
    );
}

#[test]
fn a_bad_os_in_a_call() {
    let (code, message) = refused("tui", "windows");
    assert!(
        code == ErrorCode::InvalidArgument && message.contains("windows"),
        "{message}"
    );
}

#[tokio::test]
async fn a_watch_sends_the_current_hash() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "clients/global.toml", "echo = \"hide\"\n");
    let store = open(dir.path());
    let (_stop, stopping) = watch::channel(false);
    let (_count, lists) = watch::channel(0);
    let mut stream = watch_of("i", &store, lists, stopping);
    let first = stream.next().await.unwrap().unwrap();
    assert_eq!(first.store_hash, store.client().store_hash());
}

#[tokio::test]
async fn a_watch_names_the_instance() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(dir.path());
    let (_stop, stopping) = watch::channel(false);
    let (_count, lists) = watch::channel(0);
    let mut stream = watch_of("instance-a", &store, lists, stopping);
    let first = stream.next().await.unwrap().unwrap();
    assert_eq!(first.instance_id, "instance-a");
}

#[tokio::test]
async fn a_reload_sends_a_new_hash() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(dir.path());
    let (_stop, stopping) = watch::channel(false);
    let (_count, lists) = watch::channel(0);
    let mut stream = watch_of("i", &store, lists, stopping);
    let first = stream.next().await.unwrap().unwrap();
    write(dir.path(), "clients/global.toml", "echo = \"hide\"\n");
    store.reload().await;
    let second = stream.next().await.unwrap().unwrap();
    assert!(
        second.store_hash != first.store_hash && second.store_hash == store.client().store_hash(),
        "{first:?} {second:?}"
    );
}

#[tokio::test]
async fn a_reload_with_no_change_sends_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(dir.path());
    let (_stop, stopping) = watch::channel(false);
    let (_count, lists) = watch::channel(0);
    let mut stream = watch_of("i", &store, lists, stopping);
    stream.next().await.unwrap().unwrap();
    write(dir.path(), "games/alpha.toml", "extends = \"tinymux\"\n");
    store.reload().await;
    assert!(stream.next().now_or_never().is_none());
}

#[tokio::test]
async fn a_fetch_on_a_new_hash_gets_the_new_revision() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(dir.path());
    let before = client_config(
        &store.client(),
        "tui",
        "linux",
        None,
        Some(laptop()),
        None,
        "laptop".to_owned(),
    )
    .unwrap();
    let (_stop, stopping) = watch::channel(false);
    let (_count, lists) = watch::channel(0);
    let mut stream = watch_of("i", &store, lists, stopping);
    stream.next().await.unwrap().unwrap();
    write(
        dir.path(),
        "clients/devices/01JG3ZK0A1B2C3D4E5F6G7H8JB.toml",
        "echo = \"show\"\n",
    );
    store.reload().await;
    let hash = stream.next().await.unwrap().unwrap().store_hash;
    let after = client_config(
        &store.client(),
        "tui",
        "linux",
        None,
        Some(laptop()),
        None,
        "laptop".to_owned(),
    )
    .unwrap();
    assert!(
        after.store_hash == hash && after.revision != before.revision && after.echo == "show",
        "{hash} {after:?}"
    );
}

#[tokio::test]
async fn a_watch_ends_at_shutdown() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(dir.path());
    let (stop, stopping) = watch::channel(false);
    let (_count, lists) = watch::channel(0);
    let mut stream = watch_of("i", &store, lists, stopping);
    stream.next().await.unwrap().unwrap();
    stop.send_replace(true);
    assert!(stream.next().await.is_none());
}

#[tokio::test]
async fn a_rename_sends_the_new_name() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(dir.path());
    let (_stop, stopping) = watch::channel(false);
    let (_count, lists) = watch::channel(0);
    let (changes, devices) = watch::channel(());
    let name = Arc::new(Mutex::new("laptop".to_owned()));
    let read = Arc::clone(&name);
    let name_of = move || read.lock().unwrap().clone();
    let stream = watch_stream(
        "i".to_owned(),
        store.watch(),
        lists,
        devices,
        name_of,
        stopping,
    );
    let mut stream = Box::pin(stream);
    assert_eq!(stream.next().await.unwrap().unwrap().device_name, "laptop");
    "tablet".clone_into(&mut name.lock().unwrap());
    changes.send_replace(());
    assert_eq!(stream.next().await.unwrap().unwrap().device_name, "tablet");
}
