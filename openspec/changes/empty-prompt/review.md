---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-21T16:03:30+00:00
head: e6ee8d80862cd08f613ac31d0ce461597051c9ce
round: 3
next_id: 16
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
| R-13 | verify | blocker | in-change | The helper `played` waits for any refusal of the option 99. The two keepalive tests send that request twice, before and after the last text, so the first refusal already ends the wait. The next step needs the session to have recorded the last text in the journal, and nothing proves that. Order that fails with correct code: the fake game records the first WONT 99, the test task wakes and reads the journal, and only then the session reads `Cato nods.` or `Name: `. The journal then lacks that line or prompt. | crates/mu-core/tests/empty_prompt.rs:44 — "bytes.windows(3).any(\|part\| part == [IAC, WONT, SECOND])" | Let `played` wait for as many refusals of the option 99 as the script requests: count the matches, as `last_row_after` in crates/mu-cli/tests/client.rs does, and compare with the count of `then_answered` calls (2 for the two keepalive tests, 1 for the others). |  |  | false-test |
| R-14 | verify | blocker | in-change | covered row 'A journal of the format 1' failed its verification run | review > verification-failed — "A journal of the format 1: crates/mu-cli/tests/migrate.rs: a_journal_of_the_format_1" | fix the test or the code, then rerun the review |  |  | unmet-requirement |
| R-15 | verify | blocker | in-change | covered row 'The journal id of a file outlives a restart' failed its verification run | review > verification-failed — "The journal id of a file outlives a restart: crates/mu-cli/tests/journal.rs: the_journal_id_of_a_file_outlives_a_restart" | fix the test or the code, then rerun the review |  |  | unmet-requirement |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-14 | blocker | deferred | mu exited early with no output in 2 of 72 single runs while several cargo commands ran at once. Both tests pass at the current commit. The cause is not known, so a follow-up issue holds it. | https://github.com/seanb4t/mu-portal/issues/731 |
| R-15 | blocker | deferred | mu exited early with no output in 2 of 72 single runs while several cargo commands ran at once. Both tests pass at the current commit. The cause is not known, so a follow-up issue holds it. | https://github.com/seanb4t/mu-portal/issues/731 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | e604912834ea2194d9f209a8e5bf4b2c349cf360 | 636eea83b26584bc987578aeed0ba124334161a2a5c2af616a54a8634abb590b | 01c1d821cca4 | changes-requested | 12 | 0 | 0 | 0 |  |
| 2 | plan | check | 9d78e2408e90386e009d82a1c05bd3a815b24713 | 8b2cc3fae435647fb31809c28943f4bcb79d1f795b7f501dabe939984ddc3455 | 3cf44d71a7c7 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | e6ee8d80862cd08f613ac31d0ce461597051c9ce | c86ff12e29d57b3567d09e05d04b9e6d5a80cab8c9287ca595efd7239dce14f1 | 3cf44d71a7c7 | changes-requested | 3 | 0 | 0 | 12 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| mu migrate lists and writes nothing | MET | crates/mu-cli/src/migrate_verb.rs:343 — ""{}: journal format {} to format {}","; crates/mu-cli/src/migrate_verb.rs:358 — "run.line("nothing written: run mu migrate --apply to write");"; crates/mu-core/src/journal/file.rs:37 — "pub const FORMAT: i64 = 4;"; crates/mu-core/src/journal/migrate.rs:186 — "from => State::Pending { from, to: FORMAT },"; crates/mu-cli/tests/migrate.rs:60 — "&& line.contains("format 4")),"; crates/mu-cli/tests/migrate.rs:68 — "assert_eq!(fs::read(&path).unwrap(), before);"; crates/mu-cli/tests/migrate.rs:79 — "output.status.success() && stdout(&output).contains("nothing to migrate")," |  | 3 |
| mu migrate --apply runs each pending migration | MET | crates/mu-cli/src/migrate_verb.rs:391 — "match journal_migrate::run(path, &lock) {"; crates/mu-cli/src/migrate_verb.rs:400 — ""{}: journal format {} to format {}{removed}, copy {}.format-{}","; crates/mu-cli/src/migrate_verb.rs:412 — "Err(error) => run.failure(&error),"; crates/mu-core/src/journal/migrate.rs:297 — "file::check_chain(&old, path, from)?;"; crates/mu-cli/tests/migrate.rs:95 — "assert_eq!(format_of(&path), 4);"; crates/mu-cli/tests/migrate.rs:110 — "assert_eq!((hello.first_seq, hello.last_seq), (1, 5));"; crates/mu-cli/tests/migrate.rs:149 — "&& text.contains("event 3"),"; crates/mu-cli/tests/migrate.rs:152 — "assert_eq!(fs::read(&path).unwrap(), before);" |  | 3 |
| The journal file keeps each event across a restart | MET | crates/mu-core/src/journal/file.rs:1332 — "seq: inner.last.next(),"; crates/mu-core/src/journal/file.rs:763 — "migrate::run(path, &lock)?;"; crates/mu-cli/tests/journal.rs:763 — "assert_eq!(kept, before);"; crates/mu-cli/tests/journal.rs:767 — "assert_eq!(next.seq, last + 1);"; crates/mu-core/src/journal/file.rs:2052 — "assert_eq!(texts, ["a1"]);"; crates/mu-core/src/journal/migrate.rs:1215 — "prop_assert_eq!(&moved, &kept);" |  | 3 |
| Each journal has a journal id | MET | crates/mu-core/src/journal/file.rs:752 — "let id = Ulid::generate();"; crates/mu-core/src/journal/file.rs:1617 — "let started = make_new(&new, head.journal_id, head.created_ms).and_then(\|conn\| {"; crates/mu-core/src/journal/migrate.rs:533 — "set.execute(params!["journal_id", id.to_string()])?;"; crates/mu-cli/tests/journal.rs:780 — "assert_eq!(after.journal_id, before.journal_id);"; crates/mu-cli/tests/journal.rs:792 — "assert_ne!(after.journal_id, before.journal_id);"; crates/mu-cli/tests/journal.rs:812 — "assert_ne!(after.journal_id, before.journal_id);"; crates/mu-cli/tests/journal_backup.rs:385 — "assert_eq!((hello.journal_id, hello.last_seq >= 8), (id, true));"; crates/mu-cli/tests/journal_migration.rs:446 — "assert_ne!(new, id);" |  | 3 |
| The check of a restart reads the journal file | MET | crates/mu-core/src/journal/file.rs:796 — "State::Missing \| State::Current \| State::Pending { .. } => Ok(()),"; crates/mu-core/src/journal/file.rs:37 — "pub const FORMAT: i64 = 4;"; crates/mu-cli/src/journal.rs:187 — "FileJournal::check_header(path).map_err(\|error\| error.to_string())"; crates/mu-cli/tests/journal.rs:1149 — "assert!(text.contains(&path.display().to_string()), "{text}");"; crates/mu-cli/tests/journal.rs:1205 — "assert!(!dir.path().join("j.db.format-3").exists());"; crates/mu-cli/tests/journal.rs:1226 — "text.contains(&path.display().to_string()) && text.contains("format 5"),"; crates/mu-cli/tests/journal.rs:1243 — "assert!(!mu.exists());" |  | 3 |
| A prompt with no visible text gives no event | MET | crates/mu-core/src/session.rs:1813 — "Inbound::Prompt(prompt) if !has_visible_text(&prompt) => self.dropped_prompt(),"; crates/mu-config/src/ansi.rs:88 — "!plain(text).trim().is_empty()"; crates/mu-core/src/framer.rs:508 — "self.settings.tune.charset.decode(self.buffer.partial()),"; crates/mu-core/tests/empty_prompt.rs:68 — "(EventKind::Line, "\\u{1b}[0mCato nods.".to_owned()),"; crates/mu-core/tests/empty_prompt.rs:76 — "assert_eq!(from_the_game(&portal), []);"; crates/mu-core/tests/empty_prompt.rs:91 — "[(EventKind::Prompt, "\\u{1b}[0mName: ".to_owned())]"; crates/mu-core/tests/empty_prompt.rs:100 — "[(EventKind::Prompt, "\\u{7}".to_owned())]"; crates/mu-config/tests/ansi.rs:90 — "assert_eq!(has_visible_text(text), visible, "{text:?}");" |  | 3 |
| The check of the journal reports its migration state | MET | crates/mu-core/src/journal/file.rs:37 — "pub const FORMAT: i64 = 4;"; crates/mu-core/src/journal/migrate.rs:181 — "FORMAT => State::Current,"; crates/mu-cli/src/doctor_verb.rs:216 — "return vec![Finding::ok(CHECK, "a journal in memory".to_owned())];"; crates/mu-cli/src/doctor_verb.rs:224 — "Ok(JournalState::Current) => Finding::ok(CHECK, format!("{shown}: format {FORMAT}")),"; crates/mu-cli/src/doctor_verb.rs:227 — "format!("{shown}: format {from}, this build writes the format {to}: {MIGRATE}"),"; crates/mu-cli/src/doctor_verb.rs:240 — "format!("{shown}: not a journal file of mu; no command fixes it"),"; crates/mu-cli/tests/doctor.rs:220 — "&["problem", show(&journal), "format 2", "mu migrate --apply"],"; crates/mu-cli/tests/doctor.rs:241 — "&["problem", show(&journal), "format 5"],"; crates/mu-cli/tests/doctor.rs:256 — "holds(&line_of(&output, "journal"), &["problem", show(&journal)]);"; crates/mu-cli/tests/doctor.rs:270 — "holds(&line_of(&output, "journal"), &["ok", "format 4"]);"; crates/mu-cli/tests/doctor.rs:277 — "holds(&line_of(&output, "journal"), &["ok", "memory"]);"; crates/mu-cli/tests/doctor.rs:289 — "holds(&line_of(&output, "journal"), &["ok", "memory"]);" |  | 3 |
| mu doctor --fix runs each fix that it can | MET | crates/mu-cli/src/doctor_verb.rs:151 — "pending(&target, &looked, true, &mut run)"; crates/mu-cli/src/doctor_verb.rs:159 — "findings = checks(&target, &looked, STEPS);"; crates/mu-cli/src/doctor_verb.rs:168 — ".any(\|finding\| finding.level == Level::Problem)"; crates/mu-cli/src/doctor_verb.rs:181 — "if let Err(error) = fs::set_permissions(dir, fs::Permissions::from_mode(0o700)) {"; crates/mu-cli/src/migrate_verb.rs:391 — "match journal_migrate::run(path, &lock) {"; crates/mu-core/src/journal/migrate.rs:114 — "M::up_with_hook(FORMAT_4, removal),"; crates/mu-cli/tests/doctor.rs:494 — "assert_eq!(user_version, 4);"; crates/mu-cli/tests/doctor.rs:495 — "assert!(path.join("j.db.format-1").exists());"; crates/mu-cli/tests/doctor.rs:505 — "assert_eq!(mode(&run), 0o700);"; crates/mu-cli/tests/doctor.rs:521 — "assert_eq!(fs::read_to_string(&journal).unwrap(), "keep");" |  | 3 |
| mu journal restore puts a backup in the place of an empty journal | MET | crates/mu-cli/src/journal_verb.rs:296 — ""{shown}: {} events restored to the journal {}","; crates/mu-server/src/backup.rs:250 — "let events = count.saturating_sub(restored.dropped_prompts);"; crates/mu-cli/tests/journal_backup.rs:369 — "assert_eq!(without_mu(&again), without_mu(&file));" |  | 3 |
| A restored journal keeps the identity of the backup | MET | crates/mu-core/src/journal/migrate.rs:487 — "if !holds(conn, gone)? {"; crates/mu-core/src/journal/file.rs:1799 — "Inner::insert(&self.conn, event, key, fresh, origin, &hash).map_err(self.sqlite())?;"; crates/mu-core/src/journal/file.rs:2851 — "assert_eq!(event.seq, Seq(6));"; crates/mu-core/src/journal/file.rs:3093 — "assert_eq!(journal.stored(Seq(1), 10).unwrap(), stored);"; crates/mu-cli/tests/journal_backup.rs:421 — "assert_eq!((new["seq"].as_u64(), &new["world_key"]), (Some(6), &key));" |  | 3 |
| A restore ends each open stream | MET | crates/mu-core/src/journal/file.rs:1906 — "inner.live = broadcast::channel(DEFAULT_CAPACITY).0;"; crates/mu-core/src/journal/file.rs:1898 — "inner.id = checked.id;"; crates/mu-server/tests/host.rs:692 — "assert_eq!((hello.journal_id, hello.last_seq), (id, 3));" |  | 3 |
| A restore leaves out each prompt with no visible text | MET | crates/mu-core/src/journal/file.rs:1817 — "(self.remove)(&conn).map_err(\|error\| match error {"; crates/mu-core/src/journal/file.rs:1823 — "let dropped_prompts = compare(&before, &after, &self.new).map_err(opened)?;"; crates/mu-cli/src/journal_verb.rs:303 — "Ok(format!("{restored}\\n{shown}: left out {prompts}"))"; crates/mu-cli/tests/journal_backup.rs:473 — "assert_eq!(seen, kept);"; crates/mu-cli/tests/journal_backup.rs:508 — "fails_with(&restore(&server, &file).await, "line 3");"; crates/mu-core/src/journal/file.rs:3231 — "prop_assert_eq!(now, kept);" |  | 3 |
| The server moves an older journal file to the current format | MET | crates/mu-core/src/journal/file.rs:763 — "migrate::run(path, &lock)?;"; crates/mu-core/src/journal/migrate.rs:487 — "if !holds(conn, gone)? {"; crates/mu-cli/tests/journal_migration.rs:367 — "assert_eq!(hello(&server).await.journal_id, id);"; crates/mu-cli/tests/journal_migration.rs:459 — "assert_eq!((sixth.seq, sixth.world.as_str()), (6, WORLD));" |  | 3 |
| A migration keeps a copy of the old file | MET | crates/mu-core/src/journal/migrate.rs:353 — "fs::rename(part, copy).map_err(io(copy))?;"; crates/mu-cli/tests/journal_migration.rs:518 — "assert_eq!(computed, row.hash, "event {}", row.seq);"; crates/mu-cli/tests/journal_migration.rs:549 — "journal_fixture("journal-format-3-prompts.db")"; crates/mu-cli/tests/journal_migration.rs:564 — "assert_eq!(fs::read(&copy).unwrap(), before);" |  | 3 |
| The server reports a migration | MET | crates/mu-core/src/journal/migrate.rs:251 — ""the journal {} moved from format {from} to format {to},{removed} and the copy of the old file is {}","; crates/mu-cli/tests/journal_migration.rs:758 — "assert_eq!(lines.len(), 1, "{lines:?}");"; crates/mu-cli/tests/journal_migration.rs:843 — "assert_eq!(lines, Vec::<String>::new());" |  | 3 |
| The move to the format 4 removes each prompt with no visible text | MET | crates/mu-core/src/journal/file.rs:1197 — "&& !has_visible_text(&event.text)"; crates/mu-core/src/journal/migrate.rs:529 — "update.execute(params![sql_seq(last), &hash[..], sql_seq(old)])?;"; crates/mu-core/src/journal/migrate.rs:1215 — "prop_assert_eq!(&moved, &kept);"; crates/mu-cli/tests/journal_migration.rs:385 — "held_by(&server, &kept).await;"; crates/mu-cli/tests/journal_migration.rs:436 — "assert_eq!(found, [(2, "Welcome, bryn.")]);"; crates/mu-core/src/journal/migrate.rs:1134 — "assert_eq!(numbers, [(4, 4, "a1"), (5, 6, "a2")]);" |  | 3 |
| A move that removes a prompt gives the journal a new id | MET | crates/mu-core/src/journal/migrate.rs:533 — "set.execute(params!["journal_id", id.to_string()])?;"; crates/mu-cli/tests/journal_migration.rs:446 — "assert_ne!(new, id);"; crates/mu-cli/tests/journal_migration.rs:450 — "assert_eq!((origin.to_string(), second.origin_seq), (id, 3));" |  | 3 |
| A move that loses another event fails | MET | crates/mu-core/src/journal/migrate.rs:337 — "let dropped_prompts = file::compare(&before, &after, new)?;"; crates/mu-core/src/journal/file.rs:1278 — "} else if after.digest != before.digest {"; crates/mu-core/src/journal/migrate.rs:979 — "assert!(matches!(error, OpenError::Migrated { .. }), "{error}");"; crates/mu-core/src/journal/migrate.rs:1011 — "assert_ne!(digest_after(sql), old.digest, "{sql}");"; crates/mu-core/src/journal/migrate.rs:1079 — "assert_eq!(fs::read(&path).unwrap(), before);" |  | 3 |
| A move names the count of the removed prompts | MET | crates/mu-core/src/journal/migrate.rs:248 — "format!(" the move removed {},", empty_prompts(dropped_prompts))"; crates/mu-cli/src/migrate_verb.rs:397 — "format!(", removed {prompts}")"; crates/mu-core/src/journal/migrate.rs:1157 — "assert_eq!(empty_prompts(1), "1 prompt with no visible text");"; crates/mu-cli/tests/journal_migration.rs:812 — "assert_eq!(moved.count(), 1, "{lines:?}");"; crates/mu-cli/tests/journal_migration.rs:824 — "!lines.iter().any(\|line\| line.contains("no visible text")),"; crates/mu-cli/tests/migrate.rs:129 — "assert_eq!(moved.count(), 1, "{out}");" |  | 3 |
| A journal file of a format that is too new stops the start | MET | crates/mu-core/src/journal/file.rs:112 — "{} has the journal format {found}, and this build reads format {FORMAT}"; crates/mu-core/src/journal/file.rs:1083 — "if format == wanted {"; crates/mu-cli/tests/journal_migration.rs:862 — "&& text.contains("format 5")"; crates/mu-cli/tests/journal_migration.rs:273 — "assert_eq!(fs::read(path).unwrap(), before, "{text}");" |  | 3 |
| A span for a migration of the journal | MET | crates/mu-core/src/journal/migrate.rs:226 — "mu.journal.format.from = from,"; crates/mu-core/src/journal/migrate.rs:236 — "span.record("otel.status_code", "ERROR");"; crates/mu-core/src/journal/file.rs:37 — "pub const FORMAT: i64 = 4;"; crates/mu-cli/tests/telemetry.rs:905 — "(Some(Value::IntValue(1)), Some(Value::IntValue(4)))"; crates/mu-cli/tests/telemetry.rs:920 — "(Some(Value::IntValue(2)), Some(Value::IntValue(4)))"; crates/mu-cli/tests/telemetry.rs:929 — "(Some(Value::IntValue(3)), Some(Value::IntValue(4)))"; crates/mu-cli/tests/telemetry.rs:949 — "assert_eq!(status.code, StatusCode::Error as i32);"; crates/mu-cli/tests/telemetry.rs:963 — "assert_eq!(spans_named(&collector, "journal.migration").len(), 0);" |  | 3 |
| The metric of the dropped prompts | MET | crates/mu-core/src/session.rs:1140 — ""monotonic_counter.mu.prompts.dropped" = 1_u64,"; crates/mu-core/src/session.rs:1813 — "Inbound::Prompt(prompt) if !has_visible_text(&prompt) => self.dropped_prompt(),"; crates/mu-cli/tests/telemetry_engine.rs:789 — "(Some(2), Some(1))"; crates/mu-cli/tests/telemetry_engine.rs:795 — "assert_eq!(prompts_of(&["HP 10> "]), (None, Some(1)));" |  | 3 |
| A prompt with no visible text changes nothing in the pane | MET | crates/mu-core/src/session.rs:1813 — "Inbound::Prompt(prompt) if !has_visible_text(&prompt) => self.dropped_prompt(),"; crates/mu-config/src/ansi.rs:88 — "!plain(text).trim().is_empty()"; crates/mu-cli/tests/client.rs:6280 — "last_row_after(b"Bryn waves.\\r\\n", b"\\x1b[0m").await,"; crates/mu-cli/tests/client.rs:6289 — "assert_eq!(last_row_after(&prompt, &keepalive).await, "HP 10>");" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A pending journal migration | crates/mu-cli/tests/migrate.rs: a_pending_journal_migration | covered | pass | 3 |
| Nothing pending | crates/mu-cli/tests/migrate.rs: nothing_pending | covered | pass | 3 |
| A journal of the format 1 | crates/mu-cli/tests/migrate.rs: a_journal_of_the_format_1 | covered | fail | 3 |
| A journal that does not check | crates/mu-cli/tests/migrate.rs: a_journal_that_does_not_check | covered | pass | 3 |
| Events outlive a restart | crates/mu-cli/tests/journal.rs: events_outlive_a_restart | covered | pass | 3 |
| A read of one world after a restart | crates/mu-core/src/journal/file.rs: a_read_of_one_world_after_a_restart | covered | pass | 3 |
| The journal id of a file outlives a restart | crates/mu-cli/tests/journal.rs: the_journal_id_of_a_file_outlives_a_restart | covered | fail | 3 |
| A new file has a new journal id | crates/mu-cli/tests/journal.rs: a_new_file_has_a_new_journal_id | covered | pass | 3 |
| A memory journal has a new journal id at each start | crates/mu-cli/tests/journal.rs: a_memory_journal_has_a_new_journal_id_at_each_start | covered | pass | 3 |
| A restored file keeps the journal id of the backup | crates/mu-cli/tests/journal_backup.rs: the_journal_goes_on_after_a_restore | covered | pass | 3 |
| A file that is not a journal fails the check | crates/mu-cli/tests/journal.rs: the_check_of_a_restart_reads_the_file | covered | pass | 3 |
| A missing directory passes the check | crates/mu-cli/tests/journal.rs: a_missing_directory_passes_the_check | covered | pass | 3 |
| An older format passes the check | crates/mu-cli/tests/journal.rs: an_older_format_passes_the_check | covered | pass | 3 |
| The format 2 passes the check | crates/mu-cli/tests/journal.rs: the_format_2_passes_the_check | covered | pass | 3 |
| A later format fails the check | crates/mu-cli/tests/journal.rs: a_later_format_fails_the_check | covered | pass | 3 |
| The format 3 passes the check | crates/mu-cli/tests/journal.rs: the_format_3_passes_the_check | covered | pass | 3 |
| A keepalive of only a color code | crates/mu-core/tests/empty_prompt.rs: a_keepalive_of_only_a_color_code_gives_no_event | covered | pass | 3 |
| A prompt of only spaces | crates/mu-core/tests/empty_prompt.rs: a_prompt_of_only_spaces_gives_no_event | covered | pass | 3 |
| A part of an escape sequence | crates/mu-core/tests/empty_prompt.rs: a_part_of_an_escape_sequence_gives_no_event | covered | pass | 3 |
| Visible text after a keepalive | crates/mu-core/tests/empty_prompt.rs: visible_text_after_a_keepalive_gives_one_prompt | covered | pass | 3 |
| A control character is visible | crates/mu-core/tests/empty_prompt.rs: a_prompt_of_a_control_character_gives_an_event | covered | pass | 3 |
| A journal of an older format | crates/mu-cli/tests/doctor.rs: a_journal_of_an_older_format | covered | pass | 3 |
| A journal of a later format | crates/mu-cli/tests/doctor.rs: a_journal_of_a_later_format | covered | pass | 3 |
| A file that is not a journal | crates/mu-cli/tests/doctor.rs: a_file_that_is_not_a_journal | covered | pass | 3 |
| A current journal | crates/mu-cli/tests/doctor.rs: a_current_journal | covered | pass | 3 |
| A server with a memory journal | crates/mu-cli/tests/doctor.rs: a_server_with_a_memory_journal | covered | pass | 3 |
| A memory journal with no server | crates/mu-cli/tests/doctor.rs: a_memory_journal_with_no_server | covered | pass | 3 |
| A fix of an old journal | crates/mu-cli/tests/doctor.rs: a_fix_of_an_old_journal | covered | pass | 3 |
| A fix of an open socket directory | crates/mu-cli/tests/doctor.rs: a_fix_of_an_open_socket_directory | covered | pass | 3 |
| A problem that no fix solves | crates/mu-cli/tests/doctor.rs: a_problem_that_no_fix_solves | covered | pass | 3 |
| A restore into a new journal | crates/mu-cli/tests/journal_backup.rs: restore_into_a_new_journal | covered | pass | 3 |
| The journal goes on after a restore | crates/mu-core/src/journal/file.rs: the_journal_goes_on_after_a_restore | covered | pass | 3 |
| A restored world keeps its key | crates/mu-cli/tests/journal_backup.rs: a_restored_world_keeps_its_key | covered | pass | 3 |
| A client sees the restored journal | crates/mu-server/tests/host.rs: a_restore_ends_the_streams | covered | pass | 3 |
| A restore of a backup with empty prompts | crates/mu-cli/tests/journal_backup.rs: a_restore_of_a_backup_with_empty_prompts | covered | pass | 3 |
| A restore that leaves out one prompt | crates/mu-cli/tests/journal_backup.rs: a_restore_that_leaves_out_one_prompt | covered | pass | 3 |
| A backup of only empty prompts | crates/mu-core/src/journal/file.rs: a_backup_of_only_empty_prompts_restores | covered | pass | 3 |
| A changed empty prompt | crates/mu-cli/tests/journal_backup.rs: a_changed_empty_prompt_is_refused | covered | pass | 3 |
| A version 1 backup with empty prompts | crates/mu-core/src/journal/file.rs: a_version_1_backup_loses_its_empty_prompts | covered | pass | 3 |
| A journal of the format 1 | crates/mu-cli/tests/journal_migration.rs: a_journal_of_the_format_1_opens | covered | pass | 3 |
| A journal of the format 2 | crates/mu-cli/tests/journal_migration.rs: a_journal_of_the_format_2 | covered | pass | 3 |
| The journal goes on after a migration | crates/mu-cli/tests/journal_migration.rs: the_journal_goes_on_after_a_migration | covered | pass | 3 |
| An empty journal of the format 1 | crates/mu-cli/tests/journal_migration.rs: an_empty_journal_of_the_format_1_opens | covered | pass | 3 |
| A journal of the format 3 | crates/mu-cli/tests/journal_migration.rs: a_journal_of_the_format_3 | covered | pass | 3 |
| The copy of a migration | crates/mu-cli/tests/journal_migration.rs: the_copy_of_a_migration | covered | pass | 3 |
| The copy of a file of the format 2 | crates/mu-cli/tests/journal_migration.rs: the_copy_of_a_file_of_the_format_2 | covered | pass | 3 |
| The copy outlives a restart | crates/mu-cli/tests/journal_migration.rs: the_copy_outlives_a_restart | covered | pass | 3 |
| The copy keeps the removed prompts | crates/mu-cli/tests/journal_migration.rs: the_copy_keeps_the_removed_prompts | covered | pass | 3 |
| The line of a migration | crates/mu-cli/tests/journal_migration.rs: the_line_of_a_migration | covered | pass | 3 |
| The line of a move from the format 2 | crates/mu-cli/tests/journal_migration.rs: the_line_of_a_move_from_the_format_2 | covered | pass | 3 |
| No line for a current file | crates/mu-cli/tests/journal_migration.rs: no_line_for_a_current_file | covered | pass | 3 |
| A journal of the format 3 with empty prompts | crates/mu-cli/tests/journal_migration.rs: a_journal_of_the_format_3_with_empty_prompts | covered | pass | 3 |
| The next event after a removal | crates/mu-cli/tests/journal_migration.rs: the_next_event_after_a_removal | covered | pass | 3 |
| A search after a removal | crates/mu-cli/tests/journal_migration.rs: a_search_after_a_removal | covered | pass | 3 |
| A journal of only empty prompts | crates/mu-core/src/journal/migrate.rs: a_journal_of_only_empty_prompts_becomes_empty | covered | pass | 3 |
| A journal of the format 1 with empty prompts | crates/mu-core/src/journal/migrate.rs: a_journal_of_the_format_1_loses_its_empty_prompts | covered | pass | 3 |
| A journal that starts after its first event | crates/mu-core/src/journal/migrate.rs: a_removal_keeps_the_hash_of_an_anchor_above_zero | covered | pass | 3 |
| The journal id after a removal | crates/mu-cli/tests/journal_migration.rs: a_removal_gives_a_new_journal_id | covered | pass | 3 |
| A new file that lacks a line | crates/mu-core/src/journal/migrate.rs: a_new_file_that_lacks_a_line_fails_the_comparison | covered | pass | 3 |
| The line of the server with a removal | crates/mu-cli/tests/journal_migration.rs: the_line_of_the_server_with_a_removal | covered | pass | 3 |
| The line of the verb with a removal | crates/mu-cli/tests/migrate.rs: the_line_of_the_verb_with_a_removal | covered | pass | 3 |
| The line of a move that removes one prompt | crates/mu-core/src/journal/migrate.rs: the_words_of_the_count | covered | pass | 3 |
| The line of a move with no removal | crates/mu-cli/tests/journal_migration.rs: the_line_of_a_move_with_no_removal | covered | pass | 3 |
| A journal of the format 5 | crates/mu-cli/tests/journal_migration.rs: a_journal_of_a_later_format_stops_the_start | covered | pass | 3 |
| The span of a migration | crates/mu-cli/tests/telemetry.rs: span_of_a_migration | covered | pass | 3 |
| The span of a move from the format 2 | crates/mu-cli/tests/telemetry.rs: the_span_of_a_move_from_the_format_2 | covered | pass | 3 |
| No span for a current file | crates/mu-cli/tests/telemetry.rs: no_migration_span_for_a_current_file | covered | pass | 3 |
| The span of a move from the format 3 | crates/mu-cli/tests/telemetry.rs: the_span_of_a_move_from_the_format_3 | covered | pass | 3 |
| Two keepalives and one prompt | crates/mu-cli/tests/telemetry_engine.rs: dropped_prompts_are_counted | covered | pass | 3 |
| A world with no keepalive | crates/mu-cli/tests/telemetry_engine.rs: a_world_with_no_keepalive_counts_no_dropped_prompt | covered | pass | 3 |
| A keepalive after a line | crates/mu-cli/tests/client.rs: a_keepalive_after_a_line_keeps_the_last_row | covered | pass | 3 |
| A keepalive after a visible prompt | crates/mu-cli/tests/client.rs: a_keepalive_after_a_prompt_keeps_the_last_row | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-config -p mu-model --locked` (round 3)
- exit 0: `cargo nextest run -p mu-core --test empty_prompt --locked` (round 3)
- exit 0: `cargo nextest run -p mu-core -p mu-cli --test empty_prompt --test telemetry_engine --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(keeps_the_last_row)'` (round 3)
- exit 0: `git status --short crates/mu-cli/tests/fixtures` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(journal::migrate)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(the_words_of_the_count)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --test migrate --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test doctor --test migrate --test journal --test telemetry --locked` (round 3)
- exit 0: `mise run lint:specs` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(journal::file)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked` (round 3)
- exit 0: `ls .changes/unreleased` (round 3)
- exit 0: `mise run check` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test migrate -E 'test(=a_pending_journal_migration)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test migrate -E 'test(=nothing_pending)'` (round 3)
- exit 100: `cargo nextest run -p mu-cli --locked --test migrate -E 'test(=a_journal_of_the_format_1)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test migrate -E 'test(=a_journal_that_does_not_check)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal -E 'test(=events_outlive_a_restart)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked --lib -E 'test(=journal::file::tests::a_read_of_one_world_after_a_restart)'` (round 3)
- exit 100: `cargo nextest run -p mu-cli --locked --test journal -E 'test(=the_journal_id_of_a_file_outlives_a_restart)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal -E 'test(=a_new_file_has_a_new_journal_id)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal -E 'test(=a_memory_journal_has_a_new_journal_id_at_each_start)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_backup -E 'test(=the_journal_goes_on_after_a_restore)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal -E 'test(=the_check_of_a_restart_reads_the_file)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal -E 'test(=a_missing_directory_passes_the_check)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal -E 'test(=an_older_format_passes_the_check)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal -E 'test(=the_format_2_passes_the_check)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal -E 'test(=a_later_format_fails_the_check)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal -E 'test(=the_format_3_passes_the_check)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked --test empty_prompt -E 'test(=a_keepalive_of_only_a_color_code_gives_no_event)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked --test empty_prompt -E 'test(=a_prompt_of_only_spaces_gives_no_event)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked --test empty_prompt -E 'test(=a_part_of_an_escape_sequence_gives_no_event)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked --test empty_prompt -E 'test(=visible_text_after_a_keepalive_gives_one_prompt)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked --test empty_prompt -E 'test(=a_prompt_of_a_control_character_gives_an_event)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test doctor -E 'test(=a_journal_of_an_older_format)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test doctor -E 'test(=a_journal_of_a_later_format)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test doctor -E 'test(=a_file_that_is_not_a_journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test doctor -E 'test(=a_current_journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test doctor -E 'test(=a_server_with_a_memory_journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test doctor -E 'test(=a_memory_journal_with_no_server)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test doctor -E 'test(=a_fix_of_an_old_journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test doctor -E 'test(=a_fix_of_an_open_socket_directory)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test doctor -E 'test(=a_problem_that_no_fix_solves)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_backup -E 'test(=restore_into_a_new_journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked --lib -E 'test(=journal::file::tests::the_journal_goes_on_after_a_restore)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_backup -E 'test(=a_restored_world_keeps_its_key)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --locked --test host -E 'test(=a_restore_ends_the_streams)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_backup -E 'test(=a_restore_of_a_backup_with_empty_prompts)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_backup -E 'test(=a_restore_that_leaves_out_one_prompt)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked --lib -E 'test(=journal::file::tests::a_backup_of_only_empty_prompts_restores)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_backup -E 'test(=a_changed_empty_prompt_is_refused)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked --lib -E 'test(=journal::file::tests::a_version_1_backup_loses_its_empty_prompts)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_migration -E 'test(=a_journal_of_the_format_1_opens)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_migration -E 'test(=a_journal_of_the_format_2)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_migration -E 'test(=the_journal_goes_on_after_a_migration)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_migration -E 'test(=an_empty_journal_of_the_format_1_opens)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_migration -E 'test(=a_journal_of_the_format_3)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_migration -E 'test(=the_copy_of_a_migration)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_migration -E 'test(=the_copy_of_a_file_of_the_format_2)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_migration -E 'test(=the_copy_outlives_a_restart)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_migration -E 'test(=the_copy_keeps_the_removed_prompts)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_migration -E 'test(=the_line_of_a_migration)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_migration -E 'test(=the_line_of_a_move_from_the_format_2)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_migration -E 'test(=no_line_for_a_current_file)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_migration -E 'test(=a_journal_of_the_format_3_with_empty_prompts)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_migration -E 'test(=the_next_event_after_a_removal)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_migration -E 'test(=a_search_after_a_removal)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked --lib -E 'test(=journal::migrate::tests::a_journal_of_only_empty_prompts_becomes_empty)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked --lib -E 'test(=journal::migrate::tests::a_journal_of_the_format_1_loses_its_empty_prompts)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked --lib -E 'test(=journal::migrate::tests::a_removal_keeps_the_hash_of_an_anchor_above_zero)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_migration -E 'test(=a_removal_gives_a_new_journal_id)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked --lib -E 'test(=journal::migrate::tests::a_new_file_that_lacks_a_line_fails_the_comparison)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_migration -E 'test(=the_line_of_the_server_with_a_removal)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test migrate -E 'test(=the_line_of_the_verb_with_a_removal)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked --lib -E 'test(=journal::migrate::tests::the_words_of_the_count)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_migration -E 'test(=the_line_of_a_move_with_no_removal)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_migration -E 'test(=a_journal_of_a_later_format_stops_the_start)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test telemetry -E 'test(=span_of_a_migration)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test telemetry -E 'test(=the_span_of_a_move_from_the_format_2)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test telemetry -E 'test(=no_migration_span_for_a_current_file)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test telemetry -E 'test(=the_span_of_a_move_from_the_format_3)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test telemetry_engine -E 'test(=dropped_prompts_are_counted)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test telemetry_engine -E 'test(=a_world_with_no_keepalive_counts_no_dropped_prompt)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(=a_keepalive_after_a_line_keeps_the_last_row)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(=a_keepalive_after_a_prompt_keeps_the_last_row)'` (round 3)

## Dropped

None.

## Lens notes

- verify: The read checks of the tasks 1.5, 2.7 and 3.3 hold: each of the seven named pages makes its statement.
- verify: The test a_journal_of_the_format_1 of crates/mu-cli/tests/migrate.rs reads the range of the first stream message and not the events themselves. The tests of crates/mu-cli/tests/journal_migration.rs read the events after the same move.
- verify: The recorded run of `empty_prompt` passed. ver-1 is an order that the wait permits, not a failure that a run showed.
- verify: This batch did not judge the read checks of tasks.md, which belong to batch 1.
- verify: This batch read the code that mu doctor reaches: doctor_verb.rs, migrate_verb.rs, the move in journal/migrate.rs, and the chain check and the comparison in journal/file.rs. That code follows D4, D5, D6, D7 and D9. The session, the restore, the client and the read checks of tasks.md belong to the other batches and were not read here.
- verify: The changed lines of crates/mu-cli/tests/doctor.rs only move the current format to 4 and the later format to 5. The tests of the two requirements rely on no new wait.
- verify: apply.json lists each of the 18 tasks as done.
- verify: This batch read D5, D7, D8 and the restore part of D9, and the restore part of I2. The tests of the move in migrate.rs and the other decisions belong to the requirements of the other batches.
- verify: The test no_line_for_a_current_file asserts the THEN of its scenario as it is written, so it looks for `format 3` only. A move of a current file that names `format 4` twice would pass it. The unit tests the_state_of_each_file and a_migrated_chain_passes_the_check hold that a file of the format 4 is current.
- verify: The test a_move_that_loses_a_line_keeps_the_old_file removes the `.new` file itself, because `run` and not `migrate` cleans up. The test a_migration_that_fails_on_the_new_file_keeps_the_old_file proves that cleanup on the built binary.
- verify: Each test of a line of stderr reads it after the serving line, and the server writes the line of the move before that line to the same stream, so these waits hold.
- verify: The wait of last_row_after holds: the second refusal of option 99 comes after the session took the keepalive, the journal gives the later line of beta/bryn after it, and the client draws each frame as one synchronized update from one snapshot.
- verify: The test of the visible prompt compares with the row without its trailing space, because a terminal row does not show that space. An empty last row still fails it.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/journal-migration/spec.md","Scenario: A journal of only empty prompts"],"**THEN** the journal holds no event, and the next event gets the sequence number 1"] | resolved | resolved in round 3 from fixed 90e70406464da88ef3707754e99c06cd3e53b964 | 1 |  |  | pap-1: D7 fails a move when the first number differs, but a journal of only empty prompts goes from first number 1 to 0, so the move that its scenario asks for is refused. D8 uses the same comparison, so a restore of such a backup fails too.; ped-1: D7 refuses the move of a journal that holds only empty prompts. The check of a file gives the first number 0 when no event is left and 1 before, so 'the first number differs' is true, and the server does not start. A restore of such a backup fails in the same way, because D8 compares as D7 does. The planned test a_journal_of_only_empty_prompts_becomes_empty goes red on D7 as it is written. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Requirement: A prompt with no visible text gives no event"],"The bytes of that prompt SHALL still count as part of the unfinished line, so a later prompt or line holds them."] | resolved | resolved in round 3 from fixed 90e70406464da88ef3707754e99c06cd3e53b964 | 1 |  |  | The requirement says that the bytes of each dropped prompt stay in the unfinished line. For a prompt that GA or EOR ends, the framer clears the text, and D1 and the non-goals keep the framer as it is, so no decision produces this. |
| R-3 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/journal-migration/spec.md","Requirement: A move that loses another event fails"],"IF it does not, THEN the move SHALL fail, and the journal file SHALL hold the bytes of the old file."] | resolved | resolved in round 3 from fixed 90e70406464da88ef3707754e99c06cd3e53b964 | 1 |  |  | No planned test fails if `migrate` never calls the comparison of D7. The unit test of task 2.2 calls the comparison alone, and the test that I4 names fails earlier, in the SQL of the second migration. So the rule that a difference stops the move and keeps the old bytes has no proof. |
| R-4 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I2: A move or a restore keeps each other event with each of its fields, in the same order."] | resolved | resolved in round 3 from fixed 90e70406464da88ef3707754e99c06cd3e53b964 | 1 |  |  | I2 also holds for a restore, but no planned test fails if `finish` of `FileRestore` does not call the comparison of D8. The two unit tests of task 3.1 are restores that succeed. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D7: The move compares the events of the two files"],"if the new file holds an empty prompt, if the first number differs, or if the journal id does not follow D6"] | resolved | resolved in round 3 from fixed 90e70406464da88ef3707754e99c06cd3e53b964 | 1 |  |  | D7 names five conditions that stop a move, and the two tests of task 2.2 reach only the digest and the count. No test gives the comparison a new file that still holds an empty prompt, that has another start, that keeps the journal id after a removal, or that has a new id with no removal. |
| R-6 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D7: The move compares the events of the two files"],"It gives the count of the empty prompts and the count and the SHA3-512 digest of the others."] | resolved | resolved in round 3 from fixed 90e70406464da88ef3707754e99c06cd3e53b964 | 1 |  |  | The removal and the comparison share one test for an empty prompt. If that test forgets the kind, it also removes an input, an echo or a typed text that is blank, and the comparison passes, because it counts the same events as empty prompts. No planned test has such an event: the only event of a player in the fixture is `look`, and the property test mixes only lines and prompts. |
| R-7 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: One routine removes the prompts"],"It reads the events in the order of their numbers, in pages, so the memory does not grow with the journal."] | resolved | resolved in round 3 from fixed 90e70406464da88ef3707754e99c06cd3e53b964 | 1 |  |  | D5 reads the events in pages while it deletes rows and moves later rows to lower numbers, and no planned test has more events than one page. An error at the end of a page shows only on a long journal. There the check of the chain or the comparison refuses the move, so the server does not start. The journal of the owner has about 7000 events. |
| R-8 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["tasks.md","2. The journal format 4"],"Write \\"1 prompt\\" for one."] | resolved | resolved in round 3 from fixed 90e70406464da88ef3707754e99c06cd3e53b964 | 1 |  |  | The count 1 has no test. Task 2.4 asks for `1 prompt`, but each test of a line about a move removes three prompts or none. For a restore the requirement gives one fixed text, so a restore that leaves out one prompt prints `left out 1 prompts`, against the rule of the move. |
| R-9 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D5: One routine removes the prompts"],"A world whose only events were empty prompts keeps its row in `worlds`, and its key is not used."] | resolved | resolved in round 3 from fixed 90e70406464da88ef3707754e99c06cd3e53b964 | 1 |  | severity? should-fix 0.66 | D5 says that the key of a world whose only events were empty prompts is not used. The open reads each row of worlds, so the next event of that world takes the key, and a rename to that id is refused as a world with events. |
| R-10 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D5: One routine removes the prompts"],"The text of the schema of a moved file then differs from that of a new file, only for the files that lose a prompt."] | resolved | resolved in round 3 from fixed 90e70406464da88ef3707754e99c06cd3e53b964 | 1 |  |  | D5 rejects a second table because the schema text would differ from a new file. A new file already gets its events table through the same create and rename of the format 2, so a second table with the same columns ends with the same text. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/event-journal/spec.md","Requirement: A prompt with no visible text gives no event"],"The bytes of that prompt SHALL still count as part of the unfinished line"] | resolved | resolved in round 3 from fixed 90e70406464da88ef3707754e99c06cd3e53b964 | 1 |  |  | Keepalives with no GA stay in the unfinished line, and the framer cuts that line at 64 KiB into a line event. After 16384 keepalives of ESC `[0m` with no line end between them (about 8 days at one each 45 seconds), the game gives a line of only color codes. It is an event and an empty row, and no counter shows it. This happens today too. |
| R-12 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/journal-backup/spec.md","Requirement: A restore leaves out each prompt with no visible text"],"The other events SHALL keep their order, their ids, their origins, their worlds and each other field."] | resolved | resolved in round 3 from fixed 90e70406464da88ef3707754e99c06cd3e53b964 | 1 |  |  | The removal in a restore covers an unbounded domain, any mix of events in a backup of the version 1 or 2, and has only tests with fixed events. The move gets a property test. |
| R-13 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-core/tests/empty_prompt.rs",44] | fixed | 4cbd96a26e2d027aac118fe63e56864b84deabec | 3 |  |  | The helper `played` waits for any refusal of the option 99. The two keepalive tests send that request twice, before and after the last text, so the first refusal already ends the wait. The next step needs the session to have recorded the last text in the journal, and nothing proves that. Order that fails with correct code: the fake game records the first WONT 99, the test task wakes and reads the journal, and only then the session reads `Cato nods.` or `Name: `. The journal then lacks that line or prompt. |
| R-14 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","verification-failed"],"A journal of the format 1: crates/mu-cli/tests/migrate.rs: a_journal_of_the_format_1"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/731; reason: mu exited early with no output in 2 of 72 single runs while several cargo commands ran at once. Both tests pass at the current commit. The cause is not known, so a follow-up issue holds it. |  | operator override |  | covered row 'A journal of the format 1' failed its verification run |
| R-15 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","verification-failed"],"The journal id of a file outlives a restart: crates/mu-cli/tests/journal.rs: the_journal_id_of_a_file_outlives_a_restart"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/731; reason: mu exited early with no output in 2 of 72 single runs while several cargo commands ran at once. Both tests pass at the current commit. The cause is not known, so a follow-up issue holds it. |  | operator override |  | covered row 'The journal id of a file outlives a restart' failed its verification run |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Changed-20261221-104318.619.yaml | 123fcd8fcdd30c29169ed011a7b5944a1d751730 | sha256:531c215230e143fa395a0d137fc289e7eca9fe7207b21e993c166a5e99781c46 |
| .changes/unreleased/Fixed-20261221-104318.611.yaml | f3ae5900c351410dadce6bac89a55bc3c295d113 | sha256:51fb5f9a565031e720690a1464f8a02a55db3de97e5298e931ceb4f8872afbec |
| crates/mu-cli/src/journal_verb.rs | 8b374f3738d5e21210a389969ad334f4ba036f0d | sha256:fb940d9330cb017005727c40381624011ecfd5b81d62210b94553f3506d1a4e5 |
| crates/mu-cli/src/migrate_verb.rs | fb388d4acf994316dc81b3c02d12abb4c7d772a7 | sha256:dba51ef20355e2273eb6e4442ac6bd50c261e4daddce030da392cac054d21cef |
| crates/mu-cli/tests/client.rs | 2f750af1505a7d6704d398576fcf4c4b15a29374 | sha256:6f80e2ce4c621e0832d1d224da84ac43f1168c21dd639fc8d989fa5eff7c09c7 |
| crates/mu-cli/tests/doctor.rs | 5278f18a89f6ad1dc5491a18b426a3195d265e15 | sha256:2682ed9bd99509a2dbc343c7e96f9f84ca594982f0aefa59d31cd73cf46b3212 |
| crates/mu-cli/tests/fixtures/journal-backup-v2-prompts.jsonl | d15ba8b9f0f8b3497ecc6b9b0dff1675513cba38 | sha256:ae68a818491b6c2a1b9cde74d20e1ff6b8b2079fdedbb7af6f0a76b75928c8cb |
| crates/mu-cli/tests/fixtures/journal-format-3-prompts.db.hex | 2dbd19204bfb96a20780d0455e4d7f4c8677f02c | sha256:0e4bc7d9329a70854f9b80b144abd134f6a6ffccecc6fd2702c79553a13e61a8 |
| crates/mu-cli/tests/fixtures/journal-format-3.db.hex | 48adc1508d91280e56cc55fe37df9dc4ea04891d | sha256:ad698b6d730b7d98d64a5d3f9e92edd10219caad33350ea8497f77463224f9d5 |
| crates/mu-cli/tests/journal.rs | 8fec86e8d6ed1076625ddaef89fe2f175488d25d | sha256:650fc4332674677cd862dc88d5601140a31efa12663cf8b1744f68496de043d8 |
| crates/mu-cli/tests/journal_backup.rs | 3b158ff948ad22c3023d424bc312efbc2f1e81ac | sha256:173029b452b2f68260006e1f5190c85534597cd5bf4e60bda30db46ccb3860f6 |
| crates/mu-cli/tests/journal_migration.rs | db2cd04acda79d4ebb78c5446cfa07430a7c3ab6 | sha256:736ba4aa59f78b5f60442204a3d83e5c976347b7c64d0c8108dfcea473867b31 |
| crates/mu-cli/tests/migrate.rs | 85bf466e83b6954d8995507e2eb829b1fe77070f | sha256:d123d1cf749d4c8cdc168470f764e145108a482bbc4b91df3471ce9d30483ef7 |
| crates/mu-cli/tests/support/mod.rs | f3122e8669db64f1fc7695a1f0e65cd8b023350b | sha256:bb8c908b04a4be678f417c3d781dc578f75d0a9114af7073dc8f05d6656f555e |
| crates/mu-cli/tests/telemetry.rs | fd7dc2425198036bbf9104c953752ee56c5048ae | sha256:1ab9023ee808ccf03bc3feee6cdca9cc730424219300c4ff08a96bfc6878d81a |
| crates/mu-cli/tests/telemetry_engine.rs | 58d1414314b484e769740c55b456cb31e659cfb9 | sha256:93ebd668cd800df4ba5a0d74db9ea53a7644fc75dd005d8dab8fd7499f42aa76 |
| crates/mu-config/src/ansi.rs | 8a03a0b67379bee0610bbce5655c8e450825de90 | sha256:f734f983da91eee70f7a5644fcc7e8e32c33f8ba84d88d68d73447e2c103104b |
| crates/mu-config/tests/ansi.rs | effd94978e641fc79b028c290bc7d1a87fe0dc77 | sha256:aba8fee4598fdf78925454dc402510c2996801ad18cb8a768f8aa458914f6754 |
| crates/mu-core/src/journal.rs | a74bdbcfc88074fccb7bb312b3270a0cc07dcb08 | sha256:8034c98f1368c02a5d3568b66c5bd880e1a23078dcc78540ed7d4f4946036f07 |
| crates/mu-core/src/journal/file.rs | af4944630e2360aa73c5817c4edfa3c6ffaef822 | sha256:2dabf343d97f718a0ae0c36b95f321fa3d1540fdc240249194ef74db569e33d5 |
| crates/mu-core/src/journal/migrate.rs | ddd0b9ea0d55d90b70873f6cbf2d58d80e5606ce | sha256:6579179f29e8f0b248d7b09a365a14f48e5fd0660bdc84ba2d6a0a8c5dc57fdd |
| crates/mu-core/src/lib.rs | 16f616e9d2c8c593c311ffcaf59d5126f010d5c1 | sha256:914000fc4ef4e7700417e8c6ff7dbeed3e8855ae2338523c911e64b11e74dadf |
| crates/mu-core/src/session.rs | da82d9fb694ebd589021820e8e462e0cf27f9df7 | sha256:8b75d5fbd92e1fdde56f44fff9ff4de01d5052576eab81cacc5f17b582e37cf1 |
| crates/mu-core/tests/empty_prompt.rs | e818f083745d909176209d33ec7598e265d88735 | sha256:31a308d8a9e1123d1e8314bf41599f389d83872961c72a4b5c1e0275a0b9440e |
| crates/mu-model/src/server.rs | e5fcaf9180d0a49b66ef25eba01a1b3e79ae568c | sha256:c91257233cc6ae0603f58bece5fde16758ea7f16003f887ff489d145830ef590 |
| crates/mu-proto/proto/mu/v1/portal.proto | 3f559cfa5e1ebb07ace867c79b4267d25f54c400 | sha256:d46a6a5b47b86ec93e6cd5f40edcbdeb7ad6393acfbd75eb9e3b5b08de8ab1c6 |
| crates/mu-server/src/backup.rs | b55b9143fe0d3fde54a35b00ed4c60dbf5785915 | sha256:b146a02d72f9bcf44e43cb85d1f1fcddf71d31a3b17b8569ada4322825d7eebd |
| crates/mu-server/src/service.rs | ed3c8c05204abd591afcd82d80d548dcb06e2735 | sha256:2e13180615dd4f9d6665f2e072bd7d7de7a7dcc37e2e38a007a6f7b627a10f66 |
| docs/src/content/docs/architecture/server-and-clients.mdx | d658a2b5e546f01bbe6fe1f77efeb7cf7bdf1d14 | sha256:971907582ff6c4aa10007107e502cd4b3501ea6bf87916123f8e9a03d5f26001 |
| docs/src/content/docs/contributing/stored-data.md | 1a547a3aa2b2f12414bf4f9f5feaa4459ed17102 | sha256:a9274ed572c5c928530d14377820f570e61ce3e2447d3f4c2fd08629257ccfee |
| docs/src/content/docs/decisions/journal-storage.md | 80fba35c1e518d338573f3c13992100ec1f44020 | sha256:bf949c615fb5ae91c18ea53ddef18426849c8961931fa266dbac78ce27722eb9 |
| docs/src/content/docs/decisions/telemetry.md | 3384eee8dd757459bd086a52cc67cccd86a3347e | sha256:fa61d6c4e96a44b7e66b3cdf0b9f7315f4cd33caa17377212f6558b6d0185198 |
| docs/src/content/docs/guides/doctor.md | 917e6f607a5e47ac5eccd71de42873efdf9bf033 | sha256:c8fdd151154b03eaed05b611c415e448d4abbccbaff9993771d789efa1cf1ec0 |
| docs/src/content/docs/guides/journal-backup.md | ffef7484b8243b8d2ce5c40d4dea328419a4b5fc | sha256:34aad84f3affcd5bc985b2b8a8b75cb52ba8f1f4ff2444126d74059dab6c5d76 |
| docs/src/content/docs/guides/telemetry.md | 8218c1d95887a17a4caafd0ce25e1e758c2a4816 | sha256:08d113ae7027c0e6958906540380efee82518220aa70e21bdeb1fe13a41cac1a |
| openspec/changes/empty-prompt/.openspec.yaml | 3ffdb0f8b171bf5f0889ddb563fa306ff96207de |  |
| openspec/changes/empty-prompt/clarify.md | 6e78d7f3d1a614f1d4b4b19bc44f01868e4697b6 |  |
| openspec/changes/empty-prompt/design.md | 52e7eea36343ba51e652d2d19a7c8b9904d07f84 |  |
| openspec/changes/empty-prompt/explore.md | 00783c5ff0b7c77c651ac2c0808cc8f1d19ebf19 |  |
| openspec/changes/empty-prompt/proposal.md | c0dd8013ca740e497cda411170954c7e32800943 |  |
| openspec/changes/empty-prompt/specs/data-migration/spec.md | a5e38e0c6572559d4190d78c4c354579f4f6436a |  |
| openspec/changes/empty-prompt/specs/event-journal/spec.md | 7675d1dcc949008316fc186e405e9f718cff680e |  |
| openspec/changes/empty-prompt/specs/installation-doctor/spec.md | 17ef92e0598ee3de12d0b0a71d2a47ec8e3aeca6 |  |
| openspec/changes/empty-prompt/specs/journal-backup/spec.md | 0becf7f45fe3c1765751c578e8b4a86bdb299ad4 |  |
| openspec/changes/empty-prompt/specs/journal-migration/spec.md | 119f4ce0843c8baa124bc932c50ab4e6486bde0f |  |
| openspec/changes/empty-prompt/specs/telemetry/spec.md | 4c24fe188986a664867ba20a5d44d1024ea949f0 |  |
| openspec/changes/empty-prompt/specs/terminal-client/spec.md | 03fbebc85875c9f6caa86173148a7fc7a8e35db9 |  |
| openspec/changes/empty-prompt/tasks.md | sha256:dffec237f8bfe67dba7dd50e1d0c6a99d7f4867a9b641d902e5f5edd8fded9dc |  |
| openspec/review.json | absent |  |
| openspec/specs/journal-migration/spec.md | 9e9eb3fbd24556c60854b76b343ac6fcf69f5e8a | sha256:8e5ac72ffb85a3e20ba476551eb3409e9b6a0f174baa71ce135d9fa22e08cba8 |

## Plan review (2026-12-21)

Verdict approve at head 9d78e2408e90386e009d82a1c05bd3a815b24713.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
