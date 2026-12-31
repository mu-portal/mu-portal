# Tasks

## 1. The list of unshown streams

- [ ] 1.1 Add the function of D4 to `Layout` and the function of D8 for the shown patterns of an output, and use the second one in `describe` (D4, D8). Tests in `crates/mu-config/tests/layout.rs`: `a_quiet_stream_is_not_unshown`, `a_shown_line_gives_no_unshown_stream`, `an_omitted_stream_names_its_output`, `a_plain_omit_name_is_unshown_with_no_line` and `an_output_of_another_world_does_not_show_a_stream`. Make sure that they pass. Verify with `cargo nextest run -p mu-config --test layout --locked`. Covers: A stream is unshown if no pane shows its line
- [ ] 1.2 Keep the seen sets in `SeenStreams` and give the sets of the current world (D3). Tests in `crates/mu-model/tests/streams.rs`: `the_sets_of_the_current_world_are_kept`, `the_oldest_set_of_streams_goes` and `an_internal_stream_is_in_no_set`. Make sure that they pass. Verify with `cargo nextest run -p mu-model --test streams --locked`. Covers: A stream is unshown if no pane shows its line

## 2. The omit line and the last row

- [ ] 2.1 Add the verb `omit`, the entry `arrange-omit` with `;`, `LineKind::Omit` and the part `omits` in the order of D7 (D1, D2, D7). Tests in `crates/mu-tui/tests/arrange.rs`: `the_omit_line_leaves_pages_out_of_main`, `an_empty_omit_line_leaves_out_nothing`, `an_undo_takes_the_omit_back`, `a_refused_omit_keeps_the_line`, `an_editor_leaves_out_nothing`, `the_omit_line_completes_a_stream` and `a_new_block_opens_no_line`. Update the tests of the last row. Make sure that they pass. Verify with `cargo nextest run -p mu-tui --test arrange --test keymap --locked`. Covers: Arrange mode sets what a pane leaves out; The show line lists the streams that the client saw; The default keys of arrange mode; The last row of arrange mode names the state and its keys; The last row of arrange mode fits the screen; A placed new block stays picked
- [ ] 2.2 Write the tables of the default keys again. Make sure that the check of the site passes. Verify with `mise run docs:check`. Covers: none

## 3. The rows of the picked pane

- [ ] 3.1 Draw `shows` and `omits` below the mark of a picked output (D8). Tests in `crates/mu-tui/tests/arrange.rs`: `the_picked_pane_shows_both_lists`, `a_pane_with_no_omit_shows_one_list`, `no_pick_shows_no_list`, `a_wide_list_ends_with_dots` and `a_small_pane_shows_no_list`. Update the snapshots of arrange mode that change. Make sure that they pass. Verify with `cargo nextest run -p mu-tui --test arrange --locked`. Covers: The picked output shows its stream lists

## 4. The row and the box

- [ ] 4.1 Keep the list in `Arrange`, take the second row in `solved_now` and draw the row (D5). Tests in `crates/mu-tui/tests/arrange.rs`: `a_channel_with_no_pane_is_named`, `no_row_when_each_stream_shows`, `the_row_goes_away_with_an_undo`, `names_with_no_room_are_counted`, `the_row_shows_the_bound_key`, `a_page_that_main_shows_is_not_named`, `a_page_that_main_omits_is_named`, `a_page_in_another_pane_is_not_named`, `a_typed_omit_name_is_named`, `a_stream_of_another_world_is_not_named` and `a_new_line_adds_its_stream`. Make sure that they pass. Verify with `cargo nextest run -p mu-tui --test arrange --locked`. Covers: Arrange mode names the streams that no pane shows; A stream is unshown if no pane shows its line
- [ ] 4.2 Add `arrange-list-unshown` with `'`, the box and the click on the row, and close the box in `end_edit` (D1, D6). Tests in `crates/mu-tui/tests/arrange.rs`: `the_box_names_the_reason`, `a_click_on_the_row_opens_the_box`, `the_box_of_unshown_streams_changes_nothing`, `no_box_with_nothing_to_list`, `the_end_of_the_mode_closes_the_box`, `no_key_under_the_box_reaches_the_editor` and `esc_under_the_box_goes_back_to_the_mode`. Make sure that they pass. Verify with `cargo nextest run -p mu-tui --test arrange --test keymap --locked`. Covers: A box lists the unshown streams; Arrange mode has its own key context; The modal closes before the alert bar; The default keys of arrange mode

## 5. The pages and the whole change

- [ ] 5.1 Update the guide "Layouts", the command reference, the glossary, the decision page "Command names" and the tables of the default keys, and review those pages against the registry. Make sure that the check of the site passes. Verify with `mise run docs:check`. Verify by a read of `docs/src/content/docs/guides/layouts.md`: a person learns how to set in arrange mode what a pane leaves out, and what the row of unshown streams and its box tell. Verify by a read of `docs/src/content/docs/guides/commands.md`: each arrange entry of the registry is in the table. Verify by a read of `docs/src/content/docs/glossary.md`: a reader learns that arrange mode names the streams that no pane shows. Verify by a read of `docs/src/content/docs/decisions/command-names.md`: a reader learns that the two entries follow the naming rules and that `omit` is a new verb. Covers: none
- [ ] 5.2 Add the change note of the kind Added. Make sure that the lint of the notes passes. Verify with `mise run lint:changes`. Covers: none
- [ ] 5.3 Run each check of the workspace. Make sure that all of them pass. Verify with `mise run check`. Covers: none
