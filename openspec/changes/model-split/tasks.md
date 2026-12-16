# Tasks

The order of the groups is the order of the commits. After each group, `cargo nextest run -p mu-tui --locked` passes, and no existing test under `crates/mu-tui/tests` changes.

## 1. The geometry

- [x] 1.1 Add `crates/mu-tui/src/geometry.rs` and move the functions of D10 into it with no change of their code. Make `update.rs`, `arrange.rs` and `view.rs` call them there, and export `solved` and `solved_now` from there in `lib.rs`. Add the method `Model::resize` for the size of the frame, and make `view` call it. Make sure that the tests of the crate pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: none
- [x] 1.2 Add the rule "No view" of D11 to `crates/mu-cli/tests/source_rules.rs`. Give `tui_hits` the root and the allowed or forbidden list as arguments, and keep the rule of `mu-cli` as it is. Add the tests `source_of_mu_tui_names_no_view`, `a_path_to_the_view_is_reported`, `the_view_in_a_group_is_reported`, `a_super_path_to_the_view_is_reported`, `another_name_for_the_view_is_reported`, `the_event_loop_names_the_view` and `a_variable_named_view_passes`. Make sure that the seven tests and the tests of the other rules pass. Verify with `cargo nextest run -p mu-cli --test source_rules --locked`. Covers: The terminal client changes its model without the view

## 2. The session

- [x] 2.1 Make `model.rs` the module `model` with the folder `crates/mu-tui/src/model/`. Add `session.rs` with `Session`, `World`, `WorldStatus` and the state of the list, as D3 says. Move `note` of `update.rs` into `World`. Make `set_focus`, `learn`, `world` and `follow_shown` of `Model` call `Session`, and keep the order of their steps. Make sure that the tests of the crate pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: none
- [x] 2.2 Add `crates/mu-tui/src/model/tests.rs` with the property tests `the_focus_names_a_shown_world` of I1 and `one_list_is_with_the_server` of I2. The first gives random messages to `update`: a list of the worlds, a failed list, an event of a world, a move of the focus and a reset. The lists of the first can be empty. The second gives random messages to `update` too: a connect and a disconnect event, a change of the list, a reset, Alt+R, a good list and a failed list. It starts from `Model::starting` and from `Model::new`. It counts each effect `ListWorlds` with no reply, and asserts that the count is at most 1. Make sure that both tests pass. Verify with `cargo nextest run -p mu-tui --locked -E 'test(model::tests)'`. Covers: none
- [x] 2.3 Add the rule "Private fields" of D11 to `crates/mu-cli/tests/source_rules.rs`. Add the tests `sub_models_of_mu_tui_keep_their_fields_private`, `an_open_field_is_reported`, `an_open_field_of_a_tuple_struct_is_reported` and `an_open_method_passes`. Make sure that the four tests pass. Verify with `cargo nextest run -p mu-cli --test source_rules --locked`. Covers: The sub-models of the terminal client keep their fields private
- [x] 2.4 Add the rule "No terminal" of D11 for `session.rs` to the same file. Add the test `screen_rules_of_mu_tui_name_no_terminal`, which first asserts that each file of the rule exists. Add the tests `a_terminal_crate_is_reported`, for `termina` and for `ratatui_textarea`, and `another_part_of_ratatui_is_reported`. Make sure that the three tests pass. Verify with `cargo nextest run -p mu-cli --test source_rules --locked`. Covers: The screen rules of the terminal client name no terminal

## 3. The layouts

- [x] 3.1 Add `crates/mu-tui/src/model/layout_set.rs` with `LayoutSet`, as D4 says. Make `layouts.rs`, `config.rs` and `model.rs` call it. Add the property test `a_restore_gives_the_served_layouts` of I3 to `crates/mu-tui/src/model/tests.rs`. It runs random orders of `show`, `show_as`, `show_saved` and `serve` for several worlds, and then `restore`. Some of the served configurations hold no line of a layout. It compares the result with the layouts right after the last `serve`. Make sure that the tests of the crate pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: The sub-models of the terminal client keep their fields private
- [x] 3.2 Add `layout_set.rs` to the rule "No terminal", with the test `a_part_that_needs_a_terminal_is_reported`. Make sure that the tests of the rule pass. Verify with `cargo nextest run -p mu-cli --test source_rules --locked`. Covers: The screen rules of the terminal client name no terminal

## 4. The notices

- [x] 4.1 Add `crates/mu-tui/src/model/notices.rs` with `Notices`, as D5 says. Keep the route and the drawn line of a notice in `Model`. Make sure that the tests of the crate pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: The sub-models of the terminal client keep their fields private
- [x] 4.2 Add `notices.rs` to the rule "No terminal", with the tests `the_whole_model_is_reported`, `a_listed_part_passes` and `the_style_of_ratatui_passes_in_the_session_only`. Make sure that the tests of the rule pass. Verify with `cargo nextest run -p mu-cli --test source_rules --locked`. Covers: The screen rules of the terminal client name no terminal

## 5. The panes

- [x] 5.1 Move `Panes` and `PaneId` into `crates/mu-tui/src/model/panes.rs` with no change of their code. Make sure that the tests of the crate pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: The sub-models of the terminal client keep their fields private

## 6. The editors

- [x] 6.1 First add three tests to `crates/mu-tui/tests/update.rs`, next to `a_click_into_another_editor_forgets_the_completion`, and make sure that they pass on the code of today. Each of the first two has a layout with two editors that hold the same text, because the matches of another text never show. `editor_next_forgets_the_completion` completes `/fon` to `/focus-next` in two steps of the history, and presses Alt+E and then Ctrl+Z. It compares the input with a run that typed the text. `a_click_into_an_editor_with_the_same_text_forgets_the_completion` shows the ghost text of `/focus be` and clicks into the other editor. It compares the rows with a run that showed no ghost text. `a_click_into_the_same_editor_keeps_the_completion` shows the second of three or more matches with Shift+Tab, clicks into the editor with the input focus, and presses Shift+Tab again. The third match then shows. Verify with `cargo nextest run -p mu-tui --test update --locked -E 'test(the_completion)'`. Covers: none
- [x] 6.2 Add `crates/mu-tui/src/model/editors.rs` with `Editors`, as D6 says, and make the fields of `Completion` private. Make the press on an editor and `editor-next` call `focus_on`. Make sure that the tests of the crate pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: The sub-models of the terminal client keep their fields private

## 7. The late answers of the probe

- [ ] 7.1 Add `crates/mu-tui/src/model/late_replies.rs` with `LateReplies` and its method `take`, as D8 says. Remove the state machine from `on_key` and `on_cut_reply_key` in `update.rs`. Add the property test `the_held_bytes_stay_in_their_limit` of I6 to `crates/mu-tui/src/model/tests.rs`. It gives random keys to `take` after a cut answer of a random length up to `PENDING_MAX`. Add the test `a_graphics_answer_takes_256_keys` of I9 there. It gives Alt+`_`, then `G` and 255 more text keys, and asserts that each one is part of the answer. One more key then comes back as a key of the player. Make sure that the tests of the crate pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: The sub-models of the terminal client keep their fields private

## 8. The keys

- [ ] 8.1 Add `crates/mu-tui/src/model/keys.rs` with `Keys`, as D7 says. Make `apply_config` set each keymap by its key context. Add the property test `no_press_stays_after_a_message` of I4 to `crates/mu-tui/src/model/tests.rs`. It gives random keys and wheel steps to `update`, with a modal open and with none. Make sure that the tests of the crate pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: The sub-models of the terminal client keep their fields private

## 9. The edits

- [ ] 9.1 Add `crates/mu-tui/src/model/edits.rs` with `Edits`, as D9 says. Make the fields of `Arrange` private to `arrange.rs`, and make the steps of the mode methods of `Arrange`. Make sure that the tests of the crate pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: The sub-models of the terminal client keep their fields private

## 10. The documentation and the proof

- [ ] 10.1 Change the pages and the model of D14. Make sure that the LikeC4 model is valid. Verify with `mise run docs:check`. Verify by a read of `docs/src/content/docs/decisions/terminal-client-architecture.md`: the reader learns which sub-model owns each rule, which ones have no terminal, and what `view` changes in the model. Covers: none
- [ ] 10.2 Make sure that `Model` holds only the eight sub-models and the 14 fields of D2. Make sure that the branch removes no line of an existing test. Verify with `test -z "$(git diff --numstat origin/main...HEAD -- crates/mu-tui/tests crates/mu-cli/tests/client.rs | awk '$2 != 0')"`. Covers: none
- [ ] 10.3 Make sure that every check of the workspace passes on Linux and on macOS. Verify with `mise run check`. Covers: none
