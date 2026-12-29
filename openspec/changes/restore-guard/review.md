---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-29T18:37:01+00:00
head: 20b7e224acb8f059bd56ce6e1f1108ee3b0cd8c4
round: 1
next_id: 9
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| After a restore of the journal, the id of a world in the server does not disagree with the journal. | goal | A restore says that the journal cannot store an id |
| A restore needs a server that runs with `--wait-for-restore` and still waits. mu refuses any other restore, and a second one, with an error that names the flag. | goal | A restore needs a server that waits for it |
| One guard holds from the start of a restore to the release of the worlds, and a second restore is refused. | goal | One restore runs at a time |
| A report of a device does not store a read position under an id of before the swap. | goal | A report during a restore uses the ids of the restored journal |
| If the journal cannot store the id of a world after the restore, the command stops with an error that names the world and says to start the server again, and no world connects. | goal | A restore says that the journal cannot store an id |
| The two older log lines of `world_ids.rs` name the cause of the journal error. | goal | none |
| A restore needs a server that runs with `--wait-for-restore` and still waits. Each other server refuses it. A restore after the server released its worlds is refused too. | what-changes | A restore needs a server that waits for it |
| One restore runs at a time, from its start until the server releases its worlds. The server refuses a second one. | what-changes | One restore runs at a time |
| If the journal cannot store the id of a world after the swap, the restore ends with an error that names the world, and no world connects. | what-changes | A restore says that the journal cannot store an id |
| A report of a device that arrives during the swap waits until the server has the new ids. | what-changes | A report during a restore uses the ids of the restored journal |
| Two log lines about the id of a world name the cause of the journal error. | what-changes | none |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach,plan-edges | blocker | in-change | pap-1: The requirement wants an error that names the flag from each server that does not wait. D2 checks the journal first, so a server with events, also after a normal restore, answers that the journal holds events and names no flag.; ped-1: The requirement gives a server that released its worlds after a restore the error that names the flag. After a restore of a backup with events, the plan gives `the journal holds events` instead, because D2 runs the events check first. The same holds for a server with no flag whose journal holds events or is in memory. | specs/journal-backup/spec.md > Requirement: A restore needs a server that waits for it — "This SHALL hold for a server that started without the flag, and for one that released its worlds after a restore." | pap-1: Limit the requirement to a server whose journal file holds no event, and say that a bad header, a journal in memory and a journal with events keep their own errors, which come first.; ped-1: Limit the requirement to a restore whose header checks and to a journal file that holds no event, and say that the errors of the other cases come first. The scenarios and the tests `a_restore_needs_the_flag` and `a_second_restore_after_an_empty_backup` then fit it. The code of D2 stays. |  | severity? should-fix 0.63 | unmet-requirement |
| R-2 | plan-approach,plan-edges | blocker | in-change | pap-2: The requirement wants `aborted` for each other restore until the release. After the swap of a backup with events, the events check of the journal comes before the turn, so a second restore gets `failed_precondition` and `the journal holds events`.; ped-2: The requirement gives `aborted` to each other restore until the release. Between the swap of a backup with events and the release, D2 gives the second caller `failed_precondition` with `the journal holds events`. The scenario for this time uses only a backup with no event, so it does not show the difference. | specs/journal-backup/spec.md > Requirement: One restore runs at a time — "the server SHALL refuse each other restore with the code `aborted` and an error that says that another restore runs" | pap-2: Say in the requirement that the server refuses each other restore, and that the code is `aborted` unless the header is bad or the journal already holds the restored events, which keep their own errors.; ped-2: State in the requirement and in the proposal that a second restore gets the events error once the restored journal holds events, and that a bad header gets its own error. Then add to `a_restore_before_the_release_is_refused` a case with a backup of one event that asserts `failed_precondition`. Or check the turn before the events check, and change D2 and C4. |  | severity? should-fix 0.65 | unmet-requirement |
| R-3 | plan-approach | blocker | in-change | The goal and the proposal ask that two log lines name the cause of the journal error. Only D4 and task 2.1 mention them: no requirement states it, and no read check covers it, although D6 leaves it to review. | .openspec.yaml > goal — "The two older log lines of `world_ids.rs` name the cause of the journal error." | Add a short requirement with one scenario: if the journal fails on the id of a world, the log line names the cause. Name it in the Requirement map with D4 and in the Covers of task 2.1. |  | severity? should-fix 0.69 | unmet-requirement |
| R-4 | plan-edges | should-fix | in-change | After an id that failed, `mu server restart` starts a server whose worlds stay disconnected. The held server records each world as down. The new server finds events, so it does not wait and applies that record, which turns each autoconnect off. Until now a held server had an empty journal, so the record was skipped. | proposal.md > Choices that the owner notices — "With events in the journal, `mu server restart` starts a server that does not wait." | Add to task 2.1 that a server that is still held gives an empty record at a restart, in `crates/mu-server/src/serve.rs`, so each world follows its autoconnect. Add a test in `crates/mu-server` that restarts a held server whose restore failed on an id after a backup with events, and asserts that `Ending::Restart` names no world. Run it with `cargo nextest run -p mu-server --locked`. |  |  | wrong-behaviour |
| R-5 | plan-edges | should-fix | in-change | No task tests I5 when the caller of the restore leaves after the swap. D5 says how long the restore keeps the write lock, but not that the lock moves into the task after the swap. A guard that the call keeps drops with the call, and a report then runs with the old ids. | design.md > D5: The reports wait during the swap — "A restore takes it for writing just before `finish`, and keeps it until the presence followed the new journal." | Say in D5 that an owned write guard goes into the task after the swap, which needs an `Arc<RwLock<()>>`. In task 2.2, make `a_report_waits_for_the_new_ids` drop the call of the restore after the swap and before the refresh, as `a_restore_whose_caller_leaves_releases_the_worlds` does, or add a second test that does. |  |  | wrong-behaviour |
| R-6 | plan-edges | should-fix | in-change | The error must name each world that failed, and no scenario or task has two of them. The refresh reads the cells from a hash map, so an error that names only the first world, or gives the names in a random order, passes each planned test. | specs/journal-backup/spec.md > Requirement: A restore says that the journal cannot store an id — "Its error SHALL name each such world and say that the restored journal is in place" | In task 2.1, say that the failed names are in the order of the names, and make `a_refresh_gives_the_names_that_failed` fail two names and compare the whole list. Add a second missing world to `an_id_that_the_journal_cannot_store_keeps_the_worlds`, and assert that the error names both. |  |  | unmet-requirement |
| R-7 | plan-edges | suggestion | in-change | After an id that failed, the list still gives that world its old id. A report with the new journal id, that old id and a position up to the last event stores the position under an id of before the swap. The goal says that no report does this. A client that read no event of the world sends no such position. | design.md > D4: A failed id keeps the worlds — "lets the presence follow the journal, does not release, and gives the error of D3" | Add this case to `## Not covered`, with the reason that an answer hides such an id and the next start drops it. Or refuse in `take` an id that the journal does not hold. |  |  |  |
| R-8 | plan-edges | suggestion | in-change | The release runs in a task of its own while the answer goes out. A second restore directly after the answer can still find the state `Restoring` and get `another restore of the journal runs`, where the scenario asks for the flag. The time is very short. | specs/journal-backup/spec.md > Scenario: A second restore after a backup with no event — "stderr names `--wait-for-restore`, the exit status is 1, and the journal holds no event" | Set the state to `Released` before the answer and only connect the worlds in the task. Or wait in `a_second_restore_after_an_empty_backup` for a world to connect before the second restore. |  | severity? should-fix 0.60 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 20b7e224acb8f059bd56ce6e1f1108ee3b0cd8c4 | 7ba9426d2cd769bda3ac522b57dc669ad81543b948e4699e165d935cb22b185a | 5dc4592cc2f7 | changes-requested | 8 | 0 | 0 | 0 |  |

## Judge

judge: 16 questions, 0.001 USD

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

- plan-approach: D5 puts a `tokio::sync::RwLock<()>` into `Presence` and keeps the write guard into the spawned task after the swap. A borrowed guard cannot go into a spawned task, so the author needs an `Arc` around the lock and an owned guard.
- plan-approach: The claim of D4 that a failed id stops the next start holds: `Host::serve` in `crates/mu-server/src/host.rs` gives `ServeError::WorldId` before the server serves.
- plan-edges: I1: At most one restore has the turn. \| enforced at crates/mu-core/src/hold.rs (new), task 1.1 \| boundary test one_restore_has_the_turn
- plan-edges: I2: Only a server that waits gives a turn. \| enforced at crates/mu-core/src/hold.rs (new), task 1.1 \| boundary test a_released_hold_gives_no_turn
- plan-edges: I3: A turn that ends early leaves the server waiting. \| enforced at the drop of RestoreTurn, task 1.1 \| boundary test a_dropped_turn_waits_again. The other side, a drop after the release that must not bring the wait back, has no unit test in the plan. a_second_restore_after_an_empty_backup covers it through the binary.
- plan-edges: I4: No world connects while an id of the list differs from the journal after a restore. \| enforced at crates/mu-server/src/service.rs, task 2.1 \| boundary test an_id_that_the_journal_cannot_store_keeps_the_worlds, with one failed world only (ped-5)
- plan-edges: I5: No report runs between the swap and the new ids. \| enforced at the lock of Presence, task 2.2 \| boundary test a_report_waits_for_the_new_ids, with a caller that stays (ped-4)
- plan-edges: I6: A refused turn leaves no new file and clears the flag of the journal. \| enforced at Drop of FileRestore in crates/mu-core/src/journal/file.rs \| boundary test a_restore_needs_the_flag, whose scenario asserts that no new.db.new exists
- plan-edges: I7: A restart of a waiting server keeps the autoconnect of each world. \| enforced at crates/mu-cli/src/server.rs for an empty journal only \| boundary test none for a held server with events (ped-3)
- plan-edges: I8: At the next start, an id that the journal cannot store stops the start. \| enforced at ids.cell in crates/mu-server/src/host.rs, which exists \| the plan does not change it
- plan-edges: RestoreError::Swapped also comes from a failed read of the head after a good swap. The reports then run with the old ids. The entry of Swapped in Not covered names only a file that does not open.
- plan-edges: No existing script enforces an invariant of this change, so no probe ran.
- plan-fit: The Reuse rows hold the closest patterns: the bool Portal::held, the drop of FileRestore, backup::status, listed, tokio RwLock (the lock is held across the await of refresh_ids) and restore_of. No library-preference row asks for another choice.
- plan-fit: The flag FileJournal::restoring and the new state Hold::Restoring both refuse a second restore. D2 states why both exist: the flag belongs to the journal and covers the upload and finish, and the turn covers the time after the swap. Both refusals use the text of RestoreError::Busy. No finding.
- plan-fit: D3 writes the path mu_config::names::listed, but the module names is private in crates/mu-config/src/lib.rs. The public path is mu_config::listed, as crates/mu-server/src/store.rs uses it.
- plan-fit: Task 2.1 needs a journal that refuses an id, and Reuse names no test double. NoId in crates/mu-server/tests/support/mod.rs is the closest one, but it wraps a MemoryJournal, which cannot restore, and a unit test in service.rs cannot import it.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: A restore needs a server that waits for it"],"This SHALL hold for a server that started without the flag, and for one that released its worlds after a restore."] | fixed | f9315ab60ef5d39839ef329c6d77e2c4fa648487 | 1 |  | severity? should-fix 0.63 | pap-1: The requirement wants an error that names the flag from each server that does not wait. D2 checks the journal first, so a server with events, also after a normal restore, answers that the journal holds events and names no flag.; ped-1: The requirement gives a server that released its worlds after a restore the error that names the flag. After a restore of a backup with events, the plan gives `the journal holds events` instead, because D2 runs the events check first. The same holds for a server with no flag whose journal holds events or is in memory. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: One restore runs at a time"],"the server SHALL refuse each other restore with the code `aborted` and an error that says that another restore runs"] | fixed | f9315ab60ef5d39839ef329c6d77e2c4fa648487 | 1 |  | severity? should-fix 0.65 | pap-2: The requirement wants `aborted` for each other restore until the release. After the swap of a backup with events, the events check of the journal comes before the turn, so a second restore gets `failed_precondition` and `the journal holds events`.; ped-2: The requirement gives `aborted` to each other restore until the release. Between the swap of a backup with events and the release, D2 gives the second caller `failed_precondition` with `the journal holds events`. The scenario for this time uses only a backup with no event, so it does not show the difference. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"The two older log lines of `world_ids.rs` name the cause of the journal error."] | fixed | f9315ab60ef5d39839ef329c6d77e2c4fa648487 | 1 |  | severity? should-fix 0.69 | The goal and the proposal ask that two log lines name the cause of the journal error. Only D4 and task 2.1 mention them: no requirement states it, and no read check covers it, although D6 leaves it to review. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","Choices that the owner notices"],"With events in the journal, `mu server restart` starts a server that does not wait."] | fixed | f9315ab60ef5d39839ef329c6d77e2c4fa648487 | 1 |  |  | After an id that failed, `mu server restart` starts a server whose worlds stay disconnected. The held server records each world as down. The new server finds events, so it does not wait and applies that record, which turns each autoconnect off. Until now a held server had an empty journal, so the record was skipped. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The reports wait during the swap"],"A restore takes it for writing just before `finish`, and keeps it until the presence followed the new journal."] | fixed | f9315ab60ef5d39839ef329c6d77e2c4fa648487 | 1 |  |  | No task tests I5 when the caller of the restore leaves after the swap. D5 says how long the restore keeps the write lock, but not that the lock moves into the task after the swap. A guard that the call keeps drops with the call, and a report then runs with the old ids. |
| R-6 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: A restore says that the journal cannot store an id"],"Its error SHALL name each such world and say that the restored journal is in place"] | fixed | f9315ab60ef5d39839ef329c6d77e2c4fa648487 | 1 |  |  | The error must name each world that failed, and no scenario or task has two of them. The refresh reads the cells from a hash map, so an error that names only the first world, or gives the names in a random order, passes each planned test. |
| R-7 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D4: A failed id keeps the worlds"],"lets the presence follow the journal, does not release, and gives the error of D3"] | fixed | f9315ab60ef5d39839ef329c6d77e2c4fa648487 | 1 |  |  | After an id that failed, the list still gives that world its old id. A report with the new journal id, that old id and a position up to the last event stores the position under an id of before the swap. The goal says that no report does this. A client that read no event of the world sends no such position. |
| R-8 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/journal-backup/spec.md","Scenario: A second restore after a backup with no event"],"stderr names `--wait-for-restore`, the exit status is 1, and the journal holds no event"] | fixed | f9315ab60ef5d39839ef329c6d77e2c4fa648487 | 1 |  | severity? should-fix 0.60 | The release runs in a task of its own while the answer goes out. A second restore directly after the answer can still find the state `Restoring` and get `another restore of the journal runs`, where the scenario asks for the flag. The time is very short. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/restore-guard/.openspec.yaml | 0b814123e44142882882ee26d9d5d2e6d2572472 |  |
| openspec/changes/restore-guard/clarify.md | cfdae4dd3af4e65fd624be6cc363d8c5ddc1c900 |  |
| openspec/changes/restore-guard/design.md | 0312822f0fcc8820697b40e9176e73783934d60f |  |
| openspec/changes/restore-guard/explore.md | 1ef317f8189242f135d6af3a2a983c8023f96b8b |  |
| openspec/changes/restore-guard/proposal.md | d25f20ee6d278cf89c291c21d3655e9fe18c9ffa |  |
| openspec/changes/restore-guard/specs/device-presence/spec.md | d08065ff4ca1fe3cbbc08192206f04b1f72417e2 |  |
| openspec/changes/restore-guard/specs/journal-backup/spec.md | 936d205b4a7b9f9de1afcf99ae7e388bf860821f |  |
| openspec/changes/restore-guard/tasks.md | sha256:939913c49d4a77a335320aa8f1103efb46b1c1cc9e43ab093a8a89c4baa0d0ae |  |
