//! The verb `mu layout` and the layout calls of the server, run on the built binary.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::Output;

use connectrpc::ErrorCode;
use connectrpc::client::{ClientConfig, Http2Connection};
use mu_client::SaveFrom;
use support::process::{ServerBuilder, ServerProcess, server_url};
use support::{BARE, ConfigDir, layout_file, mu_async, place_of, stderr, stdout};

mod support;

/// Starts a server over `dir` and waits until it serves.
async fn start(dir: &Path) -> ServerProcess {
    ServerBuilder::new().arg("--config").arg(dir).start().await
}

/// Runs `mu layout` with `args` on `server`.
async fn layout(server: &ServerProcess, args: &[&str]) -> Output {
    let url = server_url(server.socket());
    let mut all = vec!["layout"];
    all.extend(args);
    all.extend(["--server", &url]);
    mu_async(&all, &[]).await
}

/// A configuration directory with the layout file `mine` of `lines`.
fn mine<S: AsRef<str>>(lines: &[S]) -> ConfigDir {
    ConfigDir::empty().file("clients/layouts/mine.toml", &layout_file(lines))
}

/// Starts a server over a directory with the bad layout file `mine` of `lines`, runs
/// `mu layout plan-show mine`, and asserts one line of stderr that holds each of `texts`, and the
/// exit status 1.
async fn bad_layout<S: AsRef<str>>(lines: &[S], texts: &[&str]) {
    let dir = mine(lines);
    let server = start(dir.path()).await;
    let output = layout(&server, &["plan-show", "mine"]).await;
    let stderr = stderr(&output);
    let matching: Vec<&str> = stderr
        .lines()
        .filter(|line| texts.iter().all(|text| line.contains(text)))
        .collect();
    assert!(
        matching.len() == 1 && output.status.code() == Some(1) && stdout(&output).is_empty(),
        "{stderr}"
    );
}

const FILE: &str = "clients/layouts/mine.toml";

#[tokio::test]
async fn one_built_in_layout() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let output = layout(&server, &["list"]).await;
    let text = stdout(&output);
    let names: Vec<&str> = text
        .lines()
        .filter(|line| {
            line.chars()
                .next()
                .is_some_and(|first| first.is_ascii_lowercase())
                && !line.contains('=')
        })
        .collect();
    assert_eq!(names, ["default (built-in)"], "{text}");
}

#[tokio::test]
async fn the_list_with_one_player_layout() {
    let dir = mine(&["output", "editor below main"]);
    let server = start(dir.path()).await;
    let output = layout(&server, &["list"]).await;
    let text = stdout(&output);
    let names: Vec<&str> = text
        .lines()
        .filter(|line| {
            line.chars()
                .next()
                .is_some_and(|first| first.is_ascii_lowercase())
                && !line.contains('=')
        })
        .collect();
    assert_eq!(names, ["default (built-in)", "mine"], "{text}");
    assert!(stderr(&output).is_empty(), "{}", stderr(&output));
}

#[tokio::test]
async fn the_list_with_a_bad_layout_file() {
    let dir = mine(&["output"]);
    let server = start(dir.path()).await;
    let output = layout(&server, &["list"]).await;
    assert!(!stdout(&output).contains("mine"), "{}", stdout(&output));
    let stderr = stderr(&output);
    let matching: Vec<&str> = stderr
        .lines()
        .filter(|line| line.contains(FILE) && line.contains("editor"))
        .collect();
    assert_eq!(matching.len(), 1, "{stderr}");
}

/// The row of the picture in `text` that holds `word`.
fn row_of(text: &str, word: &str) -> usize {
    text.lines()
        .position(|line| line.starts_with('│') && line.contains(word))
        .unwrap_or_else(|| panic!("no row of the picture holds {word}: {text}"))
}

#[tokio::test]
async fn the_picture_of_classic() {
    let dir = ConfigDir::empty().file(
        "clients/layouts/classic.toml",
        &layout_file(&["output", "tabs above main", "editor below main"]),
    );
    let server = start(dir.path()).await;
    let output = layout(&server, &["plan-show", "classic"]).await;
    let text = stdout(&output);
    for line in ["1. output", "2. tabs above main", "3. editor below main"] {
        assert!(text.lines().any(|each| each == line), "{text}");
    }
    assert!(
        row_of(&text, "tabs") < row_of(&text, "main")
            && row_of(&text, "main") < row_of(&text, "editor"),
        "{text}"
    );
}

#[tokio::test]
async fn the_picture_of_default() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let output = layout(&server, &["plan-show", "default"]).await;
    let text = stdout(&output);
    for line in [
        "1. output",
        "2. tabs above main",
        "3. editor below main",
        "4. statusline below editor",
        r#"quiet = ["sent"]"#,
    ] {
        assert!(text.lines().any(|each| each == line), "{text}");
    }
    let rows: Vec<usize> = ["tabs", "main", "editor", "statusline"]
        .iter()
        .map(|word| row_of(&text, word))
        .collect();
    assert!(rows.windows(2).all(|pair| pair[0] < pair[1]), "{text}");
}

#[tokio::test]
async fn the_numbers_of_the_lines() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let output = layout(&server, &["plan-show", "default"]).await;
    let text = stdout(&output);
    for line in [
        "1. output",
        "2. tabs above main",
        "3. editor below main",
        "4. statusline below editor",
    ] {
        assert!(text.lines().any(|each| each == line), "{text}");
    }
}

#[tokio::test]
async fn a_layout_that_no_file_and_no_built_in_has() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let output = layout(&server, &["plan-show", "gone"]).await;
    assert!(
        output.status.code() == Some(1) && stderr(&output).contains("gone"),
        "{}",
        stderr(&output)
    );
}

#[tokio::test]
async fn an_open_socket_directory() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let socket_dir = server.socket().parent().unwrap().to_owned();
    fs::set_permissions(&socket_dir, fs::Permissions::from_mode(0o755)).unwrap();
    let output = layout(&server, &["list"]).await;
    fs::set_permissions(&socket_dir, fs::Permissions::from_mode(0o700)).unwrap();
    assert!(
        output.status.code() == Some(1)
            && stdout(&output).is_empty()
            && stderr(&output).contains("0755"),
        "{}",
        stderr(&output)
    );
}

#[tokio::test]
async fn no_server() {
    let dir = support::process::private_tempdir();
    let socket = dir.path().join("s.sock");
    let url = server_url(&socket);
    let output = mu_async(&["layout", "list", "--server", &url], &[]).await;
    assert!(
        output.status.code() == Some(1) && !socket.exists(),
        "{}",
        stderr(&output)
    );
}

// The scenarios of a bad sentence.

#[tokio::test]
async fn an_unknown_block() {
    bad_layout(
        &["editor", "spawns above editor"],
        &[FILE, "line 2", "spawns"],
    )
    .await;
}

#[tokio::test]
async fn a_block_twice() {
    bad_layout(
        &["editor", "output above editor", "output at top"],
        &["line 3", "main", "`as`"],
    )
    .await;
}

#[tokio::test]
async fn a_block_that_is_not_placed_yet() {
    bad_layout(&["editor", "tabs above main"], &["line 2", "main"]).await;
}

#[tokio::test]
async fn no_editor() {
    bad_layout(&["output", "tabs above main"], &[FILE, "editor"]).await;
}

#[tokio::test]
async fn a_percent_out_of_range() {
    bad_layout(&["editor", "output above editor, 95%"], &["line 2", "95%"]).await;
}

#[tokio::test]
async fn too_many_lines() {
    bad_layout(&vec!["editor"; 33], &[FILE, "32"]).await;
}

#[tokio::test]
async fn anchors_that_are_not_neighbors() {
    bad_layout(
        &[
            "output",
            "tabs above main",
            "editor below main",
            "output as notices right of tabs and editor",
        ],
        &["line 4", "tabs", "editor"],
    )
    .await;
}

#[tokio::test]
async fn an_id_twice() {
    bad_layout(
        &[
            "editor",
            "output as main above editor",
            "output as main at right",
        ],
        &["line 3", "main", "give this block its own name"],
    )
    .await;
}

#[tokio::test]
async fn a_block_name_that_starts_with_a_digit() {
    bad_layout(
        &["output", "editor below main", "output as 9x right of main"],
        &["line 3", "a name starts with a letter from a to z"],
    )
    .await;
}

#[tokio::test]
async fn an_id_that_is_a_word_of_the_sentences() {
    bad_layout(
        &["editor", "output as above above editor"],
        &["line 2", "above"],
    )
    .await;
}

#[tokio::test]
async fn the_length_of_an_id() {
    let lines = |length: usize| {
        [
            "output".to_owned(),
            "editor below main".to_owned(),
            format!("output as {} right of main", "a".repeat(length)),
        ]
    };
    let dir = mine(&lines(64));
    let server = start(dir.path()).await;
    let output = layout(&server, &["plan-show", "mine"]).await;
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    bad_layout(&lines(65), &["line 3", "64"]).await;
}

#[tokio::test]
async fn the_editor_does_not_stack() {
    bad_layout(&["output", "editor with main"], &[FILE, "line 2", "editor"]).await;
}

#[tokio::test]
async fn a_size_on_the_tabs() {
    bad_layout(
        &["editor", "tabs above editor, 3"],
        &[FILE, "line 2", "tabs"],
    )
    .await;
}

#[tokio::test]
async fn a_size_on_the_first_line() {
    bad_layout(&["output, 50%", "editor below main"], &["line 1"]).await;
}

#[tokio::test]
async fn nine_outputs() {
    let mut lines = vec!["editor".to_owned(), "output above editor".to_owned()];
    lines.extend((1..9).map(|number| format!("output as o{number} above editor")));
    bad_layout(&lines, &[FILE, "output"]).await;
}

#[tokio::test]
async fn a_second_editor_with_no_id() {
    bad_layout(&["editor", "editor above editor"], &["line 2", "editor"]).await;
}

#[tokio::test]
async fn five_editors() {
    let mut lines = vec!["editor".to_owned()];
    lines.extend((1..5).map(|number| format!("editor as e{number} above editor")));
    bad_layout(&lines, &[FILE, "editor"]).await;
}

// The streams of the outputs.

#[tokio::test]
async fn the_editor_alone() {
    bad_layout(&["editor"], &[FILE, "notices"]).await;
}

const NO_MAIN: &[&str] = &["output as side", "editor below side"];

#[tokio::test]
async fn no_main_output() {
    let tail = "[outputs.side]\nshow = [\"pages\", \"chan-*\", \"notices\"]";
    let output = show_file(&with_tail(NO_MAIN, tail)).await;
    let text = stdout(&output);
    assert!(output.status.success(), "{}", stderr(&output));
    for line in ["1. output as side", "2. editor below side"] {
        assert!(text.lines().any(|each| each == line), "{text}");
    }
}

#[tokio::test]
async fn no_main_output_and_no_output_of_the_notices() {
    let tail = "[outputs.side]\nshow = [\"pages\"]";
    bad_file(&with_tail(NO_MAIN, tail), &[FILE, "notices"]).await;
}

#[tokio::test]
async fn a_second_main_output() {
    bad_layout(
        &[
            "output",
            "editor below main",
            "output as main right of editor",
        ],
        &["line 3", "main"],
    )
    .await;
}

#[tokio::test]
async fn the_table_of_main_with_all_worlds_in_a_layout_with_no_main() {
    let lines = ["output as notices", "editor below notices"];
    let tail = "[outputs.main]\nworlds = [\"*\"]";
    bad_file(&with_tail(&lines, tail), &["outputs.main", "worlds"]).await;
}

#[tokio::test]
async fn the_default_layout_keeps_main() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let output = layout(&server, &["plan-show", "default"]).await;
    let text = stdout(&output);
    for line in [
        "1. output",
        "2. tabs above main",
        "3. editor below main",
        "4. statusline below editor",
        "quiet = [\"sent\"]",
    ] {
        assert!(text.lines().any(|each| each == line), "{text}");
    }
}

// The quiet streams and the tables.

/// The content of a layout file with the lines `place`, then `tail`.
fn with_tail(place: &[&str], tail: &str) -> String {
    let lines: Vec<&str> = place.iter().copied().chain([tail]).collect();
    layout_file(&lines)
}

const SIDE: &[&str] = &[
    "output",
    "editor below main",
    "output as side right of main",
];
const TWO_LINES: &[&str] = &["output", "editor below main"];

#[tokio::test]
async fn the_old_field_all_worlds() {
    let lines: Vec<&str> = SIDE
        .iter()
        .copied()
        .chain(["[outputs.side]", "all_worlds = true"])
        .collect();
    bad_layout(
        &lines,
        &[FILE, "all_worlds", "output-worlds", "mu migrate --apply"],
    )
    .await;
}

/// Runs `mu layout plan-show mine` over the layout file `content`.
async fn show_file(content: &str) -> Output {
    let dir = ConfigDir::empty().file(FILE, content);
    let server = start(dir.path()).await;
    layout(&server, &["plan-show", "mine"]).await
}

/// Asserts that `mu layout plan-show` of the file `content` prints each line of `wanted`, in order.
async fn shows(content: &str, wanted: &[&str]) {
    let output = show_file(content).await;
    let text = stdout(&output);
    let mut rows = text.lines();
    for line in wanted {
        assert!(
            rows.any(|each| each == *line),
            "{line}: {text}\n{}",
            stderr(&output)
        );
    }
}

/// Asserts that `mu layout plan-show` of the file `content` fails with one line of stderr that
/// holds each of `texts`.
async fn bad_file(content: &str, texts: &[&str]) {
    let output = show_file(content).await;
    let stderr = stderr(&output);
    let matching = stderr
        .lines()
        .filter(|line| texts.iter().all(|text| line.contains(text)))
        .count();
    assert!(
        matching == 1 && output.status.code() == Some(1) && stdout(&output).is_empty(),
        "{stderr}"
    );
}

#[tokio::test]
async fn no_output_for_the_notices() {
    let tail = "[outputs.main]\nshow = [\"main\", \"chan-*\"]";
    bad_file(&with_tail(TWO_LINES, tail), &[FILE, "notices"]).await;
}

#[tokio::test]
async fn the_only_output_of_the_notices_omits_them() {
    let tail = "[outputs.main]\nomit = [\"notices\"]";
    bad_file(&with_tail(TWO_LINES, tail), &[FILE, "notices"]).await;
}

#[tokio::test]
async fn a_table_of_the_editor() {
    let tail = "[outputs.editor]\nshow = [\"pages\"]";
    bad_file(&with_tail(TWO_LINES, tail), &["outputs.editor"]).await;
}

#[tokio::test]
async fn an_unknown_field_of_a_table() {
    let tail = "[outputs.main]\nshows = [\"main\"]";
    bad_file(&with_tail(TWO_LINES, tail), &[FILE, "shows"]).await;
}

#[tokio::test]
async fn a_table_of_no_line_has_no_part_in_a_check() {
    let tail = "[outputs.main]\nshow = [\"main\"]\n[outputs.gone]\nshow = [\"notices\"]";
    bad_file(&with_tail(TWO_LINES, tail), &[FILE, "notices"]).await;
}

#[tokio::test]
async fn a_table_of_no_line() {
    let tail = "[outputs.gone]\nshow = [\"chan-*\"]";
    shows(&with_tail(TWO_LINES, tail), &["[outputs.gone]"]).await;
}

#[tokio::test]
async fn the_quiet_streams_print_after_the_lines() {
    let tail = "quiet = [\"sent\", \"chan-*\"]";
    shows(&with_tail(TWO_LINES, tail), &["2. editor below main", tail]).await;
}

#[tokio::test]
async fn only_exclusions() {
    let tail = "[outputs.side]\nshow = [\"chan-*\", \"!chan-ooc\"]";
    bad_file(
        &with_tail(SIDE, tail),
        &["outputs.side.show", "!chan-ooc", "omit"],
    )
    .await;
}

#[tokio::test]
async fn an_empty_list_of_patterns() {
    let tail = "[outputs.side]\nshow = []";
    bad_file(&with_tail(SIDE, tail), &["outputs.side.show"]).await;
}

#[tokio::test]
async fn a_reserved_pattern() {
    let tail = "[outputs.side]\nomit = [\"re:chan\"]";
    bad_file(&with_tail(SIDE, tail), &["outputs.side.omit", "re:chan"]).await;
}

#[tokio::test]
async fn a_pattern_that_is_a_word() {
    bad_file(&with_tail(SIDE, "quiet = [\"at\"]"), &["quiet", "`at`"]).await;
}

#[tokio::test]
async fn a_pattern_that_starts_with_a_digit() {
    let tail = "[outputs.side]\nshow = [\"30\"]";
    bad_file(&with_tail(SIDE, tail), &["outputs.side.show", "30"]).await;
}

#[tokio::test]
async fn patterns_of_all_worlds() {
    let tail = "[outputs.side]\nshow = [\"chan-*\", \"pages\"]\nworlds = [\"*\"]";
    shows(
        &with_tail(SIDE, tail),
        &[
            "[outputs.side]",
            "show = [\"chan-*\", \"pages\"]",
            "worlds = [\"*\"]",
        ],
    )
    .await;
}

#[tokio::test]
async fn a_pattern_that_matches_no_world() {
    let tail = "[outputs.side]\nworlds = [\"zeta/*\"]";
    let output = show_file(&with_tail(SIDE, tail)).await;
    assert!(
        output.status.success() && stdout(&output).contains("worlds = [\"zeta/*\"]"),
        "{}",
        stderr(&output)
    );
}

#[tokio::test]
async fn an_empty_list_of_worlds() {
    let tail = "[outputs.side]\nworlds = []";
    bad_file(&with_tail(SIDE, tail), &["outputs.side.worlds"]).await;
}

#[tokio::test]
async fn a_character_that_no_world_id_holds() {
    let tail = "[outputs.side]\nworlds = [\"alpha/a_b*\"]";
    bad_file(
        &with_tail(SIDE, tail),
        &["outputs.side.worlds", "alpha/a_b*"],
    )
    .await;
}

#[tokio::test]
async fn a_pattern_in_upper_case() {
    let tail = "[outputs.side]\nworlds = [\"Alpha/*\"]";
    shows(&with_tail(SIDE, tail), &["worlds = [\"alpha/*\"]"]).await;
}

/// The plan of one output `side` above the editor.
const ONLY_SIDE: &[&str] = &["output as side", "editor below side"];

#[tokio::test]
async fn the_only_notices_output_of_one_game() {
    let tail = "[outputs.side]\nshow = [\"pages\", \"notices\"]\nworlds = [\"alpha/*\"]";
    bad_file(&with_tail(ONLY_SIDE, tail), &[FILE, "notices"]).await;
}

#[tokio::test]
async fn the_only_notices_output_of_every_world() {
    let tail = "[outputs.side]\nshow = [\"pages\", \"notices\"]\nworlds = [\"alpha/*\", \"*\"]";
    let output = show_file(&with_tail(ONLY_SIDE, tail)).await;
    assert!(output.status.success(), "{}", stderr(&output));
}

#[tokio::test]
async fn the_main_output_of_all_worlds() {
    let tail = "[outputs.main]\nworlds = [\"*\"]";
    bad_file(&with_tail(TWO_LINES, tail), &["outputs.main", "worlds"]).await;
}

#[tokio::test]
async fn the_id_all() {
    let line = "output as all right of main";
    shows(
        &layout_file(&["output", "editor below main", line]),
        &["3. output as all right of main"],
    )
    .await;
}

#[tokio::test]
async fn an_id_in_upper_case() {
    let lines = [
        "output",
        "editor below main",
        "output as Comms right of main",
    ];
    let tail = "[outputs.COMMS]\nshow = [\"Chan-*\"]";
    shows(
        &with_tail(&lines, tail),
        &[
            "3. output as comms right of main",
            "[outputs.comms]",
            "show = [\"chan-*\"]",
        ],
    )
    .await;
}

#[tokio::test]
async fn two_keys_for_one_id() {
    let tail = "[outputs.comms]\n[outputs.Comms]";
    bad_file(&with_tail(TWO_LINES, tail), &[FILE, "comms"]).await;
}

#[tokio::test]
async fn a_quiet_line_is_no_line() {
    bad_layout(
        &["output", "editor below main", "quiet sent"],
        &["line 3", "quiet"],
    )
    .await;
}

#[tokio::test]
async fn a_sentence_names_no_stream() {
    bad_layout(
        &["editor", "output as comms showing chan-* above editor"],
        &["line 2", "showing"],
    )
    .await;
}

#[tokio::test]
async fn the_scope_after_the_place() {
    bad_layout(
        &[
            "output",
            "editor below main",
            "output as chat of all worlds right of main",
        ],
        &["line 3", "of"],
    )
    .await;
}

// The write calls.

use mu_proto::__buffa::oneof::edit_layout_request::Change as EditChange;
use support::process::{Answers, PtyClient, Session};

fn lines(lines: &[&str]) -> mu_proto::Plan {
    mu_model::plan_message(mu_config::layout::LayoutFile {
        place: lines.iter().map(ToString::to_string).collect(),
        ..Default::default()
    })
}

/// Runs `mu config show --device laptop` on `server`.
async fn show_config(server: &ServerProcess) -> String {
    let url = server_url(server.socket());
    let output = mu_async(
        &["config", "show", "--server", &url, "--device", "laptop"],
        &[],
    )
    .await;
    stdout(&output)
}

fn device_file(dir: &Path) -> std::path::PathBuf {
    dir.join("clients/devices/laptop.toml")
}

#[tokio::test]
async fn a_save_writes_the_file() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    server
        .client()
        .save_layout(
            "mine",
            lines(&["output", "editor below main"]),
            None,
            None,
            None,
            SaveFrom::default(),
        )
        .await
        .expect("the save");
    assert_eq!(
        place_of(dir.path(), "mine"),
        ["output", "editor below main"]
    );
    let listed = layout(&server, &["list"]).await;
    assert!(
        stdout(&listed).lines().any(|line| line == "mine"),
        "{}",
        stdout(&listed)
    );
}

#[tokio::test]
async fn a_save_of_a_bad_layout() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let error = server
        .client()
        .save_layout(
            "mine",
            lines(&["output"]),
            None,
            None,
            None,
            SaveFrom::default(),
        )
        .await
        .expect_err("no editor")
        .to_string();
    assert!(error.contains("editor"), "{error}");
    assert!(!dir.path().join("clients/layouts/mine.toml").exists());
}

#[tokio::test]
async fn a_save_with_a_built_in_name() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let error = server
        .client()
        .save_layout(
            "default",
            lines(&["editor"]),
            None,
            None,
            None,
            SaveFrom::default(),
        )
        .await
        .expect_err("a built-in name")
        .to_string();
    assert!(error.contains("default"), "{error}");
}

#[tokio::test]
async fn a_save_with_a_bad_name() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let result = server
        .client()
        .save_layout(
            "../x",
            lines(&["editor"]),
            None,
            None,
            None,
            SaveFrom::default(),
        )
        .await;
    assert!(result.is_err());
    assert!(!dir.path().join("clients").exists());
    assert!(!dir.path().join("x.toml").exists());
}

#[tokio::test]
async fn a_save_with_the_name_of_two_dots() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let error = server
        .client()
        .save_layout(
            "..",
            lines(&["output", "editor below main"]),
            None,
            None,
            None,
            SaveFrom::default(),
        )
        .await
        .expect_err("two dots")
        .to_string();
    assert!(error.contains(".."), "{error}");
    assert!(!dir.path().join("clients").exists());
}

#[tokio::test]
async fn a_clients_path_that_is_a_file() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let clients = dir.path().join("clients");
    fs::write(&clients, "").unwrap();
    let error = server
        .client()
        .save_layout(
            "mine",
            lines(&["output", "editor below main"]),
            None,
            None,
            None,
            SaveFrom::default(),
        )
        .await
        .expect_err("clients is a file")
        .to_string();
    assert!(error.contains("clients"), "{error}");
    assert_eq!(fs::read(&clients).unwrap(), b"");
}

#[tokio::test]
async fn a_device_file_with_a_comment() {
    let dir = ConfigDir::empty().file(
        "clients/devices/laptop.toml",
        "# my laptop\necho = \"show\"\n",
    );
    let server = start(dir.path()).await;
    server
        .client()
        .use_layout("laptop", "default", None)
        .await
        .expect("the use");
    let text = fs::read_to_string(device_file(dir.path())).unwrap();
    for line in ["# my laptop", "echo = \"show\"", "layout = \"default\""] {
        assert!(text.lines().any(|each| each == line), "{text}");
    }
}

#[tokio::test]
async fn no_device_file() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let output = layout(&server, &["use", "default", "--device", "laptop"]).await;
    assert!(output.status.success(), "{}", stderr(&output));
    let text = fs::read_to_string(device_file(dir.path())).unwrap();
    assert_eq!(text.trim(), "layout = \"default\"");
}

#[tokio::test]
async fn an_unknown_layout() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let output = layout(&server, &["use", "gone", "--device", "laptop"]).await;
    assert!(
        output.status.code() == Some(1) && stderr(&output).contains("gone"),
        "{}",
        stderr(&output)
    );
    assert!(!device_file(dir.path()).exists());
}

#[tokio::test]
async fn a_bad_device_layer() {
    let dir = ConfigDir::empty().file("clients/devices/laptop.toml", "echo = ");
    let server = start(dir.path()).await;
    let error = server
        .client()
        .use_layout("laptop", "default", None)
        .await
        .expect_err("a bad layer")
        .to_string();
    assert!(error.contains("clients/devices/laptop.toml"), "{error}");
    assert_eq!(
        fs::read_to_string(device_file(dir.path())).unwrap(),
        "echo = "
    );
}

#[tokio::test]
async fn a_use_from_the_command_line() {
    let config = ConfigDir::empty()
        .file("clients/layouts/bare.toml", &layout_file(BARE))
        .file("clients/devices/laptop.toml", "layout = \"bare\"\n");
    let mut session = Session::start(
        ServerBuilder::new()
            .fake_worlds(&["alpha/aria"])
            .arg("--config")
            .arg(config.path()),
    )
    .await;
    session.welcome("alpha/aria").await;
    let client = PtyClient::start_args(
        session.server.socket(),
        session.server.dir().path(),
        Answers::Default,
        &["--device".as_ref(), "laptop".as_ref()],
        &[],
    );
    client.wait_greeting().await;
    let output = layout(&session.server, &["use", "default", "--device", "laptop"]).await;
    assert!(output.status.success(), "{}", stderr(&output));
    client
        .wait_rows("the statusline", |rows| {
            rows.get(23)
                .is_some_and(|row| row.starts_with("alpha/aria | "))
        })
        .await;
}

#[tokio::test]
async fn a_use_for_one_world() {
    let dir = ConfigDir::empty()
        .file("clients/layouts/bare.toml", &layout_file(BARE))
        .file(
            "clients/devices/laptop.toml",
            "# my laptop\nlayout = \"default\"\n",
        );
    let server = start(dir.path()).await;
    let output = layout(
        &server,
        &["use", "bare", "--world", "alpha/aria", "--device", "laptop"],
    )
    .await;
    assert!(output.status.success(), "{}", stderr(&output));
    let text = fs::read_to_string(device_file(dir.path())).unwrap();
    for line in [
        "# my laptop",
        "layout = \"default\"",
        "[world-layouts]",
        "\"alpha/aria\" = \"bare\"",
    ] {
        assert!(text.lines().any(|each| each == line), "{text}");
    }
}

#[tokio::test]
async fn a_use_for_a_game() {
    let dir = ConfigDir::empty().file("clients/layouts/bare.toml", &layout_file(BARE));
    let server = start(dir.path()).await;
    let output = layout(
        &server,
        &["use", "bare", "--game", "alpha", "--device", "laptop"],
    )
    .await;
    assert!(output.status.success(), "{}", stderr(&output));
    let shown = show_config(&server).await;
    for line in [
        "world-layouts.alpha = \"bare\" # clients/devices/laptop.toml",
        "layout = \"default\" # default",
    ] {
        assert!(shown.lines().any(|each| each == line), "{shown}");
    }
}

#[tokio::test]
async fn forget_the_layout_of_a_world() {
    let dir = ConfigDir::empty()
        .file("clients/layouts/bare.toml", &layout_file(BARE))
        .file(
            "clients/devices/laptop.toml",
            "[world-layouts]\n\"alpha/aria\" = \"bare\"\nalpha = \"default\"\n",
        );
    let server = start(dir.path()).await;
    let output = layout(
        &server,
        &["forget", "--world", "alpha/aria", "--device", "laptop"],
    )
    .await;
    assert!(output.status.success(), "{}", stderr(&output));
    let text = fs::read_to_string(device_file(dir.path())).unwrap();
    assert!(
        text.lines().any(|line| line == "alpha = \"default\"") && !text.contains("alpha/aria"),
        "{text}"
    );
}

#[tokio::test]
async fn a_use_with_a_bad_world_id() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let output = layout(
        &server,
        &["use", "bare", "--world", "a/b/c", "--device", "laptop"],
    )
    .await;
    assert!(
        output.status.code() == Some(1) && stderr(&output).contains("a/b/c"),
        "{}",
        stderr(&output)
    );
    assert!(!device_file(dir.path()).exists());
}

#[tokio::test]
async fn a_use_with_an_empty_name_and_no_key() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let result = server.client().use_layout("laptop", "", None).await;
    assert!(result.is_err());
    assert!(!device_file(dir.path()).exists());
}

// The edits and the description.

#[tokio::test]
async fn an_edit_places_a_block() {
    let dir = mine(TWO_LINES);
    let server = start(dir.path()).await;
    let output = layout(
        &server,
        &[
            "block-place",
            "mine",
            "output as notices right of main, 30%",
        ],
    )
    .await;
    assert!(output.status.success(), "{}", stderr(&output));
    let shown = layout(&server, &["plan-show", "mine"]).await;
    let text = stdout(&shown);
    assert!(
        text.lines()
            .any(|line| line == "3. output as notices right of main, 30%"),
        "{text}"
    );
    assert_eq!(place_of(dir.path(), "mine").len(), 3);
}

#[tokio::test]
async fn an_edit_of_a_built_in_layout() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let output = layout(
        &server,
        &["block-hide", "default", "tabs", "--device", "laptop"],
    )
    .await;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        place_of(dir.path(), "laptop"),
        ["output", "editor below main", "statusline below editor",]
    );
    let file = fs::read_to_string(dir.path().join("clients/layouts/laptop.toml")).unwrap();
    assert!(
        file.lines().any(|line| line == "quiet = [\"sent\"]"),
        "{file}"
    );
    let shown = show_config(&server).await;
    assert!(
        shown
            .lines()
            .any(|line| line == "layout = \"laptop\" # clients/devices/laptop.toml"),
        "{shown}"
    );
}

#[tokio::test]
async fn an_edit_of_the_built_in_layout_of_one_world() {
    let dir = ConfigDir::empty().file(
        "clients/global.toml",
        "[world-layouts]\n\"alpha/aria\" = \"default\"\n",
    );
    let server = start(dir.path()).await;
    let output = layout(
        &server,
        &[
            "block-place",
            "default",
            "tabs at top",
            "--device",
            "laptop",
            "--world",
            "alpha/aria",
        ],
    )
    .await;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(place_of(dir.path(), "laptop.alpha.aria").len(), 4);
    let shown = show_config(&server).await;
    for line in [
        "world-layouts.\"alpha/aria\" = \"laptop.alpha.aria\" # clients/devices/laptop.toml",
        "layout = \"default\" # default",
    ] {
        assert!(shown.lines().any(|each| each == line), "{shown}");
    }
}

#[tokio::test]
async fn an_edit_from_the_command_line_names_a_lost_size() {
    let dir = mine(&[
        "output",
        "editor below main",
        "editor as scratch right of editor, 37%, max 3",
        "tabs above scratch",
    ]);
    let server = start(dir.path()).await;
    let output = layout(&server, &["block-hide", "mine", "scratch"]).await;
    assert!(
        output.status.success() && stderr(&output).contains("the size 37% of scratch went away"),
        "{}",
        stderr(&output)
    );
}

#[tokio::test]
async fn a_bad_edit() {
    let dir = mine(TWO_LINES);
    let server = start(dir.path()).await;
    let output = layout(&server, &["block-hide", "mine", "editor"]).await;
    assert!(
        output.status.code() == Some(1) && stderr(&output).contains("editor"),
        "{}",
        stderr(&output)
    );
    assert_eq!(place_of(dir.path(), "mine"), TWO_LINES);
}

#[tokio::test]
async fn an_insert_from_the_command_line() {
    let dir = mine(TWO_LINES);
    let server = start(dir.path()).await;
    let output = layout(
        &server,
        &[
            "plan-insert",
            "mine",
            "2",
            "output as notices right of main",
        ],
    )
    .await;
    assert!(output.status.success(), "{}", stderr(&output));
    let shown = layout(&server, &["plan-show", "mine"]).await;
    let text = stdout(&shown);
    for line in ["2. output as notices right of main", "3. editor below main"] {
        assert!(text.lines().any(|each| each == line), "{text}");
    }
}

/// Runs each `mu layout` command on a server with the layout file `mine` of `content`, asserts
/// that each one succeeds, and returns the lines of `mu layout plan-show mine`.
async fn edited(content: &str, commands: &[&[&str]]) -> Vec<String> {
    let dir = ConfigDir::empty().file(FILE, content);
    let server = start(dir.path()).await;
    for command in commands {
        let output = layout(&server, command).await;
        assert!(output.status.success(), "{}", stderr(&output));
    }
    let shown = layout(&server, &["plan-show", "mine"]).await;
    stdout(&shown).lines().map(str::to_owned).collect()
}

/// A layout file with an output `comms` that shows `chan-*` and omits `chan-ooc`.
fn comms() -> String {
    let lines = [
        "output",
        "editor below main",
        "output as comms right of main",
    ];
    with_tail(
        &lines,
        "[outputs.comms]\nshow = [\"chan-*\"]\nomit = [\"chan-ooc\"]",
    )
}

#[tokio::test]
async fn a_table_from_the_command_line() {
    let lines = [
        "output",
        "editor below main",
        "output as comms right of main",
    ];
    let shown = edited(
        &layout_file(&lines),
        &[&[
            "output-set",
            "mine",
            "comms",
            "--show",
            "chan-*,pages",
            "--omit",
            "chan-ooc",
            "--worlds",
            "all",
        ]],
    )
    .await;
    for line in [
        "show = [\"chan-*\", \"pages\"]",
        "omit = [\"chan-ooc\"]",
        "worlds = [\"*\"]",
    ] {
        assert!(shown.iter().any(|each| each == line), "{shown:?}");
    }
}

/// The plan of `main` and an output `comms` to its right.
const COMMS_LINES: &[&str] = &[
    "output",
    "editor below main",
    "output as comms right of main",
];

#[tokio::test]
async fn a_list_of_worlds_from_the_command_line() {
    let shown = edited(
        &layout_file(COMMS_LINES),
        &[&[
            "output-set",
            "mine",
            "comms",
            "--worlds",
            "alpha/*,beta/bryn",
        ]],
    )
    .await;
    assert!(
        shown
            .iter()
            .any(|line| line == "worlds = [\"alpha/*\", \"beta/bryn\"]"),
        "{shown:?}"
    );
}

#[tokio::test]
async fn the_current_world_from_the_command_line() {
    let content = with_tail(
        COMMS_LINES,
        "[outputs.comms]\nshow = [\"chan-*\"]\nworlds = [\"*\"]",
    );
    let shown = edited(
        &content,
        &[&["output-set", "mine", "comms", "--worlds", "current"]],
    )
    .await;
    assert!(
        shown.iter().any(|line| line == "show = [\"chan-*\"]")
            && !shown.iter().any(|line| line.starts_with("worlds")),
        "{shown:?}"
    );
}

/// Runs the `mu layout` command `args` on the layout file `content`, asserts that it exits with
/// status 1 and `word` in stderr, and that the file holds the same bytes as before.
async fn refused_on(content: &str, args: &[&str], word: &str) {
    let dir = ConfigDir::empty().file(FILE, content);
    let server = start(dir.path()).await;
    let output = layout(&server, args).await;
    assert!(
        output.status.code() == Some(1) && stderr(&output).contains(word),
        "{}",
        stderr(&output)
    );
    assert_eq!(fs::read_to_string(dir.path().join(FILE)).unwrap(), content);
}

#[tokio::test]
async fn a_bad_world_pattern_from_the_command_line() {
    refused_on(
        &layout_file(COMMS_LINES),
        &["output-set", "mine", "comms", "--worlds", "alpha"],
        "alpha",
    )
    .await;
}

#[tokio::test]
async fn an_empty_worlds_flag() {
    refused_on(
        &with_tail(COMMS_LINES, "[outputs.comms]\nworlds = [\"*\"]"),
        &["output-set", "mine", "comms", "--worlds", ""],
        "--worlds",
    )
    .await;
}

#[tokio::test]
async fn a_field_that_the_verb_does_not_name_stays() {
    let shown = edited(
        &comms(),
        &[&["output-set", "mine", "comms", "--omit", "chan-new"]],
    )
    .await;
    for line in ["show = [\"chan-*\"]", "omit = [\"chan-new\"]"] {
        assert!(shown.iter().any(|each| each == line), "{shown:?}");
    }
}

#[tokio::test]
async fn an_empty_value_resets_a_field() {
    let shown = edited(&comms(), &[&["output-set", "mine", "comms", "--show", ""]]).await;
    assert!(
        shown.iter().any(|line| line == "omit = [\"chan-ooc\"]")
            && !shown.iter().any(|line| line.starts_with("show")),
        "{shown:?}"
    );
}

#[tokio::test]
async fn the_quiet_streams_from_the_command_line() {
    let shown = edited(
        &layout_file(TWO_LINES),
        &[&["quiet-set", "mine", "sent", "chan-*"]],
    )
    .await;
    assert!(
        shown
            .iter()
            .any(|line| line == "quiet = [\"sent\", \"chan-*\"]"),
        "{shown:?}"
    );
}

#[tokio::test]
async fn a_dash_empties_the_quiet_streams() {
    let content = with_tail(TWO_LINES, "quiet = [\"sent\"]");
    let shown = edited(&content, &[&["quiet-set", "mine", "-"]]).await;
    assert!(
        !shown.iter().any(|line| line.starts_with("quiet = [\"")),
        "{shown:?}"
    );
}

/// Asserts that the `mu layout` command `args` fails on the layout file `mine` of two lines,
/// with `word` in stderr, and leaves the file as it was.
async fn refused_command(args: &[&str], word: &str) -> Option<i32> {
    let dir = mine(TWO_LINES);
    let server = start(dir.path()).await;
    let output = layout(&server, args).await;
    assert!(
        !output.status.success() && stderr(&output).contains(word),
        "{}",
        stderr(&output)
    );
    assert_eq!(
        fs::read_to_string(dir.path().join(FILE)).unwrap(),
        layout_file(TWO_LINES)
    );
    output.status.code()
}

#[tokio::test]
async fn an_output_verb_with_no_field() {
    refused_command(&["output-set", "mine", "main"], "--show").await;
}

#[tokio::test]
async fn a_mistyped_id_from_the_command_line() {
    let code = refused_command(&["output-set", "mine", "comm", "--show", "chan-*"], "comm").await;
    assert_eq!(code, Some(1));
}

#[tokio::test]
async fn a_bad_pattern_from_the_command_line() {
    refused_command(&["quiet-set", "mine", "!sent"], "!sent").await;
}

#[tokio::test]
async fn a_save_writes_the_tables() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let mut plan = lines(TWO_LINES);
    plan.quiet = vec!["sent".to_owned()];
    plan.outputs.insert(
        "main".to_owned(),
        mu_proto::OutputTable {
            omit: vec!["pages".to_owned()],
            ..Default::default()
        },
    );
    server
        .client()
        .save_layout("mine", plan, None, None, None, SaveFrom::default())
        .await
        .expect("the save");
    let file = fs::read_to_string(dir.path().join(FILE)).unwrap();
    for line in ["quiet = [\"sent\"]", "[outputs.main]", "omit = [\"pages\"]"] {
        assert!(file.lines().any(|each| each == line), "{file}");
    }
}

#[tokio::test]
async fn a_delete_by_id() {
    let dir = mine(&[
        "output",
        "editor below main",
        "output as side right of main",
    ]);
    let server = start(dir.path()).await;
    let output = layout(&server, &["plan-delete", "mine", "side"]).await;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(place_of(dir.path(), "mine"), TWO_LINES);
}

#[tokio::test]
async fn an_edit_with_a_number_past_the_plan() {
    let dir = mine(TWO_LINES);
    let server = start(dir.path()).await;
    let request = mu_proto::EditLayoutRequest {
        name: "mine".to_owned(),
        change: Some(EditChange::Delete("3".to_owned())),
        ..Default::default()
    };
    let error = server
        .client()
        .edit_layout(request)
        .await
        .expect_err("line 3")
        .to_string();
    assert!(error.contains('3'), "{error}");
    assert_eq!(place_of(dir.path(), "mine"), TWO_LINES);
}

#[tokio::test]
async fn describe_gives_each_block() {
    let dir = ConfigDir::empty().file(
        "clients/layouts/side.toml",
        &with_tail(
            &[
                "output",
                "tabs above main",
                "editor below main",
                "statusline below editor",
                "output as notices right of main, 30%",
            ],
            "[outputs.main]\nshow = [\"main\"]\nomit = [\"pages\"]",
        ),
    );
    let server = start(dir.path()).await;
    let output = layout(
        &server,
        &[
            "block-list",
            "side",
            "--width",
            "80",
            "--height",
            "24",
            "--json",
        ],
    )
    .await;
    let blocks: Vec<serde_json::Value> = serde_json::from_str(&stdout(&output))
        .unwrap_or_else(|error| panic!("{error}: {}", stdout(&output)));
    let kinds: Vec<(&str, &str)> = blocks
        .iter()
        .map(|block| {
            (
                block["name"].as_str().unwrap(),
                block["kind"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        kinds,
        [
            ("main", "output"),
            ("tabs", "tabs"),
            ("editor", "editor"),
            ("statusline", "statusline"),
            ("notices", "output"),
        ]
    );
    assert!(
        blocks.iter().all(|block| block.get("id").is_none()),
        "{blocks:?}"
    );
    let lines: Vec<u64> = blocks
        .iter()
        .map(|block| block["line"].as_u64().unwrap())
        .collect();
    assert_eq!(lines, [1, 2, 3, 4, 5]);
    let of = |name: &str| blocks.iter().find(|block| block["name"] == name).unwrap();
    assert_eq!(of("notices")["width"], 24);
    let source = of("main")["data_source"].as_str().unwrap();
    assert!(source.contains("without pages"), "{source}");
    assert_eq!(
        (of("tabs")["width"].as_u64(), of("tabs")["height"].as_u64()),
        (Some(80), Some(1))
    );
}

#[tokio::test]
async fn the_data_source_of_a_table() {
    let dir = ConfigDir::empty().file(
        "clients/layouts/mine.toml",
        &with_tail(
            &["output", "editor below main"],
            "[outputs.main]\nomit = [\"pages\"]",
        ),
    );
    let server = start(dir.path()).await;
    let output = layout(&server, &["block-list", "mine"]).await;
    let text = stdout(&output);
    let main = text
        .lines()
        .find(|line| line.starts_with("1. main (output): "))
        .unwrap_or_else(|| panic!("no line of main: {text}"));
    assert!(main.contains("without") && main.contains("pages"), "{main}");
}

#[tokio::test]
async fn describe_of_an_unknown_layout() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let output = layout(&server, &["block-list", "gone"]).await;
    assert!(
        output.status.code() == Some(1) && stderr(&output).contains("gone"),
        "{}",
        stderr(&output)
    );
}

#[tokio::test]
async fn an_edit_gives_the_same_file_as_the_command() {
    use support::process::{BOUND, wait_until};
    let plan = ["output", "tabs above main", "editor below main"];
    let with_mine = || mine(&plan).file("clients/global.toml", "layout = \"mine\"\n");
    // The first server has a client, which runs the command.
    let first = with_mine();
    let mut session = Session::start(
        ServerBuilder::new()
            .fake_worlds(&["alpha/aria"])
            .arg("--config")
            .arg(first.path()),
    )
    .await;
    session.welcome("alpha/aria").await;
    let mut client = PtyClient::start_args(
        session.server.socket(),
        session.server.dir().path(),
        Answers::Default,
        &["--device".as_ref(), "laptop".as_ref()],
        &[],
    );
    client.wait_greeting().await;
    let mut hashes = session
        .server
        .client()
        .watch_config()
        .await
        .expect("the watch of the configuration");
    hashes.next().await.expect("the current store hash");
    client.send(b"/block-hide tabs\r");
    wait_until(BOUND, "the save of the client", async {
        while place_of(first.path(), "mine").len() != 2 {
            hashes.next().await.expect("the next store hash");
        }
    })
    .await;
    // The second server gets the same change from the command line.
    let second = with_mine();
    let server = start(second.path()).await;
    let output = layout(&server, &["block-hide", "mine", "tabs"]).await;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        place_of(first.path(), "mine"),
        place_of(second.path(), "mine")
    );
    assert_eq!(
        fs::read_to_string(first.path().join("clients/layouts/mine.toml")).unwrap(),
        fs::read_to_string(second.path().join("clients/layouts/mine.toml")).unwrap()
    );
}

#[tokio::test]
async fn a_size_of_fill_from_the_command_line() {
    let dir = mine(&[
        "output",
        "editor below main",
        "output as notices right of main, 30%",
    ]);
    let server = start(dir.path()).await;
    let output = layout(&server, &["block-size", "mine", "notices", "40%"]).await;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        place_of(dir.path(), "mine")[2],
        "output as notices right of main, 40%"
    );
    let output = layout(&server, &["block-size", "mine", "notices", "fill"]).await;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        place_of(dir.path(), "mine")[2],
        "output as notices right of main"
    );
}

#[tokio::test]
async fn a_width_from_the_shell() {
    let dir = mine(&[
        "output",
        "editor below main",
        "editor as scratch right of editor, max 3",
    ]);
    let server = start(dir.path()).await;
    let output = layout(&server, &["block-size", "mine", "scratch", "37%"]).await;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        place_of(dir.path(), "mine")[2],
        "editor as scratch right of editor, 37%, max 3"
    );
}

#[tokio::test]
async fn a_fill_of_the_first_block_from_the_shell() {
    let dir = mine(&[
        "output",
        "editor below main",
        "output as notices right of main, 30%",
    ]);
    let file = dir.path().join("clients/layouts/mine.toml");
    let before = fs::read_to_string(&file).expect("the layout file");
    let server = start(dir.path()).await;
    let output = layout(&server, &["block-size", "mine", "main", "fill"]).await;
    assert!(!output.status.success());
    let text = stderr(&output);
    assert_eq!(text.lines().count(), 1, "{text}");
    assert!(text.contains("main") && text.contains("notices"), "{text}");
    assert_eq!(fs::read_to_string(&file).expect("the layout file"), before);
}

#[cfg(unix)]
#[tokio::test]
async fn a_save_through_a_linked_directory() {
    // The directory `clients` of the configuration directory is a link to a directory.
    let real = mine(&["output", "editor below main"]);
    let config = tempfile::tempdir().expect("a directory");
    std::os::unix::fs::symlink(real.path().join("clients"), config.path().join("clients"))
        .expect("a link");
    let server = start(config.path()).await;
    let output = layout(&server, &["block-place", "mine", "tabs above main"]).await;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        place_of(real.path(), "mine"),
        ["output", "editor below main", "tabs above main"]
    );
    // The link stays a link.
    assert!(config.path().join("clients").is_symlink());
}

#[tokio::test]
async fn a_save_with_a_key_sets_the_entry_in_one_call() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    server
        .client()
        .save_layout(
            "mine",
            lines(&["output", "editor below main"]),
            None,
            Some("laptop"),
            Some("alpha/aria"),
            SaveFrom::default(),
        )
        .await
        .expect("the save");
    assert_eq!(
        place_of(dir.path(), "mine"),
        ["output", "editor below main"]
    );
    let device = fs::read_to_string(dir.path().join("clients/devices/laptop.toml")).unwrap();
    let device: toml::Table = device.parse().expect("the device layer is TOML");
    assert_eq!(device["world-layouts"]["alpha/aria"].as_str(), Some("mine"));
    assert!(!device.contains_key("layout"), "{device:?}");
}

#[tokio::test]
async fn a_save_with_a_key_and_no_device_is_refused() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let error = server
        .client()
        .save_layout(
            "mine",
            lines(&["output", "editor below main"]),
            None,
            None,
            Some("alpha/aria"),
            SaveFrom::default(),
        )
        .await
        .expect_err("a key with no device")
        .to_string();
    assert!(error.contains("device"), "{error}");
    assert!(!dir.path().join("clients/layouts/mine.toml").exists());
}

#[tokio::test]
async fn describe_of_a_bad_layout_file_says_what_is_wrong() {
    // The plan of the file has no editor.
    let dir = mine(&["output"]);
    let server = start(dir.path()).await;
    let output = layout(&server, &["block-list", "mine"]).await;
    assert_eq!(output.status.code(), Some(1));
    let text = stderr(&output);
    assert!(text.contains("clients/layouts/mine.toml"), "{text}");
    assert!(text.contains("editor"), "{text}");
}

#[tokio::test]
async fn the_name_and_the_kind_of_a_block_of_a_layout() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let reply = server
        .client()
        .describe_layout("default", 80, 24)
        .await
        .expect("the built-in layout");
    let kinds: Vec<&str> = reply
        .blocks
        .iter()
        .filter(|block| block.name == "main")
        .map(|block| block.kind.as_str())
        .collect();
    assert_eq!(kinds, ["output"]);
}

#[tokio::test]
async fn describe_refuses_a_width_over_65535() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let error = server
        .client()
        .describe_layout("default", 70_000, 24)
        .await
        .expect_err("a width over 65535")
        .to_string();
    assert!(
        error.contains("70000") && error.contains("65535"),
        "{error}"
    );
}

#[tokio::test]
async fn forget_of_an_entry_that_is_not_there_fails() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let output = layout(
        &server,
        &["forget", "--world", "alpha/ari", "--device", "laptop"],
    )
    .await;
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("alpha/ari"), "{}", stderr(&output));
    assert!(!dir.path().join("clients/devices/laptop.toml").exists());
}

// The version of a layout file.

/// The version of the one row `name` of `ListLayouts`.
async fn version_of(server: &ServerProcess, name: &str) -> String {
    let listed = server.client().list_layouts().await.expect("the layouts");
    let versions: Vec<&str> = listed
        .layouts
        .iter()
        .filter(|layout| layout.name == name)
        .map(|layout| layout.version.as_str())
        .collect();
    let [version] = versions[..] else {
        panic!("not one layout {name}: {versions:?}");
    };
    version.to_owned()
}

/// The configuration of the terminal client of the device `laptop`.
async fn config_of(server: &ServerProcess) -> mu_proto::GetClientConfigResponse {
    server
        .client()
        .client_config("tui", "linux", "laptop")
        .await
        .expect("the configuration")
}

#[tokio::test]
async fn the_version_stays_across_a_restart() {
    let dir = mine(TWO_LINES);
    let first = start(dir.path()).await;
    let before = version_of(&first, "mine").await;
    drop(first);
    let second = start(dir.path()).await;
    let after = version_of(&second, "mine").await;
    assert!(!before.is_empty() && before == after, "{before} {after}");
}

#[tokio::test]
async fn a_comment_gives_another_version() {
    let dir = mine(TWO_LINES);
    let server = start(dir.path()).await;
    let before = version_of(&server, "mine").await;
    let path = dir.path().join(FILE);
    let text = fs::read_to_string(&path).unwrap();
    fs::write(&path, format!("{text}# mine\n")).unwrap();
    let url = server_url(server.socket());
    let reload = mu_async(&["config", "reload", "--server", &url], &[]).await;
    assert!(reload.status.success(), "{}", stderr(&reload));
    assert_ne!(before, version_of(&server, "mine").await);
}

#[tokio::test]
async fn each_reply_gives_the_same_version() {
    let dir = mine(TWO_LINES).file(
        "clients/global.toml",
        "layout = \"mine\"\n[world-layouts]\n\"alpha/aria\" = \"mine\"\n",
    );
    let server = start(dir.path()).await;
    let listed = version_of(&server, "mine").await;
    let config = config_of(&server).await;
    let entries: Vec<&str> = config
        .world_layouts
        .iter()
        .map(|entry| entry.version.as_str())
        .collect();
    assert_ne!(listed, "");
    assert_eq!(
        (config.layout_version.as_str(), entries),
        (listed.as_str(), vec![listed.as_str()])
    );
}

#[tokio::test]
async fn a_built_in_layout_has_no_version() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let config = config_of(&server).await;
    assert_eq!(
        (config.layout_name.as_str(), config.layout_version.as_str()),
        ("default", "")
    );
    assert_eq!(version_of(&server, "default").await, "");
}

#[tokio::test]
async fn an_edit_gives_the_new_version() {
    let dir = mine(TWO_LINES);
    let server = start(dir.path()).await;
    let before = version_of(&server, "mine").await;
    let request = mu_proto::EditLayoutRequest {
        name: "mine".to_owned(),
        change: Some(EditChange::Place("tabs at top".to_owned())),
        ..Default::default()
    };
    let edited = server
        .client()
        .edit_layout(request)
        .await
        .expect("the edit");
    let after = version_of(&server, "mine").await;
    assert_ne!(before, after);
    assert_eq!(edited.version, after);
}

#[tokio::test]
async fn a_save_gives_the_new_version() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let saved = server
        .client()
        .save_layout(
            "mine",
            lines(TWO_LINES),
            None,
            None,
            None,
            SaveFrom::default(),
        )
        .await
        .expect("the save")
        .expect("a version");
    assert_eq!(saved.as_str(), version_of(&server, "mine").await);
}

/// The version and the text of the conflict of a save of `mine` over the version `base`.
async fn conflict_of(
    server: &ServerProcess,
    base: Option<&mu_client::LayoutVersion>,
) -> (Option<String>, String) {
    let saved = server
        .client()
        .save_layout(
            "mine",
            lines(TWO_LINES),
            base,
            None,
            None,
            SaveFrom::default(),
        )
        .await;
    let error = saved.expect_err("a conflict");
    let text = error.to_string();
    match error {
        mu_client::SaveError::Conflict { existing, .. } => {
            (existing.map(|found| found.as_str().to_owned()), text)
        }
        other @ mu_client::SaveError::Call(_) => panic!("no conflict: {other:?}"),
    }
}

/// The code of the error of a save of `mine` over the version `base`, which the client library does
/// not give.
async fn code_of(server: &ServerProcess, base: &str) -> ErrorCode {
    let authority = http::Uri::from_static("http://localhost");
    let connection = Http2Connection::lazy_unix(server.socket(), authority.clone()).shared(1);
    let client = mu_proto::LayoutServiceClient::new(connection, ClientConfig::new(authority));
    let request = mu_proto::SaveLayoutRequest {
        name: "mine".to_owned(),
        plan: lines(TWO_LINES).into(),
        base_version: base.to_owned(),
        ..Default::default()
    };
    let refused = client.save_layout(request).await;
    refused.map(drop).expect_err("a conflict").code
}

#[tokio::test]
async fn a_refused_save_gives_the_existing_version() {
    let dir = mine(&["output", "editor above main"]);
    let server = start(dir.path()).await;
    let version = version_of(&server, "mine").await;
    let older = mu_client::LayoutVersion::named("older".to_owned());
    assert_eq!(
        [
            conflict_of(&server, None).await,
            conflict_of(&server, older.as_ref()).await
        ],
        [
            (
                Some(version.clone()),
                "a layout named mine exists".to_owned()
            ),
            (
                Some(version),
                "the layout mine changed first, so nothing is saved".to_owned()
            )
        ]
    );
    assert_eq!(
        [code_of(&server, "").await, code_of(&server, "older").await],
        [ErrorCode::AlreadyExists, ErrorCode::FailedPrecondition]
    );
}

// An edit starts from the file on the disk.

#[tokio::test]
async fn an_edit_keeps_a_hand_edit() {
    let dir = mine(TWO_LINES);
    let server = start(dir.path()).await;
    let edited = ["output", "editor below main", "tabs at top"];
    fs::write(dir.path().join(FILE), layout_file(&edited)).unwrap();
    let side = "output as side right of main";
    let output = layout(&server, &["block-place", "mine", side]).await;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        place_of(dir.path(), "mine"),
        [&edited[..], &[side]].concat()
    );
}

#[tokio::test]
async fn an_edit_of_a_file_that_became_bad() {
    let dir = mine(TWO_LINES);
    let server = start(dir.path()).await;
    fs::write(dir.path().join(FILE), "place = ").unwrap();
    let output = layout(&server, &["block-place", "mine", "tabs at top"]).await;
    assert!(
        output.status.code() == Some(1) && stderr(&output).contains(FILE),
        "{}",
        stderr(&output)
    );
    assert_eq!(
        fs::read_to_string(dir.path().join(FILE)).unwrap(),
        "place = "
    );
}

#[tokio::test]
async fn an_edit_of_a_file_that_is_gone() {
    let dir = mine(TWO_LINES);
    let server = start(dir.path()).await;
    fs::remove_file(dir.path().join(FILE)).unwrap();
    let output = layout(&server, &["block-place", "mine", "tabs at top"]).await;
    assert!(
        output.status.code() == Some(1) && stderr(&output).contains("mine"),
        "{}",
        stderr(&output)
    );
    assert!(!dir.path().join(FILE).exists());
}

#[tokio::test]
async fn an_edit_of_a_new_file() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let dir = dir.file(FILE, &layout_file(TWO_LINES));
    let output = layout(&server, &["block-place", "mine", "tabs at top"]).await;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        place_of(dir.path(), "mine"),
        ["output", "editor below main", "tabs at top"]
    );
}

#[tokio::test]
async fn an_edit_reads_only_a_layout_file() {
    let dir = ConfigDir::empty().file("clients/global.toml", "echo = \"show\"\n");
    let server = start(dir.path()).await;
    let output = layout(&server, &["block-place", "../global", "tabs at top"]).await;
    assert!(
        stderr(&output).contains("no good layout is named"),
        "{}",
        stderr(&output)
    );
}

// An edit of a built-in layout whose new name is taken.

/// Runs `mu layout block-hide default tabs --device laptop` with `flags`.
async fn hide_tabs(server: &ServerProcess, flags: &[&str]) -> Output {
    let args = ["block-hide", "default", "tabs", "--device", "laptop"];
    layout(server, &[&args[..], flags].concat()).await
}

/// A configuration directory with the layout file `laptop` of [`TWO_LINES`].
fn with_laptop() -> ConfigDir {
    ConfigDir::empty().file("clients/layouts/laptop.toml", &layout_file(TWO_LINES))
}

#[tokio::test]
async fn an_edit_does_not_replace_another_layout() {
    let dir = with_laptop();
    let server = start(dir.path()).await;
    let output = hide_tabs(&server, &[]).await;
    let error = stderr(&output);
    assert_eq!(output.status.code(), Some(1), "{error}");
    assert!(
        error.contains("a layout named laptop exists. Use --replace to replace it"),
        "{error}"
    );
    assert_eq!(place_of(dir.path(), "laptop"), TWO_LINES);
    assert!(!device_file(dir.path()).exists());
}

#[tokio::test]
async fn an_edit_replaces_a_layout_on_request() {
    let dir = with_laptop();
    let server = start(dir.path()).await;
    let output = hide_tabs(&server, &["--replace"]).await;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        place_of(dir.path(), "laptop"),
        ["output", "editor below main", "statusline below editor"]
    );
    let shown = show_config(&server).await;
    assert!(shown.contains("layout = \"laptop\""), "{shown}");
}

#[tokio::test]
async fn the_replace_flag_with_a_free_name() {
    let dir = ConfigDir::empty();
    let server = start(dir.path()).await;
    let output = hide_tabs(&server, &["--replace"]).await;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(place_of(dir.path(), "laptop").len(), 3);
}

#[tokio::test]
async fn the_replace_flag_with_a_player_layout() {
    let dir = mine(&["output", "editor below main", "tabs at top"]);
    let server = start(dir.path()).await;
    let output = layout(&server, &["block-hide", "mine", "tabs", "--replace"]).await;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(place_of(dir.path(), "mine"), TWO_LINES);
}

/// A configuration directory with the layout file `bare` of [`TWO_LINES`].
fn with_bare() -> ConfigDir {
    ConfigDir::empty().file("clients/layouts/bare.toml", &layout_file(TWO_LINES))
}

#[tokio::test]
async fn a_new_verb() {
    let dir = with_bare();
    let server = start(dir.path()).await;
    let output = layout(&server, &["plan-show", "bare"]).await;
    let shown = stdout(&output);
    assert!(
        output.status.success()
            && shown.lines().any(|line| line == "1. output")
            && shown.lines().any(|line| line == "2. editor below main"),
        "{shown}{}",
        stderr(&output)
    );
}

#[tokio::test]
async fn an_old_verb_of_mu_layout() {
    let dir = with_bare();
    let server = start(dir.path()).await;
    let output = layout(&server, &["hide", "bare", "notes"]).await;
    assert!(
        output.status.code() == Some(2) && stderr(&output).contains("hide"),
        "{}",
        stderr(&output)
    );
}

#[tokio::test]
async fn an_old_verb_of_mu_world() {
    let output = mu_async(&["world", "password", "alpha/aria"], &[]).await;
    assert!(
        output.status.code() == Some(2) && stderr(&output).contains("password"),
        "{}",
        stderr(&output)
    );
}

#[tokio::test]
async fn the_current_world_in_an_output() {
    let dir = with_bare();
    let server = start(dir.path()).await;
    let current = layout(
        &server,
        &["output-set", "--worlds", "current", "bare", "main"],
    )
    .await;
    let focus = layout(
        &server,
        &["output-set", "--worlds", "focus", "bare", "main"],
    )
    .await;
    assert_eq!(
        (
            current.status.code(),
            focus.status.code(),
            stderr(&focus).contains("focus")
        ),
        (Some(0), Some(1), true),
        "{}{}",
        stderr(&current),
        stderr(&focus)
    );
}

#[tokio::test]
async fn an_unknown_group_in_a_file() {
    let lines: Vec<&str> = TWO_LINES
        .iter()
        .copied()
        .chain(["[outputs.main]", "group = \"world\""])
        .collect();
    bad_layout(&lines, &[FILE, "outputs.main.group", "world"]).await;
}

#[tokio::test]
async fn the_two_groups_in_a_file() {
    let tail = "[outputs.main]\ngroup = \"stream\"\n[outputs.side]\ngroup = \"player\"";
    let output = show_file(&with_tail(SIDE, tail)).await;
    let text = stdout(&output);
    assert!(
        output.status.code() == Some(0)
            && text.lines().any(|line| line == "group = \"stream\"")
            && text.lines().any(|line| line == "group = \"player\""),
        "{text}\n{}",
        stderr(&output)
    );
}

#[tokio::test]
async fn a_group_from_the_command_line() {
    let shown = edited(
        &layout_file(COMMS_LINES),
        &[&["output-set", "mine", "comms", "--group", "player"]],
    )
    .await;
    assert!(
        shown.iter().any(|line| line == "group = \"player\""),
        "{shown:?}"
    );
}

#[tokio::test]
async fn a_bad_group_from_the_command_line() {
    refused_on(
        &with_tail(COMMS_LINES, "[outputs.comms]\ngroup = \"stream\""),
        &["output-set", "mine", "comms", "--group", "players"],
        "--group: players",
    )
    .await;
}

#[tokio::test]
async fn rename_from_the_shell() {
    let dir = mine(SIDE);
    let server = start(dir.path()).await;
    let output = layout(&server, &["block-rename", "mine", "side", "comms"]).await;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        place_of(dir.path(), "mine")[2],
        "output as comms right of main"
    );
}

#[tokio::test]
async fn a_rename_to_the_same_name_writes_nothing() {
    let dir = mine(SIDE);
    let file = dir.path().join("clients/layouts/mine.toml");
    let commented = format!("# mine\n{}", std::fs::read_to_string(&file).unwrap());
    std::fs::write(&file, &commented).unwrap();
    let server = start(dir.path()).await;
    for (name, block) in [("mine", "side"), ("default", "main")] {
        let new = block.to_uppercase();
        let args = ["block-rename", name, block, &new, "--device", "laptop"];
        let output = layout(&server, &args).await;
        assert!(output.status.success(), "{}", stderr(&output));
    }
    assert_eq!(std::fs::read_to_string(&file).unwrap(), commented);
    assert!(!dir.path().join("clients/devices/laptop.toml").exists());
}

#[tokio::test]
async fn a_rename_to_a_taken_name() {
    let dir = mine(SIDE);
    let server = start(dir.path()).await;
    let output = layout(&server, &["block-rename", "mine", "side", "main"]).await;
    assert!(
        output.status.code() == Some(1) && stderr(&output).contains("main"),
        "{}",
        stderr(&output)
    );
    assert_eq!(place_of(dir.path(), "mine"), SIDE);
}

#[tokio::test]
async fn a_rename_onto_a_leftover_table_says_so() {
    let text = format!(
        "{}\n[outputs.channels]\nshow = [\"chan-*\"]\n",
        layout_file(&[
            "output",
            "editor below main",
            "output as main-2 right of main"
        ])
    );
    let dir = ConfigDir::empty().file("clients/layouts/mine.toml", &text);
    let server = start(dir.path()).await;
    let output = layout(&server, &["block-rename", "mine", "main-2", "channels"]).await;
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stderr(&output).contains("channels"), "{}", stderr(&output));
}
