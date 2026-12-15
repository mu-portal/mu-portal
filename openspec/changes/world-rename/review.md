---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-15T15:09:40+00:00
head: 684714fe1eb9d7c142cd5681c4698339fa5114a9
round: 1
next_id: 20
lenses:
  spec-lint: ok
  plan-approach: partial
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Incomplete lenses

- plan-approach: partial, gaps: 2
  - Not checked against a source: that refinery 0.10.0 stops at rusqlite 0.40, and that the repository of rusqlite_migration plans no release for rusqlite 0.44 (the rejected alternative of D3).
  - Not checked: that the workspace used rusqlite 0.43 until two days before this change (clarify Q1). No git read was available.

The verdict covers only what the lenses checked. While the `ctl-lens` row of an incomplete lens is open, the verdict cannot be `approve`.

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| mu world rename <old> <new> | goal | mu world rename gives a world a new id; The rename verb follows the rules of the world verbs; A rename refuses a world that is not disconnected; A rename refuses a world that it cannot move; A rename refuses an id that it cannot take; A rename refuses an id that the journal knows; A rename refuses a server that cannot do it; A failed step undoes the steps before it; A rename that the server cannot finish exits with status 1; A rename applies only its own world; An attached client follows a rename; A rename gives the layout entries the new key; A rename into a game that exists keeps the connection |
| The world keeps its scripts | goal | A rename moves the scripts of the character; A rename into a new game copies the game |
| The world keeps its stored password | goal | A rename moves the item that the server made; A rename keeps a reference that the server did not make |
| The world keeps its stored history | goal | A rename keeps the history of the world; The journal gives the history of a world a new id; Each world of the file has a world key; The server moves an older journal file to the current format |
| A new verb, `mu world rename <old> <new>`, and a new API call, `RenameWorld`. | what-changes | mu world rename gives a world a new id; The rename verb follows the rules of the world verbs; A rename refuses a world that is not disconnected; A rename refuses a world that it cannot move; A rename refuses an id that it cannot take; A rename refuses an id that the journal knows; A rename refuses a server that cannot do it; A failed step undoes the steps before it; A rename that the server cannot finish exits with status 1; A rename applies only its own world; An attached client follows a rename |
| The server moves the character file and the scripts of the character. | what-changes | mu world rename gives a world a new id; A rename moves the scripts of the character |
| The server moves the secret item that it made for the world. | what-changes | A rename moves the item that the server made; A rename keeps a reference that the server did not make |
| The server gives the entry of the world in each `[world-layouts]` table its new key. | what-changes | A rename gives the layout entries the new key |
| The server gives the history of the world in the journal its new id. | what-changes | A rename keeps the history of the world; The journal gives the history of a world a new id |
| `<new>` is any valid world id. If its game part has no game file, the new game gets a copy of the old game file. It also gets a copy of the directory `scripts/games/<old game>/`. | what-changes | A rename into a new game copies the game; A rename into a game that exists keeps the connection |
| The journal file gets the format 2. A new table `worlds` maps a world key, a ULID, to the current id of the world. | what-changes | Each world of the file has a world key |
| Each event stores the key, and the hash chain covers the key. A rename then changes one row of `worlds` and no event. | what-changes | Each event of the file is chained by a hash; Each world of the file has a world key; The journal gives the history of a world a new id |
| **BREAKING** At the open of a journal file of the format 1, a build with this change moves the file to the format 2. An older build does not open the new file. | what-changes | The server moves an older journal file to the current format; The check of a restart reads the journal file; A journal file of a later format stops the start |
| **BREAKING** Each hash of the chain changes, and the genesis text becomes `mu-journal-v2`. The journal id, the sequence numbers, the event ids and the origins stay. | what-changes | Each event of the file is chained by a hash; The server moves an older journal file to the current format |
| The migration runs through the crate `rusqlite_migration`. It checks the old chain first, and it writes the new file beside the old one. Then it checks the new chain and keeps a copy of the old file as `<file>.format-1`. Last, it puts the new file in place. | what-changes | A migration checks the old chain first; A migration keeps a copy of the old file; A migration never replaces a copy; The new file takes the place of the journal only when it is complete; The server reports a migration; A span for a migration of the journal |
| A backup gets the version 2, with the world key of each event. `mu journal restore` reads the versions 1 and 2. | what-changes | The header of a backup names the journal; An event line holds each field of the event; The repository defines the lines of a backup with a JSON Schema; A restored journal keeps the identity of the backup; A restore refuses a backup that does not check; A restore reads a backup of the version 1 |
| A restore of a version 1 backup checks the old chain and then computes the new one. | what-changes | A restore reads a backup of the version 1; A restored journal keeps the identity of the backup |
| `rusqlite` goes back from 0.44 to 0.43, because `rusqlite_migration` 2.9.0 needs `rusqlite` 0.43. A Renovate rule holds it there. | what-changes | none |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | No decision makes the world of a backup line the id at the start of the backup. D7 reads the current name with each page, and the backup reads its pages lazily, so a rename during a backup gives one key two names, and the restore of that backup refuses it. | specs/journal-backup/spec.md > Requirement: An event line holds each field of the event — "`world` SHALL be the id that the world has at the start of the backup." | In D7, take the map of world keys to names with the head of the backup, and write `world` of each line from that map; or make a rename wait while a backup streams. Add a test with a rename between two pages. |  |  | unmet-requirement |
| R-2 | plan-approach | blocker | in-change | D9 puts the refusal of a server that waits for a restore in the store, and a store refusal maps to invalid_argument. No decision gives the failed_precondition status that the requirement names. | specs/world-rename/spec.md > Requirement: A rename refuses a server that cannot do it — "WHILE the server waits for a restore, a `RenameWorld` call SHALL fail with `failed_precondition`." | State in D9 or D13 how the wait reaches failed_precondition: the handler refuses before the store call as PortalError::WaitsForRestore does, or the store error gets a variant that write_status maps to failed_precondition. Assert the status in a test of the API. |  |  | unmet-requirement |
| R-3 | plan-approach | blocker | in-change | The item of What Changes for the rusqlite pin and the Renovate rule has no requirement. D3 and task 1.1 build it, but the intent map has no requirement to name for it. | proposal.md > What Changes — "`rusqlite` goes back from 0.44 to 0.43, because `rusqlite_migration` 2.9.0 needs `rusqlite` 0.43. A Renovate rule holds " | The spec rules keep library choices out of specs, so move this item from What Changes to Impact, which already names `rusqlite` at 0.43. |  | severity? suggestion 0.63 | unmet-requirement |
| R-19 | plan-approach | should-fix | in-change | lens plan-approach reported partial, gaps: 2 | review > lens-status — "plan-approach partial" | rerun the lens or accept the gap in the review |  |  | unmet-requirement |
| R-4 | plan-edges | should-fix | in-change | The journal rename of an old id with no event into a new id that holds events has no test. FileJournal updates zero rows of `worlds` there, so UNIQUE never fires and the no-event success path lets the rename through, while MemoryJournal refuses it. | specs/event-journal/spec.md > Requirement: The journal gives the history of a world a new id — "IF the journal holds an event under the id `<new>`, THEN the rename SHALL fail and change nothing." | Add the contract test `a_world_with_no_event_into_an_id_with_events_is_refused` to crates/mu-core/src/journal/contract.rs and `journal_contract!` in task 2.3. It records b1 for beta/bryn, renames alpha/aria to beta/bryn, and asserts WorldHasEvents. In D6, state that the check for events under the new id runs before the no-event success. The filter `test(with_events)` of task 2.3 selects the test. |  | severity? blocker 0.71 | unmet-requirement |
| R-5 | plan-edges | should-fix | in-change | The unit test `a_later_version_is_refused` asserts that version 2 is refused. Version 2 becomes the written and read version, and task 4.2 moves only the integration test `a_later_version_names_line_1` to 3. | crates/mu-cli/src/backup_format.rs:279 — "assert!(error.to_string().contains("version is 2"), "{error}");" | In task 4.1, change `a_later_version_is_refused` to replace the written version with 3 and assert `version is 3`. Add `a_version_1_header_reads` beside `a_header_round_trips`. Verify with `cargo nextest run -p mu-cli --locked -E 'test(later_version) \| test(header_round_trips) \| test(version_1_header)'`. |  |  | false-test |
| R-6 | plan-edges | should-fix | in-change | No test appends under the new id after a rename. If the name map of `Inner` keeps the old name, the next append for <new> makes a second row with the same name and fails on UNIQUE, or forks the key. | specs/event-journal/spec.md > Requirement: Each world of the file has a world key — "The key of a world SHALL never change." | Add the contract test `an_append_under_the_new_id_after_a_rename` in task 2.3. It renames alpha/aria (a1) to gamma/gil, appends a2 for gamma/gil, and asserts that a read of gamma/gil gives a1 then a2. Add a file unit test, `the_key_of_a_renamed_world_stays_at_the_next_append`, that asserts a1 and a2 store the same world_key. Name it in the Verify with line of task 2.3. |  |  | wrong-behaviour |
| R-7 | plan-edges | should-fix | in-change | The I4 test cannot fail for a migration that writes in place. In a directory of mode 0500, step 1 cannot open the WAL-mode file, so the run ends before steps 5 to 8. A probe of a WAL file in a 0500 directory failed with `attempt to write a readonly database`. | design.md > Invariants — "I4: A migration changes the journal file only by the last rename, after the new chain passed its check." | Add a unit test to task 3.2 in crates/mu-core/src/journal/migrate.rs: `a_new_file_that_fails_its_check_keeps_the_old_file`. Through a test seam, make the check of step 6 fail (for example a count mismatch) and assert that j.db keeps its bytes and that no j.db.format-1 exists. Change I4 to name this test. The filter `test(migrat)` selects it. |  |  | false-test |
| R-8 | plan-edges | should-fix | in-change | The migration is never tested on a format 1 file with a non-empty `-wal`, which is the state after the old build stopped without a clean close. Step 2 exists for that case, but each fixture of task 3.1 comes from a clean stop, so a lost checkpoint before the copy of step 5 is never exercised. | design.md > D4: A migration writes beside the journal file and swaps last — "Close the old file with a checkpoint, so the file holds each page and no `-wal` file stays." | Add the unit test `a_format_1_file_with_a_wal_migrates_each_event` in task 3.2. It builds a format 1 file through M1 and `link_v1`, appends the last events with NO_CKPT_ON_CLOSE so they stay in `-wal`, runs `migrate::run`, and asserts the event count, the last sequence number and that no `-wal` file remains. Name it in the filter of task 3.2. |  |  | wrong-behaviour |
| R-9 | plan-edges | should-fix | in-change | Check 7 compares the host, the port and the TLS value, but task 5.3 tests only the host. An implementation that compares the host alone passes both planned tests. | specs/world-rename/spec.md > Requirement: A rename into a game that exists keeps the connection — "IF the renamed world gets another host, another port or another TLS value from that game, THEN the rename SHALL fail and" | Add `a_game_with_another_port_is_refused` and `a_game_with_another_tls_is_refused` to crates/mu-cli/tests/world_rename.rs in task 5.3. Each one keeps the same host, changes one value, and asserts that stderr names `port` or `tls`, that the exit status is 1 and that characters/beta/aria.toml is absent. The filter `test(game)` selects both. |  |  | unmet-requirement |
| R-10 | plan-edges | should-fix | in-change | The requirement covers a symbolic link at the game file and at the game scripts directory, but task 5.2 tests the link check only on the character file and on its scripts directory. | specs/world-rename/spec.md > Requirement: A rename refuses a world that it cannot move — "These paths are the character file, its scripts directory, the game file and the scripts directory of the game." | Add `a_linked_game_file_is_refused` and `a_linked_game_scripts_directory_is_refused` to crates/mu-cli/tests/world_rename.rs in task 5.2, both for a rename into a new game (alpha/aria to beta/bryn). Each asserts that stderr names the linked path and `symbolic link`, that the exit status is 1, and that games/beta.toml is absent. The filter `test(refuse)` selects both. |  |  | unmet-requirement |
| R-11 | plan-edges | should-fix | deviates-design | A world that waits for its disconnect after a remove is not in `applied`, so check 2 refuses it first. Its error then lacks the 'disconnect first' text that the requirement asks for, and no test covers this case. | specs/world-rename/spec.md > Requirement: A rename refuses a world that is not disconnected — "A world that waits for its disconnect after a remove SHALL get the same refusal."; scope basis: design.md > D9: The checks run before the first write — "A refusal comes from one of these checks, in this order." | Add `a_world_that_waits_for_its_disconnect_is_refused` to crates/mu-cli/tests/world_rename.rs in task 5.2. It connects alpha/aria, removes it, renames it, and asserts that stderr names alpha/aria and contains `disconnect`. In D9, run the `leaving` part of check 4 before check 2. |  | scope? in-change 0.92 | unmet-requirement |
| R-12 | plan-edges | should-fix | in-change | No test checks that an event line has exactly the fields of its header's version. read_event takes no version, so a single struct with an optional world_key would accept a v2 line with no key or a v1 line with one. | specs/journal-backup/spec.md > Requirement: A restore refuses a backup that does not check — "A line does not have the fields of its format." | Add `a_version_2_line_without_a_world_key_is_refused` and `a_version_1_line_with_a_world_key_is_refused` to crates/mu-cli/tests/journal_backup.rs in task 4.2. Each asserts that stderr names the line and that the exit status is 1. Give read_event the version of the header. Task 4.2 runs the whole binary, so no filter change is needed. |  |  | wrong-behaviour |
| R-13 | plan-edges | should-fix | in-change | Two unit tests use user_version 2 as 'another format': `another_format_is_refused` and the check_header test. Format 2 is the current format after this change, so both test a value inside the range, and no task moves them to format 3. | crates/mu-core/src/journal/file.rs:1503 — "edit(&path, "PRAGMA user_version = 2");" | In task 3.5, change both tests to `PRAGMA user_version = 3` with `found: 3`. Add a format 0 case with the application id that asserts a refusal, so the lower side is tested too. Verify with `cargo nextest run -p mu-core --locked -E 'test(another_format) \| test(check_header)'`. |  |  | false-test |
| R-14 | plan-fit | should-fix | in-change | The M2 hook and the v1 restore both re-key each world name and recompute each hash with D2; the design plans two separate implementations. | design.md > D3: The migration runs through rusqlite_migration, and rusqlite goes back to 0.43 — "The hook gives each distinct world name a new key and writes each row with the hash of D2." | Name one function in migrate.rs (rekey v1 rows to v2 with link) that the M2 hook and the FileJournal restore both call, and list it in Reuse. |  |  | drift |
| R-15 | plan-approach | suggestion | in-change | D13 and task 5.1 add the value `renamed` to `WorldChange`, but in the proto `WorldChange` is a message with one `world` field. The values are in `WorldChangeKind`. The plan does not say where the CLI gets `<new>` for its line. | design.md > D13: The API and the verb — "`world` with the new value `renamed` of `WorldChange`" | Name `WorldChangeKind` (a new `WORLD_CHANGE_KIND_RENAMED`) in D13 and task 5.1. Say that the verb takes `<new>` from its arguments, or that the response carries it. |  |  |  |
| R-16 | plan-approach | suggestion | in-change | The mitigation of the disk-space risk says the guide states the need, but no task or part of D15 names the disk space. | design.md > Risks / Trade-offs — "A full disk gives an error with the path. The old file stays, and the guide states the need." | Add to task 4.4 that the guide states the free space a migration needs: three copies of the journal file. |  | severity? should-fix 0.84 |  |
| R-17 | plan-approach | suggestion | in-change | The mitigation of the risk of old backup hashes says the guide asks for a new backup after the migration, but task 4.4 does not name it. | design.md > Risks / Trade-offs — "The guide says that a new backup is due after the migration." | Add to task 4.4 that the guide says to make a new backup after the migration. |  | severity? should-fix 0.85 |  |
| R-18 | plan-approach | suggestion | in-change | S2 stores the new item in the store of `[secrets].store`, not in the store of the old item. A server with no store fails at S2, after S1, and undoes. A server whose store is now 1Password moves a Keychain item to 1Password. No check of D9 covers this, and Not covered does not list it. | design.md > D10: The secret item moves by a read, a store and a delete — "S2 calls `store` with the `ItemInfo` of `<new>`, and S10 calls `delete` for the old reference." | Add a check to D9 that the server has a store, and say whether the new item goes to the store of the old item or to `[secrets].store`. Or list the case under Not covered. |  | severity? should-fix 0.68 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 684714fe1eb9d7c142cd5681c4698339fa5114a9 | 697eb8c7b155d40bca5c5cc3097ad9fda548f567d2ddc766c2ed12955638756c | 9874add138da | changes-requested | 19 | 0 | 0 | 0 |  |

## Judge

judge: 36 questions, 0.002 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: The local source of rusqlite_migration 2.9.0 confirms D3: it needs rusqlite 0.43.0, runs every pending migration in one transaction, runs the SQL before the hook, and keeps the count in user_version.
- plan-approach: The intent map takes the bullets directly under What Changes. The subsections under that heading (what is not in the change, choices, differences) are scope and notices, not parts of the ask.
- plan-approach: The citations checked hold at head: link and its field order, genesis, check_header, swap_in, sync_dir, remove_new, leftover, connect with NO_CKPT_ON_CLOSE, Retired::Stays, WorldEdit, the leaving map, PasswordStore with four methods, write_new and write_whole, the free proto field numbers, traced, the stderr layer at WARN, and the start of telemetry before open_journal.
- plan-edges: I1: Each hash of a format 2 file equals link over the row before it and its world key \| enforced at crates/mu-core/src/journal/file.rs check \| boundary test a_test_recomputes_the_chain (task 2.2)
- plan-edges: I2: A rename changes no row of events and no hash \| enforced at the schema of D1 (rename touches worlds only) \| boundary test a_rename_changes_no_hash (task 5.4)
- plan-edges: I3: No two rows of worlds have the same name \| enforced at UNIQUE on worlds.name \| boundary test an_id_with_events_is_refused; the old-id-with-no-row side is untested (ped-1)
- plan-edges: I4: A migration changes the journal file only by the last rename, after the new chain checks \| enforced at migrate::run \| boundary test a_failed_migration_keeps_the_old_file cannot fail for an in-place write (ped-3)
- plan-edges: I5: A migration never replaces or deletes <file>.format-1 \| enforced at step 4 of D4 \| boundary tests a_copy_of_another_journal_stops_the_start and an_equal_copy_of_an_earlier_try (both sides of the equality)
- plan-edges: I6: A new file and a migrated file have one schema \| enforced at the migration list of D3 \| boundary test a_new_file_and_a_migrated_file_have_one_schema
- plan-edges: I7: A rename writes nothing before each check of D9 passes \| enforced at Store::rename_world \| boundary test a_refused_rename_changes_nothing
- plan-edges: I8: A failed step from S1 to S7 leaves <old> as it was, or names each leftover \| enforced at the undo list of D8 \| boundary tests a_failed_layer_write_undoes_the_rename and an_undo_that_fails_names_the_leftovers
- plan-edges: I9: The journal rename is the last step with an undo \| enforced at the step order of D8 \| boundary test a_journal_that_refuses_the_rename_undoes_the_files
- plan-edges: I10: A rename never deletes a secret item that the server did not make \| enforced at PasswordStore::owns \| boundary tests a_keychain_item_of_the_user_stays and an_env_reference_stays
- plan-edges: I11: The span journal.migration carries no path and no event text \| enforced at migrate.rs \| boundary test none (review only, as design states)
- plan-edges: I12: Each world_key of events has a row in worlds \| enforced at check of file.rs \| boundary test an_event_with_no_world_row_fails_the_check
- plan-edges: I13: The key of a world never changes, also across a rename \| enforced at the name map of Inner \| boundary test none (ped-2)
- plan-edges: I14: An event line has exactly the fields of its header version \| enforced at backup_format::read_event \| boundary test none (ped-8)
- plan-edges: I15: One backup world_key maps to one id and one id to one key \| enforced at the restore of D7 \| boundary test a_key_with_two_world_ids_is_refused covers one direction only
- plan-edges: I16: A later journal format and a later backup version are refused \| enforced at migrate::state and read_header \| boundary tests the later_format tests; older unit tests still use 2 (ped-9, ped-10)
- plan-edges: I17: A rename into an existing game keeps host, port and TLS \| enforced at check 7 of D9 \| boundary test host only (ped-5)
- plan-edges: Probe: a WAL-mode SQLite file in a directory of mode 0500 refuses even a read (attempt to write a readonly database), and keeps its bytes. The script and its output are in the probe directory of the handoff.
- plan-edges: Past the limit of 10 findings, these were not raised: should-fix no-boundary-test for a name with two keys in a version 2 backup (task 4.2 tests only a key with two names); should-fix no-boundary-test for the error status of a failed migration span (no test in task 3.6); suggestion property-candidate for a migration that keeps every field of any v1 events, as a proptest in crates/mu-core/src/journal/migrate.rs after chain_holds_for_any_events in crates/mu-core/src/journal/file.rs; suggestion unlisted-edge for a symbolic link inside scripts/games/<old game> that S3 copies, and for a <file>.format-1 that is a symbolic link to the journal file and therefore compares equal.
- plan-edges: Not raised because Not covered lists it: anchor_seq above 0, a crash between S2 and S9, and a second process that edits the files during a rename.
- plan-fit: Reuse helpers swap_in, sync_dir, remove_new, leftover and check in file.rs are private fns; migrate.rs needs pub(super) on them. Not a finding.
- plan-fit: Other Reuse rows (add_world, write_whole, write_new, world_root, delete_made_item, new_files paths) exist and are the closest patterns.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: An event line holds each field of the event"],"`world` SHALL be the id that the world has at the start of the backup."] |  |  |  |  |  | No decision makes the world of a backup line the id at the start of the backup. D7 reads the current name with each page, and the backup reads its pages lazily, so a rename during a backup gives one key two names, and the restore of that backup refuses it. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-rename/spec.md","Requirement: A rename refuses a server that cannot do it"],"WHILE the server waits for a restore, a `RenameWorld` call SHALL fail with `failed_precondition`."] |  |  |  |  |  | D9 puts the refusal of a server that waits for a restore in the store, and a store refusal maps to invalid_argument. No decision gives the failed_precondition status that the requirement names. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"`rusqlite` goes back from 0.44 to 0.43, because `rusqlite_migration` 2.9.0 needs `rusqlite` 0.43. A Renovate rule holds it there."] |  |  |  |  | severity? suggestion 0.63 | The item of What Changes for the rusqlite pin and the Renovate rule has no requirement. D3 and task 1.1 build it, but the intent map has no requirement to name for it. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Requirement: The journal gives the history of a world a new id"],"IF the journal holds an event under the id `<new>`, THEN the rename SHALL fail and change nothing."] |  |  |  |  | severity? blocker 0.71 | The journal rename of an old id with no event into a new id that holds events has no test. FileJournal updates zero rows of `worlds` there, so UNIQUE never fires and the no-event success path lets the rename through, while MemoryJournal refuses it. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["path","crates/mu-cli/src/backup_format.rs",279] |  |  |  |  |  | The unit test `a_later_version_is_refused` asserts that version 2 is refused. Version 2 becomes the written and read version, and task 4.2 moves only the integration test `a_later_version_names_line_1` to 3. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/event-journal/spec.md","Requirement: Each world of the file has a world key"],"The key of a world SHALL never change."] |  |  |  |  |  | No test appends under the new id after a rename. If the name map of `Inner` keeps the old name, the next append for <new> makes a second row with the same name and fails on UNIQUE, or forks the key. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I4: A migration changes the journal file only by the last rename, after the new chain passed its check."] |  |  |  |  |  | The I4 test cannot fail for a migration that writes in place. In a directory of mode 0500, step 1 cannot open the WAL-mode file, so the run ends before steps 5 to 8. A probe of a WAL file in a 0500 directory failed with `attempt to write a readonly database`. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: A migration writes beside the journal file and swaps last"],"Close the old file with a checkpoint, so the file holds each page and no `-wal` file stays."] |  |  |  |  |  | The migration is never tested on a format 1 file with a non-empty `-wal`, which is the state after the old build stopped without a clean close. Step 2 exists for that case, but each fixture of task 3.1 comes from a clean stop, so a lost checkpoint before the copy of step 5 is never exercised. |
| R-9 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-rename/spec.md","Requirement: A rename into a game that exists keeps the connection"],"IF the renamed world gets another host, another port or another TLS value from that game, THEN the rename SHALL fail and change nothing."] |  |  |  |  |  | Check 7 compares the host, the port and the TLS value, but task 5.3 tests only the host. An implementation that compares the host alone passes both planned tests. |
| R-10 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-rename/spec.md","Requirement: A rename refuses a world that it cannot move"],"These paths are the character file, its scripts directory, the game file and the scripts directory of the game."] |  |  |  |  |  | The requirement covers a symbolic link at the game file and at the game scripts directory, but task 5.2 tests the link check only on the character file and on its scripts directory. |
| R-11 | 1 | 1 | should-fix | deviates-design | unmet-requirement | ["artifact",["specs/world-rename/spec.md","Requirement: A rename refuses a world that is not disconnected"],"A world that waits for its disconnect after a remove SHALL get the same refusal."] |  |  |  |  | scope? in-change 0.92 | A world that waits for its disconnect after a remove is not in `applied`, so check 2 refuses it first. Its error then lacks the 'disconnect first' text that the requirement asks for, and no test covers this case. |
| R-12 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/journal-backup/spec.md","Requirement: A restore refuses a backup that does not check"],"A line does not have the fields of its format."] |  |  |  |  |  | No test checks that an event line has exactly the fields of its header's version. read_event takes no version, so a single struct with an optional world_key would accept a v2 line with no key or a v1 line with one. |
| R-13 | 1 | 1 | should-fix | in-change | false-test | ["path","crates/mu-core/src/journal/file.rs",1503] |  |  |  |  |  | Two unit tests use user_version 2 as 'another format': `another_format_is_refused` and the check_header test. Format 2 is the current format after this change, so both test a value inside the range, and no task moves them to format 3. |
| R-14 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D3: The migration runs through rusqlite_migration, and rusqlite goes back to 0.43"],"The hook gives each distinct world name a new key and writes each row with the hash of D2."] |  |  |  |  |  | The M2 hook and the v1 restore both re-key each world name and recompute each hash with D2; the design plans two separate implementations. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D13: The API and the verb"],"`world` with the new value `renamed` of `WorldChange`"] |  |  |  |  |  | D13 and task 5.1 add the value `renamed` to `WorldChange`, but in the proto `WorldChange` is a message with one `world` field. The values are in `WorldChangeKind`. The plan does not say where the CLI gets `<new>` for its line. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"A full disk gives an error with the path. The old file stays, and the guide states the need."] |  |  |  |  | severity? should-fix 0.84 | The mitigation of the disk-space risk says the guide states the need, but no task or part of D15 names the disk space. |
| R-17 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"The guide says that a new backup is due after the migration."] |  |  |  |  | severity? should-fix 0.85 | The mitigation of the risk of old backup hashes says the guide asks for a new backup after the migration, but task 4.4 does not name it. |
| R-18 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D10: The secret item moves by a read, a store and a delete"],"S2 calls `store` with the `ItemInfo` of `<new>`, and S10 calls `delete` for the old reference."] |  |  |  |  | severity? should-fix 0.68 | S2 stores the new item in the store of `[secrets].store`, not in the store of the old item. A server with no store fails at S2, after S1, and undoes. A server whose store is now 1Password moves a Keychain item to 1Password. No check of D9 covers this, and Not covered does not list it. |
| R-19 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["review","lens-status"],"plan-approach partial"] |  |  |  |  |  | lens plan-approach reported partial, gaps: 2 |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/world-rename/.openspec.yaml | 40f313ba93c939daee5a683c9b23bdfdd5df4a52 |  |
| openspec/changes/world-rename/clarify.md | a525075acfff0db2976278bd27fd9075fa6701fa |  |
| openspec/changes/world-rename/design.md | 024939ec0254630bf69fc4f39b8bfea0d68b2768 |  |
| openspec/changes/world-rename/proposal.md | 00f73c501bbe9594ca1043262bb882552213e625 |  |
| openspec/changes/world-rename/specs/event-journal/spec.md | 7553b0f274b32f38e628661171de146ebd5f3370 |  |
| openspec/changes/world-rename/specs/journal-backup/spec.md | 604cc734eadac673ce2c8fba9dbdb9fe684b4abf |  |
| openspec/changes/world-rename/specs/journal-migration/spec.md | 23dfe8a42588d0d6c0e79f8ed9c5549a87ade05a |  |
| openspec/changes/world-rename/specs/telemetry/spec.md | 95c60a1a33460d879d7b204b3f5b91953995d751 |  |
| openspec/changes/world-rename/specs/world-rename/spec.md | 59063475100cfd1ecc369bb1c77c88fc89e87b9e |  |
| openspec/changes/world-rename/tasks.md | sha256:fccd782b41f61b535e8bab44454ecd8369a9a8b0e7809184fc6de8b165e2d3b3 |  |
