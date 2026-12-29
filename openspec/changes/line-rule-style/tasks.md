# Tasks

The code work starts after pull request #1031 merged, because it edits four of the same files.

## 1. The pattern engine

- [ ] 1.1 Move the pattern engine from `crates/mu-core/src/rules.rs` to `crates/mu-config/src/pattern.rs` with its unit tests, export the public names again from `mu_core::rules`, and add `fancy-regex` to the row of `mu-config` in `ALLOWED_CRATES`. Make sure that no expected value of a test changes. Verify with `cargo nextest run -p mu-config -p mu-core --locked`. Covers: none
- [ ] 1.2 Check the edges of the workspace after the move. Make sure that `mu-config` names no crate outside its row. Verify with `cargo nextest run -p mu-cli --test workspace_boundary --locked`. Covers: none
- [ ] 1.3 Read the current documentation of `fancy-regex` with Context7 for `find_iter`, `captures_iter` and `capture_names`, and for a match with no text. Make sure that the finder ends after an error of the iterator. Verify by a read of `crates/mu-config/src/line_style.rs`: the loop over the matches ends at the first error. Covers: none

## 2. The action and its checks

- [ ] 2.1 Add the parser of `LineStyle` in `crates/mu-config/src/line_style.rs` and the field `style` in `Rule::compile`, with the tests `a_style_of_each_field_loads`, `an_unknown_field_of_a_style`, `a_bad_color_of_a_style`, `an_index_past_the_last_color`, `an_attribute_that_is_no_boolean`, `a_style_that_sets_nothing` and `a_style_that_is_no_table`. Make sure that each error names the file, the rule and the field. Verify with `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/style|index_past|no_boolean/)'`. Covers: The action style is a table of fields; A rule is a match part and actions
- [ ] 2.2 Refuse `style` beside `until`, with the test `a_style_on_a_capture`. Make sure that the error names `rules.who.style` and `until`. Verify with `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_on_a_capture)'`. Covers: A rule with style takes no until
- [ ] 2.3 Add `StyleRules` and `StyleFinder` with unit tests for a slow match, a panic, an engine error and `a_failed_rule_runs_no_more`, with a test guard as the name finder has. Make sure that the sum of the matches of one rule on one line counts for the limit. Verify with `cargo nextest run -p mu-config --locked -E 'test(/line_style/)'`. Covers: A pattern that fails turns its style off in the client
- [ ] 2.4 Skip a rule with neither `stream` nor `stop` in `RuleState::route_with`, with the test `a_style_changes_no_stream`. Make sure that the streams of a line do not change. Verify with `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_changes_no_stream)'`. Covers: The styles of the rules follow the order of the check

## 3. The verb

- [ ] 3.1 Add `--styles` to `mu world match`, with the tests `styles_of_two_rules`, `styles_of_a_slow_pattern`, `styles_and_names_conflict`, `each_kind_of_field_of_a_style` and `styles_count_characters`. Make sure that the output without the flag stays the same. Verify with `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/style|match/)'`. Covers: `mu world match --styles` shows the styles of each line; The form of a printed style
- [ ] 3.2 Add the tests of `on`: `a_style_on_each_match`, `a_style_on_the_line`, `a_style_on_a_group`, `a_style_on_a_group_with_no_part`, `a_style_on_an_empty_match` and `a_style_on_an_unknown_group`. Make sure that each prints the places of its scenario. Verify with `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/a_style_on/)'`. Covers: The field on chooses the text of a style
- [ ] 3.3 Add the tests `a_stop_before_a_style`, `a_stop_with_a_style`, `a_stop_of_a_capture_and_a_style` and `a_style_after_the_cut`. Make sure that a stop ends the styles only where its pattern matches. Verify with `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/a_stop|after_the_cut/)'`. Covers: The styles of the rules follow the order of the check
- [ ] 3.4 Describe the action `style`, its fields, the order, the limits and `--styles` in the guide of the configuration. Make sure that the guide says what `stop`, `until`, `line` and `reset` do for a style. Verify by a read of `docs/src/content/docs/guides/configuration.md`: a person can color the name of a character in each pose, and check it with `mu world match --styles`. Covers: none

## 4. The way to a client

- [ ] 4.1 Add `line_styles` to `World` in `portal.proto`, the value in `Published`, and its conversion, with the tests `list_worlds_gives_the_style_rules` and `list_worlds_of_a_world_with_no_style`. Make sure that a rule with only a stream is not in the list. Verify with `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(/list_worlds/)'`. Covers: ListWorlds gives the style rules of a world
- [ ] 4.2 Add the tests `a_new_style_counts_in_the_watch`, `a_new_style_of_a_world_with_no_session` and `a_new_stream_does_not_count`. Make sure that each waits for the end of the reload at the server before it reads the count. Verify with `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(/count/)'`. Covers: A change of the style rules counts in the watch

## 5. The client core

- [ ] 5.1 Add the join of the runs in `crates/mu-model/src/state/line_styles.rs`, with the property test `runs_cover_the_text`, the test `no_span_keeps_the_runs`, and a test for each scenario of the fields, of the two rules and of `reset`. Make sure that a field that no rule names stays. Verify with `cargo nextest run -p mu-model --locked -E 'test(/line_styles/)'`. Covers: A style of a rule changes only the fields that it names; The earlier rule wins each field
- [ ] 5.2 Give the record of a line its world, take the style rules from the list of the worlds, and lay the styles over the lines of a page and of a change, with the tests `a_rule_colors_a_new_line_and_a_page`, `a_pane_of_two_worlds_uses_the_rules_of_each`, `only_a_line_of_the_game_gets_a_style` and `a_search_shows_no_style_of_a_rule` in `crates/mu-model/tests/line_styles.rs`. Make sure that a load of a journal matches no line that no page asks for. Verify with `cargo nextest run -p mu-model --test line_styles --locked`. Covers: A line has a kind and no part of the theme; Only a line of the game gets the style of a rule
- [ ] 5.3 Add `styles` to `PaneInfo` and mark the panes after other rules and after a rule goes off or on, with the tests `a_new_rule_styles_an_old_line`, `a_rule_that_goes_leaves_the_game_style`, `a_rule_that_goes_off_names_the_pane` and `the_same_rules_change_nothing`. Make sure that the number rises one time for each change. Verify with `cargo nextest run -p mu-model --test line_styles --locked`. Covers: A change of the style rules changes the lines that a pane holds
- [ ] 5.4 Show the warning of a failed rule and reset the finder at a connect, with the tests `a_failed_pattern_warns_one_time` and `a_connect_turns_a_style_on_again`. Make sure that a page with a failed rule wakes the driver. Verify with `cargo nextest run -p mu-model --test line_styles --locked`. Covers: A pattern that fails turns its style off in the client

## 6. The terminal client

- [ ] 6.1 Read the lines of a window again when `styles` differs, with the test `new_styles_reload_the_window`, which also checks that a scrolled pane keeps its top line. Make sure that the window reads no line again for the same number. Verify with `cargo nextest run -p mu-tui --locked -E 'test(=new_styles_reload_the_window)'`. Covers: A change of the style rules changes the lines that a pane holds
- [ ] 6.2 Add `in_match` to `Watch` and to the hook of `chain_panic_hook`, with the tests `a_panic_in_a_match_runs_no_hook` and `a_panic_after_a_match_runs_the_hook`. Make sure that the mark clears after a panic. Verify with `cargo nextest run -p mu-tui --test screen --locked`. Covers: A panic in a match does not end the client
- [ ] 6.3 Add the tests `a_line_rule_colors_a_name` and `a_reload_colors_a_shown_line` on the built binary. Make sure that the second one waits until the line shows before it reloads. Verify with `cargo nextest run -p mu-cli --test client --locked -E 'test(/a_line_rule_colors|a_reload_colors/)'`. Covers: Each part of the chrome has a style; A change of the style rules changes the lines that a pane holds
- [ ] 6.4 Update the pages of the client and of other clients. Make sure that no page says that mu has no highlights. Verify by a read of `docs/src/content/docs/guides/client.md`: a person learns that a line rule colors text, in the output panes only. Verify by a read of `docs/src/content/docs/index.mdx`: a person learns that a line rule colors text. Verify by a read of `docs/src/content/docs/other-clients/index.md`: a person learns that a line rule colors text. Verify by a read of `docs/src/content/docs/other-clients/atlantis.md`: a person learns that a line rule colors text. Verify by a read of `docs/src/content/docs/other-clients/tinyfugue.md`: a person learns that a line rule colors text. Covers: none
- [ ] 6.5 Update the decision pages and the glossary. Make sure that they say which side finds the styles, and why. Verify by a read of `docs/src/content/docs/decisions/client-chrome.md`: a reader learns that a line rule can change the colors of a line of a game. Verify by a read of `docs/src/content/docs/decisions/client-layers.md`: a reader learns that the server holds the rules, that the client core finds the text, and why. Verify by a read of `docs/src/content/docs/glossary.md`: a reader learns that a line rule can also give a style. Covers: none

## 7. Checks

- [ ] 7.1 Add the change note of the kind Added. Make sure that the note passes its check. Verify with `mise run lint:changes`. Covers: none
- [ ] 7.2 Try the use of the owner with a temporary home and the fake game: five worlds, one rule in `global.toml`. Make sure that the name has its color in each world, and that a reload changes it on the screen. Verify with `cargo nextest run -p mu-cli --test client --locked -E 'test(=one_rule_colors_a_name_in_five_worlds)'`. Covers: Only a line of the game gets the style of a rule
- [ ] 7.3 Run every check of the workspace and of the pages. Make sure that each one passes. Verify with `mise run check` and `mise run docs:check`. Covers: none

## Workflow follow-up

- Archive the change after the merge, and then run the project skill `tracking-audit`.
