# Tasks

## 1. The tests of the links

- [ ] 1.1 Add the test `a_link_to_nothing_with_no_lua_name_is_ignored` to `crates/mu-cli/tests/world_config.rs`, for a link at `scripts/global`, `scripts/games`, `scripts/games/alpha` and `scripts/global/.#a.lua`. Make sure that stdout is `alpha/aria`, stderr is empty and the exit status is 0 for each one. Verify with `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_link_to_nothing_with_no_lua_name_is_ignored)'`. Covers: A link to nothing under scripts counts by its name
- [ ] 1.2 Add the test `a_link_to_nothing_with_a_lua_name_is_an_error` to the same file, for a link at `scripts/global/b.lua`. Make sure that stderr names the link and the exit status is 1. Verify with `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_link_to_nothing_with_a_lua_name_is_an_error)'`. Covers: A link to nothing under scripts counts by its name

## 2. The scenarios with a test

- [ ] 2.1 Make sure that the test of the scenario "An older server that sends neither table" passes. Verify with `cargo nextest run -p mu-cli --lib --locked -E 'test(=config_verb::tests::tables_that_an_older_server_does_not_send_have_their_defaults)'`. Covers: mu config show prints the defaults of a table that the server does not send
- [ ] 2.2 Write the new names of the two requirements into the two comments of `crates/mu-cli/tests/journal_backup.rs` that name them. Make sure that the test of the scenario "A restored world keeps its id" passes. Verify with `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_restored_world_keeps_its_key)'`. Covers: A restored journal has the identity of its backup
- [ ] 2.3 Make sure that the tests of the scenarios "A version 2 line with no world id", "A version 1 line with a world id" and "A world id with two names" pass. Verify with `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_version_2_line_without_a_world_key_is_refused) | test(=a_version_1_line_with_a_world_key_is_refused) | test(=an_id_with_two_world_names_is_refused)'`. Covers: A restore refuses a backup that fails its check
- [ ] 2.4 Make sure that the tests of a version 1 backup pass. Verify with `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_restore_of_a_version_1_backup) | test(=a_backup_of_the_restored_journal_has_the_version_2) | test(=a_changed_text_in_a_version_1_backup)'`. Covers: A restore reads a backup of the version 1
- [ ] 2.5 Make sure that the test of the scenarios "An undo that cannot add the world again" and "A reload adds the world that a failed undo left out" passes. Verify with `cargo nextest run -p mu-server --test store --locked -E 'test(=an_undo_that_cannot_add_the_world_again)'`. Covers: A failed step undoes the steps before it
- [ ] 2.6 Make sure that the test of the record in the scenario "A restart while the server reads the password of a world" passes. Verify with `cargo nextest run -p mu-server --test host --locked -E 'test(=a_restart_during_the_password_read_of_the_start_records_the_world_up)'`. Covers: A restart brings the worlds back
- [ ] 2.7 Make sure that a server connects a world that its record holds as up. Verify with `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=hand_connected_world_comes_back)'`. Covers: A restart brings the worlds back

## 3. The whole change

- [ ] 3.1 Make sure that the change is valid. Verify with `openspec validate change-spec-config-journal --strict`. Covers: none
- [ ] 3.2 Make sure that every check of the workspace passes. Verify with `mise run check`. Covers: none

## Workflow follow-up

- Archive the change in its own pull request after the merge, and run the skill `tracking-audit`.
