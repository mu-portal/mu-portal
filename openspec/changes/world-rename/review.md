---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-15T16:40:04+00:00
head: 30d2b0bd379bddce0d22c4a1e6f66c1022c10ef4
round: 3
next_id: 35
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
| R-7 | verify | blocker | in-change | ver-3.1: The test of I4 also passes for a migration that writes in place. The added table `worlds` makes M2 fail inside the one transaction of rusqlite_migration, and the transaction rolls back. So j.db keeps its bytes, and no .new and no .format-1 appear, whether the migration writes beside the file or into it.; ver-3.2: a_directory_that_takes_no_new_file never reaches the write of <dir>/j.db.new. The fixture is in WAL mode, so step 1 cannot create j.db-wal in the 0500 directory, and the open fails there. The test passes with steps 3 to 8 removed or broken, because the failure of step 1 gives the same exit status, path and bytes. | crates/mu-cli/tests/journal_migration.rs:418 — ".execute_batch("CREATE TABLE worlds (x INTEGER)")" | ver-3.1: Make the test of I4 fail for an in-place migration. For example, in a successful migration (a_journal_of_the_format_1_opens), assert that the inode of <dir>/j.db after the run differs from the inode before it. Only the rename of step 8 gives a new inode.; ver-3.2: Let step 1 pass in the 0500 directory, so that the run fails at the write of the new file. For example, create an empty <dir>/j.db-wal before the chmod, and assert that stderr names <dir>/j.db.new. | regression | severity? should-fix 0.72 | false-test |
| R-20 | verify | blocker | in-change | ver-1.1: Task 6.2 is not done in tasks.md, although its verification command `mise run check` exited 0 in the verification runs. Its step is not this review or the archive, so the exception does not cover it.; ver-2.1: Task 6.2 is not done in tasks.md. Its step is the run of mise run check, not this review. The controller's run of mise run check exited 0, so only the box stays open. | tasks.md > 6. Review and the checks of the workspace — "- [ ] 6.2 Make sure that every check of the workspace passes. Verify with `mise run check`. Covers: none" | ver-1.1: Run `mise run check` at the final head, and tick task 6.2 when it exits 0.; ver-2.1: Run mise run check at the final head and tick task 6.2 when it exits 0. |  | severity? should-fix 0.72 | unmet-requirement |
| R-21 | verify | blocker | in-change | The journal.migration span carries the path of the journal file. migrate::run emits the stderr notice of step 9 through tracing::warn! while the span is still entered. The OpenTelemetry layer takes mu_core events and adds each one to the current span as a span event. The message becomes the event name, and that message holds path.display(). So a migration of <dir>/j.db exports a span with an event named 'the journal <dir>/j.db moved from format 1 to format 2, ...'. This also leaves I11 unenforced in migrate.rs. The test checks only span.attributes, not span.events, so it passes. | specs/telemetry/spec.md > Requirement: A span for a migration of the journal — "The span SHALL NOT carry the path of the file or the text of an event." | Leave the span before the stderr notice. For example, run `span.in_scope(\|\| migrate(path, &new, &part))`, or drop `_entered` before `tracing::warn!`. Then extend span_of_a_migration so it also checks that no item of `span.events` names `j.db`. |  | severity? should-fix 0.72 | unmet-requirement |
| R-22 | verify | blocker | in-change | move_key removes the table [world-layouts] when the rename empties it. The header line goes, and so does each comment line above it, because toml_edit keeps those comments in the decor of the table. Example: a file `# my layouts\\n[world-layouts]\\n"alpha/bryn" = "wide"\\n` renamed from alpha/aria to alpha/bryn becomes an empty text, and the comment line is lost. The requirement says each other line of a file stays. | crates/mu-server/src/write.rs:201 — "file.remove(table);" | Keep the table when it becomes empty: remove the `empty` check and `file.remove(table)` in lines 196-202 of write.rs. Add a case to an_old_entry_of_the_new_id_is_replaced, or a unit test of move_key, where a comment line sits above a [world-layouts] header whose only entry is <new>, and assert that the comment line and the header line stay. |  | severity? should-fix 0.68 | unmet-requirement |
| R-23 | verify | blocker | in-change | a_renamed_world_with_autoconnect_connects reads game.connects() right after server.up. up waits for the server process to report CONNECTED. The fake game records a connection in its accept task, in the test runtime, which is another component. The test fails with correct code in this order: the server connects and answers ListWorlds with CONNECTED. The test thread then wakes once for both the listener and the reply, the up future runs first and returns, and connects() reads 1 before the accept task pushed the second connection. | crates/mu-cli/tests/world_rename.rs:192 — "assert_eq!(game.connects(), 2);" | Wait on the state of the game: call `support::connected(&game, 2).await` (it uses wait_for_connects) after server.up and before the assertion, or use it in place of the assertion. |  | severity? should-fix 0.72 | false-test |
| R-24 | verify | blocker | in-change | ver-5.3: I7 names crates/mu-server/src/store/worlds.rs as its Enforced path, but worlds.rs holds no rename code. The checks before the first write are in crates/mu-server/src/store/rename.rs: engine_checks, plan, made_item, and then retire and steps.; ver-6.5: I7 names crates/mu-server/src/store/worlds.rs as its Enforced path. The checks that run before the first write (engine_checks, plan, made_item) are in crates/mu-server/src/store/rename.rs. | design.md > Invariants — "I7: A rename writes nothing before each check of D9 passed. Enforced: crates/mu-server/src/store/worlds.rs." | ver-5.3: Change the Enforced path of I7 in design.md to crates/mu-server/src/store/rename.rs.; ver-6.5: Set the Enforced path of I7 to crates/mu-server/src/store/rename.rs. |  | severity? should-fix 0.78 | wrong-behaviour |
| R-25 | verify | blocker | in-change | I10 names crates/mu-server/src/store/worlds.rs as its Enforced path. The rule that a rename never deletes an item that the server did not make is enforced by the owns check in crates/mu-server/src/store/rename.rs, and by the owned check of delete_item in crates/mu-server/src/secrets.rs. | design.md > Invariants — "I10: A rename never deletes a secret item that the server did not make. Enforced: crates/mu-server/src/store/worlds.rs." | Change the Enforced path of I10 in design.md to crates/mu-server/src/store/rename.rs, and name crates/mu-server/src/secrets.rs as the second guard. |  |  | wrong-behaviour |
| R-26 | verify | blocker | in-change | The only test of the scenario 'A password that the server cannot read' makes the fake op fail `item get`. The earlier `owns` call already runs `op item get` for an op:// reference and refuses the rename, so the password read of check 13 (`load_password`, which runs `op read`) is never reached. If that read moved after the first write or were dropped, the test would still pass. | crates/mu-cli/tests/world_rename.rs:563 — "let state = r#"{"fail_commands": ["item get"]}"#;" | Have the test reach the read. Let the fake op answer `item get` with an item made for alpha/aria and fail `read`, or use a made Keychain item whose memory Keychain fails the get. Then assert the reference in stderr, no `item create`, and the unchanged character file. |  | severity? should-fix 0.73 | false-test |
| R-27 | verify | blocker | in-change | Task 6.2 is not done in tasks.md. The verification run of `mise run check` exited 0, but the box is open. | openspec/changes/world-rename/tasks.md:50 — "- [ ] 6.2 Make sure that every check of the workspace passes. Verify with `mise run check`. Covers: none" | Tick task 6.2 now that `mise run check` passes. |  |  | unmet-requirement |
| R-28 | verify | blocker | in-change | I8 names crates/mu-server/src/store/worlds.rs as its Enforced path. The undo list and the error that names each leftover are in crates/mu-server/src/store/rename.rs, and worlds.rs has no rename code. | design.md > Invariants — "I8: A failed step from S1 to S7 leaves the world `<old>` as it was, or the error names each leftover. Enforced: crates/m" | Set the Enforced path of I8 to crates/mu-server/src/store/rename.rs. |  | severity? should-fix 0.63 | wrong-behaviour |
| R-29 | verify | blocker | in-change | I9 names crates/mu-server/src/store/worlds.rs as its Enforced path. The order of steps that puts the journal rename last is in crates/mu-server/src/store/rename.rs. | design.md > Invariants — "I9: The journal rename is the last step that can fail with an undo. Enforced: crates/mu-server/src/store/worlds.rs." | Set the Enforced path of I9 to crates/mu-server/src/store/rename.rs. |  | scope? deviates-design 0.76 | wrong-behaviour |
| R-30 | verify | blocker | in-change | covered row 'A server with no store for passwords' failed its verification run | review > verification-failed — "A server with no store for passwords: crates/mu-server/tests/store.rs: a_refused_rename_changes_nothing (no store case);" | fix the test or the code, then rerun the review |  |  | unmet-requirement |
| R-31 | verify | blocker | in-change | the requirement 'The new file takes the place of the journal only when it is complete' is PARTIAL: The code writes beside the file, checks the new chain and swaps last. The tests do not prove 'The server SHALL write the migrated journal to another path beside the journal file'. The only test of 'A migration that fails on the new file' also passes for an in-place migration, because the transaction rolls back (ver-1). The only test of 'A directory that takes no new file' fails at step 1 and never reaches the write of j.db.new (ver-2). | review > requirement — "The new file takes the place of the journal only when it is complete" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-32 | verify | blocker | in-change | the requirement 'A span for a migration of the journal' is PARTIAL: The code breaks 'The span SHALL NOT carry the path of the file or the text of an event.' Input: a format 1 file at <dir>/j.db with export on. The exported span has a span event whose name is the step 9 notice, and that notice holds <dir>/j.db (ver-1). Both scenarios hold and have tests that fail without their behavior. | review > requirement — "A span for a migration of the journal" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-33 | verify | blocker | in-change | the requirement 'A rename gives the layout entries the new key' is PARTIAL: "Each other line of a file SHALL stay." A layer file `# my layouts\\n[world-layouts]\\n"alpha/bryn" = "wide"\\n`, renamed from alpha/aria to alpha/bryn, loses the comment line and the header line, because move_key removes the emptied table (ver-1). The four scenarios hold, and their tests check them. | review > requirement — "A rename gives the layout entries the new key" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-34 | verify | blocker | in-change | the requirement 'A rename refuses a server that cannot do it' is PARTIAL: The scenario 'A password that the server cannot read' has one test, and that test is masked (ver-1). The fake op fails item get, so owns refuses first and the password read of check 13 never runs. The code holds the sentence, but no test proves that the read refuses before the first write. | review > requirement — "A rename refuses a server that cannot do it" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-19 | should-fix | accepted | The owner accepted the two gaps on 2026-12-15. The author checked both facts in the session: the rusqlite limits of refinery and rusqlite_migration on crates.io and in the library repository, and the history of the pin with git show fbf5ed88. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 684714fe1eb9d7c142cd5681c4698339fa5114a9 | 697eb8c7b155d40bca5c5cc3097ad9fda548f567d2ddc766c2ed12955638756c | 9874add138da | changes-requested | 19 | 0 | 0 | 0 |  |
| 2 | plan | check | 61c20627c4d9d670f44ec4e038ecc64207c0752b | aff5f67de0f22239251c26926a7f35f048a488f98d76f05917f4162084c09975 | 1dd4fb0a101d | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 30d2b0bd379bddce0d22c4a1e6f66c1022c10ef4 | f5fbd47251033880ad8ec33566ea5a2fb4eece87c5118c5726f3295a99603c22 | 1dd4fb0a101d | changes-requested | 15 | 0 | 1 | 17 |  |

## Judge

judge: 22 questions, 0.001 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Each world of the file has a world key | MET | crates/mu-core/src/journal/migrate.rs:54 — "CREATE TABLE worlds ("; crates/mu-core/src/journal/file.rs:1080 — "let known = inner.worlds.get(&event.world).copied();"; crates/mu-core/src/journal/file.rs:522 — "tx.prepare_cached("INSERT INTO worlds (key, name) VALUES (?1, ?2)")?"; crates/mu-core/src/journal/file.rs:962 — "FROM events e LEFT JOIN worlds w ON w.key = e.world_key ORDER BY e.seq"; crates/mu-cli/tests/journal.rs:950 — "assert_ne!(keys[0].0, keys[1].0);"; crates/mu-cli/tests/journal.rs:975 — "key_of_event(&path, i64::try_from(again.seq).unwrap()),"; crates/mu-core/src/journal/file.rs:1927 — "assert_eq!(key_of(&path, 1), key_of(&path, 2));" |  | 3 |
| The journal gives the history of a world a new id | MET | crates/mu-core/src/journal/file.rs:1142 — "if inner.worlds.contains_key(new) {"; crates/mu-core/src/journal/file.rs:1152 — ""UPDATE worlds SET name = ?1 WHERE key = ?2","; crates/mu-core/src/journal.rs:435 — "if inner.events.iter().any(\|event\| event.world == *new) {"; crates/mu-core/src/journal/contract.rs:281 — "let error = rename(&*journal, "alpha/aria", "beta/bryn").unwrap_err();"; crates/mu-core/src/journal/contract.rs:258 — "assert_eq!(texts_of(&*journal, "gamma/gil"), [pair("gamma/gil", "a1")]);"; crates/mu-core/src/journal/file.rs:1911 — "assert_eq!(journal.head().unwrap().last_hash, hash);"; crates/mu-cli/tests/world_rename.rs:866 — "assert_eq!(after[..before.len()], before[..]);" |  | 3 |
| Each event of the file is chained by a hash | MET | crates/mu-core/src/journal/file.rs:37 — "pub const GENESIS_TAG: &[u8] = b"mu-journal-v2";"; crates/mu-core/src/journal/file.rs:258 — "hasher.update(key.to_bytes());"; crates/mu-cli/tests/journal.rs:884 — "let mut genesis = b"mu-journal-v2\\0".to_vec();"; crates/mu-cli/tests/journal.rs:865 — "out.extend(blob("world_key"));"; crates/mu-cli/tests/journal.rs:897 — "assert_eq!(stored, computed, "event {count}");"; docs/src/content/docs/decisions/journal-storage.md:74 — "genesis = SHA3-512("mu-journal-v2" \|\| 0x00 \|\| journal id)" |  | 3 |
| The check of a restart reads the journal file | MET | crates/mu-core/src/journal/file.rs:643 — "State::Missing \| State::Current \| State::Pending { .. } => Ok(()),"; crates/mu-core/src/journal/migrate.rs:152 — "if !header.starts_with(SQLITE_MAGIC) \|\| field(68) != Some(APPLICATION_ID) {"; crates/mu-core/src/journal/migrate.rs:159 — "Some(found) if found > FORMAT => State::TooNew {"; crates/mu-cli/src/journal.rs:169 — "FileJournal::check_header(path).map_err(\|error\| error.to_string())"; crates/mu-cli/tests/journal.rs:1142 — "assert_eq!(fs::read(&path).unwrap(), before);"; crates/mu-cli/tests/journal.rs:1164 — "text.contains(&path.display().to_string()) && text.contains("format 3"),"; crates/mu-core/src/journal/file.rs:2199 — "assert!(FileJournal::check_header(&held).is_ok());" |  | 3 |
| A restore reads a backup of the version 1 | MET | crates/mu-core/src/journal/file.rs:1302 — "Chain::V1 => Mode::V1(Rekey::new("; crates/mu-core/src/journal/migrate.rs:437 — "let old = link_v1(&self.old, event, origin);"; crates/mu-server/src/backup.rs:80 — "0 \| 1 => Ok(Chain::V1),"; crates/mu-cli/tests/journal_backup.rs:429 — "async fn a_restore_of_a_version_1_backup() {"; crates/mu-cli/tests/journal_backup.rs:494 — "assert_eq!((alpha.len(), beta.len()), (2, 3));"; crates/mu-cli/tests/journal_backup.rs:511 — "async fn a_changed_text_in_a_version_1_backup() {" |  | 3 |
| The header of a backup names the journal | MET | crates/mu-server/src/backup.rs:34 — "version: VERSION,"; crates/mu-cli/src/backup_format.rs:93 — "version: u64::from(header.version).max(OLDEST_VERSION),"; crates/mu-cli/tests/journal_backup.rs:271 — "let mut genesis = b"mu-journal-v2\\0".to_vec();"; crates/mu-cli/tests/journal_backup.rs:277 — "assert_eq!(header["last_hash"], lines(&file)[5]["hash"]);" |  | 3 |
| An event line holds each field of the event | MET | crates/mu-server/src/backup.rs:45 — ".and_then(\|key\| worlds.get(&key))"; crates/mu-server/src/backup.rs:174 — "let worlds = Arc::new(head.worlds.clone());"; crates/mu-cli/src/backup_format.rs:137 — "world_key,"; crates/mu-server/src/backup.rs:364 — "assert_eq!(worlds, ["alpha/aria"; 4]);"; crates/mu-cli/tests/journal_backup.rs:857 — "(&serde_json::json!("beta/bryn"), &events[0]["world_key"])"; crates/mu-cli/src/backup_format.rs:307 — "assert_eq!(value["time_ns"], "1765000000123456789");" |  | 3 |
| The repository defines the lines of a backup with a JSON Schema | MET | crates/mu-cli/schemas/journal-backup-v2.schema.json:66 — ""world_key","; crates/mu-cli/schemas/journal-backup-v2.schema.json:41 — ""version": { "const": 2 },"; crates/mu-cli/tests/journal_backup.rs:287 — ""crates/mu-cli/schemas/journal-backup-v2.schema.json","; crates/mu-cli/src/backup_format.rs:449 — "assert!(schema.is_valid(&value), "{line}");" |  | 3 |
| A restored journal keeps the identity of the backup | MET | crates/mu-core/src/journal/file.rs:1316 — "let started = make_new(&new, head.journal_id, head.created_ms).and_then(\|conn\| {"; crates/mu-core/src/journal/file.rs:1470 — "let computed = link(hash, event, key, origin);"; crates/mu-core/src/journal/file.rs:1495 — "Inner::insert(&self.conn, event, key, fresh, origin, &hash).map_err(self.sqlite())?;"; crates/mu-cli/tests/journal_backup.rs:415 — "assert_eq!((new["seq"].as_u64(), &new["world_key"]), (Some(6), &key));"; crates/mu-cli/tests/journal_backup.rs:363 — "assert_eq!(without_mu(&again), without_mu(&file));" |  | 3 |
| A restore refuses a backup that does not check | MET | crates/mu-core/src/journal/file.rs:1476 — "return Err(bad(format!("the world {} has two keys", event.world)));"; crates/mu-cli/src/backup_format.rs:230 — ""the line has no world_key, which each line of the version 2 holds".to_owned(),"; crates/mu-cli/src/backup_format.rs:186 — "Some(version @ OLDEST_VERSION..=VERSION) => version,"; crates/mu-cli/tests/journal_backup.rs:581 — "async fn a_key_with_two_world_ids_is_refused() {"; crates/mu-cli/tests/journal_backup.rs:572 — "async fn a_version_2_line_without_a_world_key_is_refused() {"; crates/mu-cli/tests/journal_backup.rs:518 — "async fn a_version_1_line_with_a_world_key_is_refused() {" |  | 3 |
| The server moves an older journal file to the current format | MET | crates/mu-core/src/journal/file.rs:610 — "migrate::run(path, &lock)?;"; crates/mu-core/src/journal/migrate.rs:379 — "file::insert_event(&mut insert, &event, rekeyed.key, origin, &rekeyed.hash)?;"; crates/mu-cli/tests/journal_migration.rs:242 — "assert_eq!(hello(&server).await.journal_id, id);"; crates/mu-cli/tests/journal_migration.rs:286 — "assert_eq!((sixth.seq, sixth.world.as_str()), (6, WORLD));"; crates/mu-cli/tests/journal_migration.rs:301 — "assert_eq!((hello.journal_id, hello.last_seq), (id, 0));" |  | 3 |
| A migration checks the old chain first | MET | crates/mu-core/src/journal/migrate.rs:238 — "old.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true)"; crates/mu-core/src/journal/migrate.rs:240 — "let before = file::walk(&old, path, Chain::V1)?;"; crates/mu-cli/tests/journal_migration.rs:317 — "text.contains(&path.display().to_string()) && text.contains("event 3"),"; crates/mu-core/src/journal/migrate.rs:687 — "assert!(matches!(error, OpenError::Chain { seq: 3, .. }), "{error}");" |  | 3 |
| A migration keeps a copy of the old file | MET | crates/mu-core/src/journal/migrate.rs:294 — ".mode(0o600)"; crates/mu-core/src/journal/migrate.rs:300 — "fs::rename(part, &copy).map_err(io(&copy))?;"; crates/mu-cli/tests/journal_migration.rs:345 — "assert_eq!(computed, row.hash, "event {}", row.seq);"; crates/mu-cli/tests/journal_migration.rs:364 — "assert_eq!(fs::read(&copy).unwrap(), before);" |  | 3 |
| A migration never replaces a copy | MET | crates/mu-core/src/journal/migrate.rs:260 — "Ok(_) if same_bytes(path, &copy)? => true,"; crates/mu-core/src/journal/file.rs:157 — ""{} is not a copy of the journal {}: move it away, and start the server again","; crates/mu-cli/tests/journal_migration.rs:376 — "assert_eq!(fs::read_to_string(&copy).unwrap(), "keep");"; crates/mu-cli/tests/journal_migration.rs:391 — "assert_eq!(seqs, [1, 2, 3, 4, 5]);" |  | 3 |
| The new file takes the place of the journal only when it is complete | PARTIAL | crates/mu-core/src/journal/migrate.rs:275 — "let after = file::walk(&conn, new, Chain::V2)?;"; crates/mu-core/src/journal/migrate.rs:302 — "swap_in(new, path)"; crates/mu-cli/tests/journal_migration.rs:418 — ".execute_batch("CREATE TABLE worlds (x INTEGER)")"; crates/mu-cli/tests/journal_migration.rs:445 — "fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o500)).unwrap();" | The code writes beside the file, checks the new chain and swaps last. The tests do not prove 'The server SHALL write the migrated journal to another path beside the journal file'. The only test of 'A migration that fails on the new file' also passes for an in-place migration, because the transaction rolls back (ver-1). The only test of 'A directory that takes no new file' fails at step 1 and never reaches the write of j.db.new (ver-2). | 3 |
| The server reports a migration | MET | crates/mu-core/src/journal/migrate.rs:210 — ""the journal {} moved from format {from} to format {to}, and the copy of the old file is {}","; crates/mu-cli/tests/journal_migration.rs:474 — "assert_eq!(lines.len(), 1, "{lines:?}");"; crates/mu-cli/tests/journal_migration.rs:498 — "assert_eq!(lines, Vec::<String>::new());" |  | 3 |
| A journal file of a later format stops the start | MET | crates/mu-core/src/journal/file.rs:97 — "#[error("{} has the journal format {found}, and this build reads format {FORMAT}", path.display())]"; crates/mu-core/src/journal/file.rs:746 — "conn.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true)"; crates/mu-core/src/journal/migrate.rs:159 — "Some(found) if found > FORMAT => State::TooNew {"; crates/mu-cli/tests/journal_migration.rs:517 — "&& text.contains("format 3")" |  | 3 |
| A span for a migration of the journal | PARTIAL | crates/mu-core/src/journal/migrate.rs:192 — "let span = tracing::info_span!("; crates/mu-core/src/journal/migrate.rs:203 — "span.record("otel.status_code", "ERROR");"; crates/mu-cli/tests/telemetry.rs:886 — "(Some("1"), Some("2"))"; crates/mu-cli/tests/telemetry.rs:926 — "assert_eq!(spans_named(&collector, "journal.migration").len(), 0);" | The code breaks 'The span SHALL NOT carry the path of the file or the text of an event.' Input: a format 1 file at <dir>/j.db with export on. The exported span has a span event whose name is the step 9 notice, and that notice holds <dir>/j.db (ver-1). Both scenarios hold and have tests that fail without their behavior. | 3 |
| mu world rename gives a world a new id | MET | crates/mu-server/src/store/rename.rs:194 — "let failures = rename.finish(&root, &mut applied, &plan, old_item).await;"; crates/mu-cli/src/world.rs:350 — "let _ = writeln!(lines, "{old}: renamed to {}", filter(&change.world, &STORE));"; crates/mu-cli/tests/world_rename.rs:170 — "assert_eq!(stdout(&output), "alpha/aria: renamed to alpha/bryn\\n");"; crates/mu-cli/tests/world_rename.rs:192 — "assert_eq!(game.connects(), 2);" |  | 3 |
| A rename moves the scripts of the character | MET | crates/mu-server/src/store/rename.rs:417 — "fs::rename(&from, &to).map_err(\|error\| format!("{shown}: {error}"))"; crates/mu-cli/tests/world_rename.rs:596 — "("-- of aria\\n".to_owned(), false, true)" |  | 3 |
| A rename into a new game copies the game | MET | crates/mu-server/src/store/rename.rs:706 — "let new_game = other_game && snapshot.get(&game_path(new)).is_none();"; crates/mu-server/src/store/rename.rs:397 — "copy_dir(&from, &to).map_err(\|error\| format!("{shown}: {error}"))"; crates/mu-cli/tests/world_rename.rs:610 — ""games/beta.toml\\nalpha/aria: renamed to beta/bryn\\n""; crates/mu-cli/tests/world_rename.rs:638 — "(BASE_GAME.to_owned(), true)" |  | 3 |
| A rename into a game that exists keeps the connection | MET | crates/mu-server/src/store/rename.rs:784 — "if new.tls.enabled != old.tls.enabled {"; crates/mu-server/src/store/rename.rs:868 — "if places.joins_game {"; crates/mu-cli/tests/world_rename.rs:684 — "kept_out(&into_game(beta).await, "port");"; crates/mu-cli/tests/world_rename.rs:672 — "assert_eq!(read(dir.path(), "games/beta.toml"), beta);" |  | 3 |
| A rename moves the item that the server made | MET | crates/mu-server/src/store/rename.rs:375 — "let reference = self.store_item(plan, &item).await?;"; crates/mu-server/src/store/rename.rs:583 — "if let Some(reference) = old_item"; crates/mu-cli/tests/world_rename.rs:908 — "logs_in_with(&mut session, "beta/bryn").await;"; crates/mu-cli/tests/world_rename.rs:936 — "matches!((create, delete), (Some(create), Some(delete)) if create < delete)," |  | 3 |
| A rename keeps a reference that the server did not make | MET | crates/mu-server/src/store/rename.rs:324 — "return Ok(None);"; crates/mu-cli/tests/world_rename.rs:955 — "assert_eq!(read(dir.path(), "characters/alpha/bryn.toml"), character);"; crates/mu-cli/tests/world_rename.rs:964 — "assert_eq!(read(dir.path(), "characters/alpha/bryn.toml"), character);" |  | 3 |
| A rename gives the layout entries the new key | PARTIAL | crates/mu-server/src/store/rename.rs:805 — "write::move_key(text, WORLD_LAYOUTS, old.as_str(), new.as_str()).map_err(refused)?;"; crates/mu-server/src/write.rs:201 — "file.remove(table);"; crates/mu-cli/tests/world_rename.rs:1057 — "assert_eq!(global, "[world-layouts]\\n\\"alpha/bryn\\" = \\"bare\\"\\n");" | "Each other line of a file SHALL stay." A layer file `# my layouts\\n[world-layouts]\\n"alpha/bryn" = "wide"\\n`, renamed from alpha/aria to alpha/bryn, loses the comment line and the header line, because move_key removes the emptied table (ver-1). The four scenarios hold, and their tests check them. | 3 |
| A rename keeps the history of the world | MET | crates/mu-core/src/journal/file.rs:1152 — ""UPDATE worlds SET name = ?1 WHERE key = ?2","; crates/mu-core/src/journal.rs:439 — "event.world = new.clone();"; crates/mu-cli/tests/world_rename.rs:772 — "assert_eq!(moved, [("beta/bryn", before.seq, before.id.as_str())]);"; crates/mu-cli/tests/world_rename.rs:800 — "(vec!["after"], vec!["before"])" |  | 3 |
| A rename refuses a world that is not disconnected | MET | crates/mu-server/src/store/rename.rs:254 — "if leaves && up(old) {"; crates/mu-server/src/store/rename.rs:136 — ""{old}: the world is not disconnected: disconnect it first""; crates/mu-cli/tests/world_rename.rs:280 — "exits_naming(&output, 1, &["alpha/aria", "disconnect"]);"; crates/mu-cli/tests/world_rename.rs:271 — "(true, false, WorldState::WORLD_STATE_CONNECTED.into(), 1)" |  | 3 |
| A rename refuses a world that it cannot move | MET | crates/mu-server/src/store/rename.rs:661 — "Ok(found) if found.file_type().is_symlink() => Err(WriteError::Refused(format!("; crates/mu-server/src/store/rename.rs:257 — "if self.store.fake_worlds.contains(old) {"; crates/mu-cli/tests/world_rename.rs:394 — "exits_naming(&output, 1, &["scripts/games/alpha", "symbolic link"]);"; crates/mu-cli/tests/world_rename.rs:346 — "exits_naming(&output, 1, &["characters/alpha/aria.toml", "symbolic link"]);" |  | 3 |
| A rename refuses an id that it cannot take | MET | crates/mu-server/src/store/rename.rs:839 — "if there(&character)? \|\| snapshot.get(&character).is_some() {"; crates/mu-server/src/store/rename.rs:725 — "free(root, &scripts.to)?;"; crates/mu-server/src/service.rs:1119 — "ConnectError::invalid_argument(format!("{}: {error}", shown(text)))"; crates/mu-cli/tests/world_rename.rs:429 — "exits_naming(&output, 1, &["characters/alpha/bryn.toml"]);"; crates/mu-cli/tests/world_rename.rs:254 — "assert!(error.message.starts_with("\\"Alpha/Bryn\\": "), "{error}");" |  | 3 |
| A rename refuses an id that the journal knows | MET | crates/mu-server/src/store/rename.rs:290 — "blocking(move \|\| match journal.read_world(&new, Seq(1), 1) {"; crates/mu-cli/tests/world_rename.rs:825 — "exits_naming(&output, 1, &["alpha/bryn", "history"]);" |  | 3 |
| A rename refuses a server that cannot do it | PARTIAL | crates/mu-server/src/service.rs:1126 — "return Err(convert::status(&PortalError::WaitsForRestore));"; crates/mu-server/src/store/rename.rs:327 — "return Err(WriteError::Refused("; crates/mu-cli/tests/world_rename.rs:456 — "exits_naming(&output, 1, &["waits for a restore"]);"; crates/mu-server/tests/host.rs:780 — "assert_eq!(error.code, connectrpc::ErrorCode::FailedPrecondition);" | The scenario 'A password that the server cannot read' has one test, and that test is masked (ver-1). The fake op fails item get, so owns refuses first and the password read of check 13 never runs. The code holds the sentence, but no test proves that the read refuses before the first write. | 3 |
| A failed step undoes the steps before it | MET | crates/mu-server/src/store/rename.rs:184 — "let left = rename.undo(&root, undo).await;"; crates/mu-server/src/store/rename.rs:470 — "for step in undo.into_iter().rev() {"; crates/mu-cli/tests/world_rename.rs:1100 — "exits_naming(&output, 1, &["clients/global.toml"]);"; crates/mu-server/tests/store.rs:1683 — "assert_eq!(tree(dir.path()), before);"; crates/mu-cli/tests/world_rename.rs:1141 — "&["clients/global.toml", "op://MUSH/new456/password"]," |  | 3 |
| A rename that the server cannot finish exits with status 1 | MET | crates/mu-server/src/store/rename.rs:584 — "&& let Err(error) = self.secrets.delete(&reference, old).await"; crates/mu-cli/src/world.rs:352 — "finished(crate::print("world", &lines), &reply.failures)"; crates/mu-cli/tests/world_rename.rs:978 — "exits_naming(&output, 1, &["op://MUSH/abc123/password"]);"; crates/mu-cli/tests/world_rename.rs:980 — "assert_eq!(ids(&server).await, ["alpha/bryn"]);" |  | 3 |
| A rename applies only its own world | MET | crates/mu-server/src/store/rename.rs:580 — ".apply_added(applied, self.portal, self.recipe, new, kept)"; crates/mu-server/src/store/worlds.rs:405 — "let Some(world) = load.worlds().iter().find(\|world\| world.id == *id) else {"; crates/mu-cli/tests/world_rename.rs:1157 — "assert_eq!(ids(&server).await, ["alpha/bryn"]);"; crates/mu-cli/tests/world_rename.rs:1159 — "assert_eq!(ids(&server).await, ["alpha/bryn", "gamma/gil"]);" |  | 3 |
| The rename verb follows the rules of the world verbs | MET | crates/mu-cli/src/world.rs:339 — "let reply = store_reached(bootstrap, async \|client\| {"; crates/mu-cli/src/world.rs:99 — "new: WorldId,"; crates/mu-cli/tests/world_rename.rs:203 — "exits_naming(&output, 1, &[socket_dir.to_str().unwrap(), "755"]);"; crates/mu-cli/tests/world_rename.rs:235 — "assert_eq!(listed, ["alpha/bryn"]);"; crates/mu-cli/tests/world_rename.rs:241 — "exits_naming(&output, 2, &["Alpha/Bryn"]);" |  | 3 |
| An attached client follows a rename | MET | crates/mu-server/src/store/rename.rs:344 — "let done = WorldEdit::Remove(self.old.clone())"; crates/mu-tui/src/update.rs:2157 — "list_again(model).into_iter().collect()"; crates/mu-cli/tests/client.rs:4975 — "top.contains("alpha/ann") && top.contains("beta/bryn") && !top.contains("alpha/aria")" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The keys of two worlds | crates/mu-cli/tests/journal.rs: the_keys_of_two_worlds | covered | pass | 3 |
| A key outlives a restart | crates/mu-cli/tests/journal.rs: a_key_outlives_a_restart | covered | pass | 3 |
| A read under the new id | crates/mu-core/src/journal/contract.rs: a_read_under_the_new_id (MemoryJournal and FileJournal through journal_contract!) | covered | pass | 3 |
| The old id starts again | crates/mu-core/src/journal/contract.rs: the_old_id_starts_again (both journals) | covered | pass | 3 |
| An id with events is refused | crates/mu-core/src/journal/contract.rs: an_id_with_events_is_refused (both journals) | covered | pass | 3 |
| An id with events is refused for a world with no event | crates/mu-core/src/journal/contract.rs: a_world_with_no_event_into_an_id_with_events_is_refused (both journals) | covered | pass | 3 |
| An append under the new id | crates/mu-core/src/journal/contract.rs: an_append_under_the_new_id_after_a_rename (both journals) | covered | pass | 3 |
| A world with no event | crates/mu-core/src/journal/contract.rs: a_world_with_no_event_renames (both journals) | covered | pass | 3 |
| A rename outlives a reopen | crates/mu-core/src/journal/file.rs: a_rename_outlives_a_reopen | covered | pass | 3 |
| A rename changes no hash | crates/mu-cli/tests/world_rename.rs: a_rename_changes_no_hash | covered | pass | 3 |
| A test recomputes the chain | crates/mu-cli/tests/journal.rs: a_test_recomputes_the_chain | covered | pass | 3 |
| A file that is not a journal fails the check | crates/mu-cli/tests/journal.rs: the_check_of_a_restart_reads_the_file | covered | pass | 3 |
| A missing directory passes the check | crates/mu-cli/tests/journal.rs: a_missing_directory_passes_the_check | covered | pass | 3 |
| An older format passes the check | crates/mu-cli/tests/journal.rs: an_older_format_passes_the_check | covered | pass | 3 |
| A later format fails the check | crates/mu-cli/tests/journal.rs: a_later_format_fails_the_check | covered | pass | 3 |
| A restore of a version 1 backup | crates/mu-cli/tests/journal_backup.rs: a_restore_of_a_version_1_backup | covered | pass | 3 |
| A backup of the restored journal has the version 2 | crates/mu-cli/tests/journal_backup.rs: a_backup_of_the_restored_journal_has_the_version_2 | covered | pass | 3 |
| A changed text in a version 1 backup | crates/mu-cli/tests/journal_backup.rs: a_changed_text_in_a_version_1_backup | covered | pass | 3 |
| The header of a backup | crates/mu-cli/tests/journal_backup.rs: the_header_names_the_journal | covered | pass | 3 |
| The time of an event | crates/mu-cli/src/backup_format.rs: the_time_is_a_string | covered | pass | 3 |
| A rename during a backup | crates/mu-server/src/backup.rs: a_rename_between_two_pages_keeps_the_first_name | covered | pass | 3 |
| The world of an event after a rename | crates/mu-cli/tests/journal_backup.rs: the_world_of_an_event_after_a_rename | covered | pass | 3 |
| A backup matches its schema | crates/mu-cli/tests/journal_backup.rs: a_backup_matches_its_schema; crates/mu-cli/src/backup_format.rs: each_kind_and_source_matches_the_schema | covered | pass | 3 |
| The journal goes on after a restore | crates/mu-cli/tests/journal_backup.rs: the_journal_goes_on_after_a_restore | covered | pass | 3 |
| A restored world keeps its key | crates/mu-cli/tests/journal_backup.rs: a_restored_world_keeps_its_key | covered | pass | 3 |
| A changed text | crates/mu-cli/tests/journal_backup.rs: a_changed_text_names_its_line | covered | pass | 3 |
| A backup that ends early | crates/mu-cli/tests/journal_backup.rs: a_backup_that_ends_early_fails | covered | pass | 3 |
| A later version | crates/mu-cli/tests/journal_backup.rs: a_later_version_names_line_1 | covered | pass | 3 |
| A line that is not JSON | crates/mu-cli/tests/journal_backup.rs: a_line_that_is_not_json_names_its_line | covered | pass | 3 |
| A version 2 line with no world key | crates/mu-cli/tests/journal_backup.rs: a_version_2_line_without_a_world_key_is_refused | covered | pass | 3 |
| A version 1 line with a world key | crates/mu-cli/tests/journal_backup.rs: a_version_1_line_with_a_world_key_is_refused | covered | pass | 3 |
| A key with two world ids | crates/mu-cli/tests/journal_backup.rs: a_key_with_two_world_ids_is_refused | covered | pass | 3 |
| A journal of the format 1 | crates/mu-cli/tests/journal_migration.rs: a_journal_of_the_format_1_opens | covered | pass | 3 |
| The journal goes on after a migration | crates/mu-cli/tests/journal_migration.rs: the_journal_goes_on_after_a_migration | covered | pass | 3 |
| An empty journal of the format 1 | crates/mu-cli/tests/journal_migration.rs: an_empty_journal_of_the_format_1_opens | covered | pass | 3 |
| A changed event in a format 1 file | crates/mu-cli/tests/journal_migration.rs: a_changed_event_stops_the_migration; crates/mu-core/src/journal/migrate.rs: a_migration_of_a_changed_event_writes_nothing | covered | pass | 3 |
| The copy of a migration | crates/mu-cli/tests/journal_migration.rs: the_copy_of_a_migration | covered | pass | 3 |
| The copy outlives a restart | crates/mu-cli/tests/journal_migration.rs: the_copy_outlives_a_restart | covered | pass | 3 |
| A copy of another journal | crates/mu-cli/tests/journal_migration.rs: a_copy_of_another_journal_stops_the_start | covered | pass | 3 |
| An equal copy of an earlier try | crates/mu-cli/tests/journal_migration.rs: an_equal_copy_of_an_earlier_try | covered | pass | 3 |
| A file of an earlier try | crates/mu-cli/tests/journal_migration.rs: a_file_of_an_earlier_try_is_removed | covered | pass | 3 |
| A migration that fails on the new file | crates/mu-cli/tests/journal_migration.rs: a_migration_that_fails_on_the_new_file_keeps_the_old_file | partial | pass | 3 |
| A directory that takes no new file | crates/mu-cli/tests/journal_migration.rs: a_directory_that_takes_no_new_file | partial | pass | 3 |
| The line of a migration | crates/mu-cli/tests/journal_migration.rs: the_line_of_a_migration | covered | pass | 3 |
| No line for a current file | crates/mu-cli/tests/journal_migration.rs: no_line_for_a_current_file | covered | pass | 3 |
| A journal of the format 3 | crates/mu-cli/tests/journal_migration.rs: a_journal_of_a_later_format_stops_the_start | covered | pass | 3 |
| The span of a migration | crates/mu-cli/tests/telemetry.rs: span_of_a_migration | covered | pass | 3 |
| No span for a current file | crates/mu-cli/tests/telemetry.rs: no_migration_span_for_a_current_file | covered | pass | 3 |
| Rename the character part | crates/mu-cli/tests/world_rename.rs: rename_the_character_part | covered | pass | 3 |
| A renamed world with autoconnect connects | crates/mu-cli/tests/world_rename.rs: a_renamed_world_with_autoconnect_connects | covered | pass | 3 |
| Rename a world with scripts | crates/mu-cli/tests/world_rename.rs: rename_a_world_with_scripts | covered | pass | 3 |
| Rename into a new game | crates/mu-cli/tests/world_rename.rs: rename_into_a_new_game | covered | pass | 3 |
| The old game stays | crates/mu-cli/tests/world_rename.rs: the_old_game_stays | covered | pass | 3 |
| A game with the same host | crates/mu-cli/tests/world_rename.rs: a_game_with_the_same_host | covered | pass | 3 |
| A game with another host | crates/mu-cli/tests/world_rename.rs: a_game_with_another_host_is_refused | covered | pass | 3 |
| A game with another port | crates/mu-cli/tests/world_rename.rs: a_game_with_another_port_is_refused | covered | pass | 3 |
| A game with another TLS value | crates/mu-cli/tests/world_rename.rs: a_game_with_another_tls_is_refused | covered | pass | 3 |
| A Keychain item moves | crates/mu-cli/tests/world_rename.rs: a_keychain_item_moves | covered | pass | 3 |
| A 1Password item moves | crates/mu-cli/tests/world_rename.rs: a_onepassword_item_moves | covered | pass | 3 |
| An env reference | crates/mu-cli/tests/world_rename.rs: an_env_reference_stays | covered | pass | 3 |
| A Keychain item of the user | crates/mu-cli/tests/world_rename.rs: a_keychain_item_of_the_user_stays | covered | pass | 3 |
| A world entry gets the new key | crates/mu-cli/tests/world_rename.rs: a_world_entry_gets_the_new_key | covered | pass | 3 |
| An entry of each layer | crates/mu-cli/tests/world_rename.rs: an_entry_of_each_layer_moves | covered | pass | 3 |
| An old entry of the new id | crates/mu-cli/tests/world_rename.rs: an_old_entry_of_the_new_id_is_replaced | covered | pass | 3 |
| A layer file that is not TOML | crates/mu-cli/tests/world_rename.rs: a_layer_file_that_is_not_toml_is_refused | covered | pass | 3 |
| The history follows the new id | crates/mu-cli/tests/world_rename.rs: the_history_follows_the_new_id | covered | pass | 3 |
| The history outlives a restart | crates/mu-cli/tests/world_rename.rs: the_history_outlives_a_restart | covered | pass | 3 |
| A new world with the old id starts with no history | crates/mu-cli/tests/world_rename.rs: a_new_world_with_the_old_id_has_no_history | covered | pass | 3 |
| A memory journal keeps the history | crates/mu-cli/tests/world_rename.rs: a_memory_journal_keeps_the_history | covered | pass | 3 |
| A connected world | crates/mu-cli/tests/world_rename.rs: a_connected_world_is_refused | covered | pass | 3 |
| A world that waits for its disconnect | crates/mu-cli/tests/world_rename.rs: a_world_that_waits_for_its_disconnect_is_refused | covered | pass | 3 |
| A world that reconnects | crates/mu-cli/tests/world_rename.rs: a_world_that_reconnects_is_refused | covered | pass | 3 |
| An unknown world | crates/mu-cli/tests/world_rename.rs: an_unknown_world_is_refused | covered | pass | 3 |
| A fake world | crates/mu-cli/tests/world_rename.rs: a_fake_world_is_refused | covered | pass | 3 |
| A linked character file | crates/mu-cli/tests/world_rename.rs: a_linked_character_file_is_refused | covered | pass | 3 |
| A linked game file | crates/mu-cli/tests/world_rename.rs: a_linked_game_file_is_refused | covered | pass | 3 |
| A linked scripts directory of the game | crates/mu-cli/tests/world_rename.rs: a_linked_game_scripts_directory_is_refused | covered | pass | 3 |
| A linked scripts directory | crates/mu-cli/tests/world_rename.rs: a_linked_scripts_directory_is_refused | covered | pass | 3 |
| The same id | crates/mu-cli/tests/world_rename.rs: the_same_id_is_refused; crates/mu-server/tests/store.rs: a_refused_rename_changes_nothing | covered | pass | 3 |
| A world that exists | crates/mu-cli/tests/world_rename.rs: a_world_that_exists_is_refused | covered | pass | 3 |
| A file that waits for a reload | crates/mu-cli/tests/world_rename.rs: a_file_that_waits_for_a_reload_is_refused | covered | pass | 3 |
| Scripts at the new path | crates/mu-cli/tests/world_rename.rs: scripts_at_the_new_path_are_refused | covered | pass | 3 |
| The API refuses a bad id | crates/mu-cli/tests/world_rename.rs: the_api_refuses_a_bad_id | covered | pass | 3 |
| The history of a removed world | crates/mu-cli/tests/world_rename.rs: the_history_of_a_removed_world_is_refused | covered | pass | 3 |
| A server that waits for a restore | crates/mu-cli/tests/world_rename.rs: a_server_that_waits_for_a_restore_refuses; crates/mu-server/tests/host.rs: a_rename_during_the_wait_is_failed_precondition | covered | pass | 3 |
| A server with no store for passwords | crates/mu-server/tests/store.rs: a_refused_rename_changes_nothing (no store case); crates/mu-cli/tests/world_rename.rs: a_server_with_no_store_refuses_a_made_item | covered | fail | 3 |
| A password that the server cannot read | crates/mu-cli/tests/world_rename.rs: a_password_that_the_server_cannot_read_is_refused | partial | pass | 3 |
| A layer file that the server cannot write | crates/mu-cli/tests/world_rename.rs: a_failed_layer_write_undoes_the_rename | covered | pass | 3 |
| A journal that refuses the rename | crates/mu-server/tests/store.rs: a_journal_that_refuses_the_rename_undoes_the_files | covered | pass | 3 |
| An undo that fails | crates/mu-cli/tests/world_rename.rs: an_undo_that_fails_names_the_leftovers | covered | pass | 3 |
| An old item that the server cannot delete | crates/mu-cli/tests/world_rename.rs: an_old_item_that_stays_is_a_notice | covered | pass | 3 |
| Another new file waits for the reload | crates/mu-cli/tests/world_rename.rs: another_new_file_waits_for_the_reload | covered | pass | 3 |
| An open socket directory | crates/mu-cli/tests/world_rename.rs: an_open_socket_directory_is_refused | covered | pass | 3 |
| No server listens | crates/mu-cli/tests/world_rename.rs: no_server_listens | covered | pass | 3 |
| A bad id on the command line | crates/mu-cli/tests/world_rename.rs: a_bad_id_is_a_usage_error | covered | pass | 3 |
| A client sees the new id | crates/mu-cli/tests/client.rs: a_client_sees_the_new_id | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked`
- exit 0: `cargo doc -p rusqlite_migration --no-deps --locked`
- exit 0: `cargo doc -p rusqlite --no-deps --locked`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(journal)'`
- exit 0: `gh issue list --search "rusqlite pin in:title" --json number,title,labels`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=the_keys_of_two_worlds) | test(=a_key_outlives_a_restart) | test(=a_test_recomputes_the_chain)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(new_id) | test(old_id) | test(with_events) | test(no_event) | test(reopen) | test(renamed_world)'`
- exit 0: `mise run lint`
- exit 0: `sqlite3 crates/mu-cli/tests/fixtures/journal-format-1.db "PRAGMA user_version; SELECT count(*) FROM events"`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(migrat) | test(anchor_above_zero)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(format_1) | test(goes_on) | test(changed_event) | test(earlier_try_is_removed) | test(no_new_file) | test(fails_on_the_new_file)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(copy) | test(line)'`
- exit 0: `cargo nextest run -p mu-cli -p mu-core --locked -E 'test(later_format) | test(older_format) | test(=the_check_of_a_restart_reads_the_file) | test(=a_missing_directory_passes_the_check) | test(another_format) | test(check_header)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(migration)'`
- exit 0: `cargo nextest run -p mu-cli -p mu-server --locked -E 'test(=the_header_names_the_journal) | test(=a_backup_matches_its_schema) | test(time) | test(later_version) | test(version_1_header) | test(between_two_pages)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(version_1) | test(version_2)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(character_part) | test(autoconnect) | test(socket_directory) | test(no_server) | test(bad_id)'`
- exit 0: `cargo nextest run -p mu-cli -p mu-server --locked -E 'test(refuse) | test(failed_precondition)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(scripts) | test(game)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(history) | test(=a_rename_changes_no_hash) | test(=the_world_of_an_event_after_a_rename)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(item) | test(env_reference)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(entry) | test(layer_file)'`
- exit 0: `cargo nextest run -p mu-cli -p mu-server --locked -E 'test(undo) | test(another_new_file)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_client_sees_the_new_id)'`
- exit 0: `mise run lint:changes`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=the_keys_of_two_worlds)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_key_outlives_a_restart)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)a_read_under_the_new_id$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)the_old_id_starts_again$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)an_id_with_events_is_refused$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)a_world_with_no_event_into_an_id_with_events_is_refused$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)an_append_under_the_new_id_after_a_rename$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)a_world_with_no_event_renames$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)a_rename_outlives_a_reopen$/)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_rename_changes_no_hash)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_test_recomputes_the_chain)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=the_check_of_a_restart_reads_the_file)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_missing_directory_passes_the_check)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=an_older_format_passes_the_check)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_later_format_fails_the_check)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_restore_of_a_version_1_backup)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_backup_of_the_restored_journal_has_the_version_2)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_changed_text_in_a_version_1_backup)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=the_header_names_the_journal)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)the_time_is_a_string$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_rename_between_two_pages_keeps_the_first_name$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=the_world_of_an_event_after_a_rename)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_backup_matches_its_schema)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)each_kind_and_source_matches_the_schema$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=the_journal_goes_on_after_a_restore)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_restored_world_keeps_its_key)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_changed_text_names_its_line)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_backup_that_ends_early_fails)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_later_version_names_line_1)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_line_that_is_not_json_names_its_line)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_version_2_line_without_a_world_key_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_version_1_line_with_a_world_key_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_key_with_two_world_ids_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_journal_of_the_format_1_opens)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_journal_goes_on_after_a_migration)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=an_empty_journal_of_the_format_1_opens)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_changed_event_stops_the_migration)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)a_migration_of_a_changed_event_writes_nothing$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_copy_of_a_migration)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_copy_outlives_a_restart)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_copy_of_another_journal_stops_the_start)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=an_equal_copy_of_an_earlier_try)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_file_of_an_earlier_try_is_removed)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_migration_that_fails_on_the_new_file_keeps_the_old_file)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_directory_that_takes_no_new_file)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_line_of_a_migration)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=no_line_for_a_current_file)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_journal_of_a_later_format_stops_the_start)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=span_of_a_migration)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=no_migration_span_for_a_current_file)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=rename_the_character_part)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_renamed_world_with_autoconnect_connects)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=rename_a_world_with_scripts)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=rename_into_a_new_game)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=the_old_game_stays)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_game_with_the_same_host)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_game_with_another_host_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_game_with_another_port_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_game_with_another_tls_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_keychain_item_moves)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_onepassword_item_moves)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=an_env_reference_stays)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_keychain_item_of_the_user_stays)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_world_entry_gets_the_new_key)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=an_entry_of_each_layer_moves)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=an_old_entry_of_the_new_id_is_replaced)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_layer_file_that_is_not_toml_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=the_history_follows_the_new_id)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=the_history_outlives_a_restart)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_new_world_with_the_old_id_has_no_history)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_memory_journal_keeps_the_history)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_connected_world_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_world_that_waits_for_its_disconnect_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_world_that_reconnects_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=an_unknown_world_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_fake_world_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_linked_character_file_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_linked_game_file_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_linked_game_scripts_directory_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_linked_scripts_directory_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=the_same_id_is_refused)'`
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_refused_rename_changes_nothing)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_world_that_exists_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_file_that_waits_for_a_reload_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=scripts_at_the_new_path_are_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=the_api_refuses_a_bad_id)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=the_history_of_a_removed_world_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_server_that_waits_for_a_restore_refuses)'`
- exit 0: `cargo nextest run -p mu-server --test host --locked -E 'test(=a_rename_during_the_wait_is_failed_precondition)'`
- exit 4: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_server_with_no_store_refuses_a_made_item)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_password_that_the_server_cannot_read_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_failed_layer_write_undoes_the_rename)'`
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_journal_that_refuses_the_rename_undoes_the_files)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=an_undo_that_fails_names_the_leftovers)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=an_old_item_that_stays_is_a_notice)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=another_new_file_waits_for_the_reload)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=an_open_socket_directory_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=no_server_listens)'`
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_bad_id_is_a_usage_error)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_client_sees_the_new_id)'`

## Dropped

None.

## Lens notes

- verify: I3 names crates/mu-core/src/journal/file.rs as its enforcement. The write paths there keep names unique (rename_world refuses a new id with a row, and append reuses the key of the name map). The UNIQUE constraint that backs this up is in the FORMAT_2 schema of crates/mu-core/src/journal/migrate.rs:56. This is not raised as invariant-elsewhere, because file.rs enforces the rule on each write.
- verify: D6 says that FileJournal updates one row 'in a transaction'. rename_world at crates/mu-core/src/journal/file.rs:1149 runs one UPDATE in autocommit mode, and SQLite makes that a transaction too. No drift is raised.
- verify: At the start of the session, git status showed untracked files crates/mu-cli/tests/fixtures/journal-format-1.db-shm and journal-format-1.db-wal. They probably come from the sqlite3 verification command of task 3.1. The tests copy only the .db file, and runs 11 and 13 passed, but the leftover files should not be committed.
- verify: unlisted-edge: rename_world with old equal to new for a world with no event succeeds with no write in both journals. The store refuses that input first (D9 check 5), so no requirement of this batch gives a wrong result.
- verify: Task 6.1 is open, but its only step is this review, so it gets no finding. Batch 1 may raise the same open task 6.2 as ver-1. It is one task.
- verify: The wait of the_world_of_an_event_after_a_rename (journal_backup.rs:839) reads the status watch, which session.rs:1177 sets before the append of the Disconnected event at :1181. The rename still runs after that append. S1 calls Portal::retire (portal.rs:362), which sends Request::Retire to the session task and awaits the reply. The session task reads that request only after the synchronous down() returns. So there is no unproven-wait finding.
- verify: Two places refuse a version 1 line with a world_key and a version 2 line without one: the reader of the CLI (backup_format.rs:220) and FileRestore::event (file.rs:1455 and :1466). The integration tests reach the CLI check first, and the unit tests of backup_format.rs pin it. No test reaches the server check, and an API caller other than the CLI would hit it. The scenarios hold through the verb.
- verify: No test covers the case of one world id with two keys (file.rs:1475). No scenario of the requirement names it, and the code refuses it and names the world.
- verify: The scenario 'A rename during a backup' names the new id beta/bryn. The unit test renames to gamma/gil instead. The THEN does not depend on the new id.
- verify: Task 6.2 ('Make sure that every check of the workspace passes') is still open in apply.json, but verification run 27 (mise run check) exited 0. This batch raises no open-task finding for it and leaves the completeness check to the batch that owns it.
- verify: unlisted-edge: Take a format 1 file with a non-empty -wal and a <file>.format-1 with other bytes. Step 2 checkpoints the WAL into <file> before step 4 refuses the copy, so <file> gets other bytes but the same content. D4 puts the checkpoint first on purpose, and no event is lost.
- verify: a_file_of_an_earlier_try_is_removed also passes without step 3 of D4: FileJournal::open already calls remove_new at file.rs:596, and fs::copy overwrites .new. The THEN of the scenario still holds, so there is no finding.
- verify: a_changed_event_stops_the_migration would also pass without step 1, because Rekey::next checks the old chain in the hook. The unit test a_migration_of_a_changed_event_writes_nothing pins OpenError::Chain from step 1, and verification run 10 ran it.
- verify: The working tree holds untracked crates/mu-cli/tests/fixtures/journal-format-1.db-shm and -wal, probably from the sqlite3 command of task 3.1. They are not at head, and each test copies only the .db file.
- verify: Waits: start() waits for the serving line, and one task reads stderr in order. The migration line comes before the serving line, so the_line_of_a_migration does not depend on how fast the pipe drains after the exit.
- verify: The attribute helper of crates/mu-cli/tests/telemetry.rs prints an IntValue and a StringValue the same way, so the test does not check the 'as numbers' part of the sentence. The code records i64 values (migrate.rs:194-195), so the sentence holds at head.
- verify: The status `error` of a failed migration holds: migrate.rs:203 records otel.status_code ERROR, which tracing-opentelemetry 0.34.0 maps to Status::error. The extra test span_of_a_migration_that_fails asserts StatusCode::Error, and the verification run 14 passed it.
- verify: The task 3.6 docs row is present at docs/src/content/docs/decisions/telemetry.md:33.
- verify: Batch 4 grades only 'A span for a migration of the journal'. Open tasks 6.1 and 6.2 are left to batch 1. Task 6.1 is the review itself.
- verify: Task 6.1 (the implementation review) and task 6.2 (mise run check) are open. 6.1 is this review. 6.2 is the last check before the merge, and its verification run exited 0. The open-task findings belong to the batch that grades completeness, so this batch raises none.
- verify: a_fake_world_is_refused also passes without the check of fake_worlds at rename.rs:257, because the check of applied at rename.rs:262 gives the same refusal. No configured world can take the id of a fake world (store.rs:1371), so line 257 changes only the text of the error. No finding.
- verify: D8 places Store::rename_world in crates/mu-server/src/store/worlds.rs. The code is in the new module crates/mu-server/src/store/rename.rs. The design records no deviation. Only the file differs, so no finding is raised.
- verify: I8 and I9 also name crates/mu-server/src/store/worlds.rs as their Enforced path, while the undo list and the journal step are in crates/mu-server/src/store/rename.rs. Their requirements belong to another batch.
- verify: I10 has the same fault as ver-3 to ver-5: its Enforced path is crates/mu-server/src/store/worlds.rs, and the rename code is in crates/mu-server/src/store/rename.rs. D8 also places Store::rename_world in worlds.rs. Another batch grades the requirement of I10, so this batch writes no finding for it.
- verify: a_server_with_no_store_refuses_a_made_item is cfg(not(target_os = "macos")) and follows the pattern of world_import.rs. The verification runs ran on macOS, so only the store-level test of that refusal ran there.
- verify: The no-configuration-directory refusal of 'A rename refuses a server that cannot do it' is in engine_checks (rename.rs line 241) and has no scenario. No test calls the rename on a store without a root.
- verify: The wait in a_client_sees_the_new_id is on the top row of the client itself, and the client lists again on ListChanges and on Reset. A rename before the subscription still converges, so the wait proves the state.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: An event line holds each field of the event"],"`world` SHALL be the id that the world has at the start of the backup."] | resolved | resolved in round 3 from fixed e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | No decision makes the world of a backup line the id at the start of the backup. D7 reads the current name with each page, and the backup reads its pages lazily, so a rename during a backup gives one key two names, and the restore of that backup refuses it. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-rename/spec.md","Requirement: A rename refuses a server that cannot do it"],"WHILE the server waits for a restore, a `RenameWorld` call SHALL fail with `failed_precondition`."] | resolved | resolved in round 3 from fixed e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | D9 puts the refusal of a server that waits for a restore in the store, and a store refusal maps to invalid_argument. No decision gives the failed_precondition status that the requirement names. |
| R-3 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"`rusqlite` goes back from 0.44 to 0.43, because `rusqlite_migration` 2.9.0 needs `rusqlite` 0.43. A Renovate rule holds it there."] | resolved | resolved in round 3 from fixed e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  | severity? suggestion 0.63 | The item of What Changes for the rusqlite pin and the Renovate rule has no requirement. D3 and task 1.1 build it, but the intent map has no requirement to name for it. |
| R-4 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Requirement: The journal gives the history of a world a new id"],"IF the journal holds an event under the id `<new>`, THEN the rename SHALL fail and change nothing."] | resolved | resolved in round 3 from fixed e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  | severity? blocker 0.71 | The journal rename of an old id with no event into a new id that holds events has no test. FileJournal updates zero rows of `worlds` there, so UNIQUE never fires and the no-event success path lets the rename through, while MemoryJournal refuses it. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["path","crates/mu-cli/src/backup_format.rs",279] | resolved | resolved in round 3 from fixed e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | The unit test `a_later_version_is_refused` asserts that version 2 is refused. Version 2 becomes the written and read version, and task 4.2 moves only the integration test `a_later_version_names_line_1` to 3. |
| R-6 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/event-journal/spec.md","Requirement: Each world of the file has a world key"],"The key of a world SHALL never change."] | resolved | resolved in round 3 from fixed e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | No test appends under the new id after a rename. If the name map of `Inner` keeps the old name, the next append for <new> makes a second row with the same name and fails on UNIQUE, or forks the key. |
| R-7 | 1 | 3 | blocker | in-change | false-test | ["artifact",["design.md","Invariants"],"I4: A migration changes the journal file only by the last rename, after the new chain passed its check."] | fixed | ce9d170c2c7403249577014fe963f8189fcc2245 | 3 |  | severity? should-fix 0.72 | The I4 test cannot fail for a migration that writes in place. In a directory of mode 0500, step 1 cannot open the WAL-mode file, so the run ends before steps 5 to 8. A probe of a WAL file in a 0500 directory failed with `attempt to write a readonly database`. |
| R-8 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: A migration writes beside the journal file and swaps last"],"Close the old file with a checkpoint, so the file holds each page and no `-wal` file stays."] | resolved | resolved in round 3 from fixed e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | The migration is never tested on a format 1 file with a non-empty `-wal`, which is the state after the old build stopped without a clean close. Step 2 exists for that case, but each fixture of task 3.1 comes from a clean stop, so a lost checkpoint before the copy of step 5 is never exercised. |
| R-9 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-rename/spec.md","Requirement: A rename into a game that exists keeps the connection"],"IF the renamed world gets another host, another port or another TLS value from that game, THEN the rename SHALL fail and change nothing."] | resolved | resolved in round 3 from fixed e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | Check 7 compares the host, the port and the TLS value, but task 5.3 tests only the host. An implementation that compares the host alone passes both planned tests. |
| R-10 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-rename/spec.md","Requirement: A rename refuses a world that it cannot move"],"These paths are the character file, its scripts directory, the game file and the scripts directory of the game."] | resolved | resolved in round 3 from fixed e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | The requirement covers a symbolic link at the game file and at the game scripts directory, but task 5.2 tests the link check only on the character file and on its scripts directory. |
| R-11 | 1 | 3 | should-fix | deviates-design | unmet-requirement | ["artifact",["specs/world-rename/spec.md","Requirement: A rename refuses a world that is not disconnected"],"A world that waits for its disconnect after a remove SHALL get the same refusal."] | resolved | resolved in round 3 from fixed e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  | scope? in-change 0.92 | A world that waits for its disconnect after a remove is not in `applied`, so check 2 refuses it first. Its error then lacks the 'disconnect first' text that the requirement asks for, and no test covers this case. |
| R-12 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/journal-backup/spec.md","Requirement: A restore refuses a backup that does not check"],"A line does not have the fields of its format."] | resolved | resolved in round 3 from fixed e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | No test checks that an event line has exactly the fields of its header's version. read_event takes no version, so a single struct with an optional world_key would accept a v2 line with no key or a v1 line with one. |
| R-13 | 1 | 3 | should-fix | in-change | false-test | ["path","crates/mu-core/src/journal/file.rs",1503] | resolved | resolved in round 3 from fixed e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | Two unit tests use user_version 2 as 'another format': `another_format_is_refused` and the check_header test. Format 2 is the current format after this change, so both test a value inside the range, and no task moves them to format 3. |
| R-14 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D3: The migration runs through rusqlite_migration, and rusqlite goes back to 0.43"],"The hook gives each distinct world name a new key and writes each row with the hash of D2."] | resolved | resolved in round 3 from fixed e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | The M2 hook and the v1 restore both re-key each world name and recompute each hash with D2; the design plans two separate implementations. |
| R-15 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D13: The API and the verb"],"`world` with the new value `renamed` of `WorldChange`"] | resolved | resolved in round 3 from fixed e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | D13 and task 5.1 add the value `renamed` to `WorldChange`, but in the proto `WorldChange` is a message with one `world` field. The values are in `WorldChangeKind`. The plan does not say where the CLI gets `<new>` for its line. |
| R-16 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"A full disk gives an error with the path. The old file stays, and the guide states the need."] | resolved | resolved in round 3 from fixed e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  | severity? should-fix 0.84 | The mitigation of the disk-space risk says the guide states the need, but no task or part of D15 names the disk space. |
| R-17 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"The guide says that a new backup is due after the migration."] | resolved | resolved in round 3 from fixed e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  | severity? should-fix 0.85 | The mitigation of the risk of old backup hashes says the guide asks for a new backup after the migration, but task 4.4 does not name it. |
| R-18 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D10: The secret item moves by a read, a store and a delete"],"S2 calls `store` with the `ItemInfo` of `<new>`, and S10 calls `delete` for the old reference."] | resolved | resolved in round 3 from fixed e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  | severity? should-fix 0.68 | S2 stores the new item in the store of `[secrets].store`, not in the store of the old item. A server with no store fails at S2, after S1, and undoes. A server whose store is now 1Password moves a Keychain item to 1Password. No check of D9 covers this, and Not covered does not list it. |
| R-19 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["review","lens-status"],"plan-approach partial"] | accepted | ticket: none; reason: The owner accepted the two gaps on 2026-12-15. The author checked both facts in the session: the rusqlite limits of refinery and rusqlite_migration on crates.io and in the library repository, and the history of the pin with git show fbf5ed88. |  |  |  | lens plan-approach reported partial, gaps: 2 |
| R-20 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","6. Review and the checks of the workspace"],"- [ ] 6.2 Make sure that every check of the workspace passes. Verify with `mise run check`. Covers: none"] | fixed | 59ee07bb1ed66d68a53d19d7baae68f25d263f12 | 3 |  | severity? should-fix 0.72 | ver-1.1: Task 6.2 is not done in tasks.md, although its verification command `mise run check` exited 0 in the verification runs. Its step is not this review or the archive, so the exception does not cover it.; ver-2.1: Task 6.2 is not done in tasks.md. Its step is the run of mise run check, not this review. The controller's run of mise run check exited 0, so only the box stays open. |
| R-21 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/telemetry/spec.md","Requirement: A span for a migration of the journal"],"The span SHALL NOT carry the path of the file or the text of an event."] | fixed | 34b891607bb2c95751f8cce6ecb18fc47a167f9d | 3 |  | severity? should-fix 0.72 | The journal.migration span carries the path of the journal file. migrate::run emits the stderr notice of step 9 through tracing::warn! while the span is still entered. The OpenTelemetry layer takes mu_core events and adds each one to the current span as a span event. The message becomes the event name, and that message holds path.display(). So a migration of <dir>/j.db exports a span with an event named 'the journal <dir>/j.db moved from format 1 to format 2, ...'. This also leaves I11 unenforced in migrate.rs. The test checks only span.attributes, not span.events, so it passes. |
| R-22 | 3 | 3 | blocker | in-change | unmet-requirement | ["path","crates/mu-server/src/write.rs",201] | fixed | 07fc1ebcc61137dac3207381a673155762a6c47e | 3 |  | severity? should-fix 0.68 | move_key removes the table [world-layouts] when the rename empties it. The header line goes, and so does each comment line above it, because toml_edit keeps those comments in the decor of the table. Example: a file `# my layouts\\n[world-layouts]\\n"alpha/bryn" = "wide"\\n` renamed from alpha/aria to alpha/bryn becomes an empty text, and the comment line is lost. The requirement says each other line of a file stays. |
| R-23 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/world_rename.rs",192] | fixed | ce9d170c2c7403249577014fe963f8189fcc2245 | 3 |  | severity? should-fix 0.72 | a_renamed_world_with_autoconnect_connects reads game.connects() right after server.up. up waits for the server process to report CONNECTED. The fake game records a connection in its accept task, in the test runtime, which is another component. The test fails with correct code in this order: the server connects and answers ListWorlds with CONNECTED. The test thread then wakes once for both the listener and the reply, the up future runs first and returns, and connects() reads 1 before the accept task pushed the second connection. |
| R-24 | 3 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I7: A rename writes nothing before each check of D9 passed. Enforced: crates/mu-server/src/store/worlds.rs."] | fixed | 59ee07bb1ed66d68a53d19d7baae68f25d263f12 | 3 |  | severity? should-fix 0.78 | ver-5.3: I7 names crates/mu-server/src/store/worlds.rs as its Enforced path, but worlds.rs holds no rename code. The checks before the first write are in crates/mu-server/src/store/rename.rs: engine_checks, plan, made_item, and then retire and steps.; ver-6.5: I7 names crates/mu-server/src/store/worlds.rs as its Enforced path. The checks that run before the first write (engine_checks, plan, made_item) are in crates/mu-server/src/store/rename.rs. |
| R-25 | 3 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I10: A rename never deletes a secret item that the server did not make. Enforced: crates/mu-server/src/store/worlds.rs."] | fixed | 59ee07bb1ed66d68a53d19d7baae68f25d263f12 | 3 |  |  | I10 names crates/mu-server/src/store/worlds.rs as its Enforced path. The rule that a rename never deletes an item that the server did not make is enforced by the owns check in crates/mu-server/src/store/rename.rs, and by the owned check of delete_item in crates/mu-server/src/secrets.rs. |
| R-26 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/world_rename.rs",563] | fixed | ce9d170c2c7403249577014fe963f8189fcc2245 | 3 |  | severity? should-fix 0.73 | The only test of the scenario 'A password that the server cannot read' makes the fake op fail `item get`. The earlier `owns` call already runs `op item get` for an op:// reference and refuses the rename, so the password read of check 13 (`load_password`, which runs `op read`) is never reached. If that read moved after the first write or were dropped, the test would still pass. |
| R-27 | 3 | 3 | blocker | in-change | unmet-requirement | ["path","openspec/changes/world-rename/tasks.md",50] | fixed | 59ee07bb1ed66d68a53d19d7baae68f25d263f12 | 3 |  |  | Task 6.2 is not done in tasks.md. The verification run of `mise run check` exited 0, but the box is open. |
| R-28 | 3 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I8: A failed step from S1 to S7 leaves the world `<old>` as it was, or the error names each leftover. Enforced: crates/mu-server/src/store/worlds.rs."] | fixed | 59ee07bb1ed66d68a53d19d7baae68f25d263f12 | 3 |  | severity? should-fix 0.63 | I8 names crates/mu-server/src/store/worlds.rs as its Enforced path. The undo list and the error that names each leftover are in crates/mu-server/src/store/rename.rs, and worlds.rs has no rename code. |
| R-29 | 3 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I9: The journal rename is the last step that can fail with an undo. Enforced: crates/mu-server/src/store/worlds.rs."] | fixed | 59ee07bb1ed66d68a53d19d7baae68f25d263f12 | 3 |  | scope? deviates-design 0.76 | I9 names crates/mu-server/src/store/worlds.rs as its Enforced path. The order of steps that puts the journal rename last is in crates/mu-server/src/store/rename.rs. |
| R-30 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","verification-failed"],"A server with no store for passwords: crates/mu-server/tests/store.rs: a_refused_rename_changes_nothing (no store case); crates/mu-cli/tests/world_rename.rs: a_server_with_no_store_refuses_a_made_item"] | refuted | The test a_server_with_no_store_refuses_a_made_item is compiled out on macOS, where the first run took place, so that run collected no test. The same nextest command in a Linux container (rust:1-bookworm, aarch64) at the commit 9b9ae830 ran 1 test and it passed. The store test a_refused_rename_changes_nothing covers the same refusal on each platform. |  | operator override |  | covered row 'A server with no store for passwords' failed its verification run |
| R-31 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The new file takes the place of the journal only when it is complete"] | fixed | ce9d170c2c7403249577014fe963f8189fcc2245 | 3 |  |  | the requirement 'The new file takes the place of the journal only when it is complete' is PARTIAL: The code writes beside the file, checks the new chain and swaps last. The tests do not prove 'The server SHALL write the migrated journal to another path beside the journal file'. The only test of 'A migration that fails on the new file' also passes for an in-place migration, because the transaction rolls back (ver-1). The only test of 'A directory that takes no new file' fails at step 1 and never reaches the write of j.db.new (ver-2). |
| R-32 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A span for a migration of the journal"] | fixed | 34b891607bb2c95751f8cce6ecb18fc47a167f9d | 3 |  |  | the requirement 'A span for a migration of the journal' is PARTIAL: The code breaks 'The span SHALL NOT carry the path of the file or the text of an event.' Input: a format 1 file at <dir>/j.db with export on. The exported span has a span event whose name is the step 9 notice, and that notice holds <dir>/j.db (ver-1). Both scenarios hold and have tests that fail without their behavior. |
| R-33 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A rename gives the layout entries the new key"] | fixed | 07fc1ebcc61137dac3207381a673155762a6c47e | 3 |  |  | the requirement 'A rename gives the layout entries the new key' is PARTIAL: "Each other line of a file SHALL stay." A layer file `# my layouts\\n[world-layouts]\\n"alpha/bryn" = "wide"\\n`, renamed from alpha/aria to alpha/bryn, loses the comment line and the header line, because move_key removes the emptied table (ver-1). The four scenarios hold, and their tests check them. |
| R-34 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A rename refuses a server that cannot do it"] | fixed | ce9d170c2c7403249577014fe963f8189fcc2245 | 3 |  |  | the requirement 'A rename refuses a server that cannot do it' is PARTIAL: The scenario 'A password that the server cannot read' has one test, and that test is masked (ver-1). The fake op fails item get, so owns refuses first and the password read of check 13 never runs. The code holds the sentence, but no test proves that the read refuses before the first write. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261215-112435.910.yaml | 84c66dfbf154a7b8a73f771bacb24efc9486ad00 | sha256:d5678dcc30bbbe1b4331859c287152fcc49be302b9cd08c000b7d814f46d52d5 |
| .changes/unreleased/Changed-20261215-112435.931.yaml | 3766e8c2f1f7ecf773a223ad1a2435de190dc2a1 | sha256:410b815dbc812f2ef30e58c8c9ed1b16d0fcff1951a2e446cbd8bfab1f74d3f8 |
| Cargo.lock | 3e7c31c9006ac3fe87d64edff2e23b5dcbb2b2df | sha256:7f3bd3983e4e4f59da66cbc622192699866c3c0a0f32acfadd29c1449ec4f802 |
| Cargo.toml | 0301d608b730bbe9fcd2b83fdd533ae80bdc9346 | sha256:0aeb729436167158c947a7cbc0455e14d452af8f1cb0e5fb8d1f1aa7a6cd3434 |
| crates/mu-cli/schemas/journal-backup-v2.schema.json | 90018604d31825ba2c835c9513dcfa931501c63e | sha256:61d6f724523e0f0439ac7bbee07c4b0ef5fde57685efec4ec2248babbc7a045f |
| crates/mu-cli/src/backup_format.rs | 5ab8973d0ac3568e25ba5b68a4d339303c640840 | sha256:89ee2903b70e9072d3db1ac768b898cba915ac3967c052614f465e4dcdc438fa |
| crates/mu-cli/src/config_verb.rs | b53ce38f0d6207b8bddc23d2d4beeaf567db9723 | sha256:b38a7c852d1210f506e11ce8accb3527d2a842a5e76e10a8dcede8c3d7094999 |
| crates/mu-cli/src/journal_verb.rs | ed4354795f6e86c0b295da8567ae5f6b2a782cbe | sha256:33b64672de79fb084f49f786076a905ac029e16bfa68818e7ab4bebc21ae174f |
| crates/mu-cli/src/world.rs | e59778a822c468ad98daa150737f0610a67fa682 | sha256:dbd4261740eb7c16be7be34de4aaad51636dbd73d1eaa825f74ab668d0dda08b |
| crates/mu-cli/tests/client.rs | b066d59d1409a5c2f4abe8267c0549cf7ad9cbd7 | sha256:066cb5772c3d5283d533eda9ed385c1075b9a250ad8d6ada402b50ab89005774 |
| crates/mu-cli/tests/fixtures/journal-backup-v1.jsonl | d42648439f017bfdae1472023b1127e1c9ef8fdb | sha256:99081bbd3ba90df7571fb2fb3e7bc1470e33325455e932b43b23e98e552ad20d |
| crates/mu-cli/tests/fixtures/journal-format-1-empty.db | 5f8c4f3ee7487633f463efd19c406f898027d0ae |  |
| crates/mu-cli/tests/fixtures/journal-format-1.db | 9e6900d62ece790d0dc2186e8a7e0f49965280d1 |  |
| crates/mu-cli/tests/journal.rs | b9dadc3dc400d617ab4dc928849bac46ced52040 | sha256:b92ac4f7224d6f5cabb8cf8726add22230293240b06a8e38e671e23dc225b4c0 |
| crates/mu-cli/tests/journal_backup.rs | 245623d453ced7efca5c0e0cef20f7e3ca99802f | sha256:3ba36da4d67438165b75ec610de508340ed11e5848cd6ddb42d53b9eb9c4d89d |
| crates/mu-cli/tests/journal_migration.rs | 77f255f05d48406389d77e489c5dc56a88612bca | sha256:a3354a175c6a928dcfce567e444215318026a7cee510eab336951a4406ccd4a5 |
| crates/mu-cli/tests/support/mod.rs | 1d94fad58ab725a0668176f0958ddb50deabfad6 | sha256:ffd0cf2958bf943607ad5dd3d1cd3787a2f98e4207f1f4beb5d7431f31f64b6e |
| crates/mu-cli/tests/telemetry.rs | 6911ea17a27bceef299c37b7aa9a9a105ee1bb6d | sha256:eb666657f8ed80c3dc0caa6c94f35d797c44eb52b09046f17559839d241de11d |
| crates/mu-cli/tests/telemetry_engine.rs | 04508104e4a4f324906abcb31f9ee178941d6767 | sha256:5afa4467efda78876aa8c688e26fbd56c2d02f6bad8f71f078291aa12a723550 |
| crates/mu-cli/tests/workspace_boundary.rs | 2916fedc6c2e273a6f5407b4c117defa73372572 | sha256:8b725b5bd5961a1579aca8c89803c226fc5d7641d3502bb6bb3db8196eb3c93d |
| crates/mu-cli/tests/world_rename.rs | bc8bf1623824d84515f4984ad676369bed92190e | sha256:31effffc2973a8323d87a1e479f4c97512ecd42651bac82804ab1497937210c3 |
| crates/mu-client/src/lib.rs | f1e85dfaee14bebb17c710a0aab7137f252075c3 | sha256:5aa251d74bd671153e49377153fe21f8387b026850d1fbe9190b2f7d2c2465a5 |
| crates/mu-core/Cargo.toml | be5a92d668f08eaae9afeb9d1da3ca3ca78a82c5 | sha256:37735b569c95f9288bc2284bbce4a56ffcb0f0c71ba7b5e76286ecfbaa802020 |
| crates/mu-core/src/journal.rs | 39434288fe5ded29408fbc521a8e8b75b012d98c | sha256:27d0cb425292734cc2434f4fe9375e239121490c48e2a1332b79700f9d743eb6 |
| crates/mu-core/src/journal/contract.rs | daa9b6372091ff9aa2b0f304e20a1d6f67fefae9 | sha256:83805969af3336843cff5ae5f559cd363eb9e795ca9f5f96f80efb198ce4cafd |
| crates/mu-core/src/journal/file.rs | f382a267b518fa6ad0d04effe72252d66914ffc3 | sha256:e8bce450a5a0900d8798f6c422aaa70587ea14a7250633acddfa6b408e7e3eec |
| crates/mu-core/src/journal/migrate.rs | 69d7bf586358b067d96bbc85e7306c9adea55533 | sha256:18addfa9ec36870de48ef89db8753d8842af0c03d883b9fc43ab26667753f9ff |
| crates/mu-core/src/lib.rs | 5b0dd8cfe398b849c775597f4e8833d4e2412410 | sha256:9af4c2f949f9460581ce076f1cdbc5cdb35cf55e72e06605c682129f5a0ec33b |
| crates/mu-core/src/world/snapshot.rs | 756a657cfe69565f388f9274f481e126ab4adf81 | sha256:cf48189731e675cd68f66b44fd7a1ed737959f100e5e65fcc1fb6799fa8b50d8 |
| crates/mu-core/tests/restore_hold.rs | ae24ee11805d12d12fcca0f5435ff7b34de8286a | sha256:145bc11cac2d5e4dec14f5ece8b577d961c5f93ed6a1085a3b830af6aee4c42a |
| crates/mu-core/tests/support/mod.rs | 5e3f5f39e8a6dc26ef99ee7f07f07a6eb12df8d9 | sha256:e4e64dc7be0f9389331ed0087d26ddea3c86dfe5c87cade395e6cd8980455d73 |
| crates/mu-proto/proto/mu/v1/portal.proto | 4e0339e4dace7f7f6a2ff1e997fa1df98f03c550 | sha256:7fd048258cdefe8bd820dd1e3accfd95bf2635a6ad6ae8c3f7c08555b07cd4db |
| crates/mu-server/src/backup.rs | 73b7d4b0d33c69e4d2f06a363cffbe7bd0bb16e0 | sha256:2d8840190af60fcad81daef9bf3c03f948d29a0ce7cd0d4d1c2d60291aa6365f |
| crates/mu-server/src/service.rs | 6277acfd2137938ece1ab15ad75c6e6aa0bcbbdf | sha256:d305537ff508f9500e53c7a2c4945910e9ad91276f75e16f5b0357d39b1b2054 |
| crates/mu-server/src/store.rs | b652203193ec6c1cf052122a0b0d738fe9a4672d | sha256:14b4f98b4ea5e563e5e2f63b0e2e10ff6b4f1244c45599549e61fbec35881ac6 |
| crates/mu-server/src/store/rename.rs | 28a9b8fc8c6701236382de7151cd10773aefa278 | sha256:a1f97e64d6ef2769afc02d28203bb89920cf4623e490410d4081f41a9f428f2f |
| crates/mu-server/src/store/worlds.rs | f39a462c0dbb55b294dafa0aaa56005bab683e50 | sha256:0f011455cd6da46aeacbcac7f4bad45aaf06390259582b7414b8dcb35753076e |
| crates/mu-server/src/write.rs | f8ce9cfe47f762cba94284cc7336a12bb634f25d | sha256:0ba51a196a4a408a14e09350c4bdfc65891e92cc695fd2980078ec09f24661b5 |
| crates/mu-server/tests/host.rs | bd05849ca56c550465bfdbf6750cbf59982b4620 | sha256:bb608dd6927106c2eb1c92382502623f349bb7e471e2d956c1fc60f7c8dfa4e9 |
| crates/mu-server/tests/store.rs | b04f43457f52375be2f4f8789db74a9af3df0107 | sha256:dc770de1e291b9749aa45ba19a632adbc8e27576ccf24af766c73fb319f9e1d0 |
| crates/mu-server/tests/support/fake_op.py | d881cce2de5c3272d446a045585d848d4b68281f | sha256:b770f454d668f6ede209843834e78af7b5ebbeb300e9075338feb5bc8f417183 |
| docs/src/content/docs/architecture/server-and-clients.mdx | c174f3d493cc8fcd8ed8dcf199ab1e8c4ed932d0 | sha256:e0c9c44dca4912474421cb2bff9d33bfc15b66089048ccbc5887ec293b031d7c |
| docs/src/content/docs/contributing/stored-data.md | 463f2696a91dfc6f195a03c90c3e513d5ca75d79 | sha256:fc6d66e428d142cdc73c2df5cbdca76d2eff7441f9df7200acd84c04ad61198f |
| docs/src/content/docs/decisions/configuration-ownership.md | e1744545448e0c6e9a60cde9d71aa5a3f46af17f | sha256:6040ee2d403d1c5834ed65900614aec872770d882cbf03728eb95297c15152e9 |
| docs/src/content/docs/decisions/journal-storage.md | a96e6e3dbd70fc72e8f3bfd5f21f479e5ce63b24 | sha256:18c816aff4c7c6b67984d6dbb0bbd8f27e440a9a9a7497709b68efb1d1ad8f3f |
| docs/src/content/docs/decisions/telemetry.md | a69813678d95a184594120bf6b078489e6461f7c | sha256:51f609f8a5276080cd843020c180e20843c5b32f84b520bc594827d492d1440c |
| docs/src/content/docs/guides/configuration.md | 8c15ed25cd6a28a844204bd83d60bf8718377511 | sha256:55e8290e4977aa216a432e37417e6d47557c0df62d128342f790fc01c4f47d55 |
| docs/src/content/docs/guides/journal-backup.md | 45e70eb50b5f1d8f50f7f8387a8db661b795f5d3 | sha256:9b326bc52d2f50b95fd475a40be29e7211a7d11ac556a9233fb095625956ed40 |
| docs/src/content/docs/guides/secrets.md | f86bb0aee3fdd17b60187791e0ba17565d109164 | sha256:b15667c991a3993520f39c43e2fa2ba138321517f905eba35787e46deb11b18b |
| openspec/changes/world-rename/.openspec.yaml | 40f313ba93c939daee5a683c9b23bdfdd5df4a52 |  |
| openspec/changes/world-rename/clarify.md | a525075acfff0db2976278bd27fd9075fa6701fa |  |
| openspec/changes/world-rename/design.md | 739764818276adfcd2e88fc4777952e953de0d65 |  |
| openspec/changes/world-rename/proposal.md | 60469be4777e278529c0cd9ed1002e006ca5c907 |  |
| openspec/changes/world-rename/specs/event-journal/spec.md | 9c36cd44c3e87a013726d29aaba3f66d3c7c1c21 |  |
| openspec/changes/world-rename/specs/journal-backup/spec.md | f4e4bc389960537e7dac823b6536d1bb7b8ca227 |  |
| openspec/changes/world-rename/specs/journal-migration/spec.md | f877811610537a0b344b72feaa06554d25a0b25f |  |
| openspec/changes/world-rename/specs/telemetry/spec.md | 95c60a1a33460d879d7b204b3f5b91953995d751 |  |
| openspec/changes/world-rename/specs/world-rename/spec.md | fc0e4b1ee4d7accf89d48d59b81c40c21c6f7274 |  |
| openspec/changes/world-rename/tasks.md | sha256:8259c9286dd0d91b847cfbf7682dd62bba8baf9be069e13aac17f274e853ae80 |  |
| openspec/review.json | absent |  |
| renovate.json | 8553d19177ab9af6f2ef761897535ecd531bc936 | sha256:4e8bfc0e5b803f500fa7e70595e3e1bcd3dc0670b6eb8fd477932a216ca91d16 |

## Plan review (2026-12-15)

Verdict approve at head 61c20627c4d9d670f44ec4e038ecc64207c0752b.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
