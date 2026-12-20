# Tasks

## 1. The rule of news in the core

- [x] 1.1 Add the tests of the mark in `crates/mu-model/tests/unseen.rs`, one for each scenario of "A shown line gives the unseen mark": `a_shown_line_marks`, `a_line_of_the_current_world_does_not_mark`, `a_shown_line_of_another_stream_marks`, `a_line_that_no_output_shows_does_not_mark`, `a_line_that_an_omit_hides_does_not_mark`, `a_line_with_a_bad_stream_name_marks`, `a_shown_line_of_a_quiet_stream_does_not_mark`, `a_line_of_a_quiet_and_a_loud_stream_marks`, `a_line_that_only_an_output_of_all_worlds_shows_marks`, `a_prompt_with_text_marks`, `an_empty_prompt_does_not_mark`, `a_prompt_of_only_a_color_code_does_not_mark`, `a_prompt_that_no_output_shows_does_not_mark`, `a_prompt_that_only_an_output_of_all_worlds_shows_does_not_mark`, `a_custom_event_that_an_output_shows_marks`, `a_custom_event_that_no_output_shows_does_not_mark` and `the_echo_of_a_script_marks`. Before it gives the event, each test reads the current world and makes sure that the world has no mark. Make sure that the tests that expect no mark fail on the code before the fix. Verify with `cargo nextest run -p mu-model --test unseen --locked`. Covers: A shown line gives the unseen mark; The mark reads the streams as the outputs show them; A prompt with no visible text gives no unseen mark; The current world never gets the unseen mark
- [x] 1.2 Add the tests of "Other events give no unseen mark" to the same file: `a_connect_does_not_mark`, `a_login_does_not_mark`, `a_message_does_not_mark`, `a_script_error_does_not_mark`, `the_echo_of_a_send_does_not_mark`, `the_echo_of_a_send_that_an_output_shows_does_not_mark`, `the_send_of_a_script_does_not_mark` and `an_echo_event_does_not_mark`. Make sure that each one except `the_send_of_a_script_does_not_mark` fails on the code before the fix. Verify with `cargo nextest run -p mu-model --test unseen --locked`. Covers: Other events give no unseen mark
- [x] 1.3 Add the tests `a_lost_connection_marks`, `a_lost_connection_that_no_output_shows_marks`, `a_lost_connection_of_the_current_world_does_not_mark`, `a_failed_attempt_to_reconnect_does_not_mark`, `a_disconnect_of_a_world_that_was_not_connected_does_not_mark` and `a_returned_send_marks` to the same file. Make sure that they hold the rules of a disconnect and of a returned send. Verify with `cargo nextest run -p mu-model --test unseen --locked`. Covers: A lost connection gives the unseen mark; A returned send gives the unseen mark; The current world never gets the unseen mark
- [x] 1.4 Write `is_news` in `crates/mu-model/src/server.rs` as D1 and D2 say, read the state before a disconnect as D3 says, and call `mark_unseen` only for news or a lost connection. Make sure that each test of 1.1 to 1.3 passes, and that `a_line_that_an_omit_hides_does_not_mark` and `a_prompt_of_only_a_color_code_does_not_mark` fail on a version of `is_news` that routes only the streams that are not quiet and reads the raw text of a prompt. Verify with `cargo nextest run -p mu-model --locked`. Covers: A shown line gives the unseen mark; Other events give no unseen mark; A lost connection gives the unseen mark; The mark reads the streams as the outputs show them; A prompt with no visible text gives no unseen mark

## 2. The terminal client

- [x] 2.1 Rename `a_hidden_echo_marks_a_world_out_of_focus` in `crates/mu-tui/tests/app.rs` to `a_hidden_echo_gives_no_mark`, and make it expect no `*`. Make sure that the tests `activity_mark`, `an_anti_idle_line_gives_no_mark`, `an_anti_idle_line_in_a_pane_of_all_worlds_gives_no_mark`, `the_reply_to_an_anti_idle_line_gives_a_mark` and `an_anti_idle_line_keeps_a_mark` still pass with no change. Verify with `cargo nextest run -p mu-tui --test app --locked`. Covers: The tab of a world marks unseen news
- [x] 2.2 Make sure that the tests of the keys still pass with no change: `alt_right_moves_focus`, `the_second_pair_moves_the_focus`, `ctrl_n_and_ctrl_p_keep_the_focus`, `alt_left_wraps_around`, `alt_right_wraps_at_the_end`, `keys_with_no_world` and `one_world_keeps_focus`. Verify with `cargo nextest run -p mu-tui --test app --locked -E 'test(/focus|wraps|keys_with_no_world/)'`. Covers: Alt and an arrow change the current world

## 3. Documentation and the change note

- [x] 3.1 Say in the guide of the client which events give the `*` mark of a tab. Make sure that the page agrees with the specs and uses the words of the glossary. Verify by a read of `docs/src/content/docs/guides/client.md`: a player learns which events mark a tab, that a lost connection marks, and that a failed attempt to reconnect and the echo of a send do not. Covers: none
- [x] 3.2 Say in the part "Quiet streams" of the guide of the layouts that a quiet stream gives no `*` mark. Make sure that the page agrees with the specs and uses the words of the glossary. Verify by a read of `docs/src/content/docs/guides/layouts.md`: a player learns that the lines of a quiet stream give no mark, even in an output that shows them. Covers: none
- [x] 3.3 Add a change note with `changie new` of the kind for a fix. Make sure that it names the new rule of the mark and the two breaking parts. Verify with `ls .changes/unreleased`. Covers: none

## 4. Checks

- [x] 4.1 Make sure that each check of the workspace passes. Verify with `mise run check`. Covers: none

## Workflow follow-up

- Run the implementation review, then the suite review, and open the pull request with `Closes #703`.
- After the merge, archive the change in its own pull request with `Part of #703`, and run the skill `tracking-audit`.
