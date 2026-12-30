//! The cell size in pixels from the window size, the result of a step with its restore, the
//! sequences of the restore and the synchronized update of each frame.

use std::io::{self, ErrorKind, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use futures::FutureExt as _;
use mu_config::pattern::{Guard as _, Ran, Watch};
use mu_model::Panic;
use mu_tui::draw_frame;
use mu_tui::links::Links;
use mu_tui::screen::{Restore, cell_pixels, chain_panic_hook, finish};
use ratatui::Terminal;
use ratatui::backend::WindowSize;
use ratatui::layout::Size;
use support::{Msg, Recorder, start, update, world_of};

mod support;

fn window(cells: (u16, u16), pixels: (u16, u16)) -> WindowSize {
    WindowSize {
        columns_rows: Size::new(cells.0, cells.1),
        pixels: Size::new(pixels.0, pixels.1),
    }
}

#[test]
fn cell_is_the_window_over_its_cells() {
    assert_eq!(
        cell_pixels(&window((80, 24), (800, 480))),
        Some(Size::new(10, 20))
    );
}

#[test]
fn no_pixel_size_gives_no_cell() {
    let sizes = [
        window((80, 24), (0, 0)),
        window((80, 24), (800, 0)),
        window((0, 0), (800, 480)),
    ];
    assert_eq!(sizes.map(|size| cell_pixels(&size)), [None; 3]);
}

fn error(kind: ErrorKind, text: &str) -> io::Error {
    io::Error::new(kind, text.to_owned())
}

#[test]
fn both_errors_keep_the_first() {
    let result = finish::<()>(
        Err(error(ErrorKind::BrokenPipe, "read failed")),
        Err(error(ErrorKind::PermissionDenied, "restore failed")),
    );
    let error = result.unwrap_err();
    assert_eq!(
        (error.kind(), error.to_string()),
        (
            ErrorKind::BrokenPipe,
            "read failed (the restore also failed: restore failed)".to_owned()
        )
    );
}

#[test]
fn read_error_alone() {
    let result = finish::<()>(Err(error(ErrorKind::BrokenPipe, "read failed")), Ok(()));
    let error = result.unwrap_err();
    assert_eq!(
        (error.kind(), error.to_string()),
        (ErrorKind::BrokenPipe, "read failed".to_owned())
    );
}

#[test]
fn restore_error_alone() {
    let result = finish(
        Ok(7),
        Err(error(ErrorKind::PermissionDenied, "restore failed")),
    );
    let error = result.unwrap_err();
    assert_eq!(
        (error.kind(), error.to_string()),
        (ErrorKind::PermissionDenied, "restore failed".to_owned())
    );
}

#[test]
fn both_ok() {
    assert_eq!(finish(Ok(7), Ok(())).unwrap(), 7);
}

/// The bytes that `leave` writes for `restore`.
fn left(restore: &mu_tui::screen::Restore) -> String {
    let mut out = Vec::new();
    mu_tui::screen::leave(&mut out, restore).unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn enter_turns_on_bracketed_paste() {
    let mut out = Vec::new();
    mu_tui::screen::enter(&mut out, &mu_tui::screen::Restore::default()).unwrap();
    assert!(String::from_utf8(out).unwrap().contains("\x1b[?2004h"));
}

#[test]
fn leave_turns_off_bracketed_paste() {
    assert!(left(&mu_tui::screen::Restore::default()).contains("\x1b[?2004l"));
}

#[test]
fn the_focus_report_goes_on_and_off() {
    let restore = Restore::default();
    let mut out = Vec::new();
    mu_tui::screen::report_focus(&mut out, &restore).unwrap();
    assert_eq!(out, b"\x1b[?1004h");
    assert!(left(&restore).contains("\x1b[?1004l"));
    // The panic hook leaves the screen after the record of its panic, and no mode comes later.
    let restore = Restore::default();
    restore.note_panic();
    assert!(left(&restore).contains("\x1b[?1004l"));
    let mut out = Vec::new();
    assert!(mu_tui::screen::report_focus(&mut out, &restore).is_err());
    assert_eq!(out, b"");
}

#[test]
fn leave_pops_the_keyboard_flag_only_after_a_push() {
    assert!(!left(&mu_tui::screen::Restore::default()).contains("\x1b[<1u"));
    let restore = mu_tui::screen::Restore::default();
    let mut out = Vec::new();
    mu_tui::screen::push_keyboard_flag(&mut out, &restore).unwrap();
    assert_eq!(out, b"\x1b[>1u");
    let left = left(&restore);
    let (pop, screen) = (left.find("\x1b[<1u"), left.find("\x1b[?1049l"));
    assert!(pop.is_some() && pop < screen, "{left:?}");
}

#[test]
fn leave_turns_off_mode_2027_only_when_asked() {
    assert!(!left(&mu_tui::screen::Restore::default()).contains("\x1b[?2027l"));
    let restore = mu_tui::screen::Restore::default();
    restore.set_grapheme_mode(true);
    assert!(left(&restore).contains("\x1b[?2027l"));
}

#[test]
fn enter_and_leave_set_and_clear_any_motion() {
    let mut out = Vec::new();
    mu_tui::screen::enter(&mut out, &mu_tui::screen::Restore::default()).unwrap();
    let entered = String::from_utf8(out).unwrap();
    let left = left(&mu_tui::screen::Restore::default());
    assert_eq!(
        (
            entered.contains("\x1b[?1003h"),
            left.contains("\x1b[?1003l")
        ),
        (true, true)
    );
}

#[test]
fn a_second_leave_writes_nothing() {
    let restore = mu_tui::screen::Restore::default();
    mu_tui::screen::push_keyboard_flag(&mut Vec::new(), &restore).unwrap();
    let first = left(&restore);
    assert_eq!(
        (first.contains("\x1b[?1049l"), left(&restore)),
        (true, String::new())
    );
}

/// A terminal whose each write fails.
struct Broken;

impl Write for Broken {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::other("the terminal is gone"))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_failed_leave_counts_as_no_leave() {
    let restore = Restore::default();
    let failed = mu_tui::screen::leave(&mut Broken, &restore);
    assert_eq!(
        (failed.is_err(), left(&restore).contains("\x1b[?1049l")),
        (true, true)
    );
}

#[test]
fn no_mode_after_the_panic_hook() {
    let restore = Restore::default();
    restore.note_panic();
    let mut out = Vec::new();
    let entered = mu_tui::screen::enter(&mut out, &restore);
    let pushed = mu_tui::screen::push_keyboard_flag(&mut out, &restore);
    assert_eq!(
        (entered.is_err(), pushed.is_err(), out),
        (true, true, Vec::new())
    );
}

#[test]
fn the_hook_marks_first_and_ends_last() {
    let restore = Arc::new(Restore::default());
    // The hook before the chain stands for the hook of termina and the message of the panic.
    let seen = Arc::new(Mutex::new(None));
    std::panic::set_hook(Box::new({
        let (seen, restore) = (Arc::clone(&seen), Arc::clone(&restore));
        move |_| {
            let ended = restore.hook_ended().now_or_never().is_some();
            *seen.lock().unwrap() = Some((restore.panicked(), ended));
        }
    }));
    chain_panic_hook(&restore);
    let _ = std::thread::spawn(|| panic!("a task that panics")).join();
    let _ = std::panic::take_hook();
    let ended = restore.hook_ended().now_or_never().is_some();
    assert_eq!(
        (*seen.lock().unwrap(), ended),
        (Some((Some(Panic::Task), false)), true)
    );
}

/// A match that panics under the guard of the client.
fn a_match_that_panics() {
    let timed = Watch.run("me", || -> Result<(), _> { panic!("a match that panics") });
    assert!(matches!(timed.ran, Ran::Panicked(_)));
}

#[test]
fn a_panic_in_a_match_runs_no_hook() {
    let restore = Arc::new(Restore::default());
    let ran = Arc::new(AtomicBool::new(false));
    std::panic::set_hook(Box::new({
        let ran = Arc::clone(&ran);
        move |_| ran.store(true, Ordering::Relaxed)
    }));
    chain_panic_hook(&restore);
    a_match_that_panics();
    let _ = std::panic::take_hook();
    assert_eq!(
        (ran.load(Ordering::Relaxed), restore.panicked()),
        (false, None)
    );
}

#[test]
fn a_panic_after_a_match_runs_the_hook() {
    let restore = Arc::new(Restore::default());
    let ran = Arc::new(AtomicBool::new(false));
    std::panic::set_hook(Box::new({
        let ran = Arc::clone(&ran);
        move |_| ran.store(true, Ordering::Relaxed)
    }));
    chain_panic_hook(&restore);
    let _ = std::thread::spawn(|| {
        a_match_that_panics();
        panic!("a task that panics")
    })
    .join();
    let _ = std::panic::take_hook();
    assert_eq!(
        (ran.load(Ordering::Relaxed), restore.panicked()),
        (true, Some(Panic::Task))
    );
}

#[test]
fn leave_closes_a_link_before_it_leaves_the_screen() {
    let left = left(&Restore::default());
    let (close, screen) = (left.find("\x1b]8;;\x1b\\"), left.find("\x1b[?1049l"));
    assert!(close.is_some() && close < screen, "{left:?}");
}

#[test]
fn leave_turns_off_mode_2026_first() {
    assert!(left(&Restore::default()).starts_with("\x1b[?2026l"));
}

/// The result and the log of one frame of a client with the world `alpha/aria`, whose editor
/// holds the cursor, on a terminal of 80 by 24 that `refuse` sets up.
fn one_frame(refuse: impl FnOnce(&mut Recorder)) -> (Result<(), String>, Vec<String>) {
    let mut model = start("laptop", mu_proto::GetClientConfigResponse::default(), 0);
    update(&mut model, Msg::Listed(Ok(vec![world_of("alpha/aria")])));
    let mut recorder = Recorder::new(80, 24);
    refuse(&mut recorder);
    let mut terminal = Terminal::new(Links::new(recorder)).unwrap();
    let drawn = draw_frame(&mut terminal, &mut model, &Restore::default());
    (
        drawn.map_err(|error| error.to_string()),
        terminal.backend().inner().log.clone(),
    )
}

const BEGIN: &str = "write \\x1b[?2026h";
const END: &str = "write \\x1b[?2026l";

#[test]
fn a_frame_is_one_synchronized_update() {
    let (drawn, log) = one_frame(|_| ());
    let cursor = log
        .iter()
        .rposition(|event| event.starts_with("move cursor"));
    let end = log.iter().position(|event| event == END);
    assert_eq!(
        (
            drawn,
            &log[..3],
            cursor.is_some() && cursor < end,
            &log[log.len() - 2..]
        ),
        (
            Ok(()),
            &[BEGIN, "flush", "cells"].map(str::to_owned)[..],
            true,
            &[END, "flush"].map(str::to_owned)[..]
        ),
        "{log:#?}"
    );
}

#[test]
fn a_failed_frame_still_ends() {
    let (drawn, log) = one_frame(|recorder| recorder.refuses_cells = true);
    assert_eq!(
        (drawn, log),
        (
            Err("the terminal refused the cells".to_owned()),
            [BEGIN, "flush", "cells", END, "flush"]
                .map(str::to_owned)
                .to_vec()
        )
    );
}

#[test]
fn a_failed_begin_still_ends() {
    let (drawn, log) = one_frame(|recorder| recorder.refuses_flush = true);
    assert_eq!(
        (drawn, log),
        (
            Err(
                "the terminal refused the flush (the restore also failed: the terminal refused \
                 the flush)"
                    .to_owned()
            ),
            [BEGIN, "flush", END, "flush"].map(str::to_owned).to_vec()
        )
    );
}
