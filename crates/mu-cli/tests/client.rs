//! The scenarios of `mu client` on the built binary, in a pseudo-terminal of 80 by 24.

use std::time::Duration;

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use mu_client::PortalClient;
use mu_proto::{EventKind, Source, WorldState};

use mu_core::telnet::{DO, GA, IAC, WONT};
use mu_fake_server::{Listening, Script, ScriptedGame};
use support::old_journal::write_old_lines;
use support::process::{
    Answers, BOUND, Look, PtyClient, PtyOn, Reaper, Relay, SERVING, ServerBuilder, ServerProcess,
    Session, TWO_WORLDS, greeting, mu_on_pty, named, private_tempdir, screen_after_reads,
    server_url,
};
use support::{
    BARE, BASE_GAME, ConfigDir, game_file, layout_file, mode, mu_async, place_of, reload, rule,
    stderr,
};

mod support;

use support::SendText as _;

#[tokio::test]
async fn a_client_with_no_server_starts_one() {
    let dir = private_tempdir();
    let run = dir.path().join("run");
    let log = run.join("server.log");
    let _reaper = Reaper(log.clone());
    let socket = run.join("mu.sock");
    let mut client = PtyClient::start(&socket, dir.path());
    client
        .wait_top("no worlds", |top| top.trim() == "no worlds")
        .await;
    assert_eq!(mode(&run), 0o700);
    client.send(b"\x03\x03");
    assert!(
        client
            .exit_within(BOUND)
            .await
            .expect("the client exits")
            .success()
    );
    // The server outlives the client that started it.
    assert_eq!(
        PortalClient::unix(&socket)
            .list_worlds()
            .await
            .unwrap()
            .len(),
        0
    );
    let log = std::fs::read_to_string(&log).unwrap();
    assert!(log.lines().any(|line| line.starts_with(SERVING)), "{log}");
}

#[tokio::test]
async fn two_clients_start_at_the_same_time() {
    let dir = private_tempdir();
    let run = dir.path().join("run");
    let log = run.join("server.log");
    let _reaper = Reaper(log.clone());
    let socket = run.join("mu.sock");
    let first = PtyClient::start(&socket, dir.path());
    let second = PtyClient::start(&socket, dir.path());
    for client in [&first, &second] {
        client
            .wait_top("no worlds", |top| top.trim() == "no worlds")
            .await;
    }
    let log = std::fs::read_to_string(&log).unwrap();
    let served: Vec<&str> = log
        .lines()
        .filter(|line| line.starts_with(SERVING))
        .collect();
    assert_eq!(served.len(), 1, "{log}");
    assert!(served[0].contains(&socket.display().to_string()), "{log}");
}

#[tokio::test]
async fn no_server_answers_in_time() {
    let dir = private_tempdir();
    let socket = dir.path().join("s.sock");
    // The held lock makes the server that the client starts refuse to serve.
    let lock = std::fs::File::create(mu_server::lock_path(&socket)).unwrap();
    lock.try_lock().unwrap();
    let mut client = PtyClient::start(&socket, dir.path());
    assert!(
        client.exit_within(Duration::from_secs(4)).await.is_none(),
        "exited before 4 seconds"
    );
    // 5 seconds in all, and a margin for the start of the process.
    let status = client
        .exit_within(Duration::from_secs(3))
        .await
        .expect("the client exits within 7 seconds");
    assert_eq!(status.exit_code(), 1);
    let screen = client.contents().replace('\n', "");
    let log = dir.path().join("server.log");
    for name in [socket.display().to_string(), log.display().to_string()] {
        assert!(
            screen.contains(&name),
            "{name} is not on the screen:\n{screen}"
        );
    }
}

/// In the layout `default`, the rule above the statusline and the statusline take the two
/// bottom rows, and the editor ends on the row above them.
const BELOW_THE_EDITOR: usize = 2;

/// The last `count` rows of the editor of the layout `default`, with no trailing spaces.
fn editor_rows(rows: &[String], count: usize) -> Vec<&str> {
    let end = rows.len() - BELOW_THE_EDITOR;
    rows[end - count..end]
        .iter()
        .map(|row| row.trim_end())
        .collect()
}

/// A server with two worlds, and a client on it that shows the greeting of `alpha/aria`.
async fn attached() -> (Session, PtyClient) {
    let session = Session::with_worlds(TWO_WORLDS).await;
    let client = PtyClient::start(session.server.socket(), session.server.dir().path());
    client.wait_greeting().await;
    (session, client)
}

#[tokio::test]
async fn typed_line_reaches_the_server() {
    let (mut session, mut client) = attached().await;
    client.send(b"hi\r");
    let event = session
        .until("the player event", |event| {
            event.kind == EventKind::EVENT_KIND_INPUT
        })
        .await;
    assert_eq!(
        (event.world.as_str(), event.text.as_str()),
        ("alpha/aria", "hi")
    );
    client
        .wait_rows("an empty input line", |rows| editor_rows(rows, 1) == [""])
        .await;
}

#[tokio::test]
async fn empty_enter_reaches_the_server() {
    let (mut session, mut client) = attached().await;
    client.send(b"\r");
    let event = session
        .until("the player event", |event| {
            event.kind == EventKind::EVENT_KIND_INPUT
        })
        .await;
    assert_eq!(
        (event.world.as_str(), event.text.as_str()),
        ("alpha/aria", "")
    );
}

/// Runs `mu client` with the URL of a socket in a new empty directory, and a terminal on `on`
/// only, and asserts the refusal and the empty directory.
fn refused_without_terminal(on: PtyOn) {
    let dir = private_tempdir();
    let url = server_url(&dir.path().join("s.sock"));
    let output = mu_on_pty(&["client", "--server", &url], on, dir.path());
    let stderr = stderr(&output);
    assert_eq!(output.status.code(), Some(1), "{on:?}");
    assert!(stderr.contains("terminal"), "{on:?}: {stderr}");
    assert!(!stderr.contains("not implemented"), "{on:?}");
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0, "{on:?}");
}

#[test]
fn no_terminal() {
    refused_without_terminal(PtyOn::Stdin);
}

#[test]
fn no_terminal_on_stdin() {
    refused_without_terminal(PtyOn::Stdout);
}

/// The count of the rows that name a loss of the server.
fn loss_rows(rows: &[String]) -> usize {
    rows.iter()
        .filter(|row| row.contains("the client lost the server: "))
        .count()
}

#[tokio::test]
async fn lost_stream_resumes_through_relay() {
    let server = ServerBuilder::new().fake_worlds(TWO_WORLDS).start().await;
    let relay = Relay::start(&server.dir().path().join("relay.sock"), server.socket());
    let mut client = PtyClient::start(relay.socket(), server.dir().path());
    client.wait_greeting().await;
    relay.hold();
    assert!(relay.cut() >= 1, "no connection to cut");
    client
        .wait_top("disconnected", |top| top.contains("disconnected"))
        .await;
    // The alert bar and the output both show the notice. Esc removes the alert bar.
    client
        .wait_rows("the notice in the alert bar and in the output", |rows| {
            loss_rows(rows) == 2
        })
        .await;
    client.send(b"\x1b");
    client
        .wait_rows("the notice in the output alone", |rows| {
            loss_rows(rows) == 1
        })
        .await;
    relay.release();
    server
        .client()
        .send_text("alpha/aria", "after the cut")
        .await
        .unwrap();
    let line = "You say, \"after the cut\"";
    client
        .wait_rows("the line after the cut", |rows| {
            rows.iter().any(|row| row.trim() == line) && !rows[0].contains("disconnected")
        })
        .await;
    let rows = client.rows();
    assert_eq!(
        (
            rows.iter().filter(|row| row.trim() == line).count(),
            loss_rows(&rows)
        ),
        (1, 1),
        "{}",
        client.contents()
    );
}

/// A server with `alpha/aria` on a game that sent the lines `line-001` to `line-200`, which are
/// all in the journal. The client reads an HTTP/2 frame only when it has all of it, and a frame
/// has at most 16 KiB. The dots of each line put `line-050` after the first frame of the replay,
/// so a stall there leaves the client in the catch-up.
async fn recorded_lines() -> (Session, (Listening, ConfigDir)) {
    let dots = ".".repeat(400);
    let lines: Vec<String> = (1..=200)
        .map(|n| format!("line-{n:03} {dots}\r\n"))
        .collect();
    let game = ScriptedGame::new(Script::new().send(lines.concat()).silent());
    let (mut session, held) = server_on_game(&game, "").await;
    session
        .line("alpha/aria", &format!("line-200 {dots}"))
        .await;
    (session, held)
}

/// Waits until a row of the screen holds `text`.
async fn wait_text(client: &PtyClient, text: &str) {
    client
        .wait_rows(text, |rows| rows.iter().any(|row| row.contains(text)))
        .await;
}

#[tokio::test]
async fn the_replay_is_drawn_once() {
    let (session, _held) = recorded_lines().await;
    let mut client = PtyClient::start(session.server.socket(), session.server.dir().path());
    wait_text(&client, "line-200").await;
    let output = client.output();
    let count = |text: &[u8]| {
        output
            .windows(text.len())
            .filter(|part| *part == text)
            .count()
    };
    assert_eq!(count(b"line-001"), 0, "the client drew the replay");
    // Each frame of the box hides the cursor. The box draws a frame for each wait, and not for
    // each of the more than 200 events.
    let frames = count(b"\x1b[?25l");
    assert!(frames < 200, "{frames} frames");
    // Alt+Home goes to the first line.
    client.send(b"\x1b[1;3H");
    wait_text(&client, "line-001").await;
}

/// A client on [`recorded_lines`] that shows the box of the catch-up. The relay stalls before
/// `line-050`.
async fn in_a_catch_up() -> (Session, Relay, PtyClient, (Listening, ConfigDir)) {
    let (session, held) = recorded_lines().await;
    let dir = session.server.dir().path().to_owned();
    let relay = Relay::start(&dir.join("relay.sock"), session.server.socket());
    relay.stall_at("line-050");
    let client = PtyClient::start(relay.socket(), &dir);
    wait_text(&client, "loading the journal").await;
    (session, relay, client, held)
}

/// Sends Ctrl+C and waits for its hint, so the client read all input before it. Then ends the
/// stall of `relay`, waits for the last line of the replay, and sends the line `marker`. If
/// `dropped`, the catch-up drops text, so the client holds that line and it takes a second Enter.
/// The result is the first text of the player that the server recorded.
async fn first_text_after(
    session: &mut Session,
    relay: &Relay,
    client: &mut PtyClient,
    dropped: bool,
) -> String {
    client.send(b"\x03");
    wait_text(client, "press ctrl+c again to quit").await;
    relay.end_stall();
    wait_text(client, "line-200").await;
    client.send(b"marker\r");
    if dropped {
        wait_text(client, "not sent: typed text was dropped").await;
        client.send(b"\r");
    }
    session
        .until("the first text of the player", |event| {
            event.source == Source::SOURCE_PLAYER
        })
        .await
        .text
}

#[tokio::test]
async fn quit_during_a_catch_up() {
    let (_session, _relay, mut client, _held) = in_a_catch_up().await;
    client.send(b"\x03\x03");
    let status = client.exit_within(BOUND).await.expect("the client exits");
    assert!(status.success(), "{status:?}");
}

#[tokio::test]
async fn input_during_a_catch_up_is_lost() {
    let (mut session, relay, mut client, _held) = in_a_catch_up().await;
    client.send(b"typed\rhalf\x1b[200~pasted\x1b[201~");
    client.send(&mouse("wheel-up", 10, 10));
    let text = first_text_after(&mut session, &relay, &mut client, true).await;
    assert_eq!(text, "marker");
}

#[tokio::test]
async fn a_thousand_mouse_reports_during_a_catch_up() {
    let (mut session, relay, mut client, _held) = in_a_catch_up().await;
    client.send(&mouse("wheel-up", 10, 10).repeat(1000));
    let text = first_text_after(&mut session, &relay, &mut client, false).await;
    assert_eq!(text, "marker");
}

#[tokio::test]
async fn ctrl_c_quits_client_only() {
    let server = ServerBuilder::new().fake_worlds(TWO_WORLDS).start().await;
    let mut client = PtyClient::start(server.socket(), server.dir().path());
    client.wait_greeting().await;
    client.send(b"\x03\x03");
    let status = client.exit_within(BOUND).await.expect("the client exits");
    assert!(status.success(), "{status:?}");
    let worlds = server.client().list_worlds().await.unwrap();
    assert_eq!(worlds.len(), 2);
    assert!(
        worlds
            .iter()
            .all(|world| world.state == WorldState::WORLD_STATE_CONNECTED)
    );
}

/// A server with the configured world `alpha/aria` on `game`, and a client on it. The game
/// listens and the configuration stays until the last part drops.
async fn on_game(game: &ScriptedGame) -> (Session, PtyClient, (Listening, ConfigDir)) {
    on_game_with(game, "", Answers::Default).await
}

/// [`on_game`], with `more` in the character file and `answers` to the probe of the client.
async fn on_game_with(
    game: &ScriptedGame,
    more: &str,
    answers: Answers,
) -> (Session, PtyClient, (Listening, ConfigDir)) {
    let (session, held) = server_on_game(game, more).await;
    let client = PtyClient::start_with(
        session.server.socket(),
        session.server.dir().path(),
        answers,
    );
    (session, client, held)
}

/// A server with the configured world `alpha/aria` on `game`, with `more` in the character file.
async fn server_on_game(game: &ScriptedGame, more: &str) -> (Session, (Listening, ConfigDir)) {
    let listening = game.listen().await.unwrap();
    let character = format!("autoconnect = true\n{more}");
    let conf = ConfigDir::tcp_world(listening.addr().port(), &character);
    let session = Session::start(ServerBuilder::new().arg("--config").arg(conf.path())).await;
    (session, (listening, conf))
}

/// The character setting of a game that sends UTF-8.
const UTF8: &str = "charset = \"utf-8\"\n";

/// The family emoji `👨‍👩‍👧`, a grapheme of the ZWJ class.
const FAMILY: &str = "👨\u{200D}👩\u{200D}👧";

/// Waits until the row whose text starts with the man of [`FAMILY`], right of the status column,
/// has `x` at the 0-based column `col`.
async fn x_at(client: &PtyClient, col: u16) {
    let has = |screen: &vt100::Screen, row, col, text: &str| {
        screen
            .cell(row, col)
            .is_some_and(|cell| cell.contents().starts_with(text))
    };
    client
        .wait_screen(&format!("x at column {}", col + 1), |screen| {
            (0..24).any(|row| has(screen, row, 1, "👨") && has(screen, row, col, "x"))
        })
        .await;
}

fn family_game() -> ScriptedGame {
    ScriptedGame::new(
        Script::new()
            .send(format!("{FAMILY}x\r\n").as_bytes())
            .silent(),
    )
}

#[tokio::test]
async fn probe_adds_code_point_widths() {
    let game = family_game();
    let (_session, client, _held) = on_game_with(&game, UTF8, Answers::ZwjWidth(8)).await;
    x_at(&client, 9).await;
}

#[tokio::test]
async fn probe_with_no_answer() {
    let game = family_game();
    let (_session, mut client, _held) = on_game_with(&game, UTF8, Answers::None).await;
    client
        .wait_top("the world", |top| top.contains("alpha/aria"))
        .await;
    x_at(&client, 3).await;
    client
        .wait_rows("the alert bar of no widths", |rows| {
            rows.iter()
                .any(|row| row.contains("the terminal gave no character widths"))
        })
        .await;
    // The alert bar shows the same text, so the check reads the line after a dismiss.
    dismiss(&mut client).await;
    client
        .wait_rows("the notice of no widths", |rows| {
            rows.iter().any(|row| {
                support::pane_text(row).starts_with("🔶 the terminal gave no character widths")
            })
        })
        .await;
}

#[tokio::test]
async fn late_answer() {
    let session = Session::with_worlds(TWO_WORLDS).await;
    let mut client = PtyClient::start_with(
        session.server.socket(),
        session.server.dir().path(),
        Answers::Late,
    );
    client.wait_greeting().await;
    // The late answers went out before the frame of the greeting, so the client reads them
    // before this key.
    client.send(b"z");
    client
        .wait_rows("only z on the input line", |rows| {
            editor_rows(rows, 1) == ["z"]
        })
        .await;
}

#[tokio::test]
async fn colors_on_the_terminal() {
    let game = ScriptedGame::new(
        Script::new()
            .send(b"\x1b[1;31mred\x1b[0m plain\r\n")
            .silent(),
    );
    let (_session, client, _held) = on_game(&game).await;
    client
        .wait_rows("the colored line", |rows| {
            rows.iter()
                .any(|row| support::pane_text(row).trim_end() == "red plain")
        })
        .await;
    let looks = client.looks("red plain");
    assert_eq!(
        (&looks[..3], &looks[3..]),
        (
            &[(vt100::Color::Idx(1), true); 3][..],
            &[(vt100::Color::Default, false); 6][..]
        )
    );
}

#[tokio::test]
async fn line_in_two_reads() {
    let game = ScriptedGame::new(
        Script::new()
            .send(b"hel")
            .wait_for(b"x")
            .send(b"lo\r\n")
            .silent(),
    );
    let (_session, mut client, _held) = on_game(&game).await;
    client
        .wait_rows("the unfinished line", |rows| {
            rows.iter()
                .any(|row| support::pane_text(row).trim_end() == "hel")
        })
        .await;
    client.send(b"x\r");
    client
        .wait_rows("the finished line", |rows| {
            rows.iter()
                .any(|row| support::pane_text(row).trim_end() == "hello")
        })
        .await;
    let rows = client.rows();
    let shown: Vec<&str> = rows
        .iter()
        .map(|row| row.trim_end())
        .filter(|row| support::pane_text(row).starts_with("hel"))
        .collect();
    // The status column of a line of the game is empty.
    assert_eq!(shown, [" hello"], "{}", client.contents());
}

/// The bytes of an SGR mouse report at the cell `col`, `row`, counted from 0: a press, a drag or
/// a release of the left button, a move with no button down, or a step of the wheel.
fn mouse(kind: &str, col: usize, row: usize) -> Vec<u8> {
    let (button, end) = match kind {
        "press" => (0, 'M'),
        "drag" => (32, 'M'),
        "move" => (35, 'M'),
        "wheel-up" => (64, 'M'),
        "wheel-down" => (65, 'M'),
        _ => (0, 'm'),
    };
    format!("\x1b[<{button};{};{}{end}", col + 1, row + 1).into_bytes()
}

#[tokio::test]
async fn copy_by_drag() {
    let (_session, mut client) = attached().await;
    let said = "You say, \"hello\"";
    client.send(b"hello\r");
    client
        .wait_rows("the answer", |rows| {
            rows.iter()
                .any(|row| support::pane_text(row).trim_end() == said)
        })
        .await;
    let row = client
        .rows()
        .iter()
        .position(|row| support::pane_text(row).trim_end() == said)
        .unwrap();
    // The status column is left of the text.
    let h = 1 + said.find('h').unwrap();
    let o = h + 4;
    client.send(&mouse("press", h, row));
    client.send(&mouse("drag", o, row));
    client.send(&mouse("release", o, row));
    client
        .wait_output("the OSC 52 copy", b"\x1b]52;c;aGVsbG8=\x1b\\")
        .await;
    let want: Vec<bool> = (0..80).map(|col| (h..=o).contains(&col)).collect();
    let row = u16::try_from(row).unwrap();
    client
        .wait_screen("the reversed cells", |screen| {
            (0..80)
                .map(|col| screen.cell(row, col).is_some_and(vt100::Cell::inverse))
                .collect::<Vec<_>>()
                == want
        })
        .await;
}

/// The sequences that turn off mouse capture: SGR reports, any motion, drag, and press and release.
const MOUSE_OFF: [&[u8]; 4] = [
    b"\x1b[?1006l",
    b"\x1b[?1003l",
    b"\x1b[?1002l",
    b"\x1b[?1000l",
];

/// Starts a client with `answers`, presses Ctrl+C, and returns every byte that the client wrote
/// after the greeting. The exit from the alternate screen comes after the modes.
async fn output_at_exit(answers: Answers) -> Vec<u8> {
    let (mut output, started) = run_to_exit(answers).await;
    output.split_off(started)
}

/// Starts a client with `answers`, presses Ctrl+C, and returns every byte that the client wrote,
/// with the length of the output at the greeting.
async fn run_to_exit(answers: Answers) -> (Vec<u8>, usize) {
    let session = Session::with_worlds(TWO_WORLDS).await;
    let mut client = PtyClient::start_with(
        session.server.socket(),
        session.server.dir().path(),
        answers,
    );
    client.wait_greeting().await;
    let started = client.output().len();
    client.send(b"\x03\x03");
    assert!(
        client
            .exit_within(BOUND)
            .await
            .expect("the client exits")
            .success()
    );
    client
        .wait_output("the exit from the alternate screen", b"\x1b[?1049l")
        .await;
    (client.output(), started)
}

fn holds(output: &[u8], needle: &[u8]) -> bool {
    output.windows(needle.len()).any(|window| window == needle)
}

#[tokio::test]
async fn modes_at_exit() {
    let output = output_at_exit(Answers::Default).await;
    let off: Vec<bool> = MOUSE_OFF
        .iter()
        .chain([&&b"\x1b[?2027l"[..]])
        .map(|sequence| holds(&output, sequence))
        .collect();
    assert_eq!(off, [true; 5], "{}", output.escape_ascii());
}

#[tokio::test]
async fn late_mode_reply_still_turns_mode_2027_off() {
    let output = output_at_exit(Answers::Late).await;
    assert!(holds(&output, b"\x1b[?2027l"), "{}", output.escape_ascii());
}

#[tokio::test]
async fn late_reply_of_mode_2027_as_set_keeps_it_on() {
    let output = output_at_exit(Answers::LateGraphemeModeSet).await;
    assert!(!holds(&output, b"\x1b[?2027l"), "{}", output.escape_ascii());
}

#[tokio::test]
async fn mode_2027_already_on() {
    let output = output_at_exit(Answers::GraphemeModeSet).await;
    let mouse_off: Vec<bool> = MOUSE_OFF
        .iter()
        .map(|sequence| holds(&output, sequence))
        .collect();
    assert_eq!(
        (mouse_off, holds(&output, b"\x1b[?2027l")),
        (vec![true; 4], false),
        "{}",
        output.escape_ascii()
    );
}

const BEGIN_UPDATE: &[u8] = b"\x1b[?2026h";
const END_UPDATE: &[u8] = b"\x1b[?2026l";

/// The position of the last `needle` in `output`.
fn last_at(output: &[u8], needle: &[u8]) -> Option<usize> {
    output
        .windows(needle.len())
        .rposition(|window| window == needle)
}

/// `output` without each synchronized update, from an ESC `[?2026h` to the next ESC `[?2026l`
/// or to the end of `output`.
fn outside_updates(mut output: &[u8]) -> Vec<u8> {
    let mut outside = Vec::new();
    while let Some(begin) = output
        .windows(BEGIN_UPDATE.len())
        .position(|window| window == BEGIN_UPDATE)
    {
        outside.extend_from_slice(&output[..begin]);
        output = &output[begin..];
        output = match output
            .windows(END_UPDATE.len())
            .position(|window| window == END_UPDATE)
        {
            Some(end) => &output[end + END_UPDATE.len()..],
            None => &[],
        };
    }
    outside.extend_from_slice(output);
    outside
}

/// Whether `output` moves the cursor to a row and a column, or shows the cursor. A move is
/// CSI `<row>;<column>H`, the one form in which termina writes the moves of ratatui.
fn moves_or_shows_the_cursor(output: &[u8]) -> bool {
    let text = String::from_utf8_lossy(output);
    let moves = text.split("\x1b[").skip(1).any(|part| {
        let end = part
            .find(|c: char| !(c.is_ascii_digit() || c == ';'))
            .unwrap_or(part.len());
        part[..end].contains(';') && part[end..].starts_with('H')
    });
    moves || holds(output, b"\x1b[?25h")
}

#[tokio::test]
async fn a_scroll_is_one_synchronized_update() {
    let (_session, mut client) = attached().await;
    for line in 0..30 {
        client.send(format!("scroll {line:02}\r").as_bytes());
    }
    wait_text(&client, "scroll 29\"").await;
    // The output after the end of the last whole update, so the slice does not start in the
    // middle of a frame.
    let output = client.output();
    let started = last_at(&output, END_UPDATE).map_or(output.len(), |at| at + END_UPDATE.len());
    client.send(b"scroll 30\r");
    wait_text(&client, "scroll 30\"").await;
    let output = client.output().split_off(started);
    assert!(
        holds(&output, BEGIN_UPDATE) && !moves_or_shows_the_cursor(&outside_updates(&output)),
        "{}",
        output.escape_ascii()
    );
}

#[tokio::test]
async fn mode_2026_at_exit() {
    let (output, _) = run_to_exit(Answers::Default).await;
    let count = |needle: &[u8]| {
        output
            .windows(needle.len())
            .filter(|window| *window == needle)
            .count()
    };
    // Each frame writes one begin and one end. The exit writes one more end, after the last
    // begin and before the sequences that turn off mouse capture. The end of a link, which a
    // failed frame can leave open, comes directly after it.
    let begin = last_at(&output, BEGIN_UPDATE);
    let reset = last_at(&output, b"\x1b[?2026l\x1b]8;;\x1b\\\x1b[?1006l");
    assert_eq!(
        (
            count(END_UPDATE),
            matches!((begin, reset), (Some(begin), Some(reset)) if begin < reset)
        ),
        (count(BEGIN_UPDATE) + 1, true),
        "{}",
        output.escape_ascii()
    );
}

#[tokio::test]
async fn failed_start_leaves_the_terminal_as_it_was() {
    let session = Session::with_worlds(TWO_WORLDS).await;
    let mut client = PtyClient::start_sized(
        session.server.socket(),
        session.server.dir().path(),
        Answers::Default,
        (0, 0),
    );
    let status = client.exit_within(BOUND).await.expect("the client exits");
    let output = client.output();
    let entered = holds(&output, b"\x1b[?1049h") || holds(&output, b"\x1b[?1000h");
    assert_eq!(
        (status.success(), entered && !holds(&output, b"\x1b[?1049l")),
        (false, false)
    );
}

// The pose editor.

#[tokio::test]
async fn a_pose_of_two_lines() {
    let (_session, mut client) = attached().await;
    // Ctrl+J is the byte LF.
    client.send(b"one\ntwo\r");
    client
        .wait_rows("the joined pose, and an empty editor of one row", |rows| {
            rows.iter().any(|row| row.contains("You say, \"one%rtwo\""))
                && editor_rows(rows, 1) == [""]
                && !rows
                    .iter()
                    .any(|row| support::pane_text(row).trim_end() == "one")
        })
        .await;
}

#[tokio::test]
async fn alt_enter_sends_each_line() {
    let (_session, mut client) = attached().await;
    // Alt+Enter is ESC and CR.
    client.send(b"one\ntwo\x1b\r");
    client
        .wait_rows("an answer to each line, in order", |rows| {
            let at = |text: &str| rows.iter().position(|row| row.contains(text));
            match (at("You say, \"one\""), at("You say, \"two\"")) {
                (Some(one), Some(two)) => one < two && editor_rows(rows, 1) == [""],
                _ => false,
            }
        })
        .await;
}

#[tokio::test]
async fn a_line_break_that_the_world_refuses() {
    let game = ScriptedGame::new(Script::new().send("Welcome.\r\n").silent());
    let listening = game.listen().await.unwrap();
    let port = listening.addr().port();
    // A type with no `extends` sets no line break.
    let conf = ConfigDir::tcp_world(port, "autoconnect = true\n")
        .file("types/plain.toml", "")
        .file(
            "games/alpha.toml",
            &format!("extends = \"plain\"\nhost = \"127.0.0.1\"\nport = {port}\n"),
        );
    let session = Session::start(ServerBuilder::new().arg("--config").arg(conf.path())).await;
    let mut client = PtyClient::start(session.server.socket(), session.server.dir().path());
    // The top row can show the world before the replay ends, and the client drops each key that
    // comes during the replay.
    wait_text(&client, "Welcome.").await;
    client.send(b"one\ntwo\r");
    client
        .wait_rows("the refusal, and the two lines in the editor", |rows| {
            rows.iter()
                .any(|row| support::is_warning(row) && row.contains("line break"))
                && editor_rows(rows, 2) == ["one", "two"]
        })
        .await;
}

#[tokio::test]
async fn bracketed_paste_at_the_start_and_at_exit() {
    a_mode_at_the_start_and_at_exit("2004").await;
}

#[tokio::test]
async fn the_focus_report_at_the_start_and_at_exit() {
    a_mode_at_the_start_and_at_exit("1004").await;
}

/// Asserts that a client turns `mode` of the terminal on at its start, and off only at its exit.
async fn a_mode_at_the_start_and_at_exit(mode: &str) {
    let (on, off) = (format!("\x1b[?{mode}h"), format!("\x1b[?{mode}l"));
    let session = Session::with_worlds(TWO_WORLDS).await;
    let mut client = PtyClient::start(session.server.socket(), session.server.dir().path());
    client.wait_greeting().await;
    // The greeting is in the first frame with a world, so the mode came before it.
    assert!(holds(&client.output(), on.as_bytes()));
    assert!(!holds(&client.output(), off.as_bytes()));
    client.send(b"\x03\x03");
    assert!(client.exit_within(BOUND).await.is_some());
    client.wait_output("the mode off", off.as_bytes()).await;
}

#[tokio::test]
async fn paste_writes_no_escape() {
    let (_session, mut client) = attached().await;
    let started = client.output().len();
    client.send(b"\x1b[200~a\x1b[31mb\x07\tc\xc2\x9bd\x1b[201~");
    client
        .wait_rows("the pasted text with no control character", |rows| {
            editor_rows(rows, 1) == ["a[31mb  cd"]
        })
        .await;
    let output = client.output().split_off(started);
    assert!(!holds(&output, b"\x1b[31m"), "{}", output.escape_ascii());
}

/// Waits until the terminal cursor shows at the 0-based `row` and `col`.
async fn cursor_at(client: &PtyClient, row: u16, col: u16) {
    client
        .wait_screen(
            &format!("the cursor at row {row}, column {col}"),
            |screen| !screen.hide_cursor() && screen.cursor_position() == (row, col),
        )
        .await;
}

#[tokio::test]
async fn cursor_after_typing() {
    let (_session, mut client) = attached().await;
    client.send(b"hello");
    cursor_at(&client, 21, 5).await;
}

/// A server with two worlds, and a client in a terminal of 40 columns that shows the greeting.
async fn attached_narrow() -> (Session, PtyClient) {
    let session = Session::with_worlds(TWO_WORLDS).await;
    let client = PtyClient::start_sized(
        session.server.socket(),
        session.server.dir().path(),
        Answers::Default,
        (24, 40),
    );
    client.wait_greeting().await;
    (session, client)
}

/// Waits until the terminal cursor shows at the 0-based `row` and `col` on a screen whose rows
/// pass `rows_check`, so that no frame drawn before the last key passes.
async fn cursor_with_rows(
    client: &PtyClient,
    row: u16,
    col: u16,
    rows_check: impl Fn(&[String]) -> bool,
) {
    client
        .wait_screen(
            &format!("the cursor at row {row}, column {col}, with the rows of the editor"),
            |screen| {
                !screen.hide_cursor()
                    && screen.cursor_position() == (row, col)
                    && rows_check(&screen.rows(0, 80).collect::<Vec<_>>())
            },
        )
        .await;
}

#[tokio::test]
async fn cursor_on_a_wrapped_row_after_a_wide_grapheme() {
    let (_session, mut client) = attached_narrow().await;
    client.send(format!("{}漢字", "x".repeat(38)).as_bytes());
    let first = format!("{}漢", "x".repeat(38));
    cursor_with_rows(&client, 21, 2, |rows| {
        editor_rows(rows, 2) == [first.as_str(), "字"]
    })
    .await;
}

#[tokio::test]
async fn cursor_at_a_full_row() {
    let (_session, mut client) = attached_narrow().await;
    client.send("x".repeat(40).as_bytes());
    let full = "x".repeat(40);
    cursor_with_rows(&client, 21, 39, |rows| {
        editor_rows(rows, 1) == [full.as_str()] && !rows[20].contains('x')
    })
    .await;
}

#[tokio::test]
async fn editor_cursor_with_probed_widths() {
    let session = Session::with_worlds(TWO_WORLDS).await;
    let mut client = PtyClient::start_with(
        session.server.socket(),
        session.server.dir().path(),
        Answers::ZwjWidth(8),
    );
    client.wait_greeting().await;
    client.send(format!("{FAMILY}x").as_bytes());
    // The emoji takes 8 cells and `x` one, so the cursor is at column 10, counted from 1.
    cursor_at(&client, 21, 9).await;
}

// The kitty keyboard protocol.

const PUSH_FLAG: &[u8] = b"\x1b[>1u";
const POP_FLAG: &[u8] = b"\x1b[<1u";

#[tokio::test]
async fn terminal_with_kitty_keyboard() {
    let session = Session::with_worlds(TWO_WORLDS).await;
    let mut client = PtyClient::start_with(
        session.server.socket(),
        session.server.dir().path(),
        Answers::Kitty,
    );
    client.wait_greeting().await;
    assert!(holds(&client.output(), PUSH_FLAG));
    assert!(!holds(&client.output(), POP_FLAG));
    client.send(b"\x03\x03");
    assert!(client.exit_within(BOUND).await.is_some());
    client.wait_output("the pop of the flag", POP_FLAG).await;
}

#[tokio::test]
async fn terminal_without_kitty_keyboard() {
    let output = output_at_exit(Answers::Default).await;
    assert_eq!(
        (holds(&output, PUSH_FLAG), holds(&output, POP_FLAG)),
        (false, false),
        "{}",
        output.escape_ascii()
    );
}

#[tokio::test]
async fn shift_enter_with_kitty_keyboard() {
    let session = Session::with_worlds(TWO_WORLDS).await;
    let mut client = PtyClient::start_with(
        session.server.socket(),
        session.server.dir().path(),
        Answers::Kitty,
    );
    client.wait_greeting().await;
    // With the flag, the terminal sends Shift+Enter as CSI 13;2u.
    client.send(b"a\x1b[13;2ub");
    client
        .wait_rows("a and b on two rows of the editor", |rows| {
            editor_rows(rows, 2) == ["a", "b"]
        })
        .await;
}

#[tokio::test]
async fn late_kitty_keyboard_answer() {
    let session = Session::with_worlds(TWO_WORLDS).await;
    let mut client = PtyClient::start_with(
        session.server.socket(),
        session.server.dir().path(),
        Answers::LateKitty,
    );
    client.wait_greeting().await;
    client.send(b"z");
    client
        .wait_rows("only z in the editor", |rows| editor_rows(rows, 1) == ["z"])
        .await;
    client.send(b"\x03\x03");
    assert!(client.exit_within(BOUND).await.is_some());
    client
        .wait_output("the exit from the alternate screen", b"\x1b[?1049l")
        .await;
    assert!(!holds(&client.output(), PUSH_FLAG));
}

// Client commands on the built binary.

/// True if the server of `session` reports `world` as connected.
async fn connected(session: &Session, world: &str) -> bool {
    session
        .client
        .list_worlds()
        .await
        .unwrap()
        .into_iter()
        .find(|each| each.name == world)
        .expect("the world exists")
        .state
        == WorldState::WORLD_STATE_CONNECTED
}

/// The client of [`attached`] after a test disconnected `alpha/aria` through the API.
async fn alpha_disconnected() -> (Session, PtyClient) {
    let (mut session, client) = attached().await;
    session
        .client
        .disconnect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    (session, client)
}

/// Sends `text` and Enter to `client`, and waits until the server connects `alpha/aria` and
/// the screen shows its greeting twice.
async fn connects_alpha(text: &[u8]) {
    let (mut session, mut client) = alpha_disconnected().await;
    let after = session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await
        .seq;
    client.send(text);
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, after)
        .await;
    client
        .wait_rows("the greeting after the disconnect", |rows| {
            rows.iter()
                .filter(|row| row.trim() == "Welcome, aria.")
                .count()
                == 2
        })
        .await;
}

#[tokio::test]
async fn connect_the_world_in_focus() {
    connects_alpha(b"/world-connect\r").await;
}

#[tokio::test]
async fn a_trailing_space_is_no_argument() {
    connects_alpha(b"/world-connect \r").await;
}

#[tokio::test]
async fn disconnect_a_named_world() {
    let (mut session, mut client) = attached().await;
    client.send(b"/world-disconnect beta/bryn\r");
    session
        .kind("beta/bryn", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    assert_eq!(
        (
            connected(&session, "beta/bryn").await,
            connected(&session, "alpha/aria").await
        ),
        (false, true)
    );
}

#[tokio::test]
async fn disconnect_an_unknown_world() {
    let (session, mut client) = attached().await;
    client.send(b"/world-disconnect gamma/gil\r");
    client
        .wait_rows("a hint that names the world", |rows| {
            rows.iter()
                .any(|row| support::is_warning(row) && row.contains("gamma/gil"))
        })
        .await;
    assert!(connected(&session, "alpha/aria").await);
}

#[tokio::test]
async fn a_key_and_a_command_give_the_same_focus() {
    for input in [ALT_RIGHT, b"/world-next\r"] {
        let (_session, mut client) = attached().await;
        client.send(input);
        client
            .wait_top("beta/bryn current", |top| top.contains("[beta/bryn]"))
            .await;
    }
}

/// Waits until the server has `world` as disconnected.
async fn down(server: &ServerProcess, world: &str) {
    let client = server.client();
    wait_until(BOUND, format_args!("disconnect of {world}"), async {
        while !client
            .list_worlds()
            .await
            .unwrap()
            .iter()
            .any(|entry| entry.name == world && entry.state == WorldState::WORLD_STATE_DISCONNECTED)
        {
            tokio::task::yield_now().await;
        }
    })
    .await;
}

#[tokio::test]
async fn a_rename_by_a_verb_while_a_client_is_attached() {
    let game = ScriptedGame::new(Script::new().send("hello\r\n").silent());
    let listening = game.listen().await.unwrap();
    // No world connects by itself, so the game sends its line one time.
    let conf = ConfigDir::tcp_world(listening.addr().port(), "autoconnect = false\n")
        .file("games/beta.toml", BASE_GAME)
        .file("characters/beta/bryn.toml", "autoconnect = false\n");
    let session = Session::start(ServerBuilder::new().arg("--config").arg(conf.path())).await;
    let mut client = PtyClient::start(session.server.socket(), session.server.dir().path());
    session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    wait_text(&client, "hello").await;
    // The server renames only a disconnected world.
    session
        .client
        .disconnect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    down(&session.server, "alpha/aria").await;
    let holds_the_line = |rows: &[String]| rows.iter().any(|row| row.contains("hello"));
    client.send(ALT_RIGHT);
    client
        .wait_rows("beta/bryn current, with no line of alpha/aria", |rows| {
            rows.first().is_some_and(|top| top.contains("[beta/bryn]")) && !holds_the_line(rows)
        })
        .await;
    let url = server_url(session.server.socket());
    let rename = [
        "world",
        "rename",
        "alpha/aria",
        "alpha/cara",
        "--server",
        &url,
    ];
    let output = mu_async(&rename, &[]).await;
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let renamed = |top: &str| top.contains("alpha/cara") && !top.contains("alpha/aria");
    client.wait_top("the tab of the new name", renamed).await;
    client.send(b"/world-switch alpha/cara\r");
    client
        .wait_rows("alpha/cara current, with its line", |rows| {
            let current = |top: &String| top.contains("[alpha/cara]") && renamed(top);
            rows.first().is_some_and(current) && holds_the_line(rows)
        })
        .await;
    assert_eq!(game.connects(), 1);
}

#[tokio::test]
async fn an_output_of_a_list_shows_the_renamed_world() {
    let game = ScriptedGame::new(Script::new().send("hello\r\n").silent());
    let listening = game.listen().await.unwrap();
    // Only the layout of the world has the output `comms`. So the client shows its pane under
    // the new name only after it took the new configuration, which also holds the new list.
    let layout = layout_file(&[
        "output",
        "tabs above main",
        "editor below main",
        "output as comms right of main",
        "[outputs.comms]",
        "show = [\"main\"]",
        "worlds = [\"alpha/aria\"]",
    ]);
    let conf = ConfigDir::tcp_world(listening.addr().port(), "autoconnect = false\n")
        .file("clients/layouts/wide.toml", &layout)
        .file(
            "clients/global.toml",
            "[world-layouts]\n\"alpha/aria\" = \"wide\"\n",
        );
    let session = Session::start(ServerBuilder::new().arg("--config").arg(conf.path())).await;
    let client = PtyClient::start(session.server.socket(), session.server.dir().path());
    let shows_comms = |rows: &[String], world: &str| {
        rows.iter().any(|row| row.contains(&format!("[{world}]")))
            && rows.iter().any(|row| row.contains("[comms]"))
    };
    client
        .wait_rows("the pane of comms", |rows| shows_comms(rows, "alpha/aria"))
        .await;
    let url = server_url(session.server.socket());
    let rename = [
        "world",
        "rename",
        "alpha/aria",
        "alpha/cara",
        "--server",
        &url,
    ];
    let output = mu_async(&rename, &[]).await;
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    client
        .wait_rows("the pane of comms under the new name", |rows| {
            shows_comms(rows, "alpha/cara")
        })
        .await;
    session
        .client
        .connect(&named(&session.client, "alpha/cara").await)
        .await
        .unwrap();
    client
        .wait_rows("the line of the renamed world in comms", |rows| {
            let right = sides(rows).1;
            right.iter().any(|row| row.trim() == "alpha/cara: hello")
        })
        .await;
}

#[tokio::test]
async fn quit_by_command() {
    let (session, mut client) = attached().await;
    client.send(b"/client-quit\r");
    let status = client.exit_within(BOUND).await.expect("the client exits");
    assert!(status.success(), "{status:?}");
    assert_eq!(session.client.list_worlds().await.unwrap().len(), 2);
}

/// A client on a relay that stalls after the greeting, with the text `hi` of `alpha/aria`
/// waiting for the server.
async fn a_text_waits() -> (ServerProcess, Relay, PtyClient) {
    let server = ServerBuilder::new().fake_worlds(TWO_WORLDS).start().await;
    let relay = Relay::start(&server.dir().path().join("relay.sock"), server.socket());
    let mut client = PtyClient::start(relay.socket(), server.dir().path());
    client.wait_greeting().await;
    relay.stall();
    client.send(b"hi\r");
    client
        .wait_top("the text that waits", |top| top.contains("alpha/aria"))
        .await;
    (server, relay, client)
}

#[tokio::test]
async fn quit_twice_while_a_text_waits() {
    let (_server, _relay, mut client) = a_text_waits().await;
    client.send(b"/client-quit\r");
    client
        .wait_rows("the quit hint", |rows| {
            rows.iter()
                .any(|row| support::is_warning(row) && row.contains("1 line not sent yet"))
        })
        .await;
    client.send(b"/client-quit\r");
    let status = client.exit_within(BOUND).await.expect("the client exits");
    assert!(status.success(), "{status:?}");
}

/// True if the last hint of `rows` holds `text`.
fn last_hint_holds(rows: &[String], text: &str) -> bool {
    rows.iter()
        .rev()
        .find(|row| support::is_warning(row))
        .is_some_and(|row| row.contains(text))
}

/// Sends `/client-quit`, then `between`, waits until `settled` holds, clears the editor with
/// Ctrl+U, and sends `/client-quit` again. Then waits for the hint `waiting` after the last Enter:
/// a client that quit would show no new hint.
async fn quit_cancelled_by(between: &[u8], settled: impl Fn(&[String]) -> bool, waiting: &str) {
    let (_server, _relay, mut client) = a_text_waits().await;
    client.send(b"/client-quit\r");
    client
        .wait_rows("the first quit hint", |rows| {
            last_hint_holds(rows, "1 line not sent yet")
        })
        .await;
    client.send(between);
    client
        .wait_rows("the text between the quits", settled)
        .await;
    client.send(b"\x15/client-quit\r");
    client
        .wait_rows("the quit hint after the last Enter", |rows| {
            last_hint_holds(rows, waiting)
        })
        .await;
}

#[tokio::test]
async fn another_command_cancels_the_quit() {
    quit_cancelled_by(
        b"/fly\r",
        |rows| last_hint_holds(rows, "unknown command"),
        "1 line not sent yet",
    )
    .await;
}

#[tokio::test]
async fn a_game_text_cancels_the_quit() {
    quit_cancelled_by(
        b"hello\r",
        |rows| editor_rows(rows, 1) == [""],
        "2 lines not sent yet",
    )
    .await;
}

#[tokio::test]
async fn a_good_command_cancels_the_quit() {
    quit_cancelled_by(
        b"/world-next\r",
        |rows| rows[0].contains("[beta/bryn]"),
        "1 line not sent yet",
    )
    .await;
}

// The client layers of the server.

/// A server with `worlds` over `config`, and a client on it with `--device laptop`, after the
/// greeting of the first world, with `answers` to the probe.
async fn attached_with(
    worlds: &[&str],
    config: &ConfigDir,
    answers: Answers,
) -> (Session, PtyClient) {
    attached_env(worlds, config, answers, &[]).await
}

/// As [`attached_with`], with `env` in the environment of the client.
async fn attached_env(
    worlds: &[&str],
    config: &ConfigDir,
    answers: Answers,
    env: &[(&str, Option<&std::ffi::OsStr>)],
) -> (Session, PtyClient) {
    let mut session = Session::start(
        ServerBuilder::new()
            .fake_worlds(worlds)
            .arg("--config")
            .arg(config.path()),
    )
    .await;
    for world in worlds {
        session.welcome(world).await;
    }
    let client = PtyClient::start_args(
        session.server.socket(),
        session.server.dir().path(),
        answers,
        &["--device".as_ref(), "laptop".as_ref()],
        env,
    );
    if worlds.is_empty() {
        client
            .wait_top("no worlds", |top| top.trim() == "no worlds")
            .await;
    } else {
        client.wait_greeting().await;
    }
    (session, client)
}

/// A server with `worlds` and `clients/global.toml` that holds `text`, and a client on it.
async fn with_layer(worlds: &[&str], text: &str) -> (Session, PtyClient, ConfigDir) {
    let config = ConfigDir::empty().file("clients/global.toml", text);
    let (session, client) = attached_with(worlds, &config, Answers::Default).await;
    (session, client, config)
}

/// Sends `hello` and Enter, and waits for the reply of the fake game.
async fn hello(client: &mut PtyClient) {
    client.send(b"hello\r");
    client
        .wait_rows("the reply", |rows| {
            rows.iter().any(|row| row.contains("You say, \"hello\""))
        })
        .await;
}

/// The layout of the tests of the echo: an output of `sent` right of `main`.
const SENT_BESIDE: &[&str] = &[
    "output",
    "editor below main",
    "output as sent right of main",
];

/// A configuration directory with the layout [`SENT_BESIDE`], whose `clients/global.toml` then
/// holds `rest`.
fn sent_dir(rest: &str) -> ConfigDir {
    layout_dir(SENT_BESIDE, rest)
}

/// Whether a row of the pane of `sent`, right of the divider, starts with `> `. It panics if
/// the screen shows no pane of `sent`, so a check of no echo cannot pass on another layout.
fn has_echo(client: &PtyClient) -> bool {
    let (_, sent) = sides(&client.rows());
    assert!(
        sent.first().is_some_and(|row| row.trim() == "[sent]"),
        "no pane of sent: {}",
        client.contents()
    );
    sent.iter().any(|row| row.starts_with("> "))
}

#[tokio::test]
async fn the_default_dims() {
    let (_session, mut client) = attached_showing(&["alpha/aria"], &sent_dir("")).await;
    hello(&mut client).await;
    assert_eq!(client.dims_right_of_the_divider("> hello"), [true; 7]);
}

#[tokio::test]
async fn show() {
    let config = sent_dir("echo = \"show\"\n");
    let (_session, mut client) = attached_showing(&["alpha/aria"], &config).await;
    hello(&mut client).await;
    assert_eq!(client.dims_right_of_the_divider("> hello"), [false; 7]);
}

#[tokio::test]
async fn hide() {
    let config = sent_dir("echo = \"hide\"\n");
    let (_session, mut client) = attached_showing(&["alpha/aria"], &config).await;
    hello(&mut client).await;
    assert!(!has_echo(&client), "{:?}", client.rows());
}

/// Asserts that the layer `path` with `echo = "hide"` applies to `mu client --device laptop`.
async fn hides_with(path: &str) {
    let config = sent_dir("").file(path, "echo = \"hide\"\n");
    let (_session, mut client) = attached_showing(&["alpha/aria"], &config).await;
    hello(&mut client).await;
    assert!(!has_echo(&client), "{:?}", client.rows());
}

#[tokio::test]
async fn the_kind_layer_applies() {
    hides_with("clients/kinds/tui.toml").await;
}

#[tokio::test]
async fn the_device_layer_applies() {
    hides_with("clients/devices/laptop.toml").await;
}

#[tokio::test]
async fn the_os_layer_applies() {
    hides_with(&format!(
        "clients/os/{}.toml",
        mu_config::Os::current().name()
    ))
    .await;
}

#[tokio::test]
async fn a_bad_device_layer_at_attach() {
    let config =
        sent_dir("echo = \"show\"\n").file("clients/devices/laptop.toml", "echo = \"loud\"\n");
    let (_session, mut client) = attached_showing(&["alpha/aria"], &config).await;
    hello(&mut client).await;
    let screen: String = client.contents().split_whitespace().collect();
    assert!(
        screen.contains("clients/devices/laptop.toml") && screen.contains("echo"),
        "{screen}"
    );
    assert_eq!(client.dims_right_of_the_divider("> hello"), [false; 7]);
}

#[tokio::test]
async fn the_client_warns_of_a_missing_directory() {
    let dir = private_tempdir();
    let missing = dir.path().join("none");
    let run = dir.path().join("run");
    let log = run.join("server.log");
    let _reaper = Reaper(log.clone());
    let client = PtyClient::start_args(
        &run.join("s.sock"),
        dir.path(),
        Answers::Default,
        &[],
        &[("MU_CONFIG", Some(missing.as_os_str()))],
    );
    client
        .wait_top("no worlds", |top| top.trim() == "no worlds")
        .await;
    let log = std::fs::read_to_string(&log).unwrap();
    assert!(log.contains(&missing.display().to_string()), "{log}");
}

#[tokio::test]
async fn the_started_server_inherits_mu_config() {
    let dir = private_tempdir();
    let conf = ConfigDir::base();
    let run = dir.path().join("run");
    let _reaper = Reaper(run.join("server.log"));
    let client = PtyClient::start_args(
        &run.join("s.sock"),
        dir.path(),
        Answers::Default,
        &[],
        &[("MU_CONFIG", Some(conf.path().as_os_str()))],
    );
    client
        .wait_top("the world", |top| top.contains("alpha/aria"))
        .await;
}

#[tokio::test]
async fn no_notice_about_another_directory() {
    let dir = private_tempdir();
    let b = dir.path().join("b");
    std::fs::create_dir(&b).unwrap();
    let server = ServerBuilder::new()
        .fake_worlds(&["alpha/aria"])
        .arg("--config")
        .arg(&b)
        .start()
        .await;
    let a = dir.path().join("a");
    let client = PtyClient::start_args(
        server.socket(),
        dir.path(),
        Answers::Default,
        &[],
        &[("MU_CONFIG", Some(a.as_os_str()))],
    );
    client
        .wait_top("the world", |top| top.contains("alpha/aria"))
        .await;
    let screen: String = client.contents().split_whitespace().collect();
    let b: String = b.display().to_string().split_whitespace().collect();
    assert!(!screen.contains(&b), "{screen}");
}

/// A socket in a private directory where a test listens, and gives each connection to `serve`.
fn listening(
    serve: fn(tokio::net::UnixStream, &mut Vec<tokio::net::UnixStream>),
) -> (
    tempfile::TempDir,
    std::path::PathBuf,
    tokio::task::JoinHandle<()>,
) {
    let dir = private_tempdir();
    let socket = dir.path().join("s.sock");
    let listener = tokio::net::UnixListener::bind(&socket).unwrap();
    let task = tokio::spawn(async move {
        let mut open = Vec::new();
        while let Ok((stream, _)) = listener.accept().await {
            serve(stream, &mut open);
        }
    });
    (dir, socket, task)
}

#[tokio::test]
async fn a_server_that_does_not_answer() {
    // Each connection stays open with no answer.
    let (dir, socket, task) = listening(|stream, open| open.push(stream));
    let url = format!("{}?connect_wait=0.2", server_url(&socket));
    let mut client = PtyClient::start_url(&url, dir.path(), Answers::Default, &[], &[]);
    let status = client.exit_within(BOUND).await.expect("the client exits");
    assert_eq!(status.exit_code(), 1);
    let screen = client.contents().replace('\n', "");
    assert!(screen.contains(&socket.display().to_string()), "{screen}");
    assert!(screen.contains("0.2 s"), "{screen}");
    task.abort();
}

#[tokio::test]
async fn a_started_server_that_does_not_answer_names_the_last_error() {
    let dir = private_tempdir();
    let conf = ConfigDir::base().file("characters/alpha/aria.toml", "port = 0\n");
    let run = dir.path().join("run");
    let _reaper = Reaper(run.join("server.log"));
    let url = format!("{}?connect_wait=1", server_url(&run.join("s.sock")));
    let mut client = PtyClient::start_url(
        &url,
        dir.path(),
        Answers::Default,
        &[],
        &[("MU_CONFIG", Some(conf.path().as_os_str()))],
    );
    let status = client.exit_within(BOUND).await.expect("the client exits");
    assert_eq!(status.exit_code(), 1);
    let screen = client.contents().replace('\n', "");
    assert!(
        screen.contains("the last error was") && screen.contains("server.log"),
        "{screen}"
    );
}

#[tokio::test]
async fn a_server_that_closes_the_connection() {
    let (dir, socket, task) = listening(|stream, _| drop(stream));
    let mut client = PtyClient::start(&socket, dir.path());
    let status = client.exit_within(BOUND).await.expect("the client exits");
    assert_eq!(status.exit_code(), 1);
    let screen = client.contents().replace('\n', "");
    assert!(screen.contains(&socket.display().to_string()), "{screen}");
    assert!(
        !dir.path().join("server.log").exists(),
        "the client started a server"
    );
    task.abort();
}

#[tokio::test]
async fn the_started_server_finds_the_default_directory() {
    let dir = private_tempdir();
    let xdg = dir.path().join("xdg");
    let run = dir.path().join("run");
    let log = run.join("server.log");
    let _reaper = Reaper(log.clone());
    let mut client = PtyClient::start_args(
        &run.join("s.sock"),
        dir.path(),
        Answers::Default,
        &[],
        &[
            ("MU_CONFIG", None),
            ("XDG_CONFIG_HOME", Some(xdg.as_os_str())),
        ],
    );
    client
        .wait_top("no worlds", |top| top.trim() == "no worlds")
        .await;
    client.send(b"\x03\x03");
    client.exit_within(BOUND).await.expect("the client exits");
    // The server writes any warning before it serves, and the client waited until it served.
    let log = std::fs::read_to_string(&log).unwrap();
    assert!(log.lines().any(|line| line.starts_with(SERVING)), "{log}");
    let xdg = xdg.display().to_string();
    assert!(!log.lines().any(|line| line.contains(&xdg)), "{log}");
}

// The keys table of the client layers.

const THREE_WORLDS: &[&str] = &["alpha/aria", "beta/bryn", "gamma/gil"];

/// Presses `key` on a client with `[keys]` holding `bindings`, and waits until the top row shows
/// `[<world>]`.
async fn key_gives_focus(worlds: &[&str], bindings: &str, key: &[u8], world: &str) {
    let text = format!("[keys]\n{bindings}\n");
    let (_session, mut client, _config) = with_layer(worlds, &text).await;
    client.send(key);
    let focus = format!("[{world}]");
    client
        .wait_top("the focus", |top| top.contains(&focus))
        .await;
}

#[tokio::test]
async fn a_new_binding() {
    key_gives_focus(
        TWO_WORLDS,
        "\"alt+n\" = \"world-next\"",
        b"\x1bn",
        "beta/bryn",
    )
    .await;
}

#[tokio::test]
async fn the_default_keys_stay() {
    key_gives_focus(
        TWO_WORLDS,
        "\"alt+n\" = \"world-next\"",
        ALT_RIGHT,
        "beta/bryn",
    )
    .await;
}

#[tokio::test]
async fn a_binding_of_shift_tab() {
    key_gives_focus(
        THREE_WORLDS,
        "\"shift+tab\" = \"world-prev\"",
        b"\x1b[Z",
        "gamma/gil",
    )
    .await;
}

// The key F8, as the terminal sends it.
const F8: &[u8] = b"\x1b[19~";

#[tokio::test]
async fn a_key_switches_to_a_named_world() {
    key_gives_focus(
        TWO_WORLDS,
        "\"f8\" = \"world-switch beta/bryn\"",
        F8,
        "beta/bryn",
    )
    .await;
}

#[tokio::test]
async fn a_key_sequence_with_an_argument() {
    key_gives_focus(
        TWO_WORLDS,
        "\"leader x 2\" = \"world-switch 2\"",
        b"\x07x2",
        "beta/bryn",
    )
    .await;
}

#[tokio::test]
async fn spaces_around_the_argument() {
    key_gives_focus(
        TWO_WORLDS,
        "\"f8\" = \"world-switch   beta/bryn \"",
        F8,
        "beta/bryn",
    )
    .await;
}

#[tokio::test]
async fn none_with_a_space_after_it() {
    let (_session, mut client, _config) =
        with_layer(TWO_WORLDS, "[keys]\n\"alt+right\" = \"none \"\n").await;
    client.send(&[ALT_RIGHT, b"x"].concat());
    // The `x` after Alt+Right shows that the client read the key.
    editor_holds(&client, "x").await;
    assert!(
        client.rows()[0].contains("[alpha/aria]"),
        "{:?}",
        client.rows()
    );
}

#[tokio::test]
async fn a_wrong_argument_shows_at_the_run() {
    let (session, mut client, _config) = with_layer(
        &["alpha/aria"],
        "[keys]\n\"f8\" = \"world-switch nowhere\"\n",
    )
    .await;
    let shown = mu_async(
        &[
            "config",
            "show",
            "--server",
            &server_url(session.server.socket()),
            "--device",
            "laptop",
        ],
        &[],
    )
    .await;
    assert_eq!(String::from_utf8_lossy(&shown.stderr), "");
    client.send(F8);
    client
        .wait_rows("the warning of the key", |rows| {
            rows.iter()
                .any(|row| starts_a_warning(row) && row.contains("no world is named nowhere"))
        })
        .await;
    assert!(
        client.rows()[0].contains("[alpha/aria]"),
        "{:?}",
        client.rows()
    );
}

#[tokio::test]
async fn a_binding_replaces_a_default() {
    key_gives_focus(
        THREE_WORLDS,
        "\"alt+right\" = \"world-prev\"",
        ALT_RIGHT,
        "gamma/gil",
    )
    .await;
}

#[tokio::test]
async fn alt_down_moves_the_focus_in_a_terminal() {
    key_gives_focus(THREE_WORLDS, "", ALT_DOWN, "beta/bryn").await;
}

#[tokio::test]
async fn alt_up_moves_the_focus_back_in_a_terminal() {
    key_gives_focus(THREE_WORLDS, "", ALT_UP, "gamma/gil").await;
}

#[tokio::test]
async fn a_layer_brings_back_the_old_focus_keys() {
    key_gives_focus(
        TWO_WORLDS,
        "\"ctrl+n\" = \"world-next\"",
        b"\x0e",
        "beta/bryn",
    )
    .await;
}

/// Waits until the editor row, the last row of the screen, is `text`.
async fn editor_holds(client: &PtyClient, text: &str) {
    client
        .wait_rows("the editor", |rows| editor_rows(rows, 1) == [text])
        .await;
}

#[tokio::test]
async fn a_removed_binding() {
    let (_session, mut client, _config) =
        with_layer(TWO_WORLDS, "[keys]\n\"alt+right\" = \"none\"\n").await;
    client.send(&[ALT_RIGHT, b"x"].concat());
    // The `x` after Alt+Right shows that the client read the key.
    editor_holds(&client, "x").await;
    assert!(
        client.rows()[0].contains("[alpha/aria]"),
        "{:?}",
        client.rows()
    );
}

#[tokio::test]
async fn none_on_a_key_with_a_modifier() {
    let (mut session, mut client, _config) =
        with_layer(&["alpha/aria"], "[keys]\n\"alt+enter\" = \"none\"\n").await;
    client.send(b"hi\x1b\r!");
    editor_holds(&client, "hi!").await;
    client.send(b"\r");
    let event = session
        .until("the player event", |event| {
            event.kind.as_known() == Some(EventKind::EVENT_KIND_INPUT)
        })
        .await;
    assert_eq!(event.text, "hi!");
}

#[tokio::test]
async fn a_binding_of_ctrl_shift_z() {
    let config = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys]\n\"ctrl+shift+z\" = \"none\"\n",
    );
    let (_session, mut client) = attached_with(&["alpha/aria"], &config, Answers::Kitty).await;
    client.send(b"h");
    editor_holds(&client, "h").await;
    // Ctrl+Z, then Ctrl+Shift+Z in the kitty protocol, then `x`. The default redo would bring
    // `h` back before the `x`.
    client.send(b"\x1a\x1b[122;6ux");
    editor_holds(&client, "x").await;
}

#[tokio::test]
async fn a_key_bound_to_connect_with_no_world_in_focus() {
    let config = ConfigDir::empty().file(
        "clients/global.toml",
        "[keys]\n\"alt+c\" = \"world-connect\"\n",
    );
    let (_session, mut client) = attached_with(&[], &config, Answers::Default).await;
    client.send(b"\x1bc");
    client
        .wait_rows("the hint", |rows| {
            rows.iter()
                .any(|row| support::is_warning(row) && row.contains("no current world"))
        })
        .await;
    // The client still reads keys.
    client.send(b"x");
    editor_holds(&client, "x").await;
}

// A live change of the client layers.

/// Writes `text` to `path` under `config`.
fn write_layer(config: &ConfigDir, path: &str, text: &str) {
    let path = config.path().join(path);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// Waits until the screen, with no whitespace, holds each of `texts`.
async fn wait_notice(client: &PtyClient, texts: &[&str]) {
    client
        .wait_rows("the notice", |rows| {
            let screen = packed(rows);
            texts.iter().all(|text| screen.contains(text))
        })
        .await;
}

/// Writes the binding Alt+N to `world-next` for `laptop`, and a bad `clients/global.toml`. The
/// notice of the bad file shows when the client applied the configuration with the binding.
fn bind_alt_n(config: &ConfigDir) {
    write_layer(
        config,
        "clients/devices/laptop.toml",
        "[keys]\n\"alt+n\" = \"world-next\"\n",
    );
    write_layer(config, "clients/global.toml", "colour = \"red\"\n");
}

/// Waits for the notice of [`bind_alt_n`], presses Alt+N and waits for the focus of
/// `beta/bryn`.
async fn alt_n_moves_the_focus(client: &mut PtyClient) {
    wait_notice(client, &["clients/global.toml", "colour"]).await;
    client.send(b"\x1bn");
    client
        .wait_top("the focus", |top| top.contains("[beta/bryn]"))
        .await;
}

#[tokio::test]
async fn a_new_binding_works_without_a_restart() {
    let config = ConfigDir::empty();
    let (session, mut client) = attached_with(TWO_WORLDS, &config, Answers::Default).await;
    bind_alt_n(&config);
    reload(session.server.socket()).await;
    alt_n_moves_the_focus(&mut client).await;
}

#[tokio::test]
async fn a_reload_while_the_stream_is_down() {
    let config = ConfigDir::empty();
    let server = ServerBuilder::new()
        .fake_worlds(TWO_WORLDS)
        .arg("--config")
        .arg(config.path())
        .start()
        .await;
    let relay = Relay::start(&server.dir().path().join("relay.sock"), server.socket());
    let mut client = PtyClient::start_args(
        relay.socket(),
        server.dir().path(),
        Answers::Default,
        &["--device".as_ref(), "laptop".as_ref()],
        &[],
    );
    client.wait_greeting().await;
    relay.hold();
    assert!(relay.cut() >= 1, "no connection to cut");
    client
        .wait_top("disconnected", |top| top.contains("disconnected"))
        .await;
    bind_alt_n(&config);
    reload(server.socket()).await;
    relay.release();
    client
        .wait_top("connected", |top| !top.contains("disconnected"))
        .await;
    alt_n_moves_the_focus(&mut client).await;
}

#[tokio::test]
async fn a_reload_across_a_server_restart() {
    let config = ConfigDir::empty();
    let (mut session, mut client) = attached_with(TWO_WORLDS, &config, Answers::Default).await;
    session.server.signal(rustix::process::Signal::TERM);
    session.server.wait_exit().await;
    client
        .wait_top("disconnected", |top| top.contains("disconnected"))
        .await;
    bind_alt_n(&config);
    let dir = std::sync::Arc::clone(session.server.dir());
    let _server = ServerBuilder::new()
        .in_dir(&dir)
        .fake_worlds(TWO_WORLDS)
        .arg("--config")
        .arg(config.path())
        .start()
        .await;
    client
        .wait_top("connected, with the tabs", |top| {
            top.contains("[alpha/aria]") && !top.contains("disconnected")
        })
        .await;
    alt_n_moves_the_focus(&mut client).await;
}

#[tokio::test]
async fn a_bad_layer_after_a_reload() {
    let config = sent_dir("").file("clients/devices/laptop.toml", "echo = \"hide\"\n");
    let (session, mut client) = attached_showing(&["alpha/aria"], &config).await;
    write_layer(&config, "clients/devices/laptop.toml", "echo = \"loud\"\n");
    reload(session.server.socket()).await;
    wait_notice(&client, &["clients/devices/laptop.toml", "echo"]).await;
    hello(&mut client).await;
    assert_eq!(client.dims_right_of_the_divider("> hello"), [true; 7]);
}

#[tokio::test]
async fn a_clients_directory_that_turns_unlistable() {
    use std::os::unix::fs::PermissionsExt as _;
    let config = ConfigDir::empty().file("clients/global.toml", "");
    let clients = config.path().join("clients");
    let (session, client) = attached_with(&["alpha/aria"], &config, Answers::Default).await;
    std::fs::set_permissions(&clients, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::read_dir(&clients).is_ok() {
        std::fs::set_permissions(&clients, std::fs::Permissions::from_mode(0o755)).unwrap();
        panic!(
            "the mode 000 does not keep this user out: run the tests as a user that is not root"
        );
    }
    reload(session.server.socket()).await;
    client
        .wait_rows("the notice", |rows| {
            rows.iter()
                .any(|row| support::is_warning(row) && row.contains("clients"))
        })
        .await;
    std::fs::set_permissions(&clients, std::fs::Permissions::from_mode(0o755)).unwrap();
}

// The layout of the screen.

/// A configuration directory whose `clients/global.toml` names the layout `mine` of `lines`, and
/// then holds `rest`.
fn layout_dir(lines: &[&str], rest: &str) -> ConfigDir {
    ConfigDir::empty()
        .file("clients/layouts/mine.toml", &layout_file(lines))
        .file("clients/global.toml", &format!("layout = \"mine\"\n{rest}"))
}

/// A server with `worlds` over `config`, and a client on it. A row of the client holds the
/// greeting of the first world, beside the text of other panes.
async fn attached_showing(worlds: &[&str], config: &ConfigDir) -> (Session, PtyClient) {
    attached_showing_env(worlds, config, &[]).await
}

/// As [`attached_showing`], with `env` in the environment of the client.
async fn attached_showing_env(
    worlds: &[&str],
    config: &ConfigDir,
    env: &[(&str, Option<&std::ffi::OsStr>)],
) -> (Session, PtyClient) {
    let mut session = Session::start(
        ServerBuilder::new()
            .fake_worlds(worlds)
            .arg("--config")
            .arg(config.path()),
    )
    .await;
    for world in worlds {
        session.welcome(world).await;
    }
    let client = PtyClient::start_args(
        session.server.socket(),
        session.server.dir().path(),
        Answers::Default,
        &["--device".as_ref(), "laptop".as_ref()],
        env,
    );
    let first = greeting(worlds[0]);
    client
        .wait_rows("the greeting", |rows| {
            rows.iter().any(|row| row.contains(&first))
        })
        .await;
    (session, client)
}

/// A server with `worlds` and the layout `lines`, and a client on it that shows the greeting.
async fn with_layout(worlds: &[&str], lines: &[&str]) -> (Session, PtyClient, ConfigDir) {
    with_config(worlds, layout_dir(lines, "")).await
}

/// A server with `worlds` and `config`, and a client on it that shows the greeting.
async fn with_config(worlds: &[&str], config: ConfigDir) -> (Session, PtyClient, ConfigDir) {
    let (session, client) = attached_showing(worlds, &config).await;
    (session, client, config)
}

/// Waits until row `number`, from 1, passes `check`.
async fn wait_row(client: &PtyClient, number: usize, what: &str, check: impl Fn(&str) -> bool) {
    client
        .wait_rows(what, |rows| {
            rows.get(number - 1).is_some_and(|row| check(row))
        })
        .await;
}

/// The column of the first `needle` in row `number`, both from 1.
fn column_of(client: &PtyClient, number: usize, needle: &str) -> Option<usize> {
    let rows = client.rows();
    let row = rows.get(number - 1)?;
    let at = row.find(needle)?;
    Some(UnicodeWidthStr::width(&row[..at]) + 1)
}

#[tokio::test]
async fn no_tabs() {
    let (mut session, mut client, _config) =
        with_layout(TWO_WORLDS, &["output", "editor below main"]).await;
    client.send(ALT_RIGHT);
    client
        .wait_rows("the greeting of beta/bryn", |rows| {
            rows.iter().any(|row| row.trim() == greeting("beta/bryn"))
        })
        .await;
    client.send(b"hi\r");
    let event = session
        .until("the player event", |event| {
            event.kind == EventKind::EVENT_KIND_INPUT
        })
        .await;
    assert_eq!(
        (event.world.as_str(), event.text.as_str()),
        ("beta/bryn", "hi")
    );
    assert!(
        client.rows().iter().all(|row| !row.contains("alpha/aria")),
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn the_output_above_the_tabs() {
    let (_session, client, _config) = with_layout(
        &["alpha/aria"],
        &["output", "tabs below main", "editor below tabs"],
    )
    .await;
    wait_row(&client, 22, "the tabs", |row| {
        row.starts_with("[alpha/aria]")
    })
    .await;
    let rows = client.rows();
    assert!(
        rows[..20]
            .iter()
            .any(|row| row.trim() == greeting("alpha/aria")),
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn a_block_beside_another() {
    let (_session, client, _config) = with_layout(
        &["alpha/aria"],
        &[
            "output",
            "tabs above main",
            "editor below main",
            "output as notices right of main",
        ],
    )
    .await;
    wait_row(&client, 1, "the tabs", |row| {
        row.starts_with("[alpha/aria]")
    })
    .await;
    // The divider is in column 41, and the tabs row has none.
    assert_eq!(column_of(&client, 1, "│"), None);
    assert_eq!(column_of(&client, 3, "│"), Some(41));
    let greeting_row = (2..=23)
        .find(|row| column_of(&client, *row, &greeting("alpha/aria")).is_some())
        .expect("the greeting shows");
    assert_eq!(
        column_of(&client, greeting_row, &greeting("alpha/aria")),
        Some(2)
    );
}

#[tokio::test]
async fn the_statusline_at_the_bottom() {
    let (_session, client, _config) = with_layout(
        &["alpha/aria"],
        &[
            "output",
            "editor below main",
            "output as notices right of main",
            "statusline at bottom",
        ],
    )
    .await;
    wait_row(&client, 24, "the statusline", |row| {
        row.starts_with("alpha/aria | ")
    })
    .await;
    assert_eq!(column_of(&client, 24, "│"), None);
}

#[tokio::test]
async fn notices_behind_the_output() {
    let (_session, client, _config) = with_layout(
        &["alpha/aria"],
        &["output", "editor below main", "output as notices with main"],
    )
    .await;
    wait_row(&client, 1, "the title row", |row| {
        row.trim() == "[main] notices"
    })
    .await;
    assert!(
        client
            .rows()
            .iter()
            .any(|row| row.trim() == greeting("alpha/aria")),
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn an_id_in_a_later_line() {
    let (_session, client, _config) = with_layout(
        &["alpha/aria"],
        &[
            "output",
            "editor below main",
            "output as side right of main",
            "tabs above side",
        ],
    )
    .await;
    wait_row(&client, 1, "the tabs beside the title", |row| {
        row.starts_with("[main]")
    })
    .await;
    assert_eq!(column_of(&client, 1, "[alpha/aria]"), Some(42));
}

#[tokio::test]
async fn a_percent() {
    let (_session, client, _config) = with_layout(
        &["alpha/aria"],
        &[
            "output",
            "editor below main",
            "output as notices right of main, 25%",
        ],
    )
    .await;
    assert_eq!(column_of(&client, 2, "│"), Some(60));
}

#[tokio::test]
async fn a_count_of_cells() {
    let (_session, client, _config) = with_layout(
        &["alpha/aria"],
        &[
            "output",
            "editor below main",
            "output as notices below main, 5",
        ],
    )
    .await;
    // The pane of the notices takes the 5 rows above the rule over the editor, and its first
    // row is its title.
    wait_row(&client, 18, "the title of the notices", |row| {
        row.trim() == "[notices]"
    })
    .await;
    assert_eq!(client.rows()[0].trim(), "[main]");
}

/// Types `count` lines with Ctrl+J between them.
fn type_lines(client: &mut PtyClient, count: usize) {
    for number in 1..=count {
        if number > 1 {
            client.send(b"\x0a");
        }
        client.send(format!("line{number}").as_bytes());
    }
}

#[tokio::test]
async fn the_editor_stops_at_its_max() {
    let (_session, mut client, _config) =
        with_layout(&["alpha/aria"], &["output", "editor below main, max 3"]).await;
    type_lines(&mut client, 5);
    wait_row(&client, 24, "the last line", |row| row.trim() == "line5").await;
    let rows = client.rows();
    assert_eq!(
        [rows[21].trim(), rows[22].trim(), rows[23].trim()],
        ["line3", "line4", "line5"]
    );
    assert!(!rows[20].contains("line"), "{}", client.contents());
}

#[tokio::test]
async fn the_sidebar_layout() {
    let (_session, client, _config) = sidebar().await;
    wait_row(&client, 24, "the statusline", |row| {
        row.starts_with("alpha/aria | ")
    })
    .await;
    assert!(
        client.rows()[0].starts_with("[alpha/aria]"),
        "{}",
        client.contents()
    );
    assert_eq!(column_of(&client, 3, "│"), Some(56));
}

#[tokio::test]
async fn a_reload_changes_the_layout() {
    let (session, mut client, config) = with_layer(&["alpha/aria"], "").await;
    client.send(b"draft");
    wait_row(&client, 22, "the typed text", |row| row.trim() == "draft").await;
    let config = config
        .file("clients/layouts/bare.toml", &layout_file(BARE))
        .file("clients/global.toml", "layout = \"bare\"\n");
    let output = mu_async(
        &[
            "config",
            "reload",
            "--server",
            &server_url(session.server.socket()),
        ],
        &[],
    )
    .await;
    assert!(output.status.success(), "{}", stderr(&output));
    wait_row(&client, 24, "the editor", |row| row.trim() == "draft").await;
    drop(config);
}

/// A rule of rows across a terminal of 80 columns.
fn is_rule(row: &str) -> bool {
    row.trim_end() == "─".repeat(80)
}

/// The character in `column`, from 1, of `row`. A wide character takes two columns.
fn char_at(row: &str, column: usize) -> Option<char> {
    cells(row).get(column - 1).copied()
}

/// The character of each column of `row`. The second column of a wide character holds NUL.
fn cells(row: &str) -> Vec<char> {
    row.chars()
        .flat_map(|c| {
            let wide = UnicodeWidthChar::width(c).unwrap_or(1) > 1;
            std::iter::once(c).chain(wide.then_some('\0'))
        })
        .collect()
}

#[tokio::test]
async fn the_default_screen() {
    let (_session, client) =
        attached_with(&["alpha/aria"], &ConfigDir::empty(), Answers::Default).await;
    wait_row(&client, 24, "the statusline", |row| {
        row.starts_with("alpha/aria | ")
    })
    .await;
    let rows = client.rows();
    assert!(rows[0].starts_with("[alpha/aria]"), "{}", client.contents());
    assert_eq!(
        (is_rule(&rows[1]), is_rule(&rows[20]), is_rule(&rows[22])),
        (true, true, true),
        "{}",
        client.contents()
    );
    // The editor is empty, and no other row is a rule.
    assert_eq!(rows[21].trim(), "", "{}", client.contents());
    let rules: Vec<usize> = (0..24).filter(|index| is_rule(&rows[*index])).collect();
    assert_eq!(rules, [1, 20, 22], "{}", client.contents());
}

#[tokio::test]
async fn the_joins_of_a_rule() {
    let (_session, client, _config) = with_layout(&["alpha/aria"], SIDEBAR).await;
    wait_row(&client, 24, "the statusline", |row| {
        row.starts_with("alpha/aria | ")
    })
    .await;
    let rows = client.rows();
    let row_2 = cells(&rows[1]);
    assert!(
        row_2.len() == 80
            && row_2
                .iter()
                .enumerate()
                .all(|(index, mark)| *mark == if index == 55 { '┬' } else { '─' }),
        "{}",
        client.contents()
    );
    assert_eq!(char_at(&rows[20], 56), Some('┴'), "{}", client.contents());
    assert!(
        rows[2..20].iter().all(|row| char_at(row, 56) == Some('│')),
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn no_rule_on_the_outer_edge() {
    let (_session, client) =
        attached_with(&["alpha/aria"], &ConfigDir::empty(), Answers::Default).await;
    wait_row(&client, 24, "the statusline", |row| {
        row.starts_with("alpha/aria | ")
    })
    .await;
    let rows = client.rows();
    let edges = rows
        .iter()
        .any(|row| char_at(row, 1) == Some('│') || char_at(row, 80) == Some('│'));
    assert_eq!(
        (edges, rows[0].contains('─'), rows[23].contains('─')),
        (false, false, false),
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn the_default_layout_puts_the_tabs_first() {
    let (_session, client) =
        attached_with(&["alpha/aria"], &ConfigDir::empty(), Answers::Default).await;
    assert!(
        client.rows()[0].starts_with("[alpha/aria]"),
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn a_label_with_the_number() {
    let (_session, client, _config) =
        with_layer(TWO_WORLDS, "[tabs]\nlabel = \"{number}:{character}\"\n").await;
    client
        // The world with no focus can have the mark of unseen lines.
        .wait_top("the labels", |top| top.starts_with("[1:aria] 2:bryn"))
        .await;
}

#[tokio::test]
async fn the_game_and_the_character() {
    let (_session, client, _config) =
        with_layer(&["alpha/aria"], "[tabs]\nlabel = \"{character}@{game}\"\n").await;
    client
        .wait_top("the label", |top| top.trim() == "[aria@alpha]")
        .await;
}

#[tokio::test]
async fn braces() {
    let (_session, client, _config) =
        with_layer(&["alpha/aria"], "[tabs]\nlabel = \"{{{character}}}\"\n").await;
    client
        .wait_top("the label", |top| top.trim() == "[{aria}]")
        .await;
}

/// Whether `text` is a time from `0:00` to `0:09`.
fn is_a_young_time(text: &str) -> bool {
    text.strip_prefix("0:0")
        .is_some_and(|rest| rest.len() == 1 && rest.bytes().all(|byte| byte.is_ascii_digit()))
}

#[tokio::test]
async fn the_default_segments() {
    let (_session, client, _config) = with_layer(&["alpha/aria"], "").await;
    wait_row(&client, 24, "the statusline", |row| {
        row.starts_with("alpha/aria | connected")
    })
    .await;
}

#[tokio::test]
async fn the_state_after_a_disconnect() {
    let (_session, mut client, _config) = with_layer(&["alpha/aria"], "").await;
    wait_row(&client, 24, "the connected state", |row| {
        row.starts_with("alpha/aria | connected")
    })
    .await;
    client.send(b"/world-disconnect\r");
    wait_row(&client, 24, "the disconnected state", |row| {
        row.starts_with("alpha/aria | disconnected")
    })
    .await;
}

#[tokio::test]
async fn the_idle_time_after_a_send() {
    let (_session, mut client, _config) = with_layer(
        &["alpha/aria"],
        "[statusline]\nleft = []\nright = [\"idle\"]\n",
    )
    .await;
    client.send(b"hi\r");
    wait_row(&client, 24, "the idle time", |row| {
        row.split_whitespace().last().is_some_and(is_a_young_time)
    })
    .await;
}

#[tokio::test]
async fn the_connected_time() {
    let (_session, client, _config) = with_layer(
        &["alpha/aria"],
        "[statusline]\nleft = [\"connected\"]\nright = []\n",
    )
    .await;
    wait_row(&client, 24, "the connected time", |row| {
        is_a_young_time(row.trim())
    })
    .await;
}

// The layout of the current world.

/// A server with the two worlds and `[world-layouts]` with `entries`, and a client on it.
/// The layout file `bare` is in the directory too.
async fn with_world_layouts(entries: &str) -> (Session, PtyClient, ConfigDir) {
    let config = ConfigDir::empty()
        .file("clients/layouts/bare.toml", &layout_file(BARE))
        .file(
            "clients/global.toml",
            &format!("[world-layouts]\n{entries}"),
        );
    let (session, client) = attached_with(TWO_WORLDS, &config, Answers::Default).await;
    (session, client, config)
}

#[tokio::test]
async fn a_world_with_its_own_layout() {
    let (_session, mut client, _config) = with_world_layouts("\"alpha/aria\" = \"bare\"\n").await;
    client.send(b"x");
    wait_row(&client, 24, "the editor", |row| row.trim() == "x").await;
    assert!(
        !client.rows()[0].starts_with("[alpha/aria]"),
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn the_focus_moves_to_a_world_with_no_entry() {
    let (_session, mut client, _config) = with_world_layouts("\"alpha/aria\" = \"bare\"\n").await;
    client.send(ALT_RIGHT);
    client
        .wait_top("beta/bryn current", |top| top.contains("[beta/bryn]"))
        .await;
    wait_row(&client, 24, "the statusline", |row| {
        row.starts_with("beta/bryn | ")
    })
    .await;
}

#[tokio::test]
async fn a_layout_for_a_game() {
    let (_session, client, _config) = with_world_layouts("alpha = \"bare\"\n").await;
    assert!(
        client
            .rows()
            .iter()
            .all(|row| !row.contains("[alpha/aria]")),
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn the_world_entry_comes_before_the_game_entry() {
    let (_session, client, _config) =
        with_world_layouts("alpha = \"bare\"\n\"alpha/aria\" = \"default\"\n").await;
    client
        .wait_top("the tabs", |top| top.starts_with("[alpha/aria]"))
        .await;
}

#[tokio::test]
async fn no_world_in_focus_takes_the_default_layout() {
    let config = ConfigDir::empty()
        .file("clients/layouts/bare.toml", &layout_file(BARE))
        .file(
            "clients/global.toml",
            "layout = \"default\"\n[world-layouts]\nalpha = \"bare\"\n",
        );
    let (_session, client) = attached_with(&[], &config, Answers::Default).await;
    wait_row(&client, 24, "the statusline", |row| {
        row.trim() == "no world"
    })
    .await;
}

#[tokio::test]
async fn a_world_keeps_its_text_across_a_change_of_layout() {
    let (_session, mut client, _config) = with_world_layouts("\"alpha/aria\" = \"bare\"\n").await;
    client.send(b"draft");
    wait_row(&client, 24, "the typed text", |row| row.trim() == "draft").await;
    client.send(ALT_RIGHT);
    client
        .wait_top("beta/bryn current", |top| top.contains("[beta/bryn]"))
        .await;
    client.send(ALT_LEFT);
    wait_row(&client, 24, "the text of alpha/aria", |row| {
        row.trim() == "draft"
    })
    .await;
}

#[tokio::test]
async fn the_input_focus_after_a_change_of_the_world() {
    let config = ConfigDir::empty()
        .file(
            "clients/layouts/mine.toml",
            &layout_file(&[
                "output",
                "editor below main",
                "editor as scratch right of editor",
            ]),
        )
        .file(
            "clients/global.toml",
            "[world-layouts]\n\"alpha/aria\" = \"mine\"\n",
        );
    let (_session, mut client) = attached_with(TWO_WORLDS, &config, Answers::Default).await;
    // Alt+E gives the input focus to `scratch`, which the layout of beta/bryn does not hold.
    client.send(b"\x1be");
    client.send(ALT_RIGHT);
    client
        .wait_top("beta/bryn current", |top| top.contains("[beta/bryn]"))
        .await;
    client.send(b"x");
    wait_row(&client, 22, "the editor of beta/bryn", |row| {
        row.trim() == "x"
    })
    .await;
}

// The saves of the layout from the client.

use support::process::wait_until;

/// The output of `mu config show --device laptop` on the server of `session`.
async fn config_of(session: &Session) -> String {
    let output = mu_async(
        &[
            "config",
            "show",
            "--server",
            &server_url(session.server.socket()),
            "--device",
            "laptop",
        ],
        &[],
    )
    .await;
    support::stdout(&output)
}

/// Types `keys` into the client, then waits until the configuration of `laptop` passes
/// `check`. It reads the configuration again after each new store hash of the server.
async fn after_save(
    session: &Session,
    client: &mut PtyClient,
    keys: &[u8],
    what: &str,
    check: impl Fn(&str) -> bool,
) -> String {
    let mut hashes = session
        .server
        .client()
        .watch_config()
        .await
        .expect("the watch of the configuration");
    hashes.next().await.expect("the current store hash");
    client.send(keys);
    wait_until(BOUND, what, async {
        loop {
            let shown = config_of(session).await;
            if check(&shown) {
                return shown;
            }
            hashes.next().await.expect("the next store hash");
        }
    })
    .await
}

fn has_config_line(shown: &str, line: &str) -> bool {
    shown.lines().any(|each| each == line)
}

/// The lines of the layout file `name` under `dir`.
#[tokio::test]
async fn a_save_from_a_built_in_layout() {
    let (session, mut client, config) = with_layer(&["alpha/aria"], "").await;
    let shown = after_save(
        &session,
        &mut client,
        b"/block-hide tabs\r",
        "the layout of the device",
        |shown| has_config_line(shown, "layout = \"laptop\" # clients/devices/laptop.toml"),
    )
    .await;
    assert!(shown.contains("#   1. output"), "{shown}");
    assert_eq!(
        place_of(config.path(), "laptop"),
        ["output", "editor below main", "statusline below editor"]
    );
}

#[tokio::test]
async fn a_save_to_a_player_layout() {
    let config = layout_dir(&["output", "editor below main"], "");
    let (session, mut client) = attached_showing(&["alpha/aria"], &config).await;
    after_save(
        &session,
        &mut client,
        b"/block-place tabs at top\r",
        "the third line of the layout",
        |shown| shown.contains("#   3. tabs at top"),
    )
    .await;
    assert_eq!(
        place_of(config.path(), "mine"),
        ["output", "editor below main", "tabs at top"]
    );
    assert!(!config.path().join("clients/devices/laptop.toml").exists());
}

#[tokio::test]
async fn a_second_client_gets_the_change() {
    let config = layout_dir(&["output", "tabs above main", "editor below main"], "");
    let (session, mut first) = attached_showing(TWO_WORLDS, &config).await;
    let second = PtyClient::start_args(
        session.server.socket(),
        session.server.dir().path(),
        Answers::Default,
        &["--device".as_ref(), "desk".as_ref()],
        &[],
    );
    second
        .wait_top("the tabs of the second client", |top| {
            top.starts_with("[alpha/aria]")
        })
        .await;
    // The greeting shows only after the replay, so no box hides the tabs after it.
    second.wait_greeting().await;
    first.send(b"/block-hide tabs\r");
    second
        .wait_top("no tabs in the second client", |top| {
            !top.contains("[alpha/aria]")
        })
        .await;
}

#[tokio::test]
async fn the_server_refuses() {
    let config = ConfigDir::empty().file("clients/devices/laptop.toml", "echo = ");
    let (_session, mut client) = attached_showing(&["alpha/aria"], &config).await;
    client.send(b"/block-hide tabs\r");
    client
        .wait_rows("the notice of the refused save", |rows| {
            // The bad layer gives its own notice at attach, so the wait names the refusal. The
            // refusal names the bad layer, and the tabs are back on the screen.
            let shown = joined(rows);
            rows.iter().any(|row| {
                starts_a_warning(row) && row.contains("the server did not take the change")
            }) && shown.contains("the server did not take the change of the layout")
                && shown.contains("clients/devices/laptop.toml")
                && rows[0].starts_with("[alpha/aria]")
        })
        .await;
    // The refused save wrote no layout file.
    assert!(
        !config
            .path()
            .join("clients/layouts")
            .join("laptop.toml")
            .exists()
    );
}

#[tokio::test]
async fn a_save_from_the_built_in_layout_of_one_world() {
    let (session, mut client, config) = with_world_layouts("\"alpha/aria\" = \"default\"\n").await;
    let shown = after_save(
        &session,
        &mut client,
        b"/block-hide tabs\r",
        "the entry of the world",
        |shown| {
            has_config_line(
                shown,
                "world-layouts.\"alpha/aria\" = \"laptop.alpha.aria\" # clients/devices/laptop.toml",
            )
        },
    )
    .await;
    assert!(
        has_config_line(&shown, "layout = \"default\" # default"),
        "{shown}"
    );
    assert_eq!(
        place_of(config.path(), "laptop.alpha.aria"),
        ["output", "editor below main", "statusline below editor"]
    );
}

#[tokio::test]
async fn the_other_world_keeps_its_layout() {
    let (session, mut client, _config) = with_world_layouts("\"alpha/aria\" = \"default\"\n").await;
    after_save(
        &session,
        &mut client,
        b"/block-hide tabs\r",
        "the entry of the world",
        |shown| shown.contains("laptop.alpha.aria"),
    )
    .await;
    client.send(ALT_RIGHT);
    client
        .wait_top("the tabs of beta/bryn", |top| top.contains("[beta/bryn]"))
        .await;
}

/// A server with `worlds` over `config`, and a client with the device name `device` on it.
async fn attached_as(worlds: &[&str], config: &ConfigDir, device: &str) -> (Session, PtyClient) {
    let mut session = Session::start(
        ServerBuilder::new()
            .fake_worlds(worlds)
            .arg("--config")
            .arg(config.path()),
    )
    .await;
    for world in worlds {
        session.welcome(world).await;
    }
    let client = PtyClient::start_args(
        session.server.socket(),
        session.server.dir().path(),
        Answers::Default,
        &["--device".as_ref(), device.as_ref()],
        &[],
    );
    client.wait_greeting().await;
    (session, client)
}

// A save that the server refuses because the layout file is another one.

/// The lines of a layout with tabs.
const WITH_TABS: &[&str] = &["output", "tabs above main", "editor below main"];
/// The lines of the built-in layout with no tabs.
const NO_TABS: &[&str] = &["output", "editor below main", "statusline below editor"];

/// Waits until `count` rows hold `text`, and the tabs are on the screen or not, as `tabs` says.
/// The warning that came last shows two times: in the alert bar and in the pane.
async fn wait_warning(client: &PtyClient, text: &str, count: usize, tabs: bool) {
    client
        .wait_rows(&format!("{count} rows with {text:?}"), |rows| {
            rows.iter().filter(|row| row.contains(text)).count() == count
                && rows[0].starts_with("[alpha/aria]") == tabs
        })
        .await;
}

#[tokio::test]
async fn a_hand_edit_wins_over_a_change() {
    let config = layout_dir(WITH_TABS, "");
    let (session, mut client) = attached_showing(&["alpha/aria"], &config).await;
    let hand = ["output", "editor below main"];
    let config = config.file("clients/layouts/mine.toml", &layout_file(&hand));
    let side = "output as side right of main";
    command(&mut client, &format!("/block-place {side}"));
    // The layout of the server is on the screen, with no tabs and no second pane.
    wait_warning(
        &client,
        "the layout mine changed on the server first",
        2,
        false,
    )
    .await;
    assert!(!client.rows().iter().any(|row| row.contains('│')));
    assert_eq!(place_of(config.path(), "mine"), hand);
    after_save(
        &session,
        &mut client,
        format!("/block-place {side}\r").as_bytes(),
        "the change after the hand edit",
        |shown| shown.contains(side),
    )
    .await;
    assert_eq!(
        place_of(config.path(), "mine"),
        [&hand[..], &[side]].concat()
    );
}

#[tokio::test]
async fn a_gone_layout_is_not_written_again() {
    let config = layout_dir(WITH_TABS, "");
    let (_session, mut client) = attached_showing(&["alpha/aria"], &config).await;
    let file = config.path().join("clients/layouts/mine.toml");
    std::fs::remove_file(&file).unwrap();
    command(&mut client, "/block-hide tabs");
    client
        .wait_rows("the warning and the built-in layout", |rows| {
            joined(rows).contains("the layout mine is gone")
                && rows[0].starts_with("[alpha/aria]")
                && rows[23].contains("alpha/aria")
        })
        .await;
    assert!(!file.exists());
}

/// A client on a server whose layout file `laptop` has the lines of [`BARE`]. It shows the
/// built-in layout, and the warning that `laptop` exists, after `/block-hide tabs`.
async fn warned() -> (Session, PtyClient, ConfigDir) {
    let config = ConfigDir::empty().file("clients/layouts/laptop.toml", &layout_file(BARE));
    let (session, mut client) = attached_showing(&["alpha/aria"], &config).await;
    command(&mut client, "/block-hide tabs");
    wait_warning(&client, "a layout named laptop exists", 2, true).await;
    (session, client, config)
}

/// Runs `/block-hide tabs`, and waits until the layout of the device is `laptop`.
async fn replace_laptop(session: &Session, client: &mut PtyClient) {
    after_save(
        session,
        client,
        b"/block-hide tabs\r",
        "the layout of the device",
        |shown| has_config_line(shown, "layout = \"laptop\" # clients/devices/laptop.toml"),
    )
    .await;
}

#[tokio::test]
async fn a_taken_name_is_replaced_by_the_same_change() {
    let (session, mut client, config) = warned().await;
    assert_eq!(place_of(config.path(), "laptop"), BARE);
    assert!(!config.path().join("clients/devices/laptop.toml").exists());
    replace_laptop(&session, &mut client).await;
    assert_eq!(place_of(config.path(), "laptop"), NO_TABS);
}

#[tokio::test]
async fn a_layout_that_changed_after_the_warning_stays() {
    let (session, mut client, config) = warned().await;
    let url = server_url(session.server.socket());
    let args = [
        "layout",
        "block-place",
        "laptop",
        "tabs at top",
        "--server",
        &url,
    ];
    let edit = mu_async(&args, &[]).await;
    assert!(edit.status.success(), "{}", support::stderr(&edit));
    let other = [BARE, &["tabs at top"]].concat();
    dismiss(&mut client).await;
    command(&mut client, "/block-hide tabs");
    wait_warning(&client, "a layout named laptop exists", 3, true).await;
    assert_eq!(place_of(config.path(), "laptop"), other);
    replace_laptop(&session, &mut client).await;
    assert_eq!(place_of(config.path(), "laptop"), NO_TABS);
}

#[tokio::test]
async fn a_save_under_a_taken_name() {
    let config = ConfigDir::empty().file("clients/layouts/evening.toml", &layout_file(BARE));
    let (session, mut client) = attached_showing(&["alpha/aria"], &config).await;
    command(&mut client, "/layout-save evening");
    wait_warning(&client, "a layout named evening exists", 2, true).await;
    assert_eq!(place_of(config.path(), "evening"), BARE);
    let shown = config_of(&session).await;
    assert!(
        has_config_line(&shown, "layout = \"default\" # default"),
        "{shown}"
    );
}

#[tokio::test]
async fn two_quick_changes_both_land() {
    let config = layout_dir(WITH_TABS, "");
    let (session, mut client) = attached_showing(&["alpha/aria"], &config).await;
    after_save(
        &session,
        &mut client,
        b"/block-hide tabs\r/block-place output as side right of main\r",
        "the second change",
        |shown| shown.contains("output as side right of main"),
    )
    .await;
    assert_eq!(
        place_of(config.path(), "mine"),
        [
            "output",
            "editor below main",
            "output as side right of main"
        ]
    );
}

/// The rows as one text, with a space between two rows. A long notice wraps over several rows.
fn joined(rows: &[String]) -> String {
    rows.iter()
        .map(|row| row.trim_end())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Runs `/block-hide tabs` and waits for the notice that names `/layout-save`. The screen shows
/// no tabs, and the server holds no layout file.
async fn not_saved(config: &ConfigDir, device: &str) {
    let (_session, mut client) = attached_as(&["alpha/aria"], config, device).await;
    client.send(b"/block-hide tabs\r");
    client
        .wait_rows("the notice of a layout that is not saved", |rows| {
            rows.iter()
                .any(|row| row.starts_with("🔶 the layout is not saved"))
                && joined(rows).contains("/layout-save")
                && !rows[0].starts_with("[alpha/aria]")
        })
        .await;
    assert!(!config.path().join("clients/layouts").exists());
}

#[tokio::test]
async fn a_name_that_is_too_long() {
    let config = ConfigDir::empty().file(
        "clients/global.toml",
        "[world-layouts]\n\"alpha/aria\" = \"default\"\n",
    );
    not_saved(&config, &"a".repeat(60)).await;
}

#[tokio::test]
async fn a_device_with_a_built_in_name() {
    not_saved(&ConfigDir::empty(), "default").await;
}

#[tokio::test]
async fn use_a_built_in_layout() {
    let config = ConfigDir::empty()
        .file("clients/layouts/bare.toml", &layout_file(BARE))
        .file("clients/global.toml", "layout = \"bare\"\n");
    let (session, mut client) = attached_with(&["alpha/aria"], &config, Answers::Default).await;
    let shown = after_save(
        &session,
        &mut client,
        b"/layout-use default\r",
        "the layout of the device",
        |shown| shown.contains("layout = \"default\" # clients/devices"),
    )
    .await;
    assert!(
        has_config_line(&shown, "layout = \"default\" # clients/devices/laptop.toml"),
        "{shown}"
    );
    wait_row(&client, 24, "the statusline", |row| {
        row.starts_with("alpha/aria | ")
    })
    .await;
}

#[tokio::test]
async fn save_under_a_name() {
    let (session, mut client, config) = with_layer(&["alpha/aria"], "").await;
    after_save(
        &session,
        &mut client,
        b"/layout-save evening\r",
        "the layout of the device",
        |shown| shown.contains("layout = \"evening\""),
    )
    .await;
    assert_eq!(
        place_of(config.path(), "evening"),
        [
            "output",
            "tabs above main",
            "editor below main",
            "statusline below editor"
        ]
    );
}

#[tokio::test]
async fn a_save_over_a_built_in_name() {
    let (_session, mut client, config) = with_layer(&["alpha/aria"], "").await;
    client.send(b"/layout-save default\r");
    client
        .wait_rows("the notice of the refused name", |rows| {
            rows.iter()
                .any(|row| support::is_warning(row) && row.contains("default"))
        })
        .await;
    assert!(!config.path().join("clients/layouts/default.toml").exists());
}

#[tokio::test]
async fn a_layout_for_this_world() {
    let (session, mut client, _config) = with_world_layouts("").await;
    let shown = after_save(
        &session,
        &mut client,
        b"/layout-use-world bare\r",
        "the entry of the world",
        |shown| shown.contains("world-layouts"),
    )
    .await;
    assert!(
        has_config_line(
            &shown,
            "world-layouts.\"alpha/aria\" = \"bare\" # clients/devices/laptop.toml"
        ),
        "{shown}"
    );
    client
        .wait_top("no tabs", |top| !top.contains("[alpha/aria]"))
        .await;
}

#[tokio::test]
async fn remove_the_layout_of_this_world() {
    let (session, mut client, _config) = with_world_layouts("").await;
    after_save(
        &session,
        &mut client,
        b"/layout-use-world bare\r",
        "the entry of the world",
        |shown| shown.contains("world-layouts"),
    )
    .await;
    client
        .wait_top("no tabs", |top| !top.contains("[alpha/aria]"))
        .await;
    after_save(
        &session,
        &mut client,
        b"/layout-forget\r",
        "no entry of the world",
        |shown| !shown.contains("world-layouts"),
    )
    .await;
    client
        .wait_top("the tabs", |top| top.starts_with("[alpha/aria]"))
        .await;
}

#[tokio::test]
async fn no_current_world_for_layout_use_world() {
    let config = ConfigDir::empty().file("clients/layouts/bare.toml", &layout_file(BARE));
    let (_session, mut client) = attached_with(&[], &config, Answers::Default).await;
    client.send(b"/layout-use-world bare\r");
    client
        .wait_rows("the notice", |rows| {
            rows.iter()
                .any(|row| support::is_warning(row) && row.contains("there is no current world"))
        })
        .await;
    assert!(!config.path().join("clients/devices/laptop.toml").exists());
}

#[tokio::test]
async fn an_unknown_layout_for_this_world() {
    let (_session, mut client, config) = with_layer(&["alpha/aria"], "").await;
    client.send(b"/layout-use-world gone\r");
    client
        .wait_rows("the notice", |rows| {
            rows.iter()
                .any(|row| row.starts_with("🔶 the server did not take the change"))
                && joined(rows).contains("gone")
        })
        .await;
    assert!(!config.path().join("clients/devices/laptop.toml").exists());
}

#[tokio::test]
async fn the_old_command_is_unknown() {
    let (_session, mut client, config) = with_layer(&["alpha/aria"], "").await;
    client.send(b"/layout-here bare\r");
    client
        .wait_rows("the notice", |rows| {
            rows.iter()
                .any(|row| support::is_warning(row) && row.contains("layout-here"))
        })
        .await;
    assert!(!config.path().join("clients/devices/laptop.toml").exists());
}

#[tokio::test]
async fn a_use_behind_an_entry() {
    let (session, mut client, _config) = with_world_layouts("\"alpha/aria\" = \"bare\"\n").await;
    let shown = after_save(
        &session,
        &mut client,
        b"/layout-use default\r",
        "the layout of the device",
        |shown| shown.contains("layout = \"default\" # clients/devices"),
    )
    .await;
    assert!(
        has_config_line(&shown, "layout = \"default\" # clients/devices/laptop.toml"),
        "{shown}"
    );
    client
        .wait_rows("the notice that names /layout-forget", |rows| {
            rows.iter().any(|row| {
                starts_a_warning(row) && row.contains("this world has a layout of its own")
            }) && joined(rows).contains("/layout-forget")
                && !rows[0].starts_with("[alpha/aria]")
        })
        .await;
}

#[tokio::test]
async fn the_next_layout_of_a_world_entry() {
    let config = ConfigDir::empty()
        .file("clients/layouts/bare.toml", &layout_file(BARE))
        .file(
            "clients/global.toml",
            "[keys]\n\"alt+l\" = \"layout-next\"\n[world-layouts]\n\"alpha/aria\" = \"default\"\n",
        );
    let (session, mut client) = attached_with(&["alpha/aria"], &config, Answers::Default).await;
    let shown = after_save(
        &session,
        &mut client,
        b"\x1bl",
        "the next layout of the entry",
        |shown| shown.contains("world-layouts.\"alpha/aria\" = \"bare\""),
    )
    .await;
    assert!(
        has_config_line(&shown, "layout = \"default\" # default"),
        "{shown}"
    );
}

#[tokio::test]
async fn arrange_mode_saves_through_the_server() {
    let (session, mut client, config) = with_layer(&["alpha/aria"], "").await;
    // Alt+L starts the mode, and its last row shows the keys.
    client.send(b"\x1bl");
    wait_row(&client, 24, "the keys of arrange mode", |row| {
        row.contains("ctrl+s save · esc cancel")
    })
    .await;
    // The tabs are block A, and the output is block B: A, B and Down put the tabs below it.
    client.send(b"ab\x1b[B");
    wait_row(&client, 19, "the tabs above the editor", |row| {
        row.contains("alpha/aria]")
    })
    .await;
    after_save(
        &session,
        &mut client,
        b"\x13",
        "the layout of the device",
        |shown| has_config_line(shown, "layout = \"laptop\" # clients/devices/laptop.toml"),
    )
    .await;
    assert_eq!(
        place_of(config.path(), "laptop"),
        [
            "output",
            "editor below main",
            "statusline below editor",
            "tabs below main",
        ]
    );
}

// The streams of each line, and the outputs that show them.

/// The rule `chan` that sends each line `You say, "[<name>] ...` to the stream `chan-<name>`.
fn chan_rule() -> String {
    rule(
        "chan",
        "pattern = '^You say, \"\\[(\\w+)\\] '\nstream = \"chan-$1\"",
    )
}

/// The rule `chan` that sends each line `You say, "[...` to the stream `chat`.
fn chat_rule() -> String {
    rule("chan", "pattern = '^You say, \"\\['\nstream = \"chat\"")
}

/// The lines of the layout file `sidebar` of the scenarios.
fn sidebar_lines() -> &'static [&'static str] {
    SIDEBAR
}

const CHAT_OF_ALL: &[&str] = &[
    "output",
    "editor below main",
    "output as chat right of main",
    "[outputs.chat]",
    "worlds = [\"*\"]",
];

/// The lines of a layout with an output `chat` right of `main` for the worlds `list`, in the
/// form of a TOML array.
fn chat_of(list: &str) -> Vec<String> {
    let mut lines: Vec<String> = CHAT_OF_ALL[..3].iter().map(ToString::to_string).collect();
    // The echo is quiet, as in the built-in layout, so a notice of a line of chat stands alone.
    lines.push(r#"quiet = ["sent"]"#.to_owned());
    lines.push(CHAT_OF_ALL[3].to_owned());
    lines.push(format!("worlds = {list}"));
    lines
}

/// `lines` as text slices.
fn texts(lines: &[String]) -> Vec<&str> {
    lines.iter().map(String::as_str).collect()
}

/// A server with `worlds`, the layout `lines` and `global.toml` of `global`, and a client on
/// it that shows the greeting of the first world.
async fn with_rules(
    worlds: &[&str],
    lines: &[&str],
    global: &str,
) -> (Session, PtyClient, ConfigDir) {
    with_config(worlds, layout_dir(lines, "").file("global.toml", global)).await
}

/// The rows left of the first divider, and the rows right of it, of each row with a divider. Each
/// row of an output pane has no status column here.
fn sides(rows: &[String]) -> (Vec<String>, Vec<String>) {
    rows.iter()
        .filter_map(|row| row.split_once('│'))
        .map(|(left, right)| {
            let text = |row| support::pane_text(row).trim_end().to_owned();
            (text(left), text(right))
        })
        .unzip()
}

/// The rows of `rows`, with no whitespace, in one string.
fn packed(rows: &[String]) -> String {
    rows.concat().split_whitespace().collect()
}

/// The count of the rows of `rows` that are warning lines.
fn warning_rows(rows: &[String]) -> usize {
    rows.iter().filter(|row| starts_a_warning(row)).count()
}

/// Whether `row` starts a warning line, in the alert bar or after the status column of a pane.
fn starts_a_warning(row: &str) -> bool {
    support::is_warning(support::pane_text(row.trim_start()))
}

/// The count of rows that start a notice of the client. The system lines of a connect and a
/// disconnect have another leader, and do not count.
fn notice_rows(rows: &[String]) -> usize {
    rows.iter()
        .map(|row| support::pane_text(row).trim_start())
        .filter(|row| support::is_notice(row))
        .count()
}

/// Sends each of `lines` with Enter, and waits for the reply of the fake game to the last one.
async fn say(client: &mut PtyClient, lines: &[&str]) {
    for line in lines {
        client.send(format!("{line}\r").as_bytes());
    }
    let last = format!("You say, \"{}\"", lines[lines.len() - 1]);
    client
        .wait_rows("the reply to the last line", |rows| {
            packed(rows).contains(&last.split_whitespace().collect::<String>())
        })
        .await;
}

/// Runs the command `text`.
fn command(client: &mut PtyClient, text: &str) {
    client.send(format!("{text}\r").as_bytes());
}

/// Dismisses the alert bar, then asserts that the pane of `main`, left of the rule, holds one
/// warning, and that its text holds each of `texts`, with no whitespace.
async fn one_warning_in_main(client: &mut PtyClient, texts: &[&str]) {
    dismiss(client).await;
    let rows = client.rows();
    let main = sides(&rows).0;
    let text = packed(&main);
    assert!(
        warning_rows(&main) == 1 && texts.iter().all(|part| text.contains(part)),
        "{}",
        client.contents()
    );
}

/// Presses Esc to remove the alert bar over the top row of `main`, and waits until the alert bar goes.
/// The alert bar is the only row that the client draws in reverse.
async fn dismiss(client: &mut PtyClient) {
    client.send(b"\x1b");
    client
        .wait_screen("no alert bar", |screen| {
            let (rows, cols) = screen.size();
            !(0..rows.get()).any(|row| {
                (0..cols.get()).any(|col| {
                    screen
                        .cell(row, col)
                        .is_some_and(|cell| cell.inverse() && !cell.contents().trim().is_empty())
                })
            })
        })
        .await;
}

/// Runs `/world-switch nowhere/nobody`, waits for its notice, and clears the command that stays in
/// the editor.
async fn unknown_focus(client: &mut PtyClient) {
    let text = "/world-switch nowhere/nobody";
    command(client, text);
    let notice = "🔶noworldisnamednowhere/nobody";
    client
        .wait_rows("the notice", |rows| {
            packed(rows).contains(notice) || packed(&sides(rows).1).contains(notice)
        })
        .await;
    dismiss(client).await;
    client.send(&vec![0x7f; text.len()]);
    client
        .wait_rows("the empty editor", |rows| {
            !rows.iter().any(|row| row.trim() == text)
        })
        .await;
}

/// The lines of the layout file `sidebar` of the scenarios.
const SIDEBAR: &[&str] = &[
    "output",
    "tabs above main",
    "editor below main",
    "statusline below editor",
    "output as notices right of main, 30%",
    r#"quiet = ["sent"]"#,
    "[outputs.main]",
    r#"show = ["main"]"#,
];

/// A server with the fake world `alpha/aria` and the layout `sidebar` from
/// `clients/global.toml`, and a client on it.
async fn sidebar() -> (Session, PtyClient, ConfigDir) {
    with_config(
        &["alpha/aria"],
        ConfigDir::empty()
            .file("clients/layouts/sidebar.toml", &layout_file(SIDEBAR))
            .file("clients/global.toml", "layout = \"sidebar\"\n"),
    )
    .await
}

#[tokio::test]
async fn one_output_shows_the_notices_too() {
    let (_session, mut client, _config) = with_layer(&["alpha/aria"], "").await;
    unknown_focus(&mut client).await;
    let rows = client.rows();
    assert!(
        rows.iter().any(|row| row.trim() == "Welcome, aria.") && warning_rows(&rows) == 1,
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn an_output_for_the_notices() {
    let (_session, mut client, _config) = with_layout(
        &["alpha/aria"],
        &[
            "output",
            "editor below main",
            "output as notices right of main",
            "[outputs.main]",
            r#"show = ["main"]"#,
        ],
    )
    .await;
    unknown_focus(&mut client).await;
    let (main, notices) = sides(&client.rows());
    assert_eq!(
        (
            main.iter().any(|row| row.trim() == "Welcome, aria."),
            notice_rows(&main),
            warning_rows(&notices)
        ),
        (true, 0, 1),
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn an_output_with_no_stream_yet() {
    let (_session, client, _config) = with_layout(
        &["alpha/aria"],
        &[
            "output",
            "editor below main",
            "output as channels right of main",
        ],
    )
    .await;
    let (_, channels) = sides(&client.rows());
    let shown: Vec<&str> = channels
        .iter()
        .map(|row| row.trim())
        .filter(|row| !row.is_empty())
        .collect();
    assert_eq!(shown, ["[channels]"], "{}", client.contents());
}

#[tokio::test]
async fn the_main_output_is_not_the_first_output_line() {
    let (_session, mut client, _config) = with_layout(
        &["alpha/aria"],
        &[
            "editor",
            "output as notices above editor",
            "output left of notices",
            r#"quiet = ["sent"]"#,
            "[outputs.main]",
            r#"show = ["main"]"#,
        ],
    )
    .await;
    say(&mut client, &["A line."]).await;
    unknown_focus(&mut client).await;
    let (main, notices) = sides(&client.rows());
    assert_eq!(
        (
            main.iter().any(|row| row.trim() == "You say, \"A line.\""),
            warning_rows(&notices)
        ),
        (true, 1),
        "{}",
        client.contents()
    );
}

/// The reason of the refusal of a line to `alpha/aria` after a disconnect, with no whitespace.
const NOT_CONNECTED: &str = "alpha/ariaisnotconnected";

#[tokio::test]
async fn a_refused_line_goes_to_the_notices() {
    let (mut session, mut client, _config) = with_layout(&["alpha/aria"], sidebar_lines()).await;
    session
        .client
        .disconnect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    client.send(b"hi\r");
    client
        .wait_rows("the refusal in the notices", |rows| {
            packed(&sides(rows).1).contains(NOT_CONNECTED)
        })
        .await;
    dismiss(&mut client).await;
    assert!(
        !packed(&sides(&client.rows()).0).contains(NOT_CONNECTED),
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn a_refused_line_of_a_world_that_lost_the_focus() {
    let (mut session, mut client, _config) = with_layout(TWO_WORLDS, sidebar_lines()).await;
    session
        .client
        .disconnect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    // The focus moves before the reply to the send comes back.
    client.send(&[b"hi\r", ALT_RIGHT].concat());
    client
        .wait_rows("beta/bryn current", |rows| {
            rows.iter().any(|row| row.contains("[beta/bryn]"))
        })
        .await;
    // A line of beta/bryn and its reply come after the refusal of the line of alpha/aria.
    say(&mut client, &["hello"]).await;
    let (main, notices) = sides(&client.rows());
    assert_eq!(
        (notice_rows(&main), notice_rows(&notices)),
        (0, 0),
        "{}",
        client.contents()
    );
    client.send(ALT_RIGHT);
    client
        .wait_rows("the refusal in the notices of alpha/aria", |rows| {
            packed(&sides(rows).1).contains(NOT_CONNECTED)
        })
        .await;
}

#[tokio::test]
async fn a_line_with_no_world_goes_to_the_notices() {
    let config = layout_dir(sidebar_lines(), "");
    let (_session, mut client) = attached_with(&[], &config, Answers::Default).await;
    client.send(b"hi\r");
    client
        .wait_rows("the notice", |rows| warning_rows(&sides(rows).1) > 0)
        .await;
    dismiss(&mut client).await;
    assert_eq!(
        notice_rows(&sides(&client.rows()).0),
        0,
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn a_notice_shows_under_the_world_in_focus_only() {
    let (_session, mut client, _config) = with_layer(TWO_WORLDS, "").await;
    unknown_focus(&mut client).await;
    client.send(ALT_RIGHT);
    client
        .wait_rows("the greeting of beta/bryn", |rows| {
            rows.iter().any(|row| row.trim() == "Welcome, bryn.")
        })
        .await;
    assert!(
        !packed(&client.rows()).contains("nowhere/nobody"),
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn an_output_that_comes_later_starts_with_new_lines() {
    let (_session, mut client, _config) = with_layer(&["alpha/aria"], "").await;
    unknown_focus(&mut client).await;
    command(&mut client, "/block-place output as notices right of main");
    client
        .wait_rows("the pane of the notices", |rows| {
            rows.iter().any(|row| row.contains("[notices]"))
        })
        .await;
    let (main, notices) = sides(&client.rows());
    let shown: Vec<&str> = notices
        .iter()
        .map(|row| row.trim())
        .filter(|row| !row.is_empty())
        .collect();
    assert_eq!(shown, ["[notices]"], "{}", client.contents());
    assert!(
        main.iter()
            .any(|row| support::is_warning(row) && row.contains("nowhere/nobody")),
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn the_sidebar_keeps_notices_out_of_main() {
    let (_session, mut client, _config) = sidebar().await;
    unknown_focus(&mut client).await;
    let (main, notices) = sides(&client.rows());
    assert_eq!(
        (notice_rows(&main), warning_rows(&notices)),
        (0, 1),
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn one_output_for_all_channels() {
    let (_session, mut client, _config) = with_rules(
        &["alpha/aria"],
        &[
            "output",
            "editor below main",
            "output as comms right of main",
            "[outputs.comms]",
            r#"show = ["chan-*", "pages"]"#,
        ],
        &chan_rule(),
    )
    .await;
    say(&mut client, &["[Public] one", "[Ooc] two"]).await;
    let (main, comms) = sides(&client.rows());
    let shows = |rows: &[String], text: &str| rows.iter().any(|row| row.trim() == text);
    let one = "You say, \"[Public] one\"";
    let two = "You say, \"[Ooc] two\"";
    assert_eq!(
        (
            shows(&comms, one),
            shows(&comms, two),
            shows(&main, one),
            shows(&main, two)
        ),
        (true, true, false, false),
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn an_exclusion() {
    let (_session, mut client, _config) = with_rules(
        &["alpha/aria"],
        &[
            "output",
            "editor below main",
            "[outputs.main]",
            r#"show = ["main", "notices", "chan-*"]"#,
            r#"omit = ["chan-ooc"]"#,
        ],
        &chan_rule(),
    )
    .await;
    say(&mut client, &["[Ooc] two", "[Public] one"]).await;
    let rows = client.rows();
    let shown = |text: &str| rows.iter().any(|row| row.trim() == text);
    assert_eq!(
        (
            shown("You say, \"[Ooc] two\""),
            shown("You say, \"[Public] one\"")
        ),
        (false, true),
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn two_outputs_show_main() {
    let (_session, client, _config) = with_layout(
        &["alpha/aria"],
        &[
            "output",
            "editor below main",
            "output as log right of main",
            "[outputs.log]",
            r#"show = ["main"]"#,
        ],
    )
    .await;
    client
        .wait_rows("the greeting in both panes", |rows| {
            let (main, log) = sides(rows);
            [main, log]
                .iter()
                .all(|rows| rows.iter().any(|row| row.trim() == "Welcome, aria."))
        })
        .await;
}

#[tokio::test]
async fn a_line_in_two_streams_of_one_output() {
    let page = rule(
        "page",
        "pattern = '^You say, \"page'\nstream = [\"pages\", \"main\"]",
    );
    let (_session, mut client, _config) = with_rules(
        &["alpha/aria"],
        &[
            "output",
            "tabs above main",
            "editor below main",
            "[outputs.main]",
            r#"show = ["main", "notices", "pages"]"#,
        ],
        &page,
    )
    .await;
    say(&mut client, &["page hi"]).await;
    let shown = client
        .rows()
        .iter()
        .filter(|row| row.trim() == "You say, \"page hi\"")
        .count();
    assert_eq!(shown, 1, "{}", client.contents());
}

#[tokio::test]
async fn a_channel_with_no_output() {
    let config = ConfigDir::empty().file("global.toml", &chan_rule());
    let (_session, mut client) = attached_showing(&["alpha/aria"], &config).await;
    client.send(b"[Public] one\r[Public] two\r");
    // The tabs and the statusline also name alpha/aria, so the wait takes the text of the notice.
    wait_notice(&client, &["layoutofalpha/ariashowsthestreamchan-public"]).await;
    dismiss(&mut client).await;
    // A third line comes after the two, so both of them arrived.
    say(&mut client, &["three"]).await;
    let rows = client.rows();
    assert_eq!(
        (
            warning_rows(&rows),
            packed(&rows).contains("Yousay,\"[Public]")
        ),
        (1, false),
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn hide_the_main_output() {
    let (_session, mut client, _config) = with_layer(&["alpha/aria"], "").await;
    command(&mut client, "/block-hide main");
    client
        .wait_rows("the refusal", |rows| {
            rows.iter()
                .any(|row| starts_a_warning(row) && row.contains("main"))
        })
        .await;
    // The alert bar shows the same line, so the check reads the pane after a dismiss.
    dismiss(&mut client).await;
    assert_eq!(warning_rows(&client.rows()), 1, "{}", client.contents());
    assert!(
        client
            .rows()
            .iter()
            .any(|row| row.trim() == "Welcome, aria."),
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn hide_the_only_output_of_the_notices() {
    let (_session, mut client, _config) = sidebar().await;
    command(&mut client, "/block-hide notices");
    client
        .wait_rows("the refusal in the notices", |rows| {
            let notices: Vec<String> = sides(rows)
                .1
                .into_iter()
                .filter(|row| !row.trim().is_empty())
                .collect();
            notices
                .iter()
                .rposition(|row| starts_a_warning(row))
                .is_some_and(|last| packed(&notices[last..]).contains("notices"))
        })
        .await;
    assert!(
        client.rows().iter().any(|row| row.contains("[notices]")),
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn hide_a_second_output_of_the_notices() {
    let (_session, mut client, _config) = with_layout(
        &["alpha/aria"],
        &[
            "output",
            "editor below main",
            "output as notices right of main",
        ],
    )
    .await;
    command(&mut client, "/block-hide notices");
    client
        .wait_rows("no pane of the notices", |rows| {
            !rows
                .iter()
                .any(|row| row.contains("[notices]") || row.contains('│'))
        })
        .await;
}

#[tokio::test]
async fn a_page_from_another_world() {
    let (_session, mut client, _config) = with_rules(TWO_WORLDS, CHAT_OF_ALL, &chat_rule()).await;
    command(&mut client, "/world-switch beta/bryn");
    say(&mut client, &["[Public] hi"]).await;
    command(&mut client, "/world-switch alpha/aria");
    client
        .wait_rows("the page of beta/bryn beside main of alpha/aria", |rows| {
            let (main, chat) = sides(rows);
            main.iter().any(|row| row.trim() == "Welcome, aria.")
                && chat
                    .iter()
                    .any(|row| row.trim() == "beta/bryn: You say, \"[Public] hi\"")
        })
        .await;
}

#[tokio::test]
async fn two_worlds_in_one_pane() {
    let (_session, mut client, _config) = with_rules(TWO_WORLDS, CHAT_OF_ALL, &chat_rule()).await;
    say(&mut client, &["[Public] one"]).await;
    command(&mut client, "/world-switch beta/bryn");
    say(&mut client, &["[Public] two"]).await;
    let chat: Vec<String> = sides(&client.rows())
        .1
        .iter()
        .map(|row| row.trim().to_owned())
        .filter(|row| row.contains(": You say"))
        .collect();
    assert_eq!(
        chat,
        [
            "alpha/aria: You say, \"[Public] one\"",
            "beta/bryn: You say, \"[Public] two\""
        ],
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn a_notice_in_an_output_of_all_the_worlds() {
    // The default layout also shows `no worlds`, so the line waits for the pane of the notices.
    let config = layout_dir(
        &[
            "output",
            "tabs above main",
            "editor below main",
            "output as notices right of main",
            "[outputs.main]",
            r#"show = ["main"]"#,
            "[outputs.notices]",
            "worlds = [\"*\"]",
        ],
        "",
    );
    let (_session, mut client) = attached_with(&[], &config, Answers::Default).await;
    client
        .wait_rows("the pane of the notices", |rows| {
            rows.iter().any(|row| row.contains("[notices]"))
        })
        .await;
    client.send(b"hi\r");
    client
        .wait_rows("the notice of no world", |rows| {
            sides(rows).1.iter().any(|row| {
                row.trim_start()
                    .strip_prefix("client: ")
                    .is_some_and(support::is_warning)
            })
        })
        .await;
}

#[tokio::test]
async fn a_world_with_another_layout() {
    let config = ConfigDir::empty()
        .file("clients/layouts/chat.toml", &layout_file(CHAT_OF_ALL))
        .file(
            "clients/global.toml",
            "[world-layouts]\n\"alpha/aria\" = \"chat\"\n\"beta/bryn\" = \"default\"\n",
        )
        .file("global.toml", &chat_rule());
    let (_session, mut client) = attached_showing(TWO_WORLDS, &config).await;
    command(&mut client, "/world-switch beta/bryn");
    client.send(b"[Public] two\r");
    // The stream `chat` has no output in the layout of beta/bryn.
    wait_notice(&client, &["streamchat", "beta/bryn"]).await;
    command(&mut client, "/world-switch alpha/aria");
    client
        .wait_rows("the pane of chat", |rows| {
            rows.iter().any(|row| row.contains("[chat]"))
        })
        .await;
    assert!(
        !packed(&sides(&client.rows()).1).contains("beta/bryn:"),
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn two_worlds_of_three() {
    let lines = chat_of("[\"alpha/*\", \"beta/bryn\"]");
    let worlds = ["alpha/aria", "beta/bryn", "gamma/gil"];
    let (_session, mut client, _config) = with_rules(&worlds, &texts(&lines), &chat_rule()).await;
    say(&mut client, &["[Public] one"]).await;
    command(&mut client, "/world-switch beta/bryn");
    say(&mut client, &["[Public] two"]).await;
    command(&mut client, "/world-switch gamma/gil");
    client.send(b"[Public] three\r");
    // The line of gamma/gil goes to no pane, so the client waits for its notice.
    wait_notice(&client, &["streamchat", "gamma/gil"]).await;
    one_warning_in_main(&mut client, &["streamchat", "gamma/gil"]).await;
    let chat: Vec<String> = sides(&client.rows())
        .1
        .iter()
        .map(|row| row.trim().to_owned())
        .filter(|row| row.contains("[Public]"))
        .collect();
    assert_eq!(
        chat,
        [
            "alpha/aria: You say, \"[Public] one\"",
            "beta/bryn: You say, \"[Public] two\""
        ],
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn a_list_that_leaves_out_the_current_world() {
    let lines = chat_of("[\"beta/*\"]");
    let (_session, mut client, _config) =
        with_rules(&["alpha/aria"], &texts(&lines), &chat_rule()).await;
    client.send(b"[Public] hi\r");
    wait_notice(&client, &["streamchat", "alpha/aria"]).await;
    one_warning_in_main(&mut client, &["streamchat", "alpha/aria"]).await;
    assert!(
        !packed(&client.rows()).contains("Yousay,\"[Public]hi\""),
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn one_world_in_the_list() {
    let lines = chat_of("[\"alpha/aria\"]");
    let (_session, mut client, _config) =
        with_rules(&["alpha/aria"], &texts(&lines), &chat_rule()).await;
    client.send(b"[Public] one\r");
    client
        .wait_rows("the line with its owner in chat", |rows| {
            sides(rows)
                .1
                .iter()
                .any(|row| row.trim() == "alpha/aria: You say, \"[Public] one\"")
        })
        .await;
}

#[tokio::test]
async fn a_notice_of_no_world_in_a_list_of_one_game() {
    // The tabs show `no worlds`, which the start of the client waits for.
    let config = layout_dir(
        &[
            "output",
            "tabs above main",
            "editor below main",
            "output as notices right of main",
            "[outputs.notices]",
            "worlds = [\"alpha/*\"]",
        ],
        "",
    );
    let (_session, mut client) = attached_with(&[], &config, Answers::Default).await;
    client
        .wait_rows("the pane of the notices", |rows| {
            rows.iter().any(|row| row.contains("[notices]"))
        })
        .await;
    client.send(b"hi\r");
    client
        .wait_rows("the notice of no world with the owner client", |rows| {
            sides(rows).1.iter().any(|row| {
                row.trim_start()
                    .strip_prefix("client: ")
                    .is_some_and(support::is_warning)
            })
        })
        .await;
}

#[tokio::test]
async fn two_lists_for_one_id() {
    let config = ConfigDir::empty()
        .file(
            "clients/layouts/game.toml",
            &layout_file(&texts(&chat_of("[\"alpha/*\"]"))),
        )
        .file(
            "clients/layouts/every.toml",
            &layout_file(&texts(&chat_of("[\"*\"]"))),
        )
        .file(
            "clients/global.toml",
            "[world-layouts]\n\"alpha/aria\" = \"game\"\n\"beta/bryn\" = \"every\"\n",
        )
        .file("global.toml", &chat_rule());
    let (_session, mut client) = attached_showing(TWO_WORLDS, &config).await;
    command(&mut client, "/world-switch beta/bryn");
    client.send(b"[Public] two\r");
    client
        .wait_rows("the line in the chat of every world", |rows| {
            sides(rows)
                .1
                .iter()
                .any(|row| row.trim() == "beta/bryn: You say, \"[Public] two\"")
        })
        .await;
    command(&mut client, "/world-switch alpha/aria");
    client
        .wait_rows("main of alpha/aria", |rows| {
            sides(rows)
                .0
                .iter()
                .any(|row| row.trim() == "Welcome, aria.")
        })
        .await;
    assert!(
        !packed(&sides(&client.rows()).1).contains("beta/bryn:"),
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn a_stream_that_only_a_list_of_other_worlds_shows() {
    let lines = [
        "output",
        "editor below main",
        "output as pages right of main",
        r#"quiet = ["sent"]"#,
        "[outputs.main]",
        "omit = [\"pages\"]",
        "[outputs.pages]",
        "worlds = [\"beta/*\"]",
    ];
    let page = rule("page", "pattern = '^You say, \"page'\nstream = \"pages\"");
    let (_session, mut client, _config) = with_rules(&["alpha/aria"], &lines, &page).await;
    client.send(b"page hi\r");
    wait_notice(&client, &["streampages", "alpha/aria"]).await;
    one_warning_in_main(&mut client, &["streampages", "alpha/aria"]).await;
    assert!(
        !packed(&client.rows()).contains("Yousay,\"pagehi\""),
        "{}",
        client.contents()
    );
}

// The theme of the chrome.

/// The value of `COLORTERM` that turns on 24-bit colors.
const TRUECOLOR: Option<&str> = Some("truecolor");

/// A server with `worlds`, `clients/global.toml` with `layer` if there is one, and a client with
/// `COLORTERM` set to `colorterm`, or not set.
async fn themed(
    worlds: &[&str],
    layer: Option<&str>,
    colorterm: Option<&str>,
) -> (Session, PtyClient, ConfigDir) {
    let config = layer.map_or_else(ConfigDir::empty, |text| {
        ConfigDir::empty().file("clients/global.toml", text)
    });
    let (session, client) = attached_env(
        worlds,
        &config,
        Answers::Default,
        &[("COLORTERM", colorterm.map(std::ffi::OsStr::new))],
    )
    .await;
    (session, client, config)
}

fn rgb(red: u8, green: u8, blue: u8) -> vt100::Color {
    vt100::Color::Rgb(red, green, blue)
}

/// The accent of the built-in theme, `#61afef`.
const ACCENT: vt100::Color = vt100::Color::Rgb(97, 175, 239);

/// The background of the world tab row, the pane tab rows and the statusline, `#342c42`.
const BAND: vt100::Color = vt100::Color::Rgb(52, 44, 66);

/// Two lists of rows of the screen, from 0: the rows that have a background but are no whole band,
/// and the rows in which each cell has the color [`BAND`].
fn grounds(client: &PtyClient) -> (Vec<u16>, Vec<u16>) {
    let is_band = |row: &u16| {
        client
            .row_looks(*row)
            .iter()
            .all(|(_, look)| look.bg == BAND)
    };
    let is_plain = |row: &u16| {
        let looks = client.row_looks(*row);
        looks
            .iter()
            .all(|(_, look)| look.bg == vt100::Color::Default)
    };
    let (bands, others): (Vec<u16>, Vec<u16>) = (0..24).partition(is_band);
    (
        others.into_iter().filter(|row| !is_plain(row)).collect(),
        bands,
    )
}

/// Waits until each cell of the first place that holds `text` passes `check`.
async fn wait_cells(client: &PtyClient, text: &str, check: impl Fn(&Look) -> bool) {
    client
        .wait_look(text, text, |looks| looks.iter().all(&check))
        .await;
}

#[tokio::test]
async fn the_tab_in_focus() {
    let (_session, client, _config) = themed(&["alpha/aria", "beta/bryn"], None, TRUECOLOR).await;
    wait_cells(&client, "[alpha/aria]", |look| {
        look.fg == ACCENT && look.bold
    })
    .await;
    let looks = client.look_of("beta/bryn");
    assert!(
        looks
            .iter()
            .all(|look| look.fg == rgb(168, 157, 141) && !look.bold),
        "{looks:?}"
    );
}

#[tokio::test]
async fn a_marked_row_in_24_bit_color() {
    const SAID: &str = "You say, \"one\"";
    let (_session, mut client, _config) = themed(&["alpha/aria"], None, TRUECOLOR).await;
    client.send(b"one\r");
    client
        .wait_rows("the answer of the game", |rows| {
            rows.iter().any(|row| row.contains(SAID))
        })
        .await;
    // Ctrl+F opens the search view with the answer selected.
    client.send(b"\x06");
    // The view has a selected line only after its lines came, and the frame shows before that.
    client
        .wait_rows("the answer in the search view", |rows| {
            let title = rows.iter().any(|row| row.contains("Search: alpha/aria"));
            let line = |row: &String| row.trim_start().starts_with('│') && row.contains(SAID);
            title && rows.iter().any(line)
        })
        .await;
    // Ctrl+T marks the answer, and Up moves the selection to the line above it.
    client.send(b"\x14\x1b[A");
    wait_cells(&client, SAID, |look| {
        look.fg == rgb(229, 192, 123) && look.bold
    })
    .await;
}

#[tokio::test]
async fn the_rules_and_the_statusline() {
    let (_session, client, _config) = themed(&["alpha/aria"], None, TRUECOLOR).await;
    wait_row(&client, 24, "the statusline", |row| {
        row.starts_with("alpha/aria | ")
    })
    .await;
    let rule = client.row_looks(1);
    let status = client.row_looks(23);
    assert!(
        rule.iter().all(|(_, look)| look.fg == rgb(92, 99, 112))
            && status[..10]
                .iter()
                .all(|(_, look)| look.fg == rgb(157, 165, 180)),
        "{rule:?}\n{status:?}"
    );
}

#[tokio::test]
async fn a_title_row() {
    let config = layout_dir(
        &["output", "output as notices with main", "editor below main"],
        "",
    );
    let (_session, client) = attached_env(
        &["alpha/aria"],
        &config,
        Answers::Default,
        &[("COLORTERM", TRUECOLOR.map(std::ffi::OsStr::new))],
    )
    .await;
    wait_cells(&client, "[main]", |look| look.fg == ACCENT && look.bold).await;
    let looks = client.look_of("notices");
    assert!(
        looks.iter().all(|look| look.fg == rgb(168, 157, 141)),
        "{looks:?}"
    );
}

#[tokio::test]
async fn a_game_line_keeps_its_colors() {
    let game = ScriptedGame::new(
        Script::new()
            .send(b"\x1b[31mred line\x1b[0m\r\nplain line\r\n")
            .silent(),
    );
    let listening = game.listen().await.unwrap();
    // The notices share the pane of main, so its title row holds `[main] notices`, and the
    // style of the part title draws on `notices`, right above the lines.
    let config = ConfigDir::tcp_world(listening.addr().port(), "autoconnect = true\n")
        .file(
            "clients/layouts/mine.toml",
            &layout_file(&["output", "output as notices with main", "editor below main"]),
        )
        .file(
            "clients/global.toml",
            "layout = \"mine\"\n[theme.title]\nbg = \"blue\"\nitalic = true\n",
        );
    let session = Session::start(ServerBuilder::new().arg("--config").arg(config.path())).await;
    let client = PtyClient::start_args(
        session.server.socket(),
        session.server.dir().path(),
        Answers::Default,
        &[],
        &[("COLORTERM", TRUECOLOR.map(std::ffi::OsStr::new))],
    );
    client
        .wait_rows("the plain line", |rows| {
            rows.iter()
                .any(|row| support::pane_text(row).trim_end() == "plain line")
        })
        .await;
    let title = client.look_of("notices");
    let red = client.look_of("red line");
    let plain = client.look_of("plain line");
    assert!(
        title
            .iter()
            .all(|look| look.bg == vt100::Color::Idx(4) && look.italic)
            && red.iter().all(|look| look.fg == vt100::Color::Idx(1))
            && plain.iter().all(|look| {
                look.fg == vt100::Color::Default && look.bg == vt100::Color::Default && !look.italic
            }),
        "{title:?}\n{red:?}\n{plain:?}"
    );
}

/// A client with the world `alpha/aria`, whose game sent the line `Hi Aria`, and `rules` in
/// `global.toml`. The client shows the line.
async fn greeted(rules: &str) -> (Session, PtyClient, (Listening, ConfigDir)) {
    let game = ScriptedGame::new(Script::new().send(b"Hi Aria\r\n").silent());
    let listening = game.listen().await.unwrap();
    let config = ConfigDir::tcp_world(listening.addr().port(), "autoconnect = true\n")
        .file("global.toml", rules);
    let session = Session::start(ServerBuilder::new().arg("--config").arg(config.path())).await;
    let client = PtyClient::start_args(
        session.server.socket(),
        session.server.dir().path(),
        Answers::Default,
        &[],
        &[("COLORTERM", TRUECOLOR.map(std::ffi::OsStr::new))],
    );
    wait_text(&client, "Hi Aria").await;
    (session, client, (listening, config))
}

#[tokio::test]
async fn a_line_rule_colors_a_name() {
    let rule = "[rules.me]\npattern = 'Aria'\nstyle = { fg = \"#e5c07b\", bold = true }\n";
    let (_session, client, _held) = greeted(rule).await;
    client
        .wait_look("the color of the name", "Hi Aria", |looks| {
            let (rest, name) = looks.split_at(3);
            rest.iter()
                .all(|look| look.fg == vt100::Color::Default && !look.bold)
                && name
                    .iter()
                    .all(|look| look.fg == rgb(229, 192, 123) && look.bold)
        })
        .await;
}

#[tokio::test]
async fn a_reload_colors_a_shown_line() {
    let (session, client, (_listening, config)) = greeted("").await;
    let rule = "[rules.me]\npattern = 'Aria'\nstyle = { fg = \"magenta\" }\n";
    write_layer(&config, "global.toml", rule);
    reload(session.server.socket()).await;
    wait_cells(&client, "Aria", |look| look.fg == vt100::Color::Idx(5)).await;
}

#[tokio::test]
async fn one_rule_colors_a_name_in_five_worlds() {
    const GAMES: [&str; 5] = ["alpha", "beta", "delta", "gamma", "omega"];
    let rule = |color| format!("[rules.me]\npattern = 'Aria'\nstyle = {{ fg = \"{color}\" }}\n");
    let game = ScriptedGame::new(Script::new().send(b"Hi Aria\r\n").silent());
    let mut config = ConfigDir::empty().file("global.toml", &rule("yellow"));
    let mut listening = Vec::new();
    for name in GAMES {
        let port = game.listen().await.unwrap();
        config = config
            .file(
                &format!("games/{name}.toml"),
                &support::game_file("127.0.0.1", port.addr().port(), ""),
            )
            .file(
                &format!("characters/{name}/aria.toml"),
                "autoconnect = true\n",
            );
        listening.push(port);
    }
    let session = Session::start(ServerBuilder::new().arg("--config").arg(config.path())).await;
    let mut client = PtyClient::start(session.server.socket(), session.server.dir().path());
    for name in GAMES {
        let tab = format!("[{name}/aria]");
        client.wait_top(name, |top| top.contains(&tab)).await;
        wait_cells(&client, "Aria", |look| look.fg == vt100::Color::Idx(3)).await;
        // Alt+Right gives the focus to the next world, and to the first one after the last.
        client.send(b"\x1b[1;3C");
    }
    client
        .wait_top("the first world", |top| top.contains("[alpha/aria]"))
        .await;
    write_layer(&config, "global.toml", &rule("magenta"));
    reload(session.server.socket()).await;
    wait_cells(&client, "Aria", |look| look.fg == vt100::Color::Idx(5)).await;
}

#[tokio::test]
async fn no_background() {
    let (_session, client, _config) = themed(&["alpha/aria"], None, TRUECOLOR).await;
    client
        .wait_screen("the whole statusline", |screen| {
            screen
                .rows(0, 80)
                .nth(23)
                .unwrap()
                .starts_with("alpha/aria | ")
                && (0..80).all(|x| screen.cell(23, x).unwrap().bgcolor() == BAND)
        })
        .await;
    assert_eq!(
        grounds(&client),
        (vec![], vec![0, 23]),
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn one_color_under_names_of_two_colors() {
    let config = layout_dir(
        &["output", "output as notices with main", "editor below main"],
        "",
    );
    let (_session, client) = attached_env(
        &["alpha/aria"],
        &config,
        Answers::Default,
        &[("COLORTERM", TRUECOLOR.map(std::ffi::OsStr::new))],
    )
    .await;
    client
        .wait_output("the color of the underline", b"58:2::92:99:112")
        .await;
}

#[tokio::test]
async fn the_client_draws_the_merged_style() {
    let (_session, client, _config) = themed(
        &["alpha/aria"],
        Some("[theme.tab-focus]\nfg = \"green\"\nunderline = true\n"),
        None,
    )
    .await;
    wait_cells(&client, "[alpha/aria]", |look| {
        look.fg == vt100::Color::Idx(2) && look.bold && look.underline
    })
    .await;
}

#[tokio::test]
async fn an_index() {
    let (_session, client, _config) = themed(
        &["alpha/aria", "beta/bryn"],
        Some("[theme.tab]\nfg = 244\n"),
        None,
    )
    .await;
    wait_cells(&client, "beta/bryn", |look| {
        look.fg == vt100::Color::Idx(244)
    })
    .await;
}

#[tokio::test]
async fn upper_case_digits() {
    let (_session, client, _config) = themed(
        &["alpha/aria", "beta/bryn"],
        Some("[theme.tab]\nfg = \"#7F848E\"\n"),
        TRUECOLOR,
    )
    .await;
    wait_cells(&client, "beta/bryn", |look| look.fg == rgb(127, 132, 142)).await;
    // The layer is good, so no notice names the field.
    assert!(
        !client.contents().contains("theme.tab.fg"),
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn the_default_color() {
    let (_session, client, _config) = themed(
        &["alpha/aria"],
        Some("[theme.tab-focus]\nfg = \"default\"\n"),
        TRUECOLOR,
    )
    .await;
    wait_cells(&client, "[alpha/aria]", |look| {
        look.fg == vt100::Color::Default && look.bold
    })
    .await;
}

#[tokio::test]
async fn no_colorterm() {
    let (_session, client, _config) = themed(&["alpha/aria"], None, None).await;
    wait_cells(&client, "[alpha/aria]", |look| {
        look.fg == vt100::Color::Idx(75)
    })
    .await;
}

#[tokio::test]
async fn colorterm_24bit() {
    let (_session, client, _config) = themed(&["alpha/aria"], None, Some("24bit")).await;
    wait_cells(&client, "[alpha/aria]", |look| look.fg == ACCENT).await;
}

#[tokio::test]
async fn a_name_stays_a_name() {
    let (_session, client, _config) = themed(
        &["alpha/aria"],
        Some("[theme.tab-focus]\nfg = \"cyan\"\n"),
        None,
    )
    .await;
    wait_cells(&client, "[alpha/aria]", |look| {
        look.fg == vt100::Color::Idx(6)
    })
    .await;
}

#[tokio::test]
async fn a_reload_changes_a_color() {
    let (session, client, config) = themed(&["alpha/aria"], None, TRUECOLOR).await;
    wait_cells(&client, "[alpha/aria]", |look| look.fg == ACCENT).await;
    write_layer(
        &config,
        "clients/global.toml",
        "[theme.tab-focus]\nfg = \"magenta\"\n",
    );
    reload(session.server.socket()).await;
    wait_cells(&client, "[alpha/aria]", |look| {
        look.fg == vt100::Color::Idx(5)
    })
    .await;
}

#[tokio::test]
async fn no_worlds() {
    let (_session, client, _config) = themed(&[], None, None).await;
    client
        .wait_rows("the hint", |rows| {
            rows.first().is_some_and(|top| top.trim() == "no worlds")
                && rows.iter().any(|row| row.contains("No worlds yet"))
        })
        .await;
}

#[tokio::test]
async fn the_hint() {
    let (_session, client, _config) = themed(&[], None, TRUECOLOR).await;
    let hint = |look: &Look| look.fg == rgb(127, 132, 142) && look.italic;
    wait_cells(&client, "No worlds yet", hint).await;
    let help = client.look_of("Type /help-toggle for the commands and the keys.");
    assert!(help.iter().all(hint), "{help:?}");
}

// The active rule.

/// The color of a rule in the built-in theme, `#5c6370`.
const RULE_COLOR: vt100::Color = vt100::Color::Rgb(92, 99, 112);

/// Waits until each cell of column `col` from the row `top` to the row before `bottom`, all
/// from 0, passes `check`.
async fn wait_column(
    client: &PtyClient,
    what: &str,
    col: u16,
    (top, bottom): (u16, u16),
    check: impl Fn(&Look) -> bool,
) {
    client
        .wait_screen(what, |screen| {
            (top..bottom).all(|row| {
                screen
                    .cell(row, col)
                    .is_some_and(|cell| check(&Look::of(cell)))
            })
        })
        .await;
}

/// A client with the layout `lines`, `COLORTERM` set to `truecolor`, and the fake world
/// `alpha/aria`.
async fn truecolor_layout(lines: &[&str]) -> (Session, PtyClient, ConfigDir) {
    let config = layout_dir(lines, "");
    let (session, client) = attached_showing_env(
        &["alpha/aria"],
        &config,
        &[("COLORTERM", TRUECOLOR.map(std::ffi::OsStr::new))],
    )
    .await;
    (session, client, config)
}

/// The rows of the divider of [`SIDEBAR`] in 24 rows, from 0: between the rule under the tabs
/// and the rule over the editor.
const DIVIDER_ROWS: (u16, u16) = (2, 20);

#[tokio::test]
async fn hover_over_a_divider() {
    let (_session, mut client, _config) = truecolor_layout(SIDEBAR).await;
    client.send(&mouse("move", 55, 9));
    wait_column(&client, "the lit divider", 55, DIVIDER_ROWS, |look| {
        look.fg == ACCENT && look.bold
    })
    .await;
    let row = client.row_looks(1);
    assert!(row.iter().all(|(_, look)| look.fg == RULE_COLOR), "{row:?}");
}

#[tokio::test]
async fn the_mouse_moves_away() {
    let (_session, mut client, _config) = truecolor_layout(SIDEBAR).await;
    client.send(&mouse("move", 55, 9));
    wait_column(&client, "the lit divider", 55, DIVIDER_ROWS, |look| {
        look.bold
    })
    .await;
    client.send(&mouse("move", 9, 9));
    wait_column(&client, "the plain divider", 55, DIVIDER_ROWS, |look| {
        look.fg == RULE_COLOR && !look.bold
    })
    .await;
}

#[tokio::test]
async fn hover_over_a_rule_that_no_drag_can_move() {
    let (_session, mut client, _config) = themed(&["alpha/aria"], None, TRUECOLOR).await;
    client.send(&mouse("move", 9, 1));
    // The key comes after the move, so the client read the move when the key shows.
    client.send(b"x");
    client
        .wait_rows("the key", |rows| editor_rows(rows, 1) == ["x"])
        .await;
    let row = client.row_looks(1);
    assert!(
        row.iter()
            .all(|(_, look)| look.fg == RULE_COLOR && !look.bold),
        "{row:?}"
    );
}

/// The lines of the scenario "A drag of the rule up".
const RULE_UP: &[&str] = &[
    "output",
    "output as notices below main, 30%",
    "editor below notices",
    "tabs above main",
];

/// The rows of the screen, from 0, that start with a rule of rows.
fn rule_rows(client: &PtyClient) -> Vec<u16> {
    client
        .rows()
        .iter()
        .enumerate()
        .filter(|(_, row)| row.starts_with('─'))
        .map(|(index, _)| u16::try_from(index).unwrap())
        .collect()
}

#[tokio::test]
async fn the_rule_of_a_drag() {
    let (_session, mut client, _config) = truecolor_layout(RULE_UP).await;
    let rule = rule_rows(&client)[1];
    client.send(&mouse("press", 20, usize::from(rule)));
    client.send(&mouse("drag", 20, usize::from(rule - 2)));
    let at = rule - 2;
    client
        .wait_screen("the rule of the drag", |screen| {
            (0..80).all(|col| {
                screen.cell(at, col).is_some_and(|cell| {
                    let look = Look::of(cell);
                    cell.contents() == "─" && look.fg == ACCENT && look.bold
                })
            })
        })
        .await;
    let old = client.rows()[usize::from(rule)].clone();
    assert!(!old.contains('─'), "{}", client.contents());
}

// The leaders of the lines of the client.

#[tokio::test]
async fn a_leader_of_the_user() {
    let (_session, mut client, _config) =
        with_layer(&["alpha/aria"], "[theme.notice-warning]\nleader = \"!!\"\n").await;
    command(&mut client, "/nosuch");
    client
        .wait_rows("the alert bar", |rows| {
            rows.iter().any(|row| row.contains("unknown command"))
        })
        .await;
    // The alert bar shows the same leader and text, so the check reads the line after a dismiss.
    dismiss(&mut client).await;
    client
        .wait_rows("the warning with the leader of the user", |rows| {
            rows.iter().any(|row| {
                support::pane_text(row).starts_with("!! ") && row.contains("unknown command")
            })
        })
        .await;
}

#[tokio::test]
async fn the_leader_and_the_style_of_a_warning() {
    let (_session, mut client, _config) = themed(&["alpha/aria"], None, TRUECOLOR).await;
    command(&mut client, "/nosuch");
    // The alert bar shows the same text in the same color, so the check reads the line after a
    // dismiss.
    wait_notice(&client, &["unknowncommand"]).await;
    dismiss(&mut client).await;
    wait_cells(&client, "unknown command", |look| {
        look.fg == rgb(229, 192, 123)
    })
    .await;
    assert!(
        client
            .rows()
            .iter()
            .any(|row| row.starts_with(&format!("▎{}", support::WARNING))
                && row.contains("unknown command")),
        "{}",
        client.contents()
    );
}

// The modal over the panes, on the built binary.

// The keys F1, F2, Down, Up and End, as the terminal sends them.
const F1: &[u8] = b"\x1bOP";
const F2: &[u8] = b"\x1bOQ";
const DOWN: &[u8] = b"\x1b[B";
// The Alt arrows as most terminals send them: CSI 1;3 and the letter of the arrow, where 3 is
// the Alt modifier.
const ALT_RIGHT: &[u8] = b"\x1b[1;3C";
const ALT_LEFT: &[u8] = b"\x1b[1;3D";
const ALT_UP: &[u8] = b"\x1b[1;3A";
const ALT_DOWN: &[u8] = b"\x1b[1;3B";
const UP: &[u8] = b"\x1b[A";
const END: &[u8] = b"\x1b[F";

/// Whether a row holds the top of the frame of the help modal.
fn shows_help(rows: &[String]) -> bool {
    rows.iter().any(|row| row.contains("╭Help"))
}

/// The text of the first `columns` columns of `row`, with no trailing spaces.
fn first_columns(row: &str, columns: usize) -> String {
    let mut width = 0;
    row.chars()
        .take_while(|c| {
            width += c.width().unwrap_or(0);
            width <= columns
        })
        .collect::<String>()
        .trim_end()
        .to_owned()
}

/// Presses F1 and waits for the help modal.
async fn open_help(client: &mut PtyClient) {
    client.send(F1);
    client.wait_rows("the help modal", shows_help).await;
}

/// Waits until no help modal shows.
async fn help_closed(client: &PtyClient) {
    client
        .wait_rows("no help modal", |rows| !shows_help(rows))
        .await;
}

#[tokio::test]
async fn the_panes_keep_their_place() {
    let (_session, mut client) = attached().await;
    // The greeting of `beta/bryn` comes after the one of `alpha/aria` and marks its tab, and
    // the statusline shows the state of `alpha/aria` once the client has it. With both in
    // place, neither row changes while the modal is open.
    client
        .wait_rows("the mark of beta/bryn and the statusline", |rows| {
            rows[0].contains("beta/bryn*") && rows[23].starts_with("alpha/aria | connected")
        })
        .await;
    let before = client.rows();
    open_help(&mut client).await;
    let after = client.rows();
    // On 80 by 24 the help takes the columns 3 to 78 of the rows 2 to 23, so the first two
    // columns of each row, the top row and the statusline stay in view.
    let left =
        |rows: &[String]| -> Vec<String> { rows.iter().map(|row| first_columns(row, 2)).collect() };
    assert_eq!(
        (left(&after), &after[0], &after[23]),
        (left(&before), &before[0], &before[23])
    );
}

#[tokio::test]
async fn events_still_show_under_the_modal() {
    let (session, mut client) = attached().await;
    open_help(&mut client).await;
    session
        .server
        .client()
        .send_text("alpha/aria", "later")
        .await
        .unwrap();
    client
        .wait_rows("the reply beside the modal", |rows| {
            rows.iter().any(|row| row.starts_with(" Y"))
        })
        .await;
    client.send(b"\x1b");
    client
        .wait_rows("the reply", |rows| {
            rows.iter().any(|row| row.contains("You say, \"later\""))
        })
        .await;
}

#[tokio::test]
async fn typed_text_does_not_reach_the_editor() {
    let (mut session, mut client) = attached().await;
    client.send(b"draft");
    editor_holds(&client, "draft").await;
    open_help(&mut client).await;
    client.send(b"xyz\x1b[200~pasted\x1b[201~\r");
    client
        .wait_rows("the filter row", |rows| {
            shows_help(rows) && rows.iter().any(|row| row.contains("> xyzpasted"))
        })
        .await;
    client.send(b"\x1b");
    help_closed(&client).await;
    editor_holds(&client, "draft").await;
    // The first player event is the send of `draft`, so no key under the modal sent a text.
    client.send(b"\r");
    let event = session
        .until("the player event", |event| {
            event.kind == EventKind::EVENT_KIND_INPUT
        })
        .await;
    assert_eq!(event.text, "draft");
}

#[tokio::test]
async fn ctrl_c_still_quits() {
    let (_session, mut client) = attached().await;
    open_help(&mut client).await;
    client.send(b"\x03");
    help_closed(&client).await;
    wait_for_the_hint(&client, "ctrl+c").await;
    client.send(b"\x03");
    let status = client.exit_within(BOUND).await.expect("the client exits");
    assert!(status.success(), "{status:?}");
}

/// Waits for the hint of a quit by `key` in a row of the screen.
async fn wait_for_the_hint(client: &PtyClient, key: &str) {
    let hint = format!("press {key} again to quit");
    client
        .wait_rows(&format!("the hint {hint}"), |rows| {
            rows.iter().any(|row| row.contains(&hint))
        })
        .await;
}

#[tokio::test]
async fn ctrl_d_quits_with_text_in_the_editor() {
    let (_session, mut client) = attached().await;
    client.send(b"hi");
    editor_holds(&client, "hi").await;
    client.send(b"\x04");
    wait_for_the_hint(&client, "ctrl+d").await;
    editor_holds(&client, "hi").await;
    client.send(b"\x04");
    let status = client.exit_within(BOUND).await.expect("the client exits");
    assert!(status.success(), "{status:?}");
}

#[tokio::test]
async fn a_rebound_key_closes_the_modal() {
    let (_session, mut client, _config) =
        with_layer(&["alpha/aria"], "[keys.modal]\n\"f2\" = \"modal-close\"\n").await;
    open_help(&mut client).await;
    client.send(F2);
    help_closed(&client).await;
}

/// Waits until the detail area of the modal shows `text`.
async fn detail_shows(client: &PtyClient, text: &str) {
    client
        .wait_rows(text, |rows| rows.iter().any(|row| row.contains(text)))
        .await;
}

#[tokio::test]
async fn a_removed_modal_key() {
    let (_session, mut client, _config) =
        with_layer(&["alpha/aria"], "[keys.modal]\n\"down\" = \"none\"\n").await;
    open_help(&mut client).await;
    // The last three entries are help-toggle, commands-toggle and client-quit. From
    // commands-toggle, a Down that moves and an Up come back to commands-toggle, so only a Down
    // that does not move reaches help-toggle.
    client.send(END);
    detail_shows(&client, "· leave the client").await;
    client.send(UP);
    detail_shows(&client, "· open or close the list of commands").await;
    client.send(DOWN);
    client.send(UP);
    detail_shows(&client, "· open or close the help").await;
}

/// The row of the screen that holds `name` and two spaces after it, inside the modal.
fn entry_row<'a>(rows: &'a [String], name: &str) -> Option<&'a String> {
    let cell = format!("│ {name}  ");
    rows.iter().find(|row| row.contains(&cell))
}

/// Ctrl+Shift+P in the kitty keyboard protocol.
const CTRL_SHIFT_P: &[u8] = b"\x1b[112;6u";

/// Presses Ctrl+Shift+P and waits for the list of commands.
async fn open_commands(client: &mut PtyClient) {
    client.send(CTRL_SHIFT_P);
    client
        .wait_rows("the list of commands", |rows| {
            rows.iter().any(|row| row.contains("╭Commands"))
        })
        .await;
}

#[tokio::test]
async fn the_keys_of_a_layer() {
    let (_session, mut client, _config) =
        with_layer(&["alpha/aria"], "[keys]\n\"alt+n\" = \"world-next\"\n").await;
    open_help(&mut client).await;
    client.send(b"world-next");
    client
        .wait_rows("both keys of world-next", |rows| {
            entry_row(rows, "world-next").is_some_and(|row| {
                ["alt+right", "alt+down", "alt+n"]
                    .iter()
                    .all(|key| row.contains(key))
            })
        })
        .await;
}

#[tokio::test]
async fn a_removed_key_does_not_show() {
    let (_session, mut client, _config) =
        with_layer(&["alpha/aria"], "[keys]\n\"alt+right\" = \"none\"\n").await;
    open_help(&mut client).await;
    client.send(b"world-next");
    client
        .wait_rows("the row of world-next", |rows| {
            entry_row(rows, "world-next").is_some()
        })
        .await;
    let rows = client.rows();
    let row = entry_row(&rows, "world-next").unwrap();
    assert!(
        !row.contains("alt+right") && row.contains("alt+down"),
        "{row}"
    );
}

#[tokio::test]
async fn a_bound_letter_does_not_filter() {
    let (_session, mut client, _config) =
        with_layer(&["alpha/aria"], "[keys.modal]\n\"q\" = \"modal-close\"\n").await;
    open_help(&mut client).await;
    client.send(b"q");
    help_closed(&client).await;
}

#[tokio::test]
async fn the_palette_on_a_key_of_a_layer() {
    let (_session, mut client, _config) =
        with_layer(&["alpha/aria"], "[keys]\n\"alt+p\" = \"commands-toggle\"\n").await;
    client.send(b"\x1bp");
    client
        .wait_rows("the list of commands", |rows| {
            rows.iter().any(|row| row.contains("╭Commands"))
        })
        .await;
}

#[tokio::test]
async fn a_rebound_save_key() {
    let (session, mut client, config) = with_layer(
        &["alpha/aria"],
        "[keys.arrange]\n\"s\" = \"arrange-save\"\n\"ctrl+s\" = \"none\"\n",
    )
    .await;
    client.send(b"\x1bl");
    wait_row(&client, 24, "the keys of arrange mode", |row| {
        row.contains("s save") && !row.contains("ctrl+s")
    })
    .await;
    // The tabs are block A: A and `-` hide them.
    client.send(b"a-");
    wait_row(&client, 1, "the output on the first row", |row| {
        !row.contains("alpha/aria]")
    })
    .await;
    after_save(
        &session,
        &mut client,
        b"s",
        "the layout of the device",
        |shown| has_config_line(shown, "layout = \"laptop\" # clients/devices/laptop.toml"),
    )
    .await;
    assert_eq!(
        place_of(config.path(), "laptop"),
        ["output", "editor below main", "statusline below editor"]
    );
    wait_row(&client, 24, "the end of arrange mode", |row| {
        !row.contains("save")
    })
    .await;
}

#[tokio::test]
async fn a_removed_arrange_key() {
    let (_session, mut client, _config) =
        with_layer(&["alpha/aria"], "[keys.arrange]\n\"esc\" = \"none\"\n").await;
    client.send(b"\x1bl");
    wait_row(&client, 24, "the keys of arrange mode", |row| {
        row.trim_end().ends_with("ctrl+s save")
    })
    .await;
    // Esc does nothing, so the mode is still on and `a` picks the tabs. Esc goes as the CSI
    // form of the kitty keyboard protocol, so that it and `a` cannot arrive as Alt+a.
    client.send(b"\x1b[27u");
    client.send(b"a");
    wait_row(&client, 24, "the pick of the tabs", |row| {
        row.starts_with(" A tabs ")
    })
    .await;
}

#[tokio::test]
async fn the_wheel_focuses_the_next_world() {
    let (_session, mut client, _config) = with_layer(
        &["alpha/aria", "beta/bryn"],
        "[keys]\n\"wheel-down\" = \"world-next\"\n",
    )
    .await;
    client
        .wait_top("the mark of beta/bryn", |top| top.contains("beta/bryn*"))
        .await;
    client.send(&mouse("wheel-down", 10, 10));
    client
        .wait_top("beta/bryn current", |top| top.contains("[beta/bryn]"))
        .await;
}

#[tokio::test]
async fn the_wheel_scrolls_the_pane_under_the_pointer() {
    let (_session, mut client, _config) = with_layout(
        &["alpha/aria"],
        &[
            "output",
            "editor below main",
            "output as chat right of main",
            "[outputs.chat]",
            r#"show = ["main"]"#,
        ],
    )
    .await;
    // Each line gives one row to each pane, so the greeting leaves both of them.
    for n in 1..=30 {
        client.send(format!("n{n}\r").as_bytes());
        client
            .wait_rows("the reply in both panes", |rows| {
                let reply = format!("You say, \"n{n}\"");
                let (main, chat) = sides(rows);
                [main, chat]
                    .iter()
                    .all(|side| side.iter().any(|row| row.starts_with(&reply)))
            })
            .await;
    }
    let newest = "You say, \"n30\"";
    client.send(&mouse("wheel-up", 60, 10));
    client
        .wait_rows("older lines in the pane of chat only", |rows| {
            let (main, chat) = sides(rows);
            let shows = |side: &[String]| side.iter().any(|row| row.starts_with(newest));
            shows(&main) && !shows(&chat)
        })
        .await;
}

#[tokio::test]
async fn a_removed_wheel_step_in_a_modal() {
    let (_session, mut client, _config) =
        with_layer(&["alpha/aria"], "[keys.modal]\n\"wheel-down\" = \"none\"\n").await;
    open_help(&mut client).await;
    client.send(DOWN);
    detail_shows(&client, "· send each line of the editor as its own line").await;
    // The wheel step does nothing, so one Up from the second entry reaches the first. A step
    // that moved would leave the Up on the second entry.
    client.send(&mouse("wheel-down", 40, 10));
    client.send(UP);
    detail_shows(&client, "· send the text of the editor as one line").await;
}

#[tokio::test]
async fn a_modal_key_that_runs_the_entry_run() {
    let (_session, mut client, _config) = with_layer(
        &["alpha/aria", "beta/bryn"],
        "[keys.modal]\n\"tab\" = \"modal-run\"\n",
    )
    .await;
    client
        .wait_top("the mark of beta/bryn", |top| top.contains("beta/bryn*"))
        .await;
    open_commands(&mut client).await;
    client.send(b"world-next\t");
    client
        .wait_top("beta/bryn current", |top| top.contains("[beta/bryn]"))
        .await;
    let rows = client.rows();
    assert!(!rows.iter().any(|row| row.contains("╭")), "{rows:#?}");
}

#[tokio::test]
async fn the_palette_and_a_key_give_the_same_focus() {
    let (_session, mut client) = attached().await;
    open_commands(&mut client).await;
    client.send(b"world-next\r");
    client
        .wait_top("beta/bryn current", |top| top.contains("[beta/bryn]"))
        .await;
}

#[tokio::test]
async fn a_theme_that_changes_the_selection() {
    let (_session, mut client, _config) = with_layer(
        &["alpha/aria"],
        "[theme.modal-selected]\nreverse = false\nunderline = true\n",
    )
    .await;
    open_commands(&mut client).await;
    client
        .wait_screen("the selected row of editor-send", |screen| {
            screen
                .rows(0, 80)
                .position(|row| row.contains("│ editor-send  "))
                .and_then(|row| u16::try_from(row).ok())
                .is_some_and(|row| {
                    // The column of `editor-send`, read from the cells: a wide character on the
                    // left takes two cells.
                    let holds = |col: u16, text: &str| {
                        screen
                            .cell(row, col)
                            .is_some_and(|cell| cell.contents() == text)
                    };
                    let Some(col) = (0..76).find(|&col| {
                        ["e", "d", "i", "t", "o", "r", "-", "s", "e", "n", "d"]
                            .iter()
                            .zip(col..)
                            .all(|(text, col)| holds(col, text))
                    }) else {
                        return false;
                    };
                    (col..col + 11).all(|col| {
                        screen
                            .cell(row, col)
                            .is_some_and(|cell| cell.underline() && !cell.inverse())
                    })
                })
        })
        .await;
}

#[tokio::test]
async fn a_layer_changes_the_key_of_the_hint() {
    let (_session, mut client, _config) = with_layer(
        &["alpha/aria"],
        "[keys.modal]\n\"ctrl+q\" = \"modal-close\"\n",
    )
    .await;
    open_help(&mut client).await;
    client.send(b"\r");
    client
        .wait_rows("the hint of the page", |rows| {
            rows.iter()
                .any(|row| row.contains("ctrl+q") && row.contains("· back"))
        })
        .await;
}

#[tokio::test]
async fn a_layer_sets_a_new_part() {
    let (_session, mut client, _config) = with_layer(
        &["alpha/aria"],
        "[theme.modal-description]\nfg = \"green\"\n",
    )
    .await;
    open_help(&mut client).await;
    wait_cells(&client, "send the text", |look| {
        look.fg == vt100::Color::Idx(2)
    })
    .await;
}

// Completion of a command on the built binary.

/// The key that a terminal with no kitty keyboard protocol sends for Ctrl+Space.
const CTRL_SPACE: &[u8] = b"\x00";

/// Waits until the editor row starts with `text`. A hint or a ghost text can follow it.
async fn editor_starts(client: &PtyClient, text: &str) {
    client
        .wait_rows("the editor", |rows| {
            editor_rows(rows, 1)
                .first()
                .is_some_and(|row| row.starts_with(text))
        })
        .await;
}

#[tokio::test]
async fn tab_completes_a_world() {
    let (mut session, mut client) = attached().await;
    client.send(b"/world-disconnect be\t\r");
    session
        .kind("beta/bryn", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    assert!(connected(&session, "alpha/aria").await);
}

#[tokio::test]
async fn tab_completes_before_the_pause() {
    // The Tab and the Enter come in one write, with no pause after the `c`.
    let (mut session, mut client) = attached().await;
    client.send(b"/disc\t\r");
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
}

#[tokio::test]
async fn tab_adds_a_space_after_a_name_with_an_argument() {
    let (mut session, mut client) = attached().await;
    client.send(b"/disc\tbeta/bryn\r");
    session
        .kind("beta/bryn", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
}

#[tokio::test]
async fn tab_with_no_match_keeps_the_text() {
    let (mut session, mut client) = attached().await;
    // The `x` after the Tab shows that the Tab added no spaces.
    client.send(b"/zzz\tx");
    editor_holds(&client, "/zzzx").await;
    // Ctrl+U clears the editor. The first player event is then the known line.
    client.send(b"\x15hello\r");
    let event = session
        .until("the player event", |event| {
            event.kind == EventKind::EVENT_KIND_INPUT
        })
        .await;
    assert_eq!(event.text, "hello");
}

#[tokio::test]
async fn enter_in_the_menu_accepts_and_does_not_run() {
    let (mut session, mut client) = attached().await;
    client.send(b"/disc");
    editor_holds(&client, "/disc").await;
    client.send(CTRL_SPACE);
    client
        .wait_rows("the menu", |rows| {
            rows.iter()
                .any(|row| row.contains("disconnect") && row.contains('│'))
        })
        .await;
    client.send(b"\r");
    editor_starts(&client, "/world-disconnect").await;
    assert!(connected(&session, "alpha/aria").await);
    // The accepted text ends with a space, so the argument follows it.
    client.send(b"beta/bryn\r");
    session
        .kind("beta/bryn", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    assert!(connected(&session, "alpha/aria").await);
}

const CTRL_R: &[u8] = b"\x12";

/// Waits until the history search is open and its selected row starts with `text` and a space.
async fn search_selects(client: &PtyClient, text: &str) {
    let wanted = format!("│ {text} ");
    client
        .wait_screen(&format!("the selected row {text}"), |screen| {
            let rows: Vec<String> = screen.rows(0, 80).collect();
            rows.iter().any(|row| row.starts_with("╭History"))
                && rows
                    .iter()
                    .position(|row| row.starts_with(&wanted))
                    .and_then(|row| u16::try_from(row).ok())
                    .and_then(|row| screen.cell(row, 2))
                    .is_some_and(vt100::Cell::inverse)
        })
        .await;
}

#[tokio::test]
async fn the_history_search_fills_the_editor() {
    let (mut session, mut client) = attached().await;
    let mut last = 0;
    for text in ["one", "two"] {
        client.send(format!("{text}\r").as_bytes());
        let event = session
            .kind("alpha/aria", EventKind::EVENT_KIND_INPUT, last)
            .await;
        assert_eq!(event.text, text);
        last = event.seq;
    }
    client.send(CTRL_R);
    search_selects(&client, "two").await;
    client.send(UP);
    search_selects(&client, "one").await;
    client.send(b"\r!");
    editor_holds(&client, "one!").await;
    client.send(b"\r");
    let event = session
        .kind("alpha/aria", EventKind::EVENT_KIND_INPUT, last)
        .await;
    assert_eq!(event.text, "one!");
}

#[tokio::test]
async fn a_layer_moves_the_history_search() {
    let (mut session, mut client, _config) =
        with_layer(TWO_WORLDS, "[keys]\n\"alt+h\" = \"history-search\"\n").await;
    client.send(b"one\r");
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_INPUT, 0)
        .await;
    client.send(b"\x1bh");
    search_selects(&client, "one").await;
}

#[tokio::test]
async fn completion_accept_is_not_a_command() {
    let (_session, mut client) = attached().await;
    client.send(b"/completion-accept\r");
    client
        .wait_rows("the warning", |rows| {
            rows.iter()
                .any(|row| support::is_warning(row) && row.contains("not a command"))
        })
        .await;
    editor_starts(&client, "/completion-accept").await;
}

#[tokio::test]
async fn completion_accept_takes_another_key() {
    let (mut session, mut client, _config) = with_layer(
        TWO_WORLDS,
        "[keys]\n\"alt+/\" = \"completion-accept\"\n\"tab\" = \"none\"\n",
    )
    .await;
    client.send(b"/disc\x1b/beta/bryn\r");
    session
        .kind("beta/bryn", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
}

#[tokio::test]
async fn a_rebound_key_of_the_menu() {
    // Down moves the selection only through the layer. With no binding it closes the menu, and
    // the Enter after it would disconnect the current world.
    let (mut session, mut client, _config) =
        with_layer(TWO_WORLDS, "[keys.completion]\n\"down\" = \"modal-down\"\n").await;
    client.send(b"/world-disconnect ");
    editor_starts(&client, "/world-disconnect").await;
    client.send(CTRL_SPACE);
    client
        .wait_rows("the menu", |rows| {
            rows.iter()
                .any(|row| row.contains("beta/bryn") && row.contains('│'))
        })
        .await;
    client.send(b"\x1b[B\r\r");
    session
        .kind("beta/bryn", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    assert!(connected(&session, "alpha/aria").await);
}

// The names of players.

/// Makes the fake game of the current world send `line`, and waits until the client shows it.
async fn game_says(client: &mut PtyClient, line: &str) {
    client.send(format!("@line {line}\r").as_bytes());
    client
        .wait_rows(line, |rows| rows.iter().any(|row| row.trim() == line))
        .await;
}

/// The rows of the open menu of names, or none with no such menu.
fn menu_of_names(rows: &[String]) -> Option<Vec<&str>> {
    let title = rows.iter().position(|row| row.contains("╭name─"))?;
    let body = rows[title + 1..]
        .iter()
        .map_while(|row| row.split('│').nth(1));
    Some(body.map(str::trim).collect())
}

/// Types `page ` and Ctrl+Space, and waits until the rows of the menu are `names`.
async fn menu_holds(client: &mut PtyClient, names: &[&str]) {
    client.send(b"page ");
    client.send(CTRL_SPACE);
    client
        .wait_rows(&format!("the menu {names:?}"), |rows| {
            menu_of_names(rows).is_some_and(|menu| menu == names)
        })
        .await;
}

#[tokio::test]
async fn tab_completes_a_player() {
    let (mut session, mut client) = attached().await;
    game_says(&mut client, "Bob pages: hi").await;
    client.send(b"page bo\t");
    editor_holds(&client, "page Bob").await;
    client.send(b"=x\r");
    session
        .until("the page", |event| event.text == "page Bob=x")
        .await;
}

#[tokio::test]
async fn the_newest_player_is_first() {
    let (_session, mut client) = attached().await;
    for line in ["Bob pages: a", "Ann pages: b", "Bob pages: c"] {
        game_says(&mut client, line).await;
    }
    menu_holds(&mut client, &["Bob", "Ann"]).await;
}

#[tokio::test]
async fn two_players_of_one_line() {
    let (_session, mut client) = attached().await;
    client.send(b"page Bob Ann=hi\r");
    game_says(&mut client, "done").await;
    menu_holds(&mut client, &["Ann", "Bob"]).await;
}

#[tokio::test]
async fn the_spelling_of_the_game() {
    let (_session, mut client) = attached().await;
    game_says(&mut client, "Bob pages: a").await;
    client.send(b"page bob=hi\r");
    game_says(&mut client, "done").await;
    menu_holds(&mut client, &["Bob"]).await;
}

#[tokio::test]
async fn a_known_name_with_a_space() {
    let (_session, mut client) = attached().await;
    game_says(&mut client, "Jo Ann pages: a").await;
    client.send(b"page jo ann=hi\r");
    game_says(&mut client, "done").await;
    menu_holds(&mut client, &["Jo Ann"]).await;
}

#[tokio::test]
async fn a_known_name_with_the_own_character() {
    let (_session, mut client) = attached().await;
    game_says(&mut client, "Jo Aria pages: a").await;
    client.send(b"page jo aria=hi\r");
    game_says(&mut client, "done").await;
    menu_holds(&mut client, &["Jo Aria"]).await;
}

#[tokio::test]
async fn the_own_character_is_no_match() {
    let (_session, mut client) = attached().await;
    game_says(&mut client, "Aria pages: a").await;
    menu_holds(&mut client, &["no match"]).await;
}

#[tokio::test]
async fn the_players_of_two_worlds() {
    let (session, mut client) = attached().await;
    session
        .client
        .send_text("beta/bryn", "@line Bob pages: hi")
        .await
        .unwrap();
    client.send(b"/world-switch beta/bryn\r");
    client
        .wait_top("beta/bryn current", |top| top.contains("[beta/bryn]"))
        .await;
    // The names come with the line, so the row of the line shows that the client holds Bob.
    client
        .wait_rows("the page of beta/bryn", |rows| {
            rows.iter().any(|row| row.trim() == "Bob pages: hi")
        })
        .await;
    menu_holds(&mut client, &["Bob"]).await;
    // Esc closes the menu, and Ctrl+U clears the editor.
    client.send(b"\x1b");
    client
        .wait_rows("no menu", |rows| menu_of_names(rows).is_none())
        .await;
    client.send(b"\x15/world-switch alpha/aria\r");
    client
        .wait_top("alpha/aria current", |top| top.contains("[alpha/aria]"))
        .await;
    menu_holds(&mut client, &["no match"]).await;
}

#[tokio::test]
async fn a_new_client_has_the_players() {
    let (session, mut first) = attached().await;
    game_says(&mut first, "Bob pages: hi").await;
    let mut second = PtyClient::start(session.server.socket(), session.server.dir().path());
    second
        .wait_rows("the page", |rows| {
            rows.iter().any(|row| row.trim() == "Bob pages: hi")
        })
        .await;
    second.send(b"page bo\t");
    editor_holds(&second, "page Bob").await;
}

#[tokio::test]
async fn no_players_with_no_name_commands() {
    let game = ScriptedGame::new(Script::new().send("Bob pages: hi\r\n"));
    let (_session, mut client, _game) =
        on_game_with(&game, "[names]\ncommands = []\n", Answers::Default).await;
    client
        .wait_rows("the page", |rows| {
            rows.iter().any(|row| row.trim() == "Bob pages: hi")
        })
        .await;
    // A Tab with no binding inserts spaces up to the next column that is a multiple of 4.
    client.send(b"page bo\tx");
    editor_holds(&client, "page bo x").await;
}

// Key sequences. Ctrl+G is the byte 0x07 and Ctrl+O the byte 0x0f.

#[tokio::test]
async fn the_default_leader_focuses_the_next_world() {
    key_gives_focus(TWO_WORLDS, "", b"\x07wn", "beta/bryn").await;
}

#[tokio::test]
async fn a_layer_moves_the_leader() {
    key_gives_focus(
        TWO_WORLDS,
        "\"ctrl+o\" = \"leader-start\"\n\"ctrl+g\" = \"none\"",
        b"\x0fwn",
        "beta/bryn",
    )
    .await;
}

#[tokio::test]
async fn a_sequence_of_a_layer() {
    let text = "[keys]\n\"ctrl+o w n\" = \"world-next\"\n";
    let (_session, mut client, _config) = with_layer(TWO_WORLDS, text).await;
    client.send(b"\x0fwn");
    client
        .wait_top("the focus", |top| top.contains("[beta/bryn]"))
        .await;
    assert_eq!(editor_rows(&client.rows(), 1), [""]);
}

#[tokio::test]
async fn a_sequence_on_the_leader_key() {
    key_gives_focus(
        TWO_WORLDS,
        "\"ctrl+g x\" = \"world-next\"",
        b"\x07x",
        "beta/bryn",
    )
    .await;
}

/// Sends `keys` to a client with `[keys]` holding `bindings`, and waits until the editor holds
/// `text`. Asserts that `alpha/aria` keeps the focus.
async fn keys_type(bindings: &str, keys: &[u8], text: &str) {
    let (_session, mut client, _config) =
        with_layer(TWO_WORLDS, &format!("[keys]\n{bindings}\n")).await;
    client.send(keys);
    editor_holds(&client, text).await;
    assert!(
        client.rows()[0].contains("[alpha/aria]"),
        "{:?}",
        client.rows()
    );
}

#[tokio::test]
async fn a_removed_leader_starts_no_sequence() {
    keys_type("\"ctrl+g\" = \"none\"", b"\x07wn", "wn").await;
}

#[tokio::test]
async fn none_removes_a_default_sequence() {
    // The `n` ends the wait and does nothing, and the `x` shows that the client read it.
    keys_type("\"leader w n\" = \"none\"", b"\x07wnx", "x").await;
}

#[tokio::test]
async fn a_layer_replaces_a_clashing_default() {
    let text = "[keys]\n\"leader w\" = \"world-prev\"\n";
    let (_session, mut client, _config) = with_layer(THREE_WORLDS, text).await;
    client.send(b"\x07w");
    client
        .wait_top("the focus", |top| top.contains("[gamma/gil]"))
        .await;
    client.send(F1);
    client.send(b"world-next");
    client
        .wait_rows("the help", |rows| {
            rows.iter().any(|row| row.contains("world-next "))
        })
        .await;
    let row = client
        .rows()
        .iter()
        .find(|row| row.contains("world-next "))
        .cloned()
        .unwrap_or_default();
    assert!(
        row.contains("alt+right") && !row.contains("ctrl+g w n"),
        "{row}"
    );
}

#[tokio::test]
async fn a_shadowed_binding_keeps_its_defaults_out() {
    let config = ConfigDir::empty()
        .file(
            "clients/global.toml",
            "[keys]\n\"leader w\" = \"help-toggle\"\n",
        )
        .file(
            "clients/devices/laptop.toml",
            "[keys]\n\"leader w n\" = \"editor-redo\"\n",
        );
    let (_session, mut client) = attached_with(TWO_WORLDS, &config, Answers::Default).await;
    // With no shadowed `leader w`, the default `leader w p` runs world-prev. Here `p` ends the
    // wait and does nothing. The `x` shows that the client read the keys.
    client.send(b"\x07wpx");
    editor_holds(&client, "x").await;
    assert!(
        client.rows()[0].contains("[alpha/aria]"),
        "{:?}",
        client.rows()
    );
}

/// A server with two worlds, and a client in a terminal of `columns` and 24 rows that shows
/// the notice of the size that it needs.
async fn attached_small(columns: u16) -> (Session, PtyClient) {
    let session = Session::with_worlds(TWO_WORLDS).await;
    let client = PtyClient::start_sized(
        session.server.socket(),
        session.server.dir().path(),
        Answers::Default,
        (24, columns),
    );
    wait_small(&client, columns).await;
    (session, client)
}

/// Waits for the notice of a terminal of `columns` and 24 rows, which is too small.
async fn wait_small(client: &PtyClient, columns: u16) {
    let notice = format!("need 40x8, have {columns}x24");
    client
        .wait_screen(&format!("the notice {notice}"), |screen| {
            screen
                .rows(0, columns)
                .next()
                .is_some_and(|row| row.trim_end() == notice)
        })
        .await;
}

#[tokio::test]
async fn a_screen_one_column_too_narrow_hides_the_cursor() {
    let (_session, client) = attached_small(39).await;
    client
        .wait_screen("a hidden cursor", vt100::Screen::hide_cursor)
        .await;
}

#[tokio::test]
async fn quit_works_on_a_small_screen() {
    // The first Reset cancels an armed quit, and a small screen does not show that it came. So
    // the client attaches first.
    let (_session, mut client) = attached().await;
    client.resize(30);
    wait_small(&client, 30).await;
    client.send(b"\x03\x03");
    assert!(
        client
            .exit_within(BOUND)
            .await
            .expect("the client exits")
            .success()
    );
}

const FRAME_BEGIN: &[u8] = b"\x1b[?2026h";
const FRAME_END: &[u8] = b"\x1b[?2026l";

/// The top row of the screen after `reads`, and after the end of the client.
fn top_after(reads: &[&[u8]]) -> (String, String) {
    let (shown, last) = screen_after_reads(reads);
    (shown[0].clone(), last[0].clone())
}

#[test]
fn the_test_terminal_shows_a_frame_at_its_end() {
    let frame = [FRAME_BEGIN, b"new", FRAME_END].concat();
    assert_eq!(top_after(&[&frame]).0, "new");
}

#[test]
fn the_test_terminal_holds_a_frame_until_its_end() {
    assert_eq!(top_after(&[b"old\r", FRAME_BEGIN, b"new"]).0, "old");
    assert_eq!(
        top_after(&[b"old\r", FRAME_BEGIN, b"new", FRAME_END]).0,
        "new"
    );
}

#[test]
fn the_test_terminal_joins_a_split_begin_or_end() {
    let reads: [&[u8]; 6] = [
        b"old\r",
        &FRAME_BEGIN[..4],
        &FRAME_BEGIN[4..],
        b"new",
        &FRAME_END[..4],
        &FRAME_END[4..],
    ];
    assert_eq!(top_after(&reads[..5]).0, "old");
    assert_eq!(top_after(&reads).0, "new");
}

#[test]
fn the_test_terminal_shows_a_held_frame_when_the_client_ends() {
    assert_eq!(
        top_after(&[FRAME_BEGIN, b"new"]),
        (String::new(), "new".to_owned())
    );
}

#[tokio::test]
async fn a_client_sees_the_new_id() {
    let dir = ConfigDir::empty()
        .with_base()
        .file("characters/alpha/ann.toml", "");
    let server = ServerBuilder::new()
        .arg("--config")
        .arg(dir.path())
        .start()
        .await;
    let client = PtyClient::start(server.socket(), server.dir().path());
    client
        .wait_top("both worlds", |top| {
            top.contains("alpha/ann") && top.contains("alpha/aria")
        })
        .await;
    let url = server_url(server.socket());
    let rename = [
        "world",
        "rename",
        "alpha/aria",
        "beta/bryn",
        "--server",
        &url,
    ];
    let output = mu_async(&rename, &[]).await;
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    client
        .wait_top("the new name", |top| {
            top.contains("alpha/ann") && top.contains("beta/bryn") && !top.contains("alpha/aria")
        })
        .await;
}

/// Waits until the top row of the search view holds `text`.
async fn search_view_shows(client: &PtyClient, text: &str) {
    let what = format!("the search view with {text}");
    client
        .wait_rows(&what, |rows| {
            let mut rows = rows.iter();
            rows.any(|row| row.contains("╭Search") && row.contains(text))
        })
        .await;
}

#[tokio::test]
async fn another_key_opens_the_search_view() {
    let (_session, mut client, _config) =
        with_layer(&["alpha/aria"], "[keys]\n\"alt+s\" = \"search-open\"\n").await;
    client.send(b"\x1bs");
    search_view_shows(&client, "all lines").await;
}

#[tokio::test]
async fn another_key_for_the_kinds_of_the_search_view() {
    let (_session, mut client, _config) = with_layer(
        &["alpha/aria"],
        "[keys.modal]\n\"f2\" = \"search-kind-next\"\n",
    )
    .await;
    // Ctrl+F.
    client.send(b"\x06");
    search_view_shows(&client, "all lines").await;
    client.send(F2);
    search_view_shows(&client, "game lines").await;
}

#[tokio::test]
async fn the_search_view_finds_a_line_of_an_earlier_run() {
    const DRAGON: &str = "The dragon enters the cave.";
    // The world does not connect at the start of a server, so only the first run gets the line.
    let game = ScriptedGame::new(Script::new().send(format!("{DRAGON}\r\n")));
    let listening = game.listen().await.unwrap();
    let conf = ConfigDir::tcp_world(listening.addr().port(), "");
    let dir = std::sync::Arc::new(private_tempdir());
    let server = || {
        let builder = ServerBuilder::new().arg("--config").arg(conf.path());
        builder.in_dir(&dir).journal_in(dir.path())
    };
    let mut session = Session::start(server()).await;
    session
        .client
        .connect(&named(&session.client, "alpha/aria").await)
        .await
        .unwrap();
    session.line("alpha/aria", DRAGON).await;
    session.server.signal(rustix::process::Signal::TERM);
    session.server.wait_exit().await;

    let session = Session::start(server()).await;
    let mut client = PtyClient::start(session.server.socket(), session.server.dir().path());
    // The client drops each key while it loads the journal. The top row can show the world before
    // the load starts, but a line of the journal shows only after the load ended.
    wait_text(&client, DRAGON).await;
    client.send(b"/search-open drag cav\r");
    // A row of the search view starts with its frame, and then holds the line.
    let found = |row: &String| row.starts_with('│') && row.contains(DRAGON);
    client
        .wait_rows("the row of the line in the search view", |rows| {
            rows.iter().any(found) && rows.iter().any(|row| row.contains("> drag cav"))
        })
        .await;
    let rows = client.rows();
    let top = rows.first().expect("the top row");
    assert!(top.contains("Search: alpha/aria, all lines"), "{top}");
}

// The input history from the journal.

/// The texts of the `typed` events of `alpha/aria` in the journal of `session`, the newest first,
/// once the journal holds `count` of them.
async fn typed_texts(session: &Session, count: usize) -> Vec<String> {
    let request = mu_proto::SearchLinesRequest {
        kinds: vec![mu_proto::LineKind::LINE_KIND_TYPED.into()],
        ..Default::default()
    };
    let aria = session.named("alpha/aria").await;
    support::process::wait_until(BOUND, format_args!("{count} typed texts"), async {
        loop {
            let search = session.client.search_lines(Some(&aria), request.clone());
            let reply = search.await.unwrap();
            if reply.events.len() >= count {
                break reply.events.into_iter().map(|event| event.text).collect();
            }
            tokio::task::yield_now().await;
        }
    })
    .await
}

/// Presses Ctrl+R and waits until the history search lists `text`.
async fn wait_in_the_history_search(client: &mut PtyClient, text: &str) {
    client.send(b"\x12");
    client
        .wait_rows(text, |rows| {
            rows.iter().any(|row| row.contains("History"))
                && rows.iter().any(|row| row.contains(text))
        })
        .await;
}

#[tokio::test]
async fn the_history_survives_a_restart_of_the_client() {
    let (session, mut client) = attached().await;
    // Ctrl+J is the byte LF.
    client.send(b"//me waves\rone\ntwo\r/search-open dragon\r");
    client
        .wait_rows("the search view", |rows| {
            rows.iter().any(|row| row.contains("Search: alpha/aria"))
        })
        .await;
    let texts = typed_texts(&session, 3).await;
    assert_eq!(texts, ["/search-open dragon", "one\ntwo", "//me waves"]);
    client.send(b"\x1b");
    client
        .wait_rows("the closed search view", |rows| {
            !rows.iter().any(|row| row.contains("Search: alpha/aria"))
        })
        .await;
    client.send(b"/client-quit\r");
    let status = client.exit_within(BOUND).await.expect("the client exits");
    assert!(status.success(), "{status:?}");

    let mut client = PtyClient::start(session.server.socket(), session.server.dir().path());
    client.wait_greeting().await;
    wait_in_the_history_search(&mut client, "//me waves").await;
    client.send(b"\x1b");
    client
        .wait_rows("the closed history search", |rows| {
            !rows.iter().any(|row| row.contains("History"))
        })
        .await;
    // Up gives `/search-open dragon`, then the text of two lines. In that text the next Up moves
    // the cursor to its first line, and one more Up gives the oldest text.
    client.send(b"\x1b[A\x1b[A\x1b[A\x1b[A");
    client
        .wait_rows("the oldest text in the editor", |rows| {
            editor_rows(rows, 1) == ["//me waves"]
        })
        .await;
}

#[tokio::test]
async fn a_text_of_another_client_reaches_the_history() {
    let (session, mut client) = attached().await;
    client.send(b"\x12");
    client
        .wait_rows("the history search", |rows| {
            rows.iter().any(|row| row.contains("History"))
        })
        .await;
    session
        .client
        .record_typed(&named(&session.client, "alpha/aria").await, "+who")
        .await
        .unwrap();
    client
        .wait_rows("the text of the other client", |rows| {
            rows.iter().any(|row| row.contains("+who"))
        })
        .await;
}

#[tokio::test]
async fn a_journal_from_before_the_change() {
    let session = Session::with_worlds(TWO_WORLDS).await;
    // A server before the change wrote only the sent line of a text.
    session
        .client
        .send_text("alpha/aria", "/me waves")
        .await
        .unwrap();
    let mut client = PtyClient::start(session.server.socket(), session.server.dir().path());
    client.wait_greeting().await;
    wait_in_the_history_search(&mut client, "//me waves").await;
}

// A layout with no `main`, on a second screen.

/// The rule `page` that sends each line `You say, "page ...` to the stream `pages`.
fn page_rule() -> String {
    rule("page", "pattern = '^You say, \"page'\nstream = \"pages\"")
}

/// A server with `worlds` over `config`, and a client of the device `side` on it. The client
/// does not wait for the greeting, because a layout with no `main` can hide it.
async fn attached_side(worlds: &[&str], config: &ConfigDir) -> (Session, PtyClient) {
    let mut session = Session::start(
        ServerBuilder::new()
            .fake_worlds(worlds)
            .arg("--config")
            .arg(config.path()),
    )
    .await;
    for world in worlds {
        session.welcome(world).await;
    }
    let client = PtyClient::start_args(
        session.server.socket(),
        session.server.dir().path(),
        Answers::Default,
        &["--device".as_ref(), "side".as_ref()],
        &[],
    );
    (session, client)
}

/// Sends `page <text>` to `alpha/aria` from another client, and waits until the client shows
/// the reply of the fake game.
async fn page_from_elsewhere(session: &Session, client: &PtyClient, text: &str) {
    session
        .client
        .send_text("alpha/aria", &format!("page {text}"))
        .await
        .unwrap();
    let reply = format!("You say, \"page {text}\"");
    client
        .wait_rows("the page", |rows| {
            rows.iter().any(|row| row.contains(&reply))
        })
        .await;
}

fn shows_greeting(rows: &[String]) -> bool {
    rows.iter().any(|row| row.contains("Welcome, aria."))
}

#[tokio::test]
async fn a_second_screen_with_no_main() {
    let config = ConfigDir::empty()
        .file("global.toml", &page_rule())
        .file(
            "clients/layouts/side.toml",
            &layout_file(&[
                "output as side",
                "editor below side",
                r#"quiet = ["*"]"#,
                "[outputs.side]",
                r#"show = ["pages", "chan-*", "notices"]"#,
            ]),
        )
        .file("clients/devices/side.toml", "layout = \"side\"\n");
    let (session, mut client) = attached_side(&["alpha/aria"], &config).await;
    page_from_elsewhere(&session, &client, "hi").await;
    let rows = client.rows();
    assert!(
        !shows_greeting(&rows) && warning_rows(&rows) == 0,
        "{}",
        client.contents()
    );
    // Row 24 is the editor: a typed text shows there.
    client.send(b"x");
    wait_row(&client, 24, "the editor", |row| row.trim() == "x").await;
}

#[tokio::test]
async fn a_world_entry_of_the_global_layer_beats_the_layout_of_a_device() {
    let config = ConfigDir::empty()
        .file("global.toml", &page_rule())
        .file("clients/layouts/bare.toml", &layout_file(BARE))
        .file(
            "clients/layouts/side.toml",
            &layout_file(&[
                "output as side",
                "editor below side",
                "[outputs.side]",
                r#"show = ["pages", "notices"]"#,
            ]),
        )
        .file("clients/devices/side.toml", "layout = \"side\"\n")
        .file("clients/global.toml", "[world-layouts]\nalpha = \"bare\"\n");
    let (session, mut client) = attached_side(TWO_WORLDS, &config).await;
    // The greeting shows only in the output `main` of `bare`, so it proves that `bare` shows.
    client.wait_rows("the layout bare", shows_greeting).await;
    command(&mut client, "/layout-use-world side");
    client
        .wait_rows("the layout side", |rows| !shows_greeting(rows))
        .await;
    page_from_elsewhere(&session, &client, "two").await;
    assert!(!shows_greeting(&client.rows()), "{}", client.contents());
    let output = mu_async(
        &[
            "config",
            "show",
            "--server",
            &server_url(session.server.socket()),
            "--device",
            "side",
        ],
        &[],
    )
    .await;
    let shown = support::stdout(&output);
    assert!(
        has_config_line(
            &shown,
            "world-layouts.\"alpha/aria\" = \"side\" # clients/devices/side.toml"
        ),
        "{shown}"
    );
}

#[tokio::test]
async fn hide_main_while_another_output_shows_the_notices() {
    let (_session, mut client, _config) = with_layout(
        &["alpha/aria"],
        &[
            "output",
            "editor below main",
            "output as notices right of main",
            r#"quiet = ["sent"]"#,
        ],
    )
    .await;
    command(&mut client, "/block-hide main");
    client
        .wait_rows("no pane of main", |rows| {
            !shows_greeting(rows) && !rows.iter().any(|row| row.contains('│'))
        })
        .await;
    assert_eq!(warning_rows(&client.rows()), 0, "{}", client.contents());
    command(&mut client, "/plan-show");
    client
        .wait_rows("the plan", |rows| {
            joined(rows).contains("1. output as notices")
        })
        .await;
    // No row names `main`: the plan has no line that places it or anchors to it.
    assert!(
        !joined(&client.rows()).contains("main"),
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn hide_main_while_no_other_output_shows_the_notices() {
    let (_session, mut client, _config) = with_layout(
        &["alpha/aria"],
        &[
            "output",
            "editor below main",
            "output as pages right of main",
        ],
    )
    .await;
    command(&mut client, "/block-hide main");
    client
        .wait_rows("the refusal in main", |rows| {
            let main: Vec<String> = sides(rows)
                .0
                .into_iter()
                .filter(|row| !row.trim().is_empty())
                .collect();
            main.iter()
                .rposition(|row| starts_a_warning(row))
                .is_some_and(|last| packed(&main[last..]).contains("notices"))
        })
        .await;
    assert!(
        client.rows().iter().any(|row| row.contains("[main]")),
        "{}",
        client.contents()
    );
}

// The tabs of a pane with a group, on configured worlds of the type `tinymux`.

/// The lines of the layout `default` with the outputs of `outputs`, and then the lines
/// `tables`, for a layout of another name.
fn tab_layout(outputs: &[&'static str], tables: &[&'static str]) -> Vec<&'static str> {
    let mut lines = vec![
        "output",
        "tabs above main",
        "editor below main",
        "statusline below editor",
    ];
    lines.extend(outputs);
    lines.push(r#"quiet = ["sent"]"#);
    lines.extend(tables);
    lines
}

/// The layout with the output `pages` right of `main`, which shows `show` and groups its lines
/// by the other persons, with the lines `more` in its table.
fn pages_layout(show: &'static str, more: &[&'static str]) -> Vec<&'static str> {
    let mut table = vec!["[outputs.pages]", show, r#"group = "player""#];
    table.extend(more);
    tab_layout(&["output as pages right of main, 50%"], &table)
}

/// The layout of [`pages_layout`] that shows the stream `pages`.
fn pages() -> Vec<&'static str> {
    pages_layout(r#"show = ["pages"]"#, &[])
}

/// A world of a test of the tabs: its game, the lines that the game sends, and the lines of its
/// game file.
struct TabWorld<'a> {
    world: &'a str,
    lines: &'a [&'a str],
    game: &'a str,
}

/// The world `alpha/aria`, whose game sends `lines`.
const fn aria<'a>(lines: &'a [&'a str]) -> TabWorld<'a> {
    TabWorld {
        world: "alpha/aria",
        lines,
        game: "",
    }
}

/// A server with each configured world of `worlds`, of the type `tinymux`, on a configuration
/// directory of its own with the layout `mine` of `layout` in use, or the layout `default` for
/// none, and a client on it.
async fn on_tabs(
    worlds: &[TabWorld<'_>],
    layout: Option<&[&str]>,
) -> (Session, PtyClient, (Vec<Listening>, ConfigDir)) {
    on_tabs_with(worlds, layout, "").await
}

/// As [`on_tabs`], and with `rest` after the layout in `clients/global.toml`, if `layout` is
/// given.
async fn on_tabs_with(
    worlds: &[TabWorld<'_>],
    layout: Option<&[&str]>,
    rest: &str,
) -> (Session, PtyClient, (Vec<Listening>, ConfigDir)) {
    let mut config = ConfigDir::empty();
    if let Some(layout) = layout {
        config = config
            .file("clients/layouts/mine.toml", &layout_file(layout))
            .file("clients/global.toml", &format!("layout = \"mine\"\n{rest}"));
    }
    let mut games = Vec::new();
    for each in worlds {
        let script = each.lines.iter().fold(Script::new(), |script, line| {
            script.send(format!("{line}\r\n"))
        });
        let listening = ScriptedGame::new(script).listen().await.unwrap();
        let (game, character) = each.world.split_once('/').expect("a world name");
        let port = listening.addr().port();
        config = config
            .file(
                &format!("games/{game}.toml"),
                &support::game_file("127.0.0.1", port, each.game),
            )
            .file(
                &format!("characters/{game}/{character}.toml"),
                "autoconnect = true\n",
            );
        games.push(listening);
    }
    let session = Session::start(ServerBuilder::new().arg("--config").arg(config.path())).await;
    let client = PtyClient::start(session.server.socket(), session.server.dir().path());
    (session, client, (games, config))
}

/// The part of `row` from the screen column `column` on, with no trailing spaces.
fn from_column(row: &str, column: usize) -> String {
    let mut at = 0;
    let mut part = String::new();
    for c in row.chars() {
        if at >= column {
            part.push(c);
        }
        at += c.width().unwrap_or(0);
    }
    part.trim_end().to_owned()
}

/// The rows of the pane whose title row holds `title`, from its title row down, each from the
/// column of the title. None while no row holds `title`.
fn pane_rows(rows: &[String], title: &str) -> Option<Vec<String>> {
    let top = rows.iter().position(|row| row.contains(title))?;
    let row = &rows[top];
    let column = row[..row.find(title)?].width();
    Some(
        rows[top..]
            .iter()
            .map(|row| from_column(row, column))
            .collect(),
    )
}

/// Waits until the title row of the pane `name` is `title`, and gives the rows of the pane.
async fn title_is(client: &PtyClient, name: &str, title: &str) -> Vec<String> {
    let start = format!("{name}]");
    let found = |rows: &[String]| {
        let pane = pane_rows(rows, &format!("[{start}")).or_else(|| pane_rows(rows, &start));
        pane.filter(|pane| pane.first().is_some_and(|row| row.ends_with(title)))
    };
    client
        .wait_rows(&format!("the title row {title}"), |rows| {
            found(rows).is_some()
        })
        .await;
    found(&client.rows()).unwrap_or_default()
}

/// Waits until a row of the pane whose title row holds `title` contains `text`.
async fn pane_holds(client: &PtyClient, title: &str, text: &str) {
    client
        .wait_rows(&format!("{text} in {title}"), |rows| {
            pane_rows(rows, title).is_some_and(|pane| pane.iter().any(|row| row.contains(text)))
        })
        .await;
}

/// Types `text` and Enter.
fn type_line(client: &mut PtyClient, text: &str) {
    client.send(format!("{text}\r").as_bytes());
}

/// Sends the text `marker` after the editor is empty, and asserts that it is the first player
/// event of the server, so no earlier command sent a line.
async fn first_input_is_the_marker(session: &mut Session, client: &mut PtyClient) {
    // Ctrl+U empties the editor.
    client.send(b"\x15");
    editor_holds(client, "").await;
    type_line(client, "marker");
    let event = session
        .until("the player event", |event| {
            event.kind == EventKind::EVENT_KIND_INPUT
        })
        .await;
    assert_eq!(event.text, "marker");
}

#[tokio::test]
async fn the_two_sides_of_a_talk() {
    let lines = ["Bob pages: hi", "You paged Bob with 'hello'"];
    let (_session, mut client, _held) = on_tabs(&[aria(&lines)], Some(&pages())).await;
    title_is(&client, "pages", "[pages] | [all] Bob").await;
    // The first line makes the tab, so the test waits for the second line too.
    pane_holds(&client, "[pages]", lines[1]).await;
    type_line(&mut client, "/pane-tab-next");
    let pane = title_is(&client, "pages", "[pages] | all [Bob]").await;
    for line in lines {
        assert!(
            pane.iter().any(|row| row.contains(line)),
            "{line}: {pane:?}"
        );
    }
}

#[tokio::test]
async fn a_page_to_several_characters() {
    let lines = [
        "To (Aria, Carol), Bob pages: hi",
        "You paged (carol, bob) with 'yes'",
    ];
    let (_session, mut client, _held) = on_tabs(&[aria(&lines)], Some(&pages())).await;
    title_is(&client, "pages", "[pages] | [all] Carol+Bob").await;
    pane_holds(&client, "[pages]", lines[1]).await;
    type_line(&mut client, "/pane-tab-next");
    let pane = title_is(&client, "pages", "[pages] | all [Carol+Bob]").await;
    let held = pane
        .iter()
        .filter(|row| row.contains("hi") || row.contains("yes"));
    assert_eq!(held.count(), 2, "{pane:?}");
}

#[tokio::test]
async fn a_line_with_no_other_person() {
    let layout = pages_layout(r#"show = ["pages", "main"]"#, &[]);
    let lines = ["A bell rings.", "Bob whispers “hi”"];
    let (_session, client, _held) = on_tabs(&[aria(&lines)], Some(&layout)).await;
    client
        .wait_rows("the whisper in pages", |rows| {
            pane_rows(rows, "[pages]")
                .is_some_and(|pane| pane.iter().any(|row| row.contains("Bob whispers")))
        })
        .await;
    title_is(&client, "pages", "[pages] | [all]").await;
}

#[tokio::test]
async fn one_person_in_two_worlds() {
    let layout = pages_layout(r#"show = ["pages"]"#, &[r#"worlds = ["*"]"#]);
    let worlds = [
        aria(&["Bob pages: hi"]),
        TabWorld {
            world: "beta/bryn",
            lines: &["Bob pages: yo"],
            game: "",
        },
    ];
    let (_session, client, _held) = on_tabs(&worlds, Some(&layout)).await;
    client
        .wait_rows("both tabs", |rows| {
            pane_rows(rows, "[pages]").is_some_and(|pane| {
                let title = &pane[0];
                title.starts_with("[pages] | [all] ")
                    && title.contains("aria:Bob")
                    && title.contains("bryn:Bob")
            })
        })
        .await;
}

#[tokio::test]
async fn a_new_client_makes_the_tabs_from_the_journal() {
    let layout = tab_layout(
        &["output as comms right of main, 40%"],
        &[
            "[outputs.comms]",
            r#"show = ["chan-*"]"#,
            r#"group = "stream""#,
        ],
    );
    let (session, client, _held) = on_tabs(&[aria(&["[Public] Bob: hi"])], Some(&layout)).await;
    title_is(&client, "comms", "[comms] | [all] chan-public").await;
    let second = PtyClient::start(session.server.socket(), session.server.dir().path());
    title_is(&second, "comms", "[comms] | [all] chan-public").await;
}

#[tokio::test]
async fn a_layout_of_an_older_build_keeps_one_log() {
    let (_session, client, _held) = on_tabs(&[aria(&["Bob pages: hi"])], Some(BARE)).await;
    client
        .wait_rows("the page", |rows| {
            rows.iter().any(|row| row.trim() == "Bob pages: hi")
        })
        .await;
    let rows = client.rows();
    assert!(!rows.iter().any(|row| row.contains("[main]")), "{rows:?}");
}

/// A client on `alpha/aria`, whose game sent `lines`, with the layout of [`pages`] and the tab
/// `tab` of `pages` in front after `/pane-tab-next`.
async fn with_tab_in_front(
    lines: &[&str],
    tab: &str,
) -> (Session, PtyClient, (Vec<Listening>, ConfigDir)) {
    with_tab_and_layer(lines, tab, "").await
}

/// As [`with_tab_in_front`], and with `rest` after the layout in `clients/global.toml`.
async fn with_tab_and_layer(
    lines: &[&str],
    tab: &str,
    rest: &str,
) -> (Session, PtyClient, (Vec<Listening>, ConfigDir)) {
    let (session, mut client, held) = on_tabs_with(&[aria(lines)], Some(&pages()), rest).await;
    title_is(&client, "pages", &format!("[pages] | [all] {tab}")).await;
    type_line(&mut client, "/pane-tab-next");
    title_is(&client, "pages", &format!("[pages] | all [{tab}]")).await;
    (session, client, held)
}

#[tokio::test]
async fn a_reply_to_one_person() {
    let (mut session, mut client, _held) = with_tab_in_front(&["Bob pages: hi"], "Bob").await;
    type_line(&mut client, "/pane-tab-send see you");
    let event = session
        .until("the reply", |event| {
            event.kind == EventKind::EVENT_KIND_INPUT
        })
        .await;
    assert_eq!(
        (event.world.as_str(), event.text.as_str()),
        ("alpha/aria", "page Bob=see you")
    );
    editor_holds(&client, "").await;
}

#[tokio::test]
async fn a_key_sends_a_text() {
    let keys = "[keys]\n\"f6\" = \"pane-tab-send see you\"\n";
    let (mut session, mut client, _held) =
        with_tab_and_layer(&["Bob pages: hi"], "Bob", keys).await;
    // The key F6, as the terminal sends it.
    client.send(b"\x1b[17~");
    let event = session
        .until("the page of the key", |event| {
            event.kind == EventKind::EVENT_KIND_INPUT
        })
        .await;
    assert_eq!(
        (event.world.as_str(), event.text.as_str()),
        ("alpha/aria", "page Bob=see you")
    );
}

/// A client on `alpha/aria` with the panes `chat` and `dm`, each with two tabs beside `all`, and
/// with the lines `keys` in the table `[keys]` of `clients/global.toml`.
async fn with_chat_and_dm(keys: &str) -> (Session, PtyClient, (Vec<Listening>, ConfigDir)) {
    let layout = tab_layout(
        &[
            "output as chat right of main, 60%",
            "output as dm below chat",
        ],
        &[
            "[outputs.chat]",
            r#"show = ["chan-*"]"#,
            r#"group = "stream""#,
            "[outputs.dm]",
            r#"show = ["pages"]"#,
            r#"group = "player""#,
        ],
    );
    let lines = [
        "[Public] Bob: hi",
        "[Weather] Ann: rain",
        "Bob pages: hi",
        "Carol pages: yo",
    ];
    let rest = format!("[keys]\n{keys}");
    let (session, client, held) = on_tabs_with(&[aria(&lines)], Some(&layout), &rest).await;
    title_is(&client, "chat", "[chat] | [all] chan-public chan-weather").await;
    title_is(&client, "dm", "[dm] | [all] Bob Carol").await;
    (session, client, held)
}

#[tokio::test]
async fn a_pair_of_keys_for_each_pane() {
    let keys = "\"alt+n\" = \"pane-tab-next dm\"\n\"alt+p\" = \"pane-tab-prev dm\"\n";
    let (_session, mut client, _held) = with_chat_and_dm(keys).await;
    // Alt and a letter, as the terminal sends it.
    for (key, title) in [
        (b"\x1bn", "[dm] | all [Bob] Carol"),
        (b"\x1bp", "[dm] | [all] Bob Carol"),
        (b"\x1bp", "[dm] | all Bob [Carol]"),
    ] {
        client.send(key);
        title_is(&client, "dm", title).await;
    }
    title_is(&client, "chat", "[chat] | [all] chan-public chan-weather").await;
}

#[tokio::test]
async fn a_layer_turns_a_default_key_off() {
    let (_session, mut client, _held) = with_chat_and_dm("\"alt+period\" = \"none\"\n").await;
    // Alt+period would put `chan-public` in front, and Alt+comma would then go back to `all`.
    client.send(b"\x1b.");
    client.send(b"\x1b,");
    title_is(&client, "chat", "[chat] | all chan-public [chan-weather]").await;
}

#[tokio::test]
async fn a_reply_to_two_persons() {
    let (mut session, mut client, _held) =
        with_tab_in_front(&["To (Aria, Jo Ann), Bob pages: hi"], "Jo Ann+Bob").await;
    type_line(&mut client, "/pane-tab-send :waves");
    let event = session
        .until("the reply", |event| {
            event.kind == EventKind::EVENT_KIND_INPUT
        })
        .await;
    // The input script `mux-page` of the type writes the list in the form of the game.
    assert_eq!(event.text, "page \"Jo Ann\" Bob=:waves");
}

#[tokio::test]
async fn a_reply_goes_to_the_world_of_the_tab() {
    let layout = pages_layout(r#"show = ["pages"]"#, &[r#"worlds = ["*"]"#]);
    let worlds = [
        aria(&[]),
        TabWorld {
            world: "beta/bryn",
            lines: &["Bob pages: hi"],
            game: "",
        },
    ];
    let (mut session, mut client, _held) = on_tabs(&worlds, Some(&layout)).await;
    // The shared pane can show its tab before the first list of the worlds, which gives the current
    // world and the page forms.
    client
        .wait_top("the current world", |top| top.contains("[alpha/aria]"))
        .await;
    title_is(&client, "pages", "[pages] | [all] bryn:Bob").await;
    type_line(&mut client, "/pane-tab-next");
    title_is(&client, "pages", "[pages] | all [bryn:Bob]").await;
    type_line(&mut client, "/pane-tab-send hi");
    let event = session
        .until("the reply", |event| {
            event.kind == EventKind::EVENT_KIND_INPUT
        })
        .await;
    assert_eq!(
        (event.world.as_str(), event.text.as_str()),
        ("beta/bryn", "page Bob=hi")
    );
}

/// Types `text`, and waits for a row that holds `warning` and for the editor that keeps the text,
/// which the hint of an argument can follow. Then asserts that the server records no player event
/// of the reply.
async fn refused(session: &mut Session, client: &mut PtyClient, text: &str, warning: &str) {
    type_line(client, text);
    client
        .wait_rows(&format!("the warning {warning}"), |rows| {
            rows.iter().any(|row| row.contains(warning))
        })
        .await;
    client
        .wait_rows("the editor", |rows| {
            editor_rows(rows, 1)[0].starts_with(text)
        })
        .await;
    first_input_is_the_marker(session, client).await;
}

#[tokio::test]
async fn a_reply_in_the_tab_all() {
    let (mut session, mut client, _held) =
        on_tabs(&[aria(&["Bob pages: hi"])], Some(&pages())).await;
    title_is(&client, "pages", "[pages] | [all] Bob").await;
    refused(&mut session, &mut client, "/pane-tab-send hi", "tab all").await;
}

#[tokio::test]
async fn a_reply_with_no_pane_of_persons() {
    let (mut session, mut client, _held) = on_tabs(&[aria(&["Bob pages: hi"])], None).await;
    client
        .wait_rows("the page", |rows| {
            rows.iter().any(|row| row.trim() == "Bob pages: hi")
        })
        .await;
    refused(
        &mut session,
        &mut client,
        "/pane-tab-send hi",
        r#"group = "player""#,
    )
    .await;
}

#[tokio::test]
async fn a_reply_with_two_panes_of_persons() {
    let layout = tab_layout(
        &[
            "output as pages right of main, 40%",
            "output as talk below pages",
        ],
        &[
            "[outputs.pages]",
            r#"show = ["pages"]"#,
            r#"group = "player""#,
            "[outputs.talk]",
            r#"show = ["pages"]"#,
            r#"group = "player""#,
        ],
    );
    let (mut session, mut client, _held) =
        on_tabs(&[aria(&["Bob pages: hi"])], Some(&layout)).await;
    title_is(&client, "talk", "[talk] | [all] Bob").await;
    refused(
        &mut session,
        &mut client,
        "/pane-tab-send hi",
        "pages and talk",
    )
    .await;
}

#[tokio::test]
async fn a_reply_on_a_world_with_no_page_form() {
    let world = TabWorld {
        game: "[names]\nreply = \"\"\n",
        ..aria(&["Bob pages: hi"])
    };
    let (mut session, mut client, _held) = on_tabs(&[world], Some(&pages())).await;
    title_is(&client, "pages", "[pages] | [all] Bob").await;
    type_line(&mut client, "/pane-tab-next");
    title_is(&client, "pages", "[pages] | all [Bob]").await;
    refused(
        &mut session,
        &mut client,
        "/pane-tab-send hi",
        "names.reply",
    )
    .await;
}

#[tokio::test]
async fn a_reply_with_no_text() {
    let (mut session, mut client, _held) = with_tab_in_front(&["Bob pages: hi"], "Bob").await;
    refused(
        &mut session,
        &mut client,
        "/pane-tab-send",
        "pane-tab-send needs",
    )
    .await;
}

// The keys that leave arrange mode.

/// A table `[keys.arrange]` that leaves no key for save, cancel or quit.
const NO_LEAVE_KEY: &str = "[keys.arrange]\n\"ctrl+s\" = \"none\"\n\"esc\" = \"none\"\n\"ctrl+c\" = \"none\"\n\"ctrl+d\" = \"none\"\n";

/// Esc in the CSI form of the kitty keyboard protocol, so that it and a letter after it cannot
/// arrive as Alt and that letter.
const ESC: &[u8] = b"\x1b[27u";

/// Presses Alt+L and waits for the last row of arrange mode.
async fn start_arrange(client: &mut PtyClient) {
    client.send(b"\x1bl");
    wait_row(client, 24, "the last row of arrange mode", |row| {
        row.starts_with(" ARRANGE ")
    })
    .await;
}

/// Whether a warning line of `rows` names `keys.arrange`.
fn warns_of_the_arrange_keys(rows: &[String]) -> bool {
    rows.iter()
        .any(|row| starts_a_warning(row) && row.contains("keys.arrange"))
}

/// The table and the entries that leave arrange mode, which the warning names.
const LEAVE_ENTRIES: &[&str] = &[
    "keys.arrange",
    "arrange-save",
    "arrange-cancel",
    "client-quit",
];

#[tokio::test]
async fn no_key_leaves_the_mode() {
    let layer = format!("{NO_LEAVE_KEY}\"x\" = \"arrange-hide\"\n");
    let (_session, mut client, _config) = with_layer(&["alpha/aria"], &layer).await;
    wait_notice(&client, LEAVE_ENTRIES).await;
    assert!(
        warns_of_the_arrange_keys(&client.rows()),
        "{}",
        client.contents()
    );
    start_arrange(&mut client).await;
    client.send(b"a");
    wait_row(&client, 24, "the pick of the tabs", |row| {
        row.starts_with(" A tabs ")
    })
    .await;
    // The table is refused, so `x` hides nothing and the first Esc only drops the pick. With
    // the table in use, `x` hides the tabs and this Esc does nothing.
    client.send(b"x");
    client.send(ESC);
    wait_row(&client, 24, "the mode with no pick", |row| {
        row.starts_with(" ARRANGE ")
    })
    .await;
    assert!(
        client.rows()[0].contains("[alpha/aria]"),
        "{}",
        client.contents()
    );
    client.send(ESC);
    wait_row(&client, 24, "the end of arrange mode", |row| {
        !row.contains("ARRANGE")
    })
    .await;
}

#[tokio::test]
async fn one_key_is_enough() {
    let (_session, mut client, _config) = with_layer(
        &["alpha/aria"],
        "[keys.arrange]\n\"ctrl+s\" = \"none\"\n\"esc\" = \"none\"\n",
    )
    .await;
    // The client applied the configuration before its first frame. The test reads the screen
    // now, because the frame of arrange mode covers the status column of a warning line.
    assert!(
        !warns_of_the_arrange_keys(&client.rows()),
        "{}",
        client.contents()
    );
    start_arrange(&mut client).await;
    // Esc does nothing, so the mode is still on and `a` picks the tabs.
    client.send(ESC);
    client.send(b"a");
    wait_row(&client, 24, "the pick of the tabs", |row| {
        row.starts_with(" A tabs ")
    })
    .await;
}

#[tokio::test]
async fn a_wheel_step_is_enough() {
    let layer = format!("{NO_LEAVE_KEY}\"wheel-down\" = \"arrange-cancel\"\n");
    let (_session, mut client, _config) = with_layer(&["alpha/aria"], &layer).await;
    start_arrange(&mut client).await;
    client.send(&mouse("wheel-down", 10, 10));
    wait_row(&client, 24, "the end of arrange mode", |row| {
        !row.contains("ARRANGE")
    })
    .await;
    assert!(
        !warns_of_the_arrange_keys(&client.rows()),
        "{}",
        client.contents()
    );
}

#[tokio::test]
async fn a_new_configuration_with_a_good_keymap() {
    let layer = format!("{NO_LEAVE_KEY}\"x\" = \"arrange-hide\"\n");
    let (session, mut client, config) = with_layer(&["alpha/aria"], &layer).await;
    wait_notice(&client, LEAVE_ENTRIES).await;
    write_layer(
        &config,
        "clients/global.toml",
        "[keys.arrange]\n\"x\" = \"arrange-hide\"\n",
    );
    // The notice of this bad file shows when the client applied the new configuration.
    write_layer(&config, "clients/devices/laptop.toml", "colour = \"red\"\n");
    reload(session.server.socket()).await;
    wait_notice(&client, &["clients/devices/laptop.toml", "colour"]).await;
    start_arrange(&mut client).await;
    client.send(b"ax");
    wait_row(&client, 1, "the output on the first row", |row| {
        !row.contains("alpha/aria]")
    })
    .await;
}

#[tokio::test]
async fn no_background_in_arrange_mode() {
    let (_session, mut client, _config) = themed(&["alpha/aria"], None, TRUECOLOR).await;
    start_arrange(&mut client).await;
    client.send(b"b");
    wait_row(&client, 24, "the pick of the output", |row| {
        row.starts_with(" B main ")
    })
    .await;
    assert_eq!(
        grounds(&client),
        (vec![], vec![0, 22]),
        "{}",
        client.contents()
    );
}

/// Two options of telnet that no client knows. The refusal of the second one says that the
/// session took each byte before it.
const UNKNOWN_OPTIONS: [u8; 2] = [98, 99];

/// Shows `alpha/aria`, whose game sends `text` and then `keepalive` in a later read. Gives the
/// last row of the pane after the client handled each event of `alpha/aria`: the game of
/// `beta/bryn` then sends a line, and the client shows the mark of that line.
async fn last_row_after(text: &[u8], keepalive: &[u8]) -> String {
    let refused = |script: Script| {
        UNKNOWN_OPTIONS.into_iter().fold(script, |script, option| {
            script.send([IAC, DO, option]).wait_for([IAC, WONT, option])
        })
    };
    // The lines before `text` fill the pane, so its last row holds the newest line.
    let lines = "a line\r\n".repeat(24);
    let start = Script::new().wait_for("go\r\n").send(lines).send(text);
    let script = refused(start).send(keepalive);
    let aria = ScriptedGame::new(refused(script));
    let bryn = ScriptedGame::new(Script::new().wait_for("go\r\n").send("Cato nods.\r\n"));
    let (on_alpha, on_beta) = (aria.listen().await.unwrap(), bryn.listen().await.unwrap());
    let conf = ConfigDir::tcp_world(on_alpha.addr().port(), "autoconnect = true\n")
        .file(
            "games/beta.toml",
            &game_file("127.0.0.1", on_beta.addr().port(), ""),
        )
        .file("characters/beta/bryn.toml", "autoconnect = true\n");
    let session = Session::start(ServerBuilder::new().arg("--config").arg(conf.path())).await;
    let client = PtyClient::start(session.server.socket(), session.server.dir().path());
    client
        .wait_top("both worlds with no mark", |top| {
            top.trim_end() == "[alpha/aria] beta/bryn"
        })
        .await;
    for world in TWO_WORLDS {
        session.server.up(world).await;
    }
    let server = session.server.client();
    server.send_text("alpha/aria", "go").await.unwrap();
    let second = [IAC, WONT, UNKNOWN_OPTIONS[1]];
    let answered = aria.wait_reads(|connections| {
        connections.iter().any(|reads| {
            let bytes: Vec<u8> = reads.iter().flat_map(|(_, read)| read.clone()).collect();
            bytes.windows(3).filter(|part| *part == second).count() == 2
        })
    });
    wait_until(BOUND, "the answers after the keepalive", answered).await;
    server.send_text("beta/bryn", "go").await.unwrap();
    client
        .wait_top("the mark of beta/bryn", |top| top.contains('*'))
        .await;
    let rows = client.rows();
    // The editor and the rule above it are below the pane.
    let below = BELOW_THE_EDITOR + 2;
    // The full pane shows its scroll bar in the last column.
    let row = &rows[rows.len() - below - 1];
    support::pane_text(row)
        .trim_end_matches(['║', ' '])
        .to_owned()
}

#[tokio::test]
async fn a_keepalive_after_a_line_keeps_the_last_row() {
    assert_eq!(
        last_row_after(b"Bryn waves.\r\n", b"\x1b[0m").await,
        "Bryn waves."
    );
}

#[tokio::test]
async fn a_keepalive_after_a_prompt_keeps_the_last_row() {
    let prompt = [b"HP 10> ".as_slice(), &[IAC, GA]].concat();
    let keepalive = [b"\x1b[0m".as_slice(), &[IAC, GA]].concat();
    assert_eq!(last_row_after(&prompt, &keepalive).await, "HP 10>");
}

#[tokio::test]
async fn save_as_from_arrange_mode() {
    let (session, mut client, config) = with_layer(&["alpha/aria"], "").await;
    start_arrange(&mut client).await;
    client.send(b"a-");
    wait_row(&client, 1, "the output on the first row", |row| {
        !row.contains("alpha/aria]")
    })
    .await;
    after_save(
        &session,
        &mut client,
        b"wevening\r",
        "the layout of the device",
        |shown| has_config_line(shown, "layout = \"evening\" # clients/devices/laptop.toml"),
    )
    .await;
    assert_eq!(
        place_of(config.path(), "evening"),
        ["output", "editor below main", "statusline below editor"]
    );
}

#[tokio::test]
async fn a_rename_from_the_shell() {
    let lines = [
        "output",
        "editor below main",
        "output as main-2 right of main",
    ];
    let side = rule("side", "pattern = '^You say, '\nstream = \"main-2\"");
    let (session, mut client, _config) = with_rules(&["alpha/aria"], &lines, &side).await;
    client.send(b"hi\r");
    client
        .wait_rows("the line in the pane of main-2", |rows| {
            packed(&sides(rows).1).contains("Yousay,\"hi\"")
        })
        .await;
    let url = server_url(session.server.socket());
    let output = support::mu_async(
        &[
            "layout",
            "block-rename",
            "mine",
            "main-2",
            "channels",
            "--server",
            &url,
        ],
        &[],
    )
    .await;
    assert!(output.status.success(), "{}", support::stderr(&output));
    client
        .wait_rows("the line in the pane of channels", |rows| {
            let right = packed(&sides(rows).1);
            right.contains("[channels]") && right.contains("Yousay,\"hi\"")
        })
        .await;
}

#[tokio::test]
async fn a_date_row_from_an_old_journal() {
    let server = ServerBuilder::new().fake_worlds(&["alpha/aria"]);
    // 2026-12-26 04:30 and 05:30 in UTC, which are 23:30 and 00:30 in New York.
    write_old_lines(
        &server.dir().join("j.db"),
        "alpha/aria",
        &[
            ("The lamp goes out.", 1_798_259_400),
            ("A clock strikes.", 1_798_263_000),
        ],
    );
    let dir = server.dir().to_owned();
    let session = Session::start(server.journal_in(&dir)).await;
    let mut client = PtyClient::start_args(
        session.server.socket(),
        &dir,
        Answers::Default,
        &[],
        &[("TZ", Some("America/New_York".as_ref()))],
    );
    client
        .wait_rows("the date between the two lines", |rows| {
            rows.windows(3).any(|rows| {
                rows[0].contains("The lamp goes out.")
                    && rows[1].contains("── Sat 26 Dec ─")
                    && rows[2].contains("A clock strikes.")
            })
        })
        .await;
    // Ctrl+F opens the search view, and the query leaves only the second line.
    client.send(b"\x06");
    wait_text(&client, "Search: alpha/aria").await;
    client.send(b"clock strikes");
    client
        .wait_rows("the time of the line in the same zone", |rows| {
            let view = rows.iter().any(|row| row.contains("Search: alpha/aria"));
            view && rows.iter().any(|row| row.contains("2026-12-26 00:30"))
        })
        .await;
}
