//! The migration of the configuration files, with steps of the test.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use connectrpc::client::{ClientConfig, Http2Connection, SharedHttp2Connection};
use mu_core::world::DirSnapshot;
use mu_proto as proto;
use mu_server::migrate::{self, FileKind, MigrateError, Migrated, Step, same_text_twice};
use mu_server::{Control, HostBuilder, HostError, Identity, UnixSocket};
use tempfile::TempDir;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use toml_edit::{DocumentMut, Key, value};

/// Moves the entry `old` of the root table to the key `new`, with its comments and its value.
fn rename(file: &mut DocumentMut, old: &str, new: &str) {
    if let Some((key, item)) = file.remove_entry(old) {
        let renamed = Key::new(new).with_leaf_decor(key.leaf_decor().clone());
        file.insert_formatted(&renamed, item);
    }
}

/// Sets the string value at `key`, with the comments around the old value.
fn set(file: &mut DocumentMut, key: &str, text: &str) {
    if let Some(old) = file.get_mut(key).and_then(toml_edit::Item::as_value_mut) {
        let decor = old.decor().clone();
        *old = text.into();
        *old.decor_mut() = decor;
    } else {
        file[key] = value(text);
    }
}

fn has_echo_mode(file: &DocumentMut) -> bool {
    file.contains_key("echo_mode")
}

const ECHO_MODE: Step = Step {
    name: "echo-mode",
    kind: FileKind::ClientLayer,
    find: has_echo_mode,
    apply: |file| rename(file, "echo_mode", "echo"),
    sample: "echo_mode = \"hide\"\n",
};

const ECHO_SHOW: Step = Step {
    name: "echo-show",
    kind: FileKind::ClientLayer,
    find: |file| file.get("echo").and_then(toml_edit::Item::as_str) == Some("visible"),
    apply: |file| set(file, "echo", "show"),
    sample: "echo = \"visible\"\n",
};

const BAD_ECHO: Step = Step {
    name: "bad-echo",
    kind: FileKind::ClientLayer,
    find: has_echo_mode,
    apply: |file| {
        rename(file, "echo_mode", "echo");
        set(file, "echo", "loud");
    },
    sample: "echo_mode = \"hide\"\n",
};

const PORT_NAME: Step = Step {
    name: "port-name",
    kind: FileKind::World,
    find: |file| file.contains_key("port_number"),
    apply: |file| rename(file, "port_number", "port"),
    sample: "port_number = 4201\n",
};

/// The file that the step `edit-during` changes while it runs.
static EDITED: OnceLock<PathBuf> = OnceLock::new();

const EDIT_DURING: Step = Step {
    name: "edit-during",
    kind: FileKind::ClientLayer,
    find: has_echo_mode,
    apply: |file| {
        if let Some(path) = EDITED.get() {
            fs::write(path, "echo_mode = \"show\"\n").unwrap();
        }
        rename(file, "echo_mode", "echo");
    },
    sample: "echo_mode = \"hide\"\n",
};

fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn read(root: &Path, path: &str) -> String {
    fs::read_to_string(root.join(path)).unwrap()
}

/// Each file under `root`, with its bytes.
fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut dirs = vec![root.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else {
                found.insert(path.clone(), fs::read(&path).unwrap());
            }
        }
    }
    found
}

fn migrate(root: &Path, steps: &[Step]) -> Result<Vec<Migrated>, MigrateError> {
    let snapshot = DirSnapshot::take(root).unwrap();
    migrate::run(root, &snapshot, steps, &|_| Ok(()))
}

/// Gives `dir` the mode `mode`, and fails the test if this process can still make a file in it,
/// as root can.
fn no_new_file(dir: &Path, mode: u32) {
    fs::set_permissions(dir, fs::Permissions::from_mode(mode)).unwrap();
    let probe = dir.join("probe");
    if fs::write(&probe, "").is_ok() {
        let _ = fs::remove_file(probe);
        panic!("the test runs as a user that can write to a directory of the mode {mode:o}");
    }
}

#[test]
fn a_file_in_an_old_form() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "clients/global.toml", "echo_mode = \"hide\"\n");
    write(root, "clients/devices/laptop.toml", "echo = \"show\"\n");
    migrate(root, &[ECHO_MODE]).unwrap();
    assert_eq!(read(root, "clients/global.toml"), "echo = \"hide\"\n");
    assert_eq!(
        read(root, "clients/devices/laptop.toml"),
        "echo = \"show\"\n"
    );
}

#[test]
fn two_steps_on_one_file() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "clients/global.toml", "echo_mode = \"visible\"\n");
    migrate(root, &[ECHO_MODE, ECHO_SHOW]).unwrap();
    assert_eq!(read(root, "clients/global.toml"), "echo = \"show\"\n");
    assert!(root.join("clients/global.toml.before-echo-mode").exists());
    assert!(root.join("clients/global.toml.before-echo-show").exists());
}

#[test]
fn a_file_of_another_kind() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "server.toml", "echo_mode = \"hide\"\n");
    migrate(root, &[ECHO_MODE]).unwrap();
    assert_eq!(read(root, "server.toml"), "echo_mode = \"hide\"\n");
    assert!(!root.join("server.toml.before-echo-mode").exists());
}

#[test]
fn a_comment_stays() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(
        root,
        "clients/global.toml",
        "# my echo\necho_mode = \"hide\"  # quiet\n\n[keys]\n\"alt+n\" = \"world-next\"\n",
    );
    migrate(root, &[ECHO_MODE]).unwrap();
    assert_eq!(
        read(root, "clients/global.toml"),
        "# my echo\necho = \"hide\"  # quiet\n\n[keys]\n\"alt+n\" = \"world-next\"\n"
    );
}

#[test]
fn each_step_gives_the_same_text_twice() {
    assert_eq!(same_text_twice(&[ECHO_MODE, ECHO_SHOW, BAD_ECHO]), Ok(()));
}

#[test]
fn the_copy_of_a_migrated_file() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "clients/global.toml", "echo_mode = \"hide\"\n");
    let file = root.join("clients/global.toml");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o640)).unwrap();
    migrate(root, &[ECHO_MODE]).unwrap();
    let copy = root.join("clients/global.toml.before-echo-mode");
    assert_eq!(fs::read_to_string(&copy).unwrap(), "echo_mode = \"hide\"\n");
    assert_eq!(
        fs::metadata(&copy).unwrap().permissions().mode() & 0o777,
        0o640
    );
}

#[test]
fn a_copy_of_other_bytes_stops_the_run() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "clients/global.toml", "echo_mode = \"hide\"\n");
    write(root, "clients/global.toml.before-echo-mode", "keep");
    let error = migrate(root, &[ECHO_MODE]).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("clients/global.toml.before-echo-mode")
    );
    assert_eq!(read(root, "clients/global.toml"), "echo_mode = \"hide\"\n");
    assert_eq!(read(root, "clients/global.toml.before-echo-mode"), "keep");
}

#[test]
fn an_equal_copy_lets_the_run_go_on() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "clients/global.toml", "echo_mode = \"hide\"\n");
    write(
        root,
        "clients/global.toml.before-echo-mode",
        "echo_mode = \"hide\"\n",
    );
    migrate(root, &[ECHO_MODE]).unwrap();
    assert_eq!(read(root, "clients/global.toml"), "echo = \"hide\"\n");
}

#[test]
fn a_step_that_gives_a_bad_file() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "clients/global.toml", "echo_mode = \"hide\"\n");
    let error = migrate(root, &[BAD_ECHO]).unwrap_err().to_string();
    assert!(error.contains("clients/global.toml"), "{error}");
    assert!(error.contains("echo"), "{error}");
    assert_eq!(read(root, "clients/global.toml"), "echo_mode = \"hide\"\n");
    assert!(!root.join("clients/global.toml.before-bad-echo").exists());
}

/// The directory of the scenarios of a failed run. After the caller makes `clients/` read-only,
/// the second file cannot get its copy.
fn failing_dir(root: &Path) {
    write(
        root,
        "clients/devices/laptop.toml",
        "echo_mode = \"show\"\n",
    );
    write(root, "clients/global.toml", "echo_mode = \"hide\"\n");
}

#[test]
fn a_failed_run_puts_back_each_file() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    failing_dir(root);
    no_new_file(&root.join("clients"), 0o500);
    let error = migrate(root, &[ECHO_MODE]);
    fs::set_permissions(root.join("clients"), fs::Permissions::from_mode(0o700)).unwrap();
    let error = error.unwrap_err();
    assert_eq!(error.path, "clients/global.toml");
    assert_eq!(
        read(root, "clients/devices/laptop.toml"),
        "echo_mode = \"show\"\n"
    );
    assert!(
        !root
            .join("clients/devices/laptop.toml.before-echo-mode")
            .exists()
    );
}

#[test]
fn a_failed_run_keeps_an_earlier_copy() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    failing_dir(root);
    write(
        root,
        "clients/devices/laptop.toml.before-echo-mode",
        "echo_mode = \"show\"\n",
    );
    no_new_file(&root.join("clients"), 0o500);
    let result = migrate(root, &[ECHO_MODE]);
    fs::set_permissions(root.join("clients"), fs::Permissions::from_mode(0o700)).unwrap();
    assert!(result.is_err());
    assert_eq!(
        read(root, "clients/devices/laptop.toml.before-echo-mode"),
        "echo_mode = \"show\"\n"
    );
}

#[test]
fn a_hand_edit_during_a_run() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "clients/global.toml", "echo_mode = \"hide\"\n");
    EDITED.set(root.join("clients/global.toml")).unwrap();
    assert!(migrate(root, &[EDIT_DURING]).is_err());
    assert_eq!(read(root, "clients/global.toml"), "echo_mode = \"show\"\n");
}

#[test]
fn a_dry_run_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "clients/global.toml", "echo_mode = \"hide\"\n");
    let before = files(root);
    let planned = migrate::plan(&DirSnapshot::take(root).unwrap(), &[ECHO_MODE]);
    assert_eq!(planned.len(), 1);
    assert_eq!(files(root), before);
}

#[test]
fn a_restore_after_a_migration() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "clients/global.toml", "echo_mode = \"hide\"\n");
    migrate(root, &[ECHO_MODE]).unwrap();
    let restored = migrate::restore(root, &[ECHO_MODE], true).unwrap();
    assert_eq!(restored.files, ["clients/global.toml"]);
    assert_eq!(read(root, "clients/global.toml"), "echo_mode = \"hide\"\n");
}

#[test]
fn a_restore_through_a_linked_directory() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("conf");
    let elsewhere = dir.path().join("elsewhere");
    write(&elsewhere, "global.toml", "echo_mode = \"hide\"\n");
    fs::create_dir(&root).unwrap();
    std::os::unix::fs::symlink(&elsewhere, root.join("clients")).unwrap();
    migrate(&root, &[ECHO_MODE]).unwrap();
    let restored = migrate::restore(&root, &[ECHO_MODE], true).unwrap();
    assert_eq!(restored.files, ["clients/global.toml"]);
    assert_eq!(read(&elsewhere, "global.toml"), "echo_mode = \"hide\"\n");
}

#[test]
fn a_restore_of_a_clients_directory_in_another_case() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "Clients/global.toml", "echo_mode = \"hide\"\n");
    if !root.join("clients").exists() {
        // The file system tells case apart, so Clients is no directory of the clients.
        return;
    }
    migrate(root, &[ECHO_MODE]).unwrap();
    let restored = migrate::restore(root, &[ECHO_MODE], true).unwrap();
    assert_eq!(restored.files, ["clients/global.toml"]);
    assert_eq!(read(root, "Clients/global.toml"), "echo_mode = \"hide\"\n");
}

#[test]
fn a_restore_with_no_apply() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "clients/global.toml", "echo_mode = \"hide\"\n");
    migrate(root, &[ECHO_MODE]).unwrap();
    let restored = migrate::restore(root, &[ECHO_MODE], false).unwrap();
    assert_eq!(restored.files, ["clients/global.toml"]);
    assert_eq!(read(root, "clients/global.toml"), "echo = \"hide\"\n");
}

#[test]
fn a_file_edited_after_the_migration() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "clients/global.toml", "echo_mode = \"hide\"\n");
    migrate(root, &[ECHO_MODE]).unwrap();
    write(root, "clients/global.toml", "echo = \"show\"\n");
    let restored = migrate::restore(root, &[ECHO_MODE], true).unwrap();
    assert_eq!(restored.files, Vec::<String>::new());
    assert_eq!(restored.refused.len(), 1);
    assert_eq!(restored.refused[0].0, "clients/global.toml");
    assert_eq!(read(root, "clients/global.toml"), "echo = \"show\"\n");
}

#[test]
fn a_restore_of_two_steps() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "clients/global.toml", "echo_mode = \"visible\"\n");
    migrate(root, &[ECHO_MODE, ECHO_SHOW]).unwrap();
    let restored = migrate::restore(root, &[ECHO_MODE, ECHO_SHOW], true).unwrap();
    assert_eq!(restored.files, ["clients/global.toml"]);
    assert_eq!(
        read(root, "clients/global.toml"),
        "echo_mode = \"visible\"\n"
    );
}

/// A configuration directory with the game `alpha` and the world `alpha/aria`.
fn world_dir() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "games/alpha.toml",
        "extends = \"tinymux\"\nhost = \"127.0.0.1\"\nport = 4201\n",
    );
    write(dir.path(), "characters/alpha/aria.toml", "");
    dir
}

/// A builder of a host over `dir` with `steps`, whose notices go to the returned list.
fn builder(dir: &Path, steps: &'static [Step]) -> (HostBuilder, Arc<Mutex<Vec<String>>>) {
    let notices = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&notices);
    let builder = HostBuilder::new(Some(dir), DirSnapshot::take(dir).unwrap())
        .migration_steps(steps)
        .notices(Box::new(move |notice| {
            sink.lock().unwrap().push(notice.to_string());
        }));
    (builder, notices)
}

/// The notices of `notices` that hold `path`.
fn notices_of(notices: &Mutex<Vec<String>>, path: &str) -> Vec<String> {
    notices
        .lock()
        .unwrap()
        .iter()
        .filter(|notice| notice.contains(path))
        .cloned()
        .collect()
}

/// A host that serves, until the test drops it.
struct Serving {
    _dir: TempDir,
    socket: PathBuf,
    stop: Option<oneshot::Sender<()>>,
    task: Option<JoinHandle<()>>,
}

impl Serving {
    /// Opens the host of `builder` and serves it on a socket in a private directory.
    fn start(builder: HostBuilder) -> Self {
        let host = builder.open().unwrap();
        let dir = tempfile::Builder::new()
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir()
            .unwrap();
        let socket = dir.path().join("s.sock");
        let identity = Identity {
            version: "test".to_owned(),
            binary_size: 0,
            binary_modified_ns: 0,
        };
        let control = Control::new(identity, Box::new(|| Box::pin(async { Ok(()) })));
        let (stop, stopped) = oneshot::channel::<()>();
        let served = UnixSocket::bind(&socket).unwrap();
        let task = tokio::spawn(async move {
            host.serve(served, control, async move {
                let _ = stopped.await;
            })
            .await
            .unwrap();
        });
        Self {
            _dir: dir,
            socket,
            stop: Some(stop),
            task: Some(task),
        }
    }

    /// A client of one service of the host, which `client` makes.
    fn client<C>(&self, client: impl FnOnce(SharedHttp2Connection, ClientConfig) -> C) -> C {
        let authority = axum::http::Uri::from_static("http://localhost");
        let connection = Http2Connection::lazy_unix(&self.socket, authority.clone()).shared(16);
        client(connection, ClientConfig::new(authority))
    }
}

impl Drop for Serving {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(task) = self.task.take() {
            task.abort();
        }
    }
}

#[tokio::test]
async fn an_old_client_layer_at_start() {
    let dir = world_dir();
    write(dir.path(), "clients/global.toml", "echo_mode = \"hide\"\n");
    let (builder, notices) = builder(dir.path(), &[ECHO_MODE]);
    let serving = Serving::start(builder);
    let lines = notices_of(&notices, "clients/global.toml");
    assert!(
        lines.len() == 1
            && lines[0].contains("echo-mode")
            && lines[0].contains("mu migrate --apply"),
        "{lines:?}"
    );
    let worlds = serving
        .client(proto::ViewServiceClient::new)
        .list_worlds(proto::ListWorldsRequest::default())
        .await
        .unwrap()
        .into_owned();
    let names: Vec<&str> = worlds
        .worlds
        .iter()
        .map(|world| world.name.as_str())
        .collect();
    assert_eq!(names, ["alpha/aria"]);
}

#[test]
fn an_old_world_file_at_start() {
    let dir = world_dir();
    write(
        dir.path(),
        "characters/alpha/aria.toml",
        "port_number = 4201\n",
    );
    let (builder, _) = builder(dir.path(), &[PORT_NAME]);
    let Err(HostError::Config(error)) = builder.open() else {
        panic!("the start of an old world file fails");
    };
    let error = error.to_string();
    assert!(
        error.contains("characters/alpha/aria.toml")
            && error.contains("port-name")
            && error.contains("mu migrate --apply"),
        "{error}"
    );
}

#[test]
fn a_bad_file_in_no_old_form() {
    let dir = world_dir();
    write(dir.path(), "clients/global.toml", "echo = \"loud\"\n");
    let (builder, notices) = builder(dir.path(), &[ECHO_MODE]);
    drop(builder.open().unwrap());
    let lines = notices_of(&notices, "clients/global.toml");
    assert!(
        lines.len() == 1 && lines[0].contains("echo") && !lines[0].contains("mu migrate"),
        "{lines:?}"
    );
}

#[tokio::test]
async fn a_start_keeps_the_old_file() {
    let dir = world_dir();
    write(dir.path(), "clients/global.toml", "echo_mode = \"hide\"\n");
    let (builder, _) = builder(dir.path(), &[ECHO_MODE]);
    let serving = Serving::start(builder);
    serving
        .client(proto::PlayServiceClient::new)
        .reload_config(proto::ReloadConfigRequest::default())
        .await
        .unwrap();
    assert_eq!(
        read(dir.path(), "clients/global.toml"),
        "echo_mode = \"hide\"\n"
    );
    assert!(
        !dir.path()
            .join("clients/global.toml.before-echo-mode")
            .exists()
    );
}

/// The configuration of the device `laptop` of a TUI on Linux.
async fn laptop_config(serving: &Serving) -> proto::GetClientConfigResponse {
    serving
        .client(proto::ViewServiceClient::new)
        .get_client_config(proto::GetClientConfigRequest {
            kind: "tui".to_owned(),
            os: "linux".to_owned(),
            device: "laptop".to_owned(),
            ..Default::default()
        })
        .await
        .unwrap()
        .into_owned()
}

/// A call of the migration of the host `serving`.
async fn migrate_call(serving: &Serving, restore: bool) -> proto::MigrateConfigResponse {
    serving
        .client(proto::ServerServiceClient::new)
        .migrate_config(proto::MigrateConfigRequest {
            restore,
            ..Default::default()
        })
        .await
        .unwrap()
        .into_owned()
}

#[tokio::test]
async fn a_migration_through_the_server() {
    let dir = world_dir();
    write(dir.path(), "clients/global.toml", "echo_mode = \"hide\"\n");
    let (builder, _) = builder(dir.path(), &[ECHO_MODE]);
    let serving = Serving::start(builder);
    let reply = migrate_call(&serving, false).await;
    let files: Vec<(&str, Vec<&str>)> = reply
        .files
        .iter()
        .map(|file| {
            let steps = file.steps.iter().map(String::as_str).collect();
            (file.path.as_str(), steps)
        })
        .collect();
    assert_eq!(files, [("clients/global.toml", vec!["echo-mode"])]);
    let config = laptop_config(&serving).await;
    assert_eq!(
        (
            config.echo.as_str(),
            config.sources.get("echo").map(String::as_str)
        ),
        ("hide", Some("clients/global.toml"))
    );
}

#[tokio::test]
async fn a_server_with_nothing_to_migrate() {
    let dir = world_dir();
    write(dir.path(), "clients/global.toml", "echo = \"hide\"\n");
    let before = files(dir.path());
    let (builder, _) = builder(dir.path(), &[ECHO_MODE]);
    let serving = Serving::start(builder);
    let reply = migrate_call(&serving, false).await;
    assert_eq!(reply.files.len(), 0);
    assert_eq!(files(dir.path()), before);
}

#[tokio::test]
async fn a_restore_through_the_server() {
    let dir = world_dir();
    write(dir.path(), "clients/global.toml", "echo_mode = \"hide\"\n");
    let (builder, _) = builder(dir.path(), &[ECHO_MODE]);
    let serving = Serving::start(builder);
    migrate_call(&serving, false).await;
    assert_eq!(read(dir.path(), "clients/global.toml"), "echo = \"hide\"\n");
    let reply = migrate_call(&serving, true).await;
    let paths: Vec<&str> = reply.files.iter().map(|file| file.path.as_str()).collect();
    assert_eq!(paths, ["clients/global.toml"]);
    assert_eq!(
        read(dir.path(), "clients/global.toml"),
        "echo_mode = \"hide\"\n"
    );
    let config = laptop_config(&serving).await;
    let notices: Vec<&str> = config
        .notices
        .iter()
        .filter(|notice| notice.path == "clients/global.toml")
        .map(|notice| notice.text.as_str())
        .collect();
    assert!(
        notices.len() == 1 && notices[0].contains("echo-mode"),
        "{notices:?}"
    );
}

/// Each entry of 0.1.0 that a key could run, with the tables that could bind it: `P` for
/// `[keys]`, `M` for `[keys.modal]`, `C` for `[keys.completion]` and `A` for `[keys.arrange]`.
/// A copy, so that a later change of the entry table does not change it.
const ENTRIES_0_1_0: &[(&str, &str)] = &[
    ("send", "P"),
    ("send-lines", "P"),
    ("newline", "P"),
    ("join-lines", "P"),
    ("delete-to-line-start", "P"),
    ("undo", "PA"),
    ("redo", "P"),
    ("complete", "P"),
    ("complete-next", "P"),
    ("complete-menu", "P"),
    ("ignore", "P"),
    ("history-prev", "P"),
    ("history-next", "P"),
    ("history-search", "P"),
    ("scroll-page-up", "P"),
    ("scroll-page-down", "P"),
    ("scroll-up", "P"),
    ("scroll-down", "P"),
    ("scroll-top", "P"),
    ("scroll-bottom", "P"),
    ("focus-1", "P"),
    ("focus-2", "P"),
    ("focus-3", "P"),
    ("focus-4", "P"),
    ("focus-5", "P"),
    ("focus-6", "P"),
    ("focus-7", "P"),
    ("focus-8", "P"),
    ("focus-9", "P"),
    ("alert-dismiss", "P"),
    ("focus-next", "P"),
    ("focus-prev", "P"),
    ("editor-next", "P"),
    ("connect", "P"),
    ("disconnect", "P"),
    ("refresh-player-names", "P"),
    ("quiet", "P"),
    ("pane-next", "P"),
    ("layout-list", "P"),
    ("layout-next", "P"),
    ("layout-plan", "P"),
    ("layout-here", "P"),
    ("arrange", "P"),
    ("arrange-save", "A"),
    ("arrange-cancel", "A"),
    ("arrange-pick-1", "A"),
    ("arrange-pick-2", "A"),
    ("arrange-pick-3", "A"),
    ("arrange-pick-4", "A"),
    ("arrange-pick-5", "A"),
    ("arrange-pick-6", "A"),
    ("arrange-pick-7", "A"),
    ("arrange-pick-8", "A"),
    ("arrange-pick-9", "A"),
    ("arrange-pick-10", "A"),
    ("arrange-pick-11", "A"),
    ("arrange-pick-12", "A"),
    ("arrange-pick-13", "A"),
    ("arrange-pick-14", "A"),
    ("arrange-pick-15", "A"),
    ("arrange-pick-16", "A"),
    ("arrange-pick-17", "A"),
    ("arrange-pick-18", "A"),
    ("arrange-pick-19", "A"),
    ("arrange-pick-20", "A"),
    ("arrange-pick-21", "A"),
    ("arrange-pick-22", "A"),
    ("arrange-pick-23", "A"),
    ("arrange-pick-24", "A"),
    ("arrange-pick-25", "A"),
    ("arrange-pick-26", "A"),
    ("arrange-above", "A"),
    ("arrange-below", "A"),
    ("arrange-left", "A"),
    ("arrange-right", "A"),
    ("arrange-stack", "A"),
    ("arrange-grow", "A"),
    ("arrange-shrink", "A"),
    ("arrange-hide", "A"),
    ("arrange-add", "A"),
    ("modal-close", "MC"),
    ("modal-up", "MC"),
    ("modal-down", "MC"),
    ("modal-page-up", "M"),
    ("modal-page-down", "M"),
    ("modal-top", "M"),
    ("modal-bottom", "M"),
    ("modal-run", "MC"),
    ("modal-erase", "MC"),
    ("leader", "P"),
    ("help", "PM"),
    ("commands", "PM"),
    ("quit", "PMCA"),
];

/// A client layer with old entry names in each keys table, a leader sequence, a comment, and a
/// `[world-layouts]` value that is the name of an old entry.
const OLD_NAMES: &str = r#"# my keys
[keys]
"alt+n" = "focus-next" # next world
"ctrl+o" = "send-lines"
"f5" = "ignore"
"leader f n" = "focus-next"

[keys.modal]
"ctrl+a" = "search-worlds"
"tab" = "search-kinds"

[keys.completion]
"ctrl+q" = "quit"

[keys.arrange]
"u" = "undo"

[world-layouts]
"alpha/aria" = "quit"
"#;

#[test]
fn old_entry_names_migrate() {
    let dir = TempDir::new().unwrap();
    write(dir.path(), "clients/global.toml", OLD_NAMES);
    let migrated = migrate(dir.path(), migrate::STEPS).unwrap();
    assert_eq!(
        (migrated.len(), read(dir.path(), "clients/global.toml")),
        (
            1,
            r#"# my keys
[keys]
"alt+n" = "world-next" # next world
"ctrl+o" = "editor-send-lines"
"f5" = "none"
"leader f n" = "world-next"

[keys.modal]
"ctrl+a" = "none"
"tab" = "search-kind-next"

[keys.completion]
"ctrl+q" = "client-quit"

[keys.arrange]
"u" = "editor-undo"

[world-layouts]
"alpha/aria" = "quit"
"#
            .to_owned()
        )
    );
}

#[test]
fn old_modal_and_arrange_names_migrate() {
    let dir = TempDir::new().unwrap();
    write(
        dir.path(),
        "clients/global.toml",
        "[keys]\n\"f9\" = \"layout-here\"\n\n[keys.modal]\n\"f1\" = \"help\"\n\n[keys.arrange]\n\"q\" = \"quit\"\n",
    );
    migrate(dir.path(), migrate::STEPS).unwrap();
    assert_eq!(
        read(dir.path(), "clients/global.toml"),
        "[keys]\n\"f9\" = \"layout-forget\"\n\n[keys.modal]\n\"f1\" = \"help-toggle\"\n\n[keys.arrange]\n\"q\" = \"client-quit\"\n"
    );
}

/// A key for each place in a table: `alt+a` to `alt+z`, then `ctrl+alt+a` to `ctrl+alt+z`.
fn key_of(place: usize) -> String {
    let letter = char::from(b'a' + u8::try_from(place % 26).unwrap());
    if place < 26 {
        format!("alt+{letter}")
    } else {
        format!("ctrl+alt+{letter}")
    }
}

#[test]
fn every_old_binding_loads_after_the_step() {
    let mut text = String::new();
    for (letter, table) in [
        ('P', "keys"),
        ('M', "keys.modal"),
        ('C', "keys.completion"),
        ('A', "keys.arrange"),
    ] {
        writeln!(text, "[{table}]").unwrap();
        let names = ENTRIES_0_1_0
            .iter()
            .filter(|(_, tables)| tables.contains(letter));
        for (place, (name, _)) in names.enumerate() {
            writeln!(text, "\"{}\" = \"{name}\"", key_of(place)).unwrap();
        }
    }
    let dir = TempDir::new().unwrap();
    write(dir.path(), "clients/global.toml", &text);
    let migrated = migrate(dir.path(), migrate::STEPS).map_err(|error| error.reason);
    let after = read(dir.path(), "clients/global.toml");
    assert_eq!(
        (
            migrated.map(|files| files.len()),
            migrate::old_forms(migrate::STEPS, "clients/global.toml", &after),
        ),
        (Ok(1), Vec::<&str>::new()),
        "{after}"
    );
}

/// The error of a run of each shipped step on a client layer with `text`.
fn failed_layer(text: &str) -> String {
    let dir = TempDir::new().unwrap();
    write(dir.path(), "clients/global.toml", text);
    let error = migrate(dir.path(), migrate::STEPS).unwrap_err().to_string();
    assert_eq!(read(dir.path(), "clients/global.toml"), text);
    error
}

#[test]
fn a_failed_run_names_the_old_entry_beside_the_new_one() {
    let error = failed_layer("[keys]\nx = \"focus-next\"\n\"alt+n\" = \"search-kinds\"\n");
    assert!(
        error.ends_with("(the file holds search-kinds, whose new form is search-kind-next)"),
        "{error}"
    );
}

#[test]
fn a_failed_run_names_the_old_entry_of_the_bad_binding() {
    // The reason lists `help-toggle`, the new name of the good binding.
    let error =
        failed_layer("[keys]\nf1 = \"help\"\n\n[keys.modal]\n\"ctrl+a\" = \"focus-next\"\n");
    assert!(
        error.ends_with("(the file holds focus-next, whose new form is world-next)"),
        "{error}"
    );
}

#[test]
fn a_failed_run_names_the_old_argument_of_the_bad_binding() {
    let error = failed_layer(
        "[keys]\n\"alt+1\" = \"world-switch-1\"\n\n[keys.modal]\n\"ctrl+b\" = \"world-switch-2\"\n",
    );
    assert!(
        error.ends_with("(the file holds world-switch-2, whose new form is world-switch 2)"),
        "{error}"
    );
}

#[test]
fn a_failed_run_names_an_entry_that_the_user_wrote_one_time() {
    let error = failed_layer("[keys]\n\"alt+n\" = \"focus-next\"\n\"alt+p\" = \"fly\"\n");
    assert!(error.ends_with("no entry is named fly"), "{error}");
}

#[test]
fn a_leader_sequence_keeps_its_keys() {
    let dir = TempDir::new().unwrap();
    write(
        dir.path(),
        "clients/devices/laptop.toml",
        "[keys]\n\"leader f n\" = \"focus-next\"\n",
    );
    migrate(dir.path(), migrate::STEPS).unwrap();
    assert_eq!(
        read(dir.path(), "clients/devices/laptop.toml"),
        "[keys]\n\"leader f n\" = \"world-next\"\n"
    );
}

#[test]
fn new_names_need_no_step() {
    let text = "[keys]\n\"alt+n\" = \"world-next\"\n";
    let dir = TempDir::new().unwrap();
    write(dir.path(), "clients/global.toml", text);
    assert_eq!(
        (
            migrate::old_forms(migrate::STEPS, "clients/global.toml", text),
            migrate(dir.path(), migrate::STEPS).unwrap(),
            read(dir.path(), "clients/global.toml"),
        ),
        (Vec::<&str>::new(), Vec::new(), text.to_owned())
    );
}

// The step `key-arguments`, on a client layer of the build before it.

const GLOBAL: &str = "clients/global.toml";

/// Runs every step on the client layer `text`, and gives the names of the steps that migrated
/// the file, and the file after the run.
fn migrated_layer(dir: &TempDir, text: &str) -> (Vec<String>, String) {
    write(dir.path(), GLOBAL, text);
    let migrated = migrate(dir.path(), migrate::STEPS).unwrap();
    let steps = migrated.into_iter().flat_map(|file| file.steps);
    (steps.collect(), read(dir.path(), GLOBAL))
}

/// The check of the table `[keys]` of the client layer `text`, as the load of a layer runs it.
fn keys_load(text: &str) -> Result<usize, String> {
    let file: DocumentMut = text.parse().expect("a TOML file");
    let keys = file["keys"].as_table().expect("the table keys");
    let keys: BTreeMap<String, String> = keys
        .iter()
        .map(|(key, value)| (key.to_owned(), value.as_str().expect("a text").to_owned()))
        .collect();
    mu_config::check_keys(mu_config::KeyContext::Panes, &keys)
        .map(|bindings| bindings.len())
        .map_err(|error| error.reason)
}

#[test]
fn the_migration_rewrites_the_values() {
    let old = "# my keys\n[keys]\n\"alt+2\" = \"world-switch-2\"\n\"f7\" = \"tab-next\"\n\"f9\" = \"tab-send\"\n\"leader g 3\" = \"world-switch-3\"\n";
    let new = "# my keys\n[keys]\n\"alt+2\" = \"world-switch 2\"\n\"f7\" = \"pane-tab-next\"\n\"f9\" = \"pane-tab-send\"\n\"leader g 3\" = \"world-switch 3\"\n";
    let dir = TempDir::new().unwrap();
    let (steps, after) = migrated_layer(&dir, old);
    assert_eq!(
        (
            steps,
            after.as_str(),
            read(dir.path(), "clients/global.toml.before-key-arguments").as_str(),
            keys_load(&after)
        ),
        (vec!["key-arguments".to_owned()], new, old, Ok(4))
    );
}

#[test]
fn the_first_and_the_last_place() {
    let dir = TempDir::new().unwrap();
    let (_, after) = migrated_layer(
        &dir,
        "[keys]\n\"alt+1\" = \"world-switch-1\"\n\"alt+9\" = \"world-switch-9\"\n",
    );
    assert_eq!(
        after,
        "[keys]\n\"alt+1\" = \"world-switch 1\"\n\"alt+9\" = \"world-switch 9\"\n"
    );
}

#[test]
fn a_name_of_before_both_steps() {
    let old = "[keys]\n\"alt+2\" = \"focus-2\"\n";
    let dir = TempDir::new().unwrap();
    let (steps, after) = migrated_layer(&dir, old);
    assert_eq!(
        (
            steps,
            after.as_str(),
            read(dir.path(), "clients/global.toml.before-command-names").as_str(),
            read(dir.path(), "clients/global.toml.before-key-arguments").as_str(),
            keys_load(&after)
        ),
        (
            vec!["command-names".to_owned(), "key-arguments".to_owned()],
            "[keys]\n\"alt+2\" = \"world-switch 2\"\n",
            old,
            "[keys]\n\"alt+2\" = \"world-switch-2\"\n",
            Ok(1)
        )
    );
}

#[test]
fn a_layer_with_new_values_only() {
    let text = "[keys]\n\"alt+2\" = \"world-switch 2\"\n\"f7\" = \"pane-tab-next\"\n";
    let dir = TempDir::new().unwrap();
    assert_eq!(
        (
            migrate::old_forms(migrate::STEPS, GLOBAL, text),
            migrated_layer(&dir, text)
        ),
        (Vec::<&str>::new(), (Vec::new(), text.to_owned()))
    );
}

#[test]
fn a_value_outside_the_keys_tables_stays() {
    let dir = TempDir::new().unwrap();
    let (_, after) = migrated_layer(
        &dir,
        "[keys]\n\"f7\" = \"tab-next\"\n\n[world-layouts]\n\"alpha/aria\" = \"tab-next\"\n",
    );
    assert_eq!(
        after,
        "[keys]\n\"f7\" = \"pane-tab-next\"\n\n[world-layouts]\n\"alpha/aria\" = \"tab-next\"\n"
    );
}

// The step `output-worlds`, on layout files of 0.1.0.

const LAYOUT: &str = "clients/layouts/mine.toml";

/// A layout file of 0.1.0 with the plan of `main` and `chat`, and `tables` after it.
fn layout_of_0_1_0(tables: &str) -> String {
    format!(
        "place = [\"output\", \"editor below main\", \"output as chat right of main\"]\n\n{tables}"
    )
}

/// Runs every step on the layout file `text`, and gives the count of the migrated files and the
/// file after the run.
fn migrated_layout(text: &str) -> (usize, String) {
    let dir = TempDir::new().unwrap();
    write(dir.path(), LAYOUT, text);
    let migrated = migrate(dir.path(), migrate::STEPS).unwrap();
    (migrated.len(), read(dir.path(), LAYOUT))
}

#[test]
fn every_world_becomes_a_list() {
    let old = layout_of_0_1_0("[outputs.chat]\nshow = [\"chat\"]\nall_worlds = true\n");
    assert_eq!(
        migrated_layout(&old),
        (
            1,
            layout_of_0_1_0("[outputs.chat]\nshow = [\"chat\"]\nworlds = [\"*\"]\n")
        )
    );
}

#[test]
fn the_sample_of_output_worlds_loads() {
    let (count, after) = migrated_layout(migrate::OUTPUT_WORLDS.sample);
    assert_eq!(
        (count, migrate::old_forms(migrate::STEPS, LAYOUT, &after)),
        (1, Vec::<&str>::new()),
        "{after}"
    );
}

#[test]
fn the_current_world_loses_the_line() {
    let old = layout_of_0_1_0("[outputs.chat]\nshow = [\"chat\"]\nall_worlds = false\n");
    assert_eq!(
        migrated_layout(&old),
        (1, layout_of_0_1_0("[outputs.chat]\nshow = [\"chat\"]\n"))
    );
}

#[test]
fn a_comment_stays_beside_the_new_key() {
    let old = layout_of_0_1_0(
        "# chat of all games\n[outputs.chat]\nall_worlds = true  # everywhere\nshow = [\"chat\"]\n",
    );
    assert_eq!(
        migrated_layout(&old).1,
        layout_of_0_1_0(
            "# chat of all games\n[outputs.chat]\nworlds = [\"*\"]  # everywhere\nshow = [\"chat\"]\n"
        )
    );
}

#[test]
fn the_table_main() {
    let old = layout_of_0_1_0(
        "[outputs.main]\nall_worlds = false\n\n[outputs.chat]\nall_worlds = true\n",
    );
    assert_eq!(
        migrated_layout(&old).1,
        layout_of_0_1_0("[outputs.main]\n\n[outputs.chat]\nworlds = [\"*\"]\n")
    );
}

#[test]
fn the_table_main_with_every_world() {
    let old = "place = [\"output\", \"editor below main\"]\n\n[outputs.main]\nall_worlds = true\n";
    assert_eq!(
        migrated_layout(old),
        (
            1,
            "place = [\"output\", \"editor below main\"]\n\n[outputs.main]\n".to_owned()
        )
    );
}

#[test]
fn an_inline_table_of_outputs() {
    let old = layout_of_0_1_0("[outputs]\nchat = { show = [\"chat\"], all_worlds = true }\n");
    assert_eq!(
        migrated_layout(&old),
        (
            1,
            layout_of_0_1_0("[outputs]\nchat = { show = [\"chat\"], worlds = [\"*\"] }\n")
        )
    );
}

#[test]
fn a_table_with_both_keys() {
    let old = layout_of_0_1_0("[outputs.chat]\nall_worlds = true\nworlds = [\"alpha/*\"]\n");
    assert_eq!(
        migrated_layout(&old).1,
        layout_of_0_1_0("[outputs.chat]\nworlds = [\"alpha/*\"]\n")
    );
}

#[test]
fn a_value_that_is_no_boolean() {
    let dir = TempDir::new().unwrap();
    write(
        dir.path(),
        LAYOUT,
        &layout_of_0_1_0("[outputs.chat]\nall_worlds = \"yes\"\n"),
    );
    let snapshot = DirSnapshot::take(dir.path()).unwrap();
    let planned: Vec<String> = migrate::plan(&snapshot, migrate::STEPS)
        .into_iter()
        .map(|file| file.path)
        .collect();
    assert_eq!(planned, Vec::<String>::new());
}

#[test]
fn a_value_in_main_that_is_no_boolean() {
    let old = layout_of_0_1_0(
        "[outputs.main]\nall_worlds = \"yes\"\n\n[outputs.chat]\nall_worlds = true\n",
    );
    let dir = TempDir::new().unwrap();
    write(dir.path(), LAYOUT, &old);
    let migrated = migrate(dir.path(), migrate::STEPS);
    assert_eq!((migrated.is_err(), read(dir.path(), LAYOUT)), (true, old));
}

#[test]
fn a_client_layer_with_the_key() {
    let text = "[outputs.chat]\nall_worlds = true\n";
    let dir = TempDir::new().unwrap();
    write(dir.path(), "clients/global.toml", text);
    let migrated = migrate(dir.path(), migrate::STEPS).map_err(|error| error.reason);
    assert_eq!(
        (
            migrated,
            read(dir.path(), "clients/global.toml"),
            dir.path()
                .join("clients/global.toml.before-output-worlds")
                .exists()
        ),
        (Ok(Vec::new()), text.to_owned(), false)
    );
}
