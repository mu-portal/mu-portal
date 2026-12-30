//! `mu world import beipmu` on the binary, with a real server. The files and their passwords are
//! made up.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};

use mu_core::tls::Fingerprint;
use mu_fake_server::certificates::{GameTls, Signed, params, self_signed};
use mu_fake_server::{Listening, Script, ScriptedGame};
use support::process::{BOUND, ServerBuilder, ServerProcess, named, server_url, wait_until};
use support::{ConfigDir, files_under, game, lines_of, mu_command, mu_with, stderr, stdout};

mod support;

const PASSWORD: &str = "made-up-pw";

/// The base character: a login with placeholders.
const ARIA: &str = "Aria\n{\nConnect=\"connect %NAME% %PASSWORD%\"\nPassword=\"made-up-pw\"\n}";

/// A server of a `BeipMU` file: its name, the lines of the server, and its characters.
fn server_of(name: &str, host: &str, more: &str, characters: &str) -> String {
    format!("\"{name}\"\n{{\nHost=\"{host}\"\n{more}\nCharacters\n{{\n{characters}\n}}\n}}\n")
}

/// A `BeipMU` file with `servers`, written into its own directory.
fn config(servers: &[String]) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("Config.txt");
    let text = format!(
        "Version=329\nConnections\n{{\nShortcuts\n{{\n{}}}\n}}\n",
        servers.concat()
    );
    fs::write(&file, text).unwrap();
    (dir, file)
}

/// The file with the server `Alpha MUSH` on `mux.example.org:4201` with `characters`.
fn base(characters: &str) -> (tempfile::TempDir, PathBuf) {
    config(&[server_of(
        "Alpha MUSH",
        "mux.example.org:4201",
        "",
        characters,
    )])
}

fn serving(dir: &Path) -> ServerBuilder {
    ServerBuilder::new().arg("--config").arg(dir)
}

/// Runs `mu world import beipmu <file> <flags>` on the server, with stdin of exactly `input`.
async fn import(server: &ServerProcess, file: &Path, flags: &[&str], input: &str) -> Output {
    use tokio::io::AsyncWriteExt as _;

    let url = server_url(server.socket());
    let mut args = vec!["world", "import", "beipmu", file.to_str().unwrap()];
    args.extend(flags);
    args.extend(["--server", url.as_str()]);
    let mut command = tokio::process::Command::from(mu_command(&args, &[]));
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().unwrap();
    let mut stdin = child.stdin.take().unwrap();
    // An import that asks nothing can end before it reads stdin.
    let _ = stdin.write_all(input.as_bytes()).await;
    drop(stdin);
    child.wait_with_output().await.unwrap()
}

/// `mu world show <world>` on the files of `dir`, with no server.
fn show(dir: &Path, name: &str) -> String {
    let output = mu_with(
        &["world", "show", name, "--config", dir.to_str().unwrap()],
        &[],
    );
    support::succeeded(&output);
    stdout(&output)
}

fn read(dir: &Path, path: &str) -> String {
    fs::read_to_string(dir.join(path)).unwrap()
}

/// Each file under `dir` and its text, as one text.
fn all_files(dir: &Path) -> String {
    let mut text = String::new();
    for path in files_under(dir) {
        let path = dir.join(path);
        let file = fs::read_to_string(&path).unwrap_or_default();
        let _ = write!(text, "{}\n{file}", path.display());
    }
    text
}

fn ok(output: &Output) {
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}\n{}",
        stderr(output),
        support::ended(output)
    );
}

/// Asserts that `text` holds each of `parts`.
fn holds(text: &str, parts: &[&str]) {
    for part in parts {
        assert!(text.contains(part), "{part} in {text}");
    }
}

/// Connects `world`, and waits until `game` got `line`.
async fn logs_in(server: &ServerProcess, game: &ScriptedGame, world: &str, line: &str) {
    server
        .client()
        .connect(&named(&server.client(), world).await)
        .await
        .unwrap();
    let got = game.wait_reads(|reads| lines_of(reads).iter().any(|read| read == line));
    wait_until(BOUND, "the login at the game", got).await;
}

#[tokio::test]
async fn no_output_and_no_file_holds_a_password() {
    let (game, listening) = game().await;
    // One character with a login, and characters that between them give each reason of no login
    // and of no anti-idle line.
    let characters = format!(
        "{ARIA}\nBryn\n{{\nConnect=\"connect %NAME% %PASSWORD%\"\n}}\n\
         Cara\n{{\nConnect=\"hello there made-up-pw words\"\nPassword=\"made-up-pw\"\n\
         IdleEnabled=true\nIdleString=\"say made-up-pw\"\n}}\n\
         Dana\n{{\nPassword=\"made-up-pw\"\nIdleEnabled=true\n\
         IdleString=\"made-up-pw\\r\\n@@\"\n}}\n\
         Erin\n{{\nIdleEnabled=true\n}}\n\
         Finn\n{{\nIdleEnabled=true\nIdleString=\"@@\"\nIdleTimeout=1441\n}}\n\
         Gale\n{{\nConnect=\"connect %NAME% made-up-pw\nIdleEnabled=true\n\
         IdleString=\"say made-up-pw\n}}\n\
         \"\"\n{{\nConnect=\"connect %NAME% %PASSWORD%\"\nPassword=\"made-up-pw\"\n}}"
    );
    let (_file_dir, file) = config(&[server_of(
        "Alpha MUSH",
        &format!("127.0.0.1:{}", listening.addr().port()),
        "",
        &characters,
    )]);
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let output = import(&server, &file, &[], "").await;
    ok(&output);
    assert_eq!(
        stdout(&output),
        "alpha-mush/aria: added\nalpha-mush/bryn: added\nalpha-mush/cara: added\n\
         alpha-mush/dana: added\nalpha-mush/erin: added\nalpha-mush/finn: added\n\
         alpha-mush/gale: added\nalpha-mush/character: added\n"
    );
    holds(
        &stderr(&output),
        &[
            "alpha-mush/bryn: logs in by hand: the character has no stored password",
            "alpha-mush/cara: logs in by hand: no line of the connect string has a form",
            "alpha-mush/cara: the anti-idle line is not imported: it holds the password",
            "alpha-mush/dana: logs in by hand: the connect string is empty",
            "alpha-mush/dana: the anti-idle line is not imported: it has a line break",
            "alpha-mush/erin: the anti-idle line is not imported: it is empty",
            "alpha-mush/finn: the anti-idle line is not imported: its time is no number or over 1440",
            "alpha-mush/gale: logs in by hand: the connect string is not text that the import can read",
            "alpha-mush/gale: the anti-idle line is not imported: it is not text that the import can read",
            "alpha-mush/character: logs in by hand: the character has no name",
        ],
    );
    let shown = show(dir.path(), "alpha-mush/aria");
    holds(
        &shown,
        &[
            "host = \"127.0.0.1\"",
            "name = \"Aria\"",
            "template = \"connect {login} {password}\"",
            "secret = \"keychain:",
        ],
    );
    holds(
        &read(dir.path(), "games/alpha-mush.toml"),
        &["extends = \"tinymux\""],
    );
    for text in [
        all_files(dir.path()),
        stdout(&output),
        stderr(&output),
        server.stderr().join("\n"),
    ] {
        assert!(!text.contains(PASSWORD), "{text}");
    }
    logs_in(&server, &game, "alpha-mush/aria", "connect Aria made-up-pw").await;
}

#[tokio::test]
async fn the_login_of_beipmu_wins_over_the_template_of_the_type() {
    let (_file_dir, file) = base(ARIA);
    let dir = ConfigDir::empty().file(
        "types/mytype.toml",
        "extends = \"tinymux\"\n[login]\ntemplate = \"login {login} {password}\"\n",
    );
    let server = serving(dir.path()).start().await;
    ok(&import(&server, &file, &["--type", "mytype"], "").await);
    holds(
        &show(dir.path(), "alpha-mush/aria"),
        &["template = \"connect {login} {password}\""],
    );
}

#[tokio::test]
async fn each_setting_of_a_server_and_a_character() {
    let (_file_dir, file) = config(&[
        server_of(
            "Alpha MUSH",
            "mux.example.org:4201",
            "Encoding=UTF8",
            "Aria\n{\nConnect=\"/delay 3s \\\"connect %NAME% %PASSWORD%\\\"\\r\\n+who\"\n\
             Password=\"made-up-pw\"\nConnectAtStartup=true\nIdleEnabled=true\nIdleTimeout=15\n\
             IdleString=\"@@\"\n}\nBryn\n{\nConnect=\"co \\\"Moth Person\\\" literal-pw\"\n}\n\
             Guest.Connect=\"connect guest\"\n\
             Odd.Connect=\"hello there my secret words\"",
        ),
        server_of(
            "alpha-mush",
            "old.example.org:23",
            "Encoding=CP437",
            "Aria.Info=\"\"",
        ),
        server_of("4 Winds", "winds.example.org:23", "", "Aria.Info=\"\""),
        server_of("Nobody", "nobody.example.org:23", "", ""),
        server_of("Bad Host", "yarn://somewhere:23", "", "Aria.Info=\"\""),
    ]);
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let output = import(&server, &file, &["--type", "pennmush"], "").await;
    ok(&output);
    for name in [
        "alpha-mush/aria",
        "alpha-mush/bryn",
        "alpha-mush/guest",
        "alpha-mush/odd",
        "alpha-mush-2/aria",
        "g-4-winds/aria",
    ] {
        holds(&stdout(&output), &[&format!("{name}: added")]);
    }
    holds(
        &stderr(&output),
        &[
            "alpha-mush/aria: the delay",
            "alpha-mush/aria: 1 line of the connect string is not imported",
            "alpha-mush/guest: logs in by hand",
            "alpha-mush/odd: logs in by hand",
            "server \"alpha-mush\": mu has no character set CP437",
            "server \"Nobody\": no character",
            "server \"Bad Host\": Host",
        ],
    );
    for hidden in ["+who", "secret words", "literal-pw", PASSWORD] {
        assert!(!stderr(&output).contains(hidden), "{hidden}");
        assert!(!all_files(dir.path()).contains(hidden), "{hidden}");
    }
    holds(
        &read(dir.path(), "games/alpha-mush.toml"),
        &["extends = \"pennmush\"", "charset = \"utf-8\""],
    );
    holds(
        &read(dir.path(), "games/alpha-mush-2.toml"),
        &["charset = \"iso-8859-1\""],
    );
    let aria = show(dir.path(), "alpha-mush/aria");
    holds(
        &aria,
        &[
            "autoconnect = true",
            "mode = \"idle\"",
            "command = \"@@\"",
            "seconds = 900",
        ],
    );
    holds(
        &read(dir.path(), "characters/alpha-mush/bryn.toml"),
        &[
            "name = \"Moth Person\"",
            "template = 'co \"{login}\" {password}'",
        ],
    );
    assert_eq!(read(dir.path(), "characters/alpha-mush/guest.toml"), "");
}

#[tokio::test]
async fn a_second_import_changes_nothing() {
    let (_file_dir, file) = base(ARIA);
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    ok(&import(&server, &file, &[], "").await);
    let before = all_files(dir.path());
    let output = import(&server, &file, &[], "").await;
    ok(&output);
    assert_eq!(stdout(&output), "alpha-mush/aria: exists, not changed\n");
    assert_eq!(all_files(dir.path()), before);
}

#[tokio::test]
async fn a_game_that_exists_keeps_its_settings() {
    let (_file_dir, file) = base(ARIA);
    let game = "extends = \"pennmush\"\nhost = \"mux.example.org\"\nport = 4201\n";
    let dir = ConfigDir::empty().file("games/alpha-mush.toml", game);
    let server = serving(dir.path()).start().await;
    ok(&import(&server, &file, &[], "").await);
    assert_eq!(read(dir.path(), "games/alpha-mush.toml"), game);
    show(dir.path(), "alpha-mush/aria");
}

/// A TLS game file with no pin, for a game whose certificate the roots reject. A new game would
/// ask for a pin, but a game that exists keeps its file and asks nothing.
#[tokio::test]
async fn a_tls_game_that_exists_asks_no_pin() {
    let signed = self_signed(params(&["127.0.0.1"], None));
    let (_game, listening, _file_dir, file) = tls_game(&signed, ARIA).await;
    let game = format!(
        "extends = \"pennmush\"\nhost = \"127.0.0.1\"\nport = {}\n\n[tls]\nenabled = true\n",
        listening.addr().port()
    );
    let dir = ConfigDir::empty().file("games/alpha-mush.toml", &game);
    let server = serving(dir.path()).start().await;
    let output = import(&server, &file, &[], "y\n").await;
    ok(&output);
    assert!(
        !stderr(&output).contains("Type y or yes"),
        "{}",
        stderr(&output)
    );
    assert_eq!(stdout(&output), "alpha-mush/aria: added\n");
    assert_eq!(read(dir.path(), "games/alpha-mush.toml"), game);
}

#[tokio::test]
async fn a_game_that_exists_with_another_address_takes_no_world() {
    let (_file_dir, file) = base(ARIA);
    let dir = ConfigDir::empty().file(
        "games/alpha-mush.toml",
        "extends = \"tinymux\"\nhost = \"other.example.org\"\nport = 4201\n",
    );
    let server = serving(dir.path()).start().await;
    let output = import(&server, &file, &[], "").await;
    assert_eq!(output.status.code(), Some(1), "{}", support::ended(&output));
    holds(&stderr(&output), &["games/alpha-mush.toml", "host"]);
    assert!(!dir.path().join("characters/alpha-mush/aria.toml").exists());
}

#[tokio::test]
async fn a_password_that_the_server_refuses_leaves_the_other_worlds() {
    let (_file_dir, file) = base(
        "Aria\n{\nConnect=\"connect %NAME% %PASSWORD%\"\nPassword=\"**\"\n}\n\
         Bryn\n{\nConnect=\"connect %NAME% %PASSWORD%\"\nPassword=\"made-up-pw\"\n}",
    );
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let output = import(&server, &file, &[], "").await;
    assert_eq!(output.status.code(), Some(1), "{}", support::ended(&output));
    assert_eq!(stdout(&output), "alpha-mush/bryn: added\n");
    holds(&stderr(&output), &["alpha-mush/aria"]);
}

#[tokio::test]
async fn a_file_that_does_not_parse_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("Config.txt");
    fs::write(&file, "Version=329\nmade-up-pw is here\n").unwrap();
    let conf = ConfigDir::empty();
    let server = serving(conf.path()).start().await;
    let output = import(&server, &file, &[], "").await;
    assert_eq!(output.status.code(), Some(1), "{}", support::ended(&output));
    holds(&stderr(&output), &["line 2"]);
    assert!(!stderr(&output).contains(PASSWORD));
    assert_eq!(all_files(conf.path()), "");
}

#[tokio::test]
async fn what_the_import_leaves_is_counted() {
    let (_file_dir, file) = config(&[server_of(
        "Alpha MUSH",
        "mux.example.org:4201",
        "Triggers\n{\n{\nDescription=\"hidden words\"\n}\n{\n}\n}\nAliases\n{\n{\n}\n}",
        "Aria\n{\nPuppets\n{\nPip\n{\n}\n}\n}",
    )]);
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let output = import(&server, &file, &[], "").await;
    ok(&output);
    holds(&stderr(&output), &["2 triggers", "1 alias", "1 puppet"]);
    assert!(!stderr(&output).contains("hidden words"));
}

/// The test runs where `MU_KEYCHAIN` alone gives the server a store: macOS always has one.
#[cfg(not(target_os = "macos"))]
#[tokio::test]
async fn a_server_that_cannot_store_takes_nothing() {
    let (_file_dir, file) = base(ARIA);
    let dir = ConfigDir::empty();
    let server = serving(dir.path())
        .env("MU_KEYCHAIN", None::<&str>)
        .start()
        .await;
    let output = import(&server, &file, &[], "").await;
    assert_eq!(output.status.code(), Some(1), "{}", support::ended(&output));
    holds(
        &stderr(&output),
        &["cannot store a password", "nothing is imported"],
    );
    assert_eq!(all_files(dir.path()), "");
}

#[test]
fn a_dry_run_reaches_no_server_and_writes_nothing() {
    let (_file_dir, file) = base(ARIA);
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("s.sock");
    let output = mu_with(
        &[
            "world",
            "import",
            "beipmu",
            file.to_str().unwrap(),
            "--dry-run",
            "--server",
            &server_url(&socket),
        ],
        &[],
    );
    ok(&output);
    assert_eq!(
        stdout(&output),
        "alpha-mush/aria: mux.example.org:4201, iso-8859-1, login\n"
    );
    assert!(!stderr(&output).contains(PASSWORD));
    assert!(!socket.exists());
}

/// A TLS game on `127.0.0.1` with the certificate `signed`, and a file with the characters
/// `characters` of it.
async fn tls_game(
    signed: &Signed,
    characters: &str,
) -> (ScriptedGame, Listening, tempfile::TempDir, PathBuf) {
    let game = ScriptedGame::new(Script::new());
    let listening = game
        .listen_tls(GameTls::new(signed).config())
        .await
        .unwrap();
    let (dir, file) = config(&[server_of(
        "Alpha MUSH",
        &format!("127.0.0.1:{}", listening.addr().port()),
        "TLS=true",
        characters,
    )]);
    (game, listening, dir, file)
}

#[tokio::test]
async fn a_yes_pins_the_certificate_and_the_world_connects() {
    let signed = self_signed(params(&["127.0.0.1"], None));
    let fingerprint = Fingerprint::of(&signed.der).to_string();
    let two = format!("{ARIA}\nBryn.Info=\"\"");
    let (game, listening, _file_dir, file) = tls_game(&signed, &two).await;
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let output = import(&server, &file, &[], "y\n").await;
    ok(&output);
    let address = format!("127.0.0.1:{}", listening.addr().port());
    holds(&stderr(&output), &[&fingerprint, &address]);
    assert_eq!(stderr(&output).matches("Type y or yes").count(), 1);
    holds(
        &read(dir.path(), "games/alpha-mush.toml"),
        &["enabled = true", &format!("pin = \"{fingerprint}\"")],
    );
    logs_in(&server, &game, "alpha-mush/aria", "connect Aria made-up-pw").await;
}

#[tokio::test]
async fn no_answer_leaves_no_pin() {
    let signed = self_signed(params(&["127.0.0.1"], None));
    for input in ["", "n\n", "\n"] {
        let (_game, _listening, _file_dir, file) = tls_game(&signed, ARIA).await;
        let dir = ConfigDir::empty();
        let server = serving(dir.path()).start().await;
        let output = import(&server, &file, &[], input).await;
        ok(&output);
        holds(&stderr(&output), &["cannot connect until you pin"]);
        assert!(!read(dir.path(), "games/alpha-mush.toml").contains("pin"));
        show(dir.path(), "alpha-mush/aria");
    }
}

#[tokio::test]
async fn a_certificate_of_another_name_is_not_asked() {
    let signed = self_signed(params(&["mux.example.org"], None));
    let (_game, _listening, _file_dir, file) = tls_game(&signed, ARIA).await;
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let output = import(&server, &file, &[], "y\n").await;
    ok(&output);
    holds(&stderr(&output), &["cannot connect"]);
    assert!(!stderr(&output).contains("Type y or yes"));
    assert!(!read(dir.path(), "games/alpha-mush.toml").contains("pin"));
}

#[tokio::test]
async fn a_tls_game_that_does_not_answer_is_added_unchecked() {
    let refused = mu_fake_server::RefusedPort::new().unwrap();
    let port = refused.port();
    let (_file_dir, file) = config(&[server_of(
        "Alpha MUSH",
        &format!("127.0.0.1:{port}"),
        "TLS=true",
        ARIA,
    )]);
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let output = import(&server, &file, &[], "y\n").await;
    ok(&output);
    holds(&stderr(&output), &["not checked"]);
    assert!(!read(dir.path(), "games/alpha-mush.toml").contains("pin"));
}

/// The count of the warnings on stderr that end with `text`.
fn warned(output: &Output, text: &str) -> usize {
    stderr(output)
        .lines()
        .filter(|line| line.ends_with(&format!(": warning: {text}")))
        .count()
}

/// `mu world import beipmu <file> <flags>` with no server at a socket that does not exist.
fn import_alone(file: &Path, flags: &[&str]) -> (Output, PathBuf, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("s.sock");
    let url = server_url(&socket);
    let mut args = vec!["world", "import", "beipmu", file.to_str().unwrap()];
    args.extend(flags);
    args.extend(["--server", url.as_str()]);
    (mu_with(&args, &[]), socket, dir)
}

#[tokio::test]
async fn an_excluded_world_is_not_added() {
    let (_file_dir, file) = base(&format!("{ARIA}\nUnnamed.Info=\"\""));
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let output = import(&server, &file, &["--exclude", "unnamed"], "").await;
    ok(&output);
    assert_eq!(stdout(&output), "alpha-mush/aria: added\n");
    assert_eq!(warned(&output, "left out by the filter: 1 world"), 1);
    assert!(
        !dir.path()
            .join("characters/alpha-mush/unnamed.toml")
            .exists()
    );
}

#[tokio::test]
async fn include_and_exclude_choose_the_worlds() {
    let two = "Aria.Info=\"\"\nBryn.Info=\"\"";
    let (_file_dir, file) = config(&[
        server_of("Alpha MUSH", "mux.example.org:4201", "", two),
        server_of("Beta MUSH", "beta.example.org:4201", "", two),
    ]);
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let flags = [
        "--include",
        "^alpha",
        "--include",
        "/bryn$",
        "--exclude",
        "^beta",
    ];
    let output = import(&server, &file, &flags, "").await;
    ok(&output);
    assert_eq!(
        stdout(&output),
        "alpha-mush/aria: added\nalpha-mush/bryn: added\n"
    );
    assert_eq!(warned(&output, "left out by the filter: 2 worlds"), 1);
}

#[tokio::test]
async fn a_world_that_is_left_out_is_not_named() {
    let signed = self_signed(params(&["127.0.0.1"], None));
    let fingerprint = Fingerprint::of(&signed.der).to_string();
    let game = ScriptedGame::new(Script::new());
    let listening = game
        .listen_tls(GameTls::new(&signed).config())
        .await
        .unwrap();
    let (_file_dir, file) = config(&[
        server_of(
            "Alpha MUSH",
            &format!("127.0.0.1:{}", listening.addr().port()),
            "TLS=true",
            "Aria\n{\nConnect=\"hello\"\n}",
        ),
        server_of("Beta MUSH", "beta.example.org:4201", "", "Aria.Info=\"\""),
        server_of("Gamma MUSH", "gamma.example.org:4201", "", "Cara.Info=\"\""),
    ]);
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    ok(&import(&server, &file, &["--include", "^beta"], "").await);
    let flags = ["--exclude", "^alpha-mush/", "--exclude", "^beta-mush/"];
    let output = import(&server, &file, &flags, "y\n").await;
    ok(&output);
    assert_eq!(stdout(&output), "gamma-mush/cara: added\n");
    let errors = stderr(&output);
    for text in [
        "alpha-mush",
        "beta-mush",
        fingerprint.as_str(),
        "Type y or yes",
    ] {
        assert!(!errors.contains(text), "{text} in {errors}");
    }
    assert!(!dir.path().join("games/alpha-mush.toml").exists());
}

#[test]
fn a_bad_pattern_stops_before_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("missing-config.txt");
    for flag in ["--include", "--exclude"] {
        let (output, _, _socket_dir) = import_alone(&missing, &[flag, "("]);
        assert_ne!(output.status.code(), Some(0), "{flag}");
        let errors = stderr(&output);
        assert!(
            errors.contains(&format!("{flag} \"(\" does not compile")),
            "{errors}"
        );
        assert!(!errors.contains("missing-config"), "{errors}");
    }
}

#[tokio::test]
async fn a_pattern_that_matches_nothing_warns() {
    let (_file_dir, file) = base(ARIA);
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let output = import(&server, &file, &["--exclude", "nobody"], "").await;
    ok(&output);
    assert_eq!(stdout(&output), "alpha-mush/aria: added\n");
    assert_eq!(warned(&output, "--exclude \"nobody\" matches no world"), 1);
    assert_eq!(warned(&output, "left out by the filter: 0 worlds"), 0);
}

#[test]
fn a_filter_that_leaves_out_every_world_reaches_no_server() {
    let (_file_dir, file) = base(ARIA);
    let (output, socket, _socket_dir) = import_alone(&file, &["--exclude", "."]);
    ok(&output);
    assert_eq!(stdout(&output), "");
    assert_eq!(warned(&output, "left out by the filter: 1 world"), 1);
    assert!(
        !stderr(&output).contains("holds no world"),
        "{}",
        stderr(&output)
    );
    assert!(!socket.exists());
}

#[test]
fn a_dry_run_shows_only_the_filtered_worlds() {
    let (_file_dir, file) = base(&format!("{ARIA}\nUnnamed.Info=\"\""));
    let (output, socket, _socket_dir) = import_alone(&file, &["--dry-run", "--exclude", "unnamed"]);
    ok(&output);
    assert_eq!(
        stdout(&output),
        "alpha-mush/aria: mux.example.org:4201, iso-8859-1, login\n"
    );
    assert_eq!(warned(&output, "left out by the filter: 1 world"), 1);
    assert!(!socket.exists());
}

#[test]
fn a_failed_match_warns_once() {
    let long = "a".repeat(60);
    let (_file_dir, file) = config(&[
        server_of(&long, "mux.example.org:4201", "", "Aria.Info=\"\""),
        server_of("Beta MUSH", "beta.example.org:4201", "", "Aria.Info=\"\""),
    ]);
    // The match of many `a` with no `b` passes the backtrack limit.
    let pattern = r"^(a|aa)+\1b";
    let (output, _, _socket_dir) = import_alone(&file, &["--dry-run", "--exclude", pattern]);
    ok(&output);
    assert_eq!(
        stdout(&output),
        "beta-mush/aria: beta.example.org:4201, iso-8859-1, no login\n"
    );
    let errors = stderr(&output);
    assert!(
        errors.contains(&format!("--exclude {pattern:?}: a match failed (")),
        "{errors}"
    );
    assert!(errors.contains("), so it counts as a match"), "{errors}");
    assert!(!errors.contains("matches no world"), "{errors}");
    assert_eq!(warned(&output, "left out by the filter: 1 world"), 1);
}
