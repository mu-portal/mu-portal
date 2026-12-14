# Tasks

## 1. The filter and the reasons in mu-core

- [ ] 1.1 Add `compile_folded` to `crates/mu-core/src/rules.rs`, and `Filter` and `Plan::retain` of D1, D2 and D3 to the import module, with the unit tests `the_filter_with_include_and_exclude`, `the_filter_ignores_case`, `the_filter_changes_no_id`, `retain_drops_the_notes_of_a_world_left_out` and `a_pattern_with_no_match_is_reported`. Make sure that the tests pass. Verify with `cargo nextest run -p mu-core --locked -E 'test(filter) | test(retain) | test(pattern)'`. Covers: A filter chooses the worlds by their id
- [ ] 1.2 Add the reasons of D4 to `Note::NoLogin` and `Note::AntiIdle`, with the unit tests `each_no_login_names_its_reason` and `each_anti_idle_note_names_its_reason`, and update the tests of the notes. Make sure that the tests pass. Verify with `cargo nextest run -p mu-core --locked -E 'test(beipmu)'`. Covers: The login comes from the connect string; The import takes the connection settings

## 2. The command

- [ ] 2.1 Add `--include` and `--exclude` and the preview line of D5 to `mu world import beipmu`, with the binary tests `an_excluded_world_is_not_added`, `include_and_exclude_choose_the_worlds`, `a_world_that_is_left_out_is_not_named`, `a_bad_pattern_stops_before_the_file`, `a_pattern_that_matches_nothing_warns` and `a_dry_run_shows_only_the_filtered_worlds`. Update `a_dry_run_reaches_no_server_and_writes_nothing` for the character set, and `no_output_and_no_file_holds_a_password` for one world of each reason. Make sure that the tests pass. Verify with `cargo nextest run -p mu-cli --locked -E 'binary(world_import) | test(world_import)'`. Covers: A filter chooses the worlds by their id; The login comes from the connect string; The import takes the connection settings; A dry run writes nothing

## 3. Documentation and checks

- [ ] 3.1 Add the filter, the reasons and the numbering of equal ids to the section of the import in the configuration guide, and add the change note. Make sure that the page names no issue. Verify with `mise run lint:changes`. Covers: none
- [ ] 3.2 Make sure that every check of the workspace passes. Verify with `mise run check`. Covers: none
