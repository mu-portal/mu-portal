# Tasks

## 1. The copy and the lock

- [ ] 1.1 Read the pages of SQLite about `PRAGMA locking_mode` and `VACUUM INTO`. Make sure that they state when the lock ends and that the target can be an empty file. Verify by a read of `openspec/changes/format-copies/explore.md`: A1 names what the page says. Covers: none
- [ ] 1.2 Put the read of the format, the copy and the migration of `connect` under one lock, as D1 says. Add the unit test `four_opens_make_one_copy` to `private_file.rs`, with a second migration that fails if it runs two times, and `four_opens_of_the_format_1` to `presence/store.rs` with the file of the format 1. Make sure that both fail without the lock, and that they pass with it. Verify with `cargo nextest run -p mu-identity -p mu-server --lib --locked -E 'test(four_opens)'`. Covers: One open at a time moves a presence file
- [ ] 1.3 Give the copy the next free name, as D2 says. Change the unit tests of `private_file.rs`: `another_copy_gets_the_next_name`, `a_copy_with_the_same_data_stays`, `another_thing_keeps_its_name`, `a_link_to_the_file_is_no_copy` and `a_copy_that_fails_stops_the_move`. The first one starts with other copies at `.format-1` and `.format-1.2` and expects the new one at `.format-1.3`. The second one also has a gap in the numbers before the equal copy, and an equal copy that others can read, which does not count. Make sure that no test expects a refusal because of an old copy. Verify with `cargo nextest run -p mu-identity --lib --locked`. Covers: The server copies a presence file before it moves it
- [ ] 1.4 Change `crates/mu-server/tests/presence.rs` for the scenarios of the copy: `the_copy_of_the_format_1`, `a_copy_from_an_earlier_start`, `two_copies_from_earlier_starts`, `a_copy_with_the_same_data`, `another_thing_at_the_path_of_the_copy`, `a_path_that_the_server_cannot_write` and `a_file_of_the_current_format`. Make sure that each scenario has its test. Verify with `cargo nextest run -p mu-server --test presence --locked`. Covers: The server copies a presence file before it moves it

## 2. The deletion of the copies

- [ ] 2.1 Add the function of D3 to `private_file.rs`, with the unit tests `only_a_copy_of_the_kind_is_deleted` and `each_copy_that_stays_is_named`, which has two copies that cannot be read. Make sure that a link, a directory, a file of another kind and a name with another ending stay. Verify with `cargo nextest run -p mu-identity --lib --locked`. Covers: A removed record leaves no copy; A revoke leaves no copy of the device file
- [ ] 2.2 Delete the copies when a record goes, as D5 says. Add `a_forget_deletes_the_copies`, `a_revoke_deletes_the_copies`, `a_revoke_with_no_record_deletes_the_copies`, `a_file_that_is_no_copy_stays`, `a_copy_that_the_server_cannot_delete`, `a_deletion_runs_again_after_a_new_report` and `a_write_with_no_removed_record_keeps_the_copies` to `crates/mu-server/tests/presence.rs`. Make sure that the log line of a move comes only from the open that moved the file. Verify with `cargo nextest run -p mu-server --test presence --locked`. Covers: A removed record leaves no copy
- [ ] 2.3 Delete the copies at a revoke, as D4 says. Add `a_revoke_deletes_two_copies`, `a_revoke_keeps_other_files`, `a_revoke_with_a_copy_that_stays` and `a_failed_revoke_does_not_say_revoked` to `crates/mu-cli/tests/pairing.rs`, beside `a_revoked_device_cannot_connect` and `a_revoke_of_an_unknown_device`. Make sure that the device cannot connect also when a copy stays. Verify with `cargo nextest run -p mu-cli --test pairing --locked`. Covers: A revoke leaves no copy of the device file; mu device revoke removes a device

## 3. Documentation

- [ ] 3.1 Change the rules of the copy in the page on stored data. Make sure that the page states the lock, the names, the equal copy and the deletion. Verify by a read of `docs/src/content/docs/contributing/stored-data.md`: a developer who adds a second format to a private file learns what mu does with the copies, and that this needs no code. Covers: none
- [ ] 3.2 Change the part on the files in the guide for devices. Make sure that the guide states the names of the copies and what deletes them. Verify by a read of `docs/src/content/docs/guides/devices.md`: a person learns that a revoke and a forget delete the copies, and what to do if a copy stays. Covers: none
- [ ] 3.3 Add the change notes of the kinds Changed and Fixed. Make sure that the notes pass their check. Verify with `mise run lint:changes`. Covers: none

## 4. Checks

- [ ] 4.1 Run every check of the workspace, of the docs and of the specs. Make sure that each one passes. Verify with `mise run check`, `mise run docs:check` and `mise run lint:specs`. Covers: none
