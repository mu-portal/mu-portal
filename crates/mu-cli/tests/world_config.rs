//! The configuration of the worlds, through `mu world list` and `mu world show`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;

use support::{
    BASE_GAME, ConfigDir as Config, fails_naming, mu, mu_command, mu_stdin, mu_with, rule, stderr,
    stdout,
};

mod support;

impl Config {
    /// `mu world list --config <dir>`.
    fn list(&self) -> Output {
        mu_with(&["world", "list", "--config", self.arg()], &[])
    }

    /// `mu world show <world> --config <dir>`.
    fn show(&self, name: &str) -> Output {
        mu_with(&["world", "show", name, "--config", self.arg()], &[])
    }

    fn arg(&self) -> &str {
        self.path().to_str().unwrap()
    }
}

/// The base game with `extra` lines, and without each top-level key in `drop`.
fn game(drop: &[&str], extra: &str) -> String {
    let mut text = String::new();
    for line in BASE_GAME.lines() {
        if !drop.iter().any(|key| line.starts_with(&format!("{key} "))) {
            text.push_str(line);
            text.push('\n');
        }
    }
    text.push_str(extra);
    text
}

/// Asserts that `output` succeeded, and returns its stdout.
#[track_caller]
fn succeeds(output: &Output) -> String {
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}\n{}",
        stderr(output),
        support::ended(output)
    );
    stdout(output)
}

/// Asserts that a line of `text` is `start`, or starts with `start` and a space.
#[track_caller]
fn has_line(text: &str, start: &str) {
    assert!(
        text.lines()
            .any(|line| line == start || line.starts_with(&format!("{start} "))),
        "a line starts with {start}: {text}"
    );
}

/// Asserts that a line of `text` starts with `start` and ends with the comment that names
/// `source`.
#[track_caller]
fn has_line_from(text: &str, start: &str, source: &str) {
    let comment = format!("# {source}");
    assert!(
        text.lines()
            .any(|line| line.starts_with(start) && line.ends_with(&comment)),
        "a line starts with {start} and names {source}: {text}"
    );
}

/// The names of the entries of `kind`, `rules` or `scripts`, in the output of `show`.
fn names(text: &str, kind: &str) -> Vec<String> {
    let table: toml::Table = text.parse().expect("show prints TOML");
    match table.get(kind) {
        Some(toml::Value::Table(rules)) => rules.keys().cloned().collect(),
        Some(toml::Value::Array(scripts)) => scripts
            .iter()
            .map(|script| script["name"].as_str().unwrap().to_owned())
            .collect(),
        _ => Vec::new(),
    }
}

/// Runs `mu world list` in `cwd` with the test environment, then `env`.
fn list_in(cwd: &Path, env: &[(&str, Option<&str>)]) -> Output {
    let mut command = mu_command(&["world", "list"], env);
    command.current_dir(cwd).output().unwrap()
}

/// The base directory under `root` at `relative`.
fn base_at(root: &Path, relative: &str) -> Config {
    Config::at(root, relative).with_base()
}

/// A directory under `root` at `relative` with the world `beta/bryn` only.
fn beta_at(root: &Path, relative: &str) -> Config {
    Config::at(root, relative)
        .file("games/beta.toml", BASE_GAME)
        .file("characters/beta/bryn.toml", "")
}

// The configuration directory.

#[test]
fn flag_wins_over_the_environment() {
    let root = tempfile::tempdir().unwrap();
    let env = base_at(root.path(), "env");
    let flag = beta_at(root.path(), "flag");
    let output = mu_with(
        &["world", "list", "--config", flag.arg()],
        &[("MU_CONFIG", Some(env.arg()))],
    );
    assert_eq!(succeeds(&output), "beta/bryn\n");
}

#[test]
fn default_directory() {
    let root = tempfile::tempdir().unwrap();
    base_at(root.path(), "mu");
    let output = list_in(
        root.path(),
        &[
            ("MU_CONFIG", None),
            ("XDG_CONFIG_HOME", root.path().to_str()),
        ],
    );
    assert_eq!(succeeds(&output), "alpha/aria\n");
}

#[test]
fn directory_under_home() {
    let root = tempfile::tempdir().unwrap();
    base_at(root.path(), ".config/mu");
    let output = list_in(
        root.path(),
        &[
            ("MU_CONFIG", None),
            ("XDG_CONFIG_HOME", Some("")),
            ("HOME", root.path().to_str()),
        ],
    );
    assert_eq!(succeeds(&output), "alpha/aria\n");
}

#[test]
fn empty_mu_config() {
    let root = tempfile::tempdir().unwrap();
    base_at(root.path(), "mu");
    let output = list_in(
        root.path(),
        &[
            ("MU_CONFIG", Some("")),
            ("XDG_CONFIG_HOME", root.path().to_str()),
        ],
    );
    assert_eq!(succeeds(&output), "alpha/aria\n");
}

#[test]
fn relative_xdg_config_home() {
    let root = tempfile::tempdir().unwrap();
    beta_at(root.path(), "xdg/mu");
    base_at(root.path(), "home/.config/mu");
    let home = root.path().join("home");
    let output = list_in(
        root.path(),
        &[
            ("MU_CONFIG", None),
            ("XDG_CONFIG_HOME", Some("xdg")),
            ("HOME", home.to_str()),
        ],
    );
    assert_eq!(succeeds(&output), "alpha/aria\n");
}

#[test]
fn no_home_directory() {
    let root = tempfile::tempdir().unwrap();
    base_at(root.path(), ".config/mu");
    let output = list_in(
        root.path(),
        &[
            ("MU_CONFIG", None),
            ("XDG_CONFIG_HOME", None),
            ("HOME", Some("")),
        ],
    );
    assert_eq!(succeeds(&output), "");
}

#[test]
fn missing_directory() {
    let root = tempfile::tempdir().unwrap();
    let none = root.path().join("none");
    let output = mu_with(&["world", "list", "--config", none.to_str().unwrap()], &[]);
    assert_eq!(succeeds(&output), "");
    let error = stderr(&output);
    assert!(
        error.starts_with("mu world: warning: ") && error.contains(none.to_str().unwrap()),
        "{error}"
    );
}

#[test]
fn missing_default_directory_is_quiet() {
    let root = tempfile::tempdir().unwrap();
    let output = list_in(
        root.path(),
        &[
            ("MU_CONFIG", None),
            ("XDG_CONFIG_HOME", root.path().to_str()),
            ("HOME", None),
        ],
    );
    assert_eq!(succeeds(&output), "");
    assert_eq!(stderr(&output), "");
}

#[test]
fn helper_points_mu_config_at_an_empty_directory() {
    let (_, value) = support::test_env()
        .into_iter()
        .find(|(name, _)| name == "MU_CONFIG")
        .expect("the test environment sets MU_CONFIG");
    let dir = PathBuf::from(value.expect("MU_CONFIG has a value"));
    assert_eq!(fs::read_dir(dir).unwrap().count(), 0);
}

// The character files.

#[test]
fn worlds_from_character_files() {
    let config = Config::empty()
        .file("games/alpha.toml", BASE_GAME)
        .file("games/beta.toml", BASE_GAME)
        .file("characters/alpha/aria.toml", "")
        .file("characters/alpha/ann.toml", "")
        .file("characters/beta/bryn.toml", "");
    assert_eq!(
        succeeds(&config.list()),
        "alpha/ann\nalpha/aria\nbeta/bryn\n"
    );
}

#[test]
fn character_with_no_game() {
    let config = Config::base().file("characters/gamma/gil.toml", "");
    fails_naming(
        &config.list(),
        &["characters/gamma/gil.toml", "games/gamma.toml"],
    );
}

#[test]
fn file_name_outside_the_id_rule() {
    let config = Config::base().file("games/Beta.toml", BASE_GAME);
    fails_naming(&config.list(), &["games/Beta.toml"]);
}

#[test]
fn stray_file() {
    for path in ["worlds.toml", "games/.toml", "games/beta.TOML"] {
        let config = Config::base().file(path, "");
        fails_naming(&config.list(), &[path]);
    }
}

#[test]
fn a_stray_character_file() {
    let config = Config::base().file("characters/alpha.toml", "");
    fails_naming(&config.list(), &["characters/alpha.toml"]);
}

#[test]
fn a_stray_game_file() {
    let config = Config::base().file("games/old/alpha.toml", "");
    fails_naming(&config.list(), &["games/old/alpha.toml"]);
}

#[test]
fn a_stray_file_under_a_character() {
    let config = Config::base().file("characters/alpha/aria/x.toml", "");
    fails_naming(&config.list(), &["characters/alpha/aria/x.toml"]);
}

#[test]
fn server_file_makes_no_world() {
    let config = Config::base().file(
        "server.toml",
        "[telemetry]\nendpoint = \"http://127.0.0.1:4318\"\n",
    );
    has_line(&succeeds(&config.list()), "alpha/aria");
}

#[test]
fn the_file_of_the_client() {
    let config = Config::base().file("clients/global.toml", "echo = \"hide\"\n");
    has_line(&succeeds(&config.list()), "alpha/aria");
}

#[test]
fn a_game_named_clients() {
    let config = Config::empty()
        .file("games/clients.toml", BASE_GAME)
        .file("characters/clients/aria.toml", "");
    has_line(&succeeds(&config.list()), "clients/aria");
}

#[test]
fn a_bad_client_layer_does_not_stop_the_worlds() {
    let config = Config::base().file("clients/global.toml", "echo = \"loud\"\n");
    has_line(&succeeds(&config.list()), "alpha/aria");
}

/// `name` with its stem in uppercase makes no world where the file system ignores case, and is
/// a stray file where it does not.
fn top_file_in_another_case(name: &str) {
    let other = name.replace(".toml", "").to_uppercase() + ".toml";
    let config = Config::base().file(&other, "");
    let output = config.list();
    // On a file system that ignores case, the reader of the file takes this file as `name`.
    if config.path().join(name).exists() {
        has_line(&succeeds(&output), "alpha/aria");
    } else {
        fails_naming(&output, &[&other]);
    }
}

#[test]
fn server_file_in_another_case() {
    top_file_in_another_case("server.toml");
}

/// An unreadable `name` makes no world, and the list does not fail.
fn unreadable_top_file_makes_no_world(name: &str) {
    use std::os::unix::fs::PermissionsExt as _;
    let config = Config::base().file(name, "");
    let path = config.path().join(name);
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
    assert!(
        fs::File::open(&path).is_err(),
        "the mode 000 does not keep this user out: run the tests as a user that is not root"
    );
    has_line(&succeeds(&config.list()), "alpha/aria");
}

#[test]
fn an_unreadable_server_file_leaves_world_list() {
    unreadable_top_file_makes_no_world("server.toml");
}

#[test]
fn a_fifo_named_server_toml_leaves_world_list() {
    let config = Config::base();
    let status = std::process::Command::new("mkfifo")
        .arg(config.path().join("server.toml"))
        .status()
        .unwrap();
    assert!(status.success());
    has_line(&succeeds(&config.list()), "alpha/aria");
}

#[test]
fn a_broken_link_named_server_toml_leaves_world_list() {
    let config = Config::base();
    std::os::unix::fs::symlink(
        config.path().join("nothing"),
        config.path().join("server.toml"),
    )
    .unwrap();
    has_line(&succeeds(&config.list()), "alpha/aria");
}

#[test]
fn unreadable_server_file_in_another_case_names_the_error() {
    use std::os::unix::fs::PermissionsExt as _;
    let config = Config::base().file("SERVER.toml", "");
    let path = config.path().join("SERVER.toml");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
    assert!(
        fs::File::open(&path).is_err(),
        "the mode 000 does not keep this user out: run the tests as a user that is not root"
    );
    if config.path().join("server.toml").exists() {
        // A volume that ignores case: the file is server.toml, whose read error the world
        // read ignores.
        has_line(&succeeds(&config.list()), "alpha/aria");
    } else {
        fails_naming(&config.list(), &["SERVER.toml", "Permission denied"]);
    }
}

/// A hard link of `name` under another name is a stray file.
fn hard_link_to_a_top_file_is_an_error(name: &str) {
    let config = Config::base().file(name, "");
    std::fs::hard_link(config.path().join(name), config.path().join("worlds.toml")).unwrap();
    fails_naming(&config.list(), &["worlds.toml"]);
}

#[test]
fn hard_link_to_the_server_file_is_an_error() {
    hard_link_to_a_top_file_is_an_error("server.toml");
}

#[test]
fn server_file_that_links_to_global_keeps_the_layer() {
    let config = Config::base().file("global.toml", "rows = 50\n");
    std::os::unix::fs::symlink("global.toml", config.path().join("server.toml")).unwrap();
    has_line(&succeeds(&config.show("alpha/aria")), "rows = 50");
}

#[test]
fn character_named_server_is_a_world() {
    let config = Config::empty()
        .file("games/alpha.toml", BASE_GAME)
        .file("characters/alpha/server.toml", "");
    has_line(&succeeds(&config.list()), "alpha/server");
}

#[test]
fn link_to_nothing_is_an_error() {
    let config = Config::base();
    std::os::unix::fs::symlink(config.path().join("none"), config.path().join("games/beta"))
        .unwrap();
    fails_naming(&config.list(), &["games/beta"]);
}

#[test]
fn other_files_are_skipped() {
    let config = Config::base()
        .file("games/alpha.toml.bak", "not toml")
        .file("README.md", "")
        .file("characters/alpha/notes.txt", "");
    assert_eq!(succeeds(&config.list()), "alpha/aria\n");
}

// Each field is known.

#[test]
fn unknown_field() {
    let config = Config::base().file(
        "games/alpha.toml",
        &game(&[], "hots = \"mux.example.org\"\n"),
    );
    fails_naming(&config.list(), &["games/alpha.toml", "hots"]);
}

#[test]
fn a_short_pin() {
    let config = Config::base().file("games/alpha.toml", &game(&[], "\n[tls]\npin = \"AB:CD\"\n"));
    fails_naming(&config.list(), &["games/alpha.toml", "tls.pin"]);
}

#[test]
fn pin_error_shows_the_bad_value() {
    let config = Config::base().file("games/alpha.toml", &game(&[], "\n[tls]\npin = \"AB:CD\"\n"));
    fails_naming(&config.list(), &["\"AB:CD\""]);
}

#[test]
fn pin_with_the_openssl_prefix() {
    let pin = format!("sha256 Fingerprint={}", ["AB"; 32].join(":"));
    let config = Config::base().file(
        "games/alpha.toml",
        &game(&[], &format!("\n[tls]\npin = \"{pin}\"\n")),
    );
    fails_naming(
        &config.list(),
        &[
            "sha256 Fingerprint=",
            "Keep only the text after the last `=`",
        ],
    );
}

#[test]
fn pin_from_the_game_and_tls_from_the_global_layer() {
    let pin = ["AB"; 32].join(":");
    let config = Config::base()
        .file("global.toml", "[tls]\nenabled = true\n")
        .file(
            "games/alpha.toml",
            &game(&[], &format!("\n[tls]\npin = \"{pin}\"\n")),
        );
    let text = succeeds(&config.show("alpha/aria"));
    let (_, tls) = text
        .split_once("\n[tls]\n")
        .expect("show prints a table tls");
    has_line(tls, "enabled = true # global.toml");
    has_line(tls, &format!("pin = \"{pin}\" # games/alpha.toml"));
}

#[test]
fn port_out_of_range() {
    let config = Config::base().file("games/alpha.toml", &game(&["port"], "port = 70000\n"));
    fails_naming(&config.list(), &["games/alpha.toml", "port"]);
}

#[test]
fn charset_case() {
    let mut config = Config::base();
    for (name, charset) in [
        ("alpha", "ISO-8859-1"),
        ("beta", "iso-8859-1"),
        ("gamma", "utf-8"),
    ] {
        config = config.file(
            &format!("games/{name}.toml"),
            &game(&[], &format!("charset = \"{charset}\"\n")),
        );
    }
    succeeds(&config.list());
}

#[test]
fn charset_the_engine_cannot_read() {
    let config = Config::base().file("games/alpha.toml", &game(&[], "charset = \"koi8-r\"\n"));
    fails_naming(&config.list(), &["games/alpha.toml", "charset"]);
}

#[test]
fn unknown_mode() {
    for (field, text) in [
        ("keepalive.mode", "[keepalive]\nmode = \"often\"\n"),
        ("keepalive.mode", "[keepalive]\nmode = \"interval\"\n"),
        ("anti_idle.mode", "[anti_idle]\nmode = \"always\"\n"),
        ("reconnect.mode", "[reconnect]\nmode = \"always\"\n"),
    ] {
        let config = Config::base().file("games/alpha.toml", &game(&[], text));
        fails_naming(&config.list(), &["games/alpha.toml", field]);
    }
}

// Each value is in its range.

/// The text of the game file that sets `field` to `value`.
fn game_with(field: &str, value: u64) -> String {
    match field {
        "keepalive.seconds" => game(&[], &format!("[keepalive]\nseconds = {value}\n")),
        "anti_idle.seconds" => game(&[], &format!("[anti_idle]\nseconds = {value}\n")),
        "port" => game(&["port"], &format!("port = {value}\n")),
        "reconnect.initial" => game(
            &[],
            &format!("[reconnect]\ninitial = {value}\nmax = 86400\n"),
        ),
        "reconnect.max" => game(&[], &format!("[reconnect]\nmax = {value}\n")),
        "reconnect.attempts" => game(&[], &format!("[reconnect]\nattempts = {value}\n")),
        "reconnect.secret_factor" => game(&[], &format!("[reconnect]\nsecret_factor = {value}\n")),
        "reconnect.secret_max" => game(&[], &format!("[reconnect]\nsecret_max = {value}\n")),
        _ => game(&[], &format!("{field} = {value}\n")),
    }
}

#[test]
fn edges_of_each_range() {
    for (field, top) in [
        ("port", 65_535),
        ("columns", 65_535),
        ("rows", 65_535),
        ("keepalive.seconds", 86_400),
        ("anti_idle.seconds", 86_400),
        ("reconnect.initial", 3_600),
        ("reconnect.max", 86_400),
        ("reconnect.secret_factor", 10),
        ("reconnect.secret_max", 86_400),
    ] {
        for value in [1, top] {
            let config = Config::base().file("games/alpha.toml", &game_with(field, value));
            assert_eq!(config.list().status.code(), Some(0), "{field} = {value}");
        }
        for value in [0, top + 1] {
            let config = Config::base().file("games/alpha.toml", &game_with(field, value));
            fails_naming(&config.list(), &["games/alpha.toml", field]);
        }
    }
}

#[test]
fn line_break_in_a_line_field() {
    for (field, text) in [
        ("login.name", "[login]\nname = \"Aria\\r\"\n"),
        (
            "login.template",
            "[login]\ntemplate = \"connect {login} {password}\\n\"\n",
        ),
        (
            "anti_idle.command",
            "[anti_idle]\ncommand = \"@@\\nquit\"\n",
        ),
        (
            "anti_idle.command",
            "[anti_idle]\ncommand = \"@@\\rquit\"\n",
        ),
    ] {
        let config = Config::base().file("games/alpha.toml", &game(&[], text));
        fails_naming(&config.list(), &["games/alpha.toml", field]);
    }
}

#[test]
fn edges_of_the_line_break() {
    let long = "x".repeat(16);
    let accented = "é".repeat(16);
    for value in ["%r", long.as_str(), accented.as_str()] {
        let text = game(&[], &format!("line_break = \"{value}\"\n"));
        let config = Config::base().file("games/alpha.toml", &text);
        assert_eq!(config.list().status.code(), Some(0), "{value}");
    }
    let too_long = "x".repeat(17);
    let too_accented = "é".repeat(17);
    for value in [
        "",
        too_long.as_str(),
        too_accented.as_str(),
        "%\\t",
        "%\\n",
        "%\\r",
        "%\\u0085",
        "%\\u007F",
    ] {
        let text = game(&[], &format!("line_break = \"{value}\"\n"));
        let config = Config::base().file("games/alpha.toml", &text);
        fails_naming(&config.list(), &["games/alpha.toml", "line_break"]);
    }
}

#[test]
fn edges_of_the_attempts() {
    for value in [0, 10_000] {
        let config =
            Config::base().file("games/alpha.toml", &game_with("reconnect.attempts", value));
        succeeds(&config.list());
    }
    let config = Config::base().file("games/alpha.toml", &game_with("reconnect.attempts", 10_001));
    fails_naming(&config.list(), &["games/alpha.toml", "reconnect.attempts"]);
}

#[test]
fn first_wait_over_the_cap() {
    let config = Config::base().file(
        "games/alpha.toml",
        &game(&[], "[reconnect]\ninitial = 120\nmax = 60\n"),
    );
    fails_naming(
        &config.list(),
        &["alpha/aria", "reconnect.initial", "reconnect.max", "120"],
    );
}

#[test]
fn first_wait_over_the_cap_with_reconnect_off() {
    let config = Config::base().file(
        "games/alpha.toml",
        &game(
            &[],
            "[reconnect]\nmode = \"off\"\ninitial = 120\nmax = 60\n",
        ),
    );
    fails_naming(
        &config.list(),
        &["alpha/aria", "reconnect.initial", "reconnect.max"],
    );
}

#[test]
fn first_wait_equal_to_the_cap() {
    let config = Config::base().file(
        "games/alpha.toml",
        &game(&[], "[reconnect]\ninitial = 60\nmax = 60\n"),
    );
    succeeds(&config.list());
}

#[test]
fn template_with_no_password() {
    let config = Config::base().file(
        "games/alpha.toml",
        &game(&[], "[login]\ntemplate = \"connect {login}\"\n"),
    );
    fails_naming(&config.list(), &["games/alpha.toml", "login.template"]);
}

// A password is a secret reference.

#[test]
fn password_in_a_file() {
    let config = Config::base().file(
        "characters/alpha/aria.toml",
        "[login]\npassword = \"hunter2\"\n",
    );
    let output = config.list();
    fails_naming(&output, &["characters/alpha/aria.toml", "login.password"]);
    assert!(!stderr(&output).contains("hunter2"));
}

#[test]
fn secret_that_is_not_a_reference() {
    let config = Config::base().file(
        "characters/alpha/aria.toml",
        "[login]\nname = \"Aria\"\nsecret = \"hunter2\"\n",
    );
    let output = config.list();
    fails_naming(&output, &["characters/alpha/aria.toml", "login.secret"]);
    assert!(!stderr(&output).contains("hunter2"));
}

#[test]
fn a_secret_of_the_server() {
    let config = Config::base().file(
        "characters/alpha/aria.toml",
        "[login]\nname = \"Aria\"\nsecret = \"keychain:mu-server/op-service-account\"\n",
    );
    let output = config.list();
    fails_naming(
        &output,
        &["characters/alpha/aria.toml", "login.secret", "mu-server"],
    );
}

#[test]
fn wrong_type_under_login() {
    for (field, text, value) in [
        ("login.secret", "[login]\nsecret = 5\n", "integer"),
        ("login", "login = \"hunter2\"\n", "hunter2"),
        ("login", "login = [123456]\n", "123456"),
        ("login", "login = [\"a\", \"b\", 123456]\n", "123456"),
    ] {
        let config = Config::base().file("characters/alpha/aria.toml", text);
        let output = config.list();
        fails_naming(&output, &["characters/alpha/aria.toml", field]);
        assert!(!stderr(&output).contains(value), "{}", stderr(&output));
    }
}

#[test]
fn table_written_as_an_array() {
    for (field, text) in [
        (
            "login",
            "login = [\"connect {login} {password}\", \"Aria\", \"env:ARIA_PW\"]\n",
        ),
        ("keepalive", "keepalive = [\"idle\", 60]\n"),
        ("keepalive", "keepalive = [\"idle\", 60, 7]\n"),
    ] {
        let config = Config::base().file("characters/alpha/aria.toml", text);
        fails_naming(&config.list(), &["characters/alpha/aria.toml", field]);
    }
}

#[test]
fn show_does_not_read_the_secret() {
    let config = Config::base().file(
        "characters/alpha/aria.toml",
        "[login]\nname = \"Aria\"\nsecret = \"env:ARIA_PW\"\n",
    );
    let output = mu_with(
        &["world", "show", "alpha/aria", "--config", config.arg()],
        &[("ARIA_PW", None)],
    );
    assert!(succeeds(&output).contains("env:ARIA_PW"));
}

#[test]
fn show_does_not_read_a_keychain_item() {
    let config = Config::base().file(
        "characters/alpha/aria.toml",
        "[login]\nname = \"Aria\"\nsecret = \"keychain:mu/alpha/aria\"\n",
    );
    let output = mu_with(
        &["world", "show", "alpha/aria", "--config", config.arg()],
        &[("MU_KEYCHAIN", None)],
    );
    assert!(succeeds(&output).contains("keychain:mu/alpha/aria"));
}

#[test]
fn each_form_is_a_reference() {
    let config = Config::base()
        .file(
            "characters/alpha/aria.toml",
            "[login]\nname = \"Aria\"\nsecret = \"env:ARIA_PW\"\n",
        )
        .file(
            "characters/alpha/bea.toml",
            "[login]\nname = \"Bea\"\nsecret = \"keychain:mu/alpha/bea\"\n",
        )
        .file(
            "characters/alpha/cyd.toml",
            "[login]\nname = \"Cyd\"\nsecret = \"op://MUSH/cyd/password\"\n",
        );
    succeeds(&config.list());
}

#[test]
fn a_section_in_a_1password_reference() {
    let config = Config::base().file(
        "characters/alpha/aria.toml",
        "[login]\nname = \"Aria\"\nsecret = \"op://MUSH/aria/login/password\"\n",
    );
    assert!(succeeds(&config.show("alpha/aria")).contains("op://MUSH/aria/login/password"));
}

#[test]
fn a_keychain_reference_with_no_account() {
    let config = Config::base().file(
        "characters/alpha/aria.toml",
        "[login]\nname = \"Aria\"\nsecret = \"keychain:mu\"\n",
    );
    fails_naming(
        &config.list(),
        &["characters/alpha/aria.toml", "login.secret"],
    );
}

#[test]
fn a_1password_reference_with_no_field() {
    let config = Config::base().file(
        "characters/alpha/aria.toml",
        "[login]\nname = \"Aria\"\nsecret = \"op://MUSH/aria\"\n",
    );
    fails_naming(
        &config.list(),
        &["characters/alpha/aria.toml", "login.secret"],
    );
}

#[test]
fn show_spells_the_modes_as_the_configuration() {
    for (table, mode) in [
        ("keepalive", "off"),
        ("anti_idle", "idle"),
        ("reconnect", "off"),
    ] {
        let config = Config::base().file(
            "games/alpha.toml",
            &game(&[], &format!("[{table}]\nmode = \"{mode}\"\n")),
        );
        let shown = succeeds(&config.show("alpha/aria"));
        let parsed: toml::Table = shown.parse().unwrap();
        assert_eq!(parsed[table]["mode"].as_str(), Some(mode), "{shown}");
    }
}

// The merge.

#[test]
fn last_layer_wins() {
    let config = Config::base()
        .file("global.toml", "columns = 100\n")
        .file("games/alpha.toml", &game(&[], "columns = 90\n"))
        .file("characters/alpha/aria.toml", "columns = 80\n");
    has_line(&succeeds(&config.show("alpha/aria")), "columns = 80");
}

#[test]
fn global_default_reaches_each_world() {
    let config = Config::base().file("global.toml", "rows = 50\n");
    has_line(&succeeds(&config.show("alpha/aria")), "rows = 50");
}

#[test]
fn table_merges_field_by_field() {
    let config = Config::base()
        .file(
            "games/alpha.toml",
            &game(&[], "[login]\ntemplate = \"co {login} {password}\"\n"),
        )
        .file(
            "characters/alpha/aria.toml",
            "[login]\nname = \"Aria\"\nsecret = \"env:ARIA_PW\"\n",
        );
    let text = succeeds(&config.show("alpha/aria"));
    let login = text
        .split("[login]\n")
        .nth(1)
        .expect("show has the table login")
        .split("\n\n")
        .next()
        .unwrap();
    has_line(login, "template = \"co {login} {password}\"");
    has_line(login, "name = \"Aria\"");
    has_line(login, "secret = \"env:ARIA_PW\"");
}

// The table names.

/// The base directory whose game file also holds `[names]` with the line `line`.
fn with_names(line: &str) -> Config {
    Config::base().file(
        "games/alpha.toml",
        &game(&[], &format!("[names]\n{line}\n")),
    )
}

#[test]
fn a_wrong_names_table() {
    for (field, line) in [
        ("names.commands", "commands = \"page\""),
        ("names.patterns", "patterns = [1]"),
        ("names.words", "words = [\"page\"]"),
    ] {
        fails_naming(&with_names(line).list(), &["games/alpha.toml", field]);
    }
}

#[test]
fn edges_of_a_name_command() {
    let command = |text: &str| with_names(&format!("commands = ['{text}']")).list();
    for text in ["+finger", &"é".repeat(32)] {
        assert_eq!(command(text).status.code(), Some(0), "{text}");
    }
    let long = "é".repeat(33);
    for text in ["", &long, "a b", "a,b", "a=b", "a\"b", "/page", "a\t"] {
        fails_naming(&command(text), &["games/alpha.toml", "names.commands"]);
    }
}

#[test]
fn a_bad_name_pattern() {
    for text in ["^(", "^Bob pages", ""] {
        let config = with_names(&format!("patterns = ['{text}']"));
        fails_naming(&config.list(), &["games/alpha.toml", "names.patterns"]);
    }
}

#[test]
fn edges_of_the_lists_of_names() {
    for (field, item) in [("commands", "'page'"), ("patterns", "'^(Bob)'")] {
        let list = |count| with_names(&format!("{field} = [{}]", vec![item; count].join(", ")));
        for count in [0, 32] {
            assert_eq!(list(count).list().status.code(), Some(0), "{field} {count}");
        }
        let path = format!("names.{field}");
        fails_naming(&list(33).list(), &["games/alpha.toml", &path]);
    }
}

#[test]
fn a_game_with_its_own_name_commands() {
    let text = succeeds(&with_names("commands = [\"page\", \"+finger\"]").show("alpha/aria"));
    let names = lines_under(&text, "names");
    assert_eq!(
        names[0], "commands = [\"page\", \"+finger\"] # games/alpha.toml",
        "{text}"
    );
    assert!(
        names[1].starts_with("patterns = [") && names[1].ends_with("] # built-in tinymux"),
        "{text}"
    );
}

#[test]
fn a_character_with_no_name_commands() {
    let config = Config::base().file("characters/alpha/aria.toml", "[names]\ncommands = []\n");
    let text = succeeds(&config.show("alpha/aria"));
    let line = "commands = [] # characters/alpha/aria.toml";
    assert!(lines_under(&text, "names").contains(&line), "{text}");
}

#[test]
fn the_name_commands_of_each_built_in_type() {
    let tinymux = "commands = [\"p\", \"page\", \"w\", \"whisper\"] # built-in tinymux";
    let evennia = "commands = [\"p\", \"page\", \"w\", \"whisper\"] # built-in evennia";
    let aresmush = "commands = [\"p\", \"page\", \"pm\", \"tell\"] # built-in aresmush";
    let games = [
        ("alpha", "tinymux", tinymux),
        ("beta", "pennmush", tinymux),
        ("gamma", "rhostmush", tinymux),
        ("delta", "evennia", evennia),
        ("epsilon", "aresmush", aresmush),
    ];
    let config = games
        .iter()
        .fold(Config::empty(), |config, (name, kind, _)| {
            with_game(config, name, kind, "aria")
        });
    for (name, _, line) in games {
        let text = succeeds(&config.show(&format!("{name}/aria")));
        assert!(
            lines_under(&text, "names").contains(&line),
            "{name}: {text}"
        );
    }
}

// The table quote.

/// The base directory whose game file also holds `[quote]` with the line `line`.
fn with_quote(line: &str) -> Config {
    Config::base().file(
        "games/alpha.toml",
        &game(&[], &format!("[quote]\n{line}\n")),
    )
}

#[test]
fn the_edges_of_the_prefix() {
    let prefix = |text: &str| with_quote(&format!("prefix = \"{text}\"")).list();
    for text in ["", "@emit ", &"é".repeat(64)] {
        assert_eq!(prefix(text).status.code(), Some(0), "{text}");
    }
    for text in [&"é".repeat(65), "a\\t"] {
        fails_naming(&prefix(text), &["games/alpha.toml", "quote.prefix"]);
    }
}

#[test]
fn the_edges_of_the_numbers() {
    for (field, good, bad) in [
        ("max_bytes", [0, 65_536], [65_537, -1]),
        ("wait_ms", [0, 60_000], [60_001, -1]),
    ] {
        let number = |value: i64| with_quote(&format!("{field} = {value}")).list();
        for value in good {
            assert_eq!(number(value).status.code(), Some(0), "{field} {value}");
        }
        let path = format!("quote.{field}");
        for value in bad {
            fails_naming(&number(value), &["games/alpha.toml", &path]);
        }
    }
}

#[test]
fn the_edges_of_the_header_and_the_footer() {
    for field in ["header", "footer"] {
        let config = |text: &str| with_quote(&format!("{field} = \"{text}\"")).list();
        for text in ["", "--- replay ---", &"é".repeat(256)] {
            assert_eq!(config(text).status.code(), Some(0), "{field} {text}");
        }
        let path = format!("quote.{field}");
        for text in [&"é".repeat(257), "a\\t"] {
            fails_naming(&config(text), &["games/alpha.toml", &path]);
        }
    }
}

#[test]
fn a_field_that_the_table_does_not_have() {
    fails_naming(
        &with_quote("delay = 5").list(),
        &["games/alpha.toml", "quote.delay"],
    );
}

#[test]
fn the_edges_of_an_entry() {
    let entry = |text: &str| with_quote(&format!("escape = {{ {text} }}")).list();
    for text in [
        r#""%" = "\\%""#,
        r#""é" = "e""#,
        r#""x" = "12345678""#,
        r#""x" = "éééééééé""#,
    ] {
        assert_eq!(entry(text).status.code(), Some(0), "{text}");
    }
    for text in [
        r#""ab" = "x""#,
        r#""" = "x""#,
        r#""x" = """#,
        r#""x" = "123456789""#,
        r#""x" = "ééééééééé""#,
        r#""\t" = "x""#,
        r#""x" = "a\tb""#,
    ] {
        fails_naming(&entry(text), &["games/alpha.toml", "quote.escape"]);
    }
}

#[test]
fn the_edges_of_the_table() {
    let table = |count: u32| {
        let entries: Vec<String> = (0..count)
            .map(|place| {
                let key = char::from_u32(0x100 + place).unwrap();
                format!("\"{key}\" = \"x\"")
            })
            .collect();
        with_quote(&format!("escape = {{ {} }}", entries.join(", "))).list()
    };
    for count in [0, 32] {
        assert_eq!(table(count).status.code(), Some(0), "{count}");
    }
    fails_naming(&table(33), &["games/alpha.toml", "quote.escape"]);
}

#[test]
fn a_bad_exclude_pattern() {
    for text in ["^(", ""] {
        let config = with_quote(&format!("exclude = ['{text}']"));
        fails_naming(&config.list(), &["games/alpha.toml", "quote.exclude"]);
    }
}

#[test]
fn the_edges_of_the_list() {
    let list = |count| with_quote(&format!("exclude = [{}]", vec!["'^OOC'"; count].join(", ")));
    for count in [0, 32] {
        assert_eq!(list(count).list().status.code(), Some(0), "{count}");
    }
    fails_naming(&list(33).list(), &["games/alpha.toml", "quote.exclude"]);
}

#[test]
fn a_game_with_its_own_escape() {
    let text = succeeds(&with_quote(r#"escape = { "%" = "%%" }"#).show("alpha/aria"));
    let quote = lines_under(&text, "quote");
    for line in [
        "prefix = \"@emit \" # built-in tinymux",
        "escape = { \"%\" = \"%%\" } # games/alpha.toml",
        "max_bytes = 3000 # built-in tinymux",
    ] {
        assert!(quote.contains(&line), "{line}: {text}");
    }
}

#[test]
fn a_character_turns_the_groups_off() {
    let config = Config::base().file(
        "characters/alpha/aria.toml",
        "[quote]\nmax_bytes = 0\nprefix = \"\"\n",
    );
    let text = succeeds(&config.show("alpha/aria"));
    let quote = lines_under(&text, "quote");
    for line in [
        "prefix = \"\" # characters/alpha/aria.toml",
        "max_bytes = 0 # characters/alpha/aria.toml",
    ] {
        assert!(quote.contains(&line), "{line}: {text}");
    }
}

#[test]
fn a_character_turns_the_header_of_its_game_off() {
    let config = with_quote("header = \"replay starts\"\nfooter = \"replay ends\"")
        .file("characters/alpha/aria.toml", "[quote]\nheader = \"\"\n");
    let text = succeeds(&config.show("alpha/aria"));
    let quote = lines_under(&text, "quote");
    for line in [
        "header = \"\" # characters/alpha/aria.toml",
        "footer = \"replay ends\" # games/alpha.toml",
    ] {
        assert!(quote.contains(&line), "{line}: {text}");
    }
}

#[test]
fn the_default_header_and_footer() {
    let text = succeeds(&Config::base().show("alpha/aria"));
    let quote = lines_under(&text, "quote");
    for line in ["header = \"\" # default", "footer = \"\" # default"] {
        assert!(quote.contains(&line), "{line}: {text}");
    }
}

#[test]
fn the_defaults_of_quote() {
    let config = Config::base()
        .file("types/plain.toml", "columns = 90\n")
        .file(
            "games/alpha.toml",
            &game(&["extends"], "extends = \"plain\"\n"),
        );
    let text = succeeds(&config.show("alpha/aria"));
    let quote = lines_under(&text, "quote");
    for line in [
        "prefix = \"\" # default",
        "max_bytes = 0 # default",
        "wait_ms = 1000 # default",
    ] {
        assert!(quote.contains(&line), "{line}: {text}");
    }
}

/// The table `quote.escape` in the output `text` of `show`.
fn escape_of(text: &str) -> toml::Table {
    let table: toml::Table = text.parse().expect("show prints TOML");
    table["quote"]["escape"].as_table().unwrap().clone()
}

#[test]
fn the_values_of_tinymux() {
    let text = succeeds(&Config::base().show("alpha/aria"));
    let quote = lines_under(&text, "quote");
    for line in [
        "prefix = \"@emit \" # built-in tinymux",
        "max_bytes = 3000 # built-in tinymux",
    ] {
        assert!(quote.contains(&line), "{line}: {text}");
    }
    let escape = escape_of(&text);
    assert_eq!(escape.len(), 12, "{text}");
    assert_eq!(escape["%"].as_str(), Some("\\%"), "{text}");
}

#[test]
fn the_family_of_tinymux() {
    let config = with_game(Config::empty(), "beta", "pennmush", "bryn");
    let config = with_game(config, "gamma", "rhostmush", "gil");
    for name in ["beta/bryn", "gamma/gil"] {
        let text = succeeds(&config.show(name));
        let line = "prefix = \"@emit \" # built-in tinymux";
        assert!(
            lines_under(&text, "quote").contains(&line),
            "{name}: {text}"
        );
    }
}

#[test]
fn a_type_with_no_quote_value() {
    let config = with_game(Config::empty(), "alpha", "aresmush", "aria");
    let config = with_game(config, "beta", "evennia", "bryn");
    for name in ["alpha/aria", "beta/bryn"] {
        let text = succeeds(&config.show(name));
        let quote = lines_under(&text, "quote");
        for line in ["prefix = \"\" # default", "max_bytes = 0 # default"] {
            assert!(quote.contains(&line), "{name} {line}: {text}");
        }
    }
}

// The table ic.

/// The base directory whose game file also holds `[ic]` with the line `line`.
fn with_ic(line: &str) -> Config {
    Config::base().file("games/alpha.toml", &game(&[], &format!("[ic]\n{line}\n")))
}

#[test]
fn the_edges_of_the_ic_times() {
    for field in ["answer_ms", "login_ms"] {
        let time = |value: i64| with_ic(&format!("{field} = {value}")).list();
        for value in [0, 10_000] {
            assert_eq!(time(value).status.code(), Some(0), "{field} {value}");
        }
        let path = format!("ic.{field}");
        for value in [10_001, -1] {
            fails_naming(&time(value), &["games/alpha.toml", &path]);
        }
    }
}

#[test]
fn the_default_ic_times() {
    let config = Config::base().file("global.toml", "[ic]\nlogin_ms = 500\n");
    let text = succeeds(&config.show("alpha/aria"));
    let ic = lines_under(&text, "ic");
    for line in ["answer_ms = 1000 # default", "login_ms = 500 # global.toml"] {
        assert!(ic.contains(&line), "{line}: {text}");
    }
}

#[test]
fn a_field_that_ic_does_not_have() {
    fails_naming(
        &with_ic("window = 5").list(),
        &["games/alpha.toml", "ic.window"],
    );
}

#[test]
fn the_edges_of_a_scene_command() {
    let command = |text: &str| with_ic(&format!("commands = ['{text}']")).list();
    for text in ["\"", "scene/emit", &"é".repeat(32)] {
        assert_eq!(command(text).status.code(), Some(0), "{text}");
    }
    for text in ["", &"é".repeat(33), "a b", "a\t"] {
        fails_naming(&command(text), &["games/alpha.toml", "ic.commands"]);
    }
}

#[test]
fn the_edges_of_the_scene_commands() {
    let list = |count| with_ic(&format!("commands = [{}]", vec!["'say'"; count].join(", ")));
    for count in [0, 32] {
        assert_eq!(list(count).list().status.code(), Some(0), "{count}");
    }
    fails_naming(&list(33).list(), &["games/alpha.toml", "ic.commands"]);
}

/// The base directory whose game `alpha` extends the user type `mine`, which extends no type, with
/// the lists `mine` and `alpha` of scene commands.
fn with_scene_commands(mine: &str, alpha: &str) -> Config {
    let ic = |list: &str| format!("[ic]\ncommands = {list}\n");
    Config::base().file("types/mine.toml", &ic(mine)).file(
        "games/alpha.toml",
        &game(&["extends"], &format!("extends = \"mine\"\n{}", ic(alpha))),
    )
}

#[test]
fn a_game_adds_a_scene_command() {
    let config = with_scene_commands(r#"[":", "say"]"#, r#"["+spose", "SAY"]"#);
    let text = succeeds(&config.show("alpha/aria"));
    let line = r#"commands = [":", "say", "+spose"] # types/mine.toml, games/alpha.toml"#;
    assert!(lines_under(&text, "ic").contains(&line), "{text}");
}

#[test]
fn an_empty_list_removes_no_scene_command() {
    let config = with_scene_commands(r#"[":"]"#, "[]")
        .file("characters/alpha/aria.toml", "[ic]\ncommands = []\n");
    let text = succeeds(&config.show("alpha/aria"));
    let line = r#"commands = [":"] # types/mine.toml"#;
    assert!(lines_under(&text, "ic").contains(&line), "{text}");
}

#[test]
fn no_layer_sets_a_scene_command() {
    let config = Config::base()
        .file("types/plain.toml", "columns = 90\n")
        .file(
            "games/alpha.toml",
            &game(&["extends"], "extends = \"plain\"\n"),
        );
    let text = succeeds(&config.show("alpha/aria"));
    let line = "commands = [] # default";
    assert!(lines_under(&text, "ic").contains(&line), "{text}");
}

#[test]
fn the_scene_commands_of_each_built_in_type() {
    let tinymux = [
        "\"", ":", ";", "\\", "say", "pose", "emit", "@emit", "@nemit", "@fsay", "@fpose",
        "@femit", "@oemit",
    ];
    let mut pennmush = tinymux.to_vec();
    pennmush.extend(["semipose", "@nsemit", "@remit", "@lemit"]);
    for (type_, commands) in [
        ("tinymux", tinymux.to_vec()),
        ("pennmush", pennmush),
        ("rhostmush", tinymux.to_vec()),
        (
            "evennia",
            vec!["\"", "'", ":", "say", "pose", "emote", "emit", "@emit"],
        ),
        (
            "aresmush",
            vec![
                "\"",
                ":",
                ";",
                "\\",
                "'",
                ">",
                "say",
                "pose",
                "emit",
                "ooc",
                "scene/emit",
            ],
        ),
    ] {
        let config = with_game(Config::empty(), "alpha", type_, "aria");
        let text = succeeds(&config.show("alpha/aria"));
        let table: toml::Table = text.parse().expect("show prints TOML");
        let expected: Vec<toml::Value> = commands.into_iter().map(Into::into).collect();
        assert_eq!(
            table["ic"]["commands"],
            toml::Value::Array(expected),
            "{type_}"
        );
    }
}

// The line break of a type.

/// The base directory with the game `game` on the type `type_`, and its character `character`.
fn with_game(config: Config, game_name: &str, type_: &str, character: &str) -> Config {
    config
        .file(
            &format!("games/{game_name}.toml"),
            &game(&["extends"], &format!("extends = \"{type_}\"\n")),
        )
        .file(&format!("characters/{game_name}/{character}.toml"), "")
}

#[test]
fn line_break_of_each_built_in_type() {
    let config = with_game(Config::base(), "beta", "aresmush", "bryn");
    let config = with_game(config, "gamma", "evennia", "gil");
    for (name, line) in [
        ("alpha/aria", "line_break = \"%r\""),
        ("beta/bryn", "line_break = \"%r\""),
        ("gamma/gil", "line_break = \"|/\""),
    ] {
        has_line(&succeeds(&config.show(name)), line);
    }
}

#[test]
fn game_overrides_the_line_break_of_its_type() {
    let config = Config::base().file("games/alpha.toml", &game(&[], "line_break = \"%R\"\n"));
    has_line(&succeeds(&config.show("alpha/aria")), "line_break = \"%R\"");
}

#[test]
fn a_quit_pattern_that_does_not_compile() {
    let config = Config::base().file("games/alpha.toml", &game(&[], "quit_pattern = \"(\"\n"));
    fails_naming(&config.list(), &["games/alpha.toml", "quit_pattern"]);
}

#[test]
fn a_character_replaces_the_quit_pattern() {
    let config = Config::base().file(
        "characters/alpha/aria.toml",
        "quit_pattern = \"^(QUIT|LOGOUT)$\"\n",
    );
    has_line_from(
        &succeeds(&config.show("alpha/aria")),
        "quit_pattern = \"^(QUIT|LOGOUT)$\"",
        "characters/alpha/aria.toml",
    );
}

#[test]
fn an_empty_quit_pattern() {
    let config = Config::base().file("games/alpha.toml", &game(&[], "quit_pattern = \"\"\n"));
    let text = succeeds(&config.show("alpha/aria"));
    assert!(!text.contains("quit_pattern"), "{text}");
}

#[test]
fn a_world_with_no_quit_pattern() {
    let config = with_game(
        Config::base().file("types/plain.toml", ""),
        "beta",
        "plain",
        "bryn",
    );
    let text = succeeds(&config.show("beta/bryn"));
    assert!(!text.contains("quit_pattern"), "{text}");
}

#[test]
fn the_quit_pattern_of_each_built_in_type() {
    let games = [
        ("alpha", "tinymux", "built-in tinymux"),
        ("beta", "pennmush", "built-in tinymux"),
        ("gamma", "rhostmush", "built-in tinymux"),
        ("delta", "evennia", "built-in evennia"),
        ("epsilon", "aresmush", "built-in aresmush"),
    ];
    let config = games
        .iter()
        .fold(Config::empty(), |config, (name, kind, _)| {
            with_game(config, name, kind, "aria")
        });
    for (name, _, origin) in games {
        let text = succeeds(&config.show(&format!("{name}/aria")));
        has_line_from(&text, "quit_pattern = \"(?i)^quit$\"", origin);
    }
}

#[test]
fn built_in_type_that_extends_another() {
    let config = with_game(Config::base(), "beta", "pennmush", "bryn");
    let config = with_game(config, "gamma", "rhostmush", "gil");
    for name in ["beta/bryn", "gamma/gil"] {
        let text = succeeds(&config.show(name));
        has_line(&text, "charset = \"utf-8\"");
        has_line(&text, "line_break = \"%r\"");
    }
}

#[test]
fn character_set_of_the_tinymux_family() {
    let config = with_game(Config::base(), "beta", "pennmush", "bryn");
    let config = with_game(config, "gamma", "rhostmush", "gil");
    for name in ["alpha/aria", "beta/bryn", "gamma/gil"] {
        let text = succeeds(&config.show(name));
        has_line_from(&text, "charset = \"utf-8\"", "built-in tinymux");
    }
}

#[test]
fn game_overrides_the_charset_of_its_type() {
    let config = Config::base().file("games/alpha.toml", &game(&[], "charset = \"iso-8859-1\"\n"));
    let text = succeeds(&config.show("alpha/aria"));
    has_line_from(&text, "charset = \"iso-8859-1\"", "games/alpha.toml");
}

// extends.

#[test]
fn user_type_extends_built_in_type() {
    let config = Config::base()
        .file("types/rp.toml", "extends = \"tinymux\"\ncolumns = 78\n")
        .file(
            "games/alpha.toml",
            &game(&["extends"], "extends = \"rp\"\n"),
        );
    let text = succeeds(&config.show("alpha/aria"));
    has_line_from(&text, "charset = \"utf-8\"", "built-in tinymux");
    has_line(&text, "columns = 78");
}

#[test]
fn unknown_type() {
    let unused = Config::base().file("types/rp.toml", "extends = \"nosuch\"\n");
    fails_naming(&unused.list(), &["types/rp.toml", "nosuch"]);
    let in_game = Config::base().file(
        "games/alpha.toml",
        &game(&["extends"], "extends = \"nosuch\"\n"),
    );
    fails_naming(&in_game.list(), &["games/alpha.toml", "nosuch"]);
}

#[test]
fn game_with_no_type() {
    let config = Config::base().file("games/alpha.toml", &game(&["extends"], ""));
    fails_naming(&config.list(), &["games/alpha.toml", "extends"]);
}

#[test]
fn loop_of_types() {
    let config = Config::base()
        .file("types/a.toml", "extends = \"b\"\n")
        .file("types/b.toml", "extends = \"a\"\n");
    fails_naming(&config.list(), &["types/a.toml", "types/b.toml"]);
}

#[test]
fn type_that_extends_itself() {
    let config = Config::base()
        .file("types/a.toml", "extends = \"a\"\n")
        .file("games/alpha.toml", &game(&["extends"], "extends = \"a\"\n"));
    fails_naming(&config.list(), &["types/a.toml"]);
}

#[test]
fn character_that_names_a_parent() {
    let config = Config::base().file("characters/alpha/aria.toml", "extends = \"beta\"\n");
    fails_naming(&config.list(), &["characters/alpha/aria.toml", "extends"]);
}

// A world has a place to connect.

#[test]
fn world_with_no_host_or_port() {
    let cases = [
        (
            "host",
            Config::base().file("games/alpha.toml", &game(&["host"], "")),
        ),
        (
            "host",
            Config::base().file("characters/alpha/aria.toml", "host = \"\"\n"),
        ),
        (
            "port",
            Config::base().file("games/alpha.toml", &game(&["port"], "")),
        ),
    ];
    for (field, config) in cases {
        fails_naming(&config.list(), &["alpha/aria", field]);
    }
}

#[test]
fn login_name_with_no_secret() {
    let config = Config::base().file("characters/alpha/aria.toml", "[login]\nname = \"Aria\"\n");
    fails_naming(&config.list(), &["alpha/aria", "login.secret"]);
}

#[test]
fn login_secret_with_no_name() {
    let config = Config::base().file(
        "characters/alpha/aria.toml",
        "[login]\nsecret = \"env:ARIA_PW\"\n",
    );
    fails_naming(&config.list(), &["alpha/aria", "login.name"]);
}

#[test]
fn a_keepalive_command_is_an_error() {
    let config = Config::base().file(
        "games/alpha.toml",
        &game(&[], "[keepalive]\ncommand = \"IDLE\"\n"),
    );
    fails_naming(&config.list(), &["games/alpha.toml", "keepalive.command"]);
}

#[test]
fn an_empty_anti_idle_command() {
    let config = Config::base().file(
        "games/alpha.toml",
        &game(&[], "[anti_idle]\ncommand = \"\"\n"),
    );
    fails_naming(&config.list(), &["games/alpha.toml", "anti_idle.command"]);
}

#[test]
fn the_anti_idle_command_of_each_built_in_type() {
    let games = [
        ("alpha", "tinymux", "command = \"@@\" # built-in tinymux"),
        ("beta", "pennmush", "command = \"@@\" # built-in tinymux"),
        ("gamma", "rhostmush", "command = \"@@\" # built-in tinymux"),
        ("delta", "evennia", "command = \"idle\" # built-in evennia"),
        (
            "epsilon",
            "aresmush",
            "command = \"keepalive\" # built-in aresmush",
        ),
    ];
    let config = games
        .iter()
        .fold(Config::empty(), |config, (name, kind, _)| {
            let text = format!("extends = \"{kind}\"\nhost = \"mux.example.org\"\nport = 4201\n");
            config
                .file(&format!("games/{name}.toml"), &text)
                .file(&format!("characters/{name}/aria.toml"), "")
        });
    for (name, _, line) in games {
        let text = succeeds(&config.show(&format!("{name}/aria")));
        assert!(
            lines_under(&text, "anti_idle").contains(&line),
            "{name}: {text}"
        );
    }
}

#[test]
fn a_character_overrides_the_anti_idle_command() {
    let config = Config::base().file(
        "characters/alpha/aria.toml",
        "[anti_idle]\ncommand = \"IDLE\"\n",
    );
    let text = succeeds(&config.show("alpha/aria"));
    let line = "command = \"IDLE\" # characters/alpha/aria.toml";
    assert!(lines_under(&text, "anti_idle").contains(&line), "{text}");
}

#[test]
fn anti_idle_with_no_command() {
    let config = Config::base().file("types/plain.toml", "").file(
        "games/alpha.toml",
        &game(
            &["extends"],
            "extends = \"plain\"\n[anti_idle]\nmode = \"idle\"\n",
        ),
    );
    fails_naming(&config.list(), &["alpha/aria", "anti_idle.command"]);
}

#[test]
fn anti_idle_with_the_command_of_the_type() {
    let config = Config::base()
        .file(
            "games/alpha.toml",
            &game(&["extends"], "extends = \"aresmush\"\n"),
        )
        .file(
            "characters/alpha/aria.toml",
            "[anti_idle]\nmode = \"idle\"\n",
        );
    let text = succeeds(&config.show("alpha/aria"));
    let anti_idle = lines_under(&text, "anti_idle");
    for start in ["mode = \"idle\" ", "command = \"keepalive\" "] {
        assert!(
            anti_idle.iter().any(|line| line.starts_with(start)),
            "{start}: {text}"
        );
    }
}

#[test]
fn images_are_off_by_default() {
    let text = succeeds(&Config::base().show("alpha/aria"));
    let line = "mode = \"off\" # default";
    assert!(lines_under(&text, "images").contains(&line), "{text}");
}

#[test]
fn images_come_from_the_global_layer() {
    let config = Config::base()
        .file("global.toml", "[images]\nmode = \"fetch\"\n")
        .file("games/beta.toml", &game(&[], ""))
        .file("characters/beta/bryn.toml", "[images]\nmode = \"off\"\n");
    for (world, line) in [
        ("alpha/aria", "mode = \"fetch\" # global.toml"),
        ("beta/bryn", "mode = \"off\" # characters/beta/bryn.toml"),
    ] {
        let text = succeeds(&config.show(world));
        assert!(
            lines_under(&text, "images").contains(&line),
            "{world}: {text}"
        );
    }
}

#[test]
fn a_bad_images_mode_names_the_field() {
    let config = Config::base().file("games/alpha.toml", &game(&[], "[images]\nmode = \"on\"\n"));
    fails_naming(
        &config.show("alpha/aria"),
        &["games/alpha.toml", "images.mode"],
    );
}

#[test]
fn world_that_logs_in_by_hand() {
    let text = succeeds(&Config::base().show("alpha/aria"));
    assert!(!text.contains("[login]"), "{text}");
}

// Show.

#[test]
fn sources_of_fields() {
    let text = succeeds(&Config::base().show("alpha/aria"));
    text.parse::<toml::Table>().expect("show prints TOML");
    for (field, source) in [
        ("host = ", "# games/alpha.toml"),
        ("charset = ", "# built-in tinymux"),
        ("rows = ", "# default"),
    ] {
        let line = text
            .lines()
            .find(|line| line.starts_with(field))
            .unwrap_or_else(|| panic!("show has {field}: {text}"));
        assert!(line.ends_with(source), "{line}");
    }
}

/// The lines of `text` that are not blank, under the header `[table]`, or before the first
/// header for `""`.
fn lines_under<'a>(text: &'a str, table: &str) -> Vec<&'a str> {
    let header = format!("[{table}]");
    let mut current = "";
    text.lines()
        .filter(|line| !line.is_empty())
        .filter(|line| {
            if line.starts_with('[') {
                current = line;
                return false;
            }
            current == header || (table.is_empty() && current.is_empty())
        })
        .collect()
}

#[test]
fn connection_defaults() {
    let text = succeeds(&Config::base().show("alpha/aria"));
    for (table, line) in [
        ("", "autoconnect = false # default"),
        ("keepalive", "mode = \"idle\" # default"),
        ("keepalive", "seconds = 60 # default"),
        ("anti_idle", "mode = \"off\" # default"),
        ("anti_idle", "seconds = 600 # default"),
        ("reconnect", "mode = \"backoff\" # default"),
        ("reconnect", "initial = 1 # default"),
        ("reconnect", "max = 60 # default"),
        ("reconnect", "attempts = 30 # default"),
        ("reconnect", "secret_factor = 4 # default"),
        ("reconnect", "secret_max = 600 # default"),
    ] {
        assert!(
            lines_under(&text, table).contains(&line),
            "[{table}] has {line}: {text}"
        );
    }
}

#[test]
fn the_default_of_match_kib() {
    let text = succeeds(&Config::base().show("alpha/aria"));
    assert!(
        lines_under(&text, "").contains(&"match_kib = 8 # default"),
        "{text}"
    );
}

#[test]
fn a_character_sets_match_kib() {
    let config = Config::base()
        .file("global.toml", "match_kib = 16\n")
        .file("characters/alpha/aria.toml", "match_kib = 24\n");
    let text = succeeds(&config.show("alpha/aria"));
    assert!(
        lines_under(&text, "").contains(&"match_kib = 24 # characters/alpha/aria.toml"),
        "{text}"
    );
}

#[test]
fn the_edges_of_match_kib() {
    for value in [8, 32] {
        let config = Config::base().file("games/alpha.toml", &game_with("match_kib", value));
        assert_eq!(config.list().status.code(), Some(0), "match_kib = {value}");
    }
    for value in [7, 33] {
        let config = Config::base().file("games/alpha.toml", &game_with("match_kib", value));
        fails_naming(&config.list(), &["games/alpha.toml", "match_kib"]);
    }
}

#[test]
fn unknown_world() {
    for name in ["alpha/nobody", "Alpha/x"] {
        fails_naming(&Config::base().show(name), &[name]);
    }
}

// Rules and scripts.

#[test]
fn entries_from_each_layer() {
    let config = Config::base()
        .file("global.toml", &format!("{NO_DEFAULTS}[rules.hl-page]\n"))
        .file("games/alpha.toml", &game(&[], "[rules.hl-ooc]\n"))
        .file("characters/alpha/aria.toml", "[rules.hl-aria]\n");
    let text = succeeds(&config.show("alpha/aria"));
    assert_eq!(names(&text, "rules"), ["hl-aria", "hl-ooc", "hl-page"]);
}

#[test]
fn show_lists_the_rules_in_the_order_of_the_check() {
    let config = Config::base()
        .file(
            "global.toml",
            &format!("{NO_DEFAULTS}[rules.zed]\n[rules.bob]\n"),
        )
        .file("games/alpha.toml", &game(&[], "[rules.ooc]\n"))
        .file("characters/alpha/aria.toml", "[rules.aria]\n");
    let text = succeeds(&config.show("alpha/aria"));
    assert_eq!(names(&text, "rules"), ["aria", "ooc", "zed", "bob"]);
    let lines: Vec<&str> = text.lines().collect();
    for (rule, source) in [
        ("[rules.aria]", "# characters/alpha/aria.toml"),
        ("[rules.ooc]", "# games/alpha.toml"),
        ("[rules.zed]", "# global.toml"),
        ("[rules.bob]", "# global.toml"),
    ] {
        assert!(
            lines.windows(2).any(|pair| pair == [source, rule]),
            "{text}"
        );
    }
}

#[test]
fn layer_disables_an_inherited_rule() {
    let config = Config::base()
        .file(
            "global.toml",
            &format!("{NO_DEFAULTS}[rules.hl-page]\n[rules.hl-ooc]\n"),
        )
        .file(
            "characters/alpha/aria.toml",
            "disable.rules = [\"hl-ooc\"]\n",
        );
    let text = succeeds(&config.show("alpha/aria"));
    assert_eq!(names(&text, "rules"), ["hl-page"]);
}

#[test]
fn layer_replaces_an_inherited_rule() {
    let config = Config::base()
        .file(
            "global.toml",
            &format!("{NO_DEFAULTS}[rules.hl-page]\npattern = \"pages\"\n[rules.hl-ooc]\n"),
        )
        .file(
            "games/alpha.toml",
            &game(&[], "[rules.hl-page]\npattern = \"pages you\"\n"),
        );
    let text = succeeds(&config.show("alpha/aria"));
    assert_eq!(names(&text, "rules"), ["hl-page", "hl-ooc"]);
    has_line(&text, "pattern = \"pages you\"");
    assert!(
        !text.lines().any(|line| line == "pattern = \"pages\""),
        "{text}"
    );
}

#[test]
fn entry_with_no_id() {
    let config = Config::base().file(
        "games/alpha.toml",
        &game(&[], "[rules]\npattern = \"hunter2\"\n"),
    );
    let output = config.list();
    fails_naming(&output, &["games/alpha.toml", "rules.pattern"]);
    assert!(!stderr(&output).contains("hunter2"), "{}", stderr(&output));
}

#[test]
fn a_field_id_in_a_rule() {
    let config = game_rule("pattern = \"x\"\nstream = \"chat\"\nid = \"chan\"");
    fails_naming(&config.list(), &["games/alpha.toml", "rules.chan.id"]);
}

#[test]
fn an_array_of_rules() {
    let config = Config::base().file("games/alpha.toml", &game(&[], "[[rules]]\nid = \"chan\"\n"));
    fails_naming(&config.list(), &["games/alpha.toml", "rules: "]);
}

#[test]
fn disable_with_no_target() {
    for list in ["disable.rules", "disable.scripts"] {
        let aria = "characters/alpha/aria.toml";
        let config = Config::base().file(aria, &format!("{list} = [\"nosuch\"]\n"));
        fails_naming(&config.list(), &[aria, list, "nosuch"]);
    }
}

#[test]
fn a_disable_of_the_rule_keeps_the_script() {
    let config = Config::base()
        .file("global.toml", &format!("{NO_DEFAULTS}[rules.greet]\n"))
        .file("scripts/global/greet.lua", "")
        .file(
            "characters/alpha/aria.toml",
            "disable.rules = [\"greet\"]\n",
        );
    let text = succeeds(&config.show("alpha/aria"));
    assert_eq!(names(&text, "rules"), [] as [&str; 0]);
    assert!(
        names(&text, "scripts").contains(&"greet".to_owned()),
        "{text}"
    );
}

#[test]
fn an_id_of_the_other_kind() {
    let aria = "characters/alpha/aria.toml";
    let config = Config::base()
        .file("global.toml", "[rules.page]\n")
        .file(aria, "disable.scripts = [\"page\"]\n");
    fails_naming(&config.list(), &[aria, "disable.scripts", "page"]);
}

#[test]
fn a_wrong_disable_table() {
    for (text, field) in [
        ("disable = [\"page\"]\n", "disable"),
        ("disable = []\n", "disable"),
        ("disable = [[\"a\"], [\"b\"]]\n", "disable"),
        ("disable.rules = \"page\"\n", "disable.rules"),
        ("disable.macros = [\"page\"]\n", "disable.macros"),
    ] {
        let config = Config::base().file("games/alpha.toml", &game(&[], text));
        fails_naming(&config.list(), &["games/alpha.toml", field]);
    }
}

/// The base directory with `text` as its global file, and the game `alpha` on the type `parent`.
fn global_on(text: &str, parent: &str, extra: &str) -> Config {
    Config::base().file("global.toml", text).file(
        "games/alpha.toml",
        &game(&["extends"], &format!("extends = \"{parent}\"\n{extra}")),
    )
}

#[test]
fn a_world_without_the_disabled_script() {
    let config =
        global_on("disable.scripts = [\"mux-page\"]\n", "rp", "").file("types/rp.toml", "");
    assert!(succeeds(&config.list()).contains("alpha/aria"));
}

#[test]
fn a_global_disable_that_no_built_in_type_holds() {
    let config = global_on("disable.scripts = [\"mux-pgae\"]\n", "evennia", "");
    fails_naming(
        &config.list(),
        &["global.toml", "disable.scripts", "mux-pgae"],
    );
}

#[test]
fn a_world_that_the_configuration_does_not_hold() {
    fails_naming(
        &Config::base().show("alpha/zed"),
        &["alpha/zed: no configured world has this name"],
    );
}

#[test]
fn a_global_disable_of_the_other_kind() {
    let config = global_on("disable.rules = [\"mux-whisper\"]\n", "evennia", "");
    fails_naming(
        &config.list(),
        &[
            "global.toml",
            "disable.rules",
            "no built-in type has an entry of this kind with the name mux-whisper",
        ],
    );
}

#[test]
fn a_second_disable_of_a_built_in_script() {
    let off = "disable.scripts = [\"mux-page\"]\n";
    fails_naming(
        &global_on(off, "evennia", off).list(),
        &[
            "games/alpha.toml",
            "disable.scripts",
            "mux-page",
            "global.toml",
        ],
    );
}

#[test]
fn name_twice_in_one_layer() {
    let config = Config::base().file(
        "games/alpha.toml",
        &game(&[], "[rules.hl-page]\n[rules.hl-page]\n"),
    );
    fails_naming(&config.list(), &["games/alpha.toml:5:"]);
}

#[test]
fn a_rule_and_a_script_with_the_same_id() {
    let config = Config::base()
        .file(
            "games/alpha.toml",
            &game(&[], &rule("greet", "pattern = 'hi'\nstream = \"chat\"")),
        )
        .file(
            "scripts/games/alpha/greet.lua",
            "mu.on_input(function(line) return line .. '!' end)",
        );
    let input = mu_stdin(
        &["world", "input", "alpha/aria", "--config", config.arg()],
        &[],
        b"hi\n",
    );
    assert_eq!(
        (succeeds(&input), match_lines(&config, &["hi"])),
        ("hi!\n".to_owned(), "chat\thi\n".to_owned())
    );
}

// The script files.

/// The base directory, with the game `alpha` on the user type `rp`, and one script in each
/// layer.
fn a_script_in_each_layer() -> Config {
    Config::base()
        .file("types/rp.toml", "extends = \"tinymux\"\n")
        .file(
            "games/alpha.toml",
            &game(&["extends"], "extends = \"rp\"\n"),
        )
        .file("scripts/global/o.lua", "")
        .file("scripts/types/rp/t.lua", "")
        .file("scripts/games/alpha/g.lua", "")
        .file("scripts/characters/alpha/aria/c.lua", "")
}

#[test]
fn a_scripts_array_in_a_layer_file() {
    let config = Config::base().file("games/alpha.toml", &game(&[], "[[scripts]]\nid = \"a\"\n"));
    fails_naming(&config.list(), &["games/alpha.toml", "scripts"]);
}

#[test]
fn a_game_named_scripts() {
    let config = Config::empty()
        .file("games/scripts.toml", BASE_GAME)
        .file("characters/scripts/aria.toml", "")
        .file("scripts/games/scripts/a.lua", "");
    assert_eq!(succeeds(&config.list()), "scripts/aria\n");
}

#[test]
fn a_script_of_each_layer() {
    let text = succeeds(&a_script_in_each_layer().show("alpha/aria"));
    let mut scripts = names(&text, "scripts");
    scripts.sort();
    assert_eq!(
        scripts,
        ["c", "g", "mux-emit", "mux-page", "mux-whisper", "o", "t"]
    );
}

#[test]
fn the_run_order_and_the_sources() {
    let text = succeeds(&a_script_in_each_layer().show("alpha/aria"));
    assert_eq!(
        names(&text, "scripts"),
        ["c", "g", "o", "t", "mux-emit", "mux-page", "mux-whisper"]
    );
    let entry = text
        .split("\n\n")
        .find(|entry| entry.contains("name = \"g\""))
        .expect("the entry of g");
    assert!(entry.contains("# scripts/games/alpha/g.lua"), "{entry}");
    let table: toml::Table = text.parse().expect("show prints TOML");
    let scripts = table["scripts"].as_array().expect("the scripts");
    assert!(
        scripts.iter().all(|script| script.get("id").is_none()),
        "{text}"
    );
}

#[test]
fn files_that_are_not_lua_files() {
    let mut config = Config::base();
    for name in ["a.lua~", "notes.txt", "notes.toml", ".#a.lua", ".a.lua.swp"] {
        config = config.file(&format!("scripts/global/{name}"), "");
    }
    let text = succeeds(&config.show("alpha/aria"));
    assert_eq!(
        scripts_of(&text),
        ["mux-emit", "mux-page", "mux-whisper"]
            .map(|script| (script.to_owned(), "built-in tinymux".to_owned()))
    );
}

/// Runs `mu world list` for the base files and a link to nothing at `path`.
fn list_with_a_link_to_nothing(path: &str) -> Output {
    let config = Config::base();
    let link = config.path().join(path);
    fs::create_dir_all(link.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(config.path().join("none"), &link).unwrap();
    config.list()
}

#[test]
fn a_link_to_nothing_with_no_lua_name_is_ignored() {
    for path in [
        "scripts/global",
        "scripts/games",
        "scripts/games/alpha",
        "scripts/global/.#a.lua",
    ] {
        let output = list_with_a_link_to_nothing(path);
        assert_eq!(stderr(&output), "", "{path}");
        assert_eq!(succeeds(&output), "alpha/aria\n", "{path}");
    }
}

#[test]
fn a_link_to_nothing_with_a_lua_name_is_an_error() {
    let path = "scripts/global/b.lua";
    fails_naming(&list_with_a_link_to_nothing(path), &[path]);
}

#[test]
fn the_edges_of_an_id() {
    for name in ["10-a_b".to_owned(), "a".repeat(64)] {
        let config = Config::base().file(&format!("scripts/global/{name}.lua"), "");
        succeeds(&config.list());
    }
}

#[test]
fn a_name_that_is_not_an_id() {
    let long = format!("{}.lua", "a".repeat(65));
    for name in ["Social.lua", "a b.lua", "a.LUA", &long] {
        let path = format!("scripts/global/{name}");
        fails_naming(&Config::base().file(&path, "").list(), &[&path]);
    }
}

#[test]
fn a_lua_file_in_no_layer_directory() {
    for path in [
        "scripts/a.lua",
        "scripts/global/lib/a.lua",
        "scripts/games/a.lua",
    ] {
        fails_naming(&Config::base().file(path, "").list(), &[path]);
    }
}

#[test]
fn a_lua_file_of_a_layer_that_does_not_exist() {
    for path in [
        "scripts/games/beta/a.lua",
        "scripts/characters/alpha/bob/a.lua",
    ] {
        fails_naming(&Config::base().file(path, "").list(), &[path]);
    }
}

#[test]
fn a_lua_file_for_a_built_in_type() {
    let path = "scripts/types/tinymux/a.lua";
    fails_naming(&Config::base().file(path, "").list(), &[path]);
}

// Built-in types.

/// The name and the source of each script in the output of `show`. The source is the comment
/// line before the entry.
fn scripts_of(text: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let (mut source, mut entry) = ("", false);
    for line in text.lines() {
        if let Some(comment) = line.strip_prefix("# ") {
            source = comment;
        } else if line == "[[scripts]]" {
            entry = true;
        } else if let (true, Some(name)) = (entry, line.strip_prefix("name = ")) {
            found.push((name.trim_matches('"').to_owned(), source.to_owned()));
            entry = false;
        }
    }
    found
}

/// The names of the scripts that `mu world show` lists for a game that extends `name`.
fn script_names_of_type(name: &str) -> Vec<String> {
    let config = Config::base().file(
        "games/alpha.toml",
        &game(&["extends"], &format!("extends = \"{name}\"\n")),
    );
    names(&succeeds(&config.show("alpha/aria")), "scripts")
}

#[test]
fn the_scripts_of_a_pennmush_world() {
    assert_eq!(
        script_names_of_type("pennmush"),
        ["mux-emit", "mux-page", "mux-whisper"]
    );
}

#[test]
fn the_scripts_of_a_rhostmush_world() {
    assert_eq!(
        script_names_of_type("rhostmush"),
        ["mux-emit", "mux-page", "mux-whisper"]
    );
}

#[test]
fn the_shipped_scripts_of_a_built_in_type() {
    let config = Config::base().file(
        "games/alpha.toml",
        &game(&["extends"], "extends = \"rhostmush\"\n"),
    );
    assert!(!config.path().join("scripts").exists());
    let source = "built-in rhostmush".to_owned();
    assert_eq!(
        scripts_of(&succeeds(&config.show("alpha/aria"))),
        [
            ("mux-emit".to_owned(), source.clone()),
            ("mux-page".to_owned(), source),
            ("mux-whisper".to_owned(), "built-in tinymux".to_owned()),
        ]
    );
}

#[test]
fn global_preference_is_not_hidden_by_a_type() {
    let config = Config::base().file("global.toml", "columns = 100\n");
    has_line(&succeeds(&config.show("alpha/aria")), "columns = 100");
}

#[test]
fn user_type_with_a_built_in_name() {
    let config = Config::base().file("types/tinymux.toml", "columns = 80\n");
    fails_naming(&config.list(), &["types/tinymux.toml", "tinymux"]);
}

// The output of show parses back.

mod parses_back {
    use std::collections::BTreeMap;

    use mu_core::world::{Entry, LayerOrigin, Script};
    use mu_core::{AntiIdle, AntiIdleMode, Login, ResolvedWorld};
    use proptest::prelude::*;

    /// A value of an entry: a string, a nested table, or an array of tables.
    fn value() -> impl Strategy<Value = toml::Value> {
        let leaf = any::<String>().prop_map(toml::Value::from);
        leaf.prop_recursive(2, 12, 3, |inner| {
            let table = prop::collection::btree_map(any::<String>(), inner, 0..3)
                .prop_map(|map| map.into_iter().collect::<toml::Table>());
            prop_oneof![
                table.clone().prop_map(toml::Value::Table),
                prop::collection::vec(table.prop_map(toml::Value::Table), 1..3)
                    .prop_map(toml::Value::Array),
            ]
        })
    }

    /// Rules with unique names in any order, and keys from any string.
    fn rules() -> impl Strategy<Value = Vec<(String, toml::Table)>> {
        let table = prop::collection::btree_map(any::<String>(), value(), 0..4)
            .prop_map(|map| map.into_iter().collect::<toml::Table>());
        prop::collection::btree_map(any::<String>(), table, 0..4)
            .prop_map(|rules| rules.into_iter().collect::<Vec<_>>())
            .prop_shuffle()
    }

    fn entries(rules: Vec<(String, toml::Table)>) -> Vec<Entry> {
        rules
            .into_iter()
            .map(|(name, table)| Entry {
                name,
                table,
                origin: LayerOrigin::File("games/alpha.toml".to_owned()),
            })
            .collect()
    }

    proptest! {
        #[test]
        fn show_output_parses_back(
            host in any::<String>(),
            name in "[^\r\n]*",
            template in "[^\r\n]*\\{password\\}[^\r\n]*",
            command in "[^\r\n]+",
            rules in rules(),
            scripts in prop::collection::vec(any::<String>(), 0..3),
        ) {
            let world = ResolvedWorld {
                host: host.clone(),
                port: 4201,
                login: Some(Login::new(&template, &name, "env:ARIA_PW".parse().unwrap()).unwrap()),
                anti_idle: AntiIdle::new(AntiIdleMode::Off, Some(command.clone()), 600).unwrap(),
                rules: mu_core::rules::Rules::new(entries(rules.clone())).unwrap(),
                scripts: scripts
                    .iter()
                    .map(|script| Script {
                        name: script.clone(),
                        origin: LayerOrigin::File("scripts/global/a.lua".to_owned()),
                        text: Vec::new(),
                    })
                    .collect(),
                sources: BTreeMap::new(),
                ..ResolvedWorld::new("alpha/aria".parse().unwrap())
            };
            let text = mu_cli::world::render(&world).unwrap();
            let parsed: toml::Table = text.parse().map_err(|error| {
                TestCaseError::fail(format!("{error}\n{text}"))
            })?;
            prop_assert_eq!(parsed["host"].as_str(), Some(host.as_str()));
            prop_assert_eq!(parsed["login"]["name"].as_str(), Some(name.as_str()));
            prop_assert_eq!(parsed["login"]["template"].as_str(), Some(template.as_str()));
            prop_assert_eq!(parsed["anti_idle"]["command"].as_str(), Some(command.as_str()));
            let printed: Vec<(String, toml::Table)> = parsed
                .get("rules")
                .and_then(toml::Value::as_table)
                .into_iter()
                .flatten()
                .map(|(rule_name, rule)| (rule_name.clone(), rule.as_table().unwrap().clone()))
                .collect();
            prop_assert_eq!(printed, rules);
            prop_assert_eq!(super::names(&text, "scripts"), scripts);
        }
    }
}

// The checks of a line rule.

/// The game `alpha` with the rule of `rule`, the fields of the rule `chan`.
fn game_rule(fields: &str) -> Config {
    Config::base().file("games/alpha.toml", &game(&[], &rule("chan", fields)))
}

#[test]
fn a_rule_with_a_stream_loads() {
    let config = with_rules_and(
        NO_DEFAULTS,
        &rule("chan", "pattern = '^\\[(\\w+)\\] '\nstream = \"chan-$1\""),
    );
    let text = succeeds(&config.show("alpha/aria"));
    assert_eq!(names(&text, "rules"), ["chan"]);
}

#[test]
fn a_rule_with_only_ic_loads() {
    let config = Config::base().file(
        "global.toml",
        &rule("sep", "pattern = '^-----'\nic = false"),
    );
    let text = succeeds(&config.show("alpha/aria"));
    let table: toml::Table = text.parse().expect("show prints TOML");
    assert_eq!(table["rules"]["sep"]["ic"].as_bool(), Some(false), "{text}");
}

#[test]
fn an_ic_that_is_no_truth_value() {
    let config = game_rule("pattern = '^-----'\nic = \"no\"");
    fails_naming(&config.list(), &["games/alpha.toml", "chan", "ic"]);
}

#[test]
fn a_rule_with_ic_changes_no_stream() {
    let rules = [rule("sep", "pattern = '^-----'\nic = false")];
    assert_eq!(fields(&rules, &["-----"]), ["main"]);
}

#[test]
fn an_ic_on_a_capture() {
    let config = game_rule("pattern = '^Player Name'\nuntil = 'connected\\.$'\nic = false");
    fails_naming(
        &config.list(),
        &["games/alpha.toml", "rules.chan.ic", "until"],
    );
}

#[test]
fn a_rule_with_an_unknown_field() {
    let config = game_rule("pattern = \"x\"\nstream = \"chat\"\ncolour = \"red\"");
    fails_naming(&config.list(), &["games/alpha.toml", "chan", "colour"]);
}

#[test]
fn a_name_with_a_dot() {
    let config = |name: &str| with_rules(&rule(name, "pattern = \"hi\"\nstream = \"chat\""));
    fails_naming(
        &config("chan.public").list(),
        &["global.toml", "rules.chan.public"],
    );
    fails_naming(&config("a.b.c").list(), &["global.toml", "rules.a.b.c"]);
    assert_eq!(
        match_lines(&config("\"chan.public\""), &["hi"]),
        "chat\thi\n"
    );
}

#[test]
fn a_list_of_rules_inside_a_rule() {
    for (header, path) in [
        ("[rules.chan.public]", "rules.chan.public"),
        ("[[rules.chan.public]]", "rules.chan.public"),
        (
            "[[rules.chan.public]]\n[rules.chan.public.a]",
            "rules.chan.public.a",
        ),
        // The action is in the second table.
        (
            "[[rules.chan.public]]\nnote = 1\n[[rules.chan.public]]",
            "rules.chan.public",
        ),
    ] {
        let config = with_rules(&format!("{header}\npattern = \"hi\"\nstream = \"chat\"\n"));
        fails_naming(&config.list(), &["global.toml", path, "rule inside a rule"]);
    }
}

#[test]
fn an_action_with_no_pattern() {
    let config = game_rule("stream = \"chat\"");
    fails_naming(&config.list(), &["games/alpha.toml", "chan", "pattern"]);
}

#[test]
fn a_pattern_that_does_not_compile() {
    let config = Config::base().file(
        "characters/alpha/aria.toml",
        &rule("chan", "pattern = \"([\"\nstream = \"chat\""),
    );
    fails_naming(
        &config.list(),
        &["characters/alpha/aria.toml", "chan", "pattern"],
    );
}

#[test]
fn a_fixed_stream_that_is_not_a_name() {
    let config = game_rule("pattern = \"x\"\nstream = [\"chat\", \"1chat\"]");
    fails_naming(&config.list(), &["games/alpha.toml", "chan", "1chat"]);
}

#[test]
fn a_fixed_stream_with_a_space() {
    let config = game_rule("pattern = \"x\"\nstream = \"my chan\"");
    fails_naming(&config.list(), &["games/alpha.toml", "chan", "my chan"]);
}

#[test]
fn an_empty_list_of_streams() {
    let config = game_rule("pattern = \"x\"\nstream = []");
    fails_naming(&config.list(), &["games/alpha.toml", "chan", "stream"]);
}

#[test]
fn too_many_streams() {
    let nine: Vec<String> = (1..=9).map(|n| format!("\"s{n}\"")).collect();
    let config = game_rule(&format!("pattern = \"x\"\nstream = [{}]", nine.join(", ")));
    fails_naming(&config.list(), &["games/alpha.toml", "chan", "stream"]);
}

#[test]
fn lines_out_of_range() {
    let config = game_rule("pattern = \"x\"\nstream = \"who\"\nuntil = \"y\"\nlines = 1001");
    fails_naming(&config.list(), &["games/alpha.toml", "chan", "lines"]);
}

#[test]
fn lines_of_zero() {
    let config = game_rule("pattern = \"x\"\nstream = \"who\"\nuntil = \"y\"\nlines = 0");
    fails_naming(&config.list(), &["games/alpha.toml", "chan", "lines"]);
}

#[test]
fn lines_without_until() {
    let config = game_rule("pattern = \"x\"\nstream = \"who\"\nlines = 5");
    fails_naming(&config.list(), &["games/alpha.toml", "chan", "lines"]);
}

#[test]
fn a_fixed_stream_names_the_notices() {
    let config = game_rule("pattern = \"x\"\nstream = \"notices\"");
    fails_naming(&config.list(), &["games/alpha.toml", "chan", "notices"]);
}

#[test]
fn a_list_of_streams_names_the_notices() {
    let config = game_rule("pattern = \"x\"\nstream = [\"NOTICES\", \"main\"]");
    fails_naming(&config.list(), &["games/alpha.toml", "chan", "NOTICES"]);
}

#[test]
fn a_fixed_stream_names_sent() {
    let config = game_rule("pattern = \"x\"\nstream = [\"main\", \"SENT\"]");
    fails_naming(&config.list(), &["games/alpha.toml", "chan", "SENT"]);
}

#[test]
fn a_fixed_stream_that_starts_with_sent() {
    let config = with_rules(&rule("mail", "pattern = '^MAIL'\nstream = \"sent-mail\""));
    assert_eq!(
        match_lines(&config, &["MAIL: one"]),
        "sent-mail\tMAIL: one\n"
    );
}

#[test]
fn a_stream_name_that_is_a_word() {
    let config = game_rule("pattern = \"x\"\nstream = \"with\"");
    fails_naming(&config.list(), &["games/alpha.toml", "chan", "with"]);
}

#[test]
fn the_length_of_a_name() {
    let config = with_rules(&rule("long", "pattern = '^(\\w+)$'\nstream = \"$1\""));
    let fits = "a".repeat(64);
    let out = match_lines(&config, &[&fits, &"b".repeat(65)]);
    assert_eq!(first_fields(&out), [fits.as_str(), "main"]);
}

#[test]
fn an_overridden_rule_is_still_checked() {
    let config = Config::base()
        .file(
            "global.toml",
            &rule("chan", "pattern = \"([\"\nstream = \"chat\""),
        )
        .file(
            "games/alpha.toml",
            &game(&[], &rule("chan", "pattern = \"x\"\nstream = \"chat\"")),
        );
    fails_naming(&config.list(), &["global.toml", "chan", "pattern"]);
}

// The verb `mu world match`.

/// `mu world match <world> --config <dir>` with `lines` on stdin, each with a line break.
fn matched(config: &Config, name: &str, lines: &[&str]) -> Output {
    let mut input = String::new();
    for line in lines {
        input.push_str(line);
        input.push('\n');
    }
    matched_raw(config, name, input.as_bytes())
}

/// Runs `mu world match <world>` with stdin of exactly `input`.
fn matched_raw(config: &Config, name: &str, input: &[u8]) -> Output {
    mu_stdin(
        &["world", "match", name, "--config", config.arg()],
        &[],
        input,
    )
}

/// The configuration with `global.toml` of `rules`, a list of TOML rule tables.
fn with_rules(rules: &str) -> Config {
    Config::base().file("global.toml", rules)
}

/// The line of `global.toml` that turns off the default rule of channels, so that it adds no
/// stream to a result.
const NO_CHANNEL: &str = "disable.rules = [\"mux-channel\"]\n";

/// The line of `global.toml` that turns off the default rule of pages.
const NO_PAGE: &str = "disable.rules = [\"mux-page\"]\n";

/// The line of `global.toml` that turns off each default rule.
const NO_DEFAULTS: &str = "disable.rules = [\"mux-page\", \"mux-channel\", \"mux-connect\"]\n";

/// [`with_rules`] with the lines `top` first, which are outside each table.
fn with_rules_and(top: &str, rules: &str) -> Config {
    with_rules(&format!("{top}{rules}"))
}

/// The stdout of a match of `lines` for `alpha/aria`.
fn match_lines(config: &Config, lines: &[&str]) -> String {
    succeeds(&matched(config, "alpha/aria", lines))
}

/// The first field of each line of `text`.
fn first_fields(text: &str) -> Vec<&str> {
    text.lines()
        .map(|line| line.split('\t').next().unwrap_or_default())
        .collect()
}

#[test]
fn match_drops_a_carriage_return_as_the_session_does() {
    let config = with_rules(&rule("two", "pattern = \"^two$\"\nstream = \"x\""));
    assert_eq!(match_lines(&config, &["t\rwo"]), "x\ttwo\n");
}

#[test]
fn match_keeps_a_nul_after_a_carriage_return() {
    let config = with_rules(&rule("ab", "pattern = \"^ab$\"\nstream = \"x\""));
    assert_eq!(
        succeeds(&matched_raw(&config, "alpha/aria", b"a\r\0b\n")),
        "main\ta\0b\n"
    );
}

#[test]
fn match_cuts_a_long_line_as_the_session_does() {
    let config = with_rules(&rule("a", "pattern = \"^a\"\nstream = \"x\""));
    let long = "a".repeat(mu_core::framer::MAX_LINE + 3);
    let out = match_lines(&config, &[&long]);
    assert_eq!(first_fields(&out), ["x", "x"]);
}

#[test]
fn match_counts_a_last_line_with_no_line_break() {
    assert_eq!(
        succeeds(&matched_raw(&Config::base(), "alpha/aria", b"hi")),
        "main\thi\n"
    );
}

#[test]
fn match_of_an_empty_stdin() {
    assert_eq!(
        succeeds(&matched_raw(&Config::base(), "alpha/aria", b"")),
        ""
    );
}

#[test]
fn a_rule_with_no_action() {
    let config = with_rules_and(
        NO_PAGE,
        &rule("hl-page", "pattern = \"pages\"\ncolour = \"red\""),
    );
    assert_eq!(
        match_lines(&config, &["Bob pages: hi"]),
        "main\tBob pages: hi\n"
    );
}

#[test]
fn two_rules_match() {
    let config = with_rules_and(
        NO_CHANNEL,
        &format!(
            "{}{}",
            rule("pub", "pattern = '^\\[Public\\]'\nstream = \"public\""),
            rule("chan", "pattern = '^\\['\nstream = \"chat\"")
        ),
    );
    assert_eq!(
        match_lines(&config, &["[Public] hi", "[Help] yo"]),
        "public,chat\t[Public] hi\nchat\t[Help] yo\n"
    );
}

#[test]
fn a_character_rule_and_a_global_rule() {
    let config = with_rules_and(
        NO_CHANNEL,
        &rule("chan", "pattern = '^\\['\nstream = \"chat\""),
    )
    .file(
        "characters/alpha/aria.toml",
        &rule("pub", "pattern = '^\\[Public\\]'\nstream = \"public\""),
    );
    assert_eq!(
        match_lines(&config, &["[Public] hi"]),
        "public,chat\t[Public] hi\n"
    );
}

#[test]
fn no_match() {
    let config = with_rules(&rule("chan", "pattern = '^\\['\nstream = \"chat\""));
    assert_eq!(
        match_lines(&config, &["Bob says, \"hi\""]),
        "main\tBob says, \"hi\"\n"
    );
}

#[test]
fn a_rule_that_names_main() {
    let config = with_rules_and(
        NO_CHANNEL,
        &format!(
            "{}{}",
            rule("mine", "pattern = '^\\[Public\\] Aria'\nstream = \"main\""),
            rule("chan", "pattern = '^\\['\nstream = \"chat\"")
        ),
    );
    assert_eq!(
        match_lines(&config, &["[Public] Aria says hi"]),
        "main,chat\t[Public] Aria says hi\n"
    );
}

/// A rule with `pattern` for each `(name, fields)` of `rules`, in order.
fn rules_on(pattern: &str, rules: &[(&str, &str)]) -> String {
    rules
        .iter()
        .map(|(name, fields)| rule(name, &format!("pattern = '{pattern}'\n{fields}")))
        .collect()
}

#[test]
fn two_rules_name_one_stream() {
    let config = with_rules(&rules_on(
        "hi",
        &[
            ("a", "stream = [\"chat\", \"main\"]"),
            ("b", "stream = [\"main\", \"bob\"]"),
        ],
    ));
    assert_eq!(match_lines(&config, &["hi"]), "chat,main,bob\thi\n");
}

#[test]
fn a_rule_in_each_layer() {
    let rule = |name: &str| rules_on("hi", &[(name, &format!("stream = \"{name}\""))]);
    let config = with_rules(&rule("global"))
        .file(
            "types/two.toml",
            &format!("extends = \"tinymux\"\n{}", rule("two")),
        )
        .file(
            "types/one.toml",
            &format!("extends = \"two\"\n{}", rule("one")),
        )
        .file(
            "games/alpha.toml",
            &game(
                &["extends"],
                &format!("extends = \"one\"\n{}", rule("alpha")),
            ),
        )
        .file("characters/alpha/aria.toml", &rule("aria"));
    assert_eq!(
        match_lines(&config, &["hi"]),
        "aria,alpha,one,two,global\thi\n"
    );
}

#[test]
fn the_order_of_a_file() {
    let config = with_rules(&rules_on(
        "hi",
        &[
            ("zed", "stream = \"zed\""),
            ("bob", "stream = \"bob\""),
            ("mid", "stream = \"mid\""),
        ],
    ));
    assert_eq!(match_lines(&config, &["hi"]), "zed,bob,mid\thi\n");
}

#[test]
fn a_rule_that_replaces_an_inherited_rule() {
    let config = with_rules(&rules_on(
        "hi",
        &[("page", "stream = \"old\""), ("chan", "stream = \"chan\"")],
    ))
    .file(
        "games/alpha.toml",
        &game(
            &[],
            &rules_on(
                "hi",
                &[("ooc", "stream = \"ooc\""), ("page", "stream = \"new\"")],
            ),
        ),
    );
    assert_eq!(match_lines(&config, &["hi"]), "ooc,new,chan\thi\n");
}

// The limit of a line.

/// The rule `a` with the streams `s1` to `s<a>`, and then the rule `b` with the streams `b`.
fn many_streams(a: usize, b: &[&str]) -> Config {
    let first: Vec<String> = (1..=a).map(|number| format!("s{number}")).collect();
    with_rules(&rules_on(
        "hi",
        &[
            ("a", &format!("stream = {first:?}")),
            ("b", &format!("stream = {b:?}")),
        ],
    ))
}

#[test]
fn ten_streams_of_two_rules() {
    let config = many_streams(5, &["s6", "s7", "s8", "s9", "s10"]);
    let output = matched(&config, "alpha/aria", &["hi one", "hi two"]);
    let first_eight = "s1,s2,s3,s4,s5,s6,s7,s8";
    assert_eq!(
        first_fields(&stdout(&output)),
        [first_eight, first_eight],
        "{}",
        stderr(&output)
    );
    let errors = stderr(&output);
    let lines: Vec<&str> = errors.lines().collect();
    assert!(
        lines.len() == 1 && lines[0].contains("rule b") && lines[0].contains("`s9`"),
        "{errors}"
    );
}

#[test]
fn eight_streams_and_a_name_twice() {
    let output = matched(&many_streams(8, &["s1", "s8"]), "alpha/aria", &["hi"]);
    assert_eq!(
        (stdout(&output).as_str(), stderr(&output).as_str()),
        ("s1,s2,s3,s4,s5,s6,s7,s8\thi\n", "")
    );
}

// The end of the check.

#[test]
fn a_stop_of_a_character_rule() {
    let config = with_rules_and(
        NO_PAGE,
        &rule("page", "pattern = ' pages: '\nstream = \"pages\""),
    )
    .file(
        "characters/alpha/aria.toml",
        &rule(
            "bob",
            "pattern = '^Bob pages: '\nstream = \"bob\"\nstop = true",
        ),
    );
    let text = match_lines(&config, &["Bob pages: hi", "Ann pages: hi"]);
    assert_eq!(first_fields(&text), ["bob", "pages"]);
}

#[test]
fn the_rules_before_a_stop() {
    let config = with_rules(&rules_on(
        "hi",
        &[
            ("a", "stream = \"a\""),
            ("b", "stream = \"b\"\nstop = true"),
            ("c", "stream = \"c\""),
        ],
    ));
    assert_eq!(match_lines(&config, &["hi"]), "a,b\thi\n");
}

#[test]
fn a_stop_with_no_stream() {
    let config = with_rules_and(
        NO_CHANNEL,
        &rule("chan", "pattern = '^\\['\nstream = \"chat\""),
    )
    .file(
        "characters/alpha/aria.toml",
        &rule("keep", "pattern = '^\\[Public\\]'\nstop = true"),
    );
    let text = match_lines(&config, &["[Public] hi", "[Help] yo"]);
    assert_eq!(first_fields(&text), ["main", "chat"]);
}

#[test]
fn a_stop_of_false() {
    let config = with_rules(&rules_on(
        "hi",
        &[
            ("a", "stream = \"a\"\nstop = false"),
            ("b", "stream = \"b\""),
        ],
    ));
    assert_eq!(match_lines(&config, &["hi"]), "a,b\thi\n");
}

#[test]
fn a_stop_after_a_bad_name() {
    let config = with_rules(&format!(
        "{}{}",
        rule(
            "chan",
            "pattern = '^\\[([^\\]]+)\\] '\nstream = \"chan-$1\"\nstop = true"
        ),
        rule("all", "pattern = 'hi'\nstream = \"rest\"")
    ));
    assert_eq!(
        match_lines(&config, &["[Role.Play] hi"]),
        "main\t[Role.Play] hi\n"
    );
}

#[test]
fn a_stop_that_is_not_a_boolean() {
    let config = Config::base().file(
        "games/alpha.toml",
        &game(
            &[],
            &rule("bob", "pattern = \"x\"\nstream = \"bob\"\nstop = \"yes\""),
        ),
    );
    fails_naming(&config.list(), &["games/alpha.toml", "rules.bob.stop"]);
}

#[test]
fn a_lookbehind_and_a_named_group() {
    let config = with_rules_and(
        NO_CHANNEL,
        &rule(
            "chan",
            "pattern = '(?<=^\\[)(?<chan>\\w+)(?=\\] )'\nstream = \"chan-$chan\"",
        ),
    );
    assert_eq!(match_lines(&config, &["[Ooc] hi"]), "chan-ooc\t[Ooc] hi\n");
}

#[test]
fn a_back_reference() {
    let config = with_rules(&rule(
        "twice",
        "pattern = '^(\\w+) \\1$'\nstream = \"echo\"",
    ));
    assert_eq!(
        match_lines(&config, &["hey hey", "hey you"]),
        "echo\they hey\nmain\they you\n"
    );
}

#[test]
fn case_counts() {
    let config = with_rules_and(
        NO_CHANNEL,
        &rule("pub", "pattern = '^\\[public\\]'\nstream = \"public\""),
    );
    assert_eq!(
        match_lines(&config, &["[Public] hi"]),
        "main\t[Public] hi\n"
    );
}

#[test]
fn a_colored_line() {
    let config = with_rules_and(
        NO_CHANNEL,
        &rule("pub", "pattern = '^\\[Public\\] hi$'\nstream = \"public\""),
    );
    let line = "\u{1b}[1m[Public]\u{1b}[0m hi";
    assert_eq!(match_lines(&config, &[line]), format!("public\t{line}\n"));
}

#[test]
fn a_fixed_stream_in_upper_case() {
    let config = with_rules_and(
        NO_CHANNEL,
        &rule("chan", "pattern = '^\\['\nstream = \"Chat\""),
    );
    assert_eq!(
        match_lines(&config, &["[Public] hi"]),
        "chat\t[Public] hi\n"
    );
}

#[test]
fn a_space_and_an_underscore_in_a_captured_name() {
    let config = with_rules_and(
        NO_CHANNEL,
        &rule(
            "chan",
            "pattern = '^\\[([^\\]]+)\\] '\nstream = \"chan-$1\"",
        ),
    );
    let output = matched(
        &config,
        "alpha/aria",
        &["[RP Requests] hi", "[RP_request] yo"],
    );
    assert_eq!(
        (succeeds(&output).as_str(), stderr(&output).as_str()),
        (
            "chan-rp__requests\t[RP Requests] hi\nchan-rp_request\t[RP_request] yo\n",
            ""
        )
    );
}

#[test]
fn one_stream_for_each_channel() {
    let config = with_rules_and(
        NO_CHANNEL,
        &rule(
            "chan",
            "pattern = '^\\[([\\w-]+)\\] '\nstream = \"chan-$1\"",
        ),
    );
    assert_eq!(
        match_lines(&config, &["[Public] hi", "[RP-Help] yo"]),
        "chan-public\t[Public] hi\nchan-rp-help\t[RP-Help] yo\n"
    );
}

#[test]
fn a_name_from_a_capture_that_is_not_valid() {
    let config = with_rules(&rule(
        "chan",
        "pattern = '^\\[([^\\]]+)\\] '\nstream = \"chan-$1\"",
    ));
    assert_eq!(
        match_lines(&config, &["[Role.Play] hi"]),
        "main\t[Role.Play] hi\n"
    );
}

#[test]
fn a_bad_name_beside_a_good_name() {
    let config = with_rules(&rule(
        "chan",
        "pattern = '^\\[([^\\]]+)\\] '\nstream = [\"chan-$1\", \"chat\"]",
    ));
    let output = matched(&config, "alpha/aria", &["[Role.Play] hi"]);
    assert_eq!(stdout(&output), "chat\t[Role.Play] hi\n");
    assert!(
        stderr(&output).contains("rule chan") && stderr(&output).contains("chan-role.play"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_bad_name_beside_another_rule() {
    let config = with_rules(&format!(
        "{}{}",
        rule(
            "chan",
            "pattern = '^\\[([^\\]]+)\\] '\nstream = \"chan-$1\""
        ),
        rule("bob", "pattern = 'Bob'\nstream = \"bob\"")
    ));
    let output = matched(&config, "alpha/aria", &["[Role.Play] Bob waves"]);
    assert_eq!(stdout(&output), "bob\t[Role.Play] Bob waves\n");
    assert!(
        stderr(&output).contains("rule chan") && stderr(&output).contains("chan-role.play"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_line_in_two_streams() {
    let config = with_rules_and(
        NO_PAGE,
        &rule(
            "page",
            "pattern = 'pages: '\nstream = [\"pages\", \"main\"]",
        ),
    );
    assert_eq!(
        match_lines(&config, &["Bob pages: hi"]),
        "pages,main\tBob pages: hi\n"
    );
}

#[test]
fn a_who_list() {
    let config = with_rules(&rule(
        "who",
        "pattern = '^Player Name'\nuntil = 'players are connected\\.$'\nstream = \"who\"",
    ));
    let text = match_lines(
        &config,
        &[
            "Player Name  Idle",
            "Aria  3m",
            "2 players are connected.",
            "Bob says, \"hi\"",
        ],
    );
    assert_eq!(first_fields(&text), ["who", "who", "who", "main"]);
}

#[test]
fn a_line_that_starts_and_could_end() {
    let config = with_rules(&rule(
        "who",
        "pattern = '^WHO'\nuntil = 'WHO'\nstream = \"who\"",
    ));
    let text = match_lines(&config, &["WHO list", "Aria", "end of WHO"]);
    assert_eq!(first_fields(&text), ["who", "who", "who"]);
}

#[test]
fn another_rule_during_a_capture() {
    let config = with_rules_and(
        NO_CHANNEL,
        &format!(
            "{}{}",
            rule(
                "who",
                "pattern = '^Player Name'\nuntil = '^End'\nstream = \"who\""
            ),
            rule("chan", "pattern = '^\\['\nstream = \"chat\"")
        ),
    );
    let text = match_lines(
        &config,
        &["Player Name", "[Public] hi", "End", "[Public] yo"],
    );
    assert_eq!(first_fields(&text), ["who", "who,chat", "who", "chat"]);
}

/// The first field of each line of stdout of a match of `lines`, with `rules` in the global file.
fn fields(rules: &[String], lines: &[&str]) -> Vec<String> {
    fields_with("", rules, lines)
}

/// [`fields`] with the lines `top` of `global.toml` before the rules.
fn fields_with(top: &str, rules: &[String], lines: &[&str]) -> Vec<String> {
    let text = match_lines(&with_rules_and(top, &rules.concat()), lines);
    first_fields(&text).into_iter().map(str::to_owned).collect()
}

/// The rule `who`, which captures from `WHO` to `End`, with the fields `extra`.
fn who_rule(extra: &str) -> String {
    rule("who", &format!("pattern = '^WHO'\nuntil = '^End'\n{extra}"))
}

/// The rule `chan`, which sends each line that starts with `[` to the stream `chat`.
fn chat_rule(extra: &str) -> String {
    rule(
        "chan",
        &format!("pattern = '^\\['\nstream = \"chat\"\n{extra}"),
    )
}

#[test]
fn a_bad_name_starts_no_capture() {
    let who = rule(
        "who",
        "pattern = '^WHO (.+)$'\nuntil = '^End'\nstream = \"who-$1\"",
    );
    assert_eq!(fields(&[who], &["WHO a.b", "Aria"]), ["main", "main"]);
}

#[test]
fn a_bad_name_beside_a_good_name_starts_a_capture() {
    let who = rule(
        "who",
        "pattern = '^WHO (.+)$'\nuntil = '^End'\nstream = [\"who-$1\", \"who\"]",
    );
    assert_eq!(
        fields(&[who], &["WHO a.b", "Aria", "End", "x"]),
        ["who", "who", "who", "main"]
    );
}

#[test]
fn two_captures_with_their_own_limits() {
    let rules = rules_on(
        "^GO",
        &[
            ("who", "until = '^End'\nlines = 2\nstream = \"who\""),
            ("log", "until = '^End'\nlines = 3\nstream = \"log\""),
        ],
    );
    assert_eq!(
        fields(&[rules], &["GO", "one", "two", "three"]),
        ["who,log", "who,log", "log", "main"]
    );
}

#[test]
fn two_captures_that_overlap() {
    let log = rule("log", "pattern = '^LOG'\nuntil = '^Done'\nstream = \"log\"");
    assert_eq!(
        fields(
            &[who_rule("stream = \"who\""), log],
            &["LOG", "WHO", "Aria", "End", "Bob", "Done", "x"]
        ),
        ["log", "who,log", "who,log", "who,log", "log", "log", "main"]
    );
}

#[test]
fn a_capture_with_stop() {
    assert_eq!(
        fields_with(
            NO_CHANNEL,
            &[who_rule("stream = \"who\"\nstop = true"), chat_rule("")],
            &["WHO", "[Public] hi", "End", "[Public] yo"]
        ),
        ["who", "who", "who", "chat"]
    );
}

#[test]
fn a_capture_with_stop_and_no_stream() {
    assert_eq!(
        fields_with(
            NO_CHANNEL,
            &[who_rule("stop = true"), chat_rule("")],
            &["WHO", "[Public] hi", "End", "[Public] yo"]
        ),
        ["main", "main", "main", "chat"]
    );
}

#[test]
fn a_line_that_a_capture_does_not_see() {
    assert_eq!(
        fields(
            &[
                chat_rule("stop = true"),
                who_rule("lines = 2\nstream = \"who\"")
            ],
            &["WHO", "[Public] hi", "Aria", "Bob"]
        ),
        ["who", "chat", "who", "main"]
    );
}

#[test]
fn an_end_that_a_capture_does_not_see() {
    let fin = rule("fin", "pattern = '^End'\nstream = \"fin\"\nstop = true");
    assert_eq!(
        fields(
            &[fin, who_rule("stream = \"who\"")],
            &["WHO", "End", "Aria"]
        ),
        ["who", "fin", "who"]
    );
}

#[test]
fn a_capture_that_never_sees_its_end() {
    let config = with_rules(&rule(
        "who",
        "pattern = '^WHO'\nuntil = '^End'\nlines = 2\nstream = \"who\"",
    ));
    let text = match_lines(&config, &["WHO", "Aria", "Bob", "WHO"]);
    assert_eq!(first_fields(&text), ["who", "who", "main", "who"]);
}

#[test]
fn a_capture_of_one_line() {
    let config = with_rules(&rule(
        "who",
        "pattern = '^WHO'\nuntil = '^End'\nlines = 1\nstream = \"who\"",
    ));
    let text = match_lines(&config, &["WHO", "Aria"]);
    assert_eq!(first_fields(&text), ["who", "main"]);
}

#[test]
fn the_default_limit() {
    let config = with_rules(&rule(
        "who",
        "pattern = '^WHO'\nuntil = '^End'\nstream = \"who\"",
    ));
    let mut lines = vec!["WHO"];
    lines.extend(std::iter::repeat_n("x", 100));
    let text = match_lines(&config, &lines);
    let fields = first_fields(&text);
    assert_eq!(
        (
            fields.len(),
            fields[..100].iter().all(|field| *field == "who"),
            fields[100]
        ),
        (101, true, "main")
    );
}

#[test]
fn match_an_unknown_world() {
    let output = matched(&Config::base(), "nowhere/nobody", &[]);
    assert_eq!(output.status.code(), Some(1), "{}", support::ended(&output));
    assert!(
        stderr(&output).contains("nowhere/nobody"),
        "{}",
        stderr(&output)
    );
}

// The cut of a long line.

/// The rule `end`: `pattern` sends a line to the stream `x`.
fn end_rule(pattern: &str) -> Config {
    with_rules(&rule(
        "end",
        &format!("pattern = '{pattern}'\nstream = \"x\""),
    ))
}

#[test]
fn a_word_after_the_cut() {
    let line = format!("{}b", "a".repeat(8192));
    let out = match_lines(&end_rule("b"), &[&line]);
    assert_eq!(out, format!("main\t{line}\n"));
}

#[test]
fn a_word_before_the_cut() {
    let line = format!("{}b", "a".repeat(8191));
    assert_eq!(first_fields(&match_lines(&end_rule("b"), &[&line])), ["x"]);
}

#[test]
fn a_character_across_the_cut() {
    let line = format!("{}é", "a".repeat(8191));
    assert_eq!(
        first_fields(&match_lines(&end_rule("é"), &[&line])),
        ["main"]
    );
}

#[test]
fn a_character_that_ends_at_the_cut() {
    let line = format!("{}é", "a".repeat(8190));
    assert_eq!(first_fields(&match_lines(&end_rule("é"), &[&line])), ["x"]);
}

#[test]
fn a_world_that_sets_a_wider_cut() {
    let config = end_rule("b").file("characters/alpha/aria.toml", "match_kib = 32\n");
    let inside = format!("{}b", "a".repeat(32_767));
    let outside = format!("{}b", "a".repeat(32_768));
    let out = match_lines(&config, &[&inside, &outside]);
    assert_eq!(first_fields(&out), ["x", "main"]);
}

#[test]
fn color_codes_do_not_count_in_the_cut() {
    let line = format!("\u{1b}[1m{}b", "a".repeat(8191));
    assert_eq!(first_fields(&match_lines(&end_rule("b"), &[&line])), ["x"]);
}

#[test]
fn the_cut_applies_to_until() {
    let config = with_rules(&rule(
        "who",
        "pattern = '^WHO'\nuntil = 'End'\nstream = \"who\"",
    ));
    let long = format!("{}End", "a".repeat(8192));
    let out = match_lines(&config, &["WHO", &long, "x"]);
    assert_eq!(first_fields(&out), ["who", "who", "who"]);
}

#[test]
fn match_with_no_rules() {
    assert_eq!(match_lines(&with_rules(NO_DEFAULTS), &["hi"]), "main\thi\n");
}

#[test]
fn a_bad_name_on_stderr() {
    let config = with_rules(&rule(
        "chan",
        "pattern = '^\\[([^\\]]+)\\] '\nstream = \"chan-$1\"",
    ));
    let output = matched(&config, "alpha/aria", &["[Role.Play] hi"]);
    let text = stderr(&output);
    let matching = text
        .lines()
        .filter(|line| line.contains("chan") && line.contains("chan-role.play"))
        .count();
    assert_eq!(
        (matching, output.status.code()),
        (1, Some(0)),
        "{text}\n{}",
        support::ended(&output)
    );
}

#[test]
fn a_capture_names_the_notices() {
    let config = with_rules_and(
        NO_CHANNEL,
        &rule("chan", "pattern = '^\\[(\\w+)\\] '\nstream = \"$1\""),
    );
    let output = matched(&config, "alpha/aria", &["[notices] hi"]);
    let text = stderr(&output);
    let named = text
        .lines()
        .any(|line| line.contains("chan") && line.contains("notices"));
    assert_eq!(
        (succeeds(&output), named),
        ("main\t[notices] hi\n".to_owned(), true),
        "{text}"
    );
}

#[test]
fn a_capture_names_sent() {
    let config = with_rules_and(
        NO_CHANNEL,
        &rule("chan", "pattern = '^\\[(\\w+)\\] '\nstream = \"$1\""),
    );
    let output = matched(&config, "alpha/aria", &["[sent] hi", "[Sent] yo"]);
    let text = stderr(&output);
    let named = text
        .lines()
        .filter(|line| {
            ["chan", "`sent`", "only the client writes"]
                .iter()
                .all(|part| line.contains(part))
        })
        .count();
    assert_eq!(
        (succeeds(&output), named),
        ("main\t[sent] hi\nmain\t[Sent] yo\n".to_owned(), 1),
        "{text}"
    );
}

// The line rules of the built-in types.

/// Asserts the first field of each line of `lines` in a match for a game of `type_`.
#[track_caller]
fn streams_are(type_: &str, lines: &[(&str, &str)]) {
    let config = with_game(Config::empty(), "alpha", type_, "aria");
    let texts: Vec<&str> = lines.iter().map(|(line, _)| *line).collect();
    let expected: Vec<&str> = lines.iter().map(|(_, streams)| *streams).collect();
    assert_eq!(first_fields(&match_lines(&config, &texts)), expected);
}

#[test]
fn the_rules_of_each_type() {
    let games = [
        ("alpha", "tinymux"),
        ("beta", "pennmush"),
        ("gamma", "rhostmush"),
        ("delta", "evennia"),
        ("epsilon", "aresmush"),
    ];
    let config = games.iter().fold(Config::empty(), |config, (name, type_)| {
        with_game(config, name, type_, "aria")
    });
    for (name, type_) in games {
        let text = succeeds(&config.show(&format!("{name}/aria")));
        let mut listed = names(&text, "rules");
        listed.sort();
        let mut expected = vec!["mux-channel", "mux-connect", "mux-page"];
        if type_ == "aresmush" {
            expected.insert(2, "mux-ooc");
        }
        assert_eq!(listed, expected, "{text}");
        // RhostMUSH has no rule of its own for a channel and for a connect.
        let inherited_of = if type_ == "rhostmush" {
            "tinymux"
        } else {
            type_
        };
        let lines: Vec<&str> = text.lines().collect();
        for (rule, source) in [
            ("mux-page", type_),
            ("mux-channel", inherited_of),
            ("mux-connect", inherited_of),
        ] {
            let header = format!("[rules.{rule}]");
            let source = format!("# built-in {source}");
            assert!(
                lines
                    .windows(2)
                    .any(|pair| pair == [source.as_str(), header.as_str()]),
                "{text}"
            );
        }
    }
}

#[test]
fn a_rule_off_for_each_world() {
    let config = with_game(with_rules(NO_PAGE), "alpha", "pennmush", "aria");
    let out = match_lines(&config, &["Bob pages: hi", "<Public> hi"]);
    assert_eq!(first_fields(&out), ["main", "chan-public,main"]);
}

#[test]
fn a_rule_of_the_user_with_the_id_of_a_default() {
    let config = Config::base().file(
        "games/alpha.toml",
        &game(
            &[],
            &rule(
                "mux-channel",
                "pattern = '^\\[(\\w+)\\] '\nstream = \"chan-$1\"",
            ),
        ),
    );
    assert_eq!(
        match_lines(&config, &["[Public] hi"]),
        "chan-public\t[Public] hi\n"
    );
}

#[test]
fn a_rule_of_the_user_with_stop() {
    let config = Config::base().file(
        "games/alpha.toml",
        &game(
            &[],
            &rule(
                "quiet",
                "pattern = '^\\[Public\\] '\nstream = \"public\"\nstop = true",
            ),
        ),
    );
    assert_eq!(
        match_lines(&config, &["[Public] hi"]),
        "public\t[Public] hi\n"
    );
}

#[test]
fn pages_of_tinymux() {
    streams_are(
        "tinymux",
        &[
            ("Bob pages: hi", "pages,main"),
            ("To (Aria, Carol), Bob pages: hi", "pages,main"),
            ("From afar, Bob waves", "pages,main"),
            ("From afar, to (Aria, Carol): Bob waves", "pages,main"),
            ("From afar, Bob's eyes widen", "pages,main"),
            ("From afar, Bob pages you.", "pages,main"),
            ("From afar, Bob pages (Aria, Carol).", "pages,main"),
            ("You paged Bob with ‘hi’", "pages,main"),
            ("You paged (Bob, Carol) with 'hi'", "pages,main"),
            ("Long distance to (Bob, Carol): Aria waves", "pages,main"),
            ("Long distance to Bob: Aria's eyes widen", "pages,main"),
            ("You page Bob.", "pages,main"),
        ],
    );
}

#[test]
fn pages_of_pennmush() {
    streams_are(
        "pennmush",
        &[
            ("Bob pages: hi", "pages,main"),
            ("Bob (B) pages: hi", "pages,main"),
            ("Bob pages Aria and Carol: hi", "pages,main"),
            ("From afar, Bob waves", "pages,main"),
            ("From afar (to Aria and Carol), Bob waves", "pages,main"),
            ("You paged Bob and Carol with 'hi'", "pages,main"),
            ("Long distance to Bob: Aria waves", "pages,main"),
        ],
    );
}

#[test]
fn pages_of_rhostmush() {
    streams_are(
        "rhostmush",
        &[
            ("Bob(B) pages: hi", "pages,main"),
            ("(To: Aria(A) and Carol(C)) Bob(B) pages: hi", "pages,main"),
            ("(To: Aria and Carol) From afar, Bob waves", "pages,main"),
            (
                "You sense that Bob is looking for you in Town Square",
                "pages,main",
            ),
            (
                "(To: Aria and Carol) You sense that Bob is looking for you in Town Square",
                "pages,main",
            ),
            ("You paged Bob and Carol with 'hi'.", "pages,main"),
            ("Long distance to Bob: Aria waves", "pages,main"),
            ("You notified Bob of your location.", "pages,main"),
        ],
    );
}

#[test]
fn pages_of_evennia() {
    streams_are(
        "evennia",
        &[
            ("Account Bob pages: hi", "pages,main"),
            ("Account Bob pages: Bob waves", "pages,main"),
            ("You paged Bob, Carol with: 'hi'.", "pages,main"),
            ("From afar, Bob pages: hi", "pages,main"),
            ("From afar, Bob waves", "pages,main"),
            ("Long distance to Bob: Aria waves", "pages,main"),
            (
                "From afar, (To Aria and Carol), Bob pages: hi",
                "pages,main",
            ),
            ("To (Bob, Carol) you paged: 'hi'", "pages,main"),
        ],
    );
}

#[test]
fn mush_forms_of_evennia_are_pages() {
    streams_are(
        "evennia",
        &[
            ("To (Ann, Bob): Carl waves.", "pages,main"),
            ("To (Ann, Bob) you paged: 'hello'", "pages,main"),
            ("Long distance to Ann: Carl waves.", "pages,main"),
            ("From afar, (To Ann and Bob), Cara pages: hi", "pages,main"),
            ("From afar (to Ann, Bob), Cara waves.", "pages,main"),
            ("To (Ann (A), Bob): Carl waves.", "pages,main"),
            ("From afar (to Ann, Bob (B)), Cara waves.", "pages,main"),
        ],
    );
}

#[test]
fn pages_of_aresmush() {
    streams_are(
        "aresmush",
        &[
            ("<PM> (to Aria) Bob says, \"hi\"", "pages,main"),
            ("<PM> (to Aria, Carol) Bob waves.", "pages,main"),
            ("<PM> (to Bob) Aria says, \"hi\"", "pages,main"),
            ("<PM> (to Aria<5h>) Bob (Bobby) waves.", "pages,main"),
        ],
    );
}

#[test]
fn room_and_system_lines_of_aresmush() {
    streams_are(
        "aresmush",
        &[
            ("<OOC> Bob says, \"hi\"", "main"),
            ("<FS3> Bob rolls Alertness: Good (8 3 2)", "main"),
            ("<FS3Combat> Bob attacks Carol.", "main"),
            (
                "<Chat> <FS3> Bob rolls Alertness: Good (8 3 2)",
                "chan-chat,main",
            ),
            ("<Ooc> Bob says, \"hi\"", "chan-ooc,main"),
            ("<OOC-Help> hi", "chan-ooc-help,main"),
        ],
    );
}

#[test]
fn lines_that_are_not_pages() {
    streams_are(
        "tinymux",
        &[
            ("Bob whispers “hi”", "main"),
            ("Sorry, Bob is not connected.", "main"),
            ("Idle message from Bob: brb", "main"),
            ("You last paged (Bob, Carol).", "main"),
            ("Bob says, “Carol pages: hi”", "main"),
            ("A bell rings.", "main"),
        ],
    );
}

#[test]
fn lines_that_are_not_pages_on_the_other_servers() {
    streams_are(
        "pennmush",
        &[
            ("Bob whispers: hi", "main"),
            ("You paged Bob, but they are unable to page you.", "main"),
            ("Away message from Bob: brb", "main"),
        ],
    );
}

#[test]
fn lines_that_are_not_pages_on_rhostmush() {
    streams_are(
        "rhostmush",
        &[
            ("Bob whispers \"hi\"", "main"),
            ("(To: Aria and Carol) Bob whispers \"hi\"", "main"),
            ("Away message from Bob: brb", "main"),
        ],
    );
}

#[test]
fn lines_that_are_not_pages_on_evennia() {
    streams_are(
        "evennia",
        &[
            ("Bob whispers: \"hi\"", "main"),
            ("You are not allowed to page Bob.", "main"),
            ("To (Bob) you bow.", "main"),
        ],
    );
}

#[test]
fn lines_that_are_not_pages_on_aresmush() {
    streams_are(
        "aresmush",
        &[
            ("Bob says, \"hi\"", "main"),
            ("% Bob is not receiving PMs right now.", "main"),
        ],
    );
}

#[test]
fn channels_of_tinymux() {
    streams_are(
        "tinymux",
        &[
            ("[Public] Bob says, “hi”", "chan-public,main"),
            ("[Public] Bob has connected.", "chan-public,main"),
            ("[Weather] Rain", "chan-weather,main"),
        ],
    );
}

#[test]
fn channels_of_rhostmush() {
    streams_are(
        "rhostmush",
        &[("[Public] Bob says, \"hi\"", "chan-public,main")],
    );
}

#[test]
fn channels_of_evennia() {
    streams_are("evennia", &[("[Public] Bob: hi", "chan-public,main")]);
}

#[test]
fn channels_of_pennmush() {
    streams_are(
        "pennmush",
        &[
            ("<Public> Bob says, \"hi\"", "chan-public,main"),
            ("<Chat | Public> Bob has connected.", "main"),
            ("[Weather] Rain", "main"),
        ],
    );
}

#[test]
fn channels_of_aresmush() {
    streams_are(
        "aresmush",
        &[
            ("<Chat> Bob says, \"hi\"", "chan-chat,main"),
            ("<Chat, Public> Bob has connected.", "main"),
            ("<PM-Help> hi", "chan-pm-help,main"),
        ],
    );
}

#[test]
fn a_page_of_aresmush_is_no_channel() {
    let config = with_game(with_rules(NO_PAGE), "alpha", "aresmush", "aria");
    let out = match_lines(&config, &["<PM> (to Aria) Bob says, \"hi\""]);
    assert_eq!(first_fields(&out), ["main"]);
}

#[test]
fn a_name_that_spaces_make_too_long() {
    let name = vec!["a"; 30].join(" ");
    let output = matched(&Config::base(), "alpha/aria", &[&format!("[{name}] hi")]);
    let errors = stderr(&output);
    assert_eq!(first_fields(&succeeds(&output)), ["main"]);
    assert!(
        errors.lines().count() == 1 && errors.contains("mux-channel"),
        "{errors}"
    );
}

#[test]
fn the_edges_of_a_channel_name() {
    let longest = "a".repeat(59);
    let longer = "a".repeat(60);
    let names = [
        "",
        "a",
        "RP-Help",
        "RP_request",
        "RP Requests",
        &longest,
        &longer,
        "Ch@t",
        "Café",
        " Pub",
        "Pub ",
    ];
    let fits = format!("chan-{longest},main");
    let expected = [
        "main",
        "chan-a,main",
        "chan-rp-help,main",
        "chan-rp_request,main",
        "chan-rp__requests,main",
        &fits,
        "main",
        "main",
        "main",
        "main",
        "main",
    ];
    for (type_, open, close) in [
        ("tinymux", '[', ']'),
        ("evennia", '[', ']'),
        ("pennmush", '<', '>'),
        ("aresmush", '<', '>'),
    ] {
        let config = with_game(Config::empty(), "alpha", type_, "aria");
        let lines = names.map(|name| format!("{open}{name}{close} hi"));
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        let output = matched(&config, "alpha/aria", &lines);
        assert_eq!(first_fields(&succeeds(&output)), expected, "{type_}");
        assert_eq!(stderr(&output), "", "{type_}");
    }
}

// The flag `--names` of `mu world match`.

/// `mu world match alpha/aria --names --config <dir>` with `lines` on stdin.
fn match_names(config: &Config, lines: &[&str]) -> Output {
    let input = lines.join("\n") + "\n";
    mu_stdin(
        &[
            "world",
            "match",
            "alpha/aria",
            "--names",
            "--config",
            config.arg(),
        ],
        &[],
        input.as_bytes(),
    )
}

#[test]
fn match_names_of_a_page() {
    let output = match_names(&Config::base(), &["Bob pages: hi", "hello"]);
    assert_eq!(succeeds(&output), "Bob\tBob pages: hi\n\thello\n");
}

#[test]
fn match_names_of_an_unknown_world() {
    let config = Config::base();
    let output = mu_stdin(
        &[
            "world",
            "match",
            "beta/bryn",
            "--names",
            "--config",
            config.arg(),
        ],
        &[],
        b"Bob pages: hi\n",
    );
    fails_naming(&output, &["beta/bryn"]);
}

#[test]
fn match_names_runs_no_rule() {
    let config = with_rules(&rule("page", "pattern = 'pages: '\nstream = \"pages\""));
    let output = match_names(&config, &["Bob pages: hi"]);
    assert_eq!(succeeds(&output), "Bob\tBob pages: hi\n");
}

#[test]
fn match_names_edges_of_a_name() {
    let config = with_names("patterns = ['^<(.*)> ', '^<a(.)']");
    let (most, more) = ("é".repeat(64), "é".repeat(65));
    let output = match_names(
        &config,
        &[
            "< Bob > x",
            "<> x",
            "<a,b> x",
            "<a=b> x",
            "<a\"b> x",
            "<a[u(b)]> x",
            &format!("<{most}> x"),
            &format!("<{more}> x"),
        ],
    );
    assert_eq!(
        first_fields(&succeeds(&output)),
        ["Bob", "", "", "", "", "", most.as_str(), ""]
    );
}

#[test]
fn match_names_of_a_slow_pattern() {
    let config = with_names("patterns = ['^(a|aa)+\\1b', '^(a)']");
    let line = "a".repeat(40);
    let output = match_names(&config, &[&line, &line]);
    let error = stderr(&output);
    assert_eq!(
        (succeeds(&output), error.lines().count()),
        (format!("a\t{line}\n").repeat(2), 1),
        "{error}"
    );
    for part in ["names.patterns[0]", "backtrack limit"] {
        assert!(error.contains(part), "{part}: {error}");
    }
}

/// Asserts that the patterns of the type `type_` give each line its name, or `""` for none.
#[track_caller]
fn names_are(type_: &str, lines: &[(&str, &str)]) {
    let config = with_game(Config::empty(), "alpha", type_, "aria");
    let texts: Vec<&str> = lines.iter().map(|(line, _)| *line).collect();
    let expected: Vec<String> = lines
        .iter()
        .map(|(line, name)| format!("{name}\t{line}"))
        .collect();
    let text = succeeds(&match_names(&config, &texts));
    assert_eq!(text.lines().collect::<Vec<_>>(), expected);
}

#[test]
fn names_of_tinymux() {
    names_are(
        "tinymux",
        &[
            ("Jo Ann pages: hi: you", "Jo Ann"),
            ("To Aria, Dave, and Carol, Bob pages: hi", "Bob"),
            ("From afar, Bob waves.", "Bob"),
            ("From afar, Bob's eyes close.", "Bob"),
            ("From afar, to Aria and Carol: Bob waves.", "Bob"),
            ("Bob whispers “hi”", "Bob"),
        ],
    );
}

#[test]
fn no_names_of_tinymux() {
    names_are(
        "tinymux",
        &[
            ("Long distance to Bob: Aria waves", ""),
            ("You paged Bob with ‘hi’", ""),
            ("Bob whispers something to Ann.", ""),
            ("Bob says, “Carol pages: hi”", ""),
            ("[Public] Bob pages: hi", ""),
            ("You sense danger.", ""),
        ],
    );
}

#[test]
fn names_of_pennmush() {
    names_are(
        "pennmush",
        &[
            ("Bob pages: hi", "Bob"),
            ("Bob (b) pages: hi", "Bob"),
            ("Bob pages Aria and Carol: hi", "Bob"),
            ("From afar, Bob waves.", "Bob"),
            ("From afar (to Aria, Carol), Bob (b) waves.", "Bob"),
            ("Bob whispers: hi", "Bob"),
            ("Bob whispers to Aria and Carol: hi", "Bob"),
            ("You sense: Bob waves.", "Bob"),
            ("Ann says, \"Bob pages: hi\"", ""),
        ],
    );
}

#[test]
fn names_of_rhostmush() {
    names_are(
        "rhostmush",
        &[
            ("Bob pages: hi", "Bob"),
            ("Bob(b) pages: hi", "Bob"),
            ("(To: Aria(a), and Carol(c)) Bob(b) pages: hi", "Bob"),
            ("(To: Aria, Carol) Bob pages: (To: x) Ann pages: hi", "Bob"),
            ("From afar, Bob(b)'s here.", "Bob"),
            ("(To: Aria, Carol) From afar, Bob waves.", "Bob"),
            (
                "You sense that Bob(b) is looking for you in The Park",
                "Bob",
            ),
            ("Bob whispers \"hi\"", "Bob"),
            ("You sense danger.", ""),
        ],
    );
}

#[test]
fn names_of_evennia() {
    names_are(
        "evennia",
        &[
            ("Account Jo Ann pages: Jo Ann waves", "Jo Ann"),
            ("Bob whispers: \"hi\"", "Bob"),
            ("Bob says, \"hi\"", ""),
        ],
    );
}

#[test]
fn mush_pages_of_evennia() {
    names_are(
        "evennia",
        &[
            ("From afar, Jo Ann pages: hi", "Jo Ann"),
            ("From afar (to Aria and Carol), Bob pages: hi", "Bob"),
            ("From afar, Bob waves", "Bob"),
            ("From afar, Bob's eyes widen", "Bob"),
            ("From afar, Bob pages you.", "Bob"),
            ("From afar (to Aria and Carol), Bob waves", "Bob"),
            ("From afar, to Aria and Carol: Bob waves", "Bob"),
            ("From afar, (To Aria and Carol), Jo Ann pages: hi", "Jo Ann"),
            ("From afar, (To Aria and Carol), Bob waves", "Bob"),
            ("From afar, to Aria and Carol: Jo Ann pages: hi", "Jo Ann"),
            ("From afar, To Aria and Carol: Jo Ann pages: hi", "Jo Ann"),
            ("From afar, To Aria and Carol: Bob waves", "Bob"),
        ],
    );
}

#[test]
fn sent_mush_pages_of_evennia() {
    names_are(
        "evennia",
        &[
            ("Long distance to Bob: Aria waves", ""),
            ("You paged Bob with: 'hi'", ""),
            ("To (Bob, Carol) you paged: 'hi'", ""),
        ],
    );
}

#[test]
fn names_of_aresmush() {
    names_are(
        "aresmush",
        &[
            ("<PM> (to Aria) Bob says, \"hi\"", "Bob"),
            ("<PM> (to Aria<DND>, Carol<3m>) Bob waves.", "Bob"),
            ("<PM> (to Aria) Bob's here.", "Bob"),
            ("Bob says, \"hi\"", ""),
        ],
    );
}

#[test]
fn a_rule_cannot_name_an_internal_stream() {
    let conf = Config::base().file(
        "games/alpha.toml",
        &format!("{BASE_GAME}[rules.chan]\npattern = \"x\"\nstream = \"__player_names\"\n"),
    );
    let output = mu(&["world", "list", "--config", conf.path().to_str().unwrap()]);
    fails_naming(&output, &["games/alpha.toml", "chan", "__player_names"]);
}

#[test]
fn a_part_of_the_list_is_refused() {
    let conf = Config::base()
        .file("types/bare.toml", "[names.who]\ncommand = \"WHO\"\n")
        .file(
            "games/alpha.toml",
            "extends = \"bare\"\nhost = \"mux.example.org\"\nport = 4201\n",
        );
    let output = mu(&["world", "list", "--config", conf.path().to_str().unwrap()]);
    fails_naming(&output, &["names.who.first"]);
}

#[test]
fn a_row_with_no_group_is_refused() {
    let conf = Config::base().file(
        "games/alpha.toml",
        &format!("{BASE_GAME}[names.who]\nrow = \"x\"\n"),
    );
    let output = mu(&["world", "list", "--config", conf.path().to_str().unwrap()]);
    fails_naming(&output, &["names.who.row"]);
}

#[test]
fn a_layer_changes_one_field_of_the_list() {
    let conf = Config::base().file(
        "games/alpha.toml",
        &format!("{BASE_GAME}[names.who]\nauto = false\n"),
    );
    let output = mu(&[
        "world",
        "show",
        "alpha/aria",
        "--config",
        conf.path().to_str().unwrap(),
    ]);
    let shown = stdout(&output);
    let lines = ["who.auto = false", "who.command = \"WHO\""]
        .map(|line| shown.lines().any(|shown| shown.starts_with(line)));
    assert_eq!(lines, [true, true], "{shown}");
}

/// The names that `mu world match --names` prints for the `lines` of a world of the type `kind`,
/// one for each line.
fn names_of(kind: &str, lines: &[&str]) -> Vec<String> {
    let conf = Config::base().file(
        "games/alpha.toml",
        &format!("extends = \"{kind}\"\nhost = \"mux.example.org\"\nport = 4201\n"),
    );
    let input = lines.join("\n") + "\n";
    let output = mu_stdin(
        &[
            "world",
            "match",
            "alpha/aria",
            "--names",
            "--config",
            conf.path().to_str().unwrap(),
        ],
        &[],
        input.as_bytes(),
    );
    succeeds(&output)
        .lines()
        .map(|line| line.split('\t').next().unwrap_or_default().to_owned())
        .collect()
}

#[test]
fn the_stock_list_of_tinymux() {
    let lines = [
        "Player Name             On For Idle  Doing",
        "Wizard                   01:23   0s  Testing",
        "Ana Maria             2d 04:05  12m  ",
        "A_very_long_name_here    00:07   3h  x 5m",
        "12 Players logged in, 30 record, 100 maximum.",
    ];
    assert_eq!(
        names_of("tinymux", &lines),
        ["", "Wizard", "Ana Maria", "A_very_long_name_here", ""]
    );
}

#[test]
fn the_stock_list_of_rhostmush() {
    let lines = [
        "Player Name          On For Idle  Guild       Doing",
        "Wizard                01:23   0s  Wanderer    Testing",
        "Ana Maria          2d 04:05  12m  Wanderer    ",
        "Abcdefghijklmn*       00:07   3h  Wanderer    hi",
        "Jo Bag                00:07   3h  Wanderer    hi",
        "14 Players logged in. (Not bad.)",
    ];
    assert_eq!(
        names_of("rhostmush", &lines),
        ["", "Wizard", "Ana Maria", "Abcdefghijklmn", "Jo Bag", ""]
    );
}

#[test]
fn the_stock_list_of_pennmush() {
    let lines = [
        "Player Name          On For   Idle  Doing",
        "One                  5m 12s     0s  ",
        "Ana Maria        1d  2h  3m    12m  Reading",
        "Longfifteenchar      2w  1d     3hD x",
        "There are 7 players connected.",
    ];
    assert_eq!(
        names_of("pennmush", &lines),
        ["", "One", "Ana Maria", "Longfifteenchar", ""]
    );
}

#[test]
fn the_stock_list_of_aresmush() {
    let lines = [
        "Status  Name                 Department       Position           Conn    Idle ",
        "IC      Cate                 Navy             Pilot              2h      5m   ",
        "OOC     Harvey                                                   45s     0s   ",
        "AFK     Bob (Sparky)         Civilian                            ---     ---  ",
        "          12 Online                   7 IC                    31 Record        ",
    ];
    assert_eq!(
        names_of("aresmush", &lines),
        ["", "Cate", "Harvey", "Bob", ""]
    );
}

#[test]
fn a_row_outside_a_list_gives_no_name() {
    let lines = ["Wizard                   01:23   0s  Testing"];
    assert_eq!(names_of("tinymux", &lines), [""]);
}

#[test]
fn the_stock_list_of_evennia() {
    let lines = [
        "Accounts:",
        "+--------------+--------+------+",
        "| Account name | On for | Idle |",
        "+~~~~~~~~~~~~~~+~~~~~~~~+~~~~~~+",
        "| Griatch      | 00:05  | 0s   |",
        "| Ana Maria    | 2d 04:05 | 12m |",
        "+--------------+--------+------+",
        "One unique account logged in.",
    ];
    assert_eq!(
        names_of("evennia", &lines),
        ["", "", "", "", "Griatch", "Ana Maria", "", ""]
    );
}

#[test]
fn the_edges_of_a_page_form() {
    let form = |text: &str| with_names(&format!("reply = {}", toml::Value::from(text))).list();
    let both = |count: usize| format!("{{names}}={{text}}{}", "a".repeat(count - 14));
    for text in ["page {names}={text}", "", &both(128)] {
        assert_eq!(
            form(text).status.code(),
            Some(0),
            "{text}: {}",
            stderr(&form(text))
        );
    }
    for text in [
        &both(129),
        "page {names}",
        "{text} {names}",
        "page {names}={text} {text}",
        "page {who}={text}",
        "page {names}=\t{text}",
    ] {
        fails_naming(&form(text), &["games/alpha.toml", "names.reply"]);
    }
}

#[test]
fn the_edges_of_the_page_patterns() {
    let list = |items: &[&str]| {
        let quoted: Vec<String> = items.iter().map(|item| format!("'{item}'")).collect();
        with_names(&format!("pages = [{}]", quoted.join(", "))).list()
    };
    let good = "^(Bob) pages: ";
    assert_eq!(list(&[good; 32]).status.code(), Some(0));
    for items in [&[good; 33][..], &["^("], &["^You paged"]] {
        fails_naming(&list(items), &["games/alpha.toml", "names.pages"]);
    }
}

#[test]
fn a_game_with_its_own_page_form() {
    let text = succeeds(&with_names("reply = \"+page {names}={text}\"").show("alpha/aria"));
    let names = lines_under(&text, "names");
    assert!(
        names.contains(&"reply = \"+page {names}={text}\" # games/alpha.toml"),
        "{text}"
    );
    assert!(
        names
            .iter()
            .any(|line| line.starts_with("pages = [") && line.ends_with("] # built-in tinymux")),
        "{text}"
    );
}

// The flag `--pages` of `mu world match`, and the page keys of the built-in types.

/// `mu world match alpha/aria --pages --config <dir>` with `lines` on stdin.
fn match_pages(config: &Config, lines: &[&str]) -> Output {
    let input = lines.join("\n") + "\n";
    mu_stdin(
        &[
            "world",
            "match",
            "alpha/aria",
            "--pages",
            "--config",
            config.arg(),
        ],
        &[],
        input.as_bytes(),
    )
}

/// The first field of each line that `mu world match --pages` prints for `lines`, for the
/// character `aria` of a game of the type `kind`.
fn pages_of(kind: &str, lines: &[&str]) -> Vec<String> {
    let config = with_game(Config::empty(), "alpha", kind, "aria");
    let text = succeeds(&match_pages(&config, lines));
    let fields: Vec<String> = text
        .lines()
        .map(|line| line.split('\t').next().unwrap_or_default().to_owned())
        .collect();
    assert_eq!(fields.len(), lines.len(), "{text}");
    fields
}

#[test]
fn pages_leave_out_the_login_name() {
    let config = with_game(Config::empty(), "alpha", "tinymux", "aria").file(
        "characters/alpha/aria.toml",
        "[login]\nname = \"Jo Ann\"\nsecret = \"env:ARIA_PW\"\n",
    );
    let text = succeeds(&match_pages(
        &config,
        &["To (Jo Ann, Carol), Bob pages: hi"],
    ));
    assert_eq!(text.split('\t').next(), Some("Carol+Bob"), "{text}");
}

#[test]
fn pages_of_tinymux_name_both_sides() {
    let lines = [
        "Bob pages: hi",
        "To (Aria, Carol), Bob pages: hi",
        "From afar, Bob waves",
        "From afar, to (Aria, Carol): Bob waves",
        "You paged Bob with ‘hi’",
        "You paged (Bob, Carol) with 'hi'",
        "Long distance to (Bob, Carol): Aria waves",
        "Long distance to Bob: Aria's eyes widen",
        "Bob whispers “hi”",
    ];
    assert_eq!(
        pages_of("tinymux", &lines),
        [
            "Bob",
            "Carol+Bob",
            "Bob",
            "Carol+Bob",
            "Bob",
            "Bob+Carol",
            "Bob+Carol",
            "Bob",
            ""
        ]
    );
}

#[test]
fn pages_of_pennmush_name_both_sides() {
    let lines = [
        "Bob pages: hi",
        "Bob (B) pages: hi",
        "Bob pages Aria and Carol: hi",
        "From afar, Bob waves",
        "From afar (to Aria and Carol), Bob waves",
        "You paged Bob and Carol with 'hi'",
        "Long distance to Bob: Aria waves",
        "Bob whispers: hi",
    ];
    assert_eq!(
        pages_of("pennmush", &lines),
        [
            "Bob",
            "Bob",
            "Bob+Carol",
            "Bob",
            "Carol+Bob",
            "Bob+Carol",
            "Bob",
            ""
        ]
    );
}

#[test]
fn pages_of_rhostmush_name_both_sides() {
    let lines = [
        "Bob(B) pages: hi",
        "(To: Aria(A) and Carol(C)) Bob(B) pages: hi",
        "(To: Aria and Carol) From afar, Bob waves",
        "You paged Bob and Carol with 'hi'.",
        "Long distance to Bob: Aria waves",
        "Bob whispers \"hi\"",
    ];
    assert_eq!(
        pages_of("rhostmush", &lines),
        ["Bob", "Carol+Bob", "Carol+Bob", "Bob+Carol", "Bob", ""]
    );
}

#[test]
fn pages_of_evennia_name_both_sides() {
    let lines = [
        "Account Bob pages: hi",
        "Account Bob pages: Bob waves",
        "You paged Bob with: 'hi'.",
        "You paged Bob, Carol with: 'hi'.",
        "Bob whispers: \"hi\"",
    ];
    assert_eq!(
        pages_of("evennia", &lines),
        ["Bob", "Bob", "Bob", "Bob+Carol", ""]
    );
}

#[test]
fn mush_pages_of_evennia_name_their_persons() {
    let sent = [
        "To (Ann, Bob): Carl waves.",
        "To (Ann, Bob) you paged: 'hello'",
        "Long distance to Ann: Carl waves.",
        "Long distance to (Ann, Bob): Carl waves.",
        "You paged Ann with: 'hi'",
        "To (Ann (A), Bob): Carl waves.",
        "Long distance to (Ann (A), Bob): Carl waves.",
    ];
    assert_eq!(
        pages_of("evennia", &sent),
        [
            "Ann+Bob", "Ann+Bob", "Ann", "Ann+Bob", "Ann", "Ann+Bob", "Ann+Bob"
        ]
    );
    let received = [
        "From afar, (To Ann and Bob), Cara pages: hi",
        "From afar (to Ann, Bob), Cara waves.",
        "From afar, to Ann and Bob: Cara waves.",
        "From afar, to (Ann, Bob): Cara waves.",
        "From afar, Jo Ann pages: hi",
        "From afar, Cara waves.",
        "From afar, Cara's eyes widen",
        "From afar, to (Ann (A), Bob): Cara waves.",
        "From afar, To Ann and Bob: Cara waves.",
        "To (Bob) you bow.",
        "From afar, Jo Ann (J) pages: hi",
        "From afar, Cara(C) waves.",
        "From afar (to Ann, Bob (B)), Cara waves.",
        "From afar, to Ann and Bob: Jo Ann pages: hi",
        "From afar, To (Ann, Bob): Jo Ann (J) pages: hi",
        "From afar, to Ann and Bob: Cara pages: hi",
    ];
    assert_eq!(
        pages_of("evennia", &received),
        [
            "Ann+Bob+Cara",
            "Ann+Bob+Cara",
            "Ann+Bob+Cara",
            "Ann+Bob+Cara",
            "Jo Ann",
            "Cara",
            "Cara",
            "Ann+Bob+Cara",
            "Ann+Bob+Cara",
            "",
            "Jo Ann",
            "Cara",
            "Ann+Bob+Cara",
            "Ann+Bob+Jo Ann",
            "Ann+Bob+Jo Ann",
            "Ann+Bob+Cara"
        ]
    );
}

#[test]
fn pages_of_aresmush_name_both_sides() {
    let lines = [
        "<PM> (to Aria) Bob says, \"hi\"",
        "<PM> (to Aria, Carol) Bob waves.",
        "<PM> (to Bob) Aria says, \"hi\"",
        "<PM> (to Aria<5h>) Bob (Bobby) waves.",
        "Bob says, \"hi\"",
    ];
    assert_eq!(
        pages_of("aresmush", &lines),
        ["Bob", "Carol+Bob", "Bob", "Bob", ""]
    );
}

#[test]
fn marks_of_aresmush() {
    let lines = [
        ("<PM> (to Ann[Web]) Jo waves.", "Ann+Jo"),
        ("<PM> (to Ann<Off>) Jo waves.", "Ann+Jo"),
        ("<PM> (to Ann<AFK>) Jo waves.", "Ann+Jo"),
        ("<PM> (to Ann<2h>) Jo waves.", "Ann+Jo"),
        ("<PM> (to Ann) Jo waves.", "Ann+Jo"),
        ("<PM> (to Ann<2h>, Bob[Web]) Jo waves.", "Ann+Bob+Jo"),
    ];
    let config = with_game(Config::empty(), "alpha", "aresmush", "aria");
    let texts = lines.map(|(line, _)| line);
    let expected = lines.map(|(line, pages)| format!("{pages}\t{line}"));
    let text = succeeds(&match_pages(&config, &texts));
    assert_eq!(text.lines().collect::<Vec<_>>(), expected);
    names_are("aresmush", &texts.map(|line| (line, "Jo")));
}

#[test]
fn the_page_form_of_each_type() {
    let games = [
        ("alpha", "tinymux", "tinymux"),
        ("beta", "pennmush", "tinymux"),
        ("gamma", "rhostmush", "tinymux"),
        ("delta", "evennia", "evennia"),
        ("epsilon", "aresmush", "aresmush"),
    ];
    let config = games
        .iter()
        .fold(Config::empty(), |config, (name, kind, _)| {
            with_game(config, name, kind, "aria")
        });
    for (name, _, source) in games {
        let text = succeeds(&config.show(&format!("{name}/aria")));
        let line = format!("reply = \"page {{names}}={{text}}\" # built-in {source}");
        assert!(
            lines_under(&text, "names").contains(&line.as_str()),
            "{name}: {text}"
        );
    }
}

#[test]
fn pages_in_both_directions() {
    let output = match_pages(
        &Config::base(),
        &["Bob pages: hi", "You paged (Bob, Carol) with 'hi'", "hello"],
    );
    assert_eq!(
        succeeds(&output),
        "Bob\tBob pages: hi\nBob+Carol\tYou paged (Bob, Carol) with 'hi'\n\thello\n"
    );
}

#[test]
fn aliases_and_marks() {
    let line = "To (Aria(A), Carol<5h> and Jo Ann), Bob(B) pages: hi";
    let config = with_names(r"pages = ['^To \((.*)\), (\S+) pages: ']");
    assert_eq!(
        succeeds(&match_pages(&config, &[line])),
        format!("Carol+Jo Ann+Bob\t{line}\n")
    );
}

#[test]
fn two_name_flags() {
    let config = Config::base();
    let output = mu_with(
        &[
            "world",
            "match",
            "alpha/aria",
            "--pages",
            "--names",
            "--config",
            config.arg(),
        ],
        &[],
    );
    assert_eq!(output.status.code(), Some(2), "{}", support::ended(&output));
}

// The action `style` of a line rule, and the flag `--styles` of `mu world match`.

/// The fields of a rule with `pattern` and the TOML value `style`.
fn styled(pattern: &str, style: &str) -> String {
    format!("pattern = '{pattern}'\nstyle = {style}")
}

/// `mu world match alpha/aria --styles --config <dir>` with `lines` on stdin.
fn match_styles(config: &Config, lines: &[&str]) -> Output {
    let input = lines.join("\n") + "\n";
    mu_stdin(
        &[
            "world",
            "match",
            "alpha/aria",
            "--styles",
            "--config",
            config.arg(),
        ],
        &[],
        input.as_bytes(),
    )
}

/// The first field of each line that `mu world match --styles` prints for `lines`, with the
/// `rules` in `global.toml`.
#[track_caller]
fn styles(rules: &str, lines: &[&str]) -> Vec<String> {
    let text = succeeds(&match_styles(&with_rules(rules), lines));
    first_fields(&text).into_iter().map(str::to_owned).collect()
}

/// Asserts that a rule `me` of `global.toml` with the TOML value `style` fails at `field`.
#[track_caller]
fn refuses_style(style: &str, field: &str) {
    let config = with_rules(&rule("me", &styled("Aria", style)));
    fails_naming(&config.list(), &["global.toml", field]);
}

#[test]
fn a_style_of_each_field_loads() {
    let config = with_rules(&rule(
        "me",
        &styled(
            "Aria",
            "{ fg = \"#e5c07b\", bg = 17, bold = true, dim = false, italic = true, \
             underline = true, reverse = false, reset = true, on = \"line\" }",
        ),
    ));
    let text = succeeds(&config.show("alpha/aria"));
    assert!(text.contains("[rules.me"), "{text}");
}

#[test]
fn an_unknown_field_of_a_style() {
    // A theme takes `underline-color`, and a line rule does not.
    for field in ["colour", "underline-color"] {
        let config = game_rule(&styled("Aria", &format!("{{ {field} = \"red\" }}")));
        let path = format!("rules.chan.style.{field}");
        fails_naming(&config.list(), &["games/alpha.toml", &path]);
    }
}

#[test]
fn a_bad_color_of_a_style() {
    let config = Config::base().file(
        "characters/alpha/aria.toml",
        &rule("me", &styled("Aria", "{ fg = \"gold\" }")),
    );
    fails_naming(
        &config.list(),
        &["characters/alpha/aria.toml", "rules.me.style.fg"],
    );
}

#[test]
fn an_index_past_the_last_color() {
    refuses_style("{ bg = 256 }", "rules.me.style.bg");
}

#[test]
fn an_attribute_that_is_no_boolean() {
    refuses_style("{ bold = \"yes\" }", "rules.me.style.bold");
}

#[test]
fn a_reset_that_is_no_boolean() {
    refuses_style("{ reset = 1 }", "rules.me.style.reset");
}

#[test]
fn a_style_on_no_text() {
    refuses_style("{ bold = true, on = true }", "rules.me.style.on");
}

#[test]
fn a_style_that_sets_nothing() {
    refuses_style("{ on = \"line\" }", "rules.me.style");
}

#[test]
fn a_style_that_is_no_table() {
    refuses_style("\"red\"", "rules.me.style");
}

#[test]
fn a_style_on_a_capture() {
    let fields = styled("^Player Name", "{ fg = \"cyan\" }");
    let config = Config::base().file(
        "games/alpha.toml",
        &game(
            &[],
            &rule(
                "who",
                &format!("{fields}\nuntil = 'connected\\.$'\nstream = \"who\""),
            ),
        ),
    );
    fails_naming(
        &config.list(),
        &["games/alpha.toml", "rules.who.style", "until"],
    );
}

#[test]
fn a_style_changes_no_stream() {
    let config = with_rules(&rule("me", &styled("Aria", "{ bold = true }")));
    assert_eq!(
        match_lines(&config, &["Aria waves."]),
        "main\tAria waves.\n"
    );
}

/// A pattern that passes the backtrack limit gives an error in the check for the streams, so the
/// empty stderr shows that this check does not run the pattern of a rule with only a style.
#[test]
fn a_slow_style_gives_no_error_for_the_streams() {
    let config = with_rules(&rule("slow", &styled("^(a|aa)+\\1b", "{ bold = true }")));
    let line = "a".repeat(40);
    let output = matched(&config, "alpha/aria", &[&line]);
    assert_eq!(
        (succeeds(&output), stderr(&output)),
        (format!("main\t{line}\n"), String::new())
    );
}

#[test]
fn styles_of_two_rules() {
    let rules = rule("b", &styled("Aria", "{ bold = true }"))
        + &rule("a", &styled("Hi", "{ fg = \"red\" }"));
    let output = match_styles(&with_rules(&rules), &["Hi Aria", "Bob"]);
    assert_eq!(
        succeeds(&output),
        "b 3-7 bold, a 0-2 fg=red\tHi Aria\n\tBob\n"
    );
}

#[test]
fn styles_of_a_slow_pattern() {
    let config = with_rules(&rule("slow", &styled("^(a|aa)+\\1b", "{ bold = true }")));
    let line = "a".repeat(40);
    let output = match_styles(&config, &[&line, &line]);
    let error = stderr(&output);
    assert_eq!(succeeds(&output), format!("\t{line}\n").repeat(2));
    assert_eq!(error.lines().count(), 1, "{error}");
    for part in ["slow", "backtrack limit"] {
        assert!(error.contains(part), "stderr names {part}: {error}");
    }
}

#[test]
fn styles_and_names_conflict() {
    let config = Config::base();
    for flag in ["--names", "--pages"] {
        let args = ["world", "match", "alpha/aria", "--styles", flag];
        let output = mu_with(&[&args[..], &["--config", config.arg()]].concat(), &[]);
        let error = stderr(&output);
        assert_eq!(output.status.code(), Some(2), "{error}");
        assert!(
            error.contains("--styles") && error.contains(flag),
            "{error}"
        );
    }
}

#[test]
fn each_kind_of_field_of_a_style() {
    let style = "{ reset = true, fg = \"#e5c07b\", bg = 17, bold = true, underline = false }";
    assert_eq!(
        styles(&rule("me", &styled("Aria", style)), &["Hi Aria"]),
        ["me 3-7 reset fg=#e5c07b bg=17 bold underline=false"]
    );
}

#[test]
fn styles_count_characters() {
    assert_eq!(
        styles(
            &rule("me", &styled("Aria", "{ bold = true }")),
            &["é \u{1b}[31mAria\u{1b}[0m"]
        ),
        ["me 2-6 bold"]
    );
}

#[test]
fn a_style_on_each_match() {
    assert_eq!(
        styles(
            &rule("me", &styled(r"\bAria\b", "{ bold = true }")),
            &["Aria waves to Aria, not to Ariadne."]
        ),
        ["me 0-4 bold, me 14-18 bold"]
    );
}

#[test]
fn a_style_on_the_line() {
    assert_eq!(
        styles(
            &rule("me", &styled("Aria", "{ on = \"line\", bg = \"blue\" }")),
            &["Hi, Aria and Aria", "Hi, Bob"]
        ),
        ["me 0-17 bg=blue", ""]
    );
}

#[test]
fn a_style_on_a_line_with_no_match_text() {
    assert_eq!(
        styles(
            &rule("x", &styled("^", "{ on = \"line\", bold = true }")),
            &["Hi", ""]
        ),
        ["x 0-2 bold", ""]
    );
}

#[test]
fn a_style_on_a_group() {
    let style = "{ on = \"who\", italic = true }";
    assert_eq!(
        styles(
            &rule("page", &styled(r"(?<who>\w+) pages: ", style)),
            &["Bob pages: hi"]
        ),
        ["page 0-3 italic"]
    );
}

#[test]
fn a_style_on_a_group_with_no_part() {
    assert_eq!(
        styles(
            &rule("x", &styled("(?<a>one)|two", "{ on = \"a\", bold = true }")),
            &["two one"]
        ),
        ["x 4-7 bold"]
    );
}

#[test]
fn a_style_on_an_empty_match() {
    assert_eq!(
        styles(&rule("x", &styled("a*", "{ bold = true }")), &["baab"]),
        ["x 1-3 bold"]
    );
}

#[test]
fn a_style_on_an_unknown_group() {
    let style = "{ on = \"whom\", bold = true }";
    let config = with_rules(&rule("page", &styled(r"(?<who>\w+) pages: ", style)));
    fails_naming(
        &config.list(),
        &["global.toml", "rules.page.style.on", "whom"],
    );
}

#[test]
fn a_stop_before_a_style() {
    let config = with_rules(&rule("me", &styled("Aria", "{ bold = true }"))).file(
        "characters/alpha/aria.toml",
        &rule("quiet", "pattern = '^\\[Public\\]'\nstop = true"),
    );
    let text = succeeds(&match_styles(&config, &["[Public] Aria", "Aria"]));
    assert_eq!(first_fields(&text), ["", "me 0-4 bold"]);
}

#[test]
fn a_stop_with_a_style() {
    let first = styled("Aria", "{ bold = true }") + "\nstop = true";
    let rules = rule("a", &first) + &rule("b", &styled("Aria", "{ fg = \"red\" }"));
    assert_eq!(styles(&rules, &["Aria"]), ["a 0-4 bold"]);
}

#[test]
fn a_stop_of_a_capture_and_a_style() {
    let rules = rule("who", "pattern = '^WHO'\nuntil = '^End'\nstop = true")
        + &rule("me", &styled("Aria", "{ bold = true }"));
    assert_eq!(styles(&rules, &["WHO Aria", "Aria"]), ["", "me 0-4 bold"]);
}

#[test]
fn a_style_after_the_cut() {
    let line = "a".repeat(8191) + "bb";
    assert_eq!(
        styles(&rule("end", &styled("b", "{ bold = true }")), &[&line]),
        ["end 8191-8192 bold"]
    );
}

// The action `notify` of a line rule, and the flag `--notify` of `mu world match`.

/// `mu world match alpha/aria --notify --config <dir>` with `lines` on stdin.
fn match_notify(config: &Config, lines: &[&str]) -> Output {
    let input = lines.join("\n") + "\n";
    let args = ["world", "match", "alpha/aria", "--notify"];
    mu_stdin(
        &[&args[..], &["--config", config.arg()]].concat(),
        &[],
        input.as_bytes(),
    )
}

/// The first field of each line that `mu world match --notify` prints for `lines`, with the
/// `rules` in `global.toml`.
#[track_caller]
fn ways(rules: &str, lines: &[&str]) -> Vec<String> {
    let text = succeeds(&match_notify(&with_rules(rules), lines));
    first_fields(&text).into_iter().map(str::to_owned).collect()
}

/// Asserts that a rule `chan` of the game `alpha` with the TOML value `notify` fails, and that the
/// error holds `part`.
#[track_caller]
fn refuses_notify(notify: &str, part: &str) {
    let config = game_rule(&format!("pattern = \"x\"\nnotify = {notify}"));
    fails_naming(
        &config.list(),
        &["games/alpha.toml", "rules.chan.notify", part],
    );
}

#[test]
fn a_rule_with_only_notify_loads() {
    let config = with_rules(&rule("me", "pattern = 'Aria'\nnotify = \"bell\""));
    let text = succeeds(&config.show("alpha/aria"));
    let table: toml::Table = text.parse().expect("show prints TOML");
    assert_eq!(
        table["rules"]["me"]["notify"].as_str(),
        Some("bell"),
        "{text}"
    );
}

#[test]
fn an_unknown_way() {
    refuses_notify("[\"bell\", \"sound\"]", "sound");
}

#[test]
fn an_empty_list_of_ways() {
    refuses_notify("[]", "notice, bell, desktop");
}

#[test]
fn a_way_that_is_no_word() {
    refuses_notify("true", "string");
}

#[test]
fn match_notify_one_word() {
    let config = with_rules(&rule("me", "pattern = 'Aria'\nnotify = \"bell\""));
    assert_eq!(
        succeeds(&match_notify(&config, &["Hi Aria"])),
        "bell\tHi Aria\n"
    );
}

#[test]
fn match_notify_a_word_two_times() {
    let rules = rule(
        "me",
        "pattern = 'Aria'\nnotify = [\"desktop\", \"notice\", \"desktop\"]",
    );
    assert_eq!(ways(&rules, &["Hi Aria"]), ["notice,desktop"]);
}

#[test]
fn match_notify_two_rules() {
    let rules = rule("me", "pattern = 'Aria'\nnotify = \"desktop\"")
        + &rule("hi", "pattern = '^Hi'\nnotify = [\"desktop\", \"notice\"]");
    assert_eq!(ways(&rules, &["Hi Aria"]), ["notice,desktop"]);
}

#[test]
fn match_notify_two_rules_with_different_ways() {
    let rules = rule("me", "pattern = 'Aria'\nnotify = \"bell\"")
        + &rule("hi", "pattern = '^Hi'\nnotify = [\"desktop\", \"notice\"]");
    assert_eq!(ways(&rules, &["Hi Aria"]), ["notice,bell,desktop"]);
}

#[test]
fn match_notify_after_a_stop() {
    let rules = rule("bob", "pattern = '^Bob'\nnotify = \"notice\"\nstop = true")
        + &rule("me", "pattern = 'Aria'\nnotify = \"bell\"");
    assert_eq!(
        ways(&rules, &["Bob waves to Aria.", "Hi Aria"]),
        ["notice", "bell"]
    );
}

#[test]
fn a_rule_with_only_notify_changes_no_stream() {
    let config = with_rules(&rule("me", "pattern = 'Aria'\nnotify = \"bell\""));
    assert_eq!(match_lines(&config, &["Hi Aria"]), "main\tHi Aria\n");
}

#[test]
fn match_notify_a_capture() {
    let rules = rule(
        "who",
        "pattern = '^Player Name'\nuntil = '^End'\nnotify = \"bell\"",
    );
    assert_eq!(
        ways(&rules, &["Player Name", "Aria", "End"]),
        ["bell", "", ""]
    );
}

#[test]
fn match_notify_in_order() {
    let config = with_rules(&rule(
        "me",
        "pattern = 'Aria'\nnotify = [\"desktop\", \"bell\", \"notice\"]",
    ));
    assert_eq!(
        succeeds(&match_notify(&config, &["Hi Aria", "Hi Bob"])),
        "notice,bell,desktop\tHi Aria\n\tHi Bob\n"
    );
}

#[test]
fn match_notify_a_slow_pattern() {
    let config = with_rules(&rule("slow", "pattern = '^(a|aa)+\\1b'\nnotify = \"bell\""));
    let line = "a".repeat(40);
    let output = match_notify(&config, &[&line]);
    let error = stderr(&output);
    assert_eq!(succeeds(&output), format!("\t{line}\n"));
    // On a busy machine, the match also takes too long, which gives a second warning.
    let limits = error
        .lines()
        .filter(|each| each.contains("slow") && each.contains("backtrack limit"));
    assert_eq!(limits.count(), 1, "{error}");
}

#[test]
fn match_notify_with_another_flag() {
    let config = Config::base();
    for flag in ["--styles", "--names", "--pages"] {
        let args = ["world", "match", "alpha/aria", "--notify", flag];
        let output = mu_with(&[&args[..], &["--config", config.arg()]].concat(), &[]);
        let error = stderr(&output);
        assert_eq!(output.status.code(), Some(2), "{error}");
        assert!(
            error.contains("--notify") && error.contains(flag),
            "{error}"
        );
    }
}
