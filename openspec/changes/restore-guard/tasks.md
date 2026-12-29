# Tasks

## 1. The turn of a restore

- [ ] 1.1 Add `Hold` with its three states and `RestoreTurn` in `crates/mu-core/src/hold.rs`, and use it in the portal and the sessions in the place of the bool (D1). Unit tests `one_restore_has_the_turn`, `a_released_hold_gives_no_turn` and `a_dropped_turn_waits_again`. Make sure that the tests of the hold and of the held portal pass. Verify with `cargo nextest run -p mu-core --lib --test restore_hold --locked -E 'test(/hold|held|release|turn/)'`. Covers: One restore runs at a time; A restore needs a server that waits for it
- [ ] 1.2 Take the turn in `restore` of `crates/mu-server/src/backup.rs` after the checks of the journal, keep it to the release, and give the two refusals their codes and texts (D2, D3). Tests in `service.rs`: `a_restore_during_an_upload_is_refused`, `a_restore_before_the_release_is_refused` and `a_restore_after_a_client_that_left`. Make sure that each one passes. Verify with `cargo nextest run -p mu-server --lib --locked -E 'test(/a_restore_/)'`. Covers: One restore runs at a time
- [ ] 1.3 Test the refusals of the verb with the built binary in `crates/mu-cli/tests/journal_backup.rs`: `a_restore_needs_the_flag` and `a_second_restore_after_an_empty_backup`. The tests of a journal with events and of a memory journal keep their texts. Make sure that the whole file passes. Verify with `cargo nextest run -p mu-cli --test journal_backup --locked`. Covers: A restore needs a server that waits for it

## 2. The ids after the swap

- [ ] 2.1 Give the failed names from `WorldIds::refresh` and `Portal::refresh_ids`, print the cause in the two log lines, and end the restore with the error of D3 with no release (D4). Test in `service.rs`: `an_id_that_the_journal_cannot_store_keeps_the_worlds`. Unit test in `world_ids.rs`: `a_refresh_gives_the_names_that_failed`. Make sure that both pass. Verify with `cargo nextest run -p mu-core -p mu-server --lib --locked -E 'test(/a_refresh_|an_id_that_the_journal_cannot_store/)'`. Covers: A restore says that the journal cannot store an id
- [ ] 2.2 Add the lock of the reports to `Presence`, take it for each report and from `finish` to the end of `follow` (D5). Test in `service.rs`: `a_report_waits_for_the_new_ids`. Make sure that it fails without the lock and passes with it. Verify with `cargo nextest run -p mu-server --lib --test presence --test host --locked -E 'test(/a_report_waits|restore/)'`. Covers: A report during a restore uses the ids of the restored journal

## 3. The pages and the notes

- [ ] 3.1 Say in the guide which server takes a restore, what a second restore gets, and what to do after an id that the journal cannot store. Say in the decision page what happens to such an id. Name the refusals in the comment of `RestoreJournal` in `crates/mu-proto/proto/mu/v1/portal.proto`. Make sure that the check of the site passes. Verify with `mise run docs:check`. Verify by a read of `docs/src/content/docs/guides/journal-backup.md`: a person learns that only a waiting server takes a restore, and what to do after each new error. Verify by a read of `docs/src/content/docs/decisions/ids-and-names.md`: a world gets no other id than the one of the journal after a restore, also if the journal fails. Covers: none
- [ ] 3.2 Add the change notes of the kinds Changed and Fixed. Make sure that the lint of the notes passes. Verify with `mise run lint:changes`. Covers: none
- [ ] 3.3 Run each check of the workspace. Make sure that all of them pass. Verify with `mise run check`. Covers: none
