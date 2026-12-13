# Design

## Context

`draw_frame` in `crates/mu-tui/src/run.rs` calls `Terminal::draw` of ratatui. ratatui writes the changed cells, then calls `show_cursor` and `set_cursor_position` of the backend. In `ratatui-termina`, each of these two calls flushes on its own. The termina writer is a `BufWriter` of 4096 bytes, so a large frame also goes out in parts. `leave` in `crates/mu-tui/src/screen.rs` restores the terminal on exit, and the panic hook of termina calls the same `leave` with a new handle of the terminal.

## Goals / Non-Goals

**Goals:** the terminal shows one finished frame, with the cursor in its place, and never a part of one.

**Non-Goals:** a fallback for a terminal without mode 2026, and a change to ratatui or termina.

## Decisions

### D1: draw_frame frames the draw with mode 2026
After the check of the panic hook, `draw_frame` writes ESC `[?2026h` to the backend and flushes it. It then calls `Terminal::draw`, and after it writes ESC `[?2026l` and flushes, also when the begin or the draw failed. `finish` joins the two results. The backend of `draw_frame` must also be `io::Write`, which `TerminaBackend` is. The sequence comes from `DecPrivateModeCode::SynchronizedOutput` of termina, through `private_mode` of `screen.rs`. Alternative: a frame in the event loop around `draw_frame`. Rejected, because the check of the panic hook must come before the first byte.

### D2: The begin is flushed at once
If `view` panics, the hook writes the restore through its own handle. Bytes still in the `BufWriter` reach the terminal after it, when the writer drops. A begin that waited in the buffer could then set the mode again on the main screen. A flush of the begin puts it before any restore. Alternative: no flush, one write less. Rejected for that reason.

### D3: leave turns off mode 2026 first
`leave` writes ESC `[?2026l` before each other sequence, with no flag in `Restore`. The terminal then shows the rest of the restore at once, and a failed write later in `leave` does not leave the mode on. Alternative: a flag that records a frame in progress. Rejected, because a terminal ignores the reset of a mode that is off, and the flag adds state that the hook must read.

## Risks / Trade-offs

- [A terminal that does not know mode 2026 prints the sequence] → A terminal that follows the DEC rules ignores a set or reset of a private mode that it does not know. The proposal of mode 2026 offers a DECRQM query to detect the mode, but it does not require one.
- [Two extra writes for each frame] → Frames come at the rate of messages, and the catch-up draws no frame.
- [A terminal ends a held update after a time limit of its own] → The proposal of mode 2026 sets no time limit, and it says that a short one is no worse than no mode. A frame of the client is written in one pass, with no wait inside it.

## Requirement map

| Requirement | Decision |
|---|---|
| Each frame is one synchronized update | D1, D2 |
| The client restores the terminal | D3 |

## Reuse

- The sequences follow `private_mode` and `MOUSE` of `crates/mu-tui/src/screen.rs`, with `DecPrivateModeCode::SynchronizedOutput` of termina.
- The join of the draw and the end follows `finish` of `crates/mu-tui/src/screen.rs`.
- The recording backend of the tests wraps `TestBackend` of ratatui, in `crates/mu-tui/tests/support/mod.rs`.
- The test on the binary follows `bracketed_paste_at_the_start_and_at_exit` of `crates/mu-cli/tests/client.rs`.

## Invariants

- I1: No cursor move and no show of the cursor reach the terminal outside a synchronized update. Enforced: `crates/mu-tui/src/run.rs`. Test: `crates/mu-cli/tests/client.rs` `a_scroll_is_one_synchronized_update`.
- I2: Each ESC `[?2026h` that the client writes has an ESC `[?2026l` after it, on success, on a failed frame and on exit. Enforced: `crates/mu-tui/src/run.rs` and `crates/mu-tui/src/screen.rs`. Test: `crates/mu-tui/tests/screen.rs` `a_failed_frame_still_ends`, `a_failed_begin_still_ends` and `leave_turns_off_mode_2026_first`.

## Not covered

- A terminal that does not know mode 2026: it can still show the cursor between the writes of a frame, because ratatui shows the cursor before it moves it.
- A write error of the terminal in the middle of a frame: the end then likely fails too, and the exit or the hook writes it again.
- The images and the clipboard writes between frames: they do not move the cursor of the editor.
