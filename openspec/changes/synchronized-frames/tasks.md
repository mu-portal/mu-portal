# Tasks

## 1. Synchronized frames

- [x] 1.1 Read the proposal of mode 2026 (the gist of Christian Parpart) for what a terminal does with an unknown mode and with a held update, before the work depends on it. Make sure that the design states the facts as the proposal gives them. Verify with `rg -n 2026 openspec/changes/synchronized-frames/design.md`. Covers: none
- [x] 1.2 Write the tests of each scenario and see them fail: `a_scroll_is_one_synchronized_update` and `mode_2026_at_exit` in `crates/mu-cli/tests/client.rs`, `a_frame_is_one_synchronized_update`, `a_failed_frame_still_ends`, `a_failed_begin_still_ends` and `leave_turns_off_mode_2026_first` in `crates/mu-tui/tests/screen.rs`, and the byte check of the two tests of no frame after the panic hook in `crates/mu-tui/tests/send.rs`. Make sure that each new test fails for the missing mode. Verify with `cargo nextest run -p mu-tui --test screen --test send --locked`. Covers: Each frame is one synchronized update; The client restores the terminal
- [x] 1.3 Frame each draw with mode 2026 in `draw_frame`, and turn the mode off first in `leave`. Make sure that the tests pass. Verify with `cargo nextest run -p mu-tui --test screen --test send --locked && cargo nextest run -p mu-cli --test client --locked`. Covers: Each frame is one synchronized update; The client restores the terminal
- [x] 1.4 Say it in `docs/src/content/docs/architecture/terminal-client.mdx`, then make sure that the site builds. Verify with `mise run docs:check`. Covers: none
- [ ] 1.5 Run every check of the workspace and make sure that it passes. Verify with `mise run check`. Covers: none
