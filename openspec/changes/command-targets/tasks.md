# Tasks

Load the skill `rust-best-practices` before the first change of Rust code. Each group is one commit or more, in this order, and each commit builds and passes.

## 1. The value and the ids

- [x] 1.1 Add `AlertId` and `AlertInfo` of D2 to `crates/mu-model/src/edge.rs`, with the macro that also defines `EditId`, and give an id to each warning and each error in `Notices::place`. Add `crates/mu-model/tests/seen.rs` with `two_alerts_with_one_text_have_two_ids`, which also asserts the change that names the notices, and `alerts_of_two_worlds_have_two_ids`. Make sure that the tests of both crates pass. Verify with `cargo nextest run -p mu-model -p mu-tui --locked`. Covers: The alert and the layout have an id
- [x] 1.2 Add `LayoutId`, the field `layout_id` of `Snapshot` and `LayoutSet::stamp` of D3. Add the tests `another_content_is_another_layout`, `another_name_is_another_layout` and `a_line_keeps_the_ids` to `crates/mu-model/tests/seen.rs`. In `crates/mu-model/tests/changes.rs`, make the follower copy `layout_id` with the part of the layout. Make sure that the tests pass. Verify with `cargo nextest run -p mu-model --test seen --test changes --locked`. Covers: The alert and the layout have an id
- [x] 1.3 Add `Seen` and `Snapshot::seen` of D1, and change `Core::run` and `Core::send` to take it. Change each caller in `crates/mu-tui/src/model.rs`, `crates/mu-tui/src/update.rs`, `crates/mu-model/tests`, `crates/mu-tui/tests` and `crates/mu-cli/tests/client_library.rs`, and change no other expected value. Make sure that the source rule of the owned values passes too. Verify with `cargo nextest run -p mu-model -p mu-tui -p mu-cli --locked`. Covers: A command says what the client showed

## 2. The alert, the worlds and the focus

- [x] 2.1 Make `alert-dismiss` remove the alert with the shown id, as D2 says. Add the tests `a_dismiss_removes_the_shown_alert`, `a_dismiss_leaves_a_newer_alert`, `a_dismiss_leaves_a_newer_alert_with_the_same_text`, `a_dismiss_reaches_an_alert_behind_a_newer_one`, `a_dismiss_reaches_an_alert_of_a_world_without_the_focus` and `a_dismiss_with_no_shown_alert_changes_nothing` to `crates/mu-model/tests/seen.rs`. Make sure that the tests pass. Verify with `cargo nextest run -p mu-model --test seen --locked -E 'test(dismiss)'`. Covers: A dismiss removes the shown alert
- [x] 2.2 Make the three commands of a world use the shown focus, as D4 says. Add the tests `a_world_command_is_for_the_shown_world`, `a_world_command_for_a_gone_world_is_refused`, `a_world_command_with_no_shown_world_is_refused` and `a_named_world_wins_over_the_shown_one`. The first two run each of the three commands. Make sure that the tests pass. Verify with `cargo nextest run -p mu-model --test seen --locked -E 'test(world)'`. Covers: A command says what the client showed
- [x] 2.3 Make the moves of the focus count in the shown list, as D5 says, and remove `Session::beside`. Add the tests `a_place_counts_in_the_shown_list`, `a_typed_place_counts_in_the_shown_list`, `a_place_of_a_gone_world_is_refused`, `a_place_past_the_shown_list_changes_nothing`, `a_step_starts_at_the_shown_world`, `a_step_skips_a_gone_world`, `a_step_starts_at_a_gone_world`, `a_step_back_goes_over_the_start` and `a_step_with_no_other_world_changes_nothing`. Make sure that the tests pass. Verify with `cargo nextest run -p mu-model --test seen --locked -E 'test(/^a_(typed_)?(place|step)/)'`. Covers: A move of the focus counts in the shown list

## 3. The layout

- [ ] 3.1 Add the check of D6 with a `match` that has no wildcard arm. Add the tests `each_layout_command_stops_after_a_change_of_the_layout`, `each_layout_command_stops_after_a_move_of_the_focus`, `a_typed_layout_command_stays_in_the_editor`, `a_layout_of_the_device_needs_no_shown_layout`, `a_line_and_an_unseen_mark_stop_no_layout_command`, `a_layout_that_came_back_stops_no_command` and `a_command_that_prints_needs_no_shown_layout`. The first two run each command of the row "Warning" of D6, and the first one also runs `layout-delete` with `0`. The test of the typed command also runs with no shown world. Make sure that the tests pass. Verify with `cargo nextest run -p mu-model --test seen --locked -E 'test(layout) + test(prints)'`. Covers: A change of the layout needs the shown layout
- [ ] 3.2 Add the quiet stop of D6 for `pane-next` and for the block of a title. Add the tests `a_stack_stays_after_a_change_of_the_layout`, which runs both commands, and `a_stack_steps_with_the_shown_layout`. Make sure that the tests pass. Verify with `cargo nextest run -p mu-model --test seen --locked -E 'test(stack)'`. Covers: A step of a stack needs the shown layout
- [ ] 3.3 Add `NextLayout` of D7 to `crates/mu-model/src/input.rs`, and carry it through `crates/mu-model/src/calls.rs` and `crates/mu-model/src/server.rs`. Change the type in `crates/mu-tui/tests/support/client.rs` and in the tests that give the names of the layouts. Add the tests `the_next_layout_keeps_the_world_of_the_key_press`, `the_next_layout_keeps_the_layout_of_the_key_press` and `the_next_layout_of_the_device`. Make sure that the tests of both crates pass. Verify with `cargo nextest run -p mu-model -p mu-tui --locked`. Covers: The next layout starts at the key press
- [ ] 3.4 In `crates/mu-model/tests/changes.rs`, let a random command and a random text use the value of an earlier snapshot. Add the property test `a_command_acts_only_on_what_the_client_showed` of I1 and I2. It compares the calls of a command with the snapshot that the command names and with the one directly before the command. Make sure that each property test passes. Verify with `cargo nextest run -p mu-model --test changes --locked`. Covers: A command says what the client showed; A change of the layout needs the shown layout

## 4. The terminal client

- [ ] 4.1 Add the tests `esc_keeps_an_alert_that_the_screen_did_not_show`, `a_key_connects_the_world_on_the_screen` and `a_typed_command_is_for_the_world_on_the_screen` to `crates/mu-tui/tests/update.rs`. In each one, the core is ahead of the client, in the form of `a_gap_takes_a_new_snapshot`. Make sure that each test fails if `Model::run` or `submit` takes a new snapshot before the call. Verify with `cargo nextest run -p mu-tui --test update --locked`. Covers: A command says what the client showed; A dismiss removes the shown alert
- [ ] 4.2 Add the change note of the kind `Fixed` with `changie new`. It says that a key or a command acts on the alert, the world and the layout that the screen showed, and that a layout command stops if the layout changed first. Make sure that the note is good. Verify with `mise run lint:changes`. Covers: none

## 5. The documentation

- [ ] 5.1 Run the example `copy_cost` with a release build. If the median of a snapshot is more than 10 µs, stop and ask the owner. Make sure that the table of `docs/src/content/docs/decisions/client-layers.md` holds the new numbers if they differ. Verify with `cargo run -p mu-model --release --locked --example copy_cost`. Covers: none
- [ ] 5.2 Add the three rules of D9 to `docs/src/content/docs/decisions/client-layers.md`, and explain the value that each command carries. Make sure that the page names no issue. Verify by a read of `docs/src/content/docs/decisions/client-layers.md`: the reader learns that all changes come in one numbered sequence, that the core decides the cause of a change where it happens, that each command names the target that the user saw, and what enforces each rule. Covers: none
- [ ] 5.3 In `docs/src/content/docs/guides/layouts.md`, say when a layout command stops and what the user does then. Make sure that the documentation builds. Verify with `mise run docs:check`. Verify by a read of `docs/src/content/docs/guides/layouts.md`: the reader learns that a layout command changes nothing if the layout on the screen changed first, and that they run it again. Covers: none

## 6. The whole workspace

- [ ] 6.1 Run every check of the workspace and the documentation. Make sure that both commands pass. Verify with `mise run check && mise run docs:check`. Covers: none

## Workflow follow-up

- Run the implementation review of the change and the suite review of the branch before the pull request is ready.
- The pull request of the implementation has the line `Closes #620`.
- After the archive, run the skill `tracking-audit`.
