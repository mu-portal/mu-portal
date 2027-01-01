# Tasks

The test names are new tests, unless a task says that a test exists. An unchanged scenario of a
modified requirement keeps the test that it has today.

## 1. Start from the merged metadata

- [x] 1.1 Merge `origin/main` that holds the change `older-streams` into the branch, read its `Metadata` type and its messages of the API, and correct D6 of `design.md` if they differ. Verify with `mise run check`. Covers: none

## 2. The table of an editor in a layout

- [x] 2.1 Add `editors` to `LayoutFile` and `Layout` in `mu-config` with its checks, its text and its moves on a rename, with the tests `a_table_of_an_editor`, `a_table_of_an_output`, `another_field`, `rename_the_output_of_a_binding`, `rename_a_bound_editor` and `a_rename_onto_a_leftover_table`. Verify with `cargo nextest run -p mu-config`. Covers: A layout can set the target of an editor; A rename keeps a binding
- [x] 2.2 Carry `editors` in `Plan` of `portal.proto` and in `mu-convert`, so `plan-show` and a saved layout keep it, with the test `plan_show_holds_a_binding`. Verify with `cargo nextest run -p mu-convert -p mu-cli`. Covers: A layout can set the target of an editor
- [x] 2.3 Add `/editor-set <editor> to <output|none>` with the tests `bind_an_editor` and `an_output_with_no_group_of_pages`. Add it to the registry, which finds its noun and verb in the dictionary, and update the snapshots. Verify with `cargo nextest run -p mu-model -p mu-tui`. Covers: The editor-set command sets the target of an editor
- [x] 2.4 Write `/editor-set` and the table `[editors.<name>]` into the command reference, the guides of commands and layouts, the glossary and the decision page Command names, and review those pages against the registry. Verify by a read of `docs/src/content/docs/guides/commands.md`: a player learns how to bind and unbind an editor, and what a bound editor sends. Covers: none

## 3. Tabs that stay

- [x] 3.1 Keep the tabs of each pane whose output has the same `group`, `show`, `omit` and `worlds` (D4), with the new tests `a_resize_keeps_the_tabs` and `a_binding_keeps_the_tabs`. Change the tests `a_new_layout_drops_the_tabs`, `a_new_layout_gives_new_tab_ids`, `a_line_after_a_layout_change_keeps_its_tab` and `a_new_layout_drops_the_state_of_each_tab`, which exist, so that each new layout changes `group`, `show`, `omit` or `worlds` or removes the output, and each of the five cases has one. Write the rule into the guide of layouts. Verify with `cargo nextest run -p mu-model -p mu-tui`. Covers: A tab lasts until the layout on the screen changes

## 4. The target and what a bound editor shows

- [x] 4.1 Add the module of the target (D2) with the tests `the_target_follows_a_click`, `a_hidden_output_keeps_the_target` and `no_output_of_the_binding`. Verify with `cargo nextest run -p mu-model -p mu-tui`. Covers: A bound editor takes the tab in front as its target; A layout can hold several editors
- [x] 4.2 Add the table `[editor-target]` to the client layer, its merge and the reply of the server, with the tests `other_words_and_a_mark`, `a_label_with_no_tab_name`, `the_three_new_fields`, `a_setting_of_64_and_65_characters`, `a_control_character`, `a_label_with_two_tab_fields` and `an_empty_draft_mark`, with the template parser of `label.rs`. Write it into the guide of the configuration. Verify with `cargo nextest run -p mu-config -p mu-cli`. Covers: The table editor-target sets the label and the mark; The fields of a client layer
- [x] 4.3 Draw the label and the row under a bound editor (D9), with the parts `editor-target` and `editor-target-open`, and the tests `the_line_of_a_bound_editor`, `the_line_of_the_tab_all`, `a_long_group_of_names`, `a_bound_editor_at_the_bottom_edge`, `the_label_of_no_target_stands_out` and `a_color_for_a_conversation`. Write the label into the guide of the client. Verify with `cargo nextest run -p mu-config -p mu-tui`. Covers: The label names the target; A long label still counts the persons; A rule lies between each two panes; The label of a bound editor has a style

## 5. What a bound editor sends

- [x] 5.1 Write the function of the bound send (D3) with the tests of the scenarios `a_reply_to_one_person`, `a_pose`, `a_semipose`, `a_semipose_on_evennia`, `a_reply_to_two_persons`, `a_client_command`, `two_slashes`, `no_page_form`, `a_page_for_another_person`, `a_page_command_on_all`, `one_page_with_breaks`, `a_page_for_each_line`, `a_page_for_each_line_of_a_new_page`, `a_page_command_of_two_lines`, `a_new_page`, `a_new_page_to_two_persons`, `a_new_page_with_a_pose`, `a_pose_with_no_name`, `no_name`, `enter_with_no_target`, `an_equals_sign_on_the_second_line`, `an_equals_sign_after_the_first_line`, `a_blank_text`, `a_blank_line_between_two_pages` and `a_bound_send_needs_the_shown_tab`, and `each_bound_send_is_a_page`. Take `page_line` out of `reply_check` first. Verify with `cargo nextest run -p mu-model -p mu-cli`. Covers: A bound editor sends a page to its target; A page command goes as typed; The send keys keep their line breaks; A bound send needs the shown tab; The tab all starts a new page; A bound editor with no target sends nothing
- [x] 5.2 Give `pane-tab-send` and the pane tab keys the pane of a bound editor, with the tests `a_bound_editor_picks_the_pane` and `two_outputs_of_pages`. The other scenarios keep their tests. Verify with `cargo nextest run -p mu-model -p mu-tui`. Covers: The entry pane-tab-send writes a page for the tab; The entry pane-tab-send refuses with a reason; The pane tab keys step the output of a bound editor

## 6. A text for each target

- [x] 6.1 Key the text of an editor by its target, also through a rename of a block and a move of a world, with the tests `a_step_to_another_tab_and_back`, `the_binding_goes` and `a_text_stays_with_its_target`. Verify with `cargo nextest run -p mu-tui`. Covers: Each conversation has its own unsent text
- [x] 6.2 Give a refused or lost page of a bound editor back to its conversation (D8), with the tests `a_refused_page` and `a_new_page_lost_halfway`. Verify with `cargo nextest run -p mu-model -p mu-cli`. Covers: A returned page goes back to its conversation
- [x] 6.3 Read the documentation of `rusqlite_migration` for a step that adds a column. Add the format 2 of the drafts file (D7) with the test `a_file_of_the_format_1`, which exists and then opens the file with the new build. Verify with `cargo nextest run -p mu-drafts`. Covers: A draft of a conversation goes only to that conversation
- [x] 6.4 Save and load a draft for each target, and draw the mark with the part `tab-draft`, comparing names as D2 says, with the tests `a_draft_comes_back_to_another_spelling`, `a_draft_of_a_conversation_after_a_restart`, `pull_a_page_into_an_ordinary_editor`, `pull_a_page_into_its_conversation`, `a_waiting_reply`, `the_mark_after_a_restart`, `the_mark_goes_with_the_text` and `a_color_for_the_mark`. Write the mark into the guide of the client. Verify with `cargo nextest run -p mu-tui -p mu-cli`. Covers: An editor gets its draft back; A draft of a conversation goes only to that conversation; A tab with unsent text shows a mark; The draft mark has a style

## 7. A history for each target

- [ ] 7.1 Give each history entry its target (D5), with the tests `up_in_the_conversation`, `the_same_text_to_two_persons`, `a_walk_stays_with_its_conversation`, `a_command_with_no_target`, `up_in_an_editor_with_no_binding` and `a_page_line_is_in_no_history`, which sends `hi` and `/pane-tab-send hi` from the bound editor. The scenarios of the terminal client keep their tests. Verify with `cargo nextest run -p mu-model -p mu-tui`. Covers: Each conversation has its own history; Each world keeps an input history
- [ ] 7.2 Record the target in the metadata of the typed event and fill the history from it (D6), with the tests `a_reply_leaves_two_records`, `the_history_after_a_restart`, `the_same_text_to_two_persons_after_a_restart`, `a_history_comes_back_to_another_spelling` and `names_that_do_not_fit_are_not_recorded`. Verify with `cargo nextest run -p mu-core -p mu-server -p mu-model -p mu-cli`. Covers: A typed record keeps the destination; The fill keeps the rules of the history

## 8. The whole change

- [ ] 8.1 Add the change note with `changie new`, which tells the player to upgrade the server and each device before the first binding. Verify by a read of `.changes/unreleased/`: a player learns that an older build ignores or removes a binding. Covers: none
- [ ] 8.2 Update the decision page Surfaces where it differs from the built behaviour. Verify by a read of `docs/src/content/docs/decisions/surfaces.md`: a reader learns what the target of an editor is. Covers: none
- [ ] 8.3 Run every check of the workspace. Verify with `mise run check`. Covers: none
