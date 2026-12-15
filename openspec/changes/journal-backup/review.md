---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-15T01:32:33+00:00
head: 7ad120a194a81181ae08ca46299a9d48f4832921
round: 3
next_id: 20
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
| R-17 | verify | blocker | in-change | ver-1.1: Task 5.3 is not done in apply.json. It is a check of the workspace, not this review or the archive, so the exception does not apply. The run of mise run check at head exited 0 in verification-runs.txt.; ver-2.1: Task 5.3 is not done in tasks.md. It is a check of the workspace, not the review or the archive, so it does not stay open while the review runs. | tasks.md > 5. Documentation and checks — "- [ ] 5.3 Make sure that every check of the workspace passes. Verify with `mise run check`. Covers: none" | ver-1.1: Tick task 5.3 in tasks.md: its verification command mise run check exited 0 at this head.; ver-2.1: Run `mise run check` (the controller's run exited 0), and tick task 5.3. |  | severity? should-fix 0.69 | unmet-requirement |
| R-18 | verify | blocker | in-change | I6 names crates/mu-core/src/portal.rs as its Enforced path, but the check that refuses a connect while held lives in the connect of the session in crates/mu-core/src/session.rs. portal.rs only carries the flag (start_held, release) and turns the error into a skip in connect_as_server; serve.rs skips connect_at_start. D5 itself places the hold in session.rs. | design.md > Invariants — "I6: While the server waits for a restore, no world connects. Enforced: `crates/mu-core/src/portal.rs`." | Change the Enforced path of I6 in design.md to crates/mu-core/src/session.rs (the connect of the session), with crates/mu-core/src/portal.rs for the flag that start_held sets and release clears. |  |  | wrong-behaviour |
| R-19 | verify | blocker | in-change | the requirement 'The repository defines the lines of a backup with a JSON Schema' is PARTIAL: Scenario 'A backup matches its schema' gives a backup with events of each kind and each source, and D7 says a test writes one. The schema test backs up only five events of a fake connect, and edge_lines_match_the_schema uses only kind line and source game. Removing prompt, message, custom, script_error or disconnected from the kind enum, or script from the source enum, fails no test. Add a backup, or event_line calls, with each EventKind and each Source, and check each line against the schema. | review > requirement — "The repository defines the lines of a backup with a JSON Schema" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | b0ed3dcb913b8704f2e654ce608bd0315553c2cf | dfef211b1c639b4dd336533f143a5c59e5a9e973d28898ed23a9164f0c594d7f | 72d96f770538 | changes-requested | 16 | 0 | 0 | 0 |  |
| 2 | plan | check | bd737f9c47c65f5488d558718cdfd96eb9fa6a56 | 7adc95b56c31f3b143e0b8bc7f2e7f43750ff09de957dff3c9ac063c2eb4c2c2 | 72d96f770538 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 7ad120a194a81181ae08ca46299a9d48f4832921 | 991c4cfc43ddbc0f8174c49fd2bf87d6243c9840a56a1e3599891e118d93c6d4 | ed6ac523d8f5 | changes-requested | 3 | 0 | 0 | 16 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Each journal has a journal id | MET | crates/mu-core/src/journal/file.rs:1092 — "let started = make_new(&new, head.journal_id, head.created_ms).and_then(\|conn\| {"; crates/mu-core/src/journal/file.rs:1280 — "inner.id = checked.id;"; crates/mu-core/src/journal/file.rs:978 — "self.lock().id"; crates/mu-core/src/journal.rs:346 — "id: Ulid::generate(),"; crates/mu-cli/tests/journal_backup.rs:371 — "assert_eq!((hello.journal_id, hello.last_seq >= 8), (id, true));"; crates/mu-cli/tests/journal_backup.rs:390 — "assert_eq!(stored, id);"; crates/mu-core/src/journal/file.rs:1946 — "assert_eq!(journal.journal_id(), head.journal_id);"; crates/mu-cli/tests/journal.rs:754 — "assert_eq!(after.journal_id, before.journal_id);"; crates/mu-cli/tests/journal.rs:786 — "assert_ne!(after.journal_id, before.journal_id);" |  | 3 |
| mu journal backup writes the journal to a file | MET | crates/mu-cli/src/journal_verb.rs:73 — "Reached::first(bootstrap, async \|client\| client.backup_journal().await)?;"; crates/mu-cli/src/journal_verb.rs:115 — "let temporary = tempfile::NamedTempFile::new_in(dir).map_err(\|error\| failed(&error))?;"; crates/mu-cli/src/journal_verb.rs:96 — ""{shown}: {count} events of the journal {journal_id}""; crates/mu-cli/tests/journal_backup.rs:207 — "format!("{}: 5 events of the journal {id}\\n", file.display())"; crates/mu-cli/tests/journal_backup.rs:209 — "assert_eq!(mode(&file), 0o600);"; crates/mu-cli/tests/journal_backup.rs:244 — "assert_eq!(lines(&file).len(), 1);" |  | 3 |
| A backup holds the events up to its start | MET | crates/mu-server/src/service.rs:775 — "match journal.head() {"; crates/mu-server/src/backup.rs:151 — ".take_while(\|row\| row.event.seq <= last)"; crates/mu-server/src/backup.rs:259 — "append(&*journal, "6");"; crates/mu-server/src/backup.rs:264 — "assert_eq!(all, [1, 2, 3, 4, 5]);" |  | 3 |
| The header of a backup names the journal | MET | crates/mu-cli/src/backup_format.rs:89 — "anchor_hash: hex::encode(&header.anchor_hash),"; crates/mu-core/src/journal/file.rs:1020 — "last_seq: inner.last.max(Seq("; crates/mu-cli/tests/journal_backup.rs:263 — "Some("mu-journal-backup"),"; crates/mu-core/src/journal/file.rs:1925 — "genesis(id),"; crates/mu-core/src/journal/file.rs:1891 — "assert_eq!(stored[2].hash, head.last_hash);"; crates/mu-cli/src/backup_format.rs:269 — "assert_eq!(read_header(1, &line), Ok(header()));" |  | 3 |
| An event line holds each field of the event | MET | crates/mu-cli/src/backup_format.rs:52 — "#[serde(serialize_with = "decimal", deserialize_with = "from_decimal")]"; crates/mu-cli/src/backup_format.rs:120 — "hash: hex::encode(&event.hash),"; crates/mu-cli/src/backup_format.rs:257 — "assert_eq!(value["time_ns"], "1765000000123456789");"; crates/mu-cli/tests/journal_backup.rs:292 — "assert_eq!(errors, Vec::<String>::new());" |  | 3 |
| The repository defines the lines of a backup with a JSON Schema | PARTIAL | crates/mu-cli/schemas/journal-backup-v1.schema.json:85 — ""enum": ["; crates/mu-cli/tests/journal_backup.rs:277 — "let (file, _) = backup_of_five(&dir).await;"; crates/mu-cli/src/backup_format.rs:237 — "kind: "line".to_owned(),"; design.md > D7: The schema file lives beside the code that writes the lines — "A test of `mu-cli` writes a backup with each kind and each source." | Scenario 'A backup matches its schema' gives a backup with events of each kind and each source, and D7 says a test writes one. The schema test backs up only five events of a fake connect, and edge_lines_match_the_schema uses only kind line and source game. Removing prompt, message, custom, script_error or disconnected from the kind enum, or script from the source enum, fails no test. Add a backup, or event_line calls, with each EventKind and each Source, and check each line against the schema. | 3 |
| A backup refuses what it cannot write | MET | crates/mu-cli/src/journal_verb.rs:68 — "Ok(_) => return Err(format!("{shown}: something is at the path")),"; crates/mu-core/src/journal.rs:239 — "Err(RestoreError::InMemory)"; crates/mu-cli/src/journal_verb.rs:157 — "temporary.persist_noclobber(file).map_err(\|error\| {"; crates/mu-cli/tests/journal_backup.rs:305 — "assert_eq!(std::fs::read_to_string(&file).unwrap(), "keep");"; crates/mu-cli/tests/journal_backup.rs:317 — "fails_with(&output, "the server keeps its journal in memory");"; crates/mu-cli/src/journal_verb.rs:341 — "("the stream ended", Vec::new())" |  | 3 |
| mu journal restore puts a backup in the place of an empty journal | MET | crates/mu-core/src/journal/file.rs:1219 — "self.journal.swap(&self.new)?;"; crates/mu-cli/src/journal_verb.rs:228 — ""{shown}: {} events restored to the journal {}","; crates/mu-cli/tests/journal_backup.rs:338 — "assert_eq!(hello(&server).await.journal_id, id);"; crates/mu-cli/tests/journal_backup.rs:355 — "assert_eq!(without_mu(&again), without_mu(&file));" |  | 3 |
| A restored journal keeps the identity of the backup | MET | crates/mu-core/src/journal/file.rs:1092 — "let started = make_new(&new, head.journal_id, head.created_ms).and_then(\|conn\| {"; crates/mu-core/src/journal/file.rs:1216 — "check(&conn, &self.new).map_err(opened)?;"; crates/mu-core/src/journal/file.rs:1950 — "assert_eq!(backup_of(&path), (head, stored));"; crates/mu-core/src/journal/file.rs:1962 — "assert_eq!(event.seq, Seq(6));"; crates/mu-cli/tests/journal_backup.rs:371 — "assert_eq!((hello.journal_id, hello.last_seq >= 8), (id, true));" |  | 3 |
| A restore refuses a journal that holds events | MET | crates/mu-core/src/journal/file.rs:1085 — "if self.lock().last > Seq(0) {"; crates/mu-core/src/journal/file.rs:1242 — "if inner.last > Seq(0) {"; crates/mu-cli/tests/journal_backup.rs:401 — "fails_with(&output, "the journal holds events");"; crates/mu-core/src/journal/file.rs:2021 — "assert_eq!((journal.journal_id(), journal.last()), (id, Seq(3)));"; crates/mu-cli/tests/journal_backup.rs:415 — "fails_with(&output, "the server keeps its journal in memory");" |  | 3 |
| A restore refuses a backup that does not check | MET | crates/mu-core/src/journal/file.rs:1191 — "if computed != stored.hash {"; crates/mu-core/src/journal/file.rs:1204 — "return Err(RestoreError::EndsEarly(self.head.last_seq));"; crates/mu-cli/src/backup_format.rs:165 — ""the version is {other}, and this mu reads version {VERSION}""; crates/mu-cli/tests/journal_backup.rs:435 — "fails_with(&output, "line 4");"; crates/mu-cli/tests/journal_backup.rs:444 — "fails_with(&output, "the backup ends before event 5");"; crates/mu-cli/tests/journal_backup.rs:469 — "fails_with(&output, "line 3");"; crates/mu-cli/tests/journal_backup.rs:428 — "still_waits(&server).await;" |  | 3 |
| A refused backup names its first bad line | MET | crates/mu-server/src/backup.rs:207 — ".map_err(\|error\| status(&error, Some(line)))?;"; crates/mu-cli/src/journal_verb.rs:221 — ".filter(\|line\| error.contains(&format!("line {}: the line holds no event", line.line)));"; crates/mu-cli/tests/journal_backup.rs:501 — "fails_with(&output, "line 3");"; crates/mu-cli/tests/journal_backup.rs:490 — "fails_with(&output, "line 6");" |  | 3 |
| mu journal restore starts no server | MET | crates/mu-cli/src/journal_verb.rs:198 — "Ok(Found::Nothing) => return (Err(no_server()), None),"; crates/mu-cli/src/journal_verb.rs:192 — ""no server answers on {}: start one with mu server --wait-for-restore","; crates/mu-cli/tests/journal_backup.rs:537 — "fails_with(&output, "--wait-for-restore");"; crates/mu-cli/tests/journal_backup.rs:538 — "assert!(!socket.exists());" |  | 3 |
| A server can wait for a restore | MET | crates/mu-core/src/session.rs:1308 — "if self.is_held() {"; crates/mu-server/src/serve.rs:175 — "Portal::start_held(journal, worlds, handlers)"; crates/mu-server/src/convert.rs:22 — "\| PortalError::WaitsForRestore => ConnectError::failed_precondition(message),"; crates/mu-core/src/portal.rs:578 — "if let Err(PortalError::WaitsForRestore) = connected {"; crates/mu-cli/tests/journal_backup.rs:564 — "assert!(refused.message.contains("waits for a restore"), "{refused}");"; crates/mu-core/tests/restore_hold.rs:41 — "assert_eq!(portal.add(aria).await, Ok(()));"; crates/mu-server/tests/host.rs:733 — "assert_eq!(refused.code, connectrpc::ErrorCode::FailedPrecondition);" |  | 3 |
| The worlds connect after a restore | MET | crates/mu-server/src/service.rs:798 — "tokio::spawn(async move { portal.release().await });"; crates/mu-core/src/portal.rs:608 — "if sender.send(Request::Release(reply)).is_ok() && answer.await == Ok(true) {"; crates/mu-cli/tests/journal_backup.rs:603 — "server.up(WORLD).await;"; crates/mu-cli/tests/journal_backup.rs:428 — "still_waits(&server).await;"; crates/mu-server/tests/host.rs:739 — "let _game = accepted(&listener).await;" |  | 3 |
| A wait for a restore needs a journal with no events | MET | crates/mu-server/src/serve.rs:145 — "if head.last_seq > mu_core::Seq(0) {"; crates/mu-server/src/serve.rs:146 — "return Err(ServeError::NoRestore(mu_core::RestoreError::HoldsEvents));"; crates/mu-cli/tests/journal_backup.rs:613 — "assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));"; crates/mu-cli/tests/journal_backup.rs:615 — "stderr(&output).contains("the journal holds events")," |  | 3 |
| A restart keeps the wait only while the journal is empty | MET | crates/mu-cli/src/server.rs:414 — "if std::env::var_os(RESTART_ENV).is_some() && journal.last() > mu_core::Seq(0) {"; crates/mu-cli/src/server.rs:427 — "if !wait_for_restore {"; crates/mu-cli/tests/journal_backup.rs:656 — "server.up(WORLD).await;"; crates/mu-cli/tests/journal_backup.rs:665 — "still_waits(&server).await;"; crates/mu-cli/tests/journal_backup.rs:668 — "server.up(WORLD).await;" |  | 3 |
| A restore ends each open stream | MET | crates/mu-core/src/journal/file.rs:1287 — "inner.live = broadcast::channel(DEFAULT_CAPACITY).0;"; crates/mu-core/src/journal/subscription.rs:153 — "Err(RecvError::Closed) => return None,"; crates/mu-server/tests/host.rs:688 — ".expect("the stream ends");"; crates/mu-server/tests/host.rs:690 — "assert_eq!((hello.journal_id, hello.last_seq), (id, 3));"; crates/mu-core/src/journal/file.rs:2051 — "Err(broadcast::error::RecvError::Closed)" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The journal id of a file outlives a restart | crates/mu-cli/tests/journal.rs: the_journal_id_of_a_file_outlives_a_restart | covered | pass | 3 |
| A new file has a new journal id | crates/mu-cli/tests/journal.rs: a_new_file_has_a_new_journal_id | covered | pass | 3 |
| A memory journal has a new journal id at each start | crates/mu-cli/tests/journal.rs: a_memory_journal_has_a_new_journal_id_at_each_start | covered | pass | 3 |
| A restored file keeps the journal id of the backup | crates/mu-cli/tests/journal_backup.rs: the_journal_goes_on_after_a_restore; a_restored_file_keeps_its_journal_id; crates/mu-core/src/journal/file.rs: a_restore_copies_the_identity | covered | pass | 3 |
| A backup of five events | crates/mu-cli/tests/journal_backup.rs: a_backup_of_five_events; restore_into_a_new_journal (the chain check of the restore covers the other fields) | covered | pass | 3 |
| An empty journal | crates/mu-cli/tests/journal_backup.rs: a_backup_of_an_empty_journal | covered | pass | 3 |
| Events during a backup | crates/mu-server/src/backup.rs: a_backup_stops_at_its_head | covered | pass | 3 |
| The header of a backup | crates/mu-cli/tests/journal_backup.rs: the_header_names_the_journal; crates/mu-core/src/journal/file.rs: head_names_the_journal, stored_rows_hold_origin_and_hash; crates/mu-cli/src/backup_format.rs: a_header_round_trips; crates/mu-cli/tests/journal_backup.rs: restore_into_a_new_journal | covered | pass | 3 |
| The time of an event | crates/mu-cli/src/backup_format.rs: the_time_is_a_string | covered | pass | 3 |
| A backup matches its schema | crates/mu-cli/tests/journal_backup.rs: a_backup_matches_its_schema; crates/mu-cli/src/backup_format.rs: edge_lines_match_the_schema | partial | pass | 3 |
| A file that exists | crates/mu-cli/tests/journal_backup.rs: a_file_that_exists_is_kept | covered | pass | 3 |
| A memory journal | crates/mu-cli/tests/journal_backup.rs: a_backup_of_a_memory_journal_fails | covered | pass | 3 |
| A stream that ends early | crates/mu-cli/src/journal_verb.rs: a_failed_stream_leaves_no_file | covered | pass | 3 |
| A restore into a new journal | crates/mu-cli/tests/journal_backup.rs: restore_into_a_new_journal | covered | pass | 3 |
| The journal goes on after a restore | crates/mu-cli/tests/journal_backup.rs: the_journal_goes_on_after_a_restore; crates/mu-core/src/journal/file.rs: the_journal_goes_on_after_a_restore | covered | pass | 3 |
| A journal with events | crates/mu-cli/tests/journal_backup.rs: a_restore_into_a_journal_with_events_fails; crates/mu-core/src/journal/file.rs: a_restore_into_a_journal_with_events_is_refused | covered | pass | 3 |
| A memory journal refuses a restore | crates/mu-cli/tests/journal_backup.rs: a_restore_into_a_memory_journal_fails | covered | pass | 3 |
| A changed text | crates/mu-cli/tests/journal_backup.rs: a_changed_text_names_its_line | covered | pass | 3 |
| A backup that ends early | crates/mu-cli/tests/journal_backup.rs: a_backup_that_ends_early_fails | covered | pass | 3 |
| A later version | crates/mu-cli/tests/journal_backup.rs: a_later_version_names_line_1 | covered | pass | 3 |
| A line that is not JSON | crates/mu-cli/tests/journal_backup.rs: a_line_that_is_not_json_names_its_line | covered | pass | 3 |
| The line of a bad hash | crates/mu-cli/tests/journal_backup.rs: the_line_of_a_bad_hash | covered | pass | 3 |
| No server runs | crates/mu-cli/tests/journal_backup.rs: a_restore_starts_no_server | covered | pass | 3 |
| An autoconnect world waits | crates/mu-cli/tests/journal_backup.rs: an_autoconnect_world_waits; crates/mu-core/tests/restore_hold.rs: a_held_portal_refuses_a_connect | covered | pass | 3 |
| The worlds connect after a restore | crates/mu-cli/tests/journal_backup.rs: the_worlds_connect_after_a_restore; crates/mu-server/tests/host.rs: a_held_server_skips_an_autoconnect_reload | covered | pass | 3 |
| A wait on a journal with events | crates/mu-cli/tests/journal_backup.rs: a_wait_on_a_journal_with_events_fails | covered | pass | 3 |
| A restart after a restore does not wait | crates/mu-cli/tests/journal_backup.rs: a_restart_after_a_restore_does_not_wait | covered | pass | 3 |
| A restart while the server waits keeps the autoconnect | crates/mu-cli/tests/journal_backup.rs: a_restart_while_waiting_keeps_the_autoconnect | covered | pass | 3 |
| A client sees the restored journal | crates/mu-server/tests/host.rs: a_restore_ends_the_streams | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo doc -p connectrpc --no-deps --locked`
- exit 0: `cargo info jsonschema`
- exit 0: `cargo doc -p tempfile --no-deps --locked`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(journal)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(stored)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(restore)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(held) | test(release) | test(server_handlers)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(backup)'`
- exit 0: `cargo nextest run -p mu-server --test host --locked`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(help) | test(restart)'`
- exit 0: `cargo clippy -p mu-client --locked -- -D warnings`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(backup_format)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(journal_verb)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked`
- exit 0: `mise run lint:changes`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(the_journal_id_of_a_file_outlives_a_restart)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(a_new_file_has_a_new_journal_id)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(a_memory_journal_has_a_new_journal_id_at_each_start)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(the_journal_goes_on_after_a_restore)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(a_restored_file_keeps_its_journal_id)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(a_restore_copies_the_identity)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(a_backup_of_five_events)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(restore_into_a_new_journal)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(a_backup_of_an_empty_journal)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(a_backup_stops_at_its_head)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(the_header_names_the_journal)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(head_names_the_journal)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(stored_rows_hold_origin_and_hash)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(a_header_round_trips)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(the_time_is_a_string)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(a_backup_matches_its_schema)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(edge_lines_match_the_schema)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(a_file_that_exists_is_kept)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(a_backup_of_a_memory_journal_fails)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(a_failed_stream_leaves_no_file)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(the_journal_goes_on_after_a_restore)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(a_restore_into_a_journal_with_events_fails)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(a_restore_into_a_journal_with_events_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(a_restore_into_a_memory_journal_fails)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(a_changed_text_names_its_line)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(a_backup_that_ends_early_fails)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(a_later_version_names_line_1)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(a_line_that_is_not_json_names_its_line)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(the_line_of_a_bad_hash)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(a_restore_starts_no_server)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(an_autoconnect_world_waits)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(a_held_portal_refuses_a_connect)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(the_worlds_connect_after_a_restore)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(a_held_server_skips_an_autoconnect_reload)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(a_wait_on_a_journal_with_events_fails)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(a_restart_after_a_restore_does_not_wait)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(a_restart_while_waiting_keeps_the_autoconnect)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(a_restore_ends_the_streams)'`

## Dropped

None.

## Lens notes

- verify: Task 5.2 is open, and its only step is this review, so it gets no open-task finding.
- verify: The three scenarios that the change did not alter are covered by tests in crates/mu-cli/tests/journal.rs, which ran in cargo nextest run --workspace through mise run check (exit 0).
- verify: The scenario of a restored file: the_journal_goes_on_after_a_restore restarts the server on new.db and asserts the journal id of the Hello equals the id of the backup, which is the THEN as written. a_restored_file_keeps_its_journal_id reads the meta row of the file after the stop, and a_restore_copies_the_identity checks the id in memory and after a reopen.
- verify: Waits checked for this batch: ServerBuilder::start waits for the serving line, the restore verb returns only after finish and the swap, holds() polls last_seq of a new Hello, and stop() waits for the exit of the process before the test opens the file. Each proves the state the next step reads.
- verify: event_stream in crates/mu-server/src/service.rs reads journal.journal_id() after the subscription opens. A restore between the two gives one Hello with the new id and the first and last of the old empty journal. The stream then ends at once, and the client subscribes again, so no wrong state persists.
- verify: unlisted-edge: mu journal restore reads the file and its header before it looks for a server, so with no server and a missing file or a bad header the error names the file and not --wait-for-restore.
- verify: D8 says the backup reaches the server with an empty first call. At head the first call of Reached::first is client.backup_journal(), which only opens the stream inside the bound; the events still run outside it with a bound on each message, so the intent of D8 holds.
- verify: Prior row R-13: FileJournal::swap calls fs::rename inline and the shared sync_dir, not swap_in, because a failed directory sync after the rename is only a warning there. make_new and sync_dir are shared with create, so no finding.
- verify: The prior rows R-4 to R-12, R-14 and R-15 are fixed at head: per-message bound in journal_verb.rs, check() before the swap, tests for a chain past its head, a missing field, another format, an empty backup, the paged stop at the head, schema edge lines and a proptest round trip, and the .new side file.
- verify: a_restore_into_a_journal_with_events_fails restores a backup of src.db into src.db itself, so the journal id of the backup and the journal are the same; the unit test a_restore_into_a_journal_with_events_is_refused covers that the journal stays as it was with another id.
- verify: Task 5.3 (line 34 of tasks.md, `mise run check`) is open in apply.json; task 5.2 is this review and is exempt. The open-task finding is change-wide and is left to batch 1, which owns rows of no requirement.
- verify: unlisted-edge: RestoreJournal answers before the spawned Portal::release swaps the hold off (crates/mu-server/src/service.rs:798), so a Connect sent in that window after a passing restore is still refused with failed_precondition. No scenario covers a Connect right after the answer.
- verify: Wait check: a_restore_ends_the_streams waits for the end of the stream under BOUND and then opens a new stream; a_restart_* wait for a new instance id before acting, and server.up polls ListWorlds for CONNECTED. Each wait proves the state that the next step needs in the server.
- verify: The reload path of the hold: store.rs:1010 awaits connect_as_server, so a_held_server_skips_an_autoconnect_reload sees Connecting, not Disconnected, if the hold in session.rs:1308 is removed; the ListWorlds assertion is not masked.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The user documentation gets a page about the backup and the restore."] | resolved | resolved in round 3 from fixed 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  | severity? should-fix 0.83 | The What Changes item for the guide page has no requirement, and no decision produces it; only the Reuse list and task 5.1 name the page. |
| R-2 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["clarify.md","Q4: A server that starts on an empty journal connects its autoconnect worlds and records events at once. How does a restore get a journal with no events?"],"The server gets the flag `--wait-for-restore`, which holds each connect until a restore ends."] | resolved | resolved in round 3 from fixed 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | D5 and clarify Q4 assume that a server whose connects are held records no event. At head a world session records events with no connection: the script errors of its load at the start, and SETTINGS_APPLIED after a reload. A waiting server with such a world then holds events, and each restore into it fails with 'the journal holds events'. |
| R-3 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: A restore ends each open stream through a new live channel"],"Each open receiver then gets `Closed`, and the stream of each subscriber ends."] | resolved | resolved in round 3 from fixed 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | pap-3: D4 says a closed live channel only ends the streams of subscribers, who subscribe again. At head the task of the server handlers also holds a subscription, and it stops for good when that subscription ends. After a restore, the server handlers of an embedding host stop, and wait_idle then fails.; ped-10: The swap of D4 also closes the receiver of the server-handler task, and that task returns for good on a closed journal. On a host with server handlers, they stop after a restore. Neither a scenario nor Not covered names this. |
| R-4 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D8: The restore verb never starts a server, and the backup verb does"],"`mu journal backup` reaches the server with `reached`, which starts one, as each verb that reads the server does."] | resolved | resolved in round 3 from fixed 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | D8 picks `reached` because it starts a server. At head `reached` also puts the start, the first list and the whole call under one bound of the server wait, 5 seconds by default. A backup of a large journal is a streamed call, so it fails at that bound. |
| R-5 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D3: A restore writes a new file beside the journal and swaps it under the lock"],"For each event, it computes the hash from the hash before it."] | resolved | resolved in round 3 from fixed 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | The restore check of D3 is weaker than `check`, which the reopen after the rename runs. A header whose journal_id alone is edited chains cleanly from its anchor_hash, passes the restore, and fails the genesis rule at the reopen. By then the rename has replaced the old file, so I1 has no old file to open again. |
| R-6 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/journal-backup/spec.md","Requirement: A restore refuses a backup that does not check"],"The last event does not equal `last_seq` and `last_hash` of the header."] | resolved | resolved in round 3 from fixed 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | The end-of-chain rule is an equality, and the plan tests only one side of it: a chain that ends early. No test sends a chain that runs past `last_seq`, or one that ends at `last_seq` with another `last_hash`. |
| R-7 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: A restore refuses a backup that does not check"],"A line does not have the fields of its format."] | resolved | resolved in round 3 from fixed 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | The refusal of a line that lacks a field of its format has no planned test. The tests cover a line that is not JSON, a changed text, a bad hash, a short chain and version 2, but no line that is valid JSON with a field missing. |
| R-8 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: A restore refuses a backup that does not check"],"The header names another `format`, or a `version` that the server does not read."] | resolved | resolved in round 3 from fixed 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | The refusal of a header with another `format` text has no planned test. Only `version` 2 is tested, so a reader that checks the version alone passes every planned test. |
| R-9 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/journal-backup/spec.md","Requirement: The header of a backup names the journal"],"`last_seq` and `last_hash` SHALL name the last event of the backup. With no event, they SHALL name the anchor."] | resolved | resolved in round 3 from fixed 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | No test restores a backup of zero events, a header whose `last_seq` and `last_hash` name the anchor. That empty edge reaches `finish` with no event inserted and swaps in a new journal id. The plan tests only the backup of an empty journal. |
| R-10 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: A server can wait for a restore"],"This SHALL hold for a connect at the start, a `Connect` call, and a world that an add or a reload brings with `autoconnect`."] | resolved | resolved in round 3 from fixed 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | The hold must also stop a world with autoconnect that a reload brings. The reload in store.rs calls `connect_as_server` directly, and D5 and task 2.4 gate only `Portal::connect` and the add. No task creates a gate or a test on that path. |
| R-11 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/journal-backup/spec.md","Scenario: Events during a backup"],"a backup starts, and the journal records event 6 before the backup ends"] | resolved | resolved in round 3 from fixed 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | The task for `a_backup_stops_at_its_head` does not say when event 6 is appended. If the append comes before the call, or after the server has read its only page of 256, the test passes even with no stop at `last`. |
| R-12 | 1 | 3 | should-fix | in-change | false-test | ["path","crates/mu-core/src/journal/file.rs",232] | resolved | resolved in round 3 from fixed 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | The schema test of I7 uses only events that the fake world records now, so the times are mid-range. It never checks a `time_ns` that is negative or at the bounds of i64, which the journal stores. It never checks depth 255 or a text with a line break, so a schema pattern such as only digits for `time_ns` passes the test. |
| R-13 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D3: A restore writes a new file beside the journal and swaps it under the lock"],"renames `<file>.restore` to the file and syncs the directory"] | resolved | resolved in round 3 from fixed 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  | severity? suggestion 0.75 | D3 repeats the build-beside, rename and directory-sync steps of `create` for the restore file instead of sharing them. |
| R-14 | 1 | 3 | suggestion | in-change |  | ["artifact",["tasks.md","4. The client and the verb"],"Add the unit tests `the_time_is_a_string`, `a_line_round_trips`, `a_later_version_is_refused` and `a_line_that_is_not_json_names_its_line`."] | resolved | resolved in round 3 from fixed 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | `a_line_round_trips` is an example test of a round trip over an unbounded domain: any text, any i64 time, any depth and any list of streams. |
| R-15 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D3: A restore writes a new file beside the journal and swaps it under the lock"],"A crash leaves a `<file>.restore`, which the next restore deletes first."] | resolved | resolved in round 3 from fixed 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  | severity? should-fix 0.73 | D3 names `<file>.restore` for the side file, but `create` uses `<path>.new` with a stale-file cleanup. The design gives no reason for a second name and a second stale rule. |
| R-16 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Reuse"],"the crate `tempfile`, which `crates/mu-cli/Cargo.toml` already names for tests"] | resolved | resolved in round 3 from fixed 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | D6 and the Reuse list say `tempfile` is already named in mu-cli for tests, and `jsonschema` is a new crate. Neither row says how the crates enter the workspace manifest. |
| R-17 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","5. Documentation and checks"],"- [ ] 5.3 Make sure that every check of the workspace passes. Verify with `mise run check`. Covers: none"] | fixed | decdd66bfeebfa3d318ccfb3aceee757cab0448c | 3 |  | severity? should-fix 0.69 | ver-1.1: Task 5.3 is not done in apply.json. It is a check of the workspace, not this review or the archive, so the exception does not apply. The run of mise run check at head exited 0 in verification-runs.txt.; ver-2.1: Task 5.3 is not done in tasks.md. It is a check of the workspace, not the review or the archive, so it does not stay open while the review runs. |
| R-18 | 3 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I6: While the server waits for a restore, no world connects. Enforced: `crates/mu-core/src/portal.rs`."] | fixed | decdd66bfeebfa3d318ccfb3aceee757cab0448c | 3 |  |  | I6 names crates/mu-core/src/portal.rs as its Enforced path, but the check that refuses a connect while held lives in the connect of the session in crates/mu-core/src/session.rs. portal.rs only carries the flag (start_held, release) and turns the error into a skip in connect_as_server; serve.rs skips connect_at_start. D5 itself places the hold in session.rs. |
| R-19 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The repository defines the lines of a backup with a JSON Schema"] | fixed | decdd66bfeebfa3d318ccfb3aceee757cab0448c | 3 |  |  | the requirement 'The repository defines the lines of a backup with a JSON Schema' is PARTIAL: Scenario 'A backup matches its schema' gives a backup with events of each kind and each source, and D7 says a test writes one. The schema test backs up only five events of a fake connect, and edge_lines_match_the_schema uses only kind line and source game. Removing prompt, message, custom, script_error or disconnected from the kind enum, or script from the source enum, fails no test. Add a backup, or event_line calls, with each EventKind and each Source, and check each line against the schema. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261214-200811.873.yaml | 922cc826dd0d78ba24bab6962cb652491f785ea0 | sha256:8685818235cf7f621c1ec40672fb35c20648054764a4e6126d3e1555c935cbd7 |
| Cargo.lock | b2b540ebe11de59f3751e7014ea4cfe8ced16406 | sha256:e0a906350d2b894ca8986b213e58eddde14ffe02ea5f7f8ab5838eda2d9b60a0 |
| Cargo.toml | c6fbe1c2495d9799ca5c1d98edcdb1ab40d6828e | sha256:00904055c2eed3728777b500b458cf8953ad43d547e1af2c331a64f2fd5f3043 |
| crates/mu-cli/Cargo.toml | ab23607b309cbfa187917d636582ee400e3a6144 | sha256:ea38aa85749235e07f07781e13bee1d31eebcb0db80fddf79643f777fe279fb7 |
| crates/mu-cli/schemas/journal-backup-v1.schema.json | 639d77cd0b35be29b97752fcd4e70c840d2fcee9 | sha256:776bebd6a912b453e51174a038b24d59814688ce436c7eeb4d9ed252ae7b799f |
| crates/mu-cli/src/backup_format.rs | 3ce47fb029315574639c1eafd6823f0551c898d4 | sha256:95e3070356d5dff8c6f41d7b355d7ed826667ac9b5183f5a497ae4ce0891c0a9 |
| crates/mu-cli/src/journal_verb.rs | 6ed14f8ee442e8897f152f036b56e9f1dfec7da2 | sha256:5151f216591203d9d59aed4e249cd2c520804bb677348bfdfe86f6c4a8c58c1a |
| crates/mu-cli/src/lib.rs | eab55796b4a1b748af1adf215bdbde8b630fbf94 | sha256:3b7d44ef99ce29dd361bca0d83c5926f2158484fed314fb3ea3b07f82fed0449 |
| crates/mu-cli/src/reached.rs | d250e31c45f3b3dd88cfea82f3df308c5bbabfe7 | sha256:da830d84453ffc491faba5f431aabeb5ee4ef47828e087040be56b5b71651b61 |
| crates/mu-cli/src/server.rs | bd2fb757feebb0985da763baa1005ca3cf2a5d6d | sha256:750a4445ca1f62f273c61f9df3afd4908b31e19912a83a3cef15dfe70d1f0a29 |
| crates/mu-cli/tests/cli.rs | 1a51a3f98aeb348e6e5b73ce731fabbc9bbd5bb8 | sha256:dfeff48dc677eb10875508a3bd0b862274890d81b189a87fbc28df212da1a4e3 |
| crates/mu-cli/tests/journal_backup.rs | 9c0afc5db908d662c1145c554d0ae3096816c9fc | sha256:5316d6c6f631607924fbe5d5df963dba4509cdf44bec607bceb60c924b5c8d3a |
| crates/mu-cli/tests/workspace_boundary.rs | 51c395f229875b96eb3e23d5c7f1408f3ec0e872 | sha256:dad40218c90dd79e120b7c216dddcb89b70f38c7dfdf706becf4f5cb591cb53b |
| crates/mu-client/src/lib.rs | d6172349eb1b6cedc26da9d4821eebce3ce1734a | sha256:12e3767791cd4ae79c2fd4ff8c862675029c972bcc847bbf94deb90c1631f5a1 |
| crates/mu-core/src/error.rs | d56b6e4da0869fd6711c020ab47dd0589fa1b539 | sha256:b762a65fbd9a532799cbd0fe95c3dbbb1c4f181213e7ccff49ddb8847cd55a32 |
| crates/mu-core/src/journal.rs | 96b08e8c8fbe896f18f36b5ca5082d8678dbf23a | sha256:9a1247dcbda43017fb197ceac0d66a726dee22d86f38e4b48355a6cdd6aa1f9f |
| crates/mu-core/src/journal/file.rs | aa4250b04e3fe9f35b9226965e2eaa0d49c163ea | sha256:d96c70bb56520498b69ee4ec3f28a8cd8285213089ef473a82c8116ddede636c |
| crates/mu-core/src/lib.rs | 3f9fc983567220bf4c2c5f70d6f3fa4d1848bbcd | sha256:8e94707e990f7be104312f681b3bf5f0942104b512cc3638643a8c5eaf1136af |
| crates/mu-core/src/portal.rs | 55d37bfd5a9222ed300a7b28466a2289f3a088d8 | sha256:3d982e3b5cd0705699b50382b30766c4f3648e4c8e080dd4bba9acbbc5d42fb3 |
| crates/mu-core/src/session.rs | e6c6d119299360596b8d78ebc5d6675b4cbc84bc | sha256:86730a79542f7431df782aecf182f40836691c292185f05226057e4799f8193d |
| crates/mu-core/tests/restore_hold.rs | f35ef6397d28072da20eae259f5620c775825708 | sha256:33587b960c511c6e41893153dc1a765e88af596e49b847d32837888841e52ecd |
| crates/mu-proto/proto/mu/v1/portal.proto | db56527947aeed3a9fbd9784063ab1c6210e9ee3 | sha256:a3056848182195708eb076552231fe68944cae7e0cf468dfeab1a92f8abb700f |
| crates/mu-server/src/backup.rs | 8eeed06d389bac26209f2474e60632c3aa5ed03b | sha256:aeb17ecadb94c44508883b30621089fa9cf2b24e515790ae69a22fbf5e78aa41 |
| crates/mu-server/src/convert.rs | b2db46caa7e41504c6b05aab80d828d562d7ec64 | sha256:a54904879c1abce86ef3b4558d25f1b9aab33f73a9946732c0eb597fa06cc341 |
| crates/mu-server/src/host.rs | 20d4508b798f16c9700db78dfb9b2486399052db | sha256:60cf4f0e25294bd13e319cd96289f11ca6ab61931ee3a437b3a8634f70ab9a10 |
| crates/mu-server/src/lib.rs | 3ac7ff54a374ee6314a53265a52b308a82081b60 | sha256:e351ba88d96a5a3cc69cfa4ecbb0ed1e966f19c1793dfede8147318066810dd5 |
| crates/mu-server/src/serve.rs | 742648f937ca7f921db954dbcdd85f0dc0e84825 | sha256:87724e4d8311af0db90ff9138a3057392c2fb1f13bef57696c23a503f395b997 |
| crates/mu-server/src/service.rs | 680b5022ad5180ff607a10a3ae79c11c851590a9 | sha256:ca91b04a9e73861dd256dbd36561fe3f9c770ba1955cf67e7e2de5ee5c43e56f |
| crates/mu-server/tests/host.rs | 3235d91d5386e7d42346fa723c60944354579e24 | sha256:af2ce0958bf98572891689e2bae4358a59dd8cdc897ae734a5f037024f7a5463 |
| docs/src/content/docs/decisions/journal-storage.md | f80ed24805e12cd2b77ece35cb53f987b3c4b817 | sha256:8e97084e561b323c160933913cd8b6dafba1dacce0688853a0332820312d09e1 |
| docs/src/content/docs/guides/journal-backup.md | 2747fa64742415bc86fcf5b795e73b909a1c8f99 | sha256:146206cdb6417b4f7ec64f6bb4961768e4a8d079d1df536841b7da728172538d |
| docs/src/content/docs/guides/server.md | 69372b3c943157eeaf57f13677edd7d77d4a441b | sha256:0cb8be3a6223f1ccdc4b3680d49dfd67d1bc9d1cf98135b338f385556130d706 |
| openspec/changes/journal-backup/.openspec.yaml | 78a74d0926c280c9ffb243be0371b9ee05a1cbe2 |  |
| openspec/changes/journal-backup/clarify.md | a75cdb37aff2cc4040be7764e0b714994e040e13 |  |
| openspec/changes/journal-backup/design.md | fdee2113426d189bf460413b449f4cc108e9c04c |  |
| openspec/changes/journal-backup/proposal.md | 3b6bcc0b44444978c3563d5ca4a3181efd8f40f7 |  |
| openspec/changes/journal-backup/specs/event-journal/spec.md | b15c97ee424b3eb6e87aa40c8c9c0188f69973f4 |  |
| openspec/changes/journal-backup/specs/journal-backup/spec.md | 8db96aa72a1dc122fd83dbdaec48a9a9f8af2a38 |  |
| openspec/changes/journal-backup/tasks.md | sha256:73ad88f6a5fe96d9bc009b6bd823e048235a1d697e6b506546b9db97ba70ef24 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-15)

Verdict approve at head bd737f9c47c65f5488d558718cdfd96eb9fa6a56.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
