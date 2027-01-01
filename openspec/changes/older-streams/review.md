---
verdict: approve
phase: implementation
reviewed_at: 2026-12-31T21:49:33+00:00
head: 958ad8dbc8aca16e57a67390a4d8fe61d51b41fb
round: 5
next_id: 52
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
| 1 | plan | pass | 563196507096114e4d404321310b276b038e42b6 | a5b81ebe4a0041212f9ac9818ffdec98976170f1978823febdd1d2147fb039da | 64292d2e31ff | changes-requested | 22 | 0 | 0 | 0 |  |
| 2 | plan | check | 8129af624560bd50d509ac51ed2432aaea9dc3fe | 46f542ba7d3974c6d5869416b7ccb73e276b741631b92ece2e836527b9888df2 | 771e10f40f6f | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 4fe7842192ad91a72056ce7b2b6d1a29e02b0548 | 67da06563c96738f46e4a487e8dd4b27bc7c8b8fd698d7627b3a6a4fbaac5a02 | abca314558ac | changes-requested | 13 | 0 | 0 | 22 |  |
| 4 | implementation | pass | ee44e8d29c3ee493b7d680856458cfa5fb7d4056 | 4408b9b2ab42faa66598d43b33e606813390e18f02cc2d2e2839325d5cb11577 | e0c5316c6289 | changes-requested | 1 | 0 | 0 | 13 |  |
| 5 | implementation | pass | 958ad8dbc8aca16e57a67390a4d8fe61d51b41fb | 5eba18ab6bf4760a0711021738973b15fd65219c1592743dd482e55e7e59b17e | 5d1e9ea2d91e | approve | 0 | 0 | 0 | 1 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A change of the streams is no loss | MET | crates/mu-client/src/events.rs:366 — "Message::StreamsChanged(_) => {"; crates/mu-client/src/events.rs:367 — "self.cursor.start_again();"; crates/mu-server/src/service.rs:385 — "version = &mut other_version => return Some((Ok(streams_changed(version)), None)),"; crates/mu-cli/tests/resume.rs:446 — "assert_eq!(losses.count(), 0);"; crates/mu-cli/tests/resume.rs:388 — "assert!(changes_streams(&again, &journal), "{again:?}");"; crates/mu-cli/tests/client_library.rs:565 — "assert_eq!((losses("ended"), losses("failed")), (None, None));"; crates/mu-client/src/events.rs:738 — "(None, false, false, 1)" |  | 5 |
| The event stream starts from a position | MET | crates/mu-client/src/events.rs:454 — "let next = self.last.checked_add(1).filter(\|_\| !self.starts_again);"; crates/mu-client/src/events.rs:477 — "if same_events && same_streams && !self.starts_again {"; crates/mu-server/src/service.rs:1327 — "Ok(hello("; crates/mu-cli/tests/resume.rs:293 — "assert_eq!((first, seq), (ClientEvent::Resumed { last_seq: 5 }, 4));"; crates/mu-cli/tests/resume.rs:305 — "assert_eq!((resets_to(&first, &journal), seq), (true, 1), "{first:?}");"; crates/mu-cli/tests/resume.rs:317 — "assert_eq!((resets_to(&first, &journal), seq), (true, 1), "{first:?}");"; crates/mu-cli/tests/resume.rs:329 — "assert_eq!((resets_to(&first, &journal), seq), (true, 1), "{first:?}");"; crates/mu-cli/tests/resume.rs:337 — "assert_eq!((resets_to(&first, &journal), seq), (true, 1), "{first:?}");"; crates/mu-cli/tests/resume.rs:424 — "assert_eq!((changes, seq), (true, 1), "{first:?}");" |  | 5 |
| A change of the streams fills the panes again | MET | crates/mu-model/src/server.rs:94 — "} => self.fill_again(first_seq, last_seq),"; crates/mu-model/src/server.rs:181 — ".clear_events_where(\|key\| key.owner != Owner::Client);"; crates/mu-model/src/state/lines.rs:280 — ".filter(\|(_, record)\| matches!(record.kind, LineKind::Notice(_)))"; crates/mu-tui/src/model/panes.rs:47 — "if oldest > state.first().0 && oldest >= state.end().0 {"; crates/mu-model/tests/load.rs:203 — "(vec!["Bob waves.".to_owned()], vec![BEEP.to_owned()])"; crates/mu-tui/tests/app.rs:1012 — "("line 23", "line 40", "say hi".to_owned())"; crates/mu-model/tests/load.rs:224 — "assert_eq!(held(&rig, "main"), [held_before[1].as_str(), "Bob waves."]);" |  | 5 |
| The load of a journal gives one change for its lines | MET | crates/mu-model/src/state.rs:245 — "(true, true) if is_event => self.outbox.gather(),"; crates/mu-model/src/state.rs:248 — "self.flush(Outbox::flush_load);"; crates/mu-model/src/server.rs:232 — "self.loads += 1;"; crates/mu-model/tests/load.rs:28 — "(vec![parts(&[StatePart::Load])], vec![parts(&end)])"; crates/mu-model/tests/load.rs:38 — "assert_eq!(rig.snapshot().load, Some(LoadInfo { read: 2, all: 3 }));"; crates/mu-model/tests/load.rs:48 — "assert_eq!((after.load, after.loads), (None, before + 1));"; crates/mu-model/tests/load.rs:251 — "assert_eq!((after.load, after.loads), (None, before));" |  | 5 |
| An edit of the layout has one owner | MET | crates/mu-model/src/layouts.rs:156 — "if self.layouts.edit().is_none_or(\|edit\| edit.id != id) {"; crates/mu-model/src/server.rs:233 — "self.drop_edit()"; crates/mu-model/src/server.rs:235 — "ResetCause::Streams => None,"; crates/mu-model/tests/layout_edit.rs:58 — "assert_eq!(plans, [with_side(&before).file()]);"; crates/mu-model/tests/layout_edit.rs:86 — "assert_dropped(&rig, &other, BRYN, "the current world changed");"; crates/mu-model/tests/layout_edit.rs:184 — "(before, Some(second))"; crates/mu-model/tests/load.rs:252 — "assert_eq!((after.edit.map(\|edit\| edit.id), after.status), (edit, None));" |  | 5 |
| mu migrate lists and writes nothing | MET | crates/mu-cli/src/migrate_verb.rs:346 — ""{}: journal format {} to format {}","; crates/mu-cli/src/migrate_verb.rs:361 — "run.line("nothing written: run mu migrate --apply to write");"; crates/mu-cli/src/migrate_verb.rs:339 — "run.line("nothing to migrate");"; crates/mu-core/src/journal/file.rs:40 — "pub const FORMAT: i64 = 5;"; crates/mu-cli/tests/migrate.rs:60 — "&& line.contains("format 5")),"; crates/mu-cli/tests/migrate.rs:68 — "assert_eq!(fs::read(&path).unwrap(), before);"; crates/mu-cli/tests/migrate.rs:79 — "output.status.success() && stdout(&output).contains("nothing to migrate")," |  | 5 |
| mu migrate --apply runs each pending migration | MET | crates/mu-cli/src/migrate_verb.rs:394 — "match journal_migrate::run(path, &lock) {"; crates/mu-cli/src/migrate_verb.rs:368 — "migrate_config(target, looked, &dir, &snapshot, run)?;"; crates/mu-core/src/journal/migrate.rs:148 — "M::up_with_hook(FORMAT_5, take_streams_out),"; crates/mu-core/src/journal/migrate.rs:340 — "file::check_chain(&old, path, from)?;"; crates/mu-cli/tests/migrate.rs:94 — "assert_eq!(format_of(&path), 5);"; crates/mu-cli/tests/migrate.rs:109 — "assert_eq!((hello.first_seq, hello.last_seq), (1, 5));"; crates/mu-cli/tests/migrate.rs:148 — "&& text.contains("event 3"),"; crates/mu-cli/tests/journal_migration.rs:263 — "held_by(&server, &old).await;" |  | 5 |
| A change of the streams keeps what was read | MET | crates/mu-server/src/presence.rs:684 — "if seq.0 <= read_up_to(old.names(), position) {"; crates/mu-server/src/presence.rs:673 — "for owner in self.owners() {"; crates/mu-server/src/presence.rs:661 — ".map_or(has_room, \|position\| position.seq < to.seq);"; crates/mu-core/src/judge.rs:134 — "if route.streams != event.streams {"; crates/mu-core/src/judge.rs:183 — "observer.on_moved(id, &moved);"; crates/mu-server/src/serve.rs:166 — "portal.settle_streams().await;"; crates/mu-server/src/presence/tests.rs:751 — "assert_eq!(after, expected(&[("main", 50), ("pages", 40)]));"; crates/mu-server/src/presence/tests.rs:757 — "assert_eq!(after, expected(&[("main", 50)]));"; crates/mu-server/src/presence/tests.rs:764 — "assert_eq!(after, expected(&read));"; crates/mu-server/src/presence/tests.rs:771 — "assert_eq!(after, expected(&[("beeps", 45), ("main", 50)]));"; crates/mu-core/src/judge.rs:369 — "assert_eq!(seqs, [Seq(2)]);"; crates/mu-model/tests/load.rs:302 — "assert!(!unseen());"; crates/mu-cli/tests/older_streams.rs:284 — "(rig.streams(BEEP).await, position_in(&rig, "pages").await)," |  | 5 |
| An event holds metadata | MET | crates/mu-core/src/metadata.rs:66 — "return Err(MetadataError::Repeated(known.key().clone()));"; crates/mu-core/src/metadata.rs:71 — "if size > BYTES_MAX {"; crates/mu-cli/tests/journal.rs:984 — "assert_eq!(row["metadata"], rusqlite::types::Value::Null);"; crates/mu-cli/tests/journal_backup.rs:930 — "fails_with(&restore(&server, &more).await, "line 2");"; crates/mu-cli/tests/journal_backup.rs:943 — "fails_with(&restore(&server, &file).await, "line 2");" |  | 5 |
| An unknown key of the metadata stays | MET | crates/mu-core/src/journal/file.rs:333 — "Chain::V3 => hasher.update(event.metadata.hashed()),"; crates/mu-cli/tests/journal_backup.rs:958 — "assert_eq!(new["metadata"], serde_json::json!({ "mu.later": "x" }));"; crates/mu-cli/tests/journal_backup.rs:959 — "assert_eq!(new["hash"], old["hash"]);" |  | 5 |
| The first message names the version of the streams | MET | crates/mu-server/src/service.rs:279 — "streams_version: streams_version.to_string(),"; crates/mu-server/src/service.rs:385 — "version = &mut other_version => return Some((Ok(streams_changed(version)), None)),"; crates/mu-core/src/journal/file.rs:1719 — "let version = holds_line.then(Ulid::generate);"; crates/mu-cli/tests/older_streams.rs:334 — "assert_ne!(new, hello.streams_version);"; crates/mu-cli/tests/older_streams.rs:345 — "assert_eq!(version(&rig.server).await, hello.streams_version);"; crates/mu-cli/tests/older_streams.rs:357 — "assert_eq!(version(&rig.server).await, before);"; crates/mu-cli/tests/older_streams.rs:428 — "assert_ne!(version(&rig.server).await, before);" |  | 5 |
| Another version of the streams resets the client | MET | crates/mu-client/src/events.rs:476 — "let same_streams = self.streams_version == streams_version;"; crates/mu-client/src/events.rs:486 — "self.last = 0;"; crates/mu-cli/tests/resume.rs:388 — "assert!(changes_streams(&again, &journal), "{again:?}");"; crates/mu-cli/tests/resume.rs:397 — "(before, &vec!["pages".to_owned()])" |  | 5 |
| Each event carries its streams | MET | crates/mu-core/src/journal/file.rs:623 — "streams: metadata.streams(kept),"; crates/mu-cli/tests/journal.rs:599 — "(vec!["public", "main"], vec!["public", "main"]),"; crates/mu-cli/tests/journal.rs:303 — "seen.iter().all(\|event\| !event.streams.is_empty())," |  | 5 |
| A client resumes without a gap | MET | crates/mu-client/src/events.rs:454 — "let next = self.last.checked_add(1).filter(\|_\| !self.starts_again);"; crates/mu-client/src/events.rs:477 — "if same_events && same_streams && !self.starts_again {"; crates/mu-cli/tests/resume.rs:153 — "assert_eq!(seqs, want, "each number once, in order, with no gap");"; crates/mu-cli/tests/resume.rs:185 — "assert_ne!(journal_of(&reset), journal_of(&first));"; crates/mu-cli/tests/resume.rs:237 — "assert_eq!(resets, 1, "{:?}", session.items());"; crates/mu-server/src/service.rs:2561 — "assert_eq!(bounds(&stream.next().await.unwrap()), (4, 7));"; crates/mu-client/src/events.rs:654 — "assert_eq!(hello(&mut cursor, J3, 2), Some(reset(J3, 2)));"; crates/mu-client/src/events.rs:619 — "Some(ClientEvent::Resumed { last_seq: 9 })" |  | 5 |
| Each event of the file is chained by a hash | MET | crates/mu-core/src/journal/file.rs:43 — "pub const GENESIS_TAG: &[u8] = b"mu-journal-v3";"; crates/mu-core/src/journal/file.rs:323 — "Chain::V2 \| Chain::V3 => hasher.update(key.to_bytes()),"; crates/mu-core/src/journal/file.rs:333 — "Chain::V3 => hasher.update(event.metadata.hashed()),"; crates/mu-cli/tests/journal.rs:944 — "assert_eq!(stored, computed, "event {count}");"; crates/mu-cli/tests/journal.rs:954 — "assert_eq!(checked_chain(&path), RECORDED);" |  | 5 |
| The journal file keeps each event across a restart | MET | crates/mu-core/src/journal/file.rs:1503 — "seq: inner.last.next(),"; crates/mu-cli/tests/journal.rs:775 — "assert_eq!(kept, before);"; crates/mu-cli/tests/journal.rs:779 — "assert_eq!(next.seq, last + 1);"; crates/mu-core/src/journal/file.rs:2370 — "assert_eq!(texts, ["a1"]);" |  | 5 |
| The check of a restart reads the journal file | MET | crates/mu-core/src/journal/file.rs:947 — "State::Missing \| State::Current \| State::Pending { .. } => Ok(()),"; crates/mu-core/src/journal/file.rs:948 — "State::TooNew { found, .. } => Err(OpenError::Format {"; crates/mu-cli/tests/journal.rs:1276 — "assert_eq!(fs::read_to_string(&path).unwrap(), "not a journal");"; crates/mu-cli/tests/journal.rs:1332 — "assert_eq!(fs::read(&path).unwrap(), before);"; crates/mu-cli/tests/journal.rs:1381 — "assert!(!dir.path().join("j.db.format-4").exists());"; crates/mu-cli/tests/journal.rs:1407 — "text.contains(&path.display().to_string()) && text.contains("format 6"),"; crates/mu-cli/tests/journal.rs:1424 — "assert!(!mu.exists());" |  | 5 |
| Each world of the journal has an id | MET | crates/mu-core/src/journal/file.rs:1671 — ""INSERT INTO worlds (key, name) VALUES (?1, ?2)","; crates/mu-core/src/journal/file.rs:1506 — "world_id: Some(key),"; crates/mu-cli/tests/journal.rs:1085 — "assert_ne!(keys[0].0, keys[1].0);"; crates/mu-cli/tests/journal.rs:1112 — "key_of_event(&path, 1)"; crates/mu-cli/tests/journal.rs:1050 — "assert_eq!((events, format), (0, 5));"; crates/mu-core/src/journal/contract.rs:473 — "assert_eq!(world_ids(&appended), ids);"; crates/mu-cli/tests/journal.rs:1308 — "assert_eq!(listed_id(&session.server).await, id);" |  | 5 |
| The check of the journal reports its migration state | MET | crates/mu-core/src/journal/file.rs:40 — "pub const FORMAT: i64 = 5;"; crates/mu-core/src/journal/migrate.rs:220 — "from => State::Pending { from, to: FORMAT },"; crates/mu-cli/src/doctor_verb.rs:228 — "format!("{shown}: format {from}, this build writes the format {to}: {MIGRATE}"),"; crates/mu-cli/src/doctor_verb.rs:241 — "format!("{shown}: not a journal file of mu; no command fixes it"),"; crates/mu-cli/tests/doctor.rs:221 — "&["problem", show(&journal), "format 2", "mu migrate --apply"],"; crates/mu-cli/tests/doctor.rs:242 — "&["problem", show(&journal), "format 6"],"; crates/mu-cli/tests/doctor.rs:257 — "holds(&line_of(&output, "journal"), &["problem", show(&journal)]);"; crates/mu-cli/tests/doctor.rs:271 — "holds(&line_of(&output, "journal"), &["ok", "format 5"]);"; crates/mu-cli/tests/doctor.rs:278 — "holds(&line_of(&output, "journal"), &["ok", "memory"]);"; crates/mu-cli/tests/doctor.rs:290 — "holds(&line_of(&output, "journal"), &["ok", "memory"]);" |  | 5 |
| mu doctor --fix runs each fix that it can | MET | crates/mu-cli/src/doctor_verb.rs:152 — "pending(&target, &looked, true, &mut run)"; crates/mu-cli/src/doctor_verb.rs:160 — "findings = checks(&target, &looked, STEPS);"; crates/mu-cli/src/doctor_verb.rs:182 — "fs::set_permissions(dir, fs::Permissions::from_mode(0o700))"; crates/mu-core/src/journal/migrate.rs:148 — "M::up_with_hook(FORMAT_5, take_streams_out),"; crates/mu-cli/tests/doctor.rs:508 — "assert_eq!(user_version, 5);"; crates/mu-cli/tests/doctor.rs:509 — "assert!(path.join("j.db.format-1").exists());"; crates/mu-cli/tests/doctor.rs:519 — "assert_eq!(mode(&run), 0o700);"; crates/mu-cli/tests/doctor.rs:535 — "assert_eq!(fs::read_to_string(&journal).unwrap(), "keep");" |  | 5 |
| A restore reads a version 1 backup | MET | crates/mu-server/src/backup.rs:88 — "0 \| 1 => Ok(Chain::V1),"; crates/mu-core/src/journal/migrate.rs:726 — "Chain::V1 => known.unwrap_or_else(Ulid::generate),"; crates/mu-core/src/journal/file.rs:1882 — "(chain, Chain::V3),"; crates/mu-cli/tests/journal_backup.rs:670 — ""{}: 5 events restored to the journal {id}\\n","; crates/mu-cli/tests/journal_backup.rs:715 — "assert_eq!(values[0]["version"].as_u64(), Some(3));"; crates/mu-cli/tests/journal_backup.rs:743 — "refused_version_1("text.jsonl", \|values\| values[3]["text"] = "changed".into()).await;" |  | 5 |
| A restore reads a version 2 backup | MET | crates/mu-server/src/backup.rs:89 — "2 => Ok(Chain::V2),"; crates/mu-core/src/journal/file.rs:2002 — "metadata: Metadata::of_old_streams(&event.streams),"; crates/mu-core/src/journal/migrate.rs:731 — "let old = link_in(self.from, &self.old, event, key, origin);"; crates/mu-cli/tests/journal_backup.rs:796 — "line("Bob waves.", "main"),"; crates/mu-cli/tests/journal_backup.rs:804 — "assert_eq!((hello.journal_id, hello.last_seq), (id, 2));"; crates/mu-cli/tests/journal_backup.rs:821 — "values[3]["streams"] = vec!["other"].into();" |  | 5 |
| The header of a backup names the journal | MET | crates/mu-server/src/backup.rs:38 — "version: VERSION,"; crates/mu-cli/src/backup_format.rs:104 — "version: u64::from(header.version).max(OLDEST_VERSION),"; crates/mu-cli/tests/journal_backup.rs:282 — "Some(3),"; crates/mu-cli/tests/journal_backup.rs:294 — "assert_eq!(header["last_hash"], lines(&file)[5]["hash"]);" |  | 5 |
| An event line holds each field of the event | MET | crates/mu-cli/src/backup_format.rs:162 — "metadata: (version >= METADATA).then_some(metadata),"; crates/mu-cli/src/backup_format.rs:85 — "serializer.collect_str(value)"; crates/mu-server/src/backup.rs:49 — ".and_then(\|id\| worlds.get(&id))"; crates/mu-cli/src/backup_format.rs:341 — "assert_eq!(value["time_ns"], "1765000000123456789");"; crates/mu-server/src/backup.rs:459 — "assert_eq!(worlds, ["alpha/aria"; 4]);"; crates/mu-cli/tests/journal_backup.rs:1340 — "(&serde_json::json!("beta/bryn"), &events[0]["world_key"])"; crates/mu-cli/tests/journal_backup.rs:912 — "serde_json::json!({ "mu.reply": "player_names" })" |  | 5 |
| The repository defines the lines of a backup with a JSON Schema | MET | crates/mu-cli/schemas/journal-backup-v3.schema.json:3 — ""title": "A line of a mu journal backup, format 3","; crates/mu-cli/tests/journal_backup.rs:317 — "assert_eq!(errors, Vec::<String>::new());"; crates/mu-cli/src/backup_format.rs:511 — "assert!(schema.is_valid(&value), "{line}");" |  | 5 |
| A restored journal has the identity of its backup | MET | crates/mu-core/src/journal/file.rs:1889 — "let started = make_new(&new, head.journal_id, head.created_ms).and_then(\|conn\| {"; crates/mu-core/src/journal/file.rs:2046 — "check(&conn, &self.new).map_err(opened)?;"; crates/mu-core/src/journal/file.rs:3224 — "assert_eq!(event.seq, Seq(6));"; crates/mu-core/src/journal/file.rs:3212 — "assert_eq!(backup_of(&path), (head, stored));"; crates/mu-cli/tests/journal_backup.rs:432 — "assert_eq!((new["seq"].as_u64(), &new["world_key"]), (Some(6), &key));" |  | 5 |
| A restore refuses a backup that fails its check | MET | crates/mu-cli/src/backup_format.rs:249 — "if held != needed {"; crates/mu-cli/src/backup_format.rs:205 — "Some(version @ OLDEST_VERSION..=VERSION) => version,"; crates/mu-core/src/journal/migrate.rs:732 — "if old != *stored {"; crates/mu-core/src/journal/file.rs:2026 — "return Err(RestoreError::EndsEarly(self.head.last_seq));"; crates/mu-cli/tests/journal_backup.rs:1039 — "let output = refused("text.jsonl", \|values\| values[3]["text"] = "changed".into()).await;"; crates/mu-cli/tests/journal_backup.rs:1060 — "fails_with(&output, "names the worlds alpha/aria and beta/bryn");"; crates/mu-cli/tests/journal_backup.rs:1069 — "fails_with(&output, "the backup ends before event 5");"; crates/mu-cli/tests/journal_backup.rs:1077 — "stderr(&output).contains("version is 4"),"; crates/mu-core/src/journal/file.rs:3405 — "assert_eq!(error.to_string(), "the world alpha/aria has two ids");" |  | 5 |
| An encrypted backup is an age file with the lines of a plain backup | MET | crates/mu-cli/src/journal_verb.rs:132 — "Some(encryptor) => encryptor.wrap_output(out).map(Self::Encrypted),"; crates/mu-cli/src/journal_verb.rs:88 — "Ok(_) => return Err(format!("{shown}: something is at the path")),"; crates/mu-cli/tests/journal_backup.rs:1595 — "(1, Some(3))"; crates/mu-cli/tests/journal_backup.rs:1553 — "same_lines(&decrypted(&file, &sealed.key), &sealed.text());"; crates/mu-cli/tests/journal_backup.rs:1609 — "assert_eq!(std::fs::read_to_string(&file).unwrap(), "keep");" |  | 5 |
| The move to the format 5 takes the streams out | MET | crates/mu-core/src/journal/migrate.rs:470 — "let moved = copy_rows(tx, (Chain::V2, Chain::V3), "events_5", \|event, _\| {"; crates/mu-core/src/metadata.rs:89 — "if *streams == Streams::player_names() {"; crates/mu-server/src/serve.rs:166 — "portal.settle_streams().await;"; crates/mu-cli/tests/journal_migration.rs:369 — "line("Bob pages: hi", "new"),"; crates/mu-cli/tests/journal_migration.rs:383 — "assert_eq!(metadata, [(3, r#"{"mu.reply":"player_names"}"#.to_owned())]);"; crates/mu-core/src/journal/migrate.rs:1251 — "assert_eq!(rules.unwrap().as_bytes(), b"");" |  | 5 |
| A journal file of a later format stops the start | MET | crates/mu-core/src/journal/file.rs:140 — "#[error("{} has the journal format {found}, and this build reads format {FORMAT}", path.display())]"; crates/mu-core/src/journal/file.rs:1255 — "Err(OpenError::Format {"; crates/mu-cli/tests/journal_migration.rs:876 — "let text = refused(on(&dir, &path), &path).await;"; crates/mu-cli/tests/journal_migration.rs:879 — "&& text.contains("format 6")" |  | 5 |
| The server moves an older journal file to the current format | MET | crates/mu-core/src/journal/file.rs:40 — "pub const FORMAT: i64 = 5;"; crates/mu-core/src/journal/file.rs:911 — "migrate::run(path, &lock)?;"; crates/mu-core/src/journal/migrate.rs:148 — "M::up_with_hook(FORMAT_5, take_streams_out),"; crates/mu-cli/tests/journal_migration.rs:338 — "assert_eq!(hello(&server).await.journal_id, id);"; crates/mu-cli/tests/journal_migration.rs:274 — "assert_eq!("; crates/mu-cli/tests/journal_migration.rs:473 — "assert_eq!((sixth.seq, sixth.world.as_str()), (6, WORLD));" |  | 5 |
| A migration keeps a copy of the old file | MET | crates/mu-core/src/journal/migrate.rs:394 — "format_copy::sync_and_rename(&to, part, copy)"; crates/mu-core/src/journal/migrate.rs:390 — ".mode(0o600)"; crates/mu-cli/tests/journal_migration.rs:530 — "assert_eq!(computed, row.hash, "event {}", row.seq);"; crates/mu-cli/tests/journal_migration.rs:544 — "journal_fixture("journal-format-2.db")"; crates/mu-cli/tests/journal_migration.rs:576 — "assert_eq!(fs::read(&copy).unwrap(), before);" |  | 5 |
| The server reports a migration | MET | crates/mu-core/src/journal/migrate.rs:294 — ""the journal {} moved from format {from} to format {to},{removed} and the copy of the old file is {}","; crates/mu-cli/tests/journal_migration.rs:775 — "assert_eq!(lines.len(), 1, "{lines:?}");"; crates/mu-cli/tests/journal_migration.rs:858 — ".filter(\|line\| line.contains("moved from format"))" |  | 5 |
| The move of a file before the format 4 removes each prompt with no visible text | MET | crates/mu-core/src/journal/migrate.rs:138 — "migrations_with(\|tx: &Transaction<'_>\| remove_empty_prompts(tx, Chain::V2, PAGE))"; crates/mu-core/src/journal/migrate.rs:624 — "hash = link_in(chain, &hash, &event, key, origin);"; crates/mu-core/src/journal/migrate.rs:638 — "fill_index(conn, chain)"; crates/mu-cli/tests/journal_migration.rs:398 — "held_by(&server, &kept).await;"; crates/mu-cli/tests/journal_migration.rs:450 — "assert_eq!(found, [(2, "Welcome, bryn.")]);"; crates/mu-core/src/journal/migrate.rs:1452 — "assert_eq!(numbers, [(4, 4, "a1"), (5, 6, "a2")]);" |  | 5 |
| A move that removes a prompt gives the journal a new id | MET | crates/mu-core/src/journal/migrate.rs:629 — "set.execute(params!["journal_id", id.to_string()])?;"; crates/mu-cli/tests/journal_migration.rs:460 — "assert_ne!(new, id);"; crates/mu-cli/tests/journal_migration.rs:464 — "assert_eq!((origin.to_string(), second.origin_seq), (id, 3));" |  | 5 |
| A move that loses another event fails | MET | crates/mu-core/src/journal/migrate.rs:380 — "let dropped_prompts = file::compare(&before, &after, new)?;"; crates/mu-core/src/journal/file.rs:1441 — "} else if after.kept != before.kept {"; crates/mu-core/src/journal/migrate.rs:1297 — "assert!(matches!(error, OpenError::Migrated { .. }), "{error}");"; crates/mu-core/src/journal/migrate.rs:1398 — "assert_eq!(fs::read(&path).unwrap(), before);"; crates/mu-core/src/journal/migrate.rs:1330 — "assert_ne!(digest_after(sql), old.digest, "{sql}");" |  | 5 |
| A move names the count of the removed prompts | MET | crates/mu-core/src/journal/migrate.rs:291 — "format!(" the move removed {},", empty_prompts(dropped_prompts))"; crates/mu-cli/src/migrate_verb.rs:399 — "let prompts = journal_migrate::empty_prompts(done.dropped_prompts);"; crates/mu-core/src/journal/migrate.rs:1475 — "assert_eq!(empty_prompts(1), "1 prompt with no visible text");"; crates/mu-cli/tests/journal_migration.rs:829 — "assert_eq!(moved.count(), 1, "{lines:?}");"; crates/mu-cli/tests/migrate.rs:128 — "assert_eq!(moved.count(), 1, "{out}");"; crates/mu-cli/tests/journal_migration.rs:841 — "!lines.iter().any(\|line\| line.contains("no visible text"))," |  | 5 |
| The rules in use decide the streams of each line | MET | crates/mu-core/src/judge.rs:190 — "journal.set_streams(&world, &change)?;"; crates/mu-core/src/session.rs:1253 — "if stored.as_ref() == Some(&fingerprint) && self.judge.fingerprint() == fingerprint"; crates/mu-core/src/portal.rs:866 — "turn.release();"; crates/mu-cli/tests/older_streams.rs:219 — "assert_eq!(rig.streams(BEEP).await, "pages,main");"; crates/mu-cli/tests/older_streams.rs:228 — "assert_eq!(rig.streams(BEEP).await, "main");"; crates/mu-cli/tests/older_streams.rs:238 — "assert_eq!(rig.streams(BEEP).await, "pages");"; crates/mu-cli/tests/older_streams.rs:246 — "assert_eq!(rig.streams(BEEP).await, "main");"; crates/mu-cli/tests/older_streams.rs:593 — "assert_eq!(streams(&server, BEEP).await, "pages");"; crates/mu-cli/tests/search.rs:1076 — "(vec!["Bob waves.", "Bob beeps you."], vec!["Bob waves."])" |  | 5 |
| A change of the rules judges each line again | MET | crates/mu-core/src/judge.rs:124 — "let Some(route) = pass.judge.take_with(guard, event.into()) else {"; crates/mu-core/src/judge.rs:134 — "if route.streams != event.streams {"; crates/mu-cli/tests/older_streams.rs:540 — "assert_eq!(capture_over(&before, &after).await, ["who", "who"]);"; crates/mu-cli/tests/older_streams.rs:545 — "assert_eq!(capture_over(WHO, "").await, ["main", "main"]);" |  | 5 |
| A change that moves no line keeps each capture | MET | crates/mu-core/src/session.rs:1255 — "self.judge.follow(next);"; crates/mu-core/src/judge.rs:86 — "self.state.follow(&self.rules, &next.rules);"; crates/mu-core/src/rules.rs:744 — ".filter_map(\|(old, new)\| Some((new.name.clone(), captures.remove(&old.name)?)))"; crates/mu-cli/tests/older_streams.rs:551 — "assert_eq!(capture_over(WHO, &after).await, ["who", "who"]);"; crates/mu-cli/tests/older_streams.rs:557 — "assert_eq!(capture_over(WHO, &after).await, ["who", "who"]);" |  | 5 |
| A read inside a capture gives the same streams | MET | crates/mu-core/src/journal/file.rs:623 — "streams: metadata.streams(kept),"; crates/mu-core/src/journal/contract.rs:1643 — "assert_eq!(streams_of_each_read(&*journal), expected);"; crates/mu-cli/tests/older_streams.rs:605 — "("Bob  5m", &["who".to_owned()][..])" |  | 5 |
| An older line records no script error | MET | crates/mu-core/src/judge.rs:199 — "for (rule, kinds) in &pass.errors {"; crates/mu-core/src/judge.rs:201 — "tracing::warn!("; crates/mu-cli/tests/older_streams.rs:635 — "assert_eq!(new, [(EventKind::EVENT_KIND_ECHO, echo)]);"; crates/mu-cli/tests/older_streams.rs:639 — "assert_eq!(warnings.len(), 1, "{warnings:?}");"; crates/mu-cli/tests/older_streams.rs:646 — "assert!(!warning.contains(text), "{warning}");" |  | 5 |
| A slow rule is off for the rest of the older lines | MET | crates/mu-core/src/rules.rs:631 — "if rule.keeps_streams() \|\| self.matches.is_off(&rule.name) {"; crates/mu-core/src/judge.rs:147 — "pass.judge.turn_on();"; crates/mu-core/src/judge.rs:335 — "assert_eq!(streams(&journal), ["slow", "slow", "main"]);"; crates/mu-core/src/judge.rs:340 — "assert_eq!(next.streams.to_string(), "slow");"; crates/mu-core/src/judge.rs:353 — "assert_eq!(streams(&journal)[4], "main");" |  | 5 |
| Only mu writes an internal stream | MET | crates/mu-config/src/stream.rs:277 — "return self.text == name.as_str();"; crates/mu-core/src/rules.rs:541 — "EventKind::Line if event.source == Source::Game && !event.metadata.is_reply() => {"; crates/mu-model/src/server.rs:359 — "for stream in missing.into_iter().filter(\|stream\| !stream.is_internal()) {"; crates/mu-model/src/server.rs:420 — ".filter(\|name\| !name.is_internal() && !layout.is_quiet(name))"; crates/mu-cli/tests/world_config.rs:4082 — "fails_naming(&output, &["games/alpha.toml", "chan", "__player_names"]);"; crates/mu-core/tests/scripts.rs:635 — "(streams(&["main"]), 1)"; crates/mu-core/src/journal/file.rs:2292 — "assert_eq!(journal.read(Seq(1), 10).unwrap().events, [written]);"; crates/mu-tui/tests/app.rs:9384 — "assert!(!holds(&all, "Ann"), "{all:?}");"; crates/mu-tui/tests/app.rs:9368 — "names.iter().any(\|row\| row.contains("Ann   01:23   0s"))," |  | 5 |
| Each rule that matches applies | MET | crates/mu-core/src/rules.rs:630 — "for rule in rules.compiled() {"; crates/mu-core/src/rules.rs:644 — "streams: Streams::new(streams).unwrap_or_else(\|_\| Streams::main()),"; crates/mu-cli/tests/world_config.rs:2685 — ""public,chat\\t[Public] hi\\nchat\\t[Help] yo\\n""; crates/mu-cli/tests/world_config.rs:2701 — ""public,chat\\t[Public] hi\\n""; crates/mu-cli/tests/world_config.rs:2710 — ""main\\tBob says, \\"hi\\"\\n""; crates/mu-cli/tests/world_config.rs:2726 — ""main,chat\\t[Public] Aria says hi\\n""; crates/mu-cli/tests/world_config.rs:2747 — "assert_eq!(match_lines(&config, &["hi"]), "chat,main,bob\\thi\\n");" |  | 5 |
| The reply of a hidden command goes to an internal stream | MET | crates/mu-core/src/session.rs:2268 — "self.record_line(&line, Metadata::player_names(), Streams::main())"; crates/mu-core/src/metadata.rs:102 — "Some(PLAYER_NAMES) => Streams::player_names(),"; crates/mu-core/src/rules.rs:541 — "EventKind::Line if event.source == Source::Game && !event.metadata.is_reply() => {"; crates/mu-core/src/journal/file.rs:623 — "streams: metadata.streams(kept),"; crates/mu-core/tests/player_list.rs:134 — "streams_of(&portal, &["before", "first", "row Bob", "last", "after"]).await,"; crates/mu-core/tests/player_list.rs:157 — "assert_eq!(streams_of(&portal, &["row Bob"]).await, ["__player_names"]);"; crates/mu-core/tests/player_list.rs:172 — "assert_eq!(streams_of(&portal, &["row Cid"]).await, ["main"]);"; crates/mu-cli/tests/older_streams.rs:484 — "assert_eq!(lines, [("before", vec![]), first, row, last]);"; crates/mu-cli/tests/older_streams.rs:492 — "assert_eq!(rig.streams(text).await, "__player_names", "{text}");"; crates/mu-cli/tests/older_streams.rs:507 — "("__player_names".to_owned(), "friends".to_owned())" |  | 5 |
| A span for a migration of the journal | MET | crates/mu-core/src/journal/migrate.rs:263 — "let State::Pending { from, to } = state(path)? else {"; crates/mu-core/src/journal/migrate.rs:268 — ""journal.migration","; crates/mu-core/src/journal/migrate.rs:279 — "span.record("otel.status_code", "ERROR");"; crates/mu-core/src/journal/file.rs:40 — "pub const FORMAT: i64 = 5;"; crates/mu-cli/tests/telemetry.rs:915 — "(Some(Value::IntValue(1)), Some(Value::IntValue(5)))"; crates/mu-cli/tests/telemetry.rs:930 — "(Some(Value::IntValue(2)), Some(Value::IntValue(5)))"; crates/mu-cli/tests/telemetry.rs:939 — "(Some(Value::IntValue(3)), Some(Value::IntValue(5)))"; crates/mu-cli/tests/telemetry.rs:948 — "(Some(Value::IntValue(4)), Some(Value::IntValue(5)))"; crates/mu-cli/tests/telemetry.rs:968 — "assert_eq!(status.code, StatusCode::Error as i32);"; crates/mu-cli/tests/telemetry.rs:992 — "assert_eq!(spans_named(&collector, "journal.migration").len(), 0);" |  | 5 |
| The client takes back the texts that wait when the stream ends | MET | crates/mu-model/src/server.rs:120 — "self.return_waiting(STARTED_AGAIN);"; crates/mu-model/src/server.rs:149 — "self.return_waiting(LOST_SERVER);"; crates/mu-model/src/server.rs:94 — "} => self.fill_again(first_seq, last_seq),"; crates/mu-tui/tests/app.rs:1669 — "assert_eq!(sent(&mut app, "alpha/aria", "one"), []);"; crates/mu-tui/tests/app.rs:1892 — "assert!(shows(&mut app, "1 line of alpha/aria, 1 line of beta/bryn"));"; crates/mu-model/tests/load.rs:262 — "assert_eq!(rig.take_returned(&[(ARIA, "")]), []);"; crates/mu-model/tests/load.rs:266 — "assert_eq!(sends, [(ARIA.to_owned(), "two".to_owned())]);" |  | 5 |
| The client draws the replay of the journal once | MET | crates/mu-model/src/server.rs:185 — "self.start_load(ResetCause::Streams, first, last);"; crates/mu-tui/src/run.rs:387 — "loading \|\| model.seen.load.is_none()"; crates/mu-tui/src/model/panes.rs:47 — "if oldest > state.first().0 && oldest >= state.end().0 {"; crates/mu-cli/tests/client.rs:268 — "assert_eq!(count(b"line-001"), 0, "the client drew the replay");"; crates/mu-tui/tests/update.rs:4332 — "assert_eq!(replay(&mut model, 1..=5), [false, false, true, true, true]);"; crates/mu-tui/tests/app.rs:1012 — "("line 23", "line 40", "say hi".to_owned())" |  | 5 |
| A catch-up ends an edit on the screen | MET | crates/mu-tui/src/model.rs:237 — "let loads = last.loads != self.seen.loads;"; crates/mu-model/src/server.rs:235 — "ResetCause::Streams => None,"; crates/mu-tui/tests/arrange.rs:1272 — "assert_eq!(app.layout().lines(), support::sidebar_place());"; crates/mu-tui/tests/arrange.rs:1315 — "assert!(notices.contains(words), "{notices}");"; crates/mu-tui/tests/app.rs:1027 — "assert_eq!(app.layout().lines(), changed);"; crates/mu-tui/tests/app.rs:1046 — "assert_eq!(screen(&mut app)[10..14], before[10..14]);" |  | 5 |
| A catch-up takes only a quit and its answer | MET | crates/mu-tui/src/update.rs:1079 — "end_drag_in_load(model, mouse);"; crates/mu-tui/src/update.rs:1148 — "} else if let Some(Release::Moved(refused)) = model.edits.release(&model.seen.layout.layout) {"; crates/mu-tui/src/update.rs:507 — "return on_load_key(model, key);"; crates/mu-tui/tests/app.rs:1062 — "assert_eq!(saved(&effects, "mine"), dragged);"; crates/mu-tui/tests/app.rs:1105 — "assert_eq!(after.0, before.0);"; crates/mu-tui/tests/app.rs:1113 — "assert_eq!(after, before);"; crates/mu-cli/tests/client.rs:338 — "assert_eq!(text, "marker");"; crates/mu-tui/tests/update.rs:4459 — "assert!(says_dropped(&mut model) && !asks(&mut model));" |  | 5 |
| The journal holds each line as the game sent it | MET | crates/mu-core/src/session.rs:2275 — "let route = self.judge.take(RuleInput::Line(&masked));"; crates/mu-core/src/session.rs:2283 — "self.record_line(&line, Metadata::default(), streams)"; crates/mu-core/src/script.rs:126 — "fn on_player_line(&self, _line: PlayerLine<'_>, _notes: &mut Vec<Note>) -> HookAction {"; crates/mu-core/src/script.rs:133 — "fn on_idle(&self, _line: &str, _notes: &mut Vec<Note>) -> HookAction {"; crates/mu-core/tests/scripts.rs:724 — "(text, streams(&["pages"]))"; crates/mu-core/tests/scripts.rs:726 — "assert_eq!(count_beeps(&portal), 1);" |  | 5 |
| A hook can change a line from the player | MET | crates/mu-core/src/session.rs:2348 — "let send = run_player_hooks(&self.settings.hooks, line, &mut notes);"; crates/mu-core/src/session.rs:2352 — "PlayerSend::Gagged => return Ok(None),"; crates/mu-core/src/session.rs:2360 — "self.script_error("line-break", LINE_BREAK_ERROR, depth)"; crates/mu-core/src/script.rs:173 — "HookAction::Change { text } => hooked.text = text,"; crates/mu-core/tests/scripts.rs:81 — "assert_eq!(game.wait_for_lines(2).await[1], "say hi");"; crates/mu-core/tests/scripts.rs:85 — "(EventKind::Input, "say hi")"; crates/mu-core/tests/scripts.rs:106 — ".all(\|event\| !event.text.contains("secret plan"))"; crates/mu-core/tests/scripts.rs:306 — "assert_eq!(of_kind(&portal, EventKind::ScriptError).len(), 1);"; crates/mu-core/tests/scripts.rs:307 — "assert_eq!(of_kind(&portal, EventKind::Input), []);" |  | 5 |
| A hook can refuse a line from the player | MET | crates/mu-core/src/session.rs:2355 — "self.record(EventKind::Echo, Origin::Script, &text, depth)"; crates/mu-core/src/script.rs:179 — "hooked.refused = Some(text);"; crates/mu-core/tests/scripts.rs:680 — "assert_eq!(reply, Ok(None));"; crates/mu-core/tests/scripts.rs:682 — "assert_eq!(game.lines().len(), 1, "only the login reached the game");"; crates/mu-core/tests/scripts.rs:683 — "assert_eq!(input_kinds(&portal), [EventKind::Echo]);"; crates/mu-core/tests/scripts.rs:687 — "("not here: secret plan", Source::Script)" |  | 5 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A rule changes while a client reads | [{"file":"crates/mu-cli/tests/resume.rs","test":"a_rule_changes_while_a_client_reads"},{"file":"crates/mu-cli/tests/client_library.rs","test":"a_change_of_the_streams_counts_no_loss"},{"file":"crates/mu-client/src/events.rs","test":"events::tests::a_change_of_the_streams_waits_for_nothing"}] | covered | pass | 5 |
| A position in the journal of the server | [{"file":"crates/mu-cli/tests/resume.rs","test":"a_stream_from_a_position_resumes"}] | covered | pass | 5 |
| A position of another journal | [{"file":"crates/mu-cli/tests/resume.rs","test":"a_position_of_another_journal_starts_again"}] | covered | pass | 5 |
| A position past the end of the journal | [{"file":"crates/mu-cli/tests/resume.rs","test":"a_position_past_the_end_starts_again"}] | covered | pass | 5 |
| A position at the largest number | [{"file":"crates/mu-cli/tests/resume.rs","test":"a_position_at_the_largest_number_starts_again"}] | covered | pass | 5 |
| No position | [{"file":"crates/mu-cli/tests/resume.rs","test":"a_stream_with_no_position_starts_from_the_first_event"}] | covered | pass | 5 |
| A position with another version of the streams | [{"file":"crates/mu-cli/tests/resume.rs","test":"a_position_with_another_version_of_the_streams"}] | covered | pass | 5 |
| A line moves to another pane | [{"file":"crates/mu-model/tests/load.rs","test":"a_line_moves_to_another_pane"},{"file":"crates/mu-tui/tests/app.rs","test":"a_change_of_the_streams_while_scrolled_back"}] | covered | pass | 5 |
| A pane that is scrolled back | [{"file":"crates/mu-tui/tests/app.rs","test":"a_change_of_the_streams_while_scrolled_back"},{"file":"crates/mu-model/tests/load.rs","test":"a_scrolled_pane_goes_to_the_newest_line"}] | covered | pass | 5 |
| A line of the client itself | [{"file":"crates/mu-model/tests/load.rs","test":"the_lines_of_the_client_stay"}] | covered | pass | 5 |
| A journal with 3 events | [{"file":"crates/mu-model/tests/load.rs","test":"a_load_gives_one_change_at_its_end"}] | covered | pass | 5 |
| A refused text during the load | [{"file":"crates/mu-model/tests/load.rs","test":"a_refused_text_during_a_load"}] | covered | pass | 5 |
| A snapshot during the load | [{"file":"crates/mu-model/tests/load.rs","test":"a_snapshot_counts_the_load"}] | covered | pass | 5 |
| A load between two snapshots | [{"file":"crates/mu-model/tests/load.rs","test":"a_snapshot_after_the_load_counts_it"}] | covered | pass | 5 |
| The first line after the load | [{"file":"crates/mu-model/tests/load.rs","test":"the_first_line_after_the_load"}] | covered | pass | 5 |
| Other streams of the same journal | [{"file":"crates/mu-model/tests/load.rs","test":"an_edit_of_the_layout_goes_on"}] | covered | pass | 5 |
| An edit that the client saves | [{"file":"crates/mu-model/tests/layout_edit.rs","test":"an_edit_ends_with_a_save"}] | covered | pass | 5 |
| An edit that the client gives up | [{"file":"crates/mu-model/tests/layout_edit.rs","test":"an_edit_ends_with_no_save"}] | covered | pass | 5 |
| The focus moves during an edit | [{"file":"crates/mu-model/tests/layout_edit.rs","test":"a_move_of_the_focus_ends_an_edit"}] | covered | pass | 5 |
| A late step during a new edit | [{"file":"crates/mu-model/tests/layout_edit.rs","test":"a_late_step_leaves_a_new_edit"}] | covered | pass | 5 |
| A late step | [{"file":"crates/mu-model/tests/layout_edit.rs","test":"a_late_step_changes_nothing"}] | covered | pass | 5 |
| The streams change during an edit | [{"file":"crates/mu-model/tests/load.rs","test":"an_edit_of_the_layout_goes_on"},{"file":"crates/mu-tui/tests/app.rs","test":"a_change_of_the_streams_in_arrange_mode"}] | covered | pass | 5 |
| A pending journal migration | [{"file":"crates/mu-cli/tests/migrate.rs","test":"a_pending_journal_migration"}] | covered | pass | 5 |
| Nothing pending | [{"file":"crates/mu-cli/tests/migrate.rs","test":"nothing_pending"}] | covered | pass | 5 |
| A journal of the format 1 | [{"file":"crates/mu-cli/tests/migrate.rs","test":"a_journal_of_the_format_1"},{"file":"crates/mu-cli/tests/journal_migration.rs","test":"a_journal_of_the_format_1_opens"}] | covered | pass | 5 |
| A journal that does not check | [{"file":"crates/mu-cli/tests/migrate.rs","test":"a_journal_that_does_not_check"}] | covered | pass | 5 |
| A line that was read moves | [{"file":"crates/mu-server/src/presence/tests.rs","test":"presence::tests::a_line_that_was_read_moves"},{"file":"crates/mu-server/src/presence/tests.rs","test":"presence::tests::a_device_keeps_what_it_read"},{"file":"crates/mu-model/tests/load.rs","test":"a_moved_line_that_another_client_read"}] | covered | pass | 5 |
| A line that was not read moves | [{"file":"crates/mu-server/src/presence/tests.rs","test":"presence::tests::a_line_that_was_not_read_moves"}] | covered | pass | 5 |
| A line moves below a line that was read | [{"file":"crates/mu-server/src/presence/tests.rs","test":"presence::tests::a_line_moves_below_a_line_that_was_read"},{"file":"crates/mu-server/src/presence/tests.rs","test":"presence::tests::a_change_of_the_streams_lowers_no_position"}] | covered | pass | 5 |
| An unread line that the change does not touch | [{"file":"crates/mu-server/src/presence/tests.rs","test":"presence::tests::an_unread_line_that_the_change_does_not_touch"},{"file":"crates/mu-core/src/judge.rs","test":"judge::tests::a_pass_moves_only_the_lines_that_change"}] | covered | pass | 5 |
| A change while the server is stopped | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_change_of_the_rules_while_the_server_is_stopped"}] | covered | pass | 5 |
| A line of the game has no metadata | [{"file":"crates/mu-cli/tests/journal.rs","test":"a_line_of_the_game_has_no_metadata"}] | covered | pass | 5 |
| Metadata of 4096 bytes and one more | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"metadata_of_4096_bytes_and_one_more"}] | covered | pass | 5 |
| A key that is there two times | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_key_two_times_in_a_backup_line"}] | covered | pass | 5 |
| A key of a later build | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_key_of_a_later_build"}] | covered | pass | 5 |
| A rule that changes the streams | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_rule_that_changes_the_streams"}] | covered | pass | 5 |
| A rule that changes only a color | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_rule_that_changes_only_a_color"}] | covered | pass | 5 |
| A restart with the same rules | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_restart_with_the_same_rules"}] | covered | pass | 5 |
| A world that leaves the configuration | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_world_that_leaves_the_configuration"}] | covered | pass | 5 |
| The rules changed while the client was away | [{"file":"crates/mu-cli/tests/resume.rs","test":"the_rules_changed_while_the_client_was_away"},{"file":"crates/mu-client/src/events.rs","test":"events::tests::another_version_of_the_streams_resets"}] | covered | pass | 5 |
| A live event and a replay | [{"file":"crates/mu-cli/tests/journal.rs","test":"a_live_event_and_a_replay"}] | covered | pass | 5 |
| No event without a stream | [{"file":"crates/mu-cli/tests/journal.rs","test":"no_event_without_a_stream"}] | covered | pass | 5 |
| Resume after a cut connection | [{"file":"crates/mu-cli/tests/resume.rs","test":"resume_after_cut_connection"}] | covered | pass | 5 |
| Resume after a restart of the server | [{"file":"crates/mu-cli/tests/resume.rs","test":"resume_after_server_restart"},{"file":"crates/mu-cli/tests/resume.rs","test":"resume_after_clean_end"}] | covered | pass | 5 |
| Resume after a restart of a server with a journal file | [{"file":"crates/mu-cli/tests/resume.rs","test":"resume_after_restart_with_a_journal_file"}] | covered | pass | 5 |
| Resume after the journal dropped the next number | [{"file":"crates/mu-server/src/service.rs","test":"service::tests::a_resume_after_the_journal_dropped_the_next_number"}] | covered | pass | 5 |
| The journal changes again before the new subscribe | [{"file":"crates/mu-client/src/events.rs","test":"events::tests::the_journal_changes_again_before_the_new_subscribe"}] | covered | pass | 5 |
| A resume names the last number | [{"file":"crates/mu-client/src/events.rs","test":"events::tests::a_resume_names_the_last_number"}] | covered | pass | 5 |
| A test recomputes the chain | [{"file":"crates/mu-cli/tests/journal.rs","test":"a_test_recomputes_the_chain"}] | covered | pass | 5 |
| Events outlive a restart | [{"file":"crates/mu-cli/tests/journal.rs","test":"events_outlive_a_restart"}] | covered | pass | 5 |
| A read of one world after a restart | [{"file":"crates/mu-core/src/journal/file.rs","test":"journal::file::tests::a_read_of_one_world_after_a_restart"}] | covered | pass | 5 |
| A file that is not a journal fails the check | [{"file":"crates/mu-cli/tests/journal.rs","test":"the_check_of_a_restart_reads_the_file"}] | covered | pass | 5 |
| A missing directory passes the check | [{"file":"crates/mu-cli/tests/journal.rs","test":"a_missing_directory_passes_the_check"}] | covered | pass | 5 |
| An older format passes the check | [{"file":"crates/mu-cli/tests/journal.rs","test":"an_older_format_passes_the_check"}] | covered | pass | 5 |
| The format 2 passes the check | [{"file":"crates/mu-cli/tests/journal.rs","test":"the_format_2_passes_the_check"}] | covered | pass | 5 |
| A later format fails the check | [{"file":"crates/mu-cli/tests/journal.rs","test":"a_later_format_fails_the_check"}] | covered | pass | 5 |
| The format 3 passes the check | [{"file":"crates/mu-cli/tests/journal.rs","test":"the_format_3_passes_the_check"}] | covered | pass | 5 |
| The format 4 passes the check | [{"file":"crates/mu-cli/tests/journal.rs","test":"the_format_4_passes_the_check"}] | covered | pass | 5 |
| The ids of two worlds | [{"file":"crates/mu-cli/tests/journal.rs","test":"the_ids_of_two_worlds"}] | covered | pass | 5 |
| An id outlives a restart | [{"file":"crates/mu-cli/tests/journal.rs","test":"an_id_outlives_a_restart"}] | covered | pass | 5 |
| A loaded world with no event | [{"file":"crates/mu-cli/tests/journal.rs","test":"a_loaded_world_with_no_event"}] | covered | pass | 5 |
| The first event stores the id of the load | [{"file":"crates/mu-core/src/journal/file.rs","test":"journal::file::tests::the_first_event_stores_the_id_of_the_load"},{"file":"crates/mu-core/src/journal.rs","test":"journal::tests::the_first_event_stores_the_id_of_the_load"},{"file":"crates/mu-core/src/journal/file.rs","test":"journal::file::tests::an_event_holds_the_id_of_its_world"},{"file":"crates/mu-core/src/journal.rs","test":"journal::tests::an_event_holds_the_id_of_its_world"}] | covered | pass | 5 |
| A journal file of an older build | [{"file":"crates/mu-cli/tests/journal.rs","test":"a_journal_file_of_an_older_build"}] | covered | pass | 5 |
| A journal of an older format | [{"file":"crates/mu-cli/tests/doctor.rs","test":"a_journal_of_an_older_format"}] | covered | pass | 5 |
| A journal of a later format | [{"file":"crates/mu-cli/tests/doctor.rs","test":"a_journal_of_a_later_format"}] | covered | pass | 5 |
| A file that is not a journal | [{"file":"crates/mu-cli/tests/doctor.rs","test":"a_file_that_is_not_a_journal"}] | covered | pass | 5 |
| A current journal | [{"file":"crates/mu-cli/tests/doctor.rs","test":"a_current_journal"}] | covered | pass | 5 |
| A server with a memory journal | [{"file":"crates/mu-cli/tests/doctor.rs","test":"a_server_with_a_memory_journal"}] | covered | pass | 5 |
| A memory journal with no server | [{"file":"crates/mu-cli/tests/doctor.rs","test":"a_memory_journal_with_no_server"}] | covered | pass | 5 |
| A fix of an old journal | [{"file":"crates/mu-cli/tests/doctor.rs","test":"a_fix_of_an_old_journal"}] | covered | pass | 5 |
| A fix of an open socket directory | [{"file":"crates/mu-cli/tests/doctor.rs","test":"a_fix_of_an_open_socket_directory"}] | covered | pass | 5 |
| A problem that no fix solves | [{"file":"crates/mu-cli/tests/doctor.rs","test":"a_problem_that_no_fix_solves"}] | covered | pass | 5 |
| A restore of a version 1 backup | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_restore_of_a_version_1_backup"}] | covered | pass | 5 |
| A backup of the restored journal has the version 3 | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_backup_of_the_restored_journal_has_the_version_3"}] | covered | pass | 5 |
| A changed text in a version 1 backup | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_changed_text_in_a_version_1_backup"}] | covered | pass | 5 |
| A restore of a version 2 backup | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_restore_of_a_version_2_backup"}] | covered | pass | 5 |
| A changed stream in a version 2 backup | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_changed_stream_in_a_version_2_backup"}] | covered | pass | 5 |
| The header of a backup | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"the_header_names_the_journal"}] | covered | pass | 5 |
| The time of an event | [{"file":"crates/mu-cli/src/backup_format.rs","test":"backup_format::tests::the_time_is_a_string"}] | covered | pass | 5 |
| A rename during a backup | [{"file":"crates/mu-server/src/backup.rs","test":"backup::tests::a_rename_between_two_pages_keeps_the_first_name"}] | covered | pass | 5 |
| The world of an event after a rename | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"the_world_of_an_event_after_a_rename"}] | covered | pass | 5 |
| The metadata of an event line | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"the_metadata_of_an_event_line"}] | covered | pass | 5 |
| A backup matches its schema | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_backup_matches_its_schema"},{"file":"crates/mu-cli/src/backup_format.rs","test":"backup_format::tests::each_kind_and_source_matches_the_schema"}] | covered | pass | 5 |
| The journal goes on after a restore | [{"file":"crates/mu-core/src/journal/file.rs","test":"journal::file::tests::the_journal_goes_on_after_a_restore"},{"file":"crates/mu-cli/tests/journal_backup.rs","test":"the_journal_goes_on_after_a_restore"}] | covered | pass | 5 |
| A restored world keeps its id | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_restored_world_keeps_its_key"}] | covered | pass | 5 |
| A changed text | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_changed_text_names_its_line"}] | covered | pass | 5 |
| A backup that ends early | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_backup_that_ends_early_fails"}] | covered | pass | 5 |
| A later version | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_later_version_names_line_1"}] | covered | pass | 5 |
| A line that is not JSON | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_line_that_is_not_json_names_its_line"}] | covered | pass | 5 |
| A version 2 line with no world id | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_version_2_line_without_a_world_key_is_refused"}] | covered | pass | 5 |
| A version 1 line with a world id | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_version_1_line_with_a_world_key_is_refused"}] | covered | pass | 5 |
| A world id with two names | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"an_id_with_two_world_names_is_refused"}] | covered | pass | 5 |
| An encrypted backup of an empty journal | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"an_empty_journal_for_a_recipient"}] | covered | pass | 5 |
| An encrypted backup to a file that exists | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_file_that_exists_asks_for_no_backup_passphrase"},{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_file_that_exists_is_kept"}] | covered | pass | 5 |
| The lines of a file of the format 4 | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"the_lines_of_a_file_of_the_format_4"}] | covered | pass | 5 |
| A journal of a later format | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"a_journal_of_a_later_format_stops_the_start"}] | covered | pass | 5 |
| A journal of the format 1 | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"a_journal_of_the_format_1_opens"}] | covered | pass | 5 |
| A journal of the format 2 | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"a_journal_of_the_format_2"}] | covered | pass | 5 |
| The journal goes on after a migration | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"the_journal_goes_on_after_a_migration"}] | covered | pass | 5 |
| An empty journal of the format 1 | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"an_empty_journal_of_the_format_1_opens"}] | covered | pass | 5 |
| A journal of the format 3 | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"a_journal_of_the_format_3"}] | covered | pass | 5 |
| A journal of the format 4 | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"a_journal_of_the_format_4"}] | covered | pass | 5 |
| The copy of a migration | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"the_copy_of_a_migration"}] | covered | pass | 5 |
| The copy of a file of the format 2 | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"the_copy_of_a_file_of_the_format_2"}] | covered | pass | 5 |
| The copy outlives a restart | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"the_copy_outlives_a_restart"}] | covered | pass | 5 |
| The copy keeps the removed prompts | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"the_copy_keeps_the_removed_prompts"}] | covered | pass | 5 |
| The line of a migration | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"the_line_of_a_migration"}] | covered | pass | 5 |
| The line of a move from the format 2 | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"the_line_of_a_move_from_the_format_2"}] | covered | pass | 5 |
| No line for a current file | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"no_line_for_a_current_file"}] | covered | pass | 5 |
| A journal of the format 3 with empty prompts | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"a_journal_of_the_format_3_with_empty_prompts"}] | covered | pass | 5 |
| The next event after a removal | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"the_next_event_after_a_removal"}] | covered | pass | 5 |
| A search after a removal | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"a_search_after_a_removal"}] | covered | pass | 5 |
| A journal of only empty prompts | [{"file":"crates/mu-core/src/journal/migrate.rs","test":"journal::migrate::tests::a_journal_of_only_empty_prompts_becomes_empty"}] | covered | pass | 5 |
| A journal of the format 1 with empty prompts | [{"file":"crates/mu-core/src/journal/migrate.rs","test":"journal::migrate::tests::a_journal_of_the_format_1_loses_its_empty_prompts"}] | covered | pass | 5 |
| A journal that starts after its first event | [{"file":"crates/mu-core/src/journal/migrate.rs","test":"journal::migrate::tests::a_removal_keeps_the_hash_of_an_anchor_above_zero"}] | covered | pass | 5 |
| The journal id after a removal | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"a_removal_gives_a_new_journal_id"}] | covered | pass | 5 |
| A new file that lacks a line | [{"file":"crates/mu-core/src/journal/migrate.rs","test":"journal::migrate::tests::a_new_file_that_lacks_a_line_fails_the_comparison"}] | covered | pass | 5 |
| The line of the server with a removal | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"the_line_of_the_server_with_a_removal"}] | covered | pass | 5 |
| The line of the verb with a removal | [{"file":"crates/mu-cli/tests/migrate.rs","test":"the_line_of_the_verb_with_a_removal"}] | covered | pass | 5 |
| The line of a move that removes one prompt | [{"file":"crates/mu-core/src/journal/migrate.rs","test":"journal::migrate::tests::the_words_of_the_count"},{"file":"crates/mu-cli/tests/journal_migration.rs","test":"the_line_of_the_server_with_a_removal"}] | covered | pass | 5 |
| The line of a move with no removal | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"the_line_of_a_move_with_no_removal"}] | covered | pass | 5 |
| A new rule | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_new_rule"}] | covered | pass | 5 |
| A rule that went | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_rule_that_went"}] | covered | pass | 5 |
| A change while the server is stopped | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_change_while_the_server_is_stopped"}] | covered | pass | 5 |
| A world that left the configuration | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_world_that_left_the_configuration"}] | covered | pass | 5 |
| A search for the IC lines | [{"file":"crates/mu-cli/tests/search.rs","test":"a_rule_that_takes_a_line_out_of_the_ic_lines"},{"file":"crates/mu-cli/tests/search.rs","test":"a_line_with_the_stream_main_and_another_stream"}] | covered | pass | 5 |
| A restored line | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_restored_line"}] | covered | pass | 5 |
| A change of another rule during a capture | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_change_of_another_rule_during_a_capture"}] | covered | pass | 5 |
| The rule of the capture goes | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"the_rule_of_the_capture_goes"}] | covered | pass | 5 |
| Another setting during a capture | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"another_setting_during_a_capture"}] | covered | pass | 5 |
| A new name of the rule during a capture | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_new_name_of_the_rule_during_a_capture"}] | covered | pass | 5 |
| A stream from the middle of a capture | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_stream_from_the_middle_of_a_capture"}] | covered | pass | 5 |
| A bad name in older lines | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_bad_name_in_older_lines"}] | covered | pass | 5 |
| A slow match in older lines | [{"file":"crates/mu-core/src/judge.rs","test":"judge::tests::a_slow_match_in_older_lines"}] | covered | pass | 5 |
| A connect after a slow match in older lines | [{"file":"crates/mu-core/src/judge.rs","test":"judge::tests::a_connect_after_a_slow_match_in_older_lines"},{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_bad_name_in_older_lines"}] | covered | pass | 5 |
| A rule names an internal stream | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_cannot_name_an_internal_stream"}] | covered | pass | 5 |
| A capture names an internal stream | [{"file":"crates/mu-core/tests/scripts.rs","test":"a_capture_cannot_name_an_internal_stream"}] | covered | pass | 5 |
| A hidden reply after a restart | [{"file":"crates/mu-core/src/journal/file.rs","test":"journal::file::tests::an_internal_stream_outlives_a_reopen"}] | covered | pass | 5 |
| A wildcard does not match | [{"file":"crates/mu-tui/tests/app.rs","test":"a_hidden_line_matches_no_wildcard"},{"file":"crates/mu-tui/tests/app.rs","test":"a_hidden_line_gives_no_missing_output_notice"},{"file":"crates/mu-tui/tests/app.rs","test":"a_hidden_line_does_not_mark_its_world"}] | covered | pass | 5 |
| The exact name shows the stream | [{"file":"crates/mu-tui/tests/app.rs","test":"the_exact_name_shows_a_reply"}] | covered | pass | 5 |
| Two rules match | [{"file":"crates/mu-cli/tests/world_config.rs","test":"two_rules_match"}] | covered | pass | 5 |
| A character rule and a global rule | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_character_rule_and_a_global_rule"}] | covered | pass | 5 |
| No match | [{"file":"crates/mu-cli/tests/world_config.rs","test":"no_match"}] | covered | pass | 5 |
| A rule that names main | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_that_names_main"}] | covered | pass | 5 |
| Two rules name one stream | [{"file":"crates/mu-cli/tests/world_config.rs","test":"two_rules_name_one_stream"}] | covered | pass | 5 |
| A hidden reply between other lines | [{"file":"crates/mu-core/tests/player_list.rs","test":"a_hidden_reply_goes_to_its_stream"}] | covered | pass | 5 |
| A rule that matches a row | [{"file":"crates/mu-core/tests/player_list.rs","test":"a_rule_does_not_run_on_a_hidden_reply"},{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_rule_that_matches_a_row_of_an_older_reply"}] | covered | pass | 5 |
| A reply that the user typed | [{"file":"crates/mu-core/tests/player_list.rs","test":"a_typed_reply_after_the_hidden_one_shows"}] | covered | pass | 5 |
| The metadata of a reply | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"the_metadata_of_a_reply"}] | covered | pass | 5 |
| A reply of a world that left the configuration | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_reply_of_a_world_that_left_the_configuration"}] | covered | pass | 5 |
| The span of a migration | [{"file":"crates/mu-cli/tests/telemetry.rs","test":"span_of_a_migration"}] | covered | pass | 5 |
| The span of a move from the format 2 | [{"file":"crates/mu-cli/tests/telemetry.rs","test":"the_span_of_a_move_from_the_format_2"}] | covered | pass | 5 |
| No span for a current file | [{"file":"crates/mu-cli/tests/telemetry.rs","test":"no_migration_span_for_a_current_file"}] | covered | pass | 5 |
| The span of a move from the format 3 | [{"file":"crates/mu-cli/tests/telemetry.rs","test":"the_span_of_a_move_from_the_format_3"}] | covered | pass | 5 |
| The span of a move from the format 4 | [{"file":"crates/mu-cli/tests/telemetry.rs","test":"the_span_of_a_move_from_the_format_4"}] | covered | pass | 5 |
| The stream ends while lines wait | [{"file":"crates/mu-tui/tests/app.rs","test":"the_stream_ends_while_lines_wait"}] | covered | pass | 5 |
| Lines of two worlds wait | [{"file":"crates/mu-tui/tests/app.rs","test":"lines_of_two_worlds_wait"}] | covered | pass | 5 |
| The server resets while lines wait | [{"file":"crates/mu-tui/tests/app.rs","test":"the_server_resets_while_lines_wait"}] | covered | pass | 5 |
| The streams change while a line waits | [{"file":"crates/mu-model/tests/load.rs","test":"a_waiting_text_stays"}] | covered | pass | 5 |
| The replay at the start | [{"file":"crates/mu-cli/tests/client.rs","test":"the_replay_is_drawn_once"}] | covered | pass | 5 |
| The scrollback is whole | [{"file":"crates/mu-cli/tests/client.rs","test":"the_replay_is_drawn_once"}] | covered | pass | 5 |
| A Reset in the middle of a session | [{"file":"crates/mu-tui/tests/update.rs","test":"a_reset_in_the_middle_of_a_session"}] | covered | pass | 5 |
| A world sends a line during the catch-up | [{"file":"crates/mu-tui/tests/update.rs","test":"a_live_event_after_the_live_point_draws"}] | covered | pass | 5 |
| A journal with no event | [{"file":"crates/mu-cli/tests/client.rs","test":"no_worlds"},{"file":"crates/mu-tui/tests/update.rs","test":"an_empty_journal_starts_no_catch_up"}] | covered | pass | 5 |
| A Reset to an empty journal during a catch-up | [{"file":"crates/mu-tui/tests/update.rs","test":"a_reset_to_an_empty_journal_ends_the_catch_up"}] | covered | pass | 5 |
| A Reset in arrange mode | [{"file":"crates/mu-tui/tests/arrange.rs","test":"a_reset_in_arrange_mode"}] | covered | pass | 5 |
| A Reset during a drag | [{"file":"crates/mu-tui/tests/arrange.rs","test":"a_reset_during_a_drag"}] | partial | pass | 5 |
| A Reset with texts that wait | [{"file":"crates/mu-tui/tests/app.rs","test":"a_catch_up_gives_the_waiting_texts_back"}] | covered | pass | 5 |
| A Reset with the list of commands open | [{"file":"crates/mu-tui/tests/app.rs","test":"a_reset_closes_the_list_of_commands"}] | covered | pass | 5 |
| The streams change in arrange mode | [{"file":"crates/mu-tui/tests/app.rs","test":"a_change_of_the_streams_in_arrange_mode"}] | covered | pass | 5 |
| The streams change with the list of commands open | [{"file":"crates/mu-tui/tests/app.rs","test":"a_change_of_the_streams_with_the_list_of_commands_open"}] | covered | pass | 5 |
| Quit during a catch-up | [{"file":"crates/mu-cli/tests/client.rs","test":"quit_during_a_catch_up"},{"file":"crates/mu-tui/tests/question.rs","test":"the_box_of_a_catch_up_asks"}] | covered | pass | 5 |
| Keys, a paste and the mouse do nothing | [{"file":"crates/mu-cli/tests/client.rs","test":"input_during_a_catch_up_is_lost"},{"file":"crates/mu-tui/tests/update.rs","test":"no_input_acts_during_a_catch_up"}] | covered | pass | 5 |
| A key sequence of quit | [{"file":"crates/mu-tui/tests/update.rs","test":"a_key_sequence_quits_during_a_catch_up"}] | covered | pass | 5 |
| Esc keeps the client | [{"file":"crates/mu-tui/tests/update.rs","test":"esc_keeps_the_client_during_a_catch_up"}] | covered | pass | 5 |
| A letter while the quit waits | [{"file":"crates/mu-tui/tests/update.rs","test":"a_letter_while_the_quit_of_a_catch_up_waits"}] | covered | pass | 5 |
| Keys act after the live point | [{"file":"crates/mu-tui/tests/update.rs","test":"keys_act_after_the_live_point"}] | covered | pass | 5 |
| The release of a border when the streams change | [{"file":"crates/mu-tui/tests/app.rs","test":"a_release_of_a_border_during_a_change_of_the_streams"},{"file":"crates/mu-tui/tests/app.rs","test":"a_release_of_a_border_while_a_quit_asks_during_a_change_of_the_streams"}] | covered | pass | 5 |
| A rule and a script leave the text alone | [{"file":"crates/mu-core/tests/scripts.rs","test":"a_rule_and_a_script_leave_the_text_alone"}] | covered | pass | 5 |
| A hook replaces a player line | [{"file":"crates/mu-core/tests/scripts.rs","test":"hook_replaces_player_line"}] | covered | pass | 5 |
| A hook puts a line break in a player line | [{"file":"crates/mu-core/tests/scripts.rs","test":"hook_line_break_is_dropped"}] | covered | pass | 5 |
| A hook gags a player line | [{"file":"crates/mu-core/tests/scripts.rs","test":"hook_gags_player_line"}] | covered | pass | 5 |
| A hook refuses a player line | [{"file":"crates/mu-core/tests/scripts.rs","test":"a_hook_refuses_a_player_line"}] | covered | pass | 5 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-core --test scripts --test hook_contract --locked` (round 5)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/^metadata::tests/)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/^journal::/)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/^journal::file::/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked` (round 5)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/^journal::migrate::/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked` (round 5)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(migrate) or binary(doctor) or test(/passes_the_check|fails_the_check|span_of_a_m|no_migration_span/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked` (round 5)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/fingerprint/)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/a_pass|slow_match_in_older|fails_in_a_pass/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/rules_match|character_rule|no_match|names_main|name_one_stream/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_rule_that_takes_a_line_out_of_the_ic_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-core -p mu-cli -p mu-tui --locked -E 'test(/hidden_reply|of_a_reply|a_reply_of_a_world|internal_stream|typed_reply|a_hidden_line|shows_a_reply/)'` (round 5)
- exit 0: `cargo run -p mu-core --release --locked --example ic_search_cost -- target/ic-search-cost` (round 5)
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=a_journal_that_fails_in_the_pass_of_a_start)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test portal --test connection --locked -E 'test(/in_the_pass_after_a_restore|names_the_rules_again|secret_ends_the_capture/)'` (round 5)
- exit 0: `cargo nextest run -p mu-client -p mu-cli --locked -E 'package(mu-client) or binary(resume) or test(=a_change_of_the_streams_counts_no_loss)'` (round 5)
- exit 0: `cargo nextest run -p mu-model -p mu-tui --locked` (round 5)
- exit 0: `cargo nextest run -p mu-tui --locked` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/^presence::tests/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(/while_the_server_is_stopped|came_back_stays_read/)'` (round 5)
- exit 0: `mise run docs:check` (round 5)
- exit 0: `mise run lint:changes` (round 5)
- exit 0: `mise run check` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=a_rule_changes_while_a_client_reads)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_change_of_the_streams_counts_no_loss)'` (round 5)
- exit 0: `cargo nextest run -p mu-client --locked -E 'test(=events::tests::a_change_of_the_streams_waits_for_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=a_stream_from_a_position_resumes)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=a_position_of_another_journal_starts_again)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=a_position_past_the_end_starts_again)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=a_position_at_the_largest_number_starts_again)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=a_stream_with_no_position_starts_from_the_first_event)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=a_position_with_another_version_of_the_streams)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=a_line_moves_to_another_pane)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_change_of_the_streams_while_scrolled_back)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=a_scrolled_pane_goes_to_the_newest_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=the_lines_of_the_client_stay)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=a_load_gives_one_change_at_its_end)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=a_refused_text_during_a_load)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=a_snapshot_counts_the_load)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=a_snapshot_after_the_load_counts_it)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=the_first_line_after_the_load)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=an_edit_of_the_layout_goes_on)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test layout_edit --locked -E 'test(=an_edit_ends_with_a_save)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test layout_edit --locked -E 'test(=an_edit_ends_with_no_save)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test layout_edit --locked -E 'test(=a_move_of_the_focus_ends_an_edit)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test layout_edit --locked -E 'test(=a_late_step_leaves_a_new_edit)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test layout_edit --locked -E 'test(=a_late_step_changes_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_change_of_the_streams_in_arrange_mode)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test migrate --locked -E 'test(=a_pending_journal_migration)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test migrate --locked -E 'test(=nothing_pending)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test migrate --locked -E 'test(=a_journal_of_the_format_1)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_journal_of_the_format_1_opens)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test migrate --locked -E 'test(=a_journal_that_does_not_check)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(=presence::tests::a_line_that_was_read_moves)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(=presence::tests::a_device_keeps_what_it_read)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=a_moved_line_that_another_client_read)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(=presence::tests::a_line_that_was_not_read_moves)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(=presence::tests::a_line_moves_below_a_line_that_was_read)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(=presence::tests::a_change_of_the_streams_lowers_no_position)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(=presence::tests::an_unread_line_that_the_change_does_not_touch)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=judge::tests::a_pass_moves_only_the_lines_that_change)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_change_of_the_rules_while_the_server_is_stopped)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_line_of_the_game_has_no_metadata)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=metadata_of_4096_bytes_and_one_more)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_key_two_times_in_a_backup_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_key_of_a_later_build)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_rule_that_changes_the_streams)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_rule_that_changes_only_a_color)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_restart_with_the_same_rules)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_world_that_leaves_the_configuration)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=the_rules_changed_while_the_client_was_away)'` (round 5)
- exit 0: `cargo nextest run -p mu-client --locked -E 'test(=events::tests::another_version_of_the_streams_resets)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_live_event_and_a_replay)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=no_event_without_a_stream)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=resume_after_cut_connection)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=resume_after_server_restart)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=resume_after_clean_end)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=resume_after_restart_with_a_journal_file)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(=service::tests::a_resume_after_the_journal_dropped_the_next_number)'` (round 5)
- exit 0: `cargo nextest run -p mu-client --locked -E 'test(=events::tests::the_journal_changes_again_before_the_new_subscribe)'` (round 5)
- exit 0: `cargo nextest run -p mu-client --locked -E 'test(=events::tests::a_resume_names_the_last_number)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_test_recomputes_the_chain)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=events_outlive_a_restart)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::file::tests::a_read_of_one_world_after_a_restart)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=the_check_of_a_restart_reads_the_file)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_missing_directory_passes_the_check)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=an_older_format_passes_the_check)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=the_format_2_passes_the_check)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_later_format_fails_the_check)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=the_format_3_passes_the_check)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=the_format_4_passes_the_check)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=the_ids_of_two_worlds)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=an_id_outlives_a_restart)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_loaded_world_with_no_event)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::file::tests::the_first_event_stores_the_id_of_the_load)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::tests::the_first_event_stores_the_id_of_the_load)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::file::tests::an_event_holds_the_id_of_its_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::tests::an_event_holds_the_id_of_its_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_journal_file_of_an_older_build)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(=a_journal_of_an_older_format)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(=a_journal_of_a_later_format)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(=a_file_that_is_not_a_journal)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(=a_current_journal)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(=a_server_with_a_memory_journal)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(=a_memory_journal_with_no_server)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(=a_fix_of_an_old_journal)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(=a_fix_of_an_open_socket_directory)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(=a_problem_that_no_fix_solves)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_restore_of_a_version_1_backup)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_backup_of_the_restored_journal_has_the_version_3)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_changed_text_in_a_version_1_backup)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_restore_of_a_version_2_backup)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_changed_stream_in_a_version_2_backup)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=the_header_names_the_journal)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(=backup_format::tests::the_time_is_a_string)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(=backup::tests::a_rename_between_two_pages_keeps_the_first_name)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=the_world_of_an_event_after_a_rename)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=the_metadata_of_an_event_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_backup_matches_its_schema)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(=backup_format::tests::each_kind_and_source_matches_the_schema)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::file::tests::the_journal_goes_on_after_a_restore)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=the_journal_goes_on_after_a_restore)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_restored_world_keeps_its_key)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_changed_text_names_its_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_backup_that_ends_early_fails)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_later_version_names_line_1)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_line_that_is_not_json_names_its_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_version_2_line_without_a_world_key_is_refused)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_version_1_line_with_a_world_key_is_refused)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=an_id_with_two_world_names_is_refused)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_lines_of_a_file_of_the_format_4)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::migrate::tests::the_old_streams_become_rows)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_journal_of_a_later_format_stops_the_start)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_journal_of_the_format_2)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_journal_goes_on_after_a_migration)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=an_empty_journal_of_the_format_1_opens)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_journal_of_the_format_3)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_journal_of_the_format_4)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_copy_of_a_migration)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_copy_of_a_file_of_the_format_2)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_copy_outlives_a_restart)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_copy_keeps_the_removed_prompts)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_line_of_a_migration)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_line_of_a_move_from_the_format_2)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=no_line_for_a_current_file)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_journal_of_the_format_3_with_empty_prompts)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_next_event_after_a_removal)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_search_after_a_removal)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::migrate::tests::a_journal_of_only_empty_prompts_becomes_empty)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::migrate::tests::a_journal_of_the_format_1_loses_its_empty_prompts)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::migrate::tests::a_removal_keeps_the_hash_of_an_anchor_above_zero)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_removal_gives_a_new_journal_id)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::migrate::tests::a_new_file_that_lacks_a_line_fails_the_comparison)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::migrate::tests::each_condition_of_the_comparison_refuses)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::migrate::tests::a_move_that_loses_a_line_keeps_the_old_file)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_line_of_the_server_with_a_removal)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test migrate --locked -E 'test(=the_line_of_the_verb_with_a_removal)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::migrate::tests::the_words_of_the_count)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_line_of_a_move_with_no_removal)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_new_rule)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_rule_that_went)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_change_while_the_server_is_stopped)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_world_that_left_the_configuration)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_line_with_the_stream_main_and_another_stream)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_restored_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_change_of_another_rule_during_a_capture)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=the_rule_of_the_capture_goes)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=another_setting_during_a_capture)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_new_name_of_the_rule_during_a_capture)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_stream_from_the_middle_of_a_capture)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_bad_name_in_older_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=judge::tests::a_slow_match_in_older_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=judge::tests::a_connect_after_a_slow_match_in_older_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_cannot_name_an_internal_stream)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_capture_cannot_name_an_internal_stream)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::file::tests::an_internal_stream_outlives_a_reopen)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::file::tests::each_read_gives_the_same_streams)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::tests::each_read_gives_the_same_streams)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=the_metadata_of_a_reply)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hidden_line_matches_no_wildcard)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hidden_line_gives_no_missing_output_notice)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hidden_line_does_not_mark_its_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_exact_name_shows_a_reply)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=two_rules_match)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_character_rule_and_a_global_rule)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=no_match)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_that_names_main)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=two_rules_name_one_stream)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test player_list --locked -E 'test(=a_hidden_reply_goes_to_its_stream)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test player_list --locked -E 'test(=a_rule_does_not_run_on_a_hidden_reply)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_rule_that_matches_a_row_of_an_older_reply)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test player_list --locked -E 'test(=a_typed_reply_after_the_hidden_one_shows)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_reply_of_a_world_that_left_the_configuration)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=span_of_a_migration)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_span_of_a_move_from_the_format_2)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=no_migration_span_for_a_current_file)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_span_of_a_move_from_the_format_3)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_span_of_a_move_from_the_format_4)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_stream_ends_while_lines_wait)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=lines_of_two_worlds_wait)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_server_resets_while_lines_wait)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=a_waiting_text_stays)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_replay_is_drawn_once)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_reset_in_the_middle_of_a_session)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_live_event_after_the_live_point_draws)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_worlds)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=an_empty_journal_starts_no_catch_up)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_reset_to_an_empty_journal_ends_the_catch_up)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_reset_in_arrange_mode)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_reset_during_a_drag)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_catch_up_gives_the_waiting_texts_back)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_reset_closes_the_list_of_commands)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_change_of_the_streams_with_the_list_of_commands_open)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=quit_during_a_catch_up)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=the_box_of_a_catch_up_asks)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=input_during_a_catch_up_is_lost)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=no_input_acts_during_a_catch_up)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_key_sequence_quits_during_a_catch_up)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=esc_keeps_the_client_during_a_catch_up)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_letter_while_the_quit_of_a_catch_up_waits)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=keys_act_after_the_live_point)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_release_of_a_border_during_a_change_of_the_streams)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_release_of_a_border_while_a_quit_asks_during_a_change_of_the_streams)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_rule_and_a_script_leave_the_text_alone)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=hook_replaces_player_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=hook_line_break_is_dropped)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=hook_gags_player_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_hook_refuses_a_player_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=an_empty_journal_for_a_recipient)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_file_that_exists_asks_for_no_backup_passphrase)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_file_that_exists_is_kept)'` (round 5)

## Dropped

None.

## Lens notes

- verify: The read checks of the tasks 1.1, 4.4, 5.2, 6.6 and 9.1 hold: each named document makes its statement at head.
- verify: R-51 is gone: I7 of design.md now names crates/mu-core/src/judge.rs, and judge_older there builds the warning from the rule, the world and the kinds of the errors.
- verify: The test a_position_with_another_version_of_the_streams keeps the position of event 1, and the scenario names event 3. The client takes the same path for both numbers, so the assertion proves the THEN.
- verify: This batch read the code of the client resume, the subscription, the judge, the settle step, the presence raise, the fingerprint and the migration step against design.md, and found no drift. The tests of the other requirements belong to the other batches.
- verify: The test an_edit_of_the_layout_goes_on starts from a count of 0 loads, because its rig resets to an empty journal. The scenario `Other streams of the same journal` starts from 1. The test finds a count that goes up, but not a count that goes back to 0. No code at head sets the count back.
- verify: unlisted-edge: a world whose lines have more streams with no output than NO_OUTPUT_MAX of crates/mu-model/src/state/notices.rs. The memory of the pairs then dropped the oldest ones, so a change of the streams can give the warning about such a stream a second time.
- verify: The rows R-27, R-28 and R-46 of the earlier rounds do not hold at head: the test in crates/mu-tui/tests/app.rs now asserts the rows of the pane and the text of the editor.
- verify: The test a_journal_of_the_format_1 in crates/mu-cli/tests/migrate.rs reads only the Hello of the server after the move by the verb. The events themselves are compared in crates/mu-cli/tests/journal_migration.rs, where the open of the server runs the same function.
- verify: R-47 is gone: a_pass_moves_only_the_lines_that_change asserts the list of the moved lines, so it fails without the comparison of the streams in the pass.
- verify: R-51 is gone: I7 of design.md now names crates/mu-core/src/judge.rs, which builds the warning.
- verify: In a_line_moves_below_a_line_that_was_read, the read check and the check that a position only goes up each give the position 70. The tests a_line_that_was_not_read_moves and a_change_of_the_streams_lowers_no_position prove each check alone, so this is no finding.
- verify: The read checks of tasks.md belong to batch 1, so this batch did not judge them.
- verify: unlisted-edge: a server of the older build still runs on a journal of the format 4. The new mu doctor names mu migrate --apply, but mu migrate and mu doctor --fix run no journal migration while a server answers (crates/mu-cli/src/migrate_verb.rs:282). The check of the server names mu server restart in the same report. No scenario covers this input, and the behavior is older than this change.
- verify: The changed tests of crates/mu-cli/tests/doctor.rs wait only for the exit of the mu process, so they rely on no wait helper.
- verify: The runs 8 and 103 to 111 of verification-runs.txt cover the nine scenarios, and each passed.
- verify: Batch 6 read the specs installation-doctor, journal-migration and data-migration. The other delta specs belong to the other batches.
- verify: unlisted-edge: a version 3 line with every field and also "streams": null is accepted, because serde reads null as an absent optional field in crates/mu-cli/src/backup_format.rs. The same holds for "metadata": null in a version 2 line and "world_key": null in a version 1 line. The chain still checks the event and nothing is lost, so no requirement gives a wrong result.
- verify: The prior rows of prior.json that are about other requirements were not read again here, because the other batches grade them.
- verify: The decisions that this batch checked against the code are D2, D3 (tables and rows), D11 and the text of the log lines of D5 and D14. The code that no requirement of this batch uses belongs to the other batches.
- verify: No test moves a file with exactly one empty prompt and reads the line about it. The words come from one function with its own unit test, and the line with three prompts proves that the server uses that function.
- verify: The comment at crates/mu-cli/tests/journal_migration.rs:386 still has the old name of the renamed requirement: The move to the format 4 removes each prompt with no visible text.
- verify: R-29 and R-51 hold at head: the test of a current file looks for each line `moved from format` and for the copy `.format-5`, and I7 names judge.rs, which builds the warning.
- verify: unlisted-edge: a journal in memory that already dropped the first line of a capture judges the rest of that capture without it, so after a change of the rules those lines can go to main.
- verify: The mark of a world for an internal stream that an output shows by its exact name has no test. The code is right (crates/mu-model/src/server.rs:420), and no scenario asks for it. The mark test uses a layout that does not show the line, so it does not reach that filter.
- verify: No test turns a rule that is off on again through a change that moves no line. The code does it in RuleState::follow, and no scenario asks for it.
- verify: The restore cannot answer before the pass: Portal::release ends the hold at the call, before its future runs, so settle_streams after it finds no hold.
- verify: Since this change, the metadata alone gives a reply its stream. So a_rule_does_not_run_on_a_hidden_reply (crates/mu-core/tests/player_list.rs:146, not in the diff) would still pass if the live session also ran the rules on the line. The scenario asks only for the stream, and the code at session.rs:2267 skips the rules, so this lowers no grade. A rule with `until` that starts on a row, with an assertion on the line `after`, would show it.
- verify: The property test a_pass_gives_the_streams_of_the_live_lines in crates/mu-core/src/judge.rs fails if a pass runs a rule on an older reply, because the line WHO of a reply would then open a capture.
- verify: The span of a failed move has the status ERROR in the test span_of_a_migration_that_fails. That test does not check that the span of a failed move holds no path. The code records only the status there, and the notices that name a path come after the span.
- verify: The test a_reset_during_a_drag in crates/mu-tui/tests/arrange.rs stops its check of the notice before the words `with no save`, which the scenario names. The change did not touch this test, and crates/mu-model/src/state.rs:769 gives the whole text, so this is no finding.
- verify: unlisted-edge: in arrange mode, a printable key such as `>` during a catch-up for changed streams counts as dropped text, because on_load_key reads the keymap of the panes. After the load the client then warns that typed text was dropped and holds the next send, though the key types nothing in arrange mode.
- verify: The code follows decision D9 in the parts that this batch reads: the load, the count of the loads, the texts that wait, the kept modal and arrange mode, and the release of the left button before each other gate.
- verify: The test a_hook_refuses_a_player_line sends `secret plan` and not the `x` of the scenario. The hook matches the whole line in both cases, so the assertions check the same THEN.
- verify: The sentence `The hooks after it SHALL NOT run on that line` has no scenario and no test with two hooks. The code holds it: run_hooks in crates/mu-core/src/script.rs ends its loop at a refusal.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/line-rules/spec.md","Requirement: A change of the rules judges each line again"],"WHEN a reload changes the line rules of a world, the server SHALL turn each rule on again and SHALL judge each line of the world by the new rules"] | resolved | resolved in round 3 from fixed 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | A reload that renames a rule, or adds only a color, changes the line rules but keeps the fingerprint, so no pass runs. A rule that is off then stays off, and an open capture of a renamed rule is lost, because RuleState keys each capture by the name of its rule. |
| R-2 | 1 | 3 | blocker | in-change | next-change | ["artifact",["specs/journal-migration/spec.md","Requirement: The server moves an older journal file to the current format"],"The current format of a journal file SHALL be the format 5."] | resolved | resolved in round 3 from fixed 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | pap-10: The delta of journal-migration leaves out the requirement `A journal file of a format that is too new stops the start`. Its one scenario refuses a file of the format 5 and names the format 4 as the format of the build, which is false after the change.; pap-9: The delta of journal-migration leaves out the requirement `A move names the count of the removed prompts`. Two of its scenarios expect `format 4` as the new format in the line about the move, and after the change the line names the format 5. |
| R-3 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The new decision page \\"The path of a line\\" says where each kind of work on a line belongs"] | resolved | resolved in round 3 from fixed 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | No read check carries the new decision page "The path of a line". Task 9.1 only says to read the page against the code, and its one read check is about guides/configuration.md. |
| R-4 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Requirement: The first message names the version of the streams"],"WHEN the version changes, the server SHALL end each open stream after a message that names the new version."] | resolved | resolved in round 3 from fixed 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | While the guard of D7 holds the announcement back, a new stream gets the new version in its Hello and still sees the old one in the watch channel. The two differ, so the stream names the old version and ends. The client opens again with no wait, and this repeats until the guard drops. |
| R-5 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Requirement: The first message names the version of the streams"],"Any other change of the configuration SHALL keep the version, and so SHALL a restart of the server."] | resolved | resolved in round 3 from fixed 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  | severity? should-fix 0.68 | pap-5: The fingerprint holds match_kib, so a change of only match_kib gives a new version of the streams. The requirement gives a new version only for a change of the rules and for a world that joins or leaves, and says that any other change keeps it. A world with no rule that decides a stream also gets a new version, though no stream can change.; ped-9: The spec and D4 disagree on `match_kib`. The spec lets only a change of the rules, or of the listed worlds, give another version, and D4 puts `match_kib` into the fingerprint, so its change does too. The planned fingerprint tests change only fields of a rule, so neither answer has a test. |
| R-6 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/device-presence/spec.md","Requirement: A change of the streams keeps what was read"],"the server SHALL set the position of each stream of that world to the number of its last line that was read before the change, if the position is lower"] | resolved | resolved in round 3 from fixed 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | D8 raises a position only from the lines whose streams changed, but the requirement sets each stream of the world to its last read line. With main at 50, no position for pages, the unchanged line 45 in pages and main, and line 40 that moves to pages, the requirement gives pages 45 and D8 gives 40. |
| R-7 | 1 | 3 | blocker | in-change | next-change | ["artifact",["proposal.md","What Changes"],"The journal gets the format 5, and a backup gets the version 3."] | resolved | resolved in round 3 from fixed 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  | severity? should-fix 0.62 | The format 5 changes what mu doctor reports, but no delta spec modifies installation-doctor. After the archive, that spec still says that a file of the format 4 is current, that the format 5 is a later format, and that --fix gives the format 4. |
| R-8 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The session judges the older lines"],"`MatchGuard::judge_quietly` gives them with no text of a line."] | resolved | resolved in round 3 from fixed 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | pap-4: D5 says that MatchGuard::judge_quietly keeps the text of a line out of the errors. It covers only the errors of a match. The error of a bad name comes from RuleState::apply, and its text holds the name that the capture took from the line, so the warning can hold a part of the line.; ped-2: A warning about a bad name holds text of the line. `judge_quietly` removes only the text of a panic, but the bad-name error of the rules prints the name that the capture of the line gave. The planned scenario looks for `hi` and `yo` only, so it passes while the log holds `chan-role.play`.; pfi-6: The named reuse does not fit: `RuleState::route` calls `MatchGuard::judge`, not `judge_quietly`, and its bad-name error quotes the capture from the line. So the pass cannot get warnings with no line text from the two named pieces as they are. |
| R-9 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D9: The client reads again with no loss"],"The rest of the state stays, because the numbers of the events still mean the same events."] | resolved | resolved in round 3 from fixed 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | D9 keeps the rest of the client state because the numbers still mean the same events, but the unseen lines in sight.rs are grouped by their streams. For the same journal, follow_journal keeps the groups of the old streams. If another client reads a moved line in its new stream, the old group is not covered, so this client keeps the mark of the world. |
| R-10 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D7: The version of the streams reaches each reader"],"If the version differs from the one of its `Hello`, the stream sends the message and ends."] | resolved | resolved in round 3 from fixed 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | A stream that opens while D7 holds the announcement back has the new version in its Hello and the old one in the watch channel. D7 then ends it with a message that names the old version, and the client opens again with no wait, so it loops until the reload or the release ends. |
| R-11 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","6. The judgement of the older lines"],"Verify with `cargo nextest run -p mu-core -p mu-cli --locked -E 'test(/hidden_reply\|of_a_reply\|a_reply_of_a_world\|internal_stream\|typed_reply/)'`"] | resolved | resolved in round 3 from fixed 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | The command of task 6.5 runs only `mu-core` and `mu-cli`, so it does not run the client scenarios of its requirement. The tests of the `*` mark and of the missing notice are in `mu-tui`. The task can pass with the wildcard and the exact-name scenarios broken. |
| R-12 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: The fingerprint of the rules"],"A rule with only a color or `ic` is not in it, and a name is not in it."] | resolved | resolved in round 3 from fixed 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | A reload that changes a rule but not the fingerprint has no planned effect on the open capture. The session keys a capture by the name of its rule, so a new name of the rule loses the capture, no pass repairs it, and the next line gets `main`. A new color today resets every capture through `same_tables`. |
| R-13 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D5: The session judges the older lines"],"It resets the captures at each `Connected` and `Disconnected` event."] | resolved | resolved in round 3 from fixed 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | No test has a connect or a disconnect between the slow match and the end of the pass. The pass resets the captures at these events, and the one reset of `RuleState` also turns each rule on and forgets the reported errors. So a slow rule can run again in each old session and log a warning each time, and the planned test passes. |
| R-14 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D6: A settle step ends each change of the worlds"],"Then it clears each world that has a row in `stream_rules` and is not listed."] | resolved | resolved in round 3 from fixed 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | The settle step clears the streams of a world that left the configuration, and the design does not give these changes to the observer. A read line of `pages` then goes to `main` with no raise. If the world joins again with a rule for another stream, that line becomes unread. |
| R-15 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D12: The version 3 of a backup"],"the release judges each world"] | resolved | resolved in round 3 from fixed 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | No planned test proves the pass at the release after a restore. The restore scenarios expect `main` with no rule that names the line, so they also pass if the release judges nothing and each restored line stays in `main`. |
| R-16 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Requirement: The first message names the version of the streams"],"So SHALL a world that joins or leaves the configuration, if the journal holds a line of it."] | resolved | resolved in round 3 from fixed 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | No scenario and no task tests the version of the streams when a world joins or leaves the configuration. Both sides of the condition need a test: a world with a line gives a new version, and a world with no line keeps it. The hard case is a world whose lines all stay in `main`, because no row changes there. |
| R-17 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D1: The event holds metadata, and no streams"],"holds a `BTreeMap<String, String>`. Its constructor checks the form of each key, the 64 characters of a key and the 4096 bytes"] | resolved | resolved in round 3 from fixed 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | Nothing refuses a repeated key of the metadata. The checked constructor gets a `BTreeMap`, and serde fills it from a JSON object by keeping the last value. So a version 3 backup line with one key two times restores with one value cut, if the hash matches the last value. |
| R-18 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"The step of the migration follows the step to the format 4 in `crates/mu-core/src/journal/migrate.rs`."] | resolved | resolved in round 3 from fixed 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | D11 and D12 plan a move to the chain V3 and do not name `Rekey`, the one type that moves a chain for both the migration and the restore. Reuse names the step to the format 4, which changes no table. The closest step is the one to the format 2. |
| R-19 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D11: The migration to the format 5"],"A line with the one stream `__player_names` gets `mu.reply`."] | resolved | resolved in round 3 from fixed 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | The rule that turns old streams into metadata is planned in the migration (D11, its rows and its digest) and again in the restore of the versions 1 and 2 (D12), with no one function named. The spec requires the two to agree. |
| R-20 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D5: The session judges the older lines"],"It resets the captures at each `Connected` and `Disconnected` event. It skips an event that is no line, and a line with `mu.reply`."] | resolved | resolved in round 3 from fixed 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | D5 writes the rule for what a journal event does to the captures twice: the live session resets in `open` and `down`, and the pass resets and skips on event kinds and `mu.reply` itself. The 1 million line example would need a third loop. |
| R-21 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D8: The presence raises positions before the commit"],"For the person and each device, it finds the highest changed line that was read by the old streams"] | resolved | resolved in round 3 from fixed 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | D8 writes a second copy, in `mu-server`, of the rule that says whether a line was read. `Person::read` in `mu-model` holds it, and `mu-server` does not depend on `mu-model`. The Reuse row names only `Inner::raise`. |
| R-22 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: The fingerprint of the rules"],"and each rule that can change a stream, in the order of the check"] | resolved | resolved in round 3 from fixed 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | D4 selects the rules of the fingerprint itself and does not name `Rules::deciding`, which already selects, for styles and IC lines, each rule with an action and each `stop` rule before the last one. A `stop` rule after the last stream rule can change no stream. |
| R-23 | 3 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-tui/src/update.rs",1079] | resolved | resolved in round 4 from fixed 3725d62adc8936a2f35cf02a9c13b577492fad1f | 3 |  | severity? should-fix 0.62 | ver-12.1: During the catch-up of a change of the streams, a release of the left button runs a click. The gate lets each release through in arrange mode, and each release after a press on a title row, because `Edits::drag` also holds a press that moved nothing. So a press on a tab name before the change and its release during the load brings that tab to the front. In arrange mode, the release runs the entry of the last row or the touch point of the press.; ver-12.2: During a catch-up, the release of the left button does not end a drag that still runs if a quit waits for its answer or if a modal is open. Both gates return before `release_left`. After Ctrl+C, the release and Esc, the edit of the drag stays open in the core, the screen keeps the moved border, and the client never saves it for that drag. |
| R-24 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/line-rules/spec.md","Scenario: A bad name in older lines"],"**THEN** the last event of the journal still has the number 6"] | resolved | resolved in round 4 from fixed 5da04525b9fa20a85ec8386f072989d3b15e1a60 | 3 |  |  | The scenario `A bad name in older lines` does not hold. The reload that adds the rule `chan` also records the echo `settings changed, applied`, so the last event of the journal has the number 7 and not 6. The live spec `world-sessions` requires that echo for each changed rule, so the two specs contradict each other after the archive. The test asserts the echo as the one new event, and not the THEN of the scenario. |
| R-25 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/resume.rs",446] | resolved | resolved in round 4 from fixed 3725d62adc8936a2f35cf02a9c13b577492fad1f | 3 |  |  | The scenario says that the sum mu.client.stream.losses stays 0 after a change of the streams, but its test counts only the Lost items. No test reads the sum after such a change. If the StreamsChanged arm of Resume::message calls stream_lost("ended") and gives no item, each test still passes and the metric is wrong. |
| R-26 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-model/tests/load.rs",262] | resolved | resolved in round 4 from fixed 3725d62adc8936a2f35cf02a9c13b577492fad1f | 3 |  |  | The one test of the scenario "The streams change while a line waits" checks neither value that the scenario names. It counts the sends and does not compare the text `two`. Its check of the editor cannot fail: `take_returned` gives only the texts of the worlds in its argument, and the argument is empty. |
| R-27 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",1008] | resolved | resolved in round 4 from fixed 3725d62adc8936a2f35cf02a9c13b577492fad1f | 3 |  |  | ver-12.4: The test of a change of the streams while a pane is scrolled back compares two counts of rows. `pane_rows` always gives 18 rows, so this check cannot fail. Only the check of the anchor is left, and a pane with no line passes it. No assertion says that the pane shows its newest lines.; ver-2.1: The test of a scrolled pane never checks which lines the pane shows after the load. It compares the count of the rows, and `pane_rows` always gives 18 rows, so that assertion cannot fail. The other assertion checks only that the scroll anchor is gone. A pane that is blank or shows the old rows passes. The test in mu-model checks only the number of the first line. |
| R-28 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-model/tests/load.rs",194] | resolved | resolved in round 4 from fixed 3725d62adc8936a2f35cf02a9c13b577492fad1f | 3 |  | severity? suggestion 0.68 | No test has a text in an editor while the streams change, so nothing asserts that the editor still holds `say hi`. The test of the scenario runs in mu-model, whose rig has no editor. The one test that checks a kept draft, `a_reset_in_the_middle_of_a_session`, uses a Reset with the cause `Journal`. |
| R-29 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/journal_migration.rs",858] | resolved | resolved in round 4 from fixed 5da04525b9fa20a85ec8386f072989d3b15e1a60 | 3 |  |  | The test no_line_for_a_current_file looks only for `format 4` and for the copy `.format-4`. If the server moved a current file by mistake, its line would say `from format 5 to format 5` and its copy would be `.format-5`, so the test would still pass. |
| R-45 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A change of the streams is no loss"] | resolved | resolved in round 4 from fixed 3725d62adc8936a2f35cf02a9c13b577492fad1f | 3 |  |  | the requirement 'A change of the streams is no loss' is PARTIAL: The code does what the requirement states. The scenario 'A rule changes while a client reads' also says that the sum mu.client.stream.losses stays 0, and no test reads that sum after a change of the streams. The test counts only the Lost items, so it passes if the client counts a loss and gives no item. A test that asserts the sum gives MET. |
| R-46 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A change of the streams fills the panes again"] | resolved | resolved in round 4 from fixed 3725d62adc8936a2f35cf02a9c13b577492fad1f | 3 |  |  | the requirement 'A change of the streams fills the panes again' is PARTIAL: The code does what the sentence states, and I found no input with a wrong result. Two scenarios lack an assertion of their THEN. No test checks that the scrolled pane shows its newest lines after the load (ver-1). No test checks that an editor keeps its text over a change of the streams (ver-2). |
| R-47 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A change of the streams keeps what was read"] | resolved | resolved in round 4 from fixed 3725d62adc8936a2f35cf02a9c13b577492fad1f | 3 |  |  | the requirement 'A change of the streams keeps what was read' is PARTIAL: The code holds for the whole sentence and for each scenario. The gap is a test for the scenario `An unread line that the change does not touch`. Its THEN (`no position for the stream pages`) rests on the condition `if route.streams != event.streams` at crates/mu-core/src/judge.rs:134, which keeps the unchanged line 40 away from the presence. No test fails without that condition: with it gone, line 40 (`pages`, `main`, read through `main`) raises `pages` to 40, and the unread line 30 counts as read. The unit test at crates/mu-server/src/presence/tests.rs:768 calls `on_moved` with line 45 alone, so it cannot see this. The tests of judge.rs assert the stored streams and never the list of the moved lines, and the tests of older_streams.rs that read a position have one line whose streams change. Fix: add a test that runs a pass over a journal with the lines 30, 40 and 45 of the scenario. It can assert in crates/mu-core/src/judge.rs that `Pass.lines` holds line 45 alone, or on the binary that `beeps` has the position of line 45 and `pages` has none. |
| R-48 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"An older line records no script error"] | resolved | resolved in round 4 from fixed 5da04525b9fa20a85ec8386f072989d3b15e1a60 | 3 |  |  | the requirement 'An older line records no script error' is PARTIAL: The pass itself records no event and writes one warning with no text of a line. But the scenario `A bad name in older lines` says `the last event of the journal still has the number 6`. Its own input, a reload that adds the rule `chan`, records the echo `settings changed, applied` as event 7. The spec world-sessions requires that echo, so the THEN of the scenario is wrong, and the test asserts the echo. |
| R-49 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The client takes back the texts that wait when the stream ends"] | resolved | resolved in round 4 from fixed 3725d62adc8936a2f35cf02a9c13b577492fad1f | 3 |  |  | the requirement 'The client takes back the texts that wait when the stream ends' is PARTIAL: The code does all that the requirement states. The only test of the scenario "The streams change while a line waits" is weaker than its THEN: it counts one send and does not compare the text with `two`, and its check of the returned texts cannot fail, see ver-3. |
| R-50 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A catch-up takes only a quit and its answer"] | resolved | resolved in round 4 from fixed 3725d62adc8936a2f35cf02a9c13b577492fad1f | 3 |  |  | the requirement 'A catch-up takes only a quit and its answer' is PARTIAL: The code breaks the sentence "Each paste and each mouse event SHALL run nothing, but a release of the left button SHALL end a drag that still runs." Input 1: a press on a tab name of a title row, a change of the streams, and the release before the last event. The release brings the tab to the front, see ver-1. Input 2: a moved border, a change of the streams, Ctrl+C, the release and Esc. The release does not end the drag, and the client saves nothing, see ver-2. Each scenario has a test that passed. |
| R-51 | 4 | 5 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I7: A warning about an older line holds no text of the line. Enforced: `crates/mu-core/src/session.rs`."] | resolved | resolved in round 5 from fixed 123ead615eddaa856e0d0435486fa956dde35498 | 4 |  | severity? should-fix 0.68 | I7 names crates/mu-core/src/session.rs as the place that enforces it, but the warning about an older line is built in crates/mu-core/src/judge.rs. session.rs only calls judge_older, and logs the cause of a pass that failed. The behavior itself is right: the warning holds the rule, the world and the kinds of the errors. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Changed-20261231-144742.596.yaml | f9f8d698babb8f0f5e05fcb583991a40dc0082da | sha256:3cedbc4a7c8e6e0e4d180a5d445a0cba62b8ba129791f4a74fa5d3a1e749c61d |
| Cargo.lock | 02f27ce4c0e4ed33c11c45b440e292f9004c38c6 | sha256:1b3df87db30bd7398bb9692a5236a341d491d8039be22bff359c512a20faff5f |
| architecture/target-views.c4 | af0cc98cfbe50e2d6f444c5151891be9876bab42 | sha256:be4277dcde0ca8f4b6a26a32c1b8e8558acaf65710018760d717324e107f1376 |
| architecture/target.c4 | 92538c4a872d44e28a96ac7038e648d3b893b6c4 | sha256:efea3566e525c645acebb9613f81d87f51b977d1022dc2519683dfe5db98ae4e |
| crates/mu-cli/schemas/journal-backup-v3.schema.json | d3e4177a6996f07dea209b4356ca058bbd970943 | sha256:6adaa9d389e990dbc1275290ca5964c045dc45d3ed2e37641922d48cb1f8a0c9 |
| crates/mu-cli/src/backup_format.rs | ec959aff379e40e84f5f9beb144244685cca928f | sha256:5fca6d4d3b258a643faa8ad17d3c487c139e4dc2c838ca8f170805f8cd3f3c16 |
| crates/mu-cli/src/journal_verb.rs | 038064ac5639907a18453f04dcd555b987eb3add | sha256:d5b498417cc5980cbeb240f7965f286ec805587eb2e5d3d96e83b1ce4ce2ee62 |
| crates/mu-cli/tests/client_library.rs | 8d02c7020b99feca90d09e47aa7ace88202f5e3b | sha256:fd8a0c6b71dcd5c2aef6270b0f14a2ac42aad232bafb7b186eb0a461676932bf |
| crates/mu-cli/tests/doctor.rs | aff922dbd4911babf6cc7da0dbca5fd3a6a55429 | sha256:d3d71bda45ce37feb81b79e27d368ca453d09f7973c15743562e188695131791 |
| crates/mu-cli/tests/fixtures/journal-backup-v2.jsonl | c567e5a00a2649eeb512b994b7dafcab16d48ed8 | sha256:4a753a66abb60acb28aa882f0446992c3d05ad11ae789aca55bbf907f15893e6 |
| crates/mu-cli/tests/fixtures/journal-format-4-streams.db.hex | df4b30941a665096f066ab1240fecbacbf31047b | sha256:56db17dec88e22a97ba98a07e51f8a70a8a9a94a3f4273a3cbd71d2889fdaa36 |
| crates/mu-cli/tests/journal.rs | a78fba284ebce21f881d6527b891cd15187330a7 | sha256:af17774c3bcc75b7bd1db50466b99cfc4dad34e7b5762a72187b7a34892a5401 |
| crates/mu-cli/tests/journal_backup.rs | fe59d1dd74ef4a3e60a2ee541eef3776d4d83f15 | sha256:2e98ce2a579341d0f2ced5cbb97f965a83f23049257cbdcf1cbde9fbbf51f7c7 |
| crates/mu-cli/tests/journal_migration.rs | a30d37c611d234e2db3e4514379e9bf0903bdffa | sha256:69b65db62cae2574752f787a73a6c04d4ddcaf68a7f0e8d6809661f5df45901a |
| crates/mu-cli/tests/live_settings.rs | e768af294f276470ab8bdf4595ed730541980aa9 | sha256:9cec603e5656da8a871d52d15d3127706161dcd8ae5276fd16b56c0d49f3cf38 |
| crates/mu-cli/tests/migrate.rs | 26de2ca9d710530f682ff88408404289ca1da5af | sha256:be2b930d57efb9f4b70dce3fa15869e78a14d4ef08f8486dd30e1593d5260058 |
| crates/mu-cli/tests/older_streams.rs | 0fe855456cb3f4076c4d90d102ff8d542a49a76d | sha256:dee92cf84e6176665a5447fff726af667fa4bb940eaac6ac4fcb9796979d48c7 |
| crates/mu-cli/tests/resume.rs | a27e22ce665e8a25c89cbc7a1e0f457f76953165 | sha256:329ab1c1ab2b79255a37a3fb856831bfb99e790616211a700a0a2b9d2d7e6ee3 |
| crates/mu-cli/tests/search.rs | 94b7c129d6d8837fdb367cdc6550dba0f0103b02 | sha256:4ab6bd00d670f692020e5411d0e6245ed541502bb1c7ebe55fa40d423f6e1835 |
| crates/mu-cli/tests/support/presence.rs | ca209cf6e88257ee20ec9063bc6908ca21dcc56b | sha256:ef0d04ac9e2bf6a9dc2c31ed1c380f3263b1dd2e03c3177f40ecf35b10f38eb8 |
| crates/mu-cli/tests/support/process.rs | 74e2c4364f9aa025b905521fd271590d95c7390c | sha256:9eee3ac618738e48638518027d85c874ee9ae4f57196d9c51ebb17663abf1874 |
| crates/mu-cli/tests/telemetry.rs | 185ea8ec95dbb051194757073c656bbd9542d342 | sha256:c84f0d7e2b84412d896e108ec7f663e0118598eda72671ddfa9c0fbef84f151e |
| crates/mu-cli/tests/telemetry_engine.rs | fee800dd2874c6d8fedd0e17c4ad55e78af737f4 | sha256:1a153821ca7dfb96b49300741937547dfdc584b602853309cd20bacc185c07c2 |
| crates/mu-cli/tests/workspace_boundary.rs | 59169bc7d62a070c4ef54032f5e67aeb182ba488 | sha256:b457265ee044b2c4e5c4a91a654687a0bf347d201210caecee45ce7bf2e5f7f5 |
| crates/mu-client/src/events.rs | f8b2b02bd7ede0bce23086eae4137ca5739defc3 | sha256:dec7161a380a0b5606de2937fb65dfd75835230bec7deec2a1b0edccb02dddea |
| crates/mu-client/src/lib.rs | 5affa8b1b8a0a4930018e605729df8e272bcfad6 | sha256:ad75ae69e75bd260900fc23490b2022d63cc5d59f60ec5ae05cf4235d3869670 |
| crates/mu-config/src/stream.rs | 9c884ec00114123be79fff29bfcce0a438079d10 | sha256:76ddbe6c8e0233c48b75d546d080b7e1172f65cfdb2b3f3a6391836b10588aed |
| crates/mu-core/Cargo.toml | c4956f08a793454ae362e4daa38a2ce0ccbdf912 | sha256:6d74013cec5dc26c752ecb35f297f6b08593ff782ad78764a8ab4f38e81216b9 |
| crates/mu-core/examples/ic_search_cost.rs | 89cb4826dbcf80500d99b851cc85231c2d9bdebc | sha256:d2a1b18a9e957ca5004f413f01968493e616e28ce4e61c58ca9f669ed37bcd29 |
| crates/mu-core/src/error.rs | 2b8be14c0d938a394ad421ec0cc0a224d1c6b5ff | sha256:dc79ae039c50ffc42804c2e9381f8de37a76fe70072692fbca1ddd59fe2973c6 |
| crates/mu-core/src/event.rs | a9f0a22d2bc457da6cd13cc36378a4569bfa1e80 | sha256:5fa5b40c7bbe43e8e5450780ba3f9b89bb544c9345167a112c83c19daa25245b |
| crates/mu-core/src/framer.rs | 006cc2188d49cb193db7bf875d5b266ce65e82ab | sha256:93070d0d0190ca05e1e19b3d664207edee0409e3987f062f1e4c39ca9f9ddd23 |
| crates/mu-core/src/journal.rs | bc07a52fdbc5dcf30e4be0c577a6a94275c32b2f | sha256:9c2e2ea0afebbaf02648b31d3b8d9d74479b123618fc18aa534bc4958dd47c4c |
| crates/mu-core/src/journal/contract.rs | f63a7d55dda643e6f1da4ca9370965c0015331aa | sha256:60de08f263ba5559c409a201b2ed2b091aa61346695675fa77ece2df40b17cca |
| crates/mu-core/src/journal/file.rs | 69ce2e5f064038840278183bffe510e11e252736 | sha256:2e6f81a9313ec7f0550c979af447a1ccd393b185b434091c76f869f42c95be2c |
| crates/mu-core/src/journal/migrate.rs | 6f4a51158ea53414726ddab274d4483cf00d7160 | sha256:3aae2657ae36b9f7ecb369fa5503ffbe3c48d8da4722cd3609f96f6af9a183eb |
| crates/mu-core/src/journal/streams.rs | c53077f69bf1aa9b58a4aa904a0b46a1d4f89c3c | sha256:fe73cb23e62f536bf9082f65f28b22bbf23807257c70d1cc3a57f729d23d3517 |
| crates/mu-core/src/journal/subscription.rs | f117ee1fdb8c8333e064d9d727210aba96b7b445 | sha256:ec1cc8c9fc3a8e09244616ea845ef6923249ce093c9916908da0d7db248d3be5 |
| crates/mu-core/src/judge.rs | c2b29c37bb5e2be1fb0a6ca25ee66902bb630e7d | sha256:fa774ff6fe5c5d85ec47f073d68af3c10b10a1bd41320728fe82dec0dc9ace8f |
| crates/mu-core/src/lib.rs | a32261118d0e697a72b400d6fc32eb21dd983c79 | sha256:b3451bc515496d4526075a88aeb6c6ab74028e608fc7af336ae63e36f5033e3e |
| crates/mu-core/src/lua.rs | 99023e81754422a90969a7cfb4c7d6112d5e1868 | sha256:76f377ad8ade4d550cab5634b7aa3ee1669624e1de2726da083ebf56c6f4a724 |
| crates/mu-core/src/metadata.rs | 24046c852fc7630f7844ed21f3fb31d10518e136 | sha256:f9dbbd06ffe1f0567faa31ed59f67c2be82d9e53fdc8b4a9433ed99677bd1526 |
| crates/mu-core/src/player_names.rs | 8ced6fe3f666e1c47d2f617e92c562df7a35b576 | sha256:a0a40ae64f0b76c1b8d48a81e9282f8657f1a1b9801a97231490e90920e159f6 |
| crates/mu-core/src/portal.rs | 84729f308e13880aa141121c9e680b0f8ef7b937 | sha256:c6e677c84d00370f2103fa6806db4bf4d675162c38e1e1c8c27608c08e55c850 |
| crates/mu-core/src/rules.rs | 16af29476bcdf1c8b9f8ca45911c4b0bbd8827d9 | sha256:b7c2ccd9d7c9805215a3bc02fcaa623ab8fc235ddc451d78f15c73556f7d8cb0 |
| crates/mu-core/src/script.rs | d4b2cce20bb33faf3a3e5f80068c5f38e476554c | sha256:a441ca8f857dec8b6509fa6c4df790a55ecf0dab8ae373be6b32c65b5547a3ba |
| crates/mu-core/src/session.rs | f18691c6d3d7e120aa1ef516867640171bf82c71 | sha256:28d4b809dbf63c73851ca43d2c984a07b1663681ee65ceb3b0dd51264161e12f |
| crates/mu-core/src/world_ids.rs | ee35fba7b3b31a6975fb2f1cb1b4c9c0b865d656 | sha256:487911105d22f62d0a078a1c072dc2c3ad65456a5a60ba42681479181fad0f61 |
| crates/mu-core/tests/connection.rs | a4ddcd54dbeb2a422bef746300b0b7781d826551 | sha256:79622168048ad4afa99efcab4615edc003214ed026c573a09898e3652fc52fc7 |
| crates/mu-core/tests/hook_contract.rs | a964451c10424963638f0c1635011079d64de5c1 | sha256:709b12eac8e1681bfc1a73400b2240303436ff8e92fb753d26ccd8603148769e |
| crates/mu-core/tests/portal.rs | b331ac56b54bda54857862249beeee99e671dd91 | sha256:a413523dd35976c09301ced927c3e8a668f647afeb2afef79a325b2e947c4ed2 |
| crates/mu-core/tests/restore_hold.rs | 07ed71ae2d46f7fe1254dfd4448c49ce61a3904a | sha256:6ba82b694e6a07238af1ad30df39ee96ca2c60ecfceb773155ba8781bc30f0e8 |
| crates/mu-core/tests/scripts.rs | 2da76eda668da1fa8e14ddb8d613f5b592a0a29c | sha256:9fafd707262338eff20e88646d0c46cc08548f8b1a3695bc6dc0e5727d5c151d |
| crates/mu-core/tests/support/mod.rs | 316f2e316c372c2460d3b2ceb94ce4d5638d0a78 | sha256:cff1e19ed60c5609dc660179b0c161c6894e2959eddc2225bec29970fb083b0e |
| crates/mu-core/tests/telnet_framer.rs | 77aff6440a23f4df2a7a226ee2ed24518e98a6a7 | sha256:4e3b9c17a25e425e4951c6509d873828cd2e8f7c4721d2a5fb5a8ecee0809a47 |
| crates/mu-model/src/edge.rs | 7ceb04fc4ab65826ce0ce7d490616842f8514dba | sha256:230597b3f4269a686b9c7ea910563cf369b74de37b5dfdb2b58d46fa4d182c47 |
| crates/mu-model/src/server.rs | c3ded529037081c27801eb05514fee7b420f627c | sha256:c7f5541ca51f22fe4d60c6de3fd3f1b97ee8af27236aac795801b20ed15241f1 |
| crates/mu-model/src/state.rs | 4db09eb2752f606517871c4f4f51190428da2618 | sha256:bd8dbdff73e211f2aa62c5d823412fdbf01d059093cc885f2a4481ef93191e64 |
| crates/mu-model/src/state/fill.rs | d58244d0971a2b8ccc7ea3580407e3b44e19202d | sha256:3a83420d43a7db3401a5573bf1b1e9a19d8723d77e5e224f9b6155684d7f4f5e |
| crates/mu-model/src/state/lines.rs | a74ab3614adf05eef6dabea3359fceaf93c907d3 | sha256:0521d19f39a5c189313d7aa9045ba325845a8b1563c5246e4b63a1ac6a6a3c1c |
| crates/mu-model/src/state/session.rs | a206019aae704bac5723e6e6b73609586bec1d62 | sha256:38f8ac726737ee85270299dbefedbc3a1e54c312ec13cf2f80b9bc18f77cdd1c |
| crates/mu-model/src/state/sight.rs | 836e17296cd445d804f248009503c67b63661ec4 | sha256:252d295f1e0a662f6b1c6b816df5944946967cadb4a18e4c4ebf33b57e27a1eb |
| crates/mu-model/src/state/tests.rs | 5fc43a66ff9837a58880fe9643a43ef9ebee0207 | sha256:1c51365c8254da44665d1037d97e00af1a92f054a9a3f82c6573160f35f99aff |
| crates/mu-model/tests/load.rs | 33595abf725263d976bcb9eadf9b93a434be2eb2 | sha256:c3879655acc44da667998663a857c27a27132e813b2dff5cd9c0ab498c609517 |
| crates/mu-model/tests/support/mod.rs | 00d7fe309851e8daea7293b8808bcba4016f8643 | sha256:92dd42c0ae4b1283437314b1825af7f7166ba97452eca17117e9c80872bb6a8c |
| crates/mu-proto/proto/mu/v1/portal.proto | 85848bddc120625530037f36f3b87ab3709c91a1 | sha256:1e7c8a46fe7e413fbc605b8f51e96b4dfd667e2b7def1bf7c4414ebd7c8d3978 |
| crates/mu-server/src/backup.rs | b0c97053cb9f7cb23d2a150cb5762168b94a61f1 | sha256:6740d4c0be6c5f436a5e460b0e517c5e5760fa3fe4e1c28bde6fabde2145db10 |
| crates/mu-server/src/convert.rs | e6e2cc4e3a3977b3a64beaeb39483003bb61d978 | sha256:851133fd5acab7b3cf00efe0ae8fea8228d1bbaf5f0c0973e60f1b6d79d82d99 |
| crates/mu-server/src/images/tests/call.rs | ffa0f5be34e2a8573160dfab42b26f094c202ba0 | sha256:38456bcd8f76028171755623f802d5c2b975721976dd4a638a3e9c1fe3db3ab8 |
| crates/mu-server/src/presence.rs | 671971453edaa3febac8f58831efd3be91786894 | sha256:53fa3336ebffffcf61795f409662c93ff26d02c4666988131e03fb8e4df8f32f |
| crates/mu-server/src/presence/tests.rs | 5ab632287053e77d2fdfc924f7e4f30204cd0b9d | sha256:2d59422e2014f763a978ca749d622aa102f3e5bb1b2e5e7a3c854b5972f4af41 |
| crates/mu-server/src/serve.rs | 8e41f5d581d7e592b4b441e9be5880fd9587bd39 | sha256:4a3fd5ddc7b5e30a1328b451f0e4291b7c40d5e9ab25c862e5881e61ddbf64b5 |
| crates/mu-server/src/service.rs | 201028dd559650f9dfae7aacdf11eb156d6bfcdf | sha256:9217419db7c36207cc3c63d30262e24f482d6f4f9580671a8767e65a3eda79e9 |
| crates/mu-server/src/store.rs | 290eaf8466c84d4fd53598f8f43437b2b81204e5 | sha256:54cadb21c2c012b011df584d5b22d701a767cb5623672fa6c899655cc1dc88ae |
| crates/mu-server/src/store/rename.rs | 90b63c12987ef4c66eda2106bd66d8f011d4d809 | sha256:7811d5470c256d8b26406ddbf2c961ba9d468b3cfd7ff6b0212121f3cefcbb32 |
| crates/mu-server/src/store/worlds.rs | ce1cbee8da70311a6bc5785ae05937b80f02bb9e | sha256:2ba78bf940a57b3e7981a7134dba194f2b2e41eb644ec81ddd0bc43d8e23362a |
| crates/mu-server/src/test_api.rs | 93fc6734a78ee9f05e9a71c2df85fb027be52751 | sha256:51cd4d19cd6dd38d28cac1b64bf1e3ca831cc0081a642b5ff4876f8cfd8eab5a |
| crates/mu-server/tests/devices.rs | 78dda7b8c7d379533ff9935b5667e315e620bdd7 | sha256:223864d5d87f82ecf3e5a43ba69635ef71c979fa0bcdee91fb2b77fffd164d3b |
| crates/mu-server/tests/presence.rs | e1b1570793a7fadf0ed3a02069ee07cebc6f688c | sha256:b4fe56a9f73b64bd5a503c567bb2c866f9b01fabea8a6d3d8cbd46cc62a50494 |
| crates/mu-server/tests/store.rs | 4e61ee5ed4b1c379ce1797d12085d3852be16aa4 | sha256:b041fd8cd1b95dccef36f2f0d541391502b0647219007a5350a437bdfe683b2e |
| crates/mu-server/tests/support/mod.rs | 9183a9c3176ed49deff2770fe86dbddcafe04040 | sha256:e3bd656aada8fe709e3e4843f0d9873d9fb9b85a7331898e08095d362a93e658 |
| crates/mu-tui/src/update.rs | c6064673f8ff7c1d965ed9a6008188fb0f30a066 | sha256:ec8c8aabb81e6c47aaf9fecb8eef92feb8771925f855afacd97757ab3583df3a |
| crates/mu-tui/tests/app.rs | 8c73f22025b6f1c6c8f9e8a1885d458a9255fbda | sha256:11ca6ab01201c625c4f6a3e02e65166fdf02b1d1c47e6aa6c593e40b0382c2a7 |
| crates/mu-tui/tests/search_view.rs | dc3f851b5136ea48610b59221b26e5af63acce59 | sha256:09366413f35d061e58b40fcc5f28d927b04e33aa31ea0bbfbad97f55514ad348 |
| crates/mu-tui/tests/support/mod.rs | 3cadf2cf941b145c282342ebcfa692652d4afd1e | sha256:125012467f43b6168c9e40280eba0c86a79f0d2e2f8b6db1a74fe425a53779ce |
| crates/mu-tui/tests/update.rs | b94325a67cba820dafb8cf3d718384cfcf0976f3 | sha256:293dfe73610c0d59398cb9aba5c7f4cc2efbac3aaec4b5cd0fb6520a9a03ea41 |
| docs/src/content/docs/architecture/server-and-clients.mdx | 0e01af83ab9dcd01e459c3c610eda0238b31f188 | sha256:2b4bd5ad0740d8e3b8748e86e92a780404ec308ea3d3ab388ac505e7f89f2d55 |
| docs/src/content/docs/architecture/target.mdx | 0e854a26a399c96cb38ab9171291304f36064b53 | sha256:1c823d1470c97bde817913f371fd925d0de1c6309a16d889af726f80ebad5cae |
| docs/src/content/docs/architecture/terminal-client.mdx | 859d3d06676fcd658963f328a46f29364b860ba1 | sha256:f0daf874db62dd8217daeaae8d16fe1113168d3d9499b98437121fb233be685e |
| docs/src/content/docs/decisions/internal-streams.md | 200fe21f672d81d68cbf9f99915aa11c46960497 | sha256:02e473bc574a3babca3d34133251334be28e5d9a826bf5582cea913206e9e902 |
| docs/src/content/docs/decisions/journal-storage.md | e9e417d08f650e7d567977c2bbd4018a0f3f18a4 | sha256:90e8c4151f81dddc6b00e80d1ccdd807dd433a3fe2ed44c5ef9d4e42c08e29d5 |
| docs/src/content/docs/decisions/lua-scripting.md | ec971f90315db8f6dd4f91bf33e6dfca30739a08 | sha256:561823dbe33c6d884dd79bc94958ecf481d4807ea61ce98537531df2c871c195 |
| docs/src/content/docs/decisions/path-of-a-line.mdx | 2f08eb69e15b9161fa64e983d942b37d86692daf | sha256:f18d62a6afa18bcb2662d2f5fe844c81eb786b8d203d0bae683cf450f1ecba76 |
| docs/src/content/docs/decisions/presence.md | 553d4e48f616dd15e2913445118431b82aa98254 | sha256:e747c9735d7318ea2fe98db1de68f15d3f815b38be4a893a36975641bc86f0df |
| docs/src/content/docs/glossary.md | b30fe693f32391ca07393d19547e4fbe0ccb82a1 | sha256:d69536bb3fab185d262f531dc6552eb7fe1c7f4758e696b96653b42fa9bc1112 |
| docs/src/content/docs/guides/client.md | 25b21ae4263cbb8ed77fc3192adbc9b7c342c111 | sha256:8c7a29ab89579c11bde39043ba033bb6596c517c185a6c846bc12aa68b24cf07 |
| docs/src/content/docs/guides/configuration.md | b48a8c9cd03a0fb71ca081e5d189001ac4520845 | sha256:bba9447700981ecd140775f59eb8176169d52445789139274346a9da5679d4cb |
| docs/src/content/docs/guides/doctor.md | 08bb41d1bd2e5c699dff5c3ac8da91c35eec20a6 | sha256:3f04147968318d5a78e76fba9a5c44dbe3cdcf61bdc5ee6de34b6abc77211782 |
| docs/src/content/docs/guides/journal-backup.md | e30c9df8a2a3ebc9e8de442cf5afccc496886f89 | sha256:0b59e099b6dc0d413c54b031854cceea00a3a64190d428d7b2ca68becbc07a68 |
| docs/src/content/docs/guides/layouts.md | 780733d98d087222c5b0fa936dd1852397e9ae85 | sha256:b9cd27c5929c9f1110683f210abe575484d624025e4411d6791b2c3e231651c1 |
| openspec/changes/older-streams/.openspec.yaml | 2781f74400c366dd94157929b627d95172854480 |  |
| openspec/changes/older-streams/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/older-streams/design.md | 934a8208b79db08d8da1a1da36e4a08514c5492f |  |
| openspec/changes/older-streams/explore.md | 6db893e734864ba1f0356e336cc4a5e8d7aed751 |  |
| openspec/changes/older-streams/proposal.md | 96dbeed415bd5eb541c4418bfdf0ad7f0c5fb981 |  |
| openspec/changes/older-streams/specs/client-connection/spec.md | e031543f9fe1498760f7d688eb258fdbed88c4dc |  |
| openspec/changes/older-streams/specs/client-model/spec.md | 4bb8acabdcba7891e52a706ba397c2162ff6e2b5 |  |
| openspec/changes/older-streams/specs/data-migration/spec.md | c7b09a759fa5c36f973d4b79874e9a656c8e15e1 |  |
| openspec/changes/older-streams/specs/device-presence/spec.md | 93de1d0de20c54adbd59f2c03dc6fe1ee6f1efa5 |  |
| openspec/changes/older-streams/specs/event-journal/spec.md | de8d89a39b901ccf7b465b459b4b5ab069045fdd |  |
| openspec/changes/older-streams/specs/installation-doctor/spec.md | 77b7b4dd6992dd9cd05325512379ba85432228bd |  |
| openspec/changes/older-streams/specs/journal-backup/spec.md | 3e70cb8b0cbdff5a13551ca74cb297e3bdde1a62 |  |
| openspec/changes/older-streams/specs/journal-migration/spec.md | b3c828a6c9aaddc7aaee11f01c93dc374c9f5c8d |  |
| openspec/changes/older-streams/specs/line-rules/spec.md | 0b0e71d38b970b2b4c5db507d4a28b28b9f0579f |  |
| openspec/changes/older-streams/specs/player-names/spec.md | e356d2d46fdf5f632d8c8b6d29811de166aeff02 |  |
| openspec/changes/older-streams/specs/telemetry/spec.md | 95f1cc3be9dcb1a10107e4b7831cb1b20d05995b |  |
| openspec/changes/older-streams/specs/terminal-client/spec.md | 52dd5b8c3974a65f8f46abc095add8e7624cbd37 |  |
| openspec/changes/older-streams/specs/world-sessions/spec.md | ddca90731e221d4aba47d57537419ef44c50e147 |  |
| openspec/changes/older-streams/tasks.md | sha256:feaafb81866b1eec1d8504d3c97304c23d1cd9fe5aaaa3c43c65fb230d7364be |  |
| openspec/review.json | absent |  |
| spikes/Cargo.lock | cb846687152cb56d3bc664efd4e80fd822945759 | sha256:1b3df87db30bd7398bb9692a5236a341d491d8039be22bff359c512a20faff5f |
| spikes/native-log/src/bin/nlog.rs | e63be0eeaefd30b628ec76ac5124c591ff0bb5b1 | sha256:223864d5d87f82ecf3e5a43ba69635ef71c979fa0bcdee91fb2b77fffd164d3b |
| spikes/native-log/src/lib.rs | 024098ac8e777969a2629f23f5e78445f09bb18e | sha256:1c76ecf42018909c4b5b573a9a4c8f550dfca17569e4336e34374c95a9116f39 |

## Plan review (2026-12-31)

Verdict approve at head 8129af624560bd50d509ac51ed2432aaea9dc3fe.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
