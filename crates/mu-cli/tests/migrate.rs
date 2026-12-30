//! The scenarios of `mu migrate`, run on the built binary. Each test names its own socket with
//! `--server`, so no test reaches a server of the user.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;
use std::sync::Arc;

use mu_proto::__buffa::oneof::subscribe_response::Message;
use rusqlite::Connection;
use tempfile::TempDir;

use support::process::{ServerBuilder, private_tempdir, server_url};
use support::{mu_async, stderr, stdout, write_journal_fixture};

mod support;

/// A new private directory with the format 1 journal of five events as `j.db`.
fn format_1() -> (Arc<TempDir>, PathBuf) {
    let dir = Arc::new(private_tempdir());
    let path = dir.path().join("j.db");
    write_journal_fixture("journal-format-1.db", &path);
    (dir, path)
}

/// The path `<path><suffix>`.
fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

fn format_of(path: &Path) -> i64 {
    Connection::open(path)
        .unwrap()
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap()
}

/// Runs `mu migrate` with `flags` and `--server` on the socket `s.sock` of `dir`, with the
/// journal kind of the flags alone.
async fn migrate(dir: &Path, flags: &[&str]) -> Output {
    let url = server_url(&dir.join("s.sock"));
    let mut args = vec!["migrate", "--server", url.as_str()];
    args.extend_from_slice(flags);
    mu_async(&args, &[("MU_JOURNAL_KIND", None)]).await
}

#[tokio::test]
async fn a_pending_journal_migration() {
    let (dir, path) = format_1();
    let before = fs::read(&path).unwrap();
    let output = migrate(dir.path(), &["--journal-file", path.to_str().unwrap()]).await;
    let out = stdout(&output);
    let shown = path.display().to_string();
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(
        out.lines().any(|line| line.contains(&shown)
            && line.contains("format 1")
            && line.contains("format 4")),
        "{out}"
    );
    assert!(
        out.lines()
            .any(|line| line.contains("nothing written") && line.contains("mu migrate --apply")),
        "{out}"
    );
    assert_eq!(fs::read(&path).unwrap(), before);
    assert!(!beside(&path, ".format-1").exists());
}

#[tokio::test]
async fn nothing_pending() {
    let dir = private_tempdir();
    let path = dir.path().join("j.db");
    drop(mu_core::FileJournal::open(&path).unwrap());
    let output = migrate(dir.path(), &["--journal-file", path.to_str().unwrap()]).await;
    assert!(
        output.status.success() && stdout(&output).contains("nothing to migrate"),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
}

#[tokio::test]
async fn a_journal_of_the_format_1() {
    let (dir, path) = format_1();
    let output = migrate(
        dir.path(),
        &["--apply", "--journal-file", path.to_str().unwrap()],
    )
    .await;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(format_of(&path), 4);
    let copy = dir.path().join("copy.db");
    fs::copy(beside(&path, ".format-1"), &copy).unwrap();
    assert_eq!(format_of(&copy), 1);
    let config = private_tempdir();
    let server = ServerBuilder::new()
        .in_dir(&dir)
        .journal_file(&path)
        .env("MU_CONFIG", Some(config.path()))
        .start()
        .await;
    let mut stream = server.client().subscribe(1).await.unwrap();
    let Some(Message::Hello(hello)) = stream.next().await.unwrap().and_then(|m| m.message) else {
        panic!("no Hello");
    };
    assert_eq!((hello.first_seq, hello.last_seq), (1, 5));
}

#[tokio::test]
async fn the_line_of_the_verb_with_a_removal() {
    let dir = private_tempdir();
    let path = dir.path().join("j.db");
    write_journal_fixture("journal-format-3-prompts.db", &path);
    let output = migrate(
        dir.path(),
        &["--apply", "--journal-file", path.to_str().unwrap()],
    )
    .await;
    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    let parts = ["format 3", "format 4", "3 prompts with no visible text"];
    let moved = out
        .lines()
        .filter(|line| parts.iter().all(|part| line.contains(part)));
    assert_eq!(moved.count(), 1, "{out}");
}

#[tokio::test]
async fn a_journal_that_does_not_check() {
    let (dir, path) = format_1();
    Connection::open(&path)
        .unwrap()
        .execute("UPDATE events SET text = 'changed' WHERE seq = 3", [])
        .unwrap();
    let before = fs::read(&path).unwrap();
    let output = migrate(
        dir.path(),
        &["--apply", "--journal-file", path.to_str().unwrap()],
    )
    .await;
    let text = stderr(&output);
    assert!(
        output.status.code() == Some(1)
            && text.contains(&path.display().to_string())
            && text.contains("event 3"),
        "{text}"
    );
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[tokio::test]
async fn no_server_is_started() {
    let (dir, path) = format_1();
    let output = migrate(
        dir.path(),
        &["--apply", "--journal-file", path.to_str().unwrap()],
    )
    .await;
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!dir.path().join("s.sock").exists());
}

#[tokio::test]
async fn a_flag_that_names_another_journal() {
    let dir = Arc::new(private_tempdir());
    let config = private_tempdir();
    let path = dir.path().join("j.db");
    let _server = ServerBuilder::new()
        .in_dir(&dir)
        .journal_file(&path)
        .env("MU_CONFIG", Some(config.path()))
        .start()
        .await;
    let other = dir.path().join("other.db");
    let output = migrate(dir.path(), &["--journal-file", other.to_str().unwrap()]).await;
    let text = stderr(&output);
    assert!(
        output.status.code() == Some(2)
            && text.contains(&path.display().to_string())
            && text.contains(&other.display().to_string()),
        "{text}"
    );
}

#[tokio::test]
async fn a_journal_file_that_is_no_journal() {
    let dir = private_tempdir();
    let path = dir.path().join("j.db");
    fs::write(&path, "no journal").unwrap();
    let output = migrate(dir.path(), &["--journal-file", path.to_str().unwrap()]).await;
    let text = stderr(&output);
    assert!(
        output.status.code() == Some(1)
            && text.contains(&path.display().to_string())
            && text.contains("not a journal file"),
        "{text}"
    );
    assert!(
        !stdout(&output).contains("nothing to migrate"),
        "{}",
        stdout(&output)
    );
}

#[tokio::test]
async fn a_held_journal_of_an_older_format() {
    let (dir, path) = format_1();
    let before = fs::read(&path).unwrap();
    let _lock = mu_config::lock::lock_file(&beside(&path, ".lock")).unwrap();
    let output = migrate(
        dir.path(),
        &["--apply", "--journal-file", path.to_str().unwrap()],
    )
    .await;
    let text = stderr(&output);
    assert!(
        output.status.code() == Some(1) && text.contains(&path.display().to_string()),
        "{text}"
    );
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[tokio::test]
async fn the_verb_with_nothing_to_restore() {
    let dir = private_tempdir();
    let config = dir.path().join("config");
    fs::create_dir_all(config.join("clients")).unwrap();
    fs::write(config.join("clients/global.toml"), "echo = \"hide\"\n").unwrap();
    let output = migrate(
        dir.path(),
        &["--restore", "--apply", "--config", config.to_str().unwrap()],
    )
    .await;
    assert!(
        output.status.success() && stdout(&output).contains("nothing to restore"),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
}

#[tokio::test]
async fn the_variables_of_the_journal_with_a_server() {
    let dir = Arc::new(private_tempdir());
    let config = private_tempdir();
    let path = dir.path().join("j.db");
    let _server = ServerBuilder::new()
        .in_dir(&dir)
        .journal_file(&path)
        .env("MU_CONFIG", Some(config.path()))
        .start()
        .await;
    let url = server_url(&dir.path().join("s.sock"));
    let output = mu_async(
        &[
            "migrate",
            "--server",
            url.as_str(),
            "--journal-file",
            path.to_str().unwrap(),
        ],
        &[("MU_JOURNAL_KIND", Some("memory"))],
    )
    .await;
    assert!(
        output.status.success() && stdout(&output).contains("nothing to migrate"),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
}

#[tokio::test]
async fn a_failed_directory_keeps_the_line_of_the_journal() {
    use std::os::unix::fs::PermissionsExt as _;
    let (dir, path) = format_1();
    let conf = dir.path().join("conf");
    fs::create_dir(&conf).unwrap();
    fs::set_permissions(&conf, fs::Permissions::from_mode(0o000)).unwrap();
    let output = migrate(
        dir.path(),
        &[
            "--apply",
            "--journal-file",
            path.to_str().unwrap(),
            "--config",
            conf.to_str().unwrap(),
        ],
    )
    .await;
    fs::set_permissions(&conf, fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(format_of(&path), 4);
    assert!(
        stdout(&output).contains(&path.display().to_string())
            && stderr(&output).contains(&conf.display().to_string())
            && output.status.code() == Some(1),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
}

#[tokio::test]
async fn a_configuration_path_that_is_a_file() {
    let dir = private_tempdir();
    let conf = dir.path().join("conf");
    fs::write(&conf, "").unwrap();
    let output = migrate(dir.path(), &["--config", conf.to_str().unwrap()]).await;
    assert!(
        output.status.code() == Some(1) && stderr(&output).contains(&conf.display().to_string()),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
}

// The step `output-worlds` on a layout file of 0.1.0.

/// A layout file of 0.1.0 with an output `chat` of every world.
const OLD_LAYOUT: &str = "place = [\"output\", \"editor below main\", \"output as chat right of main\"]\n\n[outputs.chat]\nall_worlds = true\n";

/// A new private directory with the configuration of the layout file `OLD_LAYOUT`, and the path
/// of that file.
fn old_layout() -> (TempDir, PathBuf) {
    let dir = private_tempdir();
    let file = dir.path().join("clients/layouts/mine.toml");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, OLD_LAYOUT).unwrap();
    (dir, file)
}

/// Runs `mu migrate` with `flags`, `--server` on the socket `s.sock` of `dir` and `MU_CONFIG` set
/// to `dir`.
async fn migrate_config(dir: &Path, flags: &[&str]) -> Output {
    let url = server_url(&dir.join("s.sock"));
    let mut args = vec!["migrate", "--server", url.as_str()];
    args.extend_from_slice(flags);
    mu_async(&args, &[("MU_CONFIG", dir.to_str())]).await
}

#[tokio::test]
async fn the_plan_of_the_step() {
    let (dir, file) = old_layout();
    let output = migrate_config(dir.path(), &[]).await;
    let out = stdout(&output);
    assert!(
        out.lines().any(
            |line| line.contains("clients/layouts/mine.toml") && line.contains("output-worlds")
        ) && out
            .lines()
            .any(|line| line.contains("nothing written") && line.contains("mu migrate --apply")),
        "{out}{}",
        stderr(&output)
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), OLD_LAYOUT);
}

#[tokio::test]
async fn the_apply_of_the_step() {
    let (dir, file) = old_layout();
    let output = migrate_config(dir.path(), &["--apply"]).await;
    let after = fs::read_to_string(&file).unwrap();
    assert!(
        output.status.success()
            && after.contains("worlds = [\"*\"]")
            && !after.contains("all_worlds"),
        "{after}{}{}",
        stdout(&output),
        stderr(&output)
    );
    assert_eq!(
        fs::read_to_string(beside(&file, ".before-output-worlds")).unwrap(),
        OLD_LAYOUT
    );
}

#[tokio::test]
async fn the_restore_of_the_step() {
    let (dir, file) = old_layout();
    let applied = migrate_config(dir.path(), &["--apply"]).await;
    assert!(applied.status.success(), "{}", stderr(&applied));
    let output = migrate_config(dir.path(), &["--restore", "--apply"]).await;
    assert!(
        output.status.success(),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), OLD_LAYOUT);
}
