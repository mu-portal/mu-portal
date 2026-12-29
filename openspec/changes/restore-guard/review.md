---
verdict: approve
phase: implementation
reviewed_at: 2026-12-29T19:54:30+00:00
head: 00ead00a2e8aa67bf5b702909cdcc6babf17ac48
round: 4
next_id: 9
lenses:
  spec-lint: not-applicable
  plan-approach: not-applicable
  plan-fit: not-applicable
  plan-edges: not-applicable
  verify: ok
  second-opinion: not-applicable
---
# Review

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 20b7e224acb8f059bd56ce6e1f1108ee3b0cd8c4 | 7ba9426d2cd769bda3ac522b57dc669ad81543b948e4699e165d935cb22b185a | 5dc4592cc2f7 | changes-requested | 8 | 0 | 0 | 0 |  |
| 2 | plan | check | 55e5125fb9f48b35b6d206ade3a56377d71ccf8e | 0c29c27aa5c32eae28bcaeaa6a119e3570460fe71bfd9ad722705c1e20eec89d | 713b8cf896e9 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 8ecd5d750d9666f399f2da5cc3cb9b1d01c1fa27 | 68c80f308fc7bce2ad93b98297c6e404633db2ca58e57bb1f3099293caabadaa | 8298a1d6208d | approve | 0 | 0 | 0 | 8 |  |
| 4 | implementation | pass | 00ead00a2e8aa67bf5b702909cdcc6babf17ac48 | 68c80f308fc7bce2ad93b98297c6e404633db2ca58e57bb1f3099293caabadaa | 8298a1d6208d | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A report during a restore uses the ids of the restored journal | MET | crates/mu-server/src/backup.rs:289 — "let reports = presence.hold_reports().await;"; crates/mu-server/src/service.rs:2242 — "let refreshed = portal.refresh_ids().await;"; crates/mu-server/src/service.rs:2244 — "drop(reports);"; crates/mu-server/src/presence/api.rs:55 — "let _reporting = api.presence().reporting().await;"; crates/mu-server/src/presence/api.rs:61 — "let _reporting = api.presence().reporting().await;"; crates/mu-server/src/service.rs:3070 — "let (restored, ()) = tokio::join!(restore, server.report(source.as_ref()));"; crates/mu-server/src/service.rs:3084 — "tokio::time::timeout(BOUND, server.report(source.as_ref()))"; crates/mu-server/src/service.rs:2979 — "assert_eq!(positions, [(id, "main", 10)]);"; crates/mu-server/src/service.rs:2985 — "assert_eq!(current, [Some(id)]);" |  | 4 |
| Each journal has a journal id | MET | crates/mu-core/src/journal/file.rs:776 — "let id = Ulid::generate();"; crates/mu-core/src/journal/file.rs:1683 — "let started = make_new(&new, head.journal_id, head.created_ms).and_then(\|conn\| {"; crates/mu-core/src/journal/file.rs:1966 — "inner.id = checked.id;"; crates/mu-core/src/journal/migrate.rs:539 — "set.execute(params!["journal_id", id.to_string()])?;"; crates/mu-core/src/journal.rs:676 — "id: Ulid::generate(),"; crates/mu-cli/tests/journal.rs:784 — "assert_eq!(after.journal_id, before.journal_id);"; crates/mu-cli/tests/journal.rs:796 — "assert_ne!(after.journal_id, before.journal_id);"; crates/mu-cli/tests/journal.rs:816 — "assert_ne!(after.journal_id, before.journal_id);"; crates/mu-cli/tests/journal_backup.rs:389 — "assert_eq!((hello.journal_id, hello.last_seq >= 8), (id, true));"; crates/mu-cli/tests/journal_backup.rs:582 — "assert_ne!(Some(new.as_str()), old[0]["journal_id"].as_str());" |  | 4 |
| A restore needs a server that waits for it | MET | crates/mu-core/src/hold.rs:62 — "State::Released => Err(NoTurn::NotWaiting),"; crates/mu-server/src/backup.rs:273 — "let turn = portal.take_restore().map_err(refused)?;"; crates/mu-server/src/backup.rs:217 — "{refusal}: start it with mu server --wait-for-restore"; crates/mu-cli/tests/journal_backup.rs:787 — "the server does not wait for a restore: start it with mu server --wait-for-restore"; crates/mu-cli/tests/journal_backup.rs:790 — "assert!(!dir.path().join("new.db.new").exists());"; crates/mu-cli/tests/journal_backup.rs:759 — "assert!(!stderr(&output).contains("--wait-for-restore"));"; crates/mu-cli/tests/journal_backup.rs:800 — "fails_with(&restore(&server, &file).await, "--wait-for-restore");"; crates/mu-server/src/service.rs:3045 — "assert_eq!(code, ErrorCode::FailedPrecondition);" |  | 4 |
| One restore runs at a time | MET | crates/mu-core/src/hold.rs:63 — "State::Restoring => Err(NoTurn::Busy),"; crates/mu-core/src/hold.rs:84 — "*state = State::Waiting;"; crates/mu-core/src/journal/file.rs:1665 — "if self.restoring.swap(true, Ordering::AcqRel) {"; crates/mu-server/src/service.rs:2252 — "tokio::spawn(portal.release(turn));"; crates/mu-server/src/service.rs:3010 — "assert_eq!(code, ErrorCode::Aborted);"; crates/mu-server/src/service.rs:3013 — "assert_eq!(first.await, Ok(3));"; crates/mu-server/src/service.rs:3027 — "assert_eq!(second, Some(Err((code, text.to_owned()))));"; crates/mu-server/src/service.rs:3058 — "assert_eq!(server.restore(restore_of(&source).await).await, Ok(3));" |  | 4 |
| A restore says that the journal cannot store an id | MET | crates/mu-core/src/world_ids.rs:177 — "failed.push((world, error));"; crates/mu-server/src/backup.rs:228 — "the restored journal is in place, but it cannot store the id of {}: {}."; crates/mu-server/src/service.rs:2247 — "if let Some(error) = backup::failed_ids(&refreshed.failed) {"; crates/mu-server/tests/host.rs:727 — "assert_eq!(failed.code, connectrpc::ErrorCode::Internal);"; crates/mu-server/tests/host.rs:731 — "assert_eq!(failed.message.as_deref(), Some(text));"; crates/mu-server/tests/host.rs:755 — "assert_eq!(world_id, held.unwrap().to_string());"; crates/mu-server/tests/host.rs:765 — "assert_eq!(refused.code, connectrpc::ErrorCode::FailedPrecondition);" |  | 4 |
| A restore refuses a backup that does not check | MET | crates/mu-core/src/journal/file.rs:1842 — "if computed != stored.hash {"; crates/mu-core/src/journal/file.rs:1873 — "return Err(RestoreError::EndsEarly(self.head.last_seq));"; crates/mu-server/src/backup.rs:286 — ".map_err(\|error\| status(&error, Some(line)))?;"; crates/mu-cli/tests/journal_backup.rs:814 — "still_waits(&server).await;"; crates/mu-cli/tests/journal_backup.rs:821 — "fails_with(&output, "line 4");"; crates/mu-cli/tests/journal_backup.rs:830 — "fails_with(&output, "line 4");"; crates/mu-cli/tests/journal_backup.rs:841 — "fails_with(&output, "names the worlds alpha/aria and beta/bryn");"; crates/mu-cli/tests/journal_backup.rs:850 — "fails_with(&output, "the backup ends before event 5");"; crates/mu-cli/tests/journal_backup.rs:858 — "stderr(&output).contains("version is 3"),"; crates/mu-cli/tests/journal_backup.rs:875 — "fails_with(&output, "line 3");"; crates/mu-cli/tests/journal_backup.rs:746 — "fails_with(&output, "line 4");"; crates/mu-core/src/journal/file.rs:3163 — "assert_eq!(error.to_string(), "the world alpha/aria has two ids");" |  | 4 |
| A refused backup names its first bad line | MET | crates/mu-server/src/backup.rs:148 — "Some(line) => format!("line {line}: {text}"),"; crates/mu-server/src/backup.rs:158 — "RestoreError::EndsEarly(_) => ConnectError::invalid_argument(error.to_string()),"; crates/mu-cli/tests/journal_backup.rs:907 — "fails_with(&output, "line 3");"; crates/mu-cli/tests/journal_backup.rs:850 — "fails_with(&output, "the backup ends before event 5");" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A position that arrives before the new ids | crates/mu-server/src/service.rs: a_report_waits_for_the_new_ids | covered | pass | 4 |
| The client of the restore leaves | crates/mu-server/src/service.rs: a_report_waits_after_the_caller_left | covered | pass | 4 |
| The journal id of a file outlives a restart | crates/mu-cli/tests/journal.rs: the_journal_id_of_a_file_outlives_a_restart | covered | pass | 4 |
| A new file has a new journal id | crates/mu-cli/tests/journal.rs: a_new_file_has_a_new_journal_id | covered | pass | 4 |
| A memory journal has a new journal id at each start | crates/mu-cli/tests/journal.rs: a_memory_journal_has_a_new_journal_id_at_each_start | covered | pass | 4 |
| A restored file keeps the journal id of the backup | crates/mu-cli/tests/journal_backup.rs: the_journal_goes_on_after_a_restore | covered | pass | 4 |
| A server that started without the flag | crates/mu-cli/tests/journal_backup.rs: a_restore_needs_the_flag | covered | pass | 4 |
| A server with events names no flag | crates/mu-cli/tests/journal_backup.rs: a_restore_into_a_journal_with_events_fails | covered | pass | 4 |
| A second restore after a backup with no event | crates/mu-cli/tests/journal_backup.rs: a_second_restore_after_an_empty_backup | covered | pass | 4 |
| A restore during an upload | crates/mu-server/src/service.rs: a_restore_during_an_upload_is_refused | covered | pass | 4 |
| A restore between the swap and the release | crates/mu-server/src/service.rs: a_restore_before_the_release_is_refused | covered | pass | 4 |
| A restore after the swap of a backup with events | crates/mu-server/src/service.rs: a_restore_before_the_release_is_refused | covered | pass | 4 |
| A client that leaves during its upload | crates/mu-server/src/service.rs: a_restore_after_a_client_that_left | covered | pass | 4 |
| Two worlds that the backup does not hold | crates/mu-server/tests/host.rs: an_id_that_the_journal_cannot_store_keeps_the_worlds | covered | pass | 4 |
| A changed text | crates/mu-cli/tests/journal_backup.rs: a_changed_text_names_its_line | covered | pass | 4 |
| A backup that ends early | crates/mu-cli/tests/journal_backup.rs: a_backup_that_ends_early_fails | covered | pass | 4 |
| A later version | crates/mu-cli/tests/journal_backup.rs: a_later_version_names_line_1 | covered | pass | 4 |
| A line that is not JSON | crates/mu-cli/tests/journal_backup.rs: a_line_that_is_not_json_names_its_line | covered | pass | 4 |
| A version 2 line with no world key | crates/mu-cli/tests/journal_backup.rs: a_version_2_line_without_a_world_key_is_refused | covered | pass | 4 |
| A version 1 line with a world key | crates/mu-cli/tests/journal_backup.rs: a_version_1_line_with_a_world_key_is_refused | covered | pass | 4 |
| A key with two world ids | crates/mu-cli/tests/journal_backup.rs: an_id_with_two_world_names_is_refused | covered | pass | 4 |
| The line of a bad hash | crates/mu-cli/tests/journal_backup.rs: the_line_of_a_bad_hash | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `mise run docs:check` (round 4)
- exit 0: `mise run lint:changes` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --test restore_hold --locked -E 'test(/hold|held|release|turn/)'` (round 4)
- exit 0: `cargo nextest run -p mu-core -p mu-server --lib --test host --locked -E 'test(/a_refresh_|an_id_that_the_journal_cannot_store/)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/a_restore_/)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --lib --test presence --test host --locked -E 'test(/a_report_waits|restore/)'` (round 4)
- exit 0: `cargo nextest run -p mu-server -p mu-cli --test host --test journal_backup --locked -E 'test(/restart/)'` (round 4)
- exit 0: `mise run check` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_memory_journal_has_a_new_journal_id_at_each_start)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_new_file_has_a_new_journal_id)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=the_journal_id_of_a_file_outlives_a_restart)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_backup_that_ends_early_fails)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_changed_text_names_its_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_later_version_names_line_1)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_line_that_is_not_json_names_its_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_restore_into_a_journal_with_events_fails)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_restore_needs_the_flag)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_second_restore_after_an_empty_backup)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_version_1_line_with_a_world_key_is_refused)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_version_2_line_without_a_world_key_is_refused)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=an_id_with_two_world_names_is_refused)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=the_journal_goes_on_after_a_restore)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=the_line_of_a_bad_hash)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=service::tests::a_report_waits_after_the_caller_left)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=service::tests::a_report_waits_for_the_new_ids)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=service::tests::a_restore_after_a_client_that_left)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=service::tests::a_restore_before_the_release_is_refused)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=service::tests::a_restore_during_an_upload_is_refused)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --test host --locked -E 'test(=an_id_that_the_journal_cannot_store_keeps_the_worlds)'` (round 4)

## Dropped

None.

## Lens notes

- verify: Both tests of the requirement send the first report of a call. No test sends a later report of an open call between the swap and the new ids. The code takes the same lock for it at crates/mu-server/src/presence/api.rs:61, so the requirement holds.
- verify: The three read checks of tasks.md hold: the two log lines of world_ids.rs print the cause, the guide says which server takes a restore and what to do after each new error, and ids-and-names.md says what happens to an id that the journal cannot store.
- verify: ids-and-names.md line 51 says that no script gets an id that the journal does not hold. After a failed id, the cell of the world keeps the old id, and LuaHost::load reads that cell. A script that loads again before the restart can then read the old id in mu.world.id. No requirement or scenario covers this.
- verify: The refused restores, the failed ids and the journal id belong to the requirements of batches 2 and 3. This batch read their code and tests for coherence only, and does not grade them.
- verify: Batch 1 owns the read checks of tasks.md, so this envelope judges none of them.
- verify: A backup with a bad header gets its line error also from a server that does not wait or that runs another restore. D2 states this order, and the requirement about the first bad line asks for that error, so it lowers no grade.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: A restore needs a server that waits for it"],"This SHALL hold for a server that started without the flag, and for one that released its worlds after a restore."] | resolved | resolved in round 3 from fixed f9315ab60ef5d39839ef329c6d77e2c4fa648487 | 1 |  | severity? should-fix 0.63 | pap-1: The requirement wants an error that names the flag from each server that does not wait. D2 checks the journal first, so a server with events, also after a normal restore, answers that the journal holds events and names no flag.; ped-1: The requirement gives a server that released its worlds after a restore the error that names the flag. After a restore of a backup with events, the plan gives `the journal holds events` instead, because D2 runs the events check first. The same holds for a server with no flag whose journal holds events or is in memory. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: One restore runs at a time"],"the server SHALL refuse each other restore with the code `aborted` and an error that says that another restore runs"] | resolved | resolved in round 3 from fixed f9315ab60ef5d39839ef329c6d77e2c4fa648487 | 1 |  | severity? should-fix 0.65 | pap-2: The requirement wants `aborted` for each other restore until the release. After the swap of a backup with events, the events check of the journal comes before the turn, so a second restore gets `failed_precondition` and `the journal holds events`.; ped-2: The requirement gives `aborted` to each other restore until the release. Between the swap of a backup with events and the release, D2 gives the second caller `failed_precondition` with `the journal holds events`. The scenario for this time uses only a backup with no event, so it does not show the difference. |
| R-3 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"The two older log lines of `world_ids.rs` name the cause of the journal error."] | resolved | resolved in round 3 from fixed f9315ab60ef5d39839ef329c6d77e2c4fa648487 | 1 |  | severity? should-fix 0.69 | The goal and the proposal ask that two log lines name the cause of the journal error. Only D4 and task 2.1 mention them: no requirement states it, and no read check covers it, although D6 leaves it to review. |
| R-4 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","Choices that the owner notices"],"With events in the journal, `mu server restart` starts a server that does not wait."] | resolved | resolved in round 3 from fixed f9315ab60ef5d39839ef329c6d77e2c4fa648487 | 1 |  |  | After an id that failed, `mu server restart` starts a server whose worlds stay disconnected. The held server records each world as down. The new server finds events, so it does not wait and applies that record, which turns each autoconnect off. Until now a held server had an empty journal, so the record was skipped. |
| R-5 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The reports wait during the swap"],"A restore takes it for writing just before `finish`, and keeps it until the presence followed the new journal."] | resolved | resolved in round 3 from fixed f9315ab60ef5d39839ef329c6d77e2c4fa648487 | 1 |  |  | No task tests I5 when the caller of the restore leaves after the swap. D5 says how long the restore keeps the write lock, but not that the lock moves into the task after the swap. A guard that the call keeps drops with the call, and a report then runs with the old ids. |
| R-6 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: A restore says that the journal cannot store an id"],"Its error SHALL name each such world and say that the restored journal is in place"] | resolved | resolved in round 3 from fixed f9315ab60ef5d39839ef329c6d77e2c4fa648487 | 1 |  |  | The error must name each world that failed, and no scenario or task has two of them. The refresh reads the cells from a hash map, so an error that names only the first world, or gives the names in a random order, passes each planned test. |
| R-7 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D4: A failed id keeps the worlds"],"lets the presence follow the journal, does not release, and gives the error of D3"] | resolved | resolved in round 3 from fixed f9315ab60ef5d39839ef329c6d77e2c4fa648487 | 1 |  |  | After an id that failed, the list still gives that world its old id. A report with the new journal id, that old id and a position up to the last event stores the position under an id of before the swap. The goal says that no report does this. A client that read no event of the world sends no such position. |
| R-8 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/journal-backup/spec.md","Scenario: A second restore after a backup with no event"],"stderr names `--wait-for-restore`, the exit status is 1, and the journal holds no event"] | resolved | resolved in round 3 from fixed f9315ab60ef5d39839ef329c6d77e2c4fa648487 | 1 |  | severity? should-fix 0.60 | The release runs in a task of its own while the answer goes out. A second restore directly after the answer can still find the state `Restoring` and get `another restore of the journal runs`, where the scenario asks for the flag. The time is very short. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Changed-20261229-134245.447.yaml | 8f39f5386e7d6e3539ed98c08e2f069e47160ae4 | sha256:6675a1cd69aab78d3fdd44768fa5bcb3f8e810ec08f1e02ea13ff7c7a1bd6b41 |
| .changes/unreleased/Fixed-20261229-134245.476.yaml | 6adb1b6eeb129628d62fa705111a8e46091cf65f | sha256:e8e15e53e740eb8ce1fbbdaec889cc79bf6c3d998265a0252d70dc2ef96e9dc5 |
| crates/mu-cli/src/server.rs | 20770a08df61fbd65212b0218b915090bbdb41f4 | sha256:7c7d1224f4ee569b3f595bcfc994e24625ad7a2e212fc42890bbcc3b3a33a4a8 |
| crates/mu-cli/tests/journal_backup.rs | ec6765d6967dd591474f305f20a65c6bf92225cb | sha256:d14b3231545645c28b47251e0d2ee9173ae7a44b80fa692c5c0e25c8f5eb5fb9 |
| crates/mu-cli/tests/telemetry_engine.rs | be2070709104efea0f01b71ab3924ae3a38a9770 | sha256:b31ea27c9c0e2224b7d66f219bcbd44330e03f6e682de0a9826debe66bb3a19a |
| crates/mu-core/src/hold.rs | e9059f157583e2dbe5034d07e35d313294a48e21 | sha256:aa937bbaeec60e40dfa28304d18f5791f8687365671a34dad637928d2400b12f |
| crates/mu-core/src/lib.rs | a76d8f176ed5ff719cbe092ab07578d73ee65e33 | sha256:b22433aa7061862db93955347037a53a3b137c13d7038ced0df314e5ed6625a6 |
| crates/mu-core/src/portal.rs | 569fb17e321aac4f40ca1e976e50695302ef2884 | sha256:dcb1e6f0a5a5d4525b6f915d227e6ac0d2cfcb6b9caa261f57adbf06ebbc238d |
| crates/mu-core/src/session.rs | aca3e8654453baf98b7a4d3d9187f1eff049b550 | sha256:5444f2353915ee15467a2bb269b44cd1edd2f27863f67ae4b3a429d2ab93be6b |
| crates/mu-core/src/world_ids.rs | 00088fd9064ace8277a3853695c8b5e1b259c0a1 | sha256:b882cde0ec1b0151d30b1d19702ebbb730e4a850e301946fe34ec3a15dcf9e1a |
| crates/mu-core/tests/restore_hold.rs | 1b713b36a4023dd950a39dbf41531e8dcaa4c5a8 | sha256:a22361ffb67e54dbfe9387a0d17f5f8ce1e757f476fe5e3e5fb528e8bdb24fcd |
| crates/mu-proto/proto/mu/v1/portal.proto | baa15c1dbc4eee7694d0f5611d3c4af512b774d2 | sha256:4dcfaaf9b192f0180af739a7d9d74a240752a031c2440a340e136691e3716e03 |
| crates/mu-server/src/backup.rs | cb39375e5092d48fcdbfff92c7f751f6b998da3e | sha256:c3d5c41931474b878e535c51aebd9f5c6892ca3c351445180919f4d237218208 |
| crates/mu-server/src/control.rs | 5d049680d0020aab9495001526cbc799dd8ef8e5 | sha256:2217b101f8d9eb9c4f151cf20fda2d125d11aff143eb9aab35da97cfe336256b |
| crates/mu-server/src/presence.rs | bf1b12fef31c918dbcd6e88b969520216ab5f08b | sha256:f37a478bb9ae8e016d0b048345138ca8b5c5dd390c2fb44b5fc1701bf90dd0bc |
| crates/mu-server/src/presence/api.rs | 22b42e930de803353226896bfdda08e9fffa993f | sha256:36e5aa59979074eaf87e7afe26148fcce4d4078c18cc6eadf777a36da252433f |
| crates/mu-server/src/serve.rs | 73160d362e81bf34f9d786be09aef6b667dda32a | sha256:48e494cbe8ddf648fbc16e2d899110ab205f1c613bb3d004a739878498d872a1 |
| crates/mu-server/src/service.rs | 958459bd231794f9b86e0b0ef4c6feb06a5893f0 | sha256:59dacaf429326b5ebb32d54a39d103e360d661b919ae3e2aa5a9150f275abe75 |
| crates/mu-server/tests/host.rs | c77d04b77e1fcbcbf347a172a406b0c97cd5ceac | sha256:944ce730570d943159bb9d500d181f9f6910cfae2680383ac349530f8302ec24 |
| crates/mu-server/tests/support/mod.rs | 56d5e8b708967d9797040a62c3d6f77dbeec4fa9 | sha256:a183ab5dc1b500207fdea4593a1fafd8f8319bd6a5a8d0f8d01612d5bb3c754e |
| docs/src/content/docs/decisions/ids-and-names.md | a65496c5350d38c171b6ee48e68db17b315b1c2c | sha256:7dc05cbefe2cdcbe8c376a74cf731ef6f4bd70a0222d98be29ceb4871b1baaba |
| docs/src/content/docs/guides/journal-backup.md | 81450cd54c5ebf92e9824d20be1db58b6d87cd26 | sha256:093854b47ee680db4b7fe338940bf7a1979c23c6dad5b9f9a0046f8289f621dd |
| openspec/changes/restore-guard/.openspec.yaml | 0b814123e44142882882ee26d9d5d2e6d2572472 |  |
| openspec/changes/restore-guard/clarify.md | cfdae4dd3af4e65fd624be6cc363d8c5ddc1c900 |  |
| openspec/changes/restore-guard/design.md | 4142d7f1de0466ea86321284369394a147db11fa |  |
| openspec/changes/restore-guard/explore.md | 1ef317f8189242f135d6af3a2a983c8023f96b8b |  |
| openspec/changes/restore-guard/proposal.md | 832fba34f5fd05c0993bf51db16dc117f2295280 |  |
| openspec/changes/restore-guard/specs/device-presence/spec.md | 36dfc52ecada3b3c2ad0277c125fec03275df6f0 |  |
| openspec/changes/restore-guard/specs/event-journal/spec.md | e725659fcfb6df4edc90d93445a1104a5a12c9c7 |  |
| openspec/changes/restore-guard/specs/journal-backup/spec.md | c0bbacc8d7fbad40896dac68cf07b6d9ea06fb9c |  |
| openspec/changes/restore-guard/tasks.md | sha256:6dea89fe97be2999216f6151ac5109af47e776a5af9da1cfc34c37e2eee061e4 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-29)

Verdict approve at head 55e5125fb9f48b35b6d206ade3a56377d71ccf8e.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
