# Tasks

The scenario tests of a built-in type run `mu world match` or `mu world show` in `crates/mu-cli/tests/world_config.rs`. A test name below is the name of its scenario in snake case.

## 1. The rules of the built-in types

- [ ] 1.1 Add the field `rules` to `Quirks`, update `built_in_types_hold_only_quirks_and_scripts` in `crates/mu-core/tests/world_config.rs` to allow rules, and add `the_built_in_rules_keep_main` there. Verify with `cargo nextest run -p mu-core --test world_config --locked`. Covers: Built-in types set only quirks and line rules
- [ ] 1.2 Turn the defaults off in the tests of each scenario that the delta of `line-rules` and the two changed scenarios of `world-config` edit, with `disable.rules` in `global.toml`, before the rules exist. It loads only after 1.3, so make both in one commit. Verify with `cargo nextest run -p mu-cli --test world_config --locked`. Covers: A rule is a match part and actions; The fields of a rule are checked at the load; A pattern has the full syntax of fancy-regex; A stream name comes from a template; A bad name is reported once; A capture can span several lines; Each rule that matches applies; A rule with stop ends the check; A stop holds for the lines of a capture; Rules and scripts accumulate; Disable names rules and scripts apart
- [ ] 1.3 Add `mux-page` and `mux-channel` to the TOML files of the types as D2 and D3 say, with a test for each scenario of "The line rules of the built-in types": `the_rules_of_each_type`, `a_rule_off_for_each_world`, `a_rule_of_the_user_with_the_id_of_a_default` and `a_rule_of_the_user_with_stop`. Verify with `cargo nextest run -p mu-cli --test world_config --locked`. Covers: The line rules of the built-in types
- [ ] 1.4 Add the tests of the pages: `pages_of_tinymux`, `pages_of_pennmush`, `pages_of_rhostmush`, `pages_of_evennia`, `pages_of_aresmush`, `lines_that_are_not_pages` and `lines_that_are_not_pages_on_the_other_servers`. Verify with `cargo nextest run -p mu-cli --test world_config --locked`. Covers: A default rule finds each page
- [ ] 1.5 Add the tests of the channels: `channels_of_tinymux`, `channels_of_rhostmush`, `channels_of_evennia`, `channels_of_pennmush`, `channels_of_aresmush`, `a_page_of_aresmush_is_no_channel` and `the_edges_of_a_channel_name`, which covers the test name `a_channel_name_at_the_edges` of I1. Verify with `cargo nextest run -p mu-cli --test world_config --locked`. Covers: A default rule finds each channel line
- [ ] 1.6 In `crates/mu-server/tests/live_games.rs`, assert that each line from the game with the mark of a page has the streams `pages` and `main`, on TinyMUX, AresMUSH and Evennia. Read the lines that each game prints, and if a format differs from D3, change the pattern and its scenario. Verify with `mise run test:games`, which needs Docker. Covers: A default rule finds each page
- [ ] 1.7 Run the whole suite, and repair each older test that a default rule changes, by the form of D5. Make sure that no expected result changes for another reason. Verify with `mise run check`. Covers: none

## 2. The notice of the client

- [ ] 2.1 Give the notice only for a line that no pane takes, in `crates/mu-tui/src/update.rs`. In `crates/mu-tui/tests/update.rs`, turn `a_line_in_two_streams_gives_a_notice_for_the_stream_with_no_output` into `a_line_that_one_output_shows_gives_no_notice`, and add `a_stream_alone_after_a_line_that_showed`. Verify with `cargo nextest run -p mu-tui --test update --locked`. Covers: A stream with no output gets one notice

## 3. The documentation

- [ ] 3.1 Write the pages of D6: `configuration.md`, `layouts.md` and `world-type-profiles.md`, with no issue number. Make sure that the examples of `mu world match` in the guide print what the binary prints, because the defaults add streams to them. Verify with `mise run check` and by review. Covers: none
