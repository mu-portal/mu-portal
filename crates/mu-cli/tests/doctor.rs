//! The scenarios of `mu doctor`, run on the built binary. Each test names its own socket with
//! `--server`, so no test reaches a server of the user.

use std::fs::{self, File};
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::Output;
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

use rusqlite::Connection;
use tempfile::TempDir;

use support::process::{ServerBuilder, private_tempdir, server_url};
use support::write_journal_fixture;
use support::{BASE_GAME, ConfigDir, HOST_FILE, apply_test_env, mode, mu_async, stderr, stdout};

mod support;

const MU: &str = env!("CARGO_BIN_EXE_mu");

/// The variable that the tests with a journal file clear, so that the flag alone chooses it.
const FILE_JOURNAL: (&str, Option<&str>) = ("MU_JOURNAL_KIND", None);

/// A new private directory, and its path with each link resolved.
fn new_dir() -> (Arc<TempDir>, PathBuf) {
    let dir = Arc::new(private_tempdir());
    let path = fs::canonicalize(dir.path()).unwrap();
    (dir, path)
}

/// Runs `mu doctor --server unix://<socket>` with `flags` and the changes `env` of the
/// environment.
async fn doctor(socket: &Path, flags: &[&str], env: &[(&str, Option<&str>)]) -> Output {
    let url = server_url(socket);
    let mut args = vec!["doctor", "--server", url.as_str()];
    args.extend_from_slice(flags);
    mu_async(&args, env).await
}

/// The lines of stdout that start with `check`.
fn lines_of(output: &Output, check: &str) -> Vec<String> {
    stdout(output)
        .lines()
        .filter(|line| line.starts_with(&format!("{check}: ")))
        .map(str::to_owned)
        .collect()
}

/// The one line of stdout that starts with `check`.
#[track_caller]
fn line_of(output: &Output, check: &str) -> String {
    let lines = lines_of(output, check);
    assert_eq!(lines.len(), 1, "{}{}", stdout(output), stderr(output));
    lines[0].clone()
}

/// Asserts that `line` holds each of `parts`.
#[track_caller]
fn holds(line: &str, parts: &[&str]) {
    for part in parts {
        assert!(line.contains(part), "{part:?} is not in {line:?}");
    }
}

#[track_caller]
fn exits(output: &Output, expected: i32) {
    assert_eq!(
        output.status.code(),
        Some(expected),
        "stdout: {}\nstderr: {}\n{}",
        stdout(output),
        stderr(output),
        support::ended(output)
    );
}

fn show(path: &Path) -> &str {
    path.to_str().unwrap()
}

/// A journal file of the current format at `path`.
fn current_journal(path: &Path) {
    drop(mu_core::FileJournal::open(path).unwrap());
}

/// A copy of the built binary at `<dir>/<name>`, modified `hour` hours after the epoch.
fn copy_of_mu(dir: &Path, name: &str, hour: u64) -> PathBuf {
    let copy = dir.join(name);
    fs::copy(MU, &copy).unwrap();
    File::options()
        .write(true)
        .open(&copy)
        .unwrap()
        .set_modified(UNIX_EPOCH + Duration::from_secs(hour * 3600))
        .unwrap();
    copy
}

/// The configuration directory `<dir>/conf` with the world `alpha/aria`.
fn base_conf(dir: &Path) -> ConfigDir {
    ConfigDir::at(dir, "conf").with_base()
}

/// A server with the configuration directory `conf` on the socket `s.sock` of `dir`.
fn server_on(dir: &Arc<TempDir>, conf: &Path) -> ServerBuilder {
    ServerBuilder::new()
        .in_dir(dir)
        .env("MU_CONFIG", Some(conf))
}

// mu doctor prints one line for each check

#[tokio::test]
async fn an_installation_with_no_fault() {
    let (_dir, path) = new_dir();
    let conf = base_conf(&path);
    let journal = path.join("j.db");
    let output = doctor(
        &path.join("s.sock"),
        &[
            "--config",
            show(conf.path()),
            "--journal-file",
            show(&journal),
        ],
        &[FILE_JOURNAL],
    )
    .await;
    let checks: Vec<String> = stdout(&output)
        .lines()
        .map(|line| line.split(':').next().unwrap().to_owned())
        .collect();
    assert_eq!(
        checks,
        ["journal", "pictures", "configuration", "socket", "server"],
        "{}",
        stdout(&output)
    );
    assert!(!stdout(&output).contains("problem"), "{}", stdout(&output));
    exits(&output, 0);
}

// The exit status of mu doctor

#[tokio::test]
async fn one_problem() {
    let (dir, path) = new_dir();
    let journal = path.join("j.db");
    write_journal_fixture("journal-format-1.db", &journal);
    let output = doctor(
        &dir.path().join("s.sock"),
        &["--journal-file", show(&journal)],
        &[FILE_JOURNAL],
    )
    .await;
    exits(&output, 1);
}

#[tokio::test]
async fn an_unknown_flag() {
    let output = mu_async(&["doctor", "--no-such-flag"], &[]).await;
    exits(&output, 2);
}

// mu doctor changes nothing

#[tokio::test]
async fn doctor_changes_nothing() {
    let (_dir, path) = new_dir();
    let journal = path.join("j.db");
    write_journal_fixture("journal-format-1.db", &journal);
    let before = fs::read(&journal).unwrap();
    doctor(
        &path.join("s.sock"),
        &["--journal-file", show(&journal)],
        &[FILE_JOURNAL],
    )
    .await;
    assert_eq!(fs::read(&journal).unwrap(), before);
    assert!(!path.join("j.db.format-1").exists());
}

#[tokio::test]
async fn an_open_socket_directory_stays_as_it_is() {
    let (_dir, path) = new_dir();
    let run = path.join("run");
    fs::create_dir(&run).unwrap();
    fs::set_permissions(&run, fs::Permissions::from_mode(0o755)).unwrap();
    doctor(&run.join("s.sock"), &[], &[]).await;
    assert_eq!(mode(&run), 0o755);
}

// mu doctor starts no server

#[tokio::test]
async fn no_server() {
    let (_dir, path) = new_dir();
    let socket = path.join("s.sock");
    let output = doctor(&socket, &[], &[]).await;
    holds(&line_of(&output, "server"), &["note", show(&socket)]);
    assert!(!socket.exists());
}

// The check of the journal reports its migration state

#[tokio::test]
async fn a_journal_of_an_older_format() {
    let (_dir, path) = new_dir();
    let journal = path.join("j.db");
    write_journal_fixture("journal-format-2.db", &journal);
    let output = doctor(
        &path.join("s.sock"),
        &["--journal-file", show(&journal)],
        &[FILE_JOURNAL],
    )
    .await;
    holds(
        &line_of(&output, "journal"),
        &["problem", show(&journal), "format 2", "mu migrate --apply"],
    );
}

#[tokio::test]
async fn a_journal_of_a_later_format() {
    let (_dir, path) = new_dir();
    let journal = path.join("j.db");
    current_journal(&journal);
    Connection::open(&journal)
        .unwrap()
        .pragma_update(None, "user_version", 5)
        .unwrap();
    let output = doctor(
        &path.join("s.sock"),
        &["--journal-file", show(&journal)],
        &[FILE_JOURNAL],
    )
    .await;
    holds(
        &line_of(&output, "journal"),
        &["problem", show(&journal), "format 5"],
    );
}

#[tokio::test]
async fn a_file_that_is_not_a_journal() {
    let (_dir, path) = new_dir();
    let journal = path.join("j.db");
    fs::write(&journal, "keep").unwrap();
    let output = doctor(
        &path.join("s.sock"),
        &["--journal-file", show(&journal)],
        &[FILE_JOURNAL],
    )
    .await;
    holds(&line_of(&output, "journal"), &["problem", show(&journal)]);
}

#[tokio::test]
async fn a_current_journal() {
    let (_dir, path) = new_dir();
    let journal = path.join("j.db");
    current_journal(&journal);
    let output = doctor(
        &path.join("s.sock"),
        &["--journal-file", show(&journal)],
        &[FILE_JOURNAL],
    )
    .await;
    holds(&line_of(&output, "journal"), &["ok", "format 4"]);
}

#[tokio::test]
async fn a_server_with_a_memory_journal() {
    let server = ServerBuilder::new().start().await;
    let output = doctor(server.socket(), &[], &[]).await;
    holds(&line_of(&output, "journal"), &["ok", "memory"]);
}

#[tokio::test]
async fn a_memory_journal_with_no_server() {
    let (_dir, path) = new_dir();
    let output = doctor(
        &path.join("s.sock"),
        &["--journal-kind", "memory"],
        &[FILE_JOURNAL],
    )
    .await;
    holds(&line_of(&output, "journal"), &["ok", "memory"]);
}

// The check of the pictures file reports and asks nothing

#[tokio::test]
async fn a_pictures_file_that_is_not_a_database() {
    let (_dir, path) = new_dir();
    let cache = path.join("cache");
    let file = cache.join("mu/images.db");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "keep").unwrap();
    let output = doctor(
        &path.join("s.sock"),
        &[],
        &[("XDG_CACHE_HOME", Some(show(&cache)))],
    )
    .await;
    holds(&line_of(&output, "pictures"), &["note", show(&file)]);
}

// The check of the configuration reports each bad file and each old form

#[tokio::test]
async fn a_bad_world_file() {
    let (_dir, path) = new_dir();
    let conf = base_conf(&path).file("characters/alpha/aria.toml", "port = 0\n");
    let output = doctor(&path.join("s.sock"), &["--config", show(conf.path())], &[]).await;
    holds(
        &line_of(&output, "configuration"),
        &["problem", "characters/alpha/aria.toml", "port"],
    );
}

#[tokio::test]
async fn each_bad_file_at_once() {
    let (_dir, path) = new_dir();
    let conf = ConfigDir::at(&path, "conf")
        .file("games/alpha.toml", BASE_GAME)
        .file("games/beta.toml", BASE_GAME)
        .file("characters/alpha/aria.toml", "port = 0\n")
        .file("characters/beta/bob.toml", "port = 0\n")
        .file(HOST_FILE, "echo = \"loud\"\n")
        .file("server.toml", "colour = 1\n");
    let output = doctor(&path.join("s.sock"), &["--config", show(conf.path())], &[]).await;
    let problems: Vec<String> = lines_of(&output, "configuration")
        .into_iter()
        .filter(|line| line.contains("problem"))
        .collect();
    assert_eq!(problems.len(), 4, "{problems:#?}");
    for (file, cause) in [
        ("characters/alpha/aria.toml", "port"),
        ("characters/beta/bob.toml", "port"),
        (HOST_FILE, "echo"),
        ("server.toml", "colour"),
    ] {
        assert!(
            problems
                .iter()
                .any(|line| line.contains(file) && line.contains(cause)),
            "{file}: {problems:#?}"
        );
    }
}

#[tokio::test]
async fn a_bad_client_layer() {
    let (_dir, path) = new_dir();
    let conf = base_conf(&path).file(HOST_FILE, "echo = \"loud\"\n");
    let output = doctor(&path.join("s.sock"), &["--config", show(conf.path())], &[]).await;
    holds(
        &line_of(&output, "configuration"),
        &["problem", HOST_FILE, "echo"],
    );
}

#[tokio::test]
async fn a_device_layer_whose_name_is_no_id() {
    let (_dir, path) = new_dir();
    let conf = base_conf(&path).file("clients/devices/laptop.toml", "echo = \"hide\"\n");
    let output = doctor(&path.join("s.sock"), &["--config", show(conf.path())], &[]).await;
    holds(
        &line_of(&output, "configuration"),
        &["problem", "clients/devices/laptop.toml", "id"],
    );
}

// The check of the socket directory

#[tokio::test]
async fn an_open_socket_directory() {
    let (_dir, path) = new_dir();
    let run = path.join("run");
    fs::create_dir(&run).unwrap();
    fs::set_permissions(&run, fs::Permissions::from_mode(0o755)).unwrap();
    let output = doctor(&run.join("s.sock"), &[], &[]).await;
    holds(
        &line_of(&output, "socket"),
        &["problem", show(&run), "0755"],
    );
    exits(&output, 1);
}

#[tokio::test]
async fn a_private_socket_directory() {
    let (_dir, path) = new_dir();
    let run = path.join("run");
    fs::create_dir(&run).unwrap();
    fs::set_permissions(&run, fs::Permissions::from_mode(0o700)).unwrap();
    let output = doctor(&run.join("s.sock"), &[], &[]).await;
    holds(&line_of(&output, "socket"), &["ok"]);
}

// The check of the server

#[tokio::test]
async fn a_server_of_the_same_build() {
    let server = ServerBuilder::new().start().await;
    let output = doctor(server.socket(), &[], &[]).await;
    holds(&line_of(&output, "server"), &["ok"]);
}

#[tokio::test]
async fn a_server_of_another_build() {
    let builder = ServerBuilder::new();
    let old = copy_of_mu(builder.dir(), "mu-old", 1);
    let new = copy_of_mu(builder.dir(), "mu-new", 2);
    let server = builder.program(&old).start().await;
    let url = server_url(server.socket());
    let mut command = tokio::process::Command::new(&new);
    command.args(["doctor", "--server", url.as_str()]);
    apply_test_env(command.as_std_mut());
    let output = command.output().await.unwrap();
    holds(
        &line_of(&output, "server"),
        &["problem", "mu server restart"],
    );
}

#[tokio::test]
async fn a_listener_that_does_not_answer() {
    let (_dir, path) = new_dir();
    let socket = path.join("s.sock");
    let listener = UnixListener::bind(&socket).unwrap();
    // The thread keeps each connection open and never writes.
    std::thread::spawn(move || {
        let mut held = Vec::new();
        for stream in listener.incoming() {
            held.push(stream);
        }
    });
    let url = format!("{}?connect_wait=0.2", server_url(&socket));
    let output = mu_async(&["doctor", "--server", url.as_str()], &[]).await;
    holds(&line_of(&output, "server"), &["problem", show(&socket)]);
}

// mu doctor checks the files of a running server

#[tokio::test]
async fn the_directory_of_the_server() {
    let (dir, path) = new_dir();
    let conf = base_conf(&path);
    let other = ConfigDir::at(&path, "other");
    let server = server_on(&dir, conf.path()).start().await;
    fs::write(conf.path().join("characters/alpha/aria.toml"), "port = 0\n").unwrap();
    let output = doctor(
        server.socket(),
        &[],
        &[("MU_CONFIG", Some(show(other.path())))],
    )
    .await;
    holds(
        &line_of(&output, "configuration"),
        &["problem", "characters/alpha/aria.toml"],
    );
}

#[tokio::test]
async fn a_flag_that_names_another_directory() {
    let (dir, path) = new_dir();
    let conf = base_conf(&path);
    let other = ConfigDir::at(&path, "other");
    let server = server_on(&dir, conf.path()).start().await;
    let output = doctor(server.socket(), &["--config", show(other.path())], &[]).await;
    exits(&output, 2);
    holds(&stderr(&output), &[show(conf.path()), show(other.path())]);
}

#[tokio::test]
async fn a_flag_that_names_the_same_directory() {
    let (dir, path) = new_dir();
    let conf = base_conf(&path);
    let link = path.join("link");
    symlink(conf.path(), &link).unwrap();
    let server = server_on(&dir, conf.path()).start().await;
    let output = doctor(server.socket(), &["--config", show(&link)], &[]).await;
    assert_ne!(output.status.code(), Some(2), "{}", stderr(&output));
    holds(&line_of(&output, "configuration"), &["ok"]);
}

// mu doctor --fix runs each fix that it can

#[tokio::test]
async fn a_fix_of_an_old_journal() {
    let (_dir, path) = new_dir();
    let journal = path.join("j.db");
    write_journal_fixture("journal-format-1.db", &journal);
    let output = doctor(
        &path.join("s.sock"),
        &["--fix", "--journal-file", show(&journal)],
        &[FILE_JOURNAL],
    )
    .await;
    exits(&output, 0);
    let user_version: i64 = Connection::open(&journal)
        .unwrap()
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(user_version, 4);
    assert!(path.join("j.db.format-1").exists());
}

#[tokio::test]
async fn a_fix_of_an_open_socket_directory() {
    let (_dir, path) = new_dir();
    let run = path.join("run");
    fs::create_dir(&run).unwrap();
    fs::set_permissions(&run, fs::Permissions::from_mode(0o755)).unwrap();
    let output = doctor(&run.join("s.sock"), &["--fix"], &[]).await;
    assert_eq!(mode(&run), 0o700);
    holds(&line_of(&output, "socket"), &["ok"]);
}

#[tokio::test]
async fn a_problem_that_no_fix_solves() {
    let (_dir, path) = new_dir();
    let journal = path.join("j.db");
    fs::write(&journal, "keep").unwrap();
    let output = doctor(
        &path.join("s.sock"),
        &["--fix", "--journal-file", show(&journal)],
        &[FILE_JOURNAL],
    )
    .await;
    exits(&output, 1);
    assert_eq!(fs::read_to_string(&journal).unwrap(), "keep");
}

#[tokio::test]
async fn the_variables_of_the_paths_with_a_server() {
    let (dir, path) = new_dir();
    let journal = path.join("j.db");
    let server = ServerBuilder::new()
        .in_dir(&dir)
        .journal_file(&journal)
        .start()
        .await;
    let output = doctor(
        server.socket(),
        &[],
        &[
            ("MU_JOURNAL_KIND", Some("memory")),
            ("MU_JOURNAL_FILE", Some(show(&path.join("other.db")))),
        ],
    )
    .await;
    holds(&line_of(&output, "journal"), &["ok", show(&journal)]);
}

#[tokio::test]
async fn a_failed_fix_lets_the_next_fix_run() {
    let (_dir, path) = new_dir();
    let journal = path.join("j.db");
    write_journal_fixture("journal-format-1.db", &journal);
    let conf = path.join("conf");
    fs::create_dir(&conf).unwrap();
    fs::set_permissions(&conf, fs::Permissions::from_mode(0o000)).unwrap();
    let run = path.join("run");
    fs::create_dir(&run).unwrap();
    fs::set_permissions(&run, fs::Permissions::from_mode(0o755)).unwrap();
    let output = doctor(
        &run.join("s.sock"),
        &[
            "--fix",
            "--config",
            show(&conf),
            "--journal-file",
            show(&journal),
        ],
        &[FILE_JOURNAL],
    )
    .await;
    fs::set_permissions(&conf, fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(mode(&run), 0o700);
    holds(&line_of(&output, "socket"), &["ok"]);
    holds(&line_of(&output, "journal"), &["ok", "format 4"]);
    holds(&stderr(&output), &[show(&conf)]);
}

#[tokio::test]
async fn a_failed_fix_names_the_doctor() {
    let (_dir, path) = new_dir();
    let journal = path.join("j.db");
    write_journal_fixture("journal-format-1.db", &journal);
    let mut lock = journal.as_os_str().to_owned();
    lock.push(".lock");
    let _lock = mu_config::lock::lock_file(Path::new(&lock)).unwrap();
    let output = doctor(
        &path.join("s.sock"),
        &["--fix", "--journal-file", show(&journal)],
        &[FILE_JOURNAL],
    )
    .await;
    let text = stderr(&output);
    assert!(
        text.contains("mu doctor:") && !text.contains("mu migrate:"),
        "{text}"
    );
    holds(&line_of(&output, "journal"), &["problem", "format 1"]);
}

#[tokio::test]
async fn a_configuration_path_that_is_a_file() {
    let (_dir, path) = new_dir();
    let conf = path.join("conf");
    fs::write(&conf, "").unwrap();
    let output = doctor(&path.join("s.sock"), &["--config", show(&conf)], &[]).await;
    holds(
        &line_of(&output, "configuration"),
        &["problem", show(&conf)],
    );
    exits(&output, 1);
}

// The step `output-worlds` on a layout file of 0.1.0.

#[tokio::test]
async fn mu_doctor_before_and_after_the_step() {
    let (_dir, path) = new_dir();
    let conf = base_conf(&path).file(
        "clients/layouts/mine.toml",
        "place = [\"output\", \"editor below main\", \"output as chat right of main\"]\n\n[outputs.chat]\nall_worlds = true\n",
    );
    let socket = path.join("s.sock");
    let env = [("MU_CONFIG", conf.path().to_str())];
    let before = doctor(&socket, &[], &env).await;
    let old: Vec<String> = lines_of(&before, "configuration")
        .into_iter()
        .filter(|line| line.contains("clients/layouts/mine.toml"))
        .collect();
    assert_eq!(old.len(), 1, "{}{}", stdout(&before), stderr(&before));
    holds(&old[0], &["problem", "output-worlds", "mu migrate --apply"]);
    let url = server_url(&socket);
    let migrated = mu_async(&["migrate", "--apply", "--server", url.as_str()], &env).await;
    support::succeeded(&migrated);
    let after = doctor(&socket, &[], &env).await;
    assert!(
        !stdout(&after).contains("clients/layouts/mine.toml"),
        "{}",
        stdout(&after)
    );
}
