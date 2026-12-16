# Tasks

The order of the groups is the order of the commits. After each group, `cargo nextest run -p mu-tui --locked` passes with no edit of a file under `crates/mu-tui/tests`.

## 1. The geometry

- [ ] 1.1 Add `crates/mu-tui/src/geometry.rs` and move the functions of D10 into it with no change of their code. Make `update.rs`, `arrange.rs` and `view.rs` call them there, and export `solved` and `solved_now` from there in `lib.rs`. Add the method `Model::resize` for the size of the frame, and make `view` call it. Make sure that the tests of the crate pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: none
- [ ] 1.2 Add the rule "No view" of D11 to `crates/mu-cli/tests/source_rules.rs`. Give `tui_hits` the root and the listed parts as arguments, and keep the rule of `mu-cli` as it is. Add the tests `source_of_mu_tui_names_no_view`, `a_path_to_the_view_is_reported`, `the_view_in_a_group_is_reported`, `the_event_loop_names_the_view` and `a_variable_named_view_passes`. Make sure that the five tests and the tests of the other rules pass. Verify with `cargo nextest run -p mu-cli --test source_rules --locked`. Covers: The terminal client changes its model without the view

## 2. The session

- [ ] 2.1 Make `model.rs` the module `model` with the folder `crates/mu-tui/src/model/`. Add `session.rs` with `Session`, `World`, `WorldStatus` and the state of the list, as D3 says. Move `note` of `update.rs` into `World`. Make `set_focus`, `learn`, `world` and `follow_shown` of `Model` call `Session`, and keep the order of their steps. Make sure that the tests of the crate pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: none
- [ ] 2.2 Add `crates/mu-tui/src/model/tests.rs` with the property tests `the_focus_names_a_shown_world` of I1 and `one_list_is_with_the_server` of I2. The first gives random messages to `update`: a list of the worlds, a failed list, an event of a world, a move of the focus and a reset. The second runs random orders of `ask`, `ask_again` and `listed`, and it counts the calls with no reply. Make sure that both tests pass. Verify with `cargo nextest run -p mu-tui --locked -E 'test(model::tests)'`. Covers: none
- [ ] 2.3 Add the rule "No terminal" of D11 for `session.rs` to `crates/mu-cli/tests/source_rules.rs`. Add the tests `screen_rules_of_mu_tui_name_no_terminal` and `a_terminal_crate_is_reported`. Make sure that both tests pass. Verify with `cargo nextest run -p mu-cli --test source_rules --locked`. Covers: The screen rules of the terminal client name no terminal

## 3. The layouts

- [ ] 3.1 Add `crates/mu-tui/src/model/layout_set.rs` with `LayoutSet`, as D4 says. Make `layouts.rs`, `config.rs` and `model.rs` call it. Add the property test `a_restore_gives_the_served_layouts` of I3 to `crates/mu-tui/src/model/tests.rs`. It runs random orders of `show`, `show_as` and `show_saved` for several worlds after one `serve`, and then `restore`. Make sure that the tests of the crate pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: none
- [ ] 3.2 Add `layout_set.rs` to the rule "No terminal", with the test `a_part_that_needs_a_terminal_is_reported`. Make sure that the tests of the rule pass. Verify with `cargo nextest run -p mu-cli --test source_rules --locked`. Covers: The screen rules of the terminal client name no terminal

## 4. The notices

- [ ] 4.1 Add `crates/mu-tui/src/model/notices.rs` with `Notices`, as D5 says. Keep the route and the drawn line of a notice in `Model`. Make sure that the tests of the crate pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: none
- [ ] 4.2 Add `notices.rs` to the rule "No terminal", with the tests `the_whole_model_is_reported` and `a_listed_part_passes`. Make sure that the tests of the rule pass. Verify with `cargo nextest run -p mu-cli --test source_rules --locked`. Covers: The screen rules of the terminal client name no terminal

## 5. The panes and the editors

- [ ] 5.1 Move `Panes` and `PaneId` into `crates/mu-tui/src/model/panes.rs` with no change of their code. Add `crates/mu-tui/src/model/editors.rs` with `Editors`, as D6 says, and make the fields of `Completion` private. Make the press on an editor and `editor-next` call `focus_on`. Make sure that the tests of the crate pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: none

## 6. The late answers of the probe

- [ ] 6.1 Add `crates/mu-tui/src/model/late_replies.rs` with `LateReplies` and its method `take`, as D8 says. Remove the state machine from `on_key` and `on_cut_reply_key` in `update.rs`. Add the property test `the_held_bytes_stay_in_their_limit` of I6 to `crates/mu-tui/src/model/tests.rs`. It gives random keys to `take` after a cut answer of random length. Make sure that the tests of the crate pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: none

## 7. The keys

- [ ] 7.1 Add `crates/mu-tui/src/model/keys.rs` with `Keys`, as D7 says. Make `apply_config` set each keymap by its key context. Add the property test `no_press_stays_after_a_message` of I4 to `crates/mu-tui/src/model/tests.rs`. It gives random keys and wheel steps to `update`, with a modal open and with none. Make sure that the tests of the crate pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: none

## 8. The edits

- [ ] 8.1 Add `crates/mu-tui/src/model/edits.rs` with `Edits`, as D9 says. Make the fields of `Arrange` private to `arrange.rs`, and make the steps of the mode methods of `Arrange`. Make sure that the tests of the crate pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: none

## 9. The documentation and the proof

- [ ] 9.1 Change the pages and the model of D14. Make sure that the LikeC4 model is valid. Verify with `mise run docs:check`. Verify by a read of `docs/src/content/docs/decisions/terminal-client-architecture.md`: the reader learns which sub-model owns each rule, which ones have no terminal, and what `view` changes in the model. Covers: none
- [ ] 9.2 Make sure that `Model` holds only the eight sub-models and the 14 fields of D2. Make sure that no existing test changed. Verify with `git diff --exit-code origin/main...HEAD -- crates/mu-tui/tests crates/mu-cli/tests/client.rs`. Covers: none
- [ ] 9.3 Make sure that every check of the workspace passes on Linux and on macOS. Verify with `mise run check`. Covers: none
