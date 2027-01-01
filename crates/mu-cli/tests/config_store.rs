//! The scenarios of the config-store capability, run on the built binary.

use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::Path;
use std::process::{Command, Output};

use mu_client::{ConfigScope, SaveFrom, SettingsOf};
use support::pairing::{NO_RELAYS, config_in, desk_and_laptop, settings_of};
use support::process::{PtyClient, ServerBuilder, ServerProcess, private_tempdir, server_url};
use support::{
    BARE, BASE_GAME, ConfigDir, HOST_FILE, layout_file, mu_async, of_host, paired_device, reload,
    stderr, stdout,
};

mod support;

/// Starts a server over `dir`, whose host is `laptop`, and waits until it serves.
async fn start(dir: &Path) -> ServerProcess {
    ServerBuilder::new()
        .host_device("laptop")
        .arg("--config")
        .arg(dir)
        .start()
        .await
}

/// A server of [`start`] with the paired device `tablet`, and with no relay.
async fn start_with_tablet(dir: &ConfigDir) -> ServerProcess {
    fs::write(dir.path().join("server.toml"), NO_RELAYS).unwrap();
    let builder = ServerBuilder::new().host_device("laptop");
    paired_device(&builder.dir().join("j.db"), "tablet");
    builder.arg("--config").arg(dir.path()).start().await
}

/// The lines of stderr that contain `text`.
fn lines_with(server: &ServerProcess, text: &str) -> Vec<String> {
    server
        .stderr()
        .into_iter()
        .filter(|line| line.contains(text))
        .collect()
}

/// Starts a server over `dir`, and asserts one line of stderr that holds each of `texts` and an
/// API call that succeeds.
async fn one_notice(dir: &Path, texts: &[&str]) {
    let server = start(dir).await;
    let lines = lines_with(&server, texts[0]);
    assert!(
        lines.len() == 1 && texts.iter().all(|text| lines[0].contains(text)),
        "{:?}",
        server.stderr()
    );
    server.client().list_worlds().await.unwrap();
}

/// Sets the mode 000 on `path`. False when this process can still list or read it, as root can.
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

#[tokio::test]
async fn a_bad_device_layer_at_start() {
    let dir = ConfigDir::base().file(HOST_FILE, "echo = \"loud\"\n");
    let server = start(dir.path()).await;
    let lines = lines_with(&server, HOST_FILE);
    assert!(
        lines.len() == 1 && lines[0].contains("echo"),
        "{:?}",
        server.stderr()
    );
    let worlds = server.client().list_worlds().await.unwrap();
    assert!(worlds.iter().any(|world| world.name == "alpha/aria"));
}

#[tokio::test]
async fn a_file_that_is_not_a_layer() {
    let dir = ConfigDir::empty().file("clients/extra.toml", "echo = \"show\"\n");
    one_notice(dir.path(), &["clients/extra.toml"]).await;
}

#[tokio::test]
async fn a_device_file_with_a_bad_name() {
    let dir = ConfigDir::empty().file("clients/devices/Laptop.toml", "echo = \"show\"\n");
    one_notice(dir.path(), &["clients/devices/Laptop.toml"]).await;
}

#[tokio::test]
async fn a_layer_for_an_unknown_kind() {
    let dir = ConfigDir::empty().file("clients/kinds/tiu.toml", "echo = \"show\"\n");
    let server = start(dir.path()).await;
    let lines = lines_with(&server, "clients/kinds/tiu.toml");
    assert!(
        lines.len() == 1 && lines[0].contains("\"tiu\""),
        "{:?}",
        server.stderr()
    );
}

#[tokio::test]
async fn a_layer_for_an_unknown_os() {
    let dir = ConfigDir::empty().file("clients/os/windows.toml", "echo = \"show\"\n");
    let server = start(dir.path()).await;
    let lines = lines_with(&server, "clients/os/windows.toml");
    assert!(
        lines.len() == 1 && lines[0].contains("\"windows\""),
        "{:?}",
        server.stderr()
    );
}

#[tokio::test]
async fn a_link_to_nothing_under_clients() {
    let dir = ConfigDir::empty();
    fs::create_dir_all(dir.path().join("clients/devices")).unwrap();
    symlink(dir.path().join("nothing.toml"), dir.path().join(HOST_FILE)).unwrap();
    one_notice(dir.path(), &[HOST_FILE]).await;
}

#[tokio::test]
async fn a_file_that_is_not_toml() {
    let dir = ConfigDir::empty().file("clients/notes.txt", "notes\n");
    one_notice(dir.path(), &["clients/notes.txt"]).await;
}

#[tokio::test]
async fn a_loop_of_links_under_clients() {
    let dir = ConfigDir::empty();
    let devices = dir.path().join("clients/devices");
    fs::create_dir_all(&devices).unwrap();
    symlink(&devices, devices.join("a")).unwrap();
    symlink(&devices, devices.join("b")).unwrap();
    one_notice(dir.path(), &["clients/devices/a"]).await;
}

#[tokio::test]
async fn an_unlistable_clients_directory() {
    let dir = ConfigDir::empty();
    let clients = dir.path().join("clients");
    fs::create_dir(&clients).unwrap();
    lock(&clients);
    let server = start(dir.path()).await;
    fs::set_permissions(&clients, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        lines_with(&server, "clients").len(),
        1,
        "{:?}",
        server.stderr()
    );
    server.client().list_worlds().await.unwrap();
}

#[tokio::test]
async fn a_link_to_an_unreadable_directory_under_clients() {
    // The locked directory is outside the configuration directory, and the link to it is
    // under clients/.
    let dir = ConfigDir::empty();
    let outside = tempfile::tempdir().unwrap();
    let locked_dir = outside.path().join("locked");
    fs::create_dir(&locked_dir).unwrap();
    fs::create_dir_all(dir.path().join("clients/devices")).unwrap();
    symlink(&locked_dir, dir.path().join("clients/devices/x")).unwrap();
    lock(&locked_dir);
    let server = start(dir.path()).await;
    fs::set_permissions(&locked_dir, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        lines_with(&server, "clients/devices/x").len(),
        1,
        "{:?}",
        server.stderr()
    );
    server.client().list_worlds().await.unwrap();
}

#[tokio::test]
async fn a_control_character_in_a_layer_name() {
    let dir = ConfigDir::empty().file("clients/devices/lap\u{1b}.toml", "echo = \"show\"\n");
    let server = start(dir.path()).await;
    let stderr = server.stderr().join("\n");
    assert!(
        !stderr.contains('\u{1b}') && stderr.contains('\u{fffd}'),
        "{stderr:?}"
    );
}

#[tokio::test]
async fn a_line_break_in_a_layer_name() {
    let dir = ConfigDir::empty().file("clients/devices/lap\n.toml", "echo = \"show\"\n");
    let server = start(dir.path()).await;
    assert_eq!(
        lines_with(&server, "clients/devices/lap").len(),
        1,
        "{:?}",
        server.stderr()
    );
}

#[tokio::test]
async fn a_line_break_in_a_binding() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys]\n\"alt+\\n\" = \"client-quit\"\n",
    );
    let server = start(dir.path()).await;
    assert_eq!(
        lines_with(&server, "clients/global.toml").len(),
        1,
        "{:?}",
        server.stderr()
    );
}

#[tokio::test]
async fn a_fifo_under_clients() {
    let dir = ConfigDir::empty();
    fs::create_dir_all(dir.path().join("clients/devices")).unwrap();
    let status = Command::new("mkfifo")
        .arg(dir.path().join(HOST_FILE))
        .status()
        .unwrap();
    assert!(status.success());
    one_notice(dir.path(), &[HOST_FILE]).await;
}

#[tokio::test]
async fn a_bad_world_still_stops_the_start() {
    let dir = ConfigDir::base().file("characters/alpha/aria.toml", "port = 0\n");
    let output = ServerBuilder::new()
        .arg("--config")
        .arg(dir.path())
        .output()
        .await;
    assert_eq!(output.status.code(), Some(1), "{}", support::ended(&output));
}

/// The URL of the socket of `server`.
fn url(server: &ServerProcess) -> String {
    server_url(server.socket())
}

/// Runs `mu config show` on `server`, on the OS of the test.
async fn show(server: &ServerProcess) -> Output {
    mu_async(&["config", "show", "--server", &url(server)], &[]).await
}

/// Runs `mu config show --device tablet` on `server`, on the OS of the test.
async fn show_tablet(server: &ServerProcess) -> Output {
    let args = ["config", "show", "--device", "tablet"];
    mu_async(&[&args[..], &["--server", &url(server)]].concat(), &[]).await
}

/// Whether stdout of `output` holds the line `line`.
fn has_line(output: &Output, line: &str) -> bool {
    stdout(output).lines().any(|each| each == line)
}

/// The first line of stdout.
fn first_line(output: &Output) -> String {
    stdout(output).lines().next().unwrap_or_default().to_owned()
}

/// The OS of the test, as its layer file names it.
fn os() -> &'static str {
    mu_config::Os::current().name()
}

/// Starts a server over `dir` and runs `mu config show`.
async fn show_dir(dir: &ConfigDir) -> Output {
    let server = start(dir.path()).await;
    show(&server).await
}

/// Asserts that stderr of `output` holds one line with each of `texts`, and that the
/// command succeeds.
fn one_line_with(output: &Output, texts: &[&str]) {
    let stderr = stderr(output);
    let lines: Vec<&str> = stderr
        .lines()
        .filter(|line| texts.iter().all(|text| line.contains(text)))
        .collect();
    assert!(
        lines.len() == 1 && output.status.code() == Some(0),
        "{stderr}\n{}",
        support::ended(output)
    );
}

/// Asserts that stderr of `output` holds each of `texts`.
fn stderr_has(output: &Output, texts: &[&str]) {
    let stderr = stderr(output);
    assert!(texts.iter().all(|text| stderr.contains(text)), "{stderr}");
}

#[tokio::test]
async fn no_clients_directory() {
    let output = show_dir(&ConfigDir::base()).await;
    assert!(
        output.status.code() == Some(0) && has_line(&output, "echo = \"dim\" # default"),
        "{}",
        support::ended(&output)
    );
}

#[tokio::test]
async fn a_device_with_no_file() {
    let dir = ConfigDir::empty().file(HOST_FILE, "echo = \"hide\"\n");
    let server = start_with_tablet(&dir).await;
    let output = show_tablet(&server).await;
    assert!(
        has_line(&output, "echo = \"dim\" # default") && stderr(&output).is_empty(),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
}

#[tokio::test]
async fn the_device_wins() {
    let dir = ConfigDir::empty()
        .file("clients/global.toml", "echo = \"show\"\n")
        .file(HOST_FILE, "echo = \"hide\"\n");
    let output = show_dir(&dir).await;
    assert!(
        has_line(&output, &of_host("echo = \"hide\"")),
        "{}",
        stdout(&output)
    );
}

#[tokio::test]
async fn keys_merge_key_by_key() {
    let dir = ConfigDir::empty()
        .file(
            "clients/global.toml",
            "[keys]\n\"alt+n\" = \"world-next\"\n\"alt+p\" = \"world-prev\"\n",
        )
        .file(
            &format!("clients/os/{}.toml", os()),
            "[keys]\n\"alt+p\" = \"none\"\n",
        );
    let output = show_dir(&dir).await;
    assert!(
        has_line(&output, "\"alt+n\" = \"world-next\" # clients/global.toml")
            && has_line(
                &output,
                &format!("\"alt+p\" = \"none\" # clients/os/{}.toml", os())
            ),
        "{}",
        stdout(&output)
    );
}

#[tokio::test]
async fn the_source_of_a_modal_key() {
    let dir = ConfigDir::empty()
        .file(
            "clients/global.toml",
            "[keys.modal]\n\"q\" = \"none\"\n\"f2\" = \"modal-close\"\n",
        )
        .file(HOST_FILE, "[keys.modal]\n\"q\" = \"modal-close\"\n");
    let output = show_dir(&dir).await;
    let text = stdout(&output);
    let table = text.find("\n[keys.modal]\n").unwrap_or(usize::MAX);
    let line = |line: &str| text.find(&format!("\n{line}\n")).filter(|at| *at > table);
    assert!(
        line(&of_host("\"q\" = \"modal-close\"")).is_some()
            && line("\"f2\" = \"modal-close\" # clients/global.toml").is_some()
            && text.parse::<toml::Table>().is_ok()
            && stderr(&output).is_empty(),
        "{text}"
    );
}

#[tokio::test]
async fn the_source_of_a_completion_key() {
    let dir = ConfigDir::empty().file(HOST_FILE, "[keys.completion]\n\"q\" = \"modal-close\"\n");
    let output = show_dir(&dir).await;
    let text = stdout(&output);
    let table = text.find("\n[keys.completion]\n").unwrap_or(usize::MAX);
    let line = format!("\n{}\n", of_host("\"q\" = \"modal-close\""));
    assert!(
        text.find(&line).is_some_and(|at| at > table) && stderr(&output).is_empty(),
        "{text}"
    );
}

#[tokio::test]
async fn a_modal_entry_that_the_menu_does_not_use() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys.completion]\n\"home\" = \"modal-top\"\n",
    );
    stderr_has(
        &show_dir(&dir).await,
        &["clients/global.toml", "home", "modal-top"],
    );
}

#[tokio::test]
async fn an_entry_of_the_panes_in_the_modal_table() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys.modal]\n\"ctrl+n\" = \"world-next\"\n",
    );
    stderr_has(
        &show_dir(&dir).await,
        &["clients/global.toml", "ctrl+n", "world-next"],
    );
}

#[tokio::test]
async fn a_modal_entry_in_the_keys_table() {
    let dir = ConfigDir::empty().file("clients/global.toml", "[keys]\n\"alt+x\" = \"modal-run\"\n");
    stderr_has(
        &show_dir(&dir).await,
        &["clients/global.toml", "alt+x", "modal-run"],
    );
}

#[tokio::test]
async fn an_unknown_key_context() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys.editor]\n\"q\" = \"client-quit\"\n",
    );
    stderr_has(&show_dir(&dir).await, &["clients/global.toml", "editor"]);
}

/// The lines of the table `[name]` of `text`, the output of `mu config show`.
fn table_of<'a>(text: &'a str, name: &str) -> Vec<&'a str> {
    let header = format!("[{name}]");
    text.lines()
        .skip_while(|line| *line != header)
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .filter(|line| !line.is_empty())
        .collect()
}

#[tokio::test]
async fn the_default_keys_show() {
    let output = show_dir(&ConfigDir::empty()).await;
    let text = stdout(&output);
    let panes = "\"alt+right\" = \"world-next\" # default";
    let arrange = "\"esc\" = \"arrange-cancel\" # default";
    assert!(
        table_of(&text, "keys").contains(&panes)
            && table_of(&text, "keys.arrange").contains(&arrange)
            && text.parse::<toml::Table>().is_ok(),
        "{text}"
    );
}

#[tokio::test]
async fn a_layer_binds_a_default_key() {
    let dir = ConfigDir::empty().file("clients/global.toml", "[keys]\n\"alt+right\" = \"none\"\n");
    let text = stdout(&show_dir(&dir).await);
    let mut lines = table_of(&text, "keys");
    lines.retain(|line| line.contains("alt+right"));
    assert_eq!(lines, ["\"alt+right\" = \"none\" # clients/global.toml"]);
}

#[tokio::test]
async fn a_default_key_that_clashes_is_left_out() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys]\n\"ctrl+g x\" = \"world-next\"\n",
    );
    let text = stdout(&show_dir(&dir).await);
    let keys = table_of(&text, "keys");
    let starts = |start: &str| keys.iter().any(|line| line.starts_with(start));
    assert!(starts("\"ctrl+g x\"") && !starts("\"ctrl+g\" ="), "{text}");
}

#[tokio::test]
async fn the_source_of_an_arrange_key() {
    let dir = ConfigDir::empty().file(HOST_FILE, "[keys.arrange]\n\"q\" = \"arrange-cancel\"\n");
    let output = show_dir(&dir).await;
    let text = stdout(&output);
    let table = text.find("\n[keys.arrange]\n").unwrap_or(usize::MAX);
    let line = format!("\n{}\n", of_host("\"q\" = \"arrange-cancel\""));
    assert!(
        text.find(&line).is_some_and(|at| at > table)
            && text.parse::<toml::Table>().is_ok()
            && stderr(&output).is_empty(),
        "{text}"
    );
}

#[tokio::test]
async fn the_layer_stays_good() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys.arrange]\n\"ctrl+s\" = \"none\"\n\"esc\" = \"none\"\n\"ctrl+c\" = \"none\"\n\"ctrl+d\" = \"none\"\n",
    );
    let output = show_dir(&dir).await;
    let text = stdout(&output);
    let line = "\"ctrl+s\" = \"arrange-save\" # default";
    assert!(
        output.status.success() && table_of(&text, "keys.arrange").contains(&line),
        "{text}\n{}",
        support::ended(&output)
    );
    let stderr = stderr(&output);
    assert!(
        stderr.contains("keys.arrange") && !stderr.contains("clients/global.toml"),
        "{stderr}"
    );
}

#[tokio::test]
async fn an_arrange_entry_in_the_keys_table() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys]\n\"alt+s\" = \"arrange-save\"\n",
    );
    stderr_has(
        &show_dir(&dir).await,
        &["clients/global.toml", "alt+s", "arrange-save"],
    );
}

#[tokio::test]
async fn an_entry_of_the_panes_in_the_arrange_table() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys.arrange]\n\"ctrl+n\" = \"world-next\"\n",
    );
    stderr_has(
        &show_dir(&dir).await,
        &["clients/global.toml", "ctrl+n", "world-next"],
    );
}

#[tokio::test]
async fn an_arrange_entry_in_the_modal_table() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys.modal]\n\"q\" = \"arrange-cancel\"\n",
    );
    stderr_has(
        &show_dir(&dir).await,
        &["clients/global.toml", "q", "arrange-cancel"],
    );
}

#[tokio::test]
async fn the_source_of_a_confirm_key() {
    let dir = ConfigDir::empty().file(HOST_FILE, "[keys.confirm]\n\"q\" = \"modal-close\"\n");
    let output = show_dir(&dir).await;
    let text = stdout(&output);
    let table = text.find("\n[keys.confirm]\n").unwrap_or(usize::MAX);
    let line = format!("\n{}\n", of_host("\"q\" = \"modal-close\""));
    assert!(
        text.find(&line).is_some_and(|at| at > table)
            && text.parse::<toml::Table>().is_ok()
            && stderr(&output).is_empty(),
        "{text}"
    );
}

#[tokio::test]
async fn a_layer_with_no_key_that_cancels_stays_good() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys.confirm]\n\"esc\" = \"none\"\n",
    );
    let output = show_dir(&dir).await;
    let text = stdout(&output);
    let line = "\"esc\" = \"modal-close\" # default";
    assert!(
        output.status.success() && table_of(&text, "keys.confirm").contains(&line),
        "{text}\n{}",
        support::ended(&output)
    );
    let stderr = stderr(&output);
    assert!(
        stderr.contains("keys.confirm") && !stderr.contains("clients/global.toml"),
        "{stderr}"
    );
}

#[tokio::test]
async fn another_entry_in_the_confirm_table() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys.confirm]\n\"ctrl+c\" = \"client-quit\"\n",
    );
    stderr_has(
        &show_dir(&dir).await,
        &["clients/global.toml", "ctrl+c", "client-quit"],
    );
}

#[tokio::test]
async fn a_wheel_step_in_the_confirm_table() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys.confirm]\n\"wheel-down\" = \"modal-close\"\n",
    );
    stderr_has(
        &show_dir(&dir).await,
        &["clients/global.toml", "wheel-down"],
    );
}

#[tokio::test]
async fn the_source_of_a_wheel_binding() {
    let dir = ConfigDir::empty().file(HOST_FILE, "[keys]\n\"wheel-up\" = \"scroll-page-up\"\n");
    let output = show_dir(&dir).await;
    let text = stdout(&output);
    let table = text.find("\n[keys]\n").unwrap_or(usize::MAX);
    let line = format!("\n{}\n", of_host("\"wheel-up\" = \"scroll-page-up\""));
    assert!(
        text.find(&line).is_some_and(|at| at > table) && stderr(&output).is_empty(),
        "{text}"
    );
}

#[tokio::test]
async fn ctrl_with_the_wheel() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys]\n\"ctrl+wheel-up\" = \"scroll-top\"\n",
    );
    stderr_has(
        &show_dir(&dir).await,
        &["clients/global.toml", "ctrl+wheel-up"],
    );
}

#[tokio::test]
async fn two_names_of_one_key_in_two_layers() {
    let dir = ConfigDir::empty()
        .file(
            "clients/global.toml",
            "[keys]\n\"ctrl+shift+z\" = \"client-quit\"\n",
        )
        .file(HOST_FILE, "[keys]\n\"shift+ctrl+z\" = \"none\"\n");
    let output = show_dir(&dir).await;
    let text = stdout(&output);
    let mut bindings = table_of(&text, "keys");
    bindings.retain(|line| line.contains("ctrl+z") || line.contains("ctrl+shift+z"));
    assert!(
        bindings
            == [
                &of_host("\"ctrl+shift+z\" = \"none\""),
                "\"ctrl+z\" = \"editor-undo\" # default"
            ]
            && stderr(&output).is_empty(),
        "{bindings:?}"
    );
}

#[tokio::test]
async fn one_bad_binding_skips_its_whole_layer() {
    let dir = ConfigDir::empty()
        .file("clients/global.toml", "echo = \"show\"\n")
        .file(HOST_FILE, "echo = \"hide\"\n[keys]\n\"alt+n\" = \"fly\"\n");
    let output = show_dir(&dir).await;
    assert!(
        has_line(&output, "echo = \"show\" # clients/global.toml")
            && !stdout(&output).contains("alt+n"),
        "{}",
        stdout(&output)
    );
}

#[tokio::test]
async fn a_layer_without_echo_keeps_the_earlier_echo() {
    let dir = ConfigDir::empty()
        .file("clients/global.toml", "echo = \"hide\"\n")
        .file(HOST_FILE, "[keys]\n\"alt+n\" = \"world-next\"\n");
    let output = show_dir(&dir).await;
    assert!(
        has_line(&output, "echo = \"hide\" # clients/global.toml"),
        "{}",
        stdout(&output)
    );
}

#[tokio::test]
async fn a_binding_of_a_dot() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys]\n\"alt+.\" = \"client-quit\"\n",
    );
    let output = show_dir(&dir).await;
    assert!(
        has_line(
            &output,
            "\"alt+period\" = \"client-quit\" # clients/global.toml"
        ),
        "{}",
        stdout(&output)
    );
}

#[tokio::test]
async fn a_notice_for_a_bad_layer_that_applies() {
    let dir = ConfigDir::empty().file(HOST_FILE, "echo = \"loud\"\n");
    one_line_with(&show_dir(&dir).await, &[HOST_FILE, "echo"]);
}

#[tokio::test]
async fn no_notice_for_a_bad_layer_of_another_device() {
    let dir = ConfigDir::empty().file(HOST_FILE, "echo = \"loud\"\n");
    let server = start_with_tablet(&dir).await;
    let output = show_tablet(&server).await;
    assert_eq!(stderr(&output), "");
}

#[tokio::test]
async fn show_filters_a_control_character_in_a_notice() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys]\n\"alt+\\u001b\" = \"client-quit\"\n",
    );
    let output = show_dir(&dir).await;
    let stderr = stderr(&output);
    assert!(
        !stderr.contains('\u{1b}') && stderr.contains('\u{fffd}'),
        "{stderr:?}"
    );
}

#[tokio::test]
async fn the_same_files_give_the_same_revision() {
    let dir = ConfigDir::empty().file(HOST_FILE, "echo = \"hide\"\n");
    let first = show_dir(&dir).await;
    let second = show_dir(&dir).await;
    assert!(
        first_line(&first).starts_with("# revision ") && first_line(&first) == first_line(&second),
        "{} {}",
        first_line(&first),
        first_line(&second)
    );
}

#[tokio::test]
async fn a_changed_layer_gives_a_new_revision() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let before = show(&server).await;
    let dir = dir.file(HOST_FILE, "echo = \"hide\"\n");
    reload(server.socket()).await;
    let after = show(&server).await;
    assert_ne!(first_line(&before), first_line(&after));
    drop(dir);
}

#[tokio::test]
async fn a_layer_of_another_device_leaves_the_revision() {
    let dir = ConfigDir::empty();
    let server = start_with_tablet(&dir).await;
    let before = show(&server).await;
    let dir = dir.file(&settings_of(&server, "tablet").await, "echo = \"hide\"\n");
    reload(server.socket()).await;
    let after = show(&server).await;
    assert_eq!(first_line(&before), first_line(&after));
    drop(dir);
}

#[tokio::test]
async fn no_server() {
    let dir = support::process::private_tempdir();
    let socket = dir.path().join("s.sock");
    let url = server_url(&socket);
    let output = mu_async(&["config", "show", "--server", &url], &[]).await;
    assert!(
        output.status.code() == Some(1)
            && stderr(&output).contains(&socket.display().to_string())
            && !socket.exists(),
        "{}",
        support::ended(&output)
    );
}

#[tokio::test]
async fn another_os() {
    let dir = ConfigDir::empty()
        .file("clients/os/linux.toml", "echo = \"hide\"\n")
        .file("clients/os/macos.toml", "echo = \"show\"\n");
    let server = start(dir.path()).await;
    let output = mu_async(
        &["config", "show", "--server", &url(&server), "--os", "linux"],
        &[],
    )
    .await;
    assert!(
        has_line(&output, "echo = \"hide\" # clients/os/linux.toml"),
        "{}",
        stdout(&output)
    );
}

#[tokio::test]
async fn an_unknown_os_flag() {
    let output = mu_async(
        &[
            "config",
            "show",
            "--server",
            "unix:///nothing/s.sock",
            "--os",
            "windows",
        ],
        &[],
    )
    .await;
    assert!(
        output.status.code() == Some(1) && stderr(&output).contains("windows"),
        "{}",
        support::ended(&output)
    );
}

/// macOS volumes ignore case by default, so there `Clients` is `clients`.
#[cfg(target_os = "macos")]
#[tokio::test]
async fn a_clients_directory_in_another_case() {
    let dir = ConfigDir::empty().file("Clients/global.toml", "echo = \"hide\"\n");
    assert!(
        dir.path().join("clients").exists(),
        "the volume of the temporary directory does not ignore case"
    );
    let output = show_dir(&dir).await;
    assert!(
        has_line(&output, "echo = \"hide\" # clients/global.toml"),
        "{}",
        stdout(&output)
    );
}

#[tokio::test]
async fn a_reload_applies_a_client_layer() {
    let dir = ConfigDir::base();
    let server = start(dir.path()).await;
    let dir = dir.file("clients/global.toml", "echo = \"hide\"\n");
    let reloaded = reload(server.socket()).await;
    let output = show(&server).await;
    assert!(
        reloaded.status.code() == Some(0)
            && has_line(&output, "echo = \"hide\" # clients/global.toml"),
        "{}{}\n{}",
        stderr(&reloaded),
        stdout(&output),
        support::ended(&reloaded)
    );
    drop(dir);
}

#[tokio::test]
async fn mu_config_refuses_an_open_socket_directory() {
    let dir = ConfigDir::base();
    let server = start(dir.path()).await;
    let socket_dir = server.socket().parent().unwrap().to_owned();
    fs::set_permissions(&socket_dir, fs::Permissions::from_mode(0o755)).unwrap();
    let output = show(&server).await;
    fs::set_permissions(&socket_dir, fs::Permissions::from_mode(0o700)).unwrap();
    assert!(
        output.status.code() == Some(1)
            && stdout(&output).is_empty()
            && stderr(&output).contains(&format!("{} has the mode 0755", socket_dir.display())),
        "{}",
        support::ended(&output)
    );
}

#[test]
fn mu_config_filters_what_it_prints() {
    let reply = mu_proto::GetClientConfigResponse {
        revision: "\u{1b}[31m".to_owned(),
        ..Default::default()
    };
    let shown = mu_cli::config_verb::render(&reply);
    let restart = mu_cli::config_verb::restart_lines(&["games/\u{1b}[2Ja.toml".to_owned()]);
    assert!(
        !shown.contains('\u{1b}') && !restart.contains('\u{1b}') && restart.lines().count() == 1,
        "{shown:?} {restart:?}"
    );
}

#[tokio::test]
async fn a_reload_of_a_removed_directory_keeps_the_layers() {
    let dir = ConfigDir::base().file("clients/global.toml", "echo = \"show\"\n");
    let server = start(dir.path()).await;
    let moved = dir.path().with_extension("moved");
    fs::rename(dir.path(), &moved).unwrap();
    let reloaded = reload(server.socket()).await;
    let output = show(&server).await;
    fs::rename(&moved, dir.path()).unwrap();
    assert!(
        reloaded.status.code() == Some(1)
            && stderr(&reloaded).contains("the configuration directory does not exist")
            && has_line(&output, "echo = \"show\" # clients/global.toml"),
        "{}{}\n{}",
        stderr(&reloaded),
        stdout(&output),
        support::ended(&reloaded)
    );
}

#[tokio::test]
async fn the_server_logs_each_notice_of_a_reload() {
    let dir = ConfigDir::base();
    let server = start(dir.path()).await;
    let dir = dir.file(HOST_FILE, "echo = \"loud\"\n");
    reload(server.socket()).await;
    server.signal(rustix::process::Signal::TERM);
    let line = server
        .wait_stderr(|line| line.contains(HOST_FILE) && line.contains("echo"))
        .await;
    assert!(line.is_some(), "{:?}", server.stderr());
    drop(dir);
}

#[tokio::test]
async fn a_reload_with_a_bad_layer() {
    let dir = ConfigDir::base();
    let server = start(dir.path()).await;
    let dir = dir
        .file("clients/global.toml", "echo = \"show\"\n")
        .file(HOST_FILE, "echo = \"loud\"\n");
    let reloaded = reload(server.socket()).await;
    let output = show(&server).await;
    let lines: Vec<String> = stderr(&reloaded)
        .lines()
        .filter(|line| line.contains(HOST_FILE) && line.contains("echo"))
        .map(str::to_owned)
        .collect();
    assert!(
        lines.len() == 1
            && reloaded.status.code() == Some(1)
            && has_line(&output, "echo = \"show\" # clients/global.toml"),
        "{}{}\n{}",
        stderr(&reloaded),
        stdout(&output),
        support::ended(&reloaded)
    );
    drop(dir);
}

#[tokio::test]
async fn a_reload_applies_a_new_world() {
    let dir = ConfigDir::base();
    let server = start(dir.path()).await;
    let dir = dir
        .file(
            "games/beta.toml",
            "extends = \"tinymux\"\nhost = \"localhost\"\nport = 4201\n",
        )
        .file("characters/beta/bryn.toml", "");
    let reloaded = reload(server.socket()).await;
    let worlds = server.client().list_worlds().await.unwrap();
    let names: Vec<&str> = worlds.iter().map(|world| world.name.as_str()).collect();
    assert_eq!(
        (reloaded.status.code(), names),
        (Some(0), vec!["alpha/aria", "beta/bryn"]),
        "{}",
        support::ended(&reloaded)
    );
    drop(dir);
}

#[tokio::test]
async fn a_reload_with_a_bad_world_file() {
    let dir = ConfigDir::base();
    let server = start(dir.path()).await;
    let dir = dir.file("characters/alpha/aria.toml", "port = 0\n");
    let reloaded = reload(server.socket()).await;
    let worlds = server.client().list_worlds().await.unwrap();
    assert!(
        reloaded.status.code() == Some(1)
            && stderr(&reloaded)
                .lines()
                .any(|line| line.contains("characters/alpha/aria.toml") && line.contains("port"))
            && worlds.iter().any(|world| world.name == "alpha/aria"),
        "{}",
        support::ended(&reloaded)
    );
    drop(dir);
}

#[tokio::test]
async fn a_reload_with_two_bad_world_files() {
    let dir = ConfigDir::base()
        .file("games/beta.toml", BASE_GAME)
        .file("characters/beta/bryn.toml", "");
    let server = start(dir.path()).await;
    let dir = dir
        .file("characters/alpha/aria.toml", "port = 0\n")
        .file("characters/beta/bryn.toml", "port = 0\n");
    let reloaded = reload(server.socket()).await;
    assert_eq!(
        reloaded.status.code(),
        Some(1),
        "{}",
        support::ended(&reloaded)
    );
    stderr_has(
        &reloaded,
        &["characters/alpha/aria.toml", "characters/beta/bryn.toml"],
    );
    drop(dir);
}

#[tokio::test]
async fn a_reload_with_a_bad_game_of_two_worlds() {
    let dir = ConfigDir::base().file("characters/alpha/ann.toml", "");
    let server = start(dir.path()).await;
    let dir = dir.file("games/alpha.toml", "extends = \"tinymux\"\nport = 0\n");
    let reloaded = reload(server.socket()).await;
    let lines = stderr(&reloaded)
        .lines()
        .filter(|line| line.contains("games/alpha.toml"))
        .count();
    assert!(
        lines == 1 && reloaded.status.code() == Some(1),
        "{}",
        support::ended(&reloaded)
    );
    drop(dir);
}

#[tokio::test]
async fn a_bad_game_does_not_hide_a_bad_character_of_another_game() {
    let dir = ConfigDir::base();
    let server = start(dir.path()).await;
    let dir = dir
        .file("games/alpha.toml", "extends = \"nothing\"\n")
        .file("characters/gamma/gil.toml", "");
    let reloaded = reload(server.socket()).await;
    let text = stderr(&reloaded);
    assert!(
        reloaded.status.code() == Some(1)
            && text.contains("games/alpha.toml")
            && text.contains("characters/gamma/gil.toml")
            && !text.contains("characters/alpha/aria.toml"),
        "{text}\n{}",
        support::ended(&reloaded)
    );
    drop(dir);
}

#[tokio::test]
async fn a_reload_with_two_stray_files() {
    let dir = ConfigDir::base();
    let server = start(dir.path()).await;
    let dir = dir.file("worlds.toml", "").file("games/Beta.toml", "");
    let reloaded = reload(server.socket()).await;
    assert_eq!(
        reloaded.status.code(),
        Some(1),
        "{}",
        support::ended(&reloaded)
    );
    stderr_has(&reloaded, &["worlds.toml", "games/Beta.toml"]);
    drop(dir);
}

#[tokio::test]
async fn a_reload_with_a_link_to_nothing_in_games() {
    let dir = ConfigDir::base();
    let server = start(dir.path()).await;
    symlink(
        dir.path().join("nothing.toml"),
        dir.path().join("games/ghost.toml"),
    )
    .unwrap();
    let dir = dir.file("clients/global.toml", "echo = \"hide\"\n");
    let reloaded = reload(server.socket()).await;
    let output = show(&server).await;
    assert!(
        reloaded.status.code() == Some(1)
            && stderr(&reloaded).contains("games/ghost.toml")
            && has_line(&output, "echo = \"hide\" # clients/global.toml"),
        "{}{}\n{}",
        stderr(&reloaded),
        stdout(&output),
        support::ended(&reloaded)
    );
    drop(dir);
}

#[tokio::test]
async fn a_reload_lists_a_changed_server_file() {
    let dir = ConfigDir::base().file("server.toml", "");
    let server = start(dir.path()).await;
    let dir = dir.file("server.toml", "[telemetry]\n");
    let reloaded = reload(server.socket()).await;
    assert!(
        reloaded.status.code() == Some(0)
            && stdout(&reloaded)
                .lines()
                .any(|line| line.contains("server.toml") && line.contains("restart")),
        "{}",
        support::ended(&reloaded)
    );
    drop(dir);
}

#[tokio::test]
async fn a_second_reload_lists_a_changed_server_file_again() {
    let dir = ConfigDir::base().file("server.toml", "");
    let server = start(dir.path()).await;
    let dir = dir
        .file("server.toml", "[telemetry]\n")
        .file("characters/alpha/aria.toml", "columns = 72\n");
    reload(server.socket()).await;
    let second = reload(server.socket()).await;
    let restart: Vec<String> = stdout(&second)
        .lines()
        .filter(|line| line.contains("restart"))
        .map(str::to_owned)
        .collect();
    assert!(
        restart.len() == 1 && restart[0].contains("server.toml"),
        "{restart:?}"
    );
    drop(dir);
}

#[tokio::test]
async fn a_reload_filters_a_control_character_in_a_world_path() {
    let dir = ConfigDir::base();
    let server = start(dir.path()).await;
    let dir = dir.file("characters/alpha/a\u{1b}\nb.toml", "");
    let reloaded = reload(server.socket()).await;
    let stderr = stderr(&reloaded);
    assert!(
        !stderr.contains('\u{1b}') && stderr.contains("characters/alpha/a\u{fffd}\u{fffd}b.toml"),
        "{stderr:?}"
    );
    drop(dir);
}

#[tokio::test]
async fn a_reload_with_no_server() {
    let dir = support::process::private_tempdir();
    let socket = dir.path().join("s.sock");
    let url = server_url(&socket);
    let output = mu_async(&["config", "reload", "--server", &url], &[]).await;
    assert!(
        output.status.code() == Some(1)
            && stderr(&output).contains(&socket.display().to_string())
            && !dir.path().join("server.log").exists(),
        "{}",
        support::ended(&output)
    );
}

#[tokio::test]
async fn a_server_table() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[server]\nconnect_wait_seconds = 2\n",
    );
    one_line_with(&show_dir(&dir).await, &["clients/global.toml", "server"]);
}

#[tokio::test]
async fn an_unknown_field() {
    let dir = ConfigDir::empty().file("clients/global.toml", "colour = \"red\"\n");
    one_line_with(&show_dir(&dir).await, &["clients/global.toml", "colour"]);
}

#[tokio::test]
async fn the_default_of_game_blink() {
    let output = show_dir(&ConfigDir::empty()).await;
    assert!(has_line(&output, "game-blink = false # default"));
}

#[tokio::test]
async fn a_device_sets_game_blink() {
    let dir = ConfigDir::empty()
        .file("clients/global.toml", "game-blink = true\n")
        .file(HOST_FILE, "game-blink = false\n");
    let server = start_with_tablet(&dir).await;
    let of_the_device = of_host("game-blink = false");
    let of_all = "game-blink = true # clients/global.toml";
    for (output, line) in [
        (show(&server).await, &*of_the_device),
        (show_tablet(&server).await, of_all),
    ] {
        assert!(has_line(&output, line), "{}", stdout(&output));
    }
}

#[tokio::test]
async fn a_bad_game_blink_value() {
    let dir = ConfigDir::empty().file("clients/global.toml", "game-blink = \"slow\"\n");
    one_line_with(
        &show_dir(&dir).await,
        &["clients/global.toml", "game-blink"],
    );
}

#[tokio::test]
async fn a_layer_with_echo_and_game_blink() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "echo = \"hide\"\ngame-blink = true\n",
    );
    let output = show_dir(&dir).await;
    for line in ["echo = \"hide\"", "game-blink = true"] {
        let line = format!("{line} # clients/global.toml");
        assert!(has_line(&output, &line), "{}", stdout(&output));
    }
    assert_eq!(stderr(&output), "");
}

#[tokio::test]
async fn the_defaults_of_seen() {
    let output = show_dir(&ConfigDir::empty()).await;
    assert!(has_line(&output, "seen.idle-minutes = 10 # default"));
    assert!(has_line(&output, "seen.terminal-focus = true # default"));
}

#[tokio::test]
async fn one_field_of_seen_for_one_device() {
    let all = "[seen]\nidle-minutes = 5\nterminal-focus = false\n";
    let dir = ConfigDir::empty()
        .file("clients/global.toml", all)
        .file(HOST_FILE, "[seen]\nidle-minutes = 30\n");
    let output = show_dir(&dir).await;
    let of_the_device = of_host("seen.idle-minutes = 30");
    assert!(has_line(&output, &of_the_device), "{}", stdout(&output));
    let of_all = "seen.terminal-focus = false # clients/global.toml";
    assert!(has_line(&output, of_all), "{}", stdout(&output));
}

#[tokio::test]
async fn the_lowest_and_the_highest_number_of_seen() {
    let dir = ConfigDir::empty()
        .file("clients/global.toml", "[seen]\nidle-minutes = 1440\n")
        .file(HOST_FILE, "[seen]\nidle-minutes = 0\n");
    let server = start_with_tablet(&dir).await;
    let highest = "seen.idle-minutes = 1440 # clients/global.toml";
    let lowest = of_host("seen.idle-minutes = 0");
    for (output, line) in [
        (show_tablet(&server).await, highest),
        (show(&server).await, &*lowest),
    ] {
        assert!(has_line(&output, line), "{}", stdout(&output));
        assert_eq!(stderr(&output), "");
    }
}

/// Asserts that `[seen]` with `line` gives one notice that holds `name`.
async fn bad_seen(line: &str, name: &str) {
    let dir = ConfigDir::empty().file("clients/global.toml", &format!("[seen]\n{line}\n"));
    one_line_with(&show_dir(&dir).await, &["clients/global.toml", name]);
}

#[tokio::test]
async fn a_number_of_seen_below_0() {
    bad_seen("idle-minutes = -1", "idle-minutes").await;
}

#[tokio::test]
async fn a_number_of_seen_that_is_too_high() {
    bad_seen("idle-minutes = 1441", "idle-minutes").await;
}

#[tokio::test]
async fn an_unknown_field_of_seen() {
    bad_seen("colour = \"red\"", "colour").await;
}

#[tokio::test]
async fn the_defaults_of_the_time_dividers() {
    let output = show_dir(&ConfigDir::empty()).await;
    for line in [
        "time-dividers.date = true # default",
        "time-dividers.reconnect = true # default",
    ] {
        assert!(has_line(&output, line), "{line}: {}", stdout(&output));
    }
}

#[tokio::test]
async fn one_kind_off_for_one_device() {
    let all = "[time-dividers]\ndate = false\nreconnect = false\n";
    let dir = ConfigDir::empty()
        .file("clients/global.toml", all)
        .file(HOST_FILE, "[time-dividers]\ndate = true\n");
    let output = show_dir(&dir).await;
    for line in [
        &of_host("time-dividers.date = true"),
        "time-dividers.reconnect = false # clients/global.toml",
    ] {
        assert!(has_line(&output, line), "{line}: {}", stdout(&output));
    }
}

/// Asserts that `[time-dividers]` with `line` gives one notice that holds `name`.
async fn bad_time_dividers(line: &str, name: &str) {
    let text = format!("[time-dividers]\n{line}\n");
    let dir = ConfigDir::empty().file("clients/global.toml", &text);
    one_line_with(&show_dir(&dir).await, &["clients/global.toml", name]);
}

#[tokio::test]
async fn a_value_that_is_no_boolean() {
    bad_time_dividers("date = \"no\"", "date").await;
}

#[tokio::test]
async fn an_unknown_field_of_time_dividers() {
    bad_time_dividers("colour = \"red\"", "colour").await;
}

#[tokio::test]
async fn the_defaults_of_notify() {
    let output = show_dir(&ConfigDir::empty()).await;
    for line in [
        "notify.notice = true # default",
        "notify.bell = true # default",
        "notify.desktop = true # default",
    ] {
        assert!(has_line(&output, line), "{line}: {}", stdout(&output));
    }
}

#[tokio::test]
async fn one_way_off_for_one_device() {
    let dir = ConfigDir::empty()
        .file("clients/global.toml", "[notify]\nbell = false\n")
        .file(HOST_FILE, "[notify]\nbell = true\ndesktop = false\n");
    let output = show_dir(&dir).await;
    for line in [
        "notify.notice = true # default",
        &of_host("notify.bell = true"),
        &of_host("notify.desktop = false"),
    ] {
        assert!(has_line(&output, line), "{line}: {}", stdout(&output));
    }
}

/// Asserts that `[notify]` with `line` gives one notice that holds `name`.
async fn bad_notify(line: &str, name: &str) {
    let text = format!("[notify]\n{line}\n");
    let dir = ConfigDir::empty().file("clients/global.toml", &text);
    one_line_with(&show_dir(&dir).await, &["clients/global.toml", name]);
}

#[tokio::test]
async fn a_bad_value_of_notify() {
    bad_notify("bell = \"loud\"", "bell").await;
}

#[tokio::test]
async fn an_unknown_field_of_notify() {
    bad_notify("phone = true", "phone").await;
}

#[tokio::test]
async fn not_toml() {
    let dir = ConfigDir::empty().file("clients/global.toml", "echo = ");
    one_line_with(&show_dir(&dir).await, &["clients/global.toml:1:"]);
}

#[tokio::test]
async fn a_bad_echo_value() {
    let dir = ConfigDir::empty().file("clients/global.toml", "echo = \"loud\"\n");
    one_line_with(&show_dir(&dir).await, &["clients/global.toml", "echo"]);
}

#[tokio::test]
async fn a_file_that_cannot_be_read() {
    let dir = ConfigDir::empty().file("clients/global.toml", "echo = \"hide\"\n");
    let file = dir.path().join("clients/global.toml");
    lock(&file);
    let output = show_dir(&dir).await;
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
    one_line_with(&output, &["clients/global.toml"]);
}

#[tokio::test]
async fn two_names_of_one_key() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys]\n\"ctrl+shift+z\" = \"client-quit\"\n\"shift+ctrl+z\" = \"none\"\n",
    );
    stderr_has(
        &show_dir(&dir).await,
        &["clients/global.toml", "ctrl+shift+z", "shift+ctrl+z"],
    );
}

#[tokio::test]
async fn an_uppercase_key() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys]\n\"ctrl+N\" = \"client-quit\"\n",
    );
    stderr_has(&show_dir(&dir).await, &["clients/global.toml", "ctrl+N"]);
}

#[tokio::test]
async fn a_control_character() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys]\n\"alt+\\u007f\" = \"client-quit\"\n",
    );
    one_line_with(&show_dir(&dir).await, &["clients/global.toml"]);
}

#[tokio::test]
async fn shift_with_a_digit() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys]\n\"shift+1\" = \"client-quit\"\n",
    );
    stderr_has(&show_dir(&dir).await, &["clients/global.toml", "shift+1"]);
}

#[tokio::test]
async fn an_unknown_entry() {
    let dir = ConfigDir::empty().file("clients/global.toml", "[keys]\n\"alt+n\" = \"fly\"\n");
    stderr_has(
        &show_dir(&dir).await,
        &["clients/global.toml", "alt+n", "fly"],
    );
}

#[tokio::test]
async fn an_old_name_in_the_keys_table() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys]\n\"alt+n\" = \"focus-next\"\n",
    );
    stderr_has(
        &show_dir(&dir).await,
        &[
            "clients/global.toml",
            "step command-names",
            "mu migrate --apply",
        ],
    );
}

#[tokio::test]
async fn an_old_name_in_the_modal_table() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys.modal]\n\"ctrl+a\" = \"search-worlds\"\n",
    );
    stderr_has(
        &show_dir(&dir).await,
        &[
            "clients/global.toml",
            "step command-names",
            "mu migrate --apply",
        ],
    );
}

#[tokio::test]
async fn an_unknown_name_that_was_never_an_entry() {
    let dir = ConfigDir::empty().file("clients/global.toml", "[keys]\n\"alt+n\" = \"fly\"\n");
    let output = show_dir(&dir).await;
    stderr_has(&output, &["clients/global.toml", "alt+n", "fly"]);
    assert!(
        !stderr(&output).contains("command-names"),
        "{}",
        stderr(&output)
    );
}

/// The notice of `mu config show` for a layer whose `[keys]` table holds `lines`.
async fn keys_notice(lines: &str) -> Output {
    let dir = ConfigDir::empty().file("clients/global.toml", &format!("[keys]\n{lines}"));
    show_dir(&dir).await
}

#[tokio::test]
async fn an_old_place_in_the_keys_table() {
    stderr_has(
        &keys_notice("\"alt+2\" = \"world-switch-2\"\n").await,
        &[
            "clients/global.toml",
            "step key-arguments",
            "mu migrate --apply",
        ],
    );
}

#[tokio::test]
async fn the_old_name_of_the_tab_step() {
    stderr_has(
        &keys_notice("\"f7\" = \"tab-next\"\n").await,
        &[
            "clients/global.toml",
            "step key-arguments",
            "mu migrate --apply",
        ],
    );
}

/// Asserts that the notice of a layer with `"alt+2" = "<value>"` names the file, the key and the
/// value, and not the step `key-arguments`.
async fn no_old_place(value: &str) {
    let output = keys_notice(&format!("\"alt+2\" = \"{value}\"\n")).await;
    stderr_has(&output, &["clients/global.toml", "alt+2", value]);
    assert!(
        !stderr(&output).contains("key-arguments"),
        "{}",
        stderr(&output)
    );
}

#[tokio::test]
async fn a_place_above_nine() {
    no_old_place("world-switch-12").await;
}

#[tokio::test]
async fn the_first_value_past_the_limit() {
    no_old_place("world-switch-10").await;
}

#[tokio::test]
async fn the_place_zero() {
    no_old_place("world-switch-0").await;
}

#[tokio::test]
async fn old_values_of_two_steps() {
    stderr_has(
        &keys_notice("\"alt+n\" = \"focus-next\"\n\"f7\" = \"tab-next\"\n").await,
        &[
            "clients/global.toml",
            "old form, step command-names, key-arguments: run mu migrate --apply",
        ],
    );
}

/// The layer of the scenario "The migration rewrites the values".
const OLD_VALUES: &str = "# my keys\n[keys]\n\"alt+2\" = \"world-switch-2\"\n\"f7\" = \"tab-next\"\n\"f9\" = \"tab-send\"\n\"leader g 3\" = \"world-switch-3\"\n";

#[tokio::test]
async fn the_step_key_arguments_rewrites_the_values() {
    let dir = ConfigDir::empty().file("clients/global.toml", OLD_VALUES);
    let output = migrate_config(&dir, &["--apply"]).await;
    support::succeeded(&output);
    let text = fs::read_to_string(dir.path().join("clients/global.toml")).unwrap();
    let copy = fs::read_to_string(dir.path().join("clients/global.toml.before-key-arguments"));
    for line in [
        "# my keys",
        "\"alt+2\" = \"world-switch 2\"",
        "\"f7\" = \"pane-tab-next\"",
        "\"f9\" = \"pane-tab-send\"",
        "\"leader g 3\" = \"world-switch 3\"",
    ] {
        assert!(text.lines().any(|each| each == line), "{line}: {text}");
    }
    assert_eq!(copy.unwrap(), OLD_VALUES);
}

#[tokio::test]
async fn the_layer_loads_after_the_step_key_arguments() {
    let dir = ConfigDir::empty().file("clients/global.toml", OLD_VALUES);
    let migrated = migrate_config(&dir, &["--apply"]).await;
    support::succeeded(&migrated);
    let output = show_dir(&dir).await;
    assert_eq!(stderr(&output), "");
}

/// The layer of the scenario "The migration rewrites the names".
const OLD_LAYER: &str = "# my keys\n[keys]\n\"alt+n\" = \"focus-next\"\n\"ctrl+o\" = \"send-lines\"\n\"f5\" = \"ignore\"\n\n[keys.modal]\n\"ctrl+a\" = \"search-worlds\"\n\"tab\" = \"search-kinds\"\n";

/// Runs `mu migrate --config` on `dir` with `flags`, with a server URL that no server serves.
async fn migrate_config(dir: &ConfigDir, flags: &[&str]) -> Output {
    let sockets = private_tempdir();
    let socket = server_url(&sockets.path().join("s.sock"));
    let config = dir.path().to_str().unwrap();
    let mut args = vec!["migrate", "--server", &socket, "--config", config];
    args.extend_from_slice(flags);
    mu_async(&args, &[("MU_JOURNAL_KIND", None)]).await
}

#[tokio::test]
async fn the_migration_rewrites_the_names() {
    let dir = ConfigDir::empty().file("clients/global.toml", OLD_LAYER);
    let output = migrate_config(&dir, &["--apply"]).await;
    support::succeeded(&output);
    let text = fs::read_to_string(dir.path().join("clients/global.toml")).unwrap();
    let copy = fs::read_to_string(dir.path().join("clients/global.toml.before-command-names"));
    for line in [
        "# my keys",
        "\"alt+n\" = \"world-next\"",
        "\"ctrl+o\" = \"editor-send-lines\"",
        "\"f5\" = \"none\"",
        "\"ctrl+a\" = \"none\"",
        "\"tab\" = \"search-kind-next\"",
    ] {
        assert!(text.lines().any(|each| each == line), "{line}: {text}");
    }
    assert_eq!(copy.unwrap(), OLD_LAYER);
}

#[tokio::test]
async fn a_leader_sequence_keeps_its_keys() {
    let dir = ConfigDir::empty().file(HOST_FILE, "[keys]\n\"leader f n\" = \"focus-next\"\n");
    let output = migrate_config(&dir, &["--apply"]).await;
    let text = fs::read_to_string(dir.path().join(HOST_FILE)).unwrap();
    assert!(
        output.status.success()
            && text
                .lines()
                .any(|line| line == "\"leader f n\" = \"world-next\""),
        "{text}{}",
        support::ended(&output)
    );
}

#[tokio::test]
async fn a_layer_with_new_names_only() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys]\n\"alt+n\" = \"world-next\"\n",
    );
    let output = migrate_config(&dir, &[]).await;
    assert!(
        output.status.success() && !stdout(&output).contains("clients/global.toml"),
        "{}",
        support::ended(&output)
    );
}

#[tokio::test]
async fn the_layer_loads_after_the_migration() {
    let dir = ConfigDir::empty().file("clients/global.toml", OLD_LAYER);
    let migrated = migrate_config(&dir, &["--apply"]).await;
    support::succeeded(&migrated);
    let output = show_dir(&dir).await;
    assert_eq!(stderr(&output), "");
}

#[tokio::test]
async fn an_unknown_key_name() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys]\n\"hyper+n\" = \"client-quit\"\n",
    );
    stderr_has(&show_dir(&dir).await, &["clients/global.toml", "hyper+n"]);
}

#[tokio::test]
async fn an_entry_that_needs_an_argument() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys]\n\"alt+f\" = \"world-switch\"\n",
    );
    stderr_has(
        &show_dir(&dir).await,
        &["clients/global.toml", "alt+f", "world-switch"],
    );
}

#[tokio::test]
async fn an_argument_for_an_entry_that_takes_none() {
    let dir = ConfigDir::empty().file("clients/global.toml", "[keys]\n\"f5\" = \"world-next 2\"\n");
    stderr_has(
        &show_dir(&dir).await,
        &["clients/global.toml", "f5", "world-next"],
    );
}

#[tokio::test]
async fn an_argument_for_none() {
    let dir = ConfigDir::empty().file("clients/global.toml", "[keys]\n\"f5\" = \"none 2\"\n");
    stderr_has(&show_dir(&dir).await, &["clients/global.toml", "f5"]);
}

#[tokio::test]
async fn only_spaces_after_an_entry_that_needs_an_argument() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys]\n\"f5\" = \"world-switch  \"\n",
    );
    stderr_has(
        &show_dir(&dir).await,
        &["clients/global.toml", "f5", "world-switch"],
    );
}

#[tokio::test]
async fn a_line_feed_in_the_argument() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys]\n\"f6\" = \"pane-tab-send a\\nb\"\n",
    );
    stderr_has(&show_dir(&dir).await, &["clients/global.toml", "f6"]);
}

#[tokio::test]
async fn a_tab_between_the_entry_and_the_argument() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys]\n\"f8\" = \"world-switch\\tbeta/bryn\"\n",
    );
    stderr_has(
        &show_dir(&dir).await,
        &[
            "clients/global.toml",
            "the value of f8 holds a control character",
        ],
    );
}

#[tokio::test]
async fn an_empty_value() {
    let dir = ConfigDir::empty().file("clients/global.toml", "[keys]\n\"f8\" = \"\"\n");
    stderr_has(
        &show_dir(&dir).await,
        &["clients/global.toml", "f8", "the value names no entry"],
    );
}

#[tokio::test]
async fn a_value_that_starts_with_a_space() {
    let dir = ConfigDir::empty().file("clients/global.toml", "[keys]\n\"f8\" = \" world-next\"\n");
    stderr_has(
        &show_dir(&dir).await,
        &["clients/global.toml", "f8", "the value names no entry"],
    );
}

#[tokio::test]
async fn an_argument_for_an_entry_that_can_run_with_none() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys]\n\"f8\" = \"world-connect beta/bryn\"\n",
    );
    let output = show_dir(&dir).await;
    assert_eq!(
        (stderr(&output).as_str(), output.status.code()),
        ("", Some(0)),
        "{}",
        support::ended(&output)
    );
}

#[test]
fn mu_config_show_has_a_value_for_each_field_path() {
    let reply = mu_proto::GetClientConfigResponse::default();
    let missing: Vec<&str> = mu_config::FIELD_PATHS
        .iter()
        .copied()
        .filter(|path| {
            mu_cli::config_verb::field_in(&reply, &mu_config::Field::Plain(path)).is_none()
        })
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
}

// The layout files, the layout field, and the tabs and statusline fields of a layer.

/// Whether stdout of `output` holds each of `lines`.
fn has_lines(output: &Output, lines: &[&str]) -> bool {
    lines.iter().all(|line| has_line(output, line))
}

#[tokio::test]
async fn a_layout_file_in_use() {
    let dir = ConfigDir::empty()
        .file(
            "clients/layouts/mine.toml",
            &layout_file(&["output", "editor below main"]),
        )
        .file("clients/global.toml", "layout = \"mine\"\n");
    let output = show_dir(&dir).await;
    assert!(
        has_line(&output, "layout = \"mine\" # clients/global.toml") && stderr(&output).is_empty(),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
}

#[tokio::test]
async fn a_bad_layout_file_at_start() {
    let dir = ConfigDir::base().file("clients/layouts/mine.toml", &layout_file(&["output"]));
    one_notice(dir.path(), &["clients/layouts/mine.toml", "editor"]).await;
}

#[tokio::test]
async fn a_file_with_a_built_in_name() {
    let dir = ConfigDir::base().file("clients/layouts/default.toml", &layout_file(&["editor"]));
    one_notice(dir.path(), &["clients/layouts/default.toml", "built-in"]).await;
}

#[tokio::test]
async fn an_unknown_field_of_a_layout_file() {
    let dir = ConfigDir::base().file(
        "clients/layouts/mine.toml",
        "place = [\"editor\"]\ncolour = \"red\"\n",
    );
    one_notice(dir.path(), &["clients/layouts/mine.toml", "colour"]).await;
}

#[tokio::test]
async fn the_device_names_another_layout() {
    let dir = ConfigDir::empty()
        .file("clients/layouts/bare.toml", &layout_file(BARE))
        .file("clients/global.toml", "layout = \"default\"\n")
        .file(HOST_FILE, "layout = \"bare\"\n");
    let output = show_dir(&dir).await;
    assert!(
        has_line(&output, &of_host("layout = \"bare\"")),
        "{}",
        stdout(&output)
    );
}

#[tokio::test]
async fn a_layout_that_does_not_exist() {
    let dir = ConfigDir::empty().file("clients/global.toml", "layout = \"gone\"\n");
    let output = show_dir(&dir).await;
    one_line_with(&output, &["clients/global.toml", "gone"]);
    assert!(
        has_lines(
            &output,
            &[
                "#   1. output",
                "#   2. tabs above main",
                "#   3. editor below main",
                "#   4. statusline below editor",
            ]
        ),
        "{}",
        stdout(&output)
    );
}

#[tokio::test]
async fn an_old_built_in_name() {
    let dir = ConfigDir::empty().file("clients/global.toml", "layout = \"classic\"\n");
    let output = show_dir(&dir).await;
    one_line_with(&output, &["clients/global.toml", "classic"]);
    assert!(
        has_lines(
            &output,
            &[
                "#   1. output",
                "#   2. tabs above main",
                "#   3. editor below main",
                "#   4. statusline below editor",
                r#"#   quiet = ["sent"]"#,
            ]
        ),
        "{}",
        stdout(&output)
    );
}

#[tokio::test]
async fn a_change_to_a_layout_file_changes_the_revision() {
    let dir = ConfigDir::empty()
        .file(
            "clients/layouts/mine.toml",
            &layout_file(&["output", "editor below main"]),
        )
        .file("clients/global.toml", "layout = \"mine\"\n");
    let server = start(dir.path()).await;
    let before = show(&server).await;
    let dir = dir.file(
        "clients/layouts/mine.toml",
        &layout_file(&["output", "editor below main", "tabs above main"]),
    );
    reload(server.socket()).await;
    let after = show(&server).await;
    assert_ne!(first_line(&before), first_line(&after));
    drop(dir);
}

#[tokio::test]
async fn the_default_layout() {
    let output = show_dir(&ConfigDir::base()).await;
    assert!(
        has_line(&output, "layout = \"default\" # default"),
        "{}",
        stdout(&output)
    );
}

#[tokio::test]
async fn the_three_new_fields() {
    let dir = ConfigDir::empty().file("clients/layouts/bare.toml", &layout_file(BARE)).file(
        "clients/global.toml",
        "layout = \"bare\"\n[tabs]\nlabel = \"{character}\"\n[statusline]\nleft = [\"world\"]\n",
    );
    let output = show_dir(&dir).await;
    assert!(stderr(&output).is_empty(), "{}", stderr(&output));
    assert!(
        has_lines(
            &output,
            &[
                "layout = \"bare\" # clients/global.toml",
                "tabs.label = \"{character}\" # clients/global.toml",
                "statusline.left = [\"world\"] # clients/global.toml",
            ]
        ),
        "{}",
        stdout(&output)
    );
}

#[tokio::test]
async fn a_layout_table() {
    let dir = ConfigDir::empty().file("clients/global.toml", "[layout]\nshape = \"wide\"\n");
    one_line_with(&show_dir(&dir).await, &["clients/global.toml", "layout"]);
}

#[tokio::test]
async fn an_unknown_field_of_tabs() {
    let dir = ConfigDir::empty().file("clients/global.toml", "[tabs]\ncolour = \"red\"\n");
    one_line_with(&show_dir(&dir).await, &["clients/global.toml", "colour"]);
}

/// Asserts the notice of a layer whose `[tabs]` holds the label `label`.
async fn bad_label(label: &str, texts: &[&str]) {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        &format!("[tabs]\nlabel = {label:?}\n"),
    );
    let mut wanted = vec!["clients/global.toml", "tabs.label"];
    wanted.extend(texts);
    one_line_with(&show_dir(&dir).await, &wanted);
}

#[tokio::test]
async fn an_unknown_label_field() {
    bad_label("{mood}", &["mood"]).await;
}

#[tokio::test]
async fn an_open_brace() {
    bad_label("{world", &[]).await;
}

#[tokio::test]
async fn a_label_too_long() {
    bad_label(&"a".repeat(65), &[]).await;
}

#[tokio::test]
async fn an_unknown_segment() {
    let dir = ConfigDir::empty().file("clients/global.toml", "[statusline]\nleft = [\"mood\"]\n");
    one_line_with(
        &show_dir(&dir).await,
        &["clients/global.toml", "statusline.left", "mood"],
    );
}

#[tokio::test]
async fn a_segment_twice() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[statusline]\nright = [\"idle\", \"idle\"]\n",
    );
    one_line_with(
        &show_dir(&dir).await,
        &["clients/global.toml", "statusline.right", "idle"],
    );
}

#[tokio::test]
async fn the_default_left_side_holds_the_notice() {
    let output = show_dir(&ConfigDir::empty()).await;
    let line = "statusline.left = [\"world\", \"state\", \"notice\"] # default";
    assert!(has_line(&output, line), "{line}: {}", stdout(&output));
}

#[tokio::test]
async fn a_device_sets_the_left_list() {
    let dir = ConfigDir::empty()
        .file(
            "clients/global.toml",
            "[statusline]\nleft = [\"world\", \"state\"]\nright = [\"typed\"]\n",
        )
        .file(HOST_FILE, "[statusline]\nleft = [\"idle\"]\n");
    let output = show_dir(&dir).await;
    assert!(
        has_lines(
            &output,
            &[
                &of_host("statusline.left = [\"idle\"]"),
                "statusline.right = [\"typed\"] # clients/global.toml",
            ]
        ),
        "{}",
        stdout(&output)
    );
}

#[tokio::test]
async fn a_world_layouts_table() {
    let dir = ConfigDir::empty()
        .file("clients/layouts/bare.toml", &layout_file(BARE))
        .file(
            "clients/global.toml",
            "[world-layouts]\n\"alpha/aria\" = \"bare\"\n",
        );
    let output = show_dir(&dir).await;
    assert!(stderr(&output).is_empty(), "{}", stderr(&output));
    assert!(
        has_line(
            &output,
            "world-layouts.\"alpha/aria\" = \"bare\" # clients/global.toml"
        ),
        "{}",
        stdout(&output)
    );
}

#[tokio::test]
async fn a_device_adds_an_entry() {
    let dir = ConfigDir::empty()
        .file("clients/layouts/bare.toml", &layout_file(BARE))
        .file("clients/global.toml", "[world-layouts]\nalpha = \"bare\"\n")
        .file(HOST_FILE, "[world-layouts]\n\"alpha/aria\" = \"default\"\n");
    let output = show_dir(&dir).await;
    assert!(
        has_lines(
            &output,
            &[
                "world-layouts.alpha = \"bare\" # clients/global.toml",
                &of_host("world-layouts.\"alpha/aria\" = \"default\""),
            ]
        ),
        "{}",
        stdout(&output)
    );
}

#[tokio::test]
async fn a_device_replaces_an_entry() {
    let dir = ConfigDir::empty()
        .file("clients/layouts/bare.toml", &layout_file(BARE))
        .file("clients/global.toml", "[world-layouts]\nalpha = \"bare\"\n")
        .file(HOST_FILE, "[world-layouts]\nalpha = \"default\"\n");
    let output = show_dir(&dir).await;
    assert!(
        has_line(&output, &of_host("world-layouts.alpha = \"default\""))
            && !stdout(&output).contains("world-layouts.alpha = \"bare\""),
        "{}",
        stdout(&output)
    );
}

#[tokio::test]
async fn an_entry_for_a_world_that_the_server_does_not_have() {
    let dir = ConfigDir::empty()
        .file("clients/layouts/bare.toml", &layout_file(BARE))
        .file(
            "clients/global.toml",
            "[world-layouts]\n\"zeta/zed\" = \"bare\"\n",
        );
    let output = show_dir(&dir).await;
    assert!(stderr(&output).is_empty(), "{}", stderr(&output));
}

#[tokio::test]
async fn a_change_to_the_layout_file_of_an_entry_changes_the_revision() {
    let dir = ConfigDir::empty()
        .file("clients/layouts/bare.toml", &layout_file(BARE))
        .file(
            "clients/layouts/mine.toml",
            &layout_file(&["output", "editor below main"]),
        )
        .file("clients/global.toml", "[world-layouts]\nalpha = \"mine\"\n");
    let server = start(dir.path()).await;
    let before = show(&server).await;
    let dir = dir.file(
        "clients/layouts/mine.toml",
        &layout_file(&["output", "editor below main", "tabs above main"]),
    );
    reload(server.socket()).await;
    let after = show(&server).await;
    assert_ne!(first_line(&before), first_line(&after));
    drop(dir);
}

#[tokio::test]
async fn a_key_with_two_slashes() {
    let dir = ConfigDir::empty()
        .file("clients/layouts/bare.toml", &layout_file(BARE))
        .file(
            "clients/global.toml",
            "[world-layouts]\n\"a/b/c\" = \"bare\"\n",
        );
    one_line_with(&show_dir(&dir).await, &["clients/global.toml", "a/b/c"]);
}

#[tokio::test]
async fn an_entry_with_a_layout_that_does_not_exist() {
    let dir = ConfigDir::empty().file("clients/global.toml", "[world-layouts]\nalpha = \"gone\"\n");
    let output = show_dir(&dir).await;
    one_line_with(&output, &["clients/global.toml", "alpha", "gone"]);
    assert!(
        !stdout(&output).contains("world-layouts.alpha"),
        "{}",
        stdout(&output)
    );
}

// The theme of the chrome.

#[tokio::test]
async fn the_defaults_with_their_source() {
    let output = show_dir(&ConfigDir::empty()).await;
    for line in [
        "theme.tab-focus.fg = \"#61afef\" # default",
        "theme.tab-focus.bold = true # default",
        "theme.hint.italic = true # default",
        "theme.statusline.bg = \"#342c42\" # default",
    ] {
        assert!(has_line(&output, line), "{line}: {}", stdout(&output));
    }
}

#[tokio::test]
async fn the_defaults_of_the_tab_rows() {
    let output = show_dir(&ConfigDir::empty()).await;
    for line in [
        "theme.world-tab-row.bg = \"#342c42\" # default",
        "theme.pane-tab-row.underline = true # default",
        "theme.pane-tab-row.underline-color = \"#5c6370\" # default",
    ] {
        assert!(has_line(&output, line), "{line}: {}", stdout(&output));
    }
}

#[tokio::test]
async fn the_ghost_text_has_a_built_in_style() {
    let output = show_dir(&ConfigDir::empty()).await;
    let line = "theme.completion-ghost.fg = \"#5c6370\" # default";
    assert!(has_line(&output, line), "{}", stdout(&output));
}

#[tokio::test]
async fn the_parts_show_with_their_source() {
    let output = show_dir(&ConfigDir::empty()).await;
    for line in [
        "theme.modal-selected.reverse = true # default",
        "theme.modal-key.fg = \"#e5c07b\" # default",
        "theme.modal-name.fg = \"#abb2bf\" # default",
    ] {
        assert!(has_line(&output, line), "{line}: {}", stdout(&output));
    }
}

#[tokio::test]
async fn the_part_shows_with_its_source() {
    let output = show_dir(&ConfigDir::empty()).await;
    for line in [
        "theme.modal-marked.fg = \"#e5c07b\" # default",
        "theme.modal-marked.bold = true # default",
    ] {
        assert!(has_line(&output, line), "{line}: {}", stdout(&output));
    }
}

#[tokio::test]
async fn the_defaults_of_the_scroll_parts() {
    let output = show_dir(&ConfigDir::empty()).await;
    for line in [
        "theme.title-scroll.reverse = true # default",
        "theme.scroll-unseen.fg = \"#e5c07b\" # default",
    ] {
        assert!(has_line(&output, line), "{line}: {}", stdout(&output));
    }
}

#[tokio::test]
async fn the_source_bar_shows_with_its_source() {
    let output = show_dir(&ConfigDir::empty()).await;
    let line = "theme.source-bar.fg = \"#c678dd\" # default";
    assert!(has_line(&output, line), "{}", stdout(&output));
}

#[tokio::test]
async fn the_default_of_a_link() {
    let output = show_dir(&ConfigDir::empty()).await;
    for line in [
        "theme.link.fg = \"#56b6c2\" # default",
        "theme.link.underline = true # default",
    ] {
        assert!(has_line(&output, line), "{line}: {}", stdout(&output));
    }
}

#[tokio::test]
async fn a_leader_on_a_link() {
    bad_theme("[theme.link]\nleader = \"x\"\n", "theme.link.leader").await;
}

#[tokio::test]
async fn the_default_of_the_time_divider() {
    let output = show_dir(&ConfigDir::empty()).await;
    let line = "theme.time-divider.fg = \"#7f848e\" # default";
    assert!(has_line(&output, line), "{}", stdout(&output));
}

#[tokio::test]
async fn a_leader_on_the_time_divider() {
    bad_theme(
        "[theme.time-divider]\nleader = \"x\"\n",
        "theme.time-divider.leader",
    )
    .await;
}

#[tokio::test]
async fn the_theme_sets_the_scroll_parts() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[theme.title-scroll]\nfg = \"green\"\n\n[theme.scroll-unseen]\nfg = \"red\"\n",
    );
    let output = show_dir(&dir).await;
    for line in [
        "theme.title-scroll.fg = \"green\" # clients/global.toml",
        "theme.scroll-unseen.fg = \"red\" # clients/global.toml",
    ] {
        assert!(has_line(&output, line), "{line}: {}", stdout(&output));
    }
}

#[tokio::test]
async fn a_device_changes_one_field() {
    let dir = ConfigDir::empty()
        .file("clients/global.toml", "[theme.tab-focus]\nfg = \"green\"\n")
        .file(HOST_FILE, "[theme.tab-focus]\nbold = false\n");
    let output = show_dir(&dir).await;
    for line in [
        "theme.tab-focus.fg = \"green\" # clients/global.toml",
        &of_host("theme.tab-focus.bold = false"),
    ] {
        assert!(has_line(&output, line), "{line}: {}", stdout(&output));
    }
}

/// The notice of `mu config show` for `clients/global.toml` with the text `theme`.
async fn bad_theme(theme: &str, path: &str) {
    let dir = ConfigDir::empty().file("clients/global.toml", theme);
    let output = show_dir(&dir).await;
    one_line_with(&output, &["clients/global.toml", path]);
}

#[tokio::test]
async fn an_unknown_part() {
    bad_theme("[theme.banner]\nfg = \"red\"\n", "theme.banner").await;
}

#[tokio::test]
async fn an_unknown_field_of_a_theme() {
    bad_theme("[theme.tab]\nblink = true\n", "theme.tab.blink").await;
}

#[tokio::test]
async fn a_bad_color() {
    bad_theme("[theme.rule]\nfg = \"#12345\"\n", "theme.rule.fg").await;
}

#[tokio::test]
async fn an_index_out_of_range() {
    bad_theme("[theme.rule]\nfg = 256\n", "theme.rule.fg").await;
}

#[tokio::test]
async fn a_bad_underline_color() {
    // An unknown field gives the same path, so the notice must also name the bad color.
    let theme = "[theme.rule]\nunderline-color = \"#12345\"\n";
    let dir = ConfigDir::empty().file("clients/global.toml", theme);
    one_line_with(
        &show_dir(&dir).await,
        &[
            "clients/global.toml",
            "theme.rule.underline-color",
            "\"#12345\" is no color",
        ],
    );
}

#[tokio::test]
async fn an_attribute_that_is_not_a_boolean() {
    bad_theme("[theme.rule]\nbold = \"yes\"\n", "theme.rule.bold").await;
}

#[tokio::test]
async fn the_leader_defaults_with_their_source() {
    let output = show_dir(&ConfigDir::empty()).await;
    for line in [
        "theme.notice-error.leader = \"⛔\" # default",
        "theme.notice-error.bold = true # default",
        "theme.system.fg = \"#7f848e\" # default",
    ] {
        assert!(has_line(&output, line), "{line}: {}", stdout(&output));
    }
}

#[tokio::test]
async fn a_leader_on_another_part() {
    bad_theme("[theme.tab]\nleader = \"x\"\n", "theme.tab.leader").await;
}

#[tokio::test]
async fn a_leader_that_is_too_long() {
    bad_theme(
        "[theme.system]\nleader = \"abcde\"\n",
        "theme.system.leader",
    )
    .await;
}

#[tokio::test]
async fn a_leader_with_a_control_character() {
    bad_theme(
        "[theme.system]\nleader = \"\\u001b\"\n",
        "theme.system.leader",
    )
    .await;
}

/// Four flags are eight chars, but four graphemes.
#[tokio::test]
async fn four_flags() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[theme.system]\nleader = \"🇺🇸🇺🇸🇺🇸🇺🇸\"\n",
    );
    let output = show_dir(&dir).await;
    let line = "theme.system.leader = \"🇺🇸🇺🇸🇺🇸🇺🇸\" # clients/global.toml";
    assert!(has_line(&output, line), "{line}: {}", stdout(&output));
}

#[tokio::test]
async fn five_flags() {
    bad_theme(
        "[theme.system]\nleader = \"🇺🇸🇺🇸🇺🇸🇺🇸🇺🇸\"\n",
        "theme.system.leader",
    )
    .await;
}

#[tokio::test]
async fn four_wide_graphemes() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[theme.notice-info]\nleader = \"🔵🔵🔵🔵\"\n",
    );
    let output = show_dir(&dir).await;
    let line = "theme.notice-info.leader = \"🔵🔵🔵🔵\" # clients/global.toml";
    assert!(has_line(&output, line), "{line}: {}", stdout(&output));
}

/// The output of `mu config show` for `laptop` with `clients/global.toml` holding `[keys]` and
/// `bindings`.
async fn show_global_keys(bindings: &str) -> Output {
    show_dir(&ConfigDir::empty().file("clients/global.toml", &format!("[keys]\n{bindings}"))).await
}

#[tokio::test]
async fn the_source_of_a_sequence() {
    let dir = ConfigDir::empty().file(HOST_FILE, "[keys]\n\"leader x n\" = \"layout-next\"\n");
    let output = show_dir(&dir).await;
    assert!(
        has_line(&output, &of_host("\"leader x n\" = \"layout-next\""))
            && stderr(&output).is_empty(),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
}

#[tokio::test]
async fn the_canonical_name_of_a_sequence() {
    let output = show_global_keys("\"shift+ctrl+o w\" = \"world-next\"\n").await;
    assert!(
        has_line(
            &output,
            "\"ctrl+shift+o w\" = \"world-next\" # clients/global.toml"
        ),
        "{}",
        stdout(&output)
    );
}

#[tokio::test]
async fn four_steps_are_a_sequence() {
    let output = show_global_keys("\"ctrl+o a b c\" = \"client-quit\"\n").await;
    assert!(
        has_line(
            &output,
            "\"ctrl+o a b c\" = \"client-quit\" # clients/global.toml"
        ) && stderr(&output).is_empty(),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
}

#[tokio::test]
async fn too_many_steps() {
    stderr_has(
        &show_global_keys("\"ctrl+o a b c d\" = \"client-quit\"\n").await,
        &["clients/global.toml", "ctrl+o a b c d"],
    );
}

#[tokio::test]
async fn the_leader_after_the_first_step() {
    stderr_has(
        &show_global_keys("\"ctrl+o leader\" = \"client-quit\"\n").await,
        &["clients/global.toml", "ctrl+o leader"],
    );
}

#[tokio::test]
async fn esc_as_a_later_step() {
    stderr_has(
        &show_global_keys("\"leader esc\" = \"client-quit\"\n").await,
        &["clients/global.toml", "leader esc"],
    );
}

#[tokio::test]
async fn a_wheel_step_in_a_sequence() {
    stderr_has(
        &show_global_keys("\"leader wheel-up\" = \"scroll-top\"\n").await,
        &["clients/global.toml", "leader wheel-up"],
    );
}

#[tokio::test]
async fn a_sequence_that_binds_the_leader() {
    stderr_has(
        &show_global_keys("\"ctrl+o x\" = \"leader-start\"\n").await,
        &["clients/global.toml", "ctrl+o x"],
    );
}

#[tokio::test]
async fn a_sequence_in_the_modal_table() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys.modal]\n\"ctrl+o x\" = \"modal-close\"\n",
    );
    stderr_has(&show_dir(&dir).await, &["clients/global.toml", "ctrl+o x"]);
}

#[tokio::test]
async fn a_sequence_in_the_confirm_table() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys.confirm]\n\"ctrl+o x\" = \"modal-run\"\n",
    );
    stderr_has(&show_dir(&dir).await, &["clients/global.toml", "ctrl+o x"]);
}

#[tokio::test]
async fn a_bad_step_in_a_sequence() {
    stderr_has(
        &show_global_keys("\"ctrl+o hyper+x\" = \"client-quit\"\n").await,
        &["clients/global.toml", "hyper+x"],
    );
}

#[tokio::test]
async fn a_clash_in_one_layer() {
    stderr_has(
        &show_global_keys("\"ctrl+o\" = \"client-quit\"\n\"ctrl+o w\" = \"world-next\"\n").await,
        &["clients/global.toml", "ctrl+o and ctrl+o w clash"],
    );
}

#[tokio::test]
async fn two_names_of_one_sequence() {
    stderr_has(
        &show_global_keys(
            "\"ctrl+shift+o w\" = \"client-quit\"\n\"shift+ctrl+o w\" = \"help-toggle\"\n",
        )
        .await,
        &["clients/global.toml", "ctrl+shift+o w", "shift+ctrl+o w"],
    );
}

#[tokio::test]
async fn a_later_layer_replaces_a_clashing_sequence() {
    let dir = ConfigDir::empty()
        .file(
            "clients/global.toml",
            "[keys]\n\"ctrl+o w\" = \"world-next\"\n",
        )
        .file(HOST_FILE, "[keys]\n\"ctrl+o\" = \"world-prev\"\n");
    let output = show_dir(&dir).await;
    let text = stdout(&output);
    assert!(
        has_line(&output, &of_host("\"ctrl+o\" = \"world-prev\""))
            && !text.contains("ctrl+o w")
            && stderr(&output).is_empty(),
        "{text}{}",
        stderr(&output)
    );
}

#[tokio::test]
async fn a_reload_after_a_migration() {
    let dir = tempfile::tempdir().unwrap();
    for (path, text) in [
        ("clients/global.toml", "echo = \"hide\"\n"),
        (
            "clients/global.toml.before-echo-mode",
            "echo_mode = \"hide\"\n",
        ),
        (
            "characters/alpha/aria.toml.before-port-name",
            "port_number = 4201\n",
        ),
    ] {
        let path = dir.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let server = start(dir.path()).await;
    let url = server_url(server.socket());
    let output = mu_async(&["config", "reload", "--server", &url], &[]).await;
    let text = stderr(&output);
    assert!(
        output.status.success() && !text.contains(".before-"),
        "{text}\n{}",
        support::ended(&output)
    );
    assert!(
        server
            .stderr()
            .iter()
            .all(|line| !line.contains(".before-")),
        "{:?}",
        server.stderr()
    );
}

// The renames of a save.

fn plan(lines: &[&str]) -> mu_proto::Plan {
    mu_model::plan_message(mu_config::layout::LayoutFile {
        place: lines.iter().map(ToString::to_string).collect(),
        ..Default::default()
    })
}

const NAMED: &[&str] = &[
    "output",
    "editor below main",
    "output as main-2 right of main",
];

fn rename(from: &str, to: &str) -> mu_proto::Rename {
    mu_proto::Rename {
        from: from.to_owned(),
        to: to.to_owned(),
        ..Default::default()
    }
}

/// A server whose host shows the player layout `mine`, with the version of its
/// file.
async fn server_with_mine() -> (ConfigDir, ServerProcess, Option<mu_client::LayoutVersion>) {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let version = server
        .client()
        .save_layout(
            "mine",
            plan(NAMED),
            None,
            Some(SettingsOf::Device),
            None,
            SaveFrom::default(),
        )
        .await
        .expect("a new layout");
    (dir, server, Some(version))
}

async fn steps_of_mine(server: &ServerProcess) -> Vec<mu_proto::LayoutStep> {
    let config = server
        .client()
        .client_config("tui", "linux", ConfigScope::Own)
        .await
        .expect("a configuration");
    assert_eq!(config.layout_name, "mine");
    config.layout_steps
}

#[tokio::test]
async fn the_renames_come_back() {
    let (_dir, server, base) = server_with_mine().await;
    let renamed = [
        "output",
        "editor below main",
        "output as channels right of main",
    ];
    let after = server
        .client()
        .save_layout(
            "mine",
            plan(&renamed),
            base.as_ref(),
            None,
            None,
            SaveFrom {
                renames: vec![rename("main-2", "channels")],
                ..Default::default()
            },
        )
        .await
        .expect("a save");
    let step = steps_of_mine(&server).await.pop().expect("a step");
    assert_eq!(step.renames, vec![rename("main-2", "channels")]);
    assert_eq!(step.version, after.as_str());
    assert_eq!(step.version_before, base.expect("a version").as_str());
    assert_eq!(step.started_from, "mine");
}

/// The plan of a layout with `main` and an output `block` that shows the world `world`.
fn plan_of(block: &str, world: &str) -> mu_proto::Plan {
    let table = mu_config::layout::TableFile {
        worlds: Some(vec![world.to_owned()]),
        ..Default::default()
    };
    mu_model::plan_message(mu_config::layout::LayoutFile {
        place: vec![
            "output".to_owned(),
            "editor below main".to_owned(),
            format!("output as {block} right of main"),
        ],
        outputs: [(block.to_owned(), table)].into(),
        ..Default::default()
    })
}

/// Saves the layout `mine` over `base` with the plan `plan`, the renames `renames` for the host,
/// and gives the version of the new file.
async fn saved(
    server: &ServerProcess,
    plan: mu_proto::Plan,
    base: Option<&mu_client::LayoutVersion>,
    renames: Vec<mu_proto::Rename>,
) -> mu_client::LayoutVersion {
    let from = SaveFrom {
        renames,
        ..Default::default()
    };
    server
        .client()
        .save_layout("mine", plan, base, Some(SettingsOf::Device), None, from)
        .await
        .expect("a save")
}

/// Runs `mu world rename alpha/aria alpha/bryn` on `server`.
async fn rename_aria(server: &ServerProcess) {
    let url = server_url(server.socket());
    let args = [
        "world",
        "rename",
        "alpha/aria",
        "alpha/bryn",
        "--server",
        &url,
    ];
    let output = mu_async(&args, &[]).await;
    support::succeeded(&output);
}

#[tokio::test]
async fn a_rename_of_a_world_keeps_the_chain_of_the_steps() {
    let dir = ConfigDir::base();
    let server = start(dir.path()).await;
    let base = saved(&server, plan_of("main-2", "alpha/aria"), None, Vec::new()).await;
    let first = vec![rename("main-2", "channels")];
    let plan = plan_of("channels", "alpha/aria");
    saved(&server, plan, Some(&base), first.clone()).await;
    rename_aria(&server).await;
    let config = server
        .client()
        .client_config("tui", "linux", ConfigScope::Own)
        .await
        .expect("a configuration");
    let base = mu_client::LayoutVersion::named(config.layout_version);
    let second = vec![rename("channels", "talk")];
    let plan = plan_of("talk", "alpha/bryn");
    saved(&server, plan, base.as_ref(), second.clone()).await;
    let steps = steps_of_mine(&server).await;
    let last = steps.last_chunk::<3>().expect("three steps");
    let renames = last.each_ref().map(|step| step.renames.clone());
    assert_eq!(renames, [first, Vec::new(), second]);
    let [one, two, three] = last;
    assert_eq!(
        [&two.version_before, &three.version_before],
        [&one.version, &two.version]
    );
}

#[tokio::test]
async fn a_linked_layout_gets_its_step() {
    let layout = layout_file(&[
        "output",
        "editor below main",
        "output as comms right of main",
        "[outputs.comms]",
        "worlds = [\"alpha/aria\"]",
    ]);
    let dir = ConfigDir::base()
        .file("clients/layouts/mine.toml", &layout)
        .file(HOST_FILE, "layout = \"other\"\n");
    symlink("mine.toml", dir.path().join("clients/layouts/other.toml")).unwrap();
    let server = start(dir.path()).await;
    rename_aria(&server).await;
    let config = server
        .client()
        .client_config("tui", "linux", ConfigScope::Own)
        .await
        .expect("a configuration");
    assert_eq!(config.layout_name, "other");
    let step = config.layout_steps.last().expect("a step");
    assert_eq!(
        (step.version.as_str(), step.renames.len()),
        (config.layout_version.as_str(), 0)
    );
}

#[tokio::test]
async fn a_bad_id() {
    let (dir, server, base) = server_with_mine().await;
    let before = fs::read_to_string(dir.path().join("clients/layouts/mine.toml")).unwrap();
    let error = server
        .client()
        .save_layout(
            "mine",
            plan(&["output", "editor below main"]),
            base.as_ref(),
            None,
            None,
            SaveFrom {
                renames: vec![rename("main-2", "with")],
                ..Default::default()
            },
        )
        .await
        .expect_err("no name")
        .to_string();
    assert!(error.contains("with"), "{error}");
    let after = fs::read_to_string(dir.path().join("clients/layouts/mine.toml")).unwrap();
    assert_eq!(after, before);
}

#[tokio::test]
async fn a_save_of_the_same_plan_keeps_its_step() {
    let (_dir, server, mut base) = server_with_mine().await;
    let before = steps_of_mine(&server).await.len();
    for _ in 0..2 {
        base = server
            .client()
            .save_layout(
                "mine",
                plan(&["output", "editor below main"]),
                base.as_ref(),
                None,
                None,
                SaveFrom::default(),
            )
            .await
            .expect("a save")
            .into();
    }
    assert_eq!(steps_of_mine(&server).await.len(), before + 2);
}

#[tokio::test]
async fn a_server_restart() {
    let (dir, server, _) = server_with_mine().await;
    drop(server);
    let server = start(dir.path()).await;
    assert_eq!(steps_of_mine(&server).await, Vec::new());
}

#[tokio::test]
async fn the_limit_of_one_save() {
    let (dir, server, base) = server_with_mine().await;
    let renames = |count: usize| vec![rename("main-2", "channels"); count];
    let next = server
        .client()
        .save_layout(
            "mine",
            plan(&["output", "editor below main"]),
            base.as_ref(),
            None,
            None,
            SaveFrom {
                renames: renames(64),
                ..Default::default()
            },
        )
        .await
        .expect("64 renames");
    let before = fs::read_to_string(dir.path().join("clients/layouts/mine.toml")).unwrap();
    server
        .client()
        .save_layout(
            "mine",
            plan(NAMED),
            Some(&next),
            None,
            None,
            SaveFrom {
                renames: renames(65),
                ..Default::default()
            },
        )
        .await
        .expect_err("65 renames");
    let after = fs::read_to_string(dir.path().join("clients/layouts/mine.toml")).unwrap();
    assert_eq!(after, before);
}

#[tokio::test]
async fn the_oldest_step_goes() {
    let (_dir, server, mut base) = server_with_mine().await;
    let first = steps_of_mine(&server).await[0].version.clone();
    for number in 0..32 {
        let name = if number % 2 == 0 {
            "channels"
        } else {
            "main-2"
        };
        let line = format!("output as {name} right of main");
        base = server
            .client()
            .save_layout(
                "mine",
                plan(&["output", "editor below main", &line]),
                base.as_ref(),
                None,
                None,
                SaveFrom::default(),
            )
            .await
            .expect("a save")
            .into();
    }
    let steps = steps_of_mine(&server).await;
    assert_eq!(steps.len(), 32);
    assert!(steps.iter().all(|step| !step.version_before.is_empty()));
    assert_eq!(steps[0].version_before, first);
}

// The settings of a device in the editor of the person.

/// The settings of the host `laptop` in `dir`.
fn settings(dir: &ConfigDir) -> String {
    fs::read_to_string(dir.path().join(HOST_FILE)).unwrap()
}

/// `mu device edit laptop` on `server` with the shell command `editor` as the editor, which gets
/// the path of its file as `$1`.
fn device_edit(server: &ServerProcess, editor: &str) -> Command {
    let args = ["device", "edit", "laptop", "--server", &url(server)];
    // The shell that runs the editor adds the path as the last word.
    let editor = format!("sh -c '{editor}' editor");
    support::mu_command(&args, &[("VISUAL", None), ("EDITOR", Some(&editor))])
}

/// Runs [`device_edit`] to its exit.
async fn edited(server: &ServerProcess, editor: &str) -> Output {
    let command = device_edit(server, editor);
    support::output_with_stdin(command, b"").await
}

/// Asserts that `output` failed, and gives the text of the file with the mode 0600 that its stderr
/// names. The file is gone then.
fn kept(output: &Output) -> String {
    assert_eq!(output.status.code(), Some(1), "{}", support::ended(output));
    let error = stderr(output);
    let (_, path) = error.trim_end().rsplit_once("Your text is in ").unwrap();
    let path = Path::new(path);
    let text = fs::read_to_string(path).unwrap();
    support::pairing::has_mode(path, 0o600);
    fs::remove_file(path).unwrap();
    text
}

/// An editor that writes `echo = "hide"`.
const HIDES: &str = r#"echo "echo = \"hide\"" > "$1""#;

#[tokio::test]
async fn device_edit_makes_the_first_settings() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let output = edited(&server, HIDES).await;
    support::succeeded(&output);
    assert_eq!(stdout(&output), "laptop: saved\n");
    assert_eq!(settings(&dir), "echo = \"hide\"\n");
}

#[tokio::test]
async fn device_edit_from_a_paired_device() {
    let (server, tablet) = desk_and_laptop(&["--scope", "owner"]).await;
    let editor = format!("sh -c '{HIDES}' editor");
    let env = [("VISUAL", None), ("EDITOR", Some(&*editor))];
    let output = tablet.mu_env(&["device", "edit", "desk"], &env).await;
    support::succeeded(&output);
    let dir = config_in(server.dir().path());
    assert_eq!(settings(&dir), "echo = \"hide\"\n");
}

#[tokio::test]
async fn device_edit_reaches_an_open_client() {
    let beside = layout_file(&[
        "output",
        "editor below main",
        "output as sent right of main",
    ]);
    let dir = ConfigDir::empty()
        .file("clients/layouts/mine.toml", &beside)
        .file("clients/global.toml", "layout = \"mine\"\n")
        .file(HOST_FILE, "echo = \"show\"\n");
    let builder = ServerBuilder::new().host_device("laptop");
    let builder = builder.fake_worlds(&["alpha/aria"]);
    let server = builder.arg("--config").arg(dir.path()).start().await;
    let mut client = PtyClient::start(server.socket(), server.dir().path());
    client
        .wait_rows("the greeting", |rows| holds(rows, "Welcome, aria."))
        .await;
    client.send(b"one\r");
    client
        .wait_rows("the echo and the answer", |rows| {
            holds(rows, "> one") && holds(rows, "You say, \"one\"")
        })
        .await;
    let output = edited(&server, HIDES).await;
    assert_eq!(stdout(&output), "laptop: saved\n", "{}", stderr(&output));
    client.wait_no_echo().await;
}

fn holds(rows: &[String], text: &str) -> bool {
    rows.iter().any(|row| row.contains(text))
}

#[tokio::test]
async fn device_edit_with_an_editor_that_removes_the_file() {
    let dir = ConfigDir::empty().file(HOST_FILE, "echo = \"hide\"\n");
    let server = start(dir.path()).await;
    let output = edited(&server, r#"rm -f "$1""#).await;
    assert_eq!(output.status.code(), Some(1), "{}", support::ended(&output));
    let error = stderr(&output);
    assert!(
        error.contains("the editor removed") && !error.contains("Your text"),
        "{error}"
    );
}

/// Asserts that `mu device edit` runs the editor of `EDITOR` or `VISUAL` that writes the echo
/// `hide`, with `visual` as `VISUAL` and `editor` as `EDITOR`.
async fn hides_with(visual: &str, editor: &str) {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let args = ["device", "edit", "laptop", "--server", &url(&server)];
    let env = [("VISUAL", Some(visual)), ("EDITOR", Some(editor))];
    let command = support::mu_command(&args, &env);
    support::succeeded(&support::output_with_stdin(command, b"").await);
    assert_eq!(settings(&dir), "echo = \"hide\"\n");
}

#[tokio::test]
async fn device_edit_takes_visual_before_editor() {
    hides_with(&format!("sh -c '{HIDES}' editor"), "false").await;
}

#[tokio::test]
async fn device_edit_skips_an_empty_visual() {
    hides_with("", &format!("sh -c '{HIDES}' editor")).await;
}

#[tokio::test]
async fn device_edit_with_no_change() {
    let dir = ConfigDir::empty().file(HOST_FILE, "echo = \"hide\"\n");
    let server = start(dir.path()).await;
    let output = edited(&server, "true").await;
    support::succeeded(&output);
    assert_eq!(stdout(&output), "laptop: not changed\n");
}

#[tokio::test]
async fn device_edit_keeps_a_refused_text() {
    let dir = ConfigDir::empty().file(HOST_FILE, "echo = \"hide\"\n");
    let server = start(dir.path()).await;
    let output = edited(&server, r#"echo "echo = \"loud\"" > "$1""#).await;
    stderr_has(&output, &["echo"]);
    assert_eq!(kept(&output), "echo = \"loud\"\n");
    assert_eq!(settings(&dir), "echo = \"hide\"\n");
}

#[tokio::test]
async fn device_edit_keeps_the_text_of_a_new_file_private() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let editor = r#"echo "echo = \"loud\"" > "$1.new"; chmod 644 "$1.new"; mv -f "$1.new" "$1""#;
    let output = edited(&server, editor).await;
    assert_eq!(kept(&output), "echo = \"loud\"\n");
}

#[tokio::test]
async fn device_edit_refuses_a_change_in_the_meantime() {
    let dir = ConfigDir::empty().file(HOST_FILE, "echo = \"hide\"\n");
    let server = start(dir.path()).await;
    // The editor is the other program too, so its write is after the read of the verb.
    let other = dir.path().join(HOST_FILE);
    let editor = format!(
        r#"echo "echo = \"show\"" > "{}"; echo "echo = \"dim\"" > "$1""#,
        other.display()
    );
    let output = edited(&server, &editor).await;
    stderr_has(&output, &["changed"]);
    assert_eq!(kept(&output), "echo = \"dim\"\n");
    assert_eq!(settings(&dir), "echo = \"show\"\n");
}

#[tokio::test]
async fn device_edit_with_a_failed_editor() {
    let dir = ConfigDir::empty().file(HOST_FILE, "echo = \"show\"\n");
    let server = start(dir.path()).await;
    let output = edited(&server, &format!("{HIDES}; exit 1")).await;
    assert_eq!(kept(&output), "echo = \"hide\"\n");
    assert_eq!(settings(&dir), "echo = \"show\"\n");
}

#[tokio::test]
async fn an_unknown_count() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[editor-counts]\nshow = [\"bytes\"]\n",
    );
    one_line_with(
        &show_dir(&dir).await,
        &["clients/global.toml", "editor-counts.show", "bytes"],
    );
}

#[tokio::test]
async fn a_count_twice() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[editor-counts]\nshow = [\"chars\", \"chars\"]\n",
    );
    one_line_with(
        &show_dir(&dir).await,
        &["clients/global.toml", "editor-counts.show", "chars"],
    );
}

#[tokio::test]
async fn an_unknown_label_form() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[editor-counts]\nlabels = \"short\"\n",
    );
    one_line_with(
        &show_dir(&dir).await,
        &["clients/global.toml", "editor-counts.labels", "short"],
    );
}

#[tokio::test]
async fn a_device_sets_the_count_list() {
    let defaults = show_dir(&ConfigDir::empty()).await;
    assert!(
        has_lines(
            &defaults,
            &[
                "editor-counts.show = [\"chars\", \"words\", \"lines\", \"limit\"] # default",
                "editor-counts.labels = \"words\" # default",
            ]
        ),
        "{}",
        support::ended(&defaults)
    );

    let dir = ConfigDir::empty()
        .file(
            "clients/global.toml",
            "[editor-counts]\nshow = [\"chars\", \"words\"]\nlabels = \"letters\"\n",
        )
        .file(HOST_FILE, "[editor-counts]\nshow = [\"lines\"]\n");
    let output = show_dir(&dir).await;
    assert!(
        has_lines(
            &output,
            &[
                &of_host("editor-counts.show = [\"lines\"]"),
                "editor-counts.labels = \"letters\" # clients/global.toml",
            ]
        ),
        "{}",
        support::ended(&output)
    );
}

#[tokio::test]
async fn other_words_and_a_mark() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[editor-target]\nlabel = \"> {tab}\"\ndraft-mark = \"✎\"\n",
    );
    let output = show_dir(&dir).await;
    assert!(
        has_lines(
            &output,
            &[
                "editor-target.label = \"> {tab}\" # clients/global.toml",
                "editor-target.new-page = \"no target · name=text starts a page\" # default",
                "editor-target.no-target = \"no target\" # default",
                "editor-target.draft-mark = \"✎\" # clients/global.toml",
            ]
        ),
        "{}",
        support::ended(&output)
    );
}

#[tokio::test]
async fn a_label_with_no_tab_name() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[editor-target]\nlabel = \"reply\"\n",
    );
    one_line_with(
        &show_dir(&dir).await,
        &["clients/global.toml", "editor-target.label"],
    );
}
