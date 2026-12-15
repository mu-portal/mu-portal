---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-15T17:40:16+00:00
head: 1b9ebd69d9d9c58d4451ddca4e26fc3d6369e777
round: 6
next_id: 40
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
| R-36 | verify | blocker | in-change | A rename refuses a world whose reference is a 1Password item of the player, whenever the owner check cannot run. made_item calls owns, which for every op:// reference reads the token of the service account and runs `op item get`; any error of that call becomes a WriteError::Refused. Input: the world alpha/aria with an op:// reference to an item in a vault of the player, on a server whose token cannot be read, or whose service account cannot see that vault. The rename fails with the error of the reference, and characters/alpha/bryn.toml is never written, although the requirement says the new file holds the same reference. The proposal lists no such refusal: it refuses only an item that the server must move and cannot read. mu world remove treats the same owns error as a notice and goes on (delete_made_item). | specs/world-rename/spec.md > Requirement: A rename keeps a reference that the server did not make — "WHEN the server did not make the secret item of `<old>`, the character file of `<new>` SHALL hold the same reference." | Do not refuse a reference only because the owner check failed. For example, answer owns with false without a call for an op:// reference outside the vault of [secrets.onepassword], and record in D10 what a failed owner check does for a reference in that vault. Add a test in crates/mu-cli/tests/world_rename.rs with an op:// reference of the player whose item get fails, which expects status 0 and the same reference in characters/alpha/bryn.toml. |  |  | unmet-requirement |
| R-39 | verify | blocker | in-change | the requirement 'A rename keeps a reference that the server did not make' is PARTIAL: The sentence 'WHEN the server did not make the secret item of `<old>`, the character file of `<new>` SHALL hold the same reference.' fails for an op:// item of the player whose owner check errors, such as on a server whose token cannot be read: made_item turns the owns error into a refusal, and no file of <new> is written (ver-1). The env and Keychain scenarios hold and their tests check them. | review > requirement — "A rename keeps a reference that the server did not make" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-37 | verify | should-fix | in-change | Step 8 of D4 puts the new file in place with the helper swap_in, which fails the open when the directory does not sync. migrate.rs does its own rename and turns a failed sync after the rename into a notice. The code may be the better choice, but design.md does not record the change: D4 step 8 and the Reuse list still name swap_in. | design.md > D4: A migration writes beside the journal file and swaps last — "8. Rename `<file>.new` over `<file>` and sync the directory, with the helper `swap_in` of today." | Record the deviation in step 8 of D4 and in the Reuse list. The record says that the migration renames the file by itself, and that a directory that does not sync after the rename gives a notice, not a failure. The test a_directory_that_does_not_sync_keeps_the_line covers this. |  |  | drift |
| R-38 | verify | should-fix | in-change | span_of_a_migration compares the two format attributes by their text form. The helper attribute_of turns a StringValue "1" and an IntValue 1 into the same text, so the test still passes if the span records the formats as strings (for example with `%from`). The requirement says the span carries them 'as numbers', and the scenario's THEN says 'equal to 1'. No test checks the type. | specs/telemetry/spec.md > Requirement: A span for a migration of the journal — "The span SHALL carry `mu.journal.format.from` and `mu.journal.format.to`, as numbers." | In span_of_a_migration, match the attribute values of mu.journal.format.from and mu.journal.format.to on Value::IntValue(1) and Value::IntValue(2), and stop comparing their text form. |  |  | false-test |

## Repeats

| id | lens | severity | claim | evidence |
|---|---|---|---|---|
| R-32 | verify | blocker | the requirement 'A span for a migration of the journal' is PARTIAL: The code does all of the sentence: the formats are i64 fields, the error status is recorded, and the span holds no path. The test of 'The span of a migration' does not fail when the formats are strings, because it compares their text form (ver-1). So 'as numbers' and the THEN's 'equal to 1' have no test that fails without them. | review > requirement — "A span for a migration of the journal" |
| R-34 | verify | blocker | the requirement 'A rename refuses a server that cannot do it' is PARTIAL: The code holds the sentence and each scenario: the handler refuses a held server with failed_precondition, made_item refuses no store and a failed read before the first write, and an owns error is refused with the reference (rename.rs:318-322). But the scenario 'A password that the server cannot read' has no test of its own input. Its GIVEN is a fake op that fails each item get. The only test (world_rename.rs:564) now fails read and lets item get pass, so the refusal of a failed owns check is untested: if rename.rs:322 mapped an owns error to Ok(false), the scenario's rename would keep the op:// reference and exit 0, and every test would still pass. Fix one of the two: change the GIVEN of the scenario to a fake op that fails each read, which is what the test and the sentence 'cannot read the password' describe, or add a test with fail_commands ["item get"] that asserts the THEN of the scenario. | review > requirement — "A rename refuses a server that cannot do it" |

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
| 4 | implementation | pass | 1f023cff449229f5fc0233ad94c77dbd82dee449 | 138806b77a2e13754dec25b32fd1d0d83f025c9b450d017a84d7a99f1daa18f6 | 65247acd8f01 | changes-requested | 1 | 0 | 1 | 14 |  |
| 5 | implementation | retry | 851084f47d16f717d48bf42bdd9e734adaf599bc | 65b62b99b39bd1dd576aec5f1d8b6a2288beb1e69ae13aea9983d08f8822e27d | 65247acd8f01 | approve | 0 | 0 | 0 | 2 |  |
| 6 | implementation | pass | 1b9ebd69d9d9c58d4451ddca4e26fc3d6369e777 | 8e8e74968a532bd64ef210e64cfbb93a26c4f6b14ace87f446eaa5011bcdbf1a | 65247acd8f01 | changes-requested | 4 | 2 | 0 | 0 |  |

## Judge

judge: 6 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Only a reload or a world write applies the worlds | MET | crates/mu-server/src/store/rename.rs:188 — "applied.remove(&old);"; crates/mu-server/src/store/rename.rs:587 — ".apply_added(applied, self.portal, self.recipe, new, kept)"; crates/mu-server/src/store/worlds.rs:405 — "let Some(world) = load.worlds().iter().find(\|world\| world.id == *id) else {"; crates/mu-server/src/store/worlds.rs:430 — "let old = applied.insert(id.clone(), world.clone());"; crates/mu-server/src/store/rename.rs:344 — "let done = WorldEdit::Remove(self.old.clone())"; crates/mu-cli/tests/world_rename.rs:1166 — "assert_eq!(ids(&server).await, ["alpha/bryn"]);"; crates/mu-cli/tests/world_rename.rs:1168 — "assert_eq!(ids(&server).await, ["alpha/bryn", "gamma/gil"]);"; crates/mu-cli/tests/world_reload.rs:152 — "(Some(0), vec![down("alpha/aria")]),"; crates/mu-cli/tests/world_reload.rs:534 — "(Some(0), vec![down("alpha/aria"), down("beta/bryn")])," |  | 6 |
| Each world of the file has a world key | MET | crates/mu-core/src/journal/migrate.rs:55 — "key BLOB PRIMARY KEY NOT NULL CHECK (length(key) = 16),"; crates/mu-core/src/journal/migrate.rs:56 — "name TEXT NOT NULL UNIQUE"; crates/mu-core/src/journal/file.rs:1081 — "let key = known.unwrap_or_else(Ulid::generate);"; crates/mu-core/src/journal/file.rs:522 — "tx.prepare_cached("INSERT INTO worlds (key, name) VALUES (?1, ?2)")?"; crates/mu-core/src/journal/file.rs:962 — "FROM events e LEFT JOIN worlds w ON w.key = e.world_key ORDER BY e.seq"; crates/mu-cli/tests/journal.rs:949 — "assert_eq!((keys[0].0.len(), keys[1].0.len()), (16, 16));"; crates/mu-cli/tests/journal.rs:976 — "key_of_event(&path, i64::try_from(again.seq).unwrap()),"; crates/mu-core/src/journal/file.rs:1927 — "assert_eq!(key_of(&path, 1), key_of(&path, 2));" |  | 6 |
| The journal gives the history of a world a new id | MET | crates/mu-core/src/journal/file.rs:1142 — "if inner.worlds.contains_key(new) {"; crates/mu-core/src/journal/file.rs:1152 — ""UPDATE worlds SET name = ?1 WHERE key = ?2","; crates/mu-core/src/journal/file.rs:1162 — "inner.worlds.insert(new.clone(), key);"; crates/mu-core/src/journal.rs:435 — "if inner.events.iter().any(\|event\| event.world == *new) {"; crates/mu-core/src/journal/contract.rs:237 — "assert_eq!(texts(&renamed), [("gamma/gil".to_owned(), "a1")]);"; crates/mu-core/src/journal/contract.rs:286 — "assert_eq!(texts_of(&*journal, "beta/bryn"), [pair("beta/bryn", "b1")]);"; crates/mu-core/src/journal/file.rs:1911 — "assert_eq!(journal.head().unwrap().last_hash, hash);"; crates/mu-cli/tests/world_rename.rs:875 — "assert_eq!(after[..before.len()], before[..]);" |  | 6 |
| Each event of the file is chained by a hash | MET | crates/mu-core/src/journal/file.rs:37 — "pub const GENESIS_TAG: &[u8] = b"mu-journal-v2";"; crates/mu-core/src/journal/file.rs:258 — "hasher.update(key.to_bytes());"; crates/mu-core/src/journal/file.rs:987 — "link(&hash, &event, key, origin)"; crates/mu-cli/tests/journal.rs:884 — "let mut genesis = b"mu-journal-v2\\0".to_vec();"; crates/mu-cli/tests/journal.rs:865 — "out.extend(blob("world_key"));"; crates/mu-cli/tests/journal.rs:897 — "assert_eq!(stored, computed, "event {count}");" |  | 6 |
| The check of a restart reads the journal file | MET | crates/mu-cli/src/journal.rs:169 — "FileJournal::check_header(path).map_err(\|error\| error.to_string())"; crates/mu-core/src/journal/file.rs:643 — "State::Missing \| State::Current \| State::Pending { .. } => Ok(()),"; crates/mu-core/src/journal/migrate.rs:159 — "Some(found) if found > FORMAT => State::TooNew {"; crates/mu-core/src/journal/migrate.rs:139 — "File::open(path)"; crates/mu-cli/tests/journal.rs:1142 — "assert_eq!(fs::read(&path).unwrap(), before);"; crates/mu-cli/tests/journal.rs:1164 — "text.contains(&path.display().to_string()) && text.contains("format 3"),"; crates/mu-cli/tests/journal.rs:1119 — "assert!(text.contains(&path.display().to_string()), "{text}");"; crates/mu-cli/tests/journal.rs:1181 — "assert!(!mu.exists());" |  | 6 |
| A restore reads a backup of the version 1 | MET | crates/mu-server/src/backup.rs:80 — "0 \| 1 => Ok(Chain::V1),"; crates/mu-core/src/journal/migrate.rs:447 — "let old = link_v1(&self.old, event, origin);"; crates/mu-core/src/journal/migrate.rs:452 — "let key = known.unwrap_or_else(Ulid::generate);"; crates/mu-core/src/journal/file.rs:1504 — "if self.mode.backup_hash() != self.head.last_hash {"; crates/mu-cli/tests/journal_backup.rs:437 — "stdout(&output),"; crates/mu-cli/tests/journal_backup.rs:495 — "assert_eq!(alpha[0], alpha[1]);"; crates/mu-cli/tests/journal_backup.rs:514 — "fails_with(&output, "line 4");" |  | 6 |
| The header of a backup names the journal | MET | crates/mu-server/src/backup.rs:34 — "version: VERSION,"; crates/mu-cli/src/backup_format.rs:93 — "version: u64::from(header.version).max(OLDEST_VERSION),"; crates/mu-cli/tests/journal_backup.rs:271 — "let mut genesis = b"mu-journal-v2\\0".to_vec();"; crates/mu-cli/tests/journal_backup.rs:277 — "assert_eq!(header["last_hash"], lines(&file)[5]["hash"]);" |  | 6 |
| An event line holds each field of the event | MET | crates/mu-cli/src/backup_format.rs:121 — ".map(\|bytes\| Ulid::from_bytes(bytes).to_string())"; crates/mu-server/src/backup.rs:43 — "let world = row"; crates/mu-server/src/backup.rs:174 — "let worlds = Arc::new(head.worlds.clone());"; crates/mu-cli/src/backup_format.rs:307 — "assert_eq!(value["time_ns"], "1765000000123456789");"; crates/mu-server/src/backup.rs:364 — "assert_eq!(worlds, ["alpha/aria"; 4]);"; crates/mu-cli/tests/journal_backup.rs:857 — "(&serde_json::json!("beta/bryn"), &events[0]["world_key"])" |  | 6 |
| The repository defines the lines of a backup with a JSON Schema | MET | crates/mu-cli/schemas/journal-backup-v2.schema.json:66 — ""world_key","; crates/mu-cli/schemas/journal-backup-v2.schema.json:41 — ""version": { "const": 2 },"; crates/mu-cli/tests/journal_backup.rs:287 — ""crates/mu-cli/schemas/journal-backup-v2.schema.json","; crates/mu-cli/src/backup_format.rs:449 — "assert!(schema.is_valid(&value), "{line}");" |  | 6 |
| A restored journal keeps the identity of the backup | MET | crates/mu-core/src/journal/file.rs:1316 — "let started = make_new(&new, head.journal_id, head.created_ms).and_then(\|conn\| {"; crates/mu-core/src/journal/file.rs:1470 — "let computed = link(hash, event, key, origin);"; crates/mu-core/src/journal/file.rs:1586 — "inner.worlds = checked.worlds;"; crates/mu-cli/tests/journal_backup.rs:415 — "assert_eq!((new["seq"].as_u64(), &new["world_key"]), (Some(6), &key));"; crates/mu-cli/tests/journal_backup.rs:379 — "assert_eq!((hello.journal_id, hello.last_seq >= 8), (id, true));" |  | 6 |
| A restore refuses a backup that does not check | MET | crates/mu-cli/src/backup_format.rs:220 — "let world_key = match (&event.world_key, u64::from(version) > OLDEST_VERSION) {"; crates/mu-core/src/journal/file.rs:1478 — "(None, Some(other)) => {"; crates/mu-core/src/journal/file.rs:1476 — "return Err(bad(format!("the world {} has two keys", event.world)));"; crates/mu-cli/tests/journal_backup.rs:583 — "let output = refused("twoids.jsonl", \|values\| {"; crates/mu-cli/tests/journal_backup.rs:577 — "fails_with(&output, "line 4");"; crates/mu-cli/src/backup_format.rs:365 — "assert!(error.reason.contains("version 1"), "{error}");" |  | 6 |
| The server moves an older journal file to the current format | MET | crates/mu-core/src/journal/file.rs:610 — "migrate::run(path, &lock)?;"; crates/mu-core/src/journal/migrate.rs:389 — "file::insert_event(&mut insert, &event, rekeyed.key, origin, &rekeyed.hash)?;"; crates/mu-cli/src/server.rs:413 — "let journal = open_journal(&path)?;"; crates/mu-cli/tests/journal_migration.rs:243 — "assert_eq!(hello(&server).await.journal_id, id);"; crates/mu-cli/tests/journal_migration.rs:290 — "assert_eq!((sixth.seq, sixth.world.as_str()), (6, WORLD));"; crates/mu-cli/tests/journal_migration.rs:305 — "assert_eq!((hello.journal_id, hello.last_seq), (id, 0));" |  | 6 |
| A migration checks the old chain first | MET | crates/mu-core/src/journal/migrate.rs:247 — "let before = file::walk(&old, path, Chain::V1)?;"; crates/mu-core/src/journal/file.rs:176 — "#[error("{}: the hash chain breaks at event {seq}", path.display())]"; crates/mu-cli/tests/journal_migration.rs:322 — "let chain = format!("{}: the hash chain breaks at event 3", path.display());"; crates/mu-cli/tests/journal_migration.rs:324 — "assert!(!beside(&path, ".format-1").exists());" |  | 6 |
| A migration keeps a copy of the old file | MET | crates/mu-core/src/journal/migrate.rs:301 — ".mode(0o600)"; crates/mu-core/src/journal/migrate.rs:307 — "fs::rename(part, &copy).map_err(io(&copy))?;"; crates/mu-cli/tests/journal_migration.rs:335 — "assert_eq!(mode(&copy), 0o600);"; crates/mu-cli/tests/journal_migration.rs:349 — "assert_eq!(computed, row.hash, "event {}", row.seq);"; crates/mu-cli/tests/journal_migration.rs:368 — "assert_eq!(fs::read(&copy).unwrap(), before);" |  | 6 |
| A migration never replaces a copy | MET | crates/mu-core/src/journal/migrate.rs:267 — "Ok(_) if same_bytes(path, &copy)? => true,"; crates/mu-core/src/journal/file.rs:157 — ""{} is not a copy of the journal {}: move it away, and start the server again","; crates/mu-cli/tests/journal_migration.rs:380 — "assert_eq!(fs::read_to_string(&copy).unwrap(), "keep");"; crates/mu-cli/tests/journal_migration.rs:395 — "assert_eq!(seqs, [1, 2, 3, 4, 5]);" |  | 6 |
| The new file takes the place of the journal only when it is complete | MET | crates/mu-core/src/journal/migrate.rs:278 — "fs::copy(path, new).map_err(io(new))?;"; crates/mu-core/src/journal/migrate.rs:282 — "let after = file::walk(&conn, new, Chain::V2)?;"; crates/mu-core/src/journal/migrate.rs:309 — "fs::rename(new, path).map_err(io(path))?;"; crates/mu-cli/tests/journal_migration.rs:246 — "assert_ne!(fs::metadata(&path).unwrap().ino(), inode);"; crates/mu-cli/tests/journal_migration.rs:413 — "assert!(!new.exists());"; crates/mu-cli/tests/journal_migration.rs:437 — "assert_eq!(left, ["j.db", "j.db.lock"], "{text}");"; crates/mu-cli/tests/journal_migration.rs:463 — "text.contains(&beside(&path, ".new").display().to_string())," |  | 6 |
| The server reports a migration | MET | crates/mu-core/src/journal/migrate.rs:213 — ""the journal {} moved from format {from} to format {to}, and the copy of the old file is {}","; crates/mu-cli/tests/journal_migration.rs:514 — "assert_eq!(lines.len(), 1, "{lines:?}");"; crates/mu-cli/tests/journal_migration.rs:538 — "assert_eq!(lines, Vec::<String>::new());" |  | 6 |
| A journal file of a later format stops the start | MET | crates/mu-core/src/journal/file.rs:97 — "#[error("{} has the journal format {found}, and this build reads format {FORMAT}", path.display())]"; crates/mu-core/src/journal/file.rs:920 — "if format == wanted {"; crates/mu-cli/tests/journal_migration.rs:557 — "&& text.contains("format 3")"; crates/mu-cli/tests/journal_migration.rs:230 — "assert_eq!(fs::read(path).unwrap(), before, "{text}");" |  | 6 |
| A span for a migration of the journal | PARTIAL | crates/mu-core/src/journal/migrate.rs:192 — "let span = tracing::info_span!("; crates/mu-core/src/journal/migrate.rs:194 — "mu.journal.format.from = from,"; crates/mu-core/src/journal/migrate.rs:203 — "span.record("otel.status_code", "ERROR");"; crates/mu-cli/tests/telemetry.rs:880 — "let span = one_span(&collector, "journal.migration");"; crates/mu-cli/tests/telemetry.rs:926 — "assert_eq!(spans_named(&collector, "journal.migration").len(), 0);" | The code does all of the sentence: the formats are i64 fields, the error status is recorded, and the span holds no path. The test of 'The span of a migration' does not fail when the formats are strings, because it compares their text form (ver-1). So 'as numbers' and the THEN's 'equal to 1' have no test that fails without them. | 6 |
| mu world rename gives a world a new id | MET | crates/mu-server/src/store/rename.rs:412 — "on_disk(Step::Character, move \|\| {"; crates/mu-server/src/store/rename.rs:587 — ".apply_added(applied, self.portal, self.recipe, new, kept)"; crates/mu-cli/src/world.rs:350 — "let _ = writeln!(lines, "{old}: renamed to {}", filter(&change.world, &STORE));"; crates/mu-cli/tests/world_rename.rs:171 — "assert_eq!(stdout(&output), "alpha/aria: renamed to alpha/bryn\\n");"; crates/mu-cli/tests/world_rename.rs:193 — "support::connected(&game, 2).await;" |  | 6 |
| A rename moves the scripts of the character | MET | crates/mu-server/src/store/rename.rs:424 — "fs::rename(&from, &to).map_err(\|error\| format!("{shown}: {error}"))"; crates/mu-cli/tests/world_rename.rs:605 — "("-- of aria\\n".to_owned(), false, true)" |  | 6 |
| A rename into a new game copies the game | MET | crates/mu-server/src/store/rename.rs:387 — "write::write_new(&target, &path, &text)"; crates/mu-server/src/store/rename.rs:404 — "copy_into(&from, &to).map_err(\|error\| format!("{shown}: {error}"))"; crates/mu-cli/tests/world_rename.rs:619 — ""games/beta.toml\\nalpha/aria: renamed to beta/bryn\\n""; crates/mu-cli/tests/world_rename.rs:647 — "(BASE_GAME.to_owned(), true)" |  | 6 |
| A rename into a game that exists keeps the connection | MET | crates/mu-server/src/store/rename.rs:790 — "if new.tls.enabled != old.tls.enabled {"; crates/mu-server/src/store/rename.rs:875 — "same_connection(&game, world, &resolved)?;"; crates/mu-cli/tests/world_rename.rs:681 — "assert_eq!(read(dir.path(), "games/beta.toml"), beta);"; crates/mu-cli/tests/world_rename.rs:693 — "kept_out(&into_game(beta).await, "port");" |  | 6 |
| A rename moves the item that the server made | MET | crates/mu-server/src/store/rename.rs:375 — "let reference = self.store_item(plan, &item).await?;"; crates/mu-server/src/store/rename.rs:591 — "&& let Err(error) = self.secrets.delete(&reference, old).await"; crates/mu-cli/tests/world_rename.rs:917 — "logs_in_with(&mut session, "beta/bryn").await;"; crates/mu-cli/tests/world_rename.rs:945 — "matches!((create, delete), (Some(create), Some(delete)) if create < delete)," |  | 6 |
| A rename keeps a reference that the server did not make | PARTIAL | crates/mu-server/src/store/rename.rs:322 — ".map_err(\|error\| named(&error))?"; crates/mu-cli/tests/world_rename.rs:964 — "assert_eq!(read(dir.path(), "characters/alpha/bryn.toml"), character);"; crates/mu-server/tests/store.rs:1721 — "keychain.get("mu", "alpha/aria").is_err()," | The sentence 'WHEN the server did not make the secret item of `<old>`, the character file of `<new>` SHALL hold the same reference.' fails for an op:// item of the player whose owner check errors, such as on a server whose token cannot be read: made_item turns the owns error into a refusal, and no file of <new> is written (ver-1). The env and Keychain scenarios hold and their tests check them. | 6 |
| A rename gives the layout entries the new key | MET | crates/mu-server/src/write.rs:170 — "let had_new = entries.contains_key(new) && entries.remove(new).is_some();"; crates/mu-server/src/store/rename.rs:811 — "write::move_key(text, WORLD_LAYOUTS, old.as_str(), new.as_str()).map_err(refused)?;"; crates/mu-cli/tests/world_rename.rs:1023 — "assert!(read(dir.path(), "clients/global.toml").contains("# the layouts of the worlds\\n"));"; crates/mu-cli/tests/world_rename.rs:1066 — "assert_eq!(global, "[world-layouts]\\n\\"alpha/bryn\\" = \\"bare\\"\\n");"; crates/mu-server/tests/store.rs:1760 — "Some("echo = \\"on\\"\\n# my layouts\\n[world-layouts]\\n")" |  | 6 |
| A rename keeps the history of the world | MET | crates/mu-server/src/store/rename.rs:447 — "journal.rename_world(&old, &new).map_err(\|error\| {"; crates/mu-core/src/journal/file.rs:1152 — ""UPDATE worlds SET name = ?1 WHERE key = ?2","; crates/mu-cli/tests/world_rename.rs:781 — "assert_eq!(moved, [("beta/bryn", before.seq, before.id.as_str())]);"; crates/mu-cli/tests/world_rename.rs:809 — "(vec!["after"], vec!["before"])" |  | 6 |
| A rename refuses a world that is not disconnected | MET | crates/mu-server/src/store/rename.rs:254 — "if leaves && up(old) {"; crates/mu-server/src/store/rename.rs:850 — "if up {"; crates/mu-cli/tests/world_rename.rs:262 — "exits_naming(&output, 1, &["alpha/aria", "disconnect"]);"; crates/mu-cli/tests/world_rename.rs:281 — "exits_naming(&output, 1, &["alpha/aria", "disconnect"]);" |  | 6 |
| A rename refuses a world that it cannot move | MET | crates/mu-server/src/store/rename.rs:667 — "Ok(found) if found.file_type().is_symlink() => Err(WriteError::Refused(format!("; crates/mu-server/src/store/rename.rs:257 — "if self.store.fake_worlds.contains(old) {"; crates/mu-cli/tests/world_rename.rs:347 — "exits_naming(&output, 1, &["characters/alpha/aria.toml", "symbolic link"]);"; crates/mu-cli/tests/world_rename.rs:395 — "exits_naming(&output, 1, &["scripts/games/alpha", "symbolic link"]);" |  | 6 |
| A rename refuses an id that it cannot take | MET | crates/mu-server/src/store/rename.rs:845 — "if there(&character)? \|\| snapshot.get(&character).is_some() {"; crates/mu-server/src/store/rename.rs:731 — "free(root, &scripts.to)?;"; crates/mu-server/src/service.rs:1119 — "ConnectError::invalid_argument(format!("{}: {error}", shown(text)))"; crates/mu-cli/tests/world_rename.rs:430 — "exits_naming(&output, 1, &["characters/alpha/bryn.toml"]);"; crates/mu-server/tests/store.rs:1601 — "assert_eq!(tree(dir.path()), before, "{:?}", refusal.ids);" |  | 6 |
| A rename refuses an id that the journal knows | MET | crates/mu-server/src/store/rename.rs:290 — "blocking(move \|\| match journal.read_world(&new, Seq(1), 1) {"; crates/mu-cli/tests/world_rename.rs:834 — "exits_naming(&output, 1, &["alpha/bryn", "history"]);" |  | 6 |
| A rename refuses a server that cannot do it | PARTIAL | crates/mu-server/src/service.rs:1125 — "if self.portal.is_held() {"; crates/mu-server/src/store/rename.rs:326 — "if self.secrets.store_kind().is_none() {"; crates/mu-server/src/store/rename.rs:331 — "let password = load_password(self.secrets.as_ref(), reference)"; crates/mu-server/tests/host.rs:780 — "assert_eq!(error.code, connectrpc::ErrorCode::FailedPrecondition);"; crates/mu-cli/tests/world_rename.rs:564 — "op_state(bin.path(), \|state\| state["fail_commands"] = json!(["read"]));"; specs/world-rename/spec.md > Scenario: A password that the server cannot read — "a fake `op` that fails each `item get`" | The code holds the sentence and each scenario: the handler refuses a held server with failed_precondition, made_item refuses no store and a failed read before the first write, and an owns error is refused with the reference (rename.rs:318-322). But the scenario 'A password that the server cannot read' has no test of its own input. Its GIVEN is a fake op that fails each item get. The only test (world_rename.rs:564) now fails read and lets item get pass, so the refusal of a failed owns check is untested: if rename.rs:322 mapped an owns error to Ok(false), the scenario's rename would keep the op:// reference and exit 0, and every test would still pass. Fix one of the two: change the GIVEN of the scenario to a fake op that fails each read, which is what the test and the sentence 'cannot read the password' describe, or add a test with fail_commands ["item get"] that asserts the THEN of the scenario. | 6 |
| A failed step undoes the steps before it | MET | crates/mu-server/src/store/rename.rs:184 — "let left = rename.undo(&root, undo).await;"; crates/mu-server/src/store/rename.rs:477 — "for step in undo.into_iter().rev() {"; crates/mu-server/src/store/rename.rs:209 — ""{old}: the rename failed at the step that {}: {reason}","; crates/mu-cli/tests/world_rename.rs:1109 — "exits_naming(&output, 1, &["clients/global.toml"]);"; crates/mu-cli/tests/world_rename.rs:1150 — "&["clients/global.toml", "op://MUSH/new456/password"],"; crates/mu-server/tests/store.rs:1684 — "assert_eq!(tree(dir.path()), before);" |  | 6 |
| A rename that the server cannot finish exits with status 1 | MET | crates/mu-server/src/store/rename.rs:591 — "&& let Err(error) = self.secrets.delete(&reference, old).await"; crates/mu-cli/src/world.rs:352 — "finished(crate::print("world", &lines), &reply.failures)"; crates/mu-cli/tests/world_rename.rs:987 — "exits_naming(&output, 1, &["op://MUSH/abc123/password"]);"; crates/mu-cli/tests/world_rename.rs:988 — "assert_eq!(stdout(&output), "alpha/aria: renamed to alpha/bryn\\n");" |  | 6 |
| A rename applies only its own world | MET | crates/mu-server/src/store/worlds.rs:405 — "let Some(world) = load.worlds().iter().find(\|world\| world.id == *id) else {"; crates/mu-server/src/store/rename.rs:344 — "let done = WorldEdit::Remove(self.old.clone())"; crates/mu-cli/tests/world_rename.rs:1166 — "assert_eq!(ids(&server).await, ["alpha/bryn"]);"; crates/mu-cli/tests/world_rename.rs:1168 — "assert_eq!(ids(&server).await, ["alpha/bryn", "gamma/gil"]);" |  | 6 |
| The rename verb follows the rules of the world verbs | MET | crates/mu-cli/src/world.rs:99 — "new: WorldId,"; crates/mu-cli/src/world.rs:339 — "let reply = store_reached(bootstrap, async \|client\| {"; crates/mu-cli/tests/world_rename.rs:204 — "exits_naming(&output, 1, &[socket_dir.to_str().unwrap(), "755"]);"; crates/mu-cli/tests/world_rename.rs:236 — "assert_eq!(listed, ["alpha/bryn"]);"; crates/mu-cli/tests/world_rename.rs:242 — "exits_naming(&output, 2, &["Alpha/Bryn"]);" |  | 6 |
| An attached client follows a rename | MET | crates/mu-server/src/store/rename.rs:587 — ".apply_added(applied, self.portal, self.recipe, new, kept)"; crates/mu-cli/tests/client.rs:4975 — "top.contains("alpha/ann") && top.contains("beta/bryn") && !top.contains("alpha/aria")" |  | 6 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A saved layout leaves the worlds | crates/mu-cli/tests/world_reload.rs: a_write_applies_no_world | covered | pass | 6 |
| A world write leaves the other worlds | crates/mu-cli/tests/world_reload.rs: a_world_write_leaves_the_other_worlds | covered | pass | 6 |
| A rename leaves the other worlds | crates/mu-cli/tests/world_rename.rs: another_new_file_waits_for_the_reload | covered | pass | 6 |
| The keys of two worlds | crates/mu-cli/tests/journal.rs: the_keys_of_two_worlds | covered | pass | 6 |
| A key outlives a restart | crates/mu-cli/tests/journal.rs: a_key_outlives_a_restart | covered | pass | 6 |
| A read under the new id | crates/mu-core/src/journal/contract.rs: a_read_under_the_new_id (FileJournal and MemoryJournal) | covered | pass | 6 |
| The old id starts again | crates/mu-core/src/journal/contract.rs: the_old_id_starts_again (FileJournal and MemoryJournal) | covered | pass | 6 |
| An id with events is refused | crates/mu-core/src/journal/contract.rs: an_id_with_events_is_refused (FileJournal and MemoryJournal) | covered | pass | 6 |
| An id with events is refused for a world with no event | crates/mu-core/src/journal/contract.rs: a_world_with_no_event_into_an_id_with_events_is_refused (FileJournal and MemoryJournal) | covered | pass | 6 |
| An append under the new id | crates/mu-core/src/journal/contract.rs: an_append_under_the_new_id_after_a_rename (FileJournal and MemoryJournal) | covered | pass | 6 |
| A world with no event | crates/mu-core/src/journal/contract.rs: a_world_with_no_event_renames (FileJournal and MemoryJournal) | covered | pass | 6 |
| A rename outlives a reopen | crates/mu-core/src/journal/file.rs: a_rename_outlives_a_reopen | covered | pass | 6 |
| A rename changes no hash | crates/mu-cli/tests/world_rename.rs: a_rename_changes_no_hash | covered | pass | 6 |
| A test recomputes the chain | crates/mu-cli/tests/journal.rs: a_test_recomputes_the_chain | covered | pass | 6 |
| A file that is not a journal fails the check | crates/mu-cli/tests/journal.rs: the_check_of_a_restart_reads_the_file | covered | pass | 6 |
| A missing directory passes the check | crates/mu-cli/tests/journal.rs: a_missing_directory_passes_the_check | covered | pass | 6 |
| An older format passes the check | crates/mu-cli/tests/journal.rs: an_older_format_passes_the_check | covered | pass | 6 |
| A later format fails the check | crates/mu-cli/tests/journal.rs: a_later_format_fails_the_check | covered | pass | 6 |
| A restore of a version 1 backup | crates/mu-cli/tests/journal_backup.rs: a_restore_of_a_version_1_backup | covered | pass | 6 |
| A backup of the restored journal has the version 2 | crates/mu-cli/tests/journal_backup.rs: a_backup_of_the_restored_journal_has_the_version_2 | covered | pass | 6 |
| A changed text in a version 1 backup | crates/mu-cli/tests/journal_backup.rs: a_changed_text_in_a_version_1_backup | covered | pass | 6 |
| The header of a backup | crates/mu-cli/tests/journal_backup.rs: the_header_names_the_journal | covered | pass | 6 |
| The time of an event | crates/mu-cli/src/backup_format.rs: the_time_is_a_string | covered | pass | 6 |
| A rename during a backup | crates/mu-server/src/backup.rs: a_rename_between_two_pages_keeps_the_first_name | covered | pass | 6 |
| The world of an event after a rename | crates/mu-cli/tests/journal_backup.rs: the_world_of_an_event_after_a_rename | covered | pass | 6 |
| A backup matches its schema | crates/mu-cli/tests/journal_backup.rs: a_backup_matches_its_schema; crates/mu-cli/src/backup_format.rs: each_kind_and_source_matches_the_schema | covered | pass | 6 |
| The journal goes on after a restore | crates/mu-cli/tests/journal_backup.rs: the_journal_goes_on_after_a_restore | covered | pass | 6 |
| A restored world keeps its key | crates/mu-cli/tests/journal_backup.rs: a_restored_world_keeps_its_key | covered | pass | 6 |
| A changed text | crates/mu-cli/tests/journal_backup.rs: a_changed_text_names_its_line | covered | pass | 6 |
| A backup that ends early | crates/mu-cli/tests/journal_backup.rs: a_backup_that_ends_early_fails | covered | pass | 6 |
| A later version | crates/mu-cli/tests/journal_backup.rs: a_later_version_names_line_1 | covered | pass | 6 |
| A line that is not JSON | crates/mu-cli/tests/journal_backup.rs: a_line_that_is_not_json_names_its_line | covered | pass | 6 |
| A version 2 line with no world key | crates/mu-cli/tests/journal_backup.rs: a_version_2_line_without_a_world_key_is_refused; crates/mu-cli/src/backup_format.rs: a_version_2_line_without_a_world_key_is_refused | covered | pass | 6 |
| A version 1 line with a world key | crates/mu-cli/tests/journal_backup.rs: a_version_1_line_with_a_world_key_is_refused; crates/mu-cli/src/backup_format.rs: a_version_1_line_with_a_world_key_is_refused | covered | pass | 6 |
| A key with two world ids | crates/mu-cli/tests/journal_backup.rs: a_key_with_two_world_ids_is_refused | covered | pass | 6 |
| A journal of the format 1 | crates/mu-cli/tests/journal_migration.rs: a_journal_of_the_format_1_opens | covered | pass | 6 |
| The journal goes on after a migration | crates/mu-cli/tests/journal_migration.rs: the_journal_goes_on_after_a_migration | covered | pass | 6 |
| An empty journal of the format 1 | crates/mu-cli/tests/journal_migration.rs: an_empty_journal_of_the_format_1_opens | covered | pass | 6 |
| A changed event in a format 1 file | crates/mu-cli/tests/journal_migration.rs: a_changed_event_stops_the_migration | covered | pass | 6 |
| The copy of a migration | crates/mu-cli/tests/journal_migration.rs: the_copy_of_a_migration | covered | pass | 6 |
| The copy outlives a restart | crates/mu-cli/tests/journal_migration.rs: the_copy_outlives_a_restart | covered | pass | 6 |
| A copy of another journal | crates/mu-cli/tests/journal_migration.rs: a_copy_of_another_journal_stops_the_start | covered | pass | 6 |
| An equal copy of an earlier try | crates/mu-cli/tests/journal_migration.rs: an_equal_copy_of_an_earlier_try | covered | pass | 6 |
| A file of an earlier try | crates/mu-cli/tests/journal_migration.rs: a_file_of_an_earlier_try_is_removed | covered | pass | 6 |
| A migration that fails on the new file | crates/mu-cli/tests/journal_migration.rs: a_migration_that_fails_on_the_new_file_keeps_the_old_file | covered | pass | 6 |
| A directory that takes no new file | crates/mu-cli/tests/journal_migration.rs: a_directory_that_takes_no_new_file | covered | pass | 6 |
| The line of a migration | crates/mu-cli/tests/journal_migration.rs: the_line_of_a_migration | covered | pass | 6 |
| No line for a current file | crates/mu-cli/tests/journal_migration.rs: no_line_for_a_current_file | covered | pass | 6 |
| A journal of the format 3 | crates/mu-cli/tests/journal_migration.rs: a_journal_of_a_later_format_stops_the_start | covered | pass | 6 |
| The span of a migration | crates/mu-cli/tests/telemetry.rs: span_of_a_migration | partial | pass | 6 |
| No span for a current file | crates/mu-cli/tests/telemetry.rs: no_migration_span_for_a_current_file | covered | pass | 6 |
| Rename the character part | crates/mu-cli/tests/world_rename.rs: rename_the_character_part | covered | pass | 6 |
| A renamed world with autoconnect connects | crates/mu-cli/tests/world_rename.rs: a_renamed_world_with_autoconnect_connects | covered | pass | 6 |
| Rename a world with scripts | crates/mu-cli/tests/world_rename.rs: rename_a_world_with_scripts | covered | pass | 6 |
| Rename into a new game | crates/mu-cli/tests/world_rename.rs: rename_into_a_new_game | covered | pass | 6 |
| The old game stays | crates/mu-cli/tests/world_rename.rs: the_old_game_stays | covered | pass | 6 |
| A game with the same host | crates/mu-cli/tests/world_rename.rs: a_game_with_the_same_host | covered | pass | 6 |
| A game with another host | crates/mu-cli/tests/world_rename.rs: a_game_with_another_host_is_refused | covered | pass | 6 |
| A game with another port | crates/mu-cli/tests/world_rename.rs: a_game_with_another_port_is_refused | covered | pass | 6 |
| A game with another TLS value | crates/mu-cli/tests/world_rename.rs: a_game_with_another_tls_is_refused | covered | pass | 6 |
| A Keychain item moves | crates/mu-cli/tests/world_rename.rs: a_keychain_item_moves | covered | pass | 6 |
| A 1Password item moves | crates/mu-cli/tests/world_rename.rs: a_onepassword_item_moves | covered | pass | 6 |
| An env reference | crates/mu-cli/tests/world_rename.rs: an_env_reference_stays | covered | pass | 6 |
| A Keychain item of the user | crates/mu-cli/tests/world_rename.rs: a_keychain_item_of_the_user_stays; crates/mu-server/tests/store.rs: a_rename_keeps_a_keychain_item_of_the_user | covered | pass | 6 |
| A world entry gets the new key | crates/mu-cli/tests/world_rename.rs: a_world_entry_gets_the_new_key | covered | pass | 6 |
| An entry of each layer | crates/mu-cli/tests/world_rename.rs: an_entry_of_each_layer_moves | covered | pass | 6 |
| An old entry of the new id | crates/mu-cli/tests/world_rename.rs: an_old_entry_of_the_new_id_is_replaced | covered | pass | 6 |
| A layer file that is not TOML | crates/mu-cli/tests/world_rename.rs: a_layer_file_that_is_not_toml_is_refused | covered | pass | 6 |
| The history follows the new id | crates/mu-cli/tests/world_rename.rs: the_history_follows_the_new_id | covered | pass | 6 |
| The history outlives a restart | crates/mu-cli/tests/world_rename.rs: the_history_outlives_a_restart | covered | pass | 6 |
| A new world with the old id starts with no history | crates/mu-cli/tests/world_rename.rs: a_new_world_with_the_old_id_has_no_history | covered | pass | 6 |
| A memory journal keeps the history | crates/mu-cli/tests/world_rename.rs: a_memory_journal_keeps_the_history | covered | pass | 6 |
| A connected world | crates/mu-cli/tests/world_rename.rs: a_connected_world_is_refused | covered | pass | 6 |
| A world that waits for its disconnect | crates/mu-cli/tests/world_rename.rs: a_world_that_waits_for_its_disconnect_is_refused | covered | pass | 6 |
| A world that reconnects | crates/mu-cli/tests/world_rename.rs: a_world_that_reconnects_is_refused | covered | pass | 6 |
| An unknown world | crates/mu-cli/tests/world_rename.rs: an_unknown_world_is_refused | covered | pass | 6 |
| A fake world | crates/mu-cli/tests/world_rename.rs: a_fake_world_is_refused | covered | pass | 6 |
| A linked character file | crates/mu-cli/tests/world_rename.rs: a_linked_character_file_is_refused | covered | pass | 6 |
| A linked game file | crates/mu-cli/tests/world_rename.rs: a_linked_game_file_is_refused | covered | pass | 6 |
| A linked scripts directory of the game | crates/mu-cli/tests/world_rename.rs: a_linked_game_scripts_directory_is_refused | covered | pass | 6 |
| A linked scripts directory | crates/mu-cli/tests/world_rename.rs: a_linked_scripts_directory_is_refused | covered | pass | 6 |
| The same id | crates/mu-cli/tests/world_rename.rs: the_same_id_is_refused; crates/mu-server/tests/store.rs: a_refused_rename_changes_nothing | covered | pass | 6 |
| A world that exists | crates/mu-cli/tests/world_rename.rs: a_world_that_exists_is_refused | covered | pass | 6 |
| A file that waits for a reload | crates/mu-cli/tests/world_rename.rs: a_file_that_waits_for_a_reload_is_refused | covered | pass | 6 |
| Scripts at the new path | crates/mu-cli/tests/world_rename.rs: scripts_at_the_new_path_are_refused | covered | pass | 6 |
| The API refuses a bad id | crates/mu-cli/tests/world_rename.rs: the_api_refuses_a_bad_id | covered | pass | 6 |
| The history of a removed world | crates/mu-cli/tests/world_rename.rs: the_history_of_a_removed_world_is_refused | covered | pass | 6 |
| A server that waits for a restore | crates/mu-cli/tests/world_rename.rs: a_server_that_waits_for_a_restore_refuses; crates/mu-server/tests/host.rs: a_rename_during_the_wait_is_failed_precondition | covered | pass | 6 |
| A server with no store for passwords | crates/mu-cli/tests/world_rename.rs: a_server_with_no_store_refuses_a_made_item; crates/mu-server/tests/store.rs: a_refused_rename_changes_nothing (no store case) | covered | pass | 6 |
| A password that the server cannot read | crates/mu-cli/tests/world_rename.rs: a_password_that_the_server_cannot_read_is_refused | partial | pass | 6 |
| A layer file that the server cannot write | crates/mu-cli/tests/world_rename.rs: a_failed_layer_write_undoes_the_rename | covered | pass | 6 |
| A journal that refuses the rename | crates/mu-server/tests/store.rs: a_journal_that_refuses_the_rename_undoes_the_files | covered | pass | 6 |
| An undo that fails | crates/mu-cli/tests/world_rename.rs: an_undo_that_fails_names_the_leftovers | covered | pass | 6 |
| An old item that the server cannot delete | crates/mu-cli/tests/world_rename.rs: an_old_item_that_stays_is_a_notice | covered | pass | 6 |
| Another new file waits for the reload | crates/mu-cli/tests/world_rename.rs: another_new_file_waits_for_the_reload | covered | pass | 6 |
| An open socket directory | crates/mu-cli/tests/world_rename.rs: an_open_socket_directory_is_refused | covered | pass | 6 |
| No server listens | crates/mu-cli/tests/world_rename.rs: no_server_listens | covered | pass | 6 |
| A bad id on the command line | crates/mu-cli/tests/world_rename.rs: a_bad_id_is_a_usage_error | covered | pass | 6 |
| A client sees the new id | crates/mu-cli/tests/client.rs: a_client_sees_the_new_id | covered | pass | 6 |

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
- exit 0: `bash /private/tmp/claude-501/s/452692363862/scratchpad/linux-test.sh /Volumes/Code/worktrees/mu-portal/feat-world-rename cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_server_with_no_store_refuses_a_made_item)'`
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
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_directory_that_does_not_sync_keeps_the_line)'`
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=an_entry_of_the_new_key_alone_is_removed_and_its_table_stays)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=autoconnect_world_connects_at_start)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_world_write_leaves_the_other_worlds)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_write_applies_no_world)'`
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_rename_keeps_a_keychain_item_of_the_user)'`
- exit 0: `rg -n '^verdict: approve' openspec/changes/world-rename/review.md`

## Dropped

None.

## Lens notes

- verify: The rename touches only the entries of <old> and <new> in applied: rename.rs removes <old> and apply_added inserts only the id it names, so a world file written by hand waits for the reload. The test another_new_file_waits_for_the_reload would fail if the rename applied every world, because its second assertion proves that gamma/gil resolves.
- verify: The test of the scenario 'A saved layout leaves the worlds' (a_write_applies_no_world, which existed before this change) writes characters/alpha/ann.toml instead of the files of beta/bryn. It still fails if a layout write applies the worlds, so the row is covered.
- verify: Completeness: only task 6.1 is open, and its only step is this review, so it gets no finding.
- verify: Waits: the rename and reload calls in another_new_file_waits_for_the_reload return after the store has applied the world under the reload lock, and ListWorlds then reads the engine. No wait depends on another component.
- verify: Batch 2 has no open-task finding: the only open task, 6.1, is the run of this review, which the exception of Completeness covers.
- verify: The prior rows R-4, R-6 and R-13 of this batch's requirements are resolved, and their fixes hold at head: FileJournal::rename_world refuses a new id with a row before it looks up the old id (file.rs:1142), a contract test appends under the new id after a rename (contract.rs:290), and another_format_is_refused and the_header_check_of_a_restart use the format 3 (file.rs:1809, file.rs:2201).
- verify: a_test_recomputes_the_chain encodes each row on its own from the columns of the file and calls no production hash function, so it is no tautology.
- verify: The waits of the_keys_of_two_worlds, a_key_outlives_a_restart and a_rename_changes_no_hash wait for an event on the stream, which the journal sends after its commit, or for the exit of the server process, before they read the file. So each read sees the committed rows.
- verify: D7 holds at head: StoredEvent.world_key = 13 and JournalHeader.version = 8 in portal.proto, the backup names each world from the map of the head, and the line reader gets the version of the header.
- verify: The integration tests of the scenarios 'A version 2 line with no world key' and 'A version 1 line with a world key' pass whether the CLI reader or the FileRestore refuses the line. The unit tests in backup_format.rs pin the CLI check. The server-side refusal (Mode::V1 with a key, Mode::V2 with none) has no test of its own, but no scenario asks for one.
- verify: a_changed_text_in_a_version_1_backup is not masked: without the link_v1 check of Rekey::next, the refusal comes from the last-hash check of finish, which names line 1, not line 4.
- verify: a_restore_of_a_version_1_backup compares the time only at millisecond precision, because the stream gives time_ms. The link_v1 check covers time_ns of each line, so a restore that changed the time would refuse the backup.
- verify: the_world_of_an_event_after_a_rename: the wait for DISCONNECTED follows client.disconnect, whose reply comes after the session records the Disconnected event (down() calls record_once before the command returns), so no disconnect event can land after the rename.
- verify: unlisted-edge: `mu journal backup` of this build against a server from before the version 2 writes a header of the version 1 and event lines with no world_key. Those lines match the version 1 schema, not the version 2 schema that the requirement names for each backup the build writes.
- verify: Step 2 of D4 checkpoints a non-empty -wal of the old file into the file before any later step can fail. A failure after that leaves a file whose bytes differ from the bytes before the run, though the database is the same. D4 says that the result counts as the old file as it was, so this is no defect of the requirement 'The new file takes the place of the journal only when it is complete'. Every fixture of the integration tests has an empty -wal.
- verify: migrate::migrate calls private(path) before the check of the old chain, so a refused format 1 file of the mode 0644 ends with the mode 0600. Its bytes stay. connect did the same before this change, and no scenario names the mode of a refused file.
- verify: The waits of the batch hold. start() waits for the serving line, and the open of the journal writes the migration line to the same stderr before it. holds() polls the last_seq of the server itself. The second start of a test waits for the exit of the first server, which frees the lock.
- verify: The prior rows R-7, R-8, R-31 and R-35 are fixed at head. a_directory_that_takes_no_new_file now reaches the write of j.db.new. a_format_1_file_with_a_wal_migrates_each_event covers the -wal. a_journal_of_the_format_1_opens checks that the inode changed. a_changed_event_stops_the_migration matches only the text of OpenError::Chain, which differs from the text of OpenError::Migration.
- verify: I4, I5 and I6 name migrate.rs, which holds the check of each one. Their tests exist at head.
- verify: D14: telemetry starts in crates/mu-cli/src/server.rs (subscriber().try_init() at line 296) before open_journal at line 413, as the decision says. decisions/telemetry.md has the Names row and the error status.
- verify: I11 holds: the step 9 notice and the directory sync notice are emitted after span.in_scope returns (migrate.rs 210-219), and nothing inside migrate() emits a tracing event. The OpenTelemetry layer takes only the targets of the mu crates (pipeline.rs 262), and no LogTracer bridges the log records of rusqlite_migration, so no library log line reaches the span.
- verify: The error status: migrate.rs 203 records otel.status_code ERROR, and span_of_a_migration_that_fails (telemetry.rs 897) asserts StatusCode::Error. A verification run that selects test(migration) on the telemetry tests exited 0.
- verify: span_of_a_migration would catch a path in the span: it checks the attributes and the events for 'j.db' and for 'Welcome', which is text in the fixture (journal-backup-v1.jsonl line 2 shows 'Welcome, aria.').
- verify: Waits: the collector logs each request before it answers (collector.rs 247), and stop() waits for the server to exit before the test reads the spans. That order proves the export happened.
- verify: The waits of the new tests of this batch prove their state: server.up and in_state poll ListWorlds of the server, support::connected waits in the fake game for its count of connections, and records() waits for the input event and the disconnected state before the rename. A world that waits for its disconnect stays connected, because RemovedAfterDisconnect keeps it until the user disconnects it.
- verify: The test of the journal check (the_history_of_a_removed_world_is_refused) is not masked by the journal rename of S7. Without check 12 the undo path refuses too, but JournalError::WorldHasEvents says 'the journal holds events of the world', with no 'history', so the assertion fails.
- verify: unlisted-edge: a file (not a directory) at scripts/characters/<new game> or at scripts/games is not checked before the first write. The step then fails and the undo runs, so the rename fails with WriteError::Failed after S1 to S4, not with a refusal before the first write.
- verify: The scenario 'A Keychain item of the user' needs two tests together: the binary test checks the character file and no item mu/alpha/bryn, and the store test a_rename_keeps_a_keychain_item_of_the_user checks that the item games/aria stays.
- verify: R-26 is gone: a_password_that_the_server_cannot_read_is_refused now fails op read, so the owns check passes and load_password of check 13 is reached. The same fix left the GIVEN of the spec scenario on item get, which is the reason of the PARTIAL grade above.
- verify: The undo of S1 (add_again) logs a failed add and adds nothing to the leftovers. The sentence asks only for paths and references, so this is no defect.
- verify: The waits of the batch were read: server.up and support::connected wait on ListWorlds and on the connection count of the fake game, in_state waits on the engine state, and wait_top waits on the rendered top row of the client. No order that fails with correct code was found.
- verify: a_server_with_no_store_refuses_a_made_item is cfg(not(target_os = "macos")); its run passed through the Linux script, and a_refused_rename_changes_nothing covers the same refusal on each platform.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: An event line holds each field of the event"],"`world` SHALL be the id that the world has at the start of the backup."] | resolved | resolved in round 3 from fixed e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | No decision makes the world of a backup line the id at the start of the backup. D7 reads the current name with each page, and the backup reads its pages lazily, so a rename during a backup gives one key two names, and the restore of that backup refuses it. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-rename/spec.md","Requirement: A rename refuses a server that cannot do it"],"WHILE the server waits for a restore, a `RenameWorld` call SHALL fail with `failed_precondition`."] | resolved | resolved in round 3 from fixed e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | D9 puts the refusal of a server that waits for a restore in the store, and a store refusal maps to invalid_argument. No decision gives the failed_precondition status that the requirement names. |
| R-3 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"`rusqlite` goes back from 0.44 to 0.43, because `rusqlite_migration` 2.9.0 needs `rusqlite` 0.43. A Renovate rule holds it there."] | resolved | resolved in round 3 from fixed e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  | severity? suggestion 0.63 | The item of What Changes for the rusqlite pin and the Renovate rule has no requirement. D3 and task 1.1 build it, but the intent map has no requirement to name for it. |
| R-4 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Requirement: The journal gives the history of a world a new id"],"IF the journal holds an event under the id `<new>`, THEN the rename SHALL fail and change nothing."] | resolved | resolved in round 3 from fixed e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  | severity? blocker 0.71 | The journal rename of an old id with no event into a new id that holds events has no test. FileJournal updates zero rows of `worlds` there, so UNIQUE never fires and the no-event success path lets the rename through, while MemoryJournal refuses it. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["path","crates/mu-cli/src/backup_format.rs",279] | resolved | resolved in round 3 from fixed e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | The unit test `a_later_version_is_refused` asserts that version 2 is refused. Version 2 becomes the written and read version, and task 4.2 moves only the integration test `a_later_version_names_line_1` to 3. |
| R-6 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/event-journal/spec.md","Requirement: Each world of the file has a world key"],"The key of a world SHALL never change."] | resolved | resolved in round 3 from fixed e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | No test appends under the new id after a rename. If the name map of `Inner` keeps the old name, the next append for <new> makes a second row with the same name and fails on UNIQUE, or forks the key. |
| R-7 | 1 | 5 | blocker | in-change | false-test | ["artifact",["design.md","Invariants"],"I4: A migration changes the journal file only by the last rename, after the new chain passed its check."] | resolved | resolved in round 5 from fixed da8f64be5008d45bdd35be7cb1f164d95a2d890a | 4 |  | severity? should-fix 0.73 | The I4 test cannot fail for a migration that writes in place. In a directory of mode 0500, step 1 cannot open the WAL-mode file, so the run ends before steps 5 to 8. A probe of a WAL file in a 0500 directory failed with `attempt to write a readonly database`. |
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
| R-20 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","6. Review and the checks of the workspace"],"- [ ] 6.2 Make sure that every check of the workspace passes. Verify with `mise run check`. Covers: none"] | resolved | resolved in round 4 from fixed 59ee07bb1ed66d68a53d19d7baae68f25d263f12 | 3 |  | severity? should-fix 0.72 | ver-1.1: Task 6.2 is not done in tasks.md, although its verification command `mise run check` exited 0 in the verification runs. Its step is not this review or the archive, so the exception does not cover it.; ver-2.1: Task 6.2 is not done in tasks.md. Its step is the run of mise run check, not this review. The controller's run of mise run check exited 0, so only the box stays open. |
| R-21 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/telemetry/spec.md","Requirement: A span for a migration of the journal"],"The span SHALL NOT carry the path of the file or the text of an event."] | resolved | resolved in round 4 from fixed 34b891607bb2c95751f8cce6ecb18fc47a167f9d | 3 |  | severity? should-fix 0.72 | The journal.migration span carries the path of the journal file. migrate::run emits the stderr notice of step 9 through tracing::warn! while the span is still entered. The OpenTelemetry layer takes mu_core events and adds each one to the current span as a span event. The message becomes the event name, and that message holds path.display(). So a migration of <dir>/j.db exports a span with an event named 'the journal <dir>/j.db moved from format 1 to format 2, ...'. This also leaves I11 unenforced in migrate.rs. The test checks only span.attributes, not span.events, so it passes. |
| R-22 | 3 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-server/src/write.rs",201] | resolved | resolved in round 4 from fixed 07fc1ebcc61137dac3207381a673155762a6c47e | 3 |  | severity? should-fix 0.68 | move_key removes the table [world-layouts] when the rename empties it. The header line goes, and so does each comment line above it, because toml_edit keeps those comments in the decor of the table. Example: a file `# my layouts\\n[world-layouts]\\n"alpha/bryn" = "wide"\\n` renamed from alpha/aria to alpha/bryn becomes an empty text, and the comment line is lost. The requirement says each other line of a file stays. |
| R-23 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/world_rename.rs",192] | resolved | resolved in round 4 from fixed ce9d170c2c7403249577014fe963f8189fcc2245 | 3 |  | severity? should-fix 0.72 | a_renamed_world_with_autoconnect_connects reads game.connects() right after server.up. up waits for the server process to report CONNECTED. The fake game records a connection in its accept task, in the test runtime, which is another component. The test fails with correct code in this order: the server connects and answers ListWorlds with CONNECTED. The test thread then wakes once for both the listener and the reply, the up future runs first and returns, and connects() reads 1 before the accept task pushed the second connection. |
| R-24 | 3 | 4 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I7: A rename writes nothing before each check of D9 passed. Enforced: crates/mu-server/src/store/worlds.rs."] | resolved | resolved in round 4 from fixed 59ee07bb1ed66d68a53d19d7baae68f25d263f12 | 3 |  | severity? should-fix 0.78 | ver-5.3: I7 names crates/mu-server/src/store/worlds.rs as its Enforced path, but worlds.rs holds no rename code. The checks before the first write are in crates/mu-server/src/store/rename.rs: engine_checks, plan, made_item, and then retire and steps.; ver-6.5: I7 names crates/mu-server/src/store/worlds.rs as its Enforced path. The checks that run before the first write (engine_checks, plan, made_item) are in crates/mu-server/src/store/rename.rs. |
| R-25 | 3 | 4 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I10: A rename never deletes a secret item that the server did not make. Enforced: crates/mu-server/src/store/worlds.rs."] | resolved | resolved in round 4 from fixed 59ee07bb1ed66d68a53d19d7baae68f25d263f12 | 3 |  |  | I10 names crates/mu-server/src/store/worlds.rs as its Enforced path. The rule that a rename never deletes an item that the server did not make is enforced by the owns check in crates/mu-server/src/store/rename.rs, and by the owned check of delete_item in crates/mu-server/src/secrets.rs. |
| R-26 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/world_rename.rs",563] | resolved | resolved in round 4 from fixed ce9d170c2c7403249577014fe963f8189fcc2245 | 3 |  | severity? should-fix 0.73 | The only test of the scenario 'A password that the server cannot read' makes the fake op fail `item get`. The earlier `owns` call already runs `op item get` for an op:// reference and refuses the rename, so the password read of check 13 (`load_password`, which runs `op read`) is never reached. If that read moved after the first write or were dropped, the test would still pass. |
| R-27 | 3 | 4 | blocker | in-change | unmet-requirement | ["path","openspec/changes/world-rename/tasks.md",50] | resolved | resolved in round 4 from fixed 59ee07bb1ed66d68a53d19d7baae68f25d263f12 | 3 |  |  | Task 6.2 is not done in tasks.md. The verification run of `mise run check` exited 0, but the box is open. |
| R-28 | 3 | 4 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I8: A failed step from S1 to S7 leaves the world `<old>` as it was, or the error names each leftover. Enforced: crates/mu-server/src/store/worlds.rs."] | resolved | resolved in round 4 from fixed 59ee07bb1ed66d68a53d19d7baae68f25d263f12 | 3 |  | severity? should-fix 0.63 | I8 names crates/mu-server/src/store/worlds.rs as its Enforced path. The undo list and the error that names each leftover are in crates/mu-server/src/store/rename.rs, and worlds.rs has no rename code. |
| R-29 | 3 | 4 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I9: The journal rename is the last step that can fail with an undo. Enforced: crates/mu-server/src/store/worlds.rs."] | resolved | resolved in round 4 from fixed 59ee07bb1ed66d68a53d19d7baae68f25d263f12 | 3 |  | scope? deviates-design 0.76 | I9 names crates/mu-server/src/store/worlds.rs as its Enforced path. The order of steps that puts the journal rename last is in crates/mu-server/src/store/rename.rs. |
| R-30 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","verification-failed"],"A server with no store for passwords: crates/mu-server/tests/store.rs: a_refused_rename_changes_nothing (no store case); crates/mu-cli/tests/world_rename.rs: a_server_with_no_store_refuses_a_made_item"] | refuted | The test a_server_with_no_store_refuses_a_made_item is compiled out on macOS, where the first run took place, so that run collected no test. The same nextest command in a Linux container (rust:1-bookworm, aarch64) at the commit 9b9ae830 ran 1 test and it passed. The store test a_refused_rename_changes_nothing covers the same refusal on each platform. |  | operator override |  | covered row 'A server with no store for passwords' failed its verification run |
| R-31 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The new file takes the place of the journal only when it is complete"] | resolved | resolved in round 4 from fixed ce9d170c2c7403249577014fe963f8189fcc2245 | 3 |  |  | the requirement 'The new file takes the place of the journal only when it is complete' is PARTIAL: The code writes beside the file, checks the new chain and swaps last. The tests do not prove 'The server SHALL write the migrated journal to another path beside the journal file'. The only test of 'A migration that fails on the new file' also passes for an in-place migration, because the transaction rolls back (ver-1). The only test of 'A directory that takes no new file' fails at step 1 and never reaches the write of j.db.new (ver-2). |
| R-32 | 3 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A span for a migration of the journal"] | resolved | resolved in round 4 from fixed 34b891607bb2c95751f8cce6ecb18fc47a167f9d | 3 |  |  | the requirement 'A span for a migration of the journal' is PARTIAL: The code breaks 'The span SHALL NOT carry the path of the file or the text of an event.' Input: a format 1 file at <dir>/j.db with export on. The exported span has a span event whose name is the step 9 notice, and that notice holds <dir>/j.db (ver-1). Both scenarios hold and have tests that fail without their behavior. |
| R-33 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A rename gives the layout entries the new key"] | resolved | resolved in round 4 from fixed 07fc1ebcc61137dac3207381a673155762a6c47e | 3 |  |  | the requirement 'A rename gives the layout entries the new key' is PARTIAL: "Each other line of a file SHALL stay." A layer file `# my layouts\\n[world-layouts]\\n"alpha/bryn" = "wide"\\n`, renamed from alpha/aria to alpha/bryn, loses the comment line and the header line, because move_key removes the emptied table (ver-1). The four scenarios hold, and their tests check them. |
| R-34 | 3 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A rename refuses a server that cannot do it"] | resolved | resolved in round 4 from fixed ce9d170c2c7403249577014fe963f8189fcc2245 | 3 |  |  | the requirement 'A rename refuses a server that cannot do it' is PARTIAL: The scenario 'A password that the server cannot read' has one test, and that test is masked (ver-1). The fake op fails item get, so owns refuses first and the password read of check 13 never runs. The code holds the sentence, but no test proves that the read refuses before the first write. |
| R-35 | 4 | 5 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/journal_migration.rs",321] | resolved | resolved in round 5 from fixed 05e3baaaa5a182ff4299fd01c85a198cca361fb9 | 4 |  | severity? should-fix 0.62 | a_changed_event_stops_the_migration still passes if the check of the old chain (step 1 of D4) is removed. The M2 hook checks each row with link_v1 through Rekey::next and fails with 'the hash chain breaks at event 3'. to_latest wraps that error with the journal path. The run then removes j.db.new and makes no copy, so stderr still holds <dir>/j.db and 'event 3', the exit is 1, and j.db keeps its bytes. Only the unit test a_migration_of_a_changed_event_writes_nothing, which matches OpenError::Chain, tells the two apart. |
| R-36 | 6 | 6 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-rename/spec.md","Requirement: A rename keeps a reference that the server did not make"],"WHEN the server did not make the secret item of `<old>`, the character file of `<new>` SHALL hold the same reference."] | fixed | 9e8daf675c92643e5e48eaabeb9e13f608f6099c | 6 |  |  | A rename refuses a world whose reference is a 1Password item of the player, whenever the owner check cannot run. made_item calls owns, which for every op:// reference reads the token of the service account and runs `op item get`; any error of that call becomes a WriteError::Refused. Input: the world alpha/aria with an op:// reference to an item in a vault of the player, on a server whose token cannot be read, or whose service account cannot see that vault. The rename fails with the error of the reference, and characters/alpha/bryn.toml is never written, although the requirement says the new file holds the same reference. The proposal lists no such refusal: it refuses only an item that the server must move and cannot read. mu world remove treats the same owns error as a notice and goes on (delete_made_item). |
| R-37 | 6 | 6 | should-fix | in-change | drift | ["artifact",["design.md","D4: A migration writes beside the journal file and swaps last"],"8. Rename `<file>.new` over `<file>` and sync the directory, with the helper `swap_in` of today."] | fixed | 9e8daf675c92643e5e48eaabeb9e13f608f6099c | 6 |  |  | Step 8 of D4 puts the new file in place with the helper swap_in, which fails the open when the directory does not sync. migrate.rs does its own rename and turns a failed sync after the rename into a notice. The code may be the better choice, but design.md does not record the change: D4 step 8 and the Reuse list still name swap_in. |
| R-38 | 6 | 6 | should-fix | in-change | false-test | ["artifact",["specs/telemetry/spec.md","Requirement: A span for a migration of the journal"],"The span SHALL carry `mu.journal.format.from` and `mu.journal.format.to`, as numbers."] | fixed | d88e5e5a16a470ecf8c138903ffa7110ad9699c9 | 6 |  |  | span_of_a_migration compares the two format attributes by their text form. The helper attribute_of turns a StringValue "1" and an IntValue 1 into the same text, so the test still passes if the span records the formats as strings (for example with `%from`). The requirement says the span carries them 'as numbers', and the scenario's THEN says 'equal to 1'. No test checks the type. |
| R-39 | 6 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A rename keeps a reference that the server did not make"] | fixed | 9e8daf675c92643e5e48eaabeb9e13f608f6099c | 6 |  |  | the requirement 'A rename keeps a reference that the server did not make' is PARTIAL: The sentence 'WHEN the server did not make the secret item of `<old>`, the character file of `<new>` SHALL hold the same reference.' fails for an op:// item of the player whose owner check errors, such as on a server whose token cannot be read: made_item turns the owns error into a refusal, and no file of <new> is written (ver-1). The env and Keychain scenarios hold and their tests check them. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261215-112435.910.yaml | 84c66dfbf154a7b8a73f771bacb24efc9486ad00 | sha256:d5678dcc30bbbe1b4331859c287152fcc49be302b9cd08c000b7d814f46d52d5 |
| .changes/unreleased/Changed-20261215-112435.931.yaml | 3766e8c2f1f7ecf773a223ad1a2435de190dc2a1 | sha256:410b815dbc812f2ef30e58c8c9ed1b16d0fcff1951a2e446cbd8bfab1f74d3f8 |
| Cargo.lock | 3e7c31c9006ac3fe87d64edff2e23b5dcbb2b2df | sha256:7f3bd3983e4e4f59da66cbc622192699866c3c0a0f32acfadd29c1449ec4f802 |
| Cargo.toml | 0301d608b730bbe9fcd2b83fdd533ae80bdc9346 | sha256:0aeb729436167158c947a7cbc0455e14d452af8f1cb0e5fb8d1f1aa7a6cd3434 |
| architecture/model.c4 | 2e65babdb554dcedb95cdb8fe5f42ab05f93e15b | sha256:59fb7f35ffbd9b3a520c91b335b78044c686ae7ced183c425580d7b66f450d5a |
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
| crates/mu-cli/tests/journal_migration.rs | 4316c4602aafc66be9b0e903a393f05ce42ddfd7 | sha256:83363b92ca593c2441034b1167e6908b442ac29c2748c25cd4f739c90c319290 |
| crates/mu-cli/tests/support/mod.rs | 1d94fad58ab725a0668176f0958ddb50deabfad6 | sha256:ffd0cf2958bf943607ad5dd3d1cd3787a2f98e4207f1f4beb5d7431f31f64b6e |
| crates/mu-cli/tests/telemetry.rs | 76149703cfabc34f0a99f135dc8c9aca61a0ac55 | sha256:9e1571f4e29918af171817fd73aad8639c3276f50b9f59bcabda4a753580c816 |
| crates/mu-cli/tests/telemetry_engine.rs | 04508104e4a4f324906abcb31f9ee178941d6767 | sha256:5afa4467efda78876aa8c688e26fbd56c2d02f6bad8f71f078291aa12a723550 |
| crates/mu-cli/tests/workspace_boundary.rs | 2916fedc6c2e273a6f5407b4c117defa73372572 | sha256:8b725b5bd5961a1579aca8c89803c226fc5d7641d3502bb6bb3db8196eb3c93d |
| crates/mu-cli/tests/world_rename.rs | 9be2029d34e4b4a6193a97cdfd3b3d2aa8881ffd | sha256:3aa967b6fd6817e6cb8aadfeee47dc6773323f14a9a68b344573050808684388 |
| crates/mu-cli/tests/worlds.rs | 563e45a6b1743b4c021a1e781d8336fe3442e7d3 | sha256:139840f97f7ecabd117ac1fb6f7cd14bc673ea87c128fc20d4390af0fc33ed41 |
| crates/mu-client/src/lib.rs | f1e85dfaee14bebb17c710a0aab7137f252075c3 | sha256:5aa251d74bd671153e49377153fe21f8387b026850d1fbe9190b2f7d2c2465a5 |
| crates/mu-core/Cargo.toml | be5a92d668f08eaae9afeb9d1da3ca3ca78a82c5 | sha256:37735b569c95f9288bc2284bbce4a56ffcb0f0c71ba7b5e76286ecfbaa802020 |
| crates/mu-core/src/journal.rs | 39434288fe5ded29408fbc521a8e8b75b012d98c | sha256:27d0cb425292734cc2434f4fe9375e239121490c48e2a1332b79700f9d743eb6 |
| crates/mu-core/src/journal/contract.rs | daa9b6372091ff9aa2b0f304e20a1d6f67fefae9 | sha256:83805969af3336843cff5ae5f559cd363eb9e795ca9f5f96f80efb198ce4cafd |
| crates/mu-core/src/journal/file.rs | 03555a1a37e229cbb417d22ffe456ef35bfaa4be | sha256:dc1d9b67b58443f447ce87fb2e88400d1936694829c8761c5f47fe15c4f75606 |
| crates/mu-core/src/journal/migrate.rs | 9e197d8144d61c528da9373d4e4e9048f7ab2ad6 | sha256:d909860c9f88a62ede59f3d96ca867750a2869a94df5a4e32cbb70292384ad98 |
| crates/mu-core/src/lib.rs | 5b0dd8cfe398b849c775597f4e8833d4e2412410 | sha256:9af4c2f949f9460581ce076f1cdbc5cdb35cf55e72e06605c682129f5a0ec33b |
| crates/mu-core/src/world/snapshot.rs | 756a657cfe69565f388f9274f481e126ab4adf81 | sha256:cf48189731e675cd68f66b44fd7a1ed737959f100e5e65fcc1fb6799fa8b50d8 |
| crates/mu-core/tests/restore_hold.rs | ae24ee11805d12d12fcca0f5435ff7b34de8286a | sha256:145bc11cac2d5e4dec14f5ece8b577d961c5f93ed6a1085a3b830af6aee4c42a |
| crates/mu-core/tests/support/mod.rs | 5e3f5f39e8a6dc26ef99ee7f07f07a6eb12df8d9 | sha256:e4e64dc7be0f9389331ed0087d26ddea3c86dfe5c87cade395e6cd8980455d73 |
| crates/mu-proto/proto/mu/v1/portal.proto | 800dcd6f9ecd9020b86b455f76d2e7a1b535de46 | sha256:b5c4d54bac2b74a3ba3af5422a77a2afc63c9c5f73a72de68db6216816e041e6 |
| crates/mu-server/src/backup.rs | 73b7d4b0d33c69e4d2f06a363cffbe7bd0bb16e0 | sha256:2d8840190af60fcad81daef9bf3c03f948d29a0ce7cd0d4d1c2d60291aa6365f |
| crates/mu-server/src/service.rs | 6277acfd2137938ece1ab15ad75c6e6aa0bcbbdf | sha256:d305537ff508f9500e53c7a2c4945910e9ad91276f75e16f5b0357d39b1b2054 |
| crates/mu-server/src/store.rs | bcf5fc74dfaf5166a6ed60934516bfbcb45b5f5e | sha256:2ed1695382a61ac5e2a61ebfd923d076107597a415664419940003121d03bf15 |
| crates/mu-server/src/store/rename.rs | d9b2dd2bff8a2903e4d9060d95713899b5e3b36f | sha256:e956ae63d7c0f33f9b499fc93a920cd0c038a60533ed8dc7368b0a71dd15b5e9 |
| crates/mu-server/src/store/worlds.rs | f39a462c0dbb55b294dafa0aaa56005bab683e50 | sha256:0f011455cd6da46aeacbcac7f4bad45aaf06390259582b7414b8dcb35753076e |
| crates/mu-server/src/write.rs | f97b25aafc65b4eb1abbb813366b22cc189f6069 | sha256:97c466fda04ed97e4b37d611a949090715814044343e64050e8b47c7def530fb |
| crates/mu-server/tests/host.rs | bd05849ca56c550465bfdbf6750cbf59982b4620 | sha256:bb608dd6927106c2eb1c92382502623f349bb7e471e2d956c1fc60f7c8dfa4e9 |
| crates/mu-server/tests/store.rs | 5964ce8dc4c6d48acb8813a77fdaeb166b4f86cd | sha256:aa146394b2ff501b27b2e008740309dc40d6e395f333ae6e8aebe64c1554b5d0 |
| crates/mu-server/tests/support/fake_op.py | 5d005383090aabc826eaf9492ec132f270cfe277 | sha256:d0b76b169f82f13d26eb26fabcfc8b5dc32e35acb0f105a0231cd3eaf8ff2be0 |
| docs/src/content/docs/architecture/server-and-clients.mdx | c174f3d493cc8fcd8ed8dcf199ab1e8c4ed932d0 | sha256:e0c9c44dca4912474421cb2bff9d33bfc15b66089048ccbc5887ec293b031d7c |
| docs/src/content/docs/contributing/stored-data.md | 463f2696a91dfc6f195a03c90c3e513d5ca75d79 | sha256:fc6d66e428d142cdc73c2df5cbdca76d2eff7441f9df7200acd84c04ad61198f |
| docs/src/content/docs/decisions/configuration-ownership.md | e1744545448e0c6e9a60cde9d71aa5a3f46af17f | sha256:6040ee2d403d1c5834ed65900614aec872770d882cbf03728eb95297c15152e9 |
| docs/src/content/docs/decisions/journal-storage.md | a96e6e3dbd70fc72e8f3bfd5f21f479e5ce63b24 | sha256:18c816aff4c7c6b67984d6dbb0bbd8f27e440a9a9a7497709b68efb1d1ad8f3f |
| docs/src/content/docs/decisions/telemetry.md | a69813678d95a184594120bf6b078489e6461f7c | sha256:51f609f8a5276080cd843020c180e20843c5b32f84b520bc594827d492d1440c |
| docs/src/content/docs/guides/configuration.md | bf4a04ef05e5d96a844c0c0d32a3bc40111498e0 | sha256:07a6b801a05a103a6daa636a549264878271171c1169d06a2631b636f1af9345 |
| docs/src/content/docs/guides/journal-backup.md | 566bdb90a083b09d777091477cfcb35c491e9a7c | sha256:300bf58853b994e6bae1c25e2385bdedd5e5de0752e4843ce792ab08e51c20c2 |
| docs/src/content/docs/guides/secrets.md | f86bb0aee3fdd17b60187791e0ba17565d109164 | sha256:b15667c991a3993520f39c43e2fa2ba138321517f905eba35787e46deb11b18b |
| openspec/changes/world-rename/.openspec.yaml | 40f313ba93c939daee5a683c9b23bdfdd5df4a52 |  |
| openspec/changes/world-rename/clarify.md | a525075acfff0db2976278bd27fd9075fa6701fa |  |
| openspec/changes/world-rename/design.md | e31ad55d24216e520b8c82a7b5d8a303c3f01bc1 |  |
| openspec/changes/world-rename/proposal.md | e0973dc84d1f6e8ea9fac8e8463d3b44077cbe20 |  |
| openspec/changes/world-rename/specs/config-store/spec.md | e87a62e241a521c4792844f250faa6fe84fd6fa3 |  |
| openspec/changes/world-rename/specs/event-journal/spec.md | 9c36cd44c3e87a013726d29aaba3f66d3c7c1c21 |  |
| openspec/changes/world-rename/specs/journal-backup/spec.md | f4e4bc389960537e7dac823b6536d1bb7b8ca227 |  |
| openspec/changes/world-rename/specs/journal-migration/spec.md | f877811610537a0b344b72feaa06554d25a0b25f |  |
| openspec/changes/world-rename/specs/telemetry/spec.md | 95c60a1a33460d879d7b204b3f5b91953995d751 |  |
| openspec/changes/world-rename/specs/world-rename/spec.md | fc0e4b1ee4d7accf89d48d59b81c40c21c6f7274 |  |
| openspec/changes/world-rename/tasks.md | sha256:fc5a394192fef9406a228823d1c10b1b354404963efd064fc98e0271ce3b2c62 |  |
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
