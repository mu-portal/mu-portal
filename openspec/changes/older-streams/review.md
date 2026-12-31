---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-31T20:42:57+00:00
head: 4fe7842192ad91a72056ce7b2b6d1a29e02b0548
round: 3
next_id: 51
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
| R-23 | verify | blocker | in-change | ver-12.1: During the catch-up of a change of the streams, a release of the left button runs a click. The gate lets each release through in arrange mode, and each release after a press on a title row, because `Edits::drag` also holds a press that moved nothing. So a press on a tab name before the change and its release during the load brings that tab to the front. In arrange mode, the release runs the entry of the last row or the touch point of the press.; ver-12.2: During a catch-up, the release of the left button does not end a drag that still runs if a quit waits for its answer or if a modal is open. Both gates return before `release_left`. After Ctrl+C, the release and Esc, the edit of the drag stays open in the core, the screen keeps the moved border, and the client never saves it for that drag. | crates/mu-tui/src/update.rs:1079 — "&& (model.arranges() \|\| model.edits.drag().is_some());" | ver-12.1: While a load runs, let a release only end a drag that moved: save a moved border, or end the drag of arrange mode, and forget a press that moved nothing with no click. Add a test with a press on a title name, a change of the streams, and the release before the last event.; ver-12.2: Handle the release that ends a drag before the gates of the question and of the modal while a load runs. Add a test with a moved border, a change of the streams, Ctrl+C, the release and Esc, which expects the save. |  |  | unmet-requirement |
| R-24 | verify | blocker | in-change | The scenario `A bad name in older lines` does not hold. The reload that adds the rule `chan` also records the echo `settings changed, applied`, so the last event of the journal has the number 7 and not 6. The live spec `world-sessions` requires that echo for each changed rule, so the two specs contradict each other after the archive. The test asserts the echo as the one new event, and not the THEN of the scenario. | specs/line-rules/spec.md > Scenario: A bad name in older lines — "**THEN** the last event of the journal still has the number 6" | Correct the THEN of the scenario in specs/line-rules/spec.md: the one event after event 6 is the echo `settings changed, applied`, and the journal holds no script error. Keep the code and the test, because the echo is a requirement of world-sessions. |  |  | unmet-requirement |
| R-45 | verify | blocker | in-change | the requirement 'A change of the streams is no loss' is PARTIAL: The code does what the requirement states. The scenario 'A rule changes while a client reads' also says that the sum mu.client.stream.losses stays 0, and no test reads that sum after a change of the streams. The test counts only the Lost items, so it passes if the client counts a loss and gives no item. A test that asserts the sum gives MET. | review > requirement — "A change of the streams is no loss" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-46 | verify | blocker | in-change | the requirement 'A change of the streams fills the panes again' is PARTIAL: The code does what the sentence states, and I found no input with a wrong result. Two scenarios lack an assertion of their THEN. No test checks that the scrolled pane shows its newest lines after the load (ver-1). No test checks that an editor keeps its text over a change of the streams (ver-2). | review > requirement — "A change of the streams fills the panes again" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-47 | verify | blocker | in-change | the requirement 'A change of the streams keeps what was read' is PARTIAL: The code holds for the whole sentence and for each scenario. The gap is a test for the scenario `An unread line that the change does not touch`. Its THEN (`no position for the stream pages`) rests on the condition `if route.streams != event.streams` at crates/mu-core/src/judge.rs:134, which keeps the unchanged line 40 away from the presence. No test fails without that condition: with it gone, line 40 (`pages`, `main`, read through `main`) raises `pages` to 40, and the unread line 30 counts as read. The unit test at crates/mu-server/src/presence/tests.rs:768 calls `on_moved` with line 45 alone, so it cannot see this. The tests of judge.rs assert the stored streams and never the list of the moved lines, and the tests of older_streams.rs that read a position have one line whose streams change. Fix: add a test that runs a pass over a journal with the lines 30, 40 and 45 of the scenario. It can assert in crates/mu-core/src/judge.rs that `Pass.lines` holds line 45 alone, or on the binary that `beeps` has the position of line 45 and `pages` has none. | review > requirement — "A change of the streams keeps what was read" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-48 | verify | blocker | in-change | the requirement 'An older line records no script error' is PARTIAL: The pass itself records no event and writes one warning with no text of a line. But the scenario `A bad name in older lines` says `the last event of the journal still has the number 6`. Its own input, a reload that adds the rule `chan`, records the echo `settings changed, applied` as event 7. The spec world-sessions requires that echo, so the THEN of the scenario is wrong, and the test asserts the echo. | review > requirement — "An older line records no script error" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-49 | verify | blocker | in-change | the requirement 'The client takes back the texts that wait when the stream ends' is PARTIAL: The code does all that the requirement states. The only test of the scenario "The streams change while a line waits" is weaker than its THEN: it counts one send and does not compare the text with `two`, and its check of the returned texts cannot fail, see ver-3. | review > requirement — "The client takes back the texts that wait when the stream ends" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-50 | verify | blocker | in-change | the requirement 'A catch-up takes only a quit and its answer' is PARTIAL: The code breaks the sentence "Each paste and each mouse event SHALL run nothing, but a release of the left button SHALL end a drag that still runs." Input 1: a press on a tab name of a title row, a change of the streams, and the release before the last event. The release brings the tab to the front, see ver-1. Input 2: a moved border, a change of the streams, Ctrl+C, the release and Esc. The release does not end the drag, and the client saves nothing, see ver-2. Each scenario has a test that passed. | review > requirement — "A catch-up takes only a quit and its answer" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-25 | verify | should-fix | in-change | The scenario says that the sum mu.client.stream.losses stays 0 after a change of the streams, but its test counts only the Lost items. No test reads the sum after such a change. If the StreamsChanged arm of Resume::message calls stream_lost("ended") and gives no item, each test still passes and the metric is wrong. | crates/mu-cli/tests/resume.rs:446 — "assert_eq!(losses.count(), 0);" | Add a test to crates/mu-cli/tests/client_library.rs that runs a client in Memory::run, changes a stream rule with a reload, reads to the second Reset, and asserts that memory.sum gives None for mu.client.stream.losses with the end `ended` and with the end `failed`. |  |  | false-test |
| R-26 | verify | should-fix | in-change | The one test of the scenario "The streams change while a line waits" checks neither value that the scenario names. It counts the sends and does not compare the text `two`. Its check of the editor cannot fail: `take_returned` gives only the texts of the worlds in its argument, and the argument is empty. | crates/mu-model/tests/load.rs:262 — "assert_eq!(rig.take_returned(&[]), []);" | Call `rig.take_returned(&[(ARIA, "")])` and expect no text, and compare `sends` with the one pair of `alpha/aria` and `two`. |  |  | false-test |
| R-27 | verify | should-fix | in-change | ver-12.4: The test of a change of the streams while a pane is scrolled back compares two counts of rows. `pane_rows` always gives 18 rows, so this check cannot fail. Only the check of the anchor is left, and a pane with no line passes it. No assertion says that the pane shows its newest lines.; ver-2.1: The test of a scrolled pane never checks which lines the pane shows after the load. It compares the count of the rows, and `pane_rows` always gives 18 rows, so that assertion cannot fail. The other assertion checks only that the scroll anchor is gone. A pane that is blank or shows the old rows passes. The test in mu-model checks only the number of the first line. | crates/mu-tui/tests/app.rs:1008 — "assert_eq!(pane_rows(&mut app).len(), newest.len());" | ver-12.4: Compare the last row of the pane with `line 40`, and the first row with `line 23`.; ver-2.1: In `a_change_of_the_streams_while_scrolled_back`, compare the rows with the texts of the replay: the 18 rows are `line 23` to `line 40`. Drop the comparison of the two lengths. |  |  | false-test |
| R-28 | verify | should-fix | in-change | No test has a text in an editor while the streams change, so nothing asserts that the editor still holds `say hi`. The test of the scenario runs in mu-model, whose rig has no editor. The one test that checks a kept draft, `a_reset_in_the_middle_of_a_session`, uses a Reset with the cause `Journal`. | crates/mu-model/tests/load.rs:194 — "fn a_line_moves_to_another_pane() {" | Add a test in crates/mu-tui/tests/app.rs that types `say hi`, runs `streams_changed_to`, and asserts that `app.input()` is `say hi`. The test `a_change_of_the_streams_while_scrolled_back` can also take these two lines. |  | severity? suggestion 0.68 | false-test |
| R-29 | verify | should-fix | in-change | The test no_line_for_a_current_file looks only for `format 4` and for the copy `.format-4`. If the server moved a current file by mistake, its line would say `from format 5 to format 5` and its copy would be `.format-5`, so the test would still pass. | crates/mu-cli/tests/journal_migration.rs:858 — ".filter(\|line\| line.contains("format 4"))" | Also assert that no line of stderr contains `moved from format`, and that no file `j.db.format-5` exists. |  |  | false-test |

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

## Judge

judge: 14 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A change of the streams is no loss | PARTIAL | crates/mu-client/src/events.rs:366 — "self.cursor.start_again();"; crates/mu-server/src/service.rs:385 — "version = &mut other_version => return Some((Ok(streams_changed(version)), None)),"; crates/mu-cli/tests/resume.rs:446 — "assert_eq!(losses.count(), 0);"; crates/mu-client/src/events.rs:737 — "(None, false, false, 1)" | The code does what the requirement states. The scenario 'A rule changes while a client reads' also says that the sum mu.client.stream.losses stays 0, and no test reads that sum after a change of the streams. The test counts only the Lost items, so it passes if the client counts a loss and gives no item. A test that asserts the sum gives MET. | 3 |
| The event stream starts from a position | MET | crates/mu-client/src/events.rs:476 — "if same_events && same_streams && !self.starts_again {"; crates/mu-client/src/events.rs:453 — "let next = self.last.checked_add(1).filter(\|_\| !self.starts_again);"; crates/mu-cli/tests/resume.rs:293 — "assert_eq!((first, seq), (ClientEvent::Resumed { last_seq: 5 }, 4));"; crates/mu-cli/tests/resume.rs:305 — "assert_eq!((resets_to(&first, &journal), seq), (true, 1), "{first:?}");"; crates/mu-cli/tests/resume.rs:424 — "assert_eq!((changes, seq), (true, 1), "{first:?}");" |  | 3 |
| A change of the streams fills the panes again | PARTIAL | crates/mu-model/src/server.rs:174 — "fn fill_again(&mut self, first: u64, last: u64) {"; crates/mu-model/src/state/lines.rs:280 — ".filter(\|(_, record)\| matches!(record.kind, LineKind::Notice(_)))"; crates/mu-tui/src/model/panes.rs:47 — "if oldest > state.first().0 && oldest >= state.end().0 {"; crates/mu-model/tests/load.rs:203 — "(vec!["Bob waves.".to_owned()], vec![BEEP.to_owned()])"; crates/mu-model/tests/load.rs:224 — "assert_eq!(held(&rig, "main"), [held_before[1].as_str(), "Bob waves."]);"; crates/mu-tui/tests/app.rs:1009 — "assert!(app.pane(app.focused_pane()).unwrap().anchor().is_none());" | The code does what the sentence states, and I found no input with a wrong result. Two scenarios lack an assertion of their THEN. No test checks that the scrolled pane shows its newest lines after the load (ver-1). No test checks that an editor keeps its text over a change of the streams (ver-2). | 3 |
| The load of a journal gives one change for its lines | MET | crates/mu-model/src/server.rs:163 — "self.outbox.gather_panes();"; crates/mu-model/src/server.rs:232 — "self.loads += 1;"; crates/mu-model/tests/load.rs:28 — "(vec![parts(&[StatePart::Load])], vec![parts(&end)])"; crates/mu-model/tests/load.rs:251 — "assert_eq!((after.load, after.loads), (None, before));" |  | 3 |
| An edit of the layout has one owner | MET | crates/mu-model/src/server.rs:235 — "ResetCause::Streams => None,"; crates/mu-model/src/state.rs:745 — "pub(crate) fn drop_edit(&mut self) -> Option<EditKind> {"; crates/mu-model/tests/load.rs:252 — "assert_eq!((after.edit.map(\|edit\| edit.id), after.status), (edit, None));"; crates/mu-model/tests/layout_edit.rs:86 — "assert_dropped(&rig, &other, BRYN, "the current world changed");" |  | 3 |
| mu migrate lists and writes nothing | MET | crates/mu-cli/src/migrate_verb.rs:346 — ""{}: journal format {} to format {}","; crates/mu-cli/src/migrate_verb.rs:361 — "run.line("nothing written: run mu migrate --apply to write");"; crates/mu-cli/src/migrate_verb.rs:339 — "run.line("nothing to migrate");"; crates/mu-core/src/journal/file.rs:40 — "pub const FORMAT: i64 = 5;"; crates/mu-cli/tests/migrate.rs:60 — "&& line.contains("format 5")),"; crates/mu-cli/tests/migrate.rs:68 — "assert_eq!(fs::read(&path).unwrap(), before);"; crates/mu-cli/tests/migrate.rs:79 — "output.status.success() && stdout(&output).contains("nothing to migrate")," |  | 3 |
| mu migrate --apply runs each pending migration | MET | crates/mu-cli/src/migrate_verb.rs:394 — "match journal_migrate::run(path, &lock) {"; crates/mu-cli/src/migrate_verb.rs:368 — "migrate_config(target, looked, &dir, &snapshot, run)?;"; crates/mu-core/src/journal/migrate.rs:148 — "M::up_with_hook(FORMAT_5, take_streams_out),"; crates/mu-core/src/journal/migrate.rs:340 — "file::check_chain(&old, path, from)?;"; crates/mu-cli/tests/migrate.rs:94 — "assert_eq!(format_of(&path), 5);"; crates/mu-cli/tests/migrate.rs:109 — "assert_eq!((hello.first_seq, hello.last_seq), (1, 5));"; crates/mu-cli/tests/migrate.rs:124 — "let parts = ["format 3", "format 5", "3 prompts with no visible text"];"; crates/mu-cli/tests/migrate.rs:148 — "&& text.contains("event 3"),"; crates/mu-cli/tests/migrate.rs:368 — "&& after.contains("worlds = [\\"*\\"]")" |  | 3 |
| A change of the streams keeps what was read | PARTIAL | crates/mu-server/src/presence.rs:684 — "if seq.0 <= read_up_to(old.names(), position) {"; crates/mu-server/src/presence.rs:692 — "is_changed \|= self.raise(owner, world, stream, Position { seq, revision });"; crates/mu-core/src/judge.rs:134 — "if route.streams != event.streams {"; crates/mu-core/src/judge.rs:183 — "observer.on_moved(id, &moved);"; crates/mu-server/src/presence/tests.rs:751 — "assert_eq!(after, expected(&[("main", 50), ("pages", 40)]));"; crates/mu-server/src/presence/tests.rs:769 — "// Line 40 is in `pages` too, but only line 45 changes."; crates/mu-cli/tests/older_streams.rs:284 — "(rig.streams(BEEP).await, position_in(&rig, "pages").await)," | The code holds for the whole sentence and for each scenario. The gap is a test for the scenario `An unread line that the change does not touch`. Its THEN (`no position for the stream pages`) rests on the condition `if route.streams != event.streams` at crates/mu-core/src/judge.rs:134, which keeps the unchanged line 40 away from the presence. No test fails without that condition: with it gone, line 40 (`pages`, `main`, read through `main`) raises `pages` to 40, and the unread line 30 counts as read. The unit test at crates/mu-server/src/presence/tests.rs:768 calls `on_moved` with line 45 alone, so it cannot see this. The tests of judge.rs assert the stored streams and never the list of the moved lines, and the tests of older_streams.rs that read a position have one line whose streams change. Fix: add a test that runs a pass over a journal with the lines 30, 40 and 45 of the scenario. It can assert in crates/mu-core/src/judge.rs that `Pass.lines` holds line 45 alone, or on the binary that `beeps` has the position of line 45 and `pages` has none. | 3 |
| An event holds metadata | MET | crates/mu-core/src/metadata.rs:66 — "return Err(MetadataError::Repeated(known.key().clone()));"; crates/mu-core/src/metadata.rs:71 — "if size > BYTES_MAX {"; crates/mu-core/src/metadata.rs:145 — "key.len() <= KEY_MAX && key.split('.').all(is_part)"; crates/mu-cli/tests/journal.rs:984 — "assert_eq!(row["metadata"], rusqlite::types::Value::Null);"; crates/mu-cli/tests/journal_backup.rs:928 — "fails_with(&restore(&server, &more).await, "line 2");"; crates/mu-cli/tests/journal_backup.rs:941 — "fails_with(&restore(&server, &file).await, "line 2");" |  | 3 |
| An unknown key of the metadata stays | MET | crates/mu-server/src/backup.rs:121 — "let metadata = Metadata::new(pairs).map_err(\|error\| error.to_string())?;"; crates/mu-core/src/journal/file.rs:333 — "Chain::V3 => hasher.update(event.metadata.hashed()),"; crates/mu-cli/tests/journal_backup.rs:956 — "assert_eq!(new["metadata"], serde_json::json!({ "mu.later": "x" }));"; crates/mu-cli/tests/journal_backup.rs:957 — "assert_eq!(new["hash"], old["hash"]);" |  | 3 |
| The first message names the version of the streams | MET | crates/mu-server/src/service.rs:279 — "streams_version: streams_version.to_string(),"; crates/mu-core/src/journal/file.rs:1719 — "let version = holds_line.then(Ulid::generate);"; crates/mu-cli/tests/older_streams.rs:334 — "assert_ne!(new, hello.streams_version);"; crates/mu-cli/tests/older_streams.rs:345 — "assert_eq!(version(&rig.server).await, hello.streams_version);"; crates/mu-cli/tests/older_streams.rs:357 — "assert_eq!(version(&rig.server).await, before);"; crates/mu-cli/tests/older_streams.rs:428 — "assert_ne!(version(&rig.server).await, before);" |  | 3 |
| Another version of the streams resets the client | MET | crates/mu-client/src/events.rs:476 — "if same_events && same_streams && !self.starts_again {"; crates/mu-client/src/events.rs:488 — "cause: if same_events && !same_streams {"; crates/mu-cli/tests/resume.rs:388 — "assert!(changes_streams(&again, &journal), "{again:?}");"; crates/mu-cli/tests/resume.rs:436 — "beeped.reads_again().await;"; crates/mu-client/src/events.rs:680 — "assert_eq!(cursor.hello(message(J1, V2, 9)), None);" |  | 3 |
| Each event carries its streams | MET | crates/mu-core/src/journal/file.rs:623 — "streams: metadata.streams(kept),"; crates/mu-core/src/journal/file.rs:1513 — "streams: event.metadata.streams(event.streams.clone()),"; crates/mu-cli/tests/journal.rs:594 — "(streams_of(&live), streams_of(&replayed)),"; crates/mu-cli/tests/journal.rs:303 — "seen.iter().all(\|event\| !event.streams.is_empty())," |  | 3 |
| A client resumes without a gap | MET | crates/mu-client/src/events.rs:453 — "let next = self.last.checked_add(1).filter(\|_\| !self.starts_again);"; crates/mu-client/src/events.rs:477 — "return Some(ClientEvent::Resumed { last_seq });"; crates/mu-cli/tests/resume.rs:153 — "assert_eq!(seqs, want, "each number once, in order, with no gap");"; crates/mu-cli/tests/resume.rs:185 — "assert_ne!(journal_of(&reset), journal_of(&first));"; crates/mu-server/src/service.rs:2561 — "assert_eq!(bounds(&stream.next().await.unwrap()), (4, 7));"; crates/mu-client/src/events.rs:653 — "assert_eq!(hello(&mut cursor, J3, 2), Some(reset(J3, 2)));" |  | 3 |
| Each event of the file is chained by a hash | MET | crates/mu-core/src/journal/file.rs:43 — "pub const GENESIS_TAG: &[u8] = b"mu-journal-v3";"; crates/mu-core/src/journal/file.rs:333 — "Chain::V3 => hasher.update(event.metadata.hashed()),"; crates/mu-cli/tests/journal.rs:944 — "assert_eq!(stored, computed, "event {count}");"; crates/mu-cli/tests/journal.rs:954 — "assert_eq!(checked_chain(&path), RECORDED);" |  | 3 |
| The journal file keeps each event across a restart | MET | crates/mu-core/src/journal/file.rs:1503 — "seq: inner.last.next(),"; crates/mu-cli/tests/journal.rs:775 — "assert_eq!(kept, before);"; crates/mu-cli/tests/journal.rs:779 — "assert_eq!(next.seq, last + 1);"; crates/mu-core/src/journal/file.rs:2370 — "assert_eq!(texts, ["a1"]);" |  | 3 |
| The check of a restart reads the journal file | MET | crates/mu-core/src/journal/file.rs:947 — "State::Missing \| State::Current \| State::Pending { .. } => Ok(()),"; crates/mu-core/src/journal/migrate.rs:220 — "from => State::Pending { from, to: FORMAT },"; crates/mu-cli/tests/journal.rs:1276 — "assert_eq!(fs::read_to_string(&path).unwrap(), "not a journal");"; crates/mu-cli/tests/journal.rs:1380 — "assert_eq!(fs::read(&path).unwrap(), before);"; crates/mu-cli/tests/journal.rs:1410 — "assert_eq!(fs::read(&path).unwrap(), before);"; crates/mu-cli/tests/journal.rs:1424 — "assert!(!mu.exists());" |  | 3 |
| Each world of the journal has an id | MET | crates/mu-core/src/journal/file.rs:1671 — ""INSERT INTO worlds (key, name) VALUES (?1, ?2)","; crates/mu-core/src/journal/file.rs:323 — "Chain::V2 \| Chain::V3 => hasher.update(key.to_bytes()),"; crates/mu-cli/tests/journal.rs:1085 — "assert_ne!(keys[0].0, keys[1].0);"; crates/mu-cli/tests/journal.rs:1050 — "assert_eq!((events, format), (0, 5));"; crates/mu-core/src/journal/contract.rs:399 — "assert_eq!(journal.worlds().unwrap(), [(id, alpha())].into());"; crates/mu-cli/tests/journal.rs:1316 — "assert_eq!(world_ids(&path), keys);" |  | 3 |
| The check of the journal reports its migration state | MET | crates/mu-core/src/journal/file.rs:40 — "pub const FORMAT: i64 = 5;"; crates/mu-core/src/journal/migrate.rs:215 — "FORMAT => State::Current,"; crates/mu-cli/src/doctor_verb.rs:217 — "return vec![Finding::ok(CHECK, "a journal in memory".to_owned())];"; crates/mu-cli/src/doctor_verb.rs:228 — "format!("{shown}: format {from}, this build writes the format {to}: {MIGRATE}"),"; crates/mu-cli/src/doctor_verb.rs:241 — "format!("{shown}: not a journal file of mu; no command fixes it"),"; crates/mu-cli/tests/doctor.rs:221 — "&["problem", show(&journal), "format 2", "mu migrate --apply"],"; crates/mu-cli/tests/doctor.rs:242 — "&["problem", show(&journal), "format 6"],"; crates/mu-cli/tests/doctor.rs:257 — "holds(&line_of(&output, "journal"), &["problem", show(&journal)]);"; crates/mu-cli/tests/doctor.rs:271 — "holds(&line_of(&output, "journal"), &["ok", "format 5"]);"; crates/mu-cli/tests/doctor.rs:278 — "holds(&line_of(&output, "journal"), &["ok", "memory"]);"; crates/mu-cli/tests/doctor.rs:290 — "holds(&line_of(&output, "journal"), &["ok", "memory"]);" |  | 3 |
| mu doctor --fix runs each fix that it can | MET | crates/mu-cli/src/doctor_verb.rs:142 — "let foreign = fixes.contains(&Fix::SocketMode) && fix_socket_mode(&target, &mut out);"; crates/mu-cli/src/doctor_verb.rs:152 — "pending(&target, &looked, true, &mut run)"; crates/mu-cli/src/doctor_verb.rs:160 — "findings = checks(&target, &looked, STEPS);"; crates/mu-cli/src/doctor_verb.rs:171 — "Ok(ExitCode::from(1))"; crates/mu-core/src/journal/migrate.rs:148 — "M::up_with_hook(FORMAT_5, take_streams_out),"; crates/mu-cli/tests/doctor.rs:508 — "assert_eq!(user_version, 5);"; crates/mu-cli/tests/doctor.rs:509 — "assert!(path.join("j.db.format-1").exists());"; crates/mu-cli/tests/doctor.rs:519 — "assert_eq!(mode(&run), 0o700);"; crates/mu-cli/tests/doctor.rs:534 — "exits(&output, 1);"; crates/mu-cli/tests/doctor.rs:535 — "assert_eq!(fs::read_to_string(&journal).unwrap(), "keep");" |  | 3 |
| A restore reads a version 1 backup | MET | crates/mu-server/src/backup.rs:88 — "0 \| 1 => Ok(Chain::V1),"; crates/mu-core/src/journal/migrate.rs:726 — "Chain::V1 => known.unwrap_or_else(Ulid::generate),"; crates/mu-cli/tests/journal_backup.rs:700 — "assert_eq!(hello(&server).await.last_seq, 5);"; crates/mu-cli/tests/journal_backup.rs:714 — "assert_eq!(values[0]["version"].as_u64(), Some(3));"; crates/mu-cli/tests/journal_backup.rs:743 — "fails_with(&output, "line 4");" |  | 3 |
| A restore reads a version 2 backup | MET | crates/mu-server/src/backup.rs:89 — "2 => Ok(Chain::V2),"; crates/mu-core/src/journal/file.rs:2002 — "metadata: Metadata::of_old_streams(&event.streams),"; crates/mu-cli/tests/journal_backup.rs:796 — "line("Bob  1:02  3m", "__player_names")"; crates/mu-cli/tests/journal_backup.rs:823 — "fails_with(&output, "line 4");" |  | 3 |
| The header of a backup names the journal | MET | crates/mu-server/src/backup.rs:26 — "const VERSION: u32 = 3;"; crates/mu-cli/src/backup_format.rs:109 — "anchor_hash: hex::encode(&header.anchor_hash),"; crates/mu-cli/tests/journal_backup.rs:293 — "assert_eq!(header["last_hash"], lines(&file)[5]["hash"]);"; crates/mu-core/src/journal/file.rs:3197 — "assert_eq!((head.last_seq, head.last_hash), (Seq(0), head.anchor_hash));" |  | 3 |
| An event line holds each field of the event | MET | crates/mu-cli/src/backup_format.rs:162 — "metadata: (version >= METADATA).then_some(metadata),"; crates/mu-server/src/backup.rs:49 — ".and_then(\|id\| worlds.get(&id))"; crates/mu-cli/src/backup_format.rs:341 — "assert_eq!(value["time_ns"], "1765000000123456789");"; crates/mu-server/src/backup.rs:459 — "assert_eq!(worlds, ["alpha/aria"; 4]);"; crates/mu-cli/tests/journal_backup.rs:1338 — "(&serde_json::json!("beta/bryn"), &events[0]["world_key"])"; crates/mu-cli/tests/journal_backup.rs:910 — "serde_json::json!({ "mu.reply": "player_names" })" |  | 3 |
| The repository defines the lines of a backup with a JSON Schema | MET | crates/mu-cli/schemas/journal-backup-v3.schema.json:41 — ""version": { "const": 3 },"; crates/mu-cli/tests/journal_backup.rs:316 — "assert_eq!(errors, Vec::<String>::new());"; crates/mu-cli/src/backup_format.rs:511 — "assert!(schema.is_valid(&value), "{line}");" |  | 3 |
| A restored journal has the identity of its backup | MET | crates/mu-core/src/journal/file.rs:1889 — "make_new(&new, head.journal_id, head.created_ms)"; crates/mu-core/src/journal/migrate.rs:755 — "self.new = link_in(self.to, &self.new, event, key, origin);"; crates/mu-core/src/journal/file.rs:3224 — "assert_eq!(event.seq, Seq(6));"; crates/mu-core/src/journal/file.rs:3212 — "assert_eq!(backup_of(&path), (head, stored));"; crates/mu-cli/tests/journal_backup.rs:431 — "assert_eq!((new["seq"].as_u64(), &new["world_key"]), (Some(6), &key));" |  | 3 |
| A restore refuses a backup that fails its check | MET | crates/mu-cli/src/backup_format.rs:249 — "if held != needed {"; crates/mu-core/src/journal/migrate.rs:732 — "if old != *stored {"; crates/mu-core/src/journal/file.rs:2028 — "if self.rekey.old_hash() != self.head.last_hash {"; crates/mu-cli/tests/journal_backup.rs:1038 — "fails_with(&output, "line 4");"; crates/mu-cli/tests/journal_backup.rs:1058 — "fails_with(&output, "names the worlds alpha/aria and beta/bryn");"; crates/mu-cli/tests/journal_backup.rs:1067 — "fails_with(&output, "the backup ends before event 5");"; crates/mu-cli/tests/journal_backup.rs:1075 — "stderr(&output).contains("version is 4"),"; crates/mu-cli/tests/journal_backup.rs:1092 — "fails_with(&output, "line 3");" |  | 3 |
| The move to the format 5 takes the streams out | MET | crates/mu-core/src/journal/migrate.rs:470 — "let moved = copy_rows(tx, (Chain::V2, Chain::V3), "events_5", \|event, _\| {"; crates/mu-core/src/metadata.rs:89 — "if *streams == Streams::player_names() {"; crates/mu-server/src/serve.rs:166 — "portal.settle_streams().await;"; crates/mu-cli/tests/journal_migration.rs:369 — "line("Bob pages: hi", "new"),"; crates/mu-cli/tests/journal_migration.rs:383 — "assert_eq!(metadata, [(3, r#"{"mu.reply":"player_names"}"#.to_owned())]);" |  | 3 |
| A journal file of a later format stops the start | MET | crates/mu-core/src/journal/file.rs:140 — "#[error("{} has the journal format {found}, and this build reads format {FORMAT}", path.display())]"; crates/mu-core/src/journal/file.rs:1252 — "if format == wanted {"; crates/mu-cli/tests/journal_migration.rs:879 — "&& text.contains("format 6")"; crates/mu-cli/tests/journal_migration.rs:231 — "assert_eq!(fs::read(path).unwrap(), before, "{text}");" |  | 3 |
| The server moves an older journal file to the current format | MET | crates/mu-core/src/journal/file.rs:40 — "pub const FORMAT: i64 = 5;"; crates/mu-core/src/journal/file.rs:911 — "migrate::run(path, &lock)?;"; crates/mu-core/src/journal/migrate.rs:148 — "M::up_with_hook(FORMAT_5, take_streams_out),"; crates/mu-cli/tests/journal_migration.rs:339 — "held_by(&server, &old).await;"; crates/mu-cli/tests/journal_migration.rs:473 — "assert_eq!((sixth.seq, sixth.world.as_str()), (6, WORLD));" |  | 3 |
| A migration keeps a copy of the old file | MET | crates/mu-core/src/journal/migrate.rs:394 — "format_copy::sync_and_rename(&to, part, copy)"; crates/mu-core/src/journal/migrate.rs:397 — "fs::rename(new, path).map_err(io(path))?;"; crates/mu-cli/tests/journal_migration.rs:530 — "assert_eq!(computed, row.hash, "event {}", row.seq);"; crates/mu-cli/tests/journal_migration.rs:576 — "assert_eq!(fs::read(&copy).unwrap(), before);" |  | 3 |
| The server reports a migration | MET | crates/mu-core/src/journal/migrate.rs:294 — ""the journal {} moved from format {from} to format {to},{removed} and the copy of the old file is {}""; crates/mu-core/src/journal/migrate.rs:263 — "let State::Pending { from, to } = state(path)? else {"; crates/mu-cli/tests/journal_migration.rs:775 — "assert_eq!(lines.len(), 1, "{lines:?}");"; crates/mu-core/src/journal/migrate.rs:1069 — "assert_eq!(state(&current).unwrap(), State::Current);" |  | 3 |
| The move of a file before the format 4 removes each prompt with no visible text | MET | crates/mu-core/src/journal/migrate.rs:147 — "M::up_with_hook(FORMAT_4, removal),"; crates/mu-core/src/journal/migrate.rs:617 — "if gone(&event) {"; crates/mu-core/src/journal/migrate.rs:638 — "fill_index(conn, chain)"; crates/mu-cli/tests/journal_migration.rs:398 — "held_by(&server, &kept).await;"; crates/mu-cli/tests/journal_migration.rs:450 — "assert_eq!(found, [(2, "Welcome, bryn.")]);"; crates/mu-core/src/journal/migrate.rs:1452 — "assert_eq!(numbers, [(4, 4, "a1"), (5, 6, "a2")]);" |  | 3 |
| A move that removes a prompt gives the journal a new id | MET | crates/mu-core/src/journal/migrate.rs:629 — "set.execute(params!["journal_id", id.to_string()])?;"; crates/mu-cli/tests/journal_migration.rs:460 — "assert_ne!(new, id);"; crates/mu-cli/tests/journal_migration.rs:464 — "assert_eq!((origin.to_string(), second.origin_seq), (id, 3));" |  | 3 |
| A move that loses another event fails | MET | crates/mu-core/src/journal/migrate.rs:380 — "let dropped_prompts = file::compare(&before, &after, new)?;"; crates/mu-core/src/journal/file.rs:1441 — "} else if after.kept != before.kept {"; crates/mu-core/src/journal/migrate.rs:1297 — "assert!(matches!(error, OpenError::Migrated { .. }), "{error}");"; crates/mu-core/src/journal/migrate.rs:1330 — "assert_ne!(digest_after(sql), old.digest, "{sql}");"; crates/mu-core/src/journal/migrate.rs:1398 — "assert_eq!(fs::read(&path).unwrap(), before);" |  | 3 |
| A move names the count of the removed prompts | MET | crates/mu-core/src/journal/migrate.rs:291 — "format!(" the move removed {},", empty_prompts(dropped_prompts))"; crates/mu-cli/src/migrate_verb.rs:399 — "let prompts = journal_migrate::empty_prompts(done.dropped_prompts);"; crates/mu-cli/tests/journal_migration.rs:829 — "assert_eq!(moved.count(), 1, "{lines:?}");"; crates/mu-cli/tests/migrate.rs:128 — "assert_eq!(moved.count(), 1, "{out}");"; crates/mu-core/src/journal/migrate.rs:1475 — "assert_eq!(empty_prompts(1), "1 prompt with no visible text");" |  | 3 |
| The rules in use decide the streams of each line | MET | crates/mu-core/src/judge.rs:190 — "journal.set_streams(&world, &change)?;"; crates/mu-core/src/portal.rs:431 — "failed.extend(self.clear_streams().await);"; crates/mu-server/src/store.rs:1714 — "reloaded.failures.extend(settled(&portal).await);"; crates/mu-server/src/serve.rs:166 — "portal.settle_streams().await;"; crates/mu-cli/tests/older_streams.rs:219 — "assert_eq!(rig.streams(BEEP).await, "pages,main");"; crates/mu-cli/tests/older_streams.rs:593 — "assert_eq!(streams(&server, BEEP).await, "pages");"; crates/mu-cli/tests/search.rs:1076 — "(vec!["Bob waves.", "Bob beeps you."], vec!["Bob waves."])" |  | 3 |
| A change of the rules judges each line again | MET | crates/mu-core/src/session.rs:1183 — "self.judge_older().await;"; crates/mu-core/src/session.rs:1275 — "self.judge = judge;"; crates/mu-core/src/judge.rs:147 — "pass.judge.turn_on();"; crates/mu-cli/tests/older_streams.rs:540 — "assert_eq!(capture_over(&before, &after).await, ["who", "who"]);"; crates/mu-cli/tests/older_streams.rs:545 — "assert_eq!(capture_over(WHO, "").await, ["main", "main"]);" |  | 3 |
| A change that moves no line keeps each capture | MET | crates/mu-core/src/judge.rs:86 — "self.state.follow(&self.rules, &next.rules);"; crates/mu-core/src/rules.rs:744 — ".filter_map(\|(old, new)\| Some((new.name.clone(), captures.remove(&old.name)?)))"; crates/mu-core/src/rules.rs:746 — "self.turn_on();"; crates/mu-cli/tests/older_streams.rs:551 — "assert_eq!(capture_over(WHO, &after).await, ["who", "who"]);"; crates/mu-cli/tests/older_streams.rs:557 — "assert_eq!(capture_over(WHO, &after).await, ["who", "who"]);" |  | 3 |
| A read inside a capture gives the same streams | MET | crates/mu-core/src/journal/file.rs:67 — ""events e JOIN worlds w ON w.key = e.world_key LEFT JOIN line_streams s ON s.seq = e.seq";"; crates/mu-cli/tests/older_streams.rs:605 — "("Bob  5m", &["who".to_owned()][..])"; crates/mu-core/src/journal/contract.rs:1643 — "assert_eq!(streams_of_each_read(&*journal), expected);" |  | 3 |
| An older line records no script error | PARTIAL | crates/mu-core/src/judge.rs:200 — "tracing::warn!("; crates/mu-core/src/session.rs:1188 — ".record(EventKind::Echo, Origin::System, SETTINGS_APPLIED, 0)"; crates/mu-cli/tests/older_streams.rs:635 — "assert_eq!(new, [EventKind::EVENT_KIND_ECHO]);"; crates/mu-cli/tests/older_streams.rs:639 — "assert_eq!(warnings.len(), 1, "{warnings:?}");" | The pass itself records no event and writes one warning with no text of a line. But the scenario `A bad name in older lines` says `the last event of the journal still has the number 6`. Its own input, a reload that adds the rule `chan`, records the echo `settings changed, applied` as event 7. The spec world-sessions requires that echo, so the THEN of the scenario is wrong, and the test asserts the echo. | 3 |
| A slow rule is off for the rest of the older lines | MET | crates/mu-config/src/pattern.rs:261 — "if timed.took > SLOW_CALL {"; crates/mu-core/src/rules.rs:672 — "if ended \|\| full \|\| self.matches.is_off(&rule.name) {"; crates/mu-core/src/judge.rs:147 — "pass.judge.turn_on();"; crates/mu-core/src/judge.rs:334 — "assert_eq!(streams(&journal), ["slow", "slow", "main"]);"; crates/mu-core/src/judge.rs:339 — "assert_eq!(next.streams.to_string(), "slow");"; crates/mu-core/src/judge.rs:352 — "assert_eq!(streams(&journal)[4], "main");" |  | 3 |
| Only mu writes an internal stream | MET | crates/mu-core/src/rules.rs:142 — "game_stream(text).map(Template::Fixed).map_err(\|reason\| {"; crates/mu-core/src/metadata.rs:102 — "Some(PLAYER_NAMES) => Streams::player_names(),"; crates/mu-config/src/stream.rs:277 — "return self.text == name.as_str();"; crates/mu-cli/tests/world_config.rs:4082 — "fails_naming(&output, &["games/alpha.toml", "chan", "__player_names"]);"; crates/mu-core/tests/scripts.rs:635 — "(streams(&["main"]), 1)"; crates/mu-core/src/journal/file.rs:2292 — "assert_eq!(journal.read(Seq(1), 10).unwrap().events, [written]);"; crates/mu-tui/tests/app.rs:9331 — "assert!(!holds(&all, "Ann"), "{all:?}");" |  | 3 |
| Each rule that matches applies | MET | crates/mu-core/src/rules.rs:630 — "for rule in rules.compiled() {"; crates/mu-core/src/rules.rs:713 — "if streams.contains(&name) {"; crates/mu-core/src/rules.rs:644 — "streams: Streams::new(streams).unwrap_or_else(\|_\| Streams::main()),"; crates/mu-cli/tests/world_config.rs:2685 — ""public,chat\\t[Public] hi\\nchat\\t[Help] yo\\n""; crates/mu-cli/tests/world_config.rs:2747 — "assert_eq!(match_lines(&config, &["hi"]), "chat,main,bob\\thi\\n");" |  | 3 |
| The reply of a hidden command goes to an internal stream | MET | crates/mu-core/src/session.rs:2264 — "self.record_line(&line, Metadata::player_names(), Streams::main())"; crates/mu-core/src/metadata.rs:102 — "Some(PLAYER_NAMES) => Streams::player_names(),"; crates/mu-core/src/rules.rs:541 — "EventKind::Line if event.source == Source::Game && !event.metadata.is_reply() => {"; crates/mu-core/src/journal/file.rs:623 — "streams: metadata.streams(kept),"; crates/mu-core/tests/player_list.rs:134 — "streams_of(&portal, &["before", "first", "row Bob", "last", "after"]).await,"; crates/mu-core/tests/player_list.rs:157 — "assert_eq!(streams_of(&portal, &["row Bob"]).await, ["__player_names"]);"; crates/mu-core/tests/player_list.rs:172 — "assert_eq!(streams_of(&portal, &["row Cid"]).await, ["main"]);"; crates/mu-cli/tests/older_streams.rs:484 — "assert_eq!(lines, [("before", vec![]), first, row, last]);"; crates/mu-cli/tests/older_streams.rs:492 — "assert_eq!(rig.streams(text).await, "__player_names", "{text}");" |  | 3 |
| A span for a migration of the journal | MET | crates/mu-core/src/journal/migrate.rs:268 — ""journal.migration","; crates/mu-core/src/journal/migrate.rs:279 — "span.record("otel.status_code", "ERROR");"; crates/mu-core/src/journal/file.rs:40 — "pub const FORMAT: i64 = 5;"; crates/mu-cli/tests/telemetry.rs:915 — "(Some(Value::IntValue(1)), Some(Value::IntValue(5)))"; crates/mu-cli/tests/telemetry.rs:930 — "(Some(Value::IntValue(2)), Some(Value::IntValue(5)))"; crates/mu-cli/tests/telemetry.rs:939 — "(Some(Value::IntValue(3)), Some(Value::IntValue(5)))"; crates/mu-cli/tests/telemetry.rs:948 — "(Some(Value::IntValue(4)), Some(Value::IntValue(5)))"; crates/mu-cli/tests/telemetry.rs:968 — "assert_eq!(status.code, StatusCode::Error as i32);"; crates/mu-cli/tests/telemetry.rs:992 — "assert_eq!(spans_named(&collector, "journal.migration").len(), 0);" |  | 3 |
| The client takes back the texts that wait when the stream ends | PARTIAL | crates/mu-model/src/server.rs:120 — "self.return_waiting(STARTED_AGAIN);"; crates/mu-model/src/server.rs:149 — "self.return_waiting(LOST_SERVER);"; crates/mu-tui/tests/app.rs:1604 — "assert_eq!(app.input(), "two");"; crates/mu-model/tests/load.rs:262 — "assert_eq!(rig.take_returned(&[]), []);" | The code does all that the requirement states. The only test of the scenario "The streams change while a line waits" is weaker than its THEN: it counts one send and does not compare the text with `two`, and its check of the returned texts cannot fail, see ver-3. | 3 |
| The client draws the replay of the journal once | MET | crates/mu-model/src/server.rs:185 — "self.start_load(ResetCause::Streams, first, last);"; crates/mu-tui/src/run.rs:387 — "loading \|\| model.seen.load.is_none()"; crates/mu-tui/src/model/panes.rs:48 — "state.clear(oldest);"; crates/mu-tui/tests/update.rs:4322 — "assert_eq!(replay(&mut model, 1..=3), [false, false, true]);"; crates/mu-cli/tests/client.rs:268 — "assert_eq!(count(b"line-001"), 0, "the client drew the replay");" |  | 3 |
| A catch-up ends an edit on the screen | MET | crates/mu-tui/src/model.rs:239 — "self.leave_edits();"; crates/mu-model/src/server.rs:235 — "ResetCause::Streams => None,"; crates/mu-tui/tests/app.rs:1022 — "assert!(app.arranges());"; crates/mu-tui/tests/app.rs:1042 — "assert_eq!(screen(&mut app)[10..14], before[10..14]);"; crates/mu-tui/tests/arrange.rs:1272 — "assert_eq!(app.layout().lines(), support::sidebar_place());" |  | 3 |
| A catch-up takes only a quit and its answer | PARTIAL | crates/mu-tui/src/update.rs:1079 — "&& (model.arranges() \|\| model.edits.drag().is_some());"; crates/mu-tui/src/update.rs:1081 — "if model.asks_to_leave \|\| model.too_small() \|\| loads {"; crates/mu-tui/tests/app.rs:1058 — "assert_eq!(saved(&effects, "mine"), dragged);" | The code breaks the sentence "Each paste and each mouse event SHALL run nothing, but a release of the left button SHALL end a drag that still runs." Input 1: a press on a tab name of a title row, a change of the streams, and the release before the last event. The release brings the tab to the front, see ver-1. Input 2: a moved border, a change of the streams, Ctrl+C, the release and Esc. The release does not end the drag, and the client saves nothing, see ver-2. Each scenario has a test that passed. | 3 |
| The journal holds each line as the game sent it | MET | crates/mu-core/src/session.rs:2279 — "self.record_line(&line, Metadata::default(), streams)"; crates/mu-core/src/script.rs:126 — "fn on_player_line(&self, _line: PlayerLine<'_>, _notes: &mut Vec<Note>) -> HookAction {"; crates/mu-core/src/script.rs:133 — "fn on_idle(&self, _line: &str, _notes: &mut Vec<Note>) -> HookAction {"; crates/mu-core/tests/scripts.rs:724 — "(text, streams(&["pages"]))"; crates/mu-core/tests/scripts.rs:726 — "assert_eq!(count_beeps(&portal), 1);" |  | 3 |
| A hook can change a line from the player | MET | crates/mu-core/src/session.rs:2344 — "let send = run_player_hooks(&self.settings.hooks, line, &mut notes);"; crates/mu-core/src/session.rs:2348 — "PlayerSend::Gagged => return Ok(None),"; crates/mu-core/src/script.rs:241 — "if has_line_break(&hooked.text) {"; crates/mu-core/tests/scripts.rs:81 — "assert_eq!(game.wait_for_lines(2).await[1], "say hi");"; crates/mu-core/tests/scripts.rs:106 — ".all(\|event\| !event.text.contains("secret plan"))"; crates/mu-core/tests/scripts.rs:307 — "assert_eq!(of_kind(&portal, EventKind::Input), []);" |  | 3 |
| A hook can refuse a line from the player | MET | crates/mu-core/src/script.rs:179 — "hooked.refused = Some(text);"; crates/mu-core/src/session.rs:2351 — "self.record(EventKind::Echo, Origin::Script, &text, depth)"; crates/mu-core/tests/scripts.rs:683 — "assert_eq!(input_kinds(&portal), [EventKind::Echo]);"; crates/mu-core/tests/scripts.rs:687 — "("not here: secret plan", Source::Script)" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A rule changes while a client reads | [{"file":"crates/mu-cli/tests/resume.rs","test":"a_rule_changes_while_a_client_reads"},{"file":"crates/mu-client/src/events.rs","test":"events::tests::a_change_of_the_streams_waits_for_nothing"}] | partial | pass | 3 |
| A position in the journal of the server | [{"file":"crates/mu-cli/tests/resume.rs","test":"a_stream_from_a_position_resumes"}] | covered | pass | 3 |
| A position of another journal | [{"file":"crates/mu-cli/tests/resume.rs","test":"a_position_of_another_journal_starts_again"}] | covered | pass | 3 |
| A position past the end of the journal | [{"file":"crates/mu-cli/tests/resume.rs","test":"a_position_past_the_end_starts_again"}] | covered | pass | 3 |
| A position at the largest number | [{"file":"crates/mu-cli/tests/resume.rs","test":"a_position_at_the_largest_number_starts_again"}] | covered | pass | 3 |
| No position | [{"file":"crates/mu-cli/tests/resume.rs","test":"a_stream_with_no_position_starts_from_the_first_event"}] | covered | pass | 3 |
| A position with another version of the streams | [{"file":"crates/mu-cli/tests/resume.rs","test":"a_position_with_another_version_of_the_streams"}] | covered | pass | 3 |
| A line moves to another pane | [{"file":"crates/mu-model/tests/load.rs","test":"a_line_moves_to_another_pane"}] | partial | pass | 3 |
| A pane that is scrolled back | [{"file":"crates/mu-tui/tests/app.rs","test":"a_change_of_the_streams_while_scrolled_back"},{"file":"crates/mu-model/tests/load.rs","test":"a_scrolled_pane_goes_to_the_newest_line"}] | partial | pass | 3 |
| A line of the client itself | [{"file":"crates/mu-model/tests/load.rs","test":"the_lines_of_the_client_stay"}] | covered | pass | 3 |
| A journal with 3 events | [{"file":"crates/mu-model/tests/load.rs","test":"a_load_gives_one_change_at_its_end"}] | covered | pass | 3 |
| A refused text during the load | [{"file":"crates/mu-model/tests/load.rs","test":"a_refused_text_during_a_load"}] | covered | pass | 3 |
| A snapshot during the load | [{"file":"crates/mu-model/tests/load.rs","test":"a_snapshot_counts_the_load"}] | covered | pass | 3 |
| A load between two snapshots | [{"file":"crates/mu-model/tests/load.rs","test":"a_snapshot_after_the_load_counts_it"}] | covered | pass | 3 |
| The first line after the load | [{"file":"crates/mu-model/tests/load.rs","test":"the_first_line_after_the_load"}] | covered | pass | 3 |
| Other streams of the same journal | [{"file":"crates/mu-model/tests/load.rs","test":"an_edit_of_the_layout_goes_on"}] | covered | pass | 3 |
| An edit that the client saves | [{"file":"crates/mu-model/tests/layout_edit.rs","test":"an_edit_ends_with_a_save"}] | covered | pass | 3 |
| An edit that the client gives up | [{"file":"crates/mu-model/tests/layout_edit.rs","test":"an_edit_ends_with_no_save"}] | covered | pass | 3 |
| The focus moves during an edit | [{"file":"crates/mu-model/tests/layout_edit.rs","test":"a_move_of_the_focus_ends_an_edit"}] | covered | pass | 3 |
| A late step during a new edit | [{"file":"crates/mu-model/tests/layout_edit.rs","test":"a_late_step_leaves_a_new_edit"}] | covered | pass | 3 |
| A late step | [{"file":"crates/mu-model/tests/layout_edit.rs","test":"a_late_step_changes_nothing"}] | covered | pass | 3 |
| The streams change during an edit | [{"file":"crates/mu-model/tests/load.rs","test":"an_edit_of_the_layout_goes_on"},{"file":"crates/mu-tui/tests/app.rs","test":"a_change_of_the_streams_in_arrange_mode"}] | covered | pass | 3 |
| A pending journal migration | [{"file":"crates/mu-cli/tests/migrate.rs","test":"a_pending_journal_migration"}] | covered | pass | 3 |
| Nothing pending | [{"file":"crates/mu-cli/tests/migrate.rs","test":"nothing_pending"}] | covered | pass | 3 |
| A journal of the format 1 | [{"file":"crates/mu-cli/tests/migrate.rs","test":"a_journal_of_the_format_1"},{"file":"crates/mu-cli/tests/journal_migration.rs","test":"a_journal_of_the_format_1_opens"}] | covered | pass | 3 |
| A journal that does not check | [{"file":"crates/mu-cli/tests/migrate.rs","test":"a_journal_that_does_not_check"}] | covered | pass | 3 |
| A line that was read moves | [{"file":"crates/mu-server/src/presence/tests.rs","test":"presence::tests::a_line_that_was_read_moves"},{"file":"crates/mu-server/src/presence/tests.rs","test":"presence::tests::a_device_keeps_what_it_read"},{"file":"crates/mu-model/tests/load.rs","test":"a_moved_line_that_another_client_read"}] | covered | pass | 3 |
| A line that was not read moves | [{"file":"crates/mu-server/src/presence/tests.rs","test":"presence::tests::a_line_that_was_not_read_moves"}] | covered | pass | 3 |
| A line moves below a line that was read | [{"file":"crates/mu-server/src/presence/tests.rs","test":"presence::tests::a_line_moves_below_a_line_that_was_read"}] | covered | pass | 3 |
| An unread line that the change does not touch | [{"file":"crates/mu-server/src/presence/tests.rs","test":"presence::tests::an_unread_line_that_the_change_does_not_touch"}] | partial | pass | 3 |
| A change while the server is stopped | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_change_of_the_rules_while_the_server_is_stopped"}] | covered | pass | 3 |
| A line of the game has no metadata | [{"file":"crates/mu-cli/tests/journal.rs","test":"a_line_of_the_game_has_no_metadata"}] | covered | pass | 3 |
| Metadata of 4096 bytes and one more | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"metadata_of_4096_bytes_and_one_more"}] | covered | pass | 3 |
| A key that is there two times | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_key_two_times_in_a_backup_line"}] | covered | pass | 3 |
| A key of a later build | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_key_of_a_later_build"}] | covered | pass | 3 |
| A rule that changes the streams | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_rule_that_changes_the_streams"}] | covered | pass | 3 |
| A rule that changes only a color | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_rule_that_changes_only_a_color"}] | covered | pass | 3 |
| A restart with the same rules | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_restart_with_the_same_rules"}] | covered | pass | 3 |
| A world that leaves the configuration | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_world_that_leaves_the_configuration"}] | covered | pass | 3 |
| The rules changed while the client was away | [{"file":"crates/mu-cli/tests/resume.rs","test":"the_rules_changed_while_the_client_was_away"},{"file":"crates/mu-client/src/events.rs","test":"another_version_of_the_streams_resets"}] | covered | pass | 3 |
| A live event and a replay | [{"file":"crates/mu-cli/tests/journal.rs","test":"a_live_event_and_a_replay"}] | covered | pass | 3 |
| No event without a stream | [{"file":"crates/mu-cli/tests/journal.rs","test":"no_event_without_a_stream"}] | covered | pass | 3 |
| Resume after a cut connection | [{"file":"crates/mu-cli/tests/resume.rs","test":"resume_after_cut_connection"}] | covered | pass | 3 |
| Resume after a restart of the server | [{"file":"crates/mu-cli/tests/resume.rs","test":"resume_after_server_restart"},{"file":"crates/mu-cli/tests/resume.rs","test":"resume_after_clean_end"}] | covered | pass | 3 |
| Resume after a restart of a server with a journal file | [{"file":"crates/mu-cli/tests/resume.rs","test":"resume_after_restart_with_a_journal_file"}] | covered | pass | 3 |
| Resume after the journal dropped the next number | [{"file":"crates/mu-server/src/service.rs","test":"a_resume_after_the_journal_dropped_the_next_number"}] | covered | pass | 3 |
| The journal changes again before the new subscribe | [{"file":"crates/mu-client/src/events.rs","test":"the_journal_changes_again_before_the_new_subscribe"}] | covered | pass | 3 |
| A resume names the last number | [{"file":"crates/mu-client/src/events.rs","test":"a_resume_names_the_last_number"}] | covered | pass | 3 |
| A test recomputes the chain | [{"file":"crates/mu-cli/tests/journal.rs","test":"a_test_recomputes_the_chain"}] | covered | pass | 3 |
| Events outlive a restart | [{"file":"crates/mu-cli/tests/journal.rs","test":"events_outlive_a_restart"}] | covered | pass | 3 |
| A read of one world after a restart | [{"file":"crates/mu-core/src/journal/file.rs","test":"a_read_of_one_world_after_a_restart"}] | covered | pass | 3 |
| A file that is not a journal fails the check | [{"file":"crates/mu-cli/tests/journal.rs","test":"the_check_of_a_restart_reads_the_file"}] | covered | pass | 3 |
| A missing directory passes the check | [{"file":"crates/mu-cli/tests/journal.rs","test":"a_missing_directory_passes_the_check"}] | covered | pass | 3 |
| An older format passes the check | [{"file":"crates/mu-cli/tests/journal.rs","test":"an_older_format_passes_the_check"}] | covered | pass | 3 |
| The format 2 passes the check | [{"file":"crates/mu-cli/tests/journal.rs","test":"the_format_2_passes_the_check"}] | covered | pass | 3 |
| A later format fails the check | [{"file":"crates/mu-cli/tests/journal.rs","test":"a_later_format_fails_the_check"}] | covered | pass | 3 |
| The format 3 passes the check | [{"file":"crates/mu-cli/tests/journal.rs","test":"the_format_3_passes_the_check"}] | covered | pass | 3 |
| The format 4 passes the check | [{"file":"crates/mu-cli/tests/journal.rs","test":"the_format_4_passes_the_check"}] | covered | pass | 3 |
| The ids of two worlds | [{"file":"crates/mu-cli/tests/journal.rs","test":"the_ids_of_two_worlds"}] | covered | pass | 3 |
| An id outlives a restart | [{"file":"crates/mu-cli/tests/journal.rs","test":"an_id_outlives_a_restart"}] | covered | pass | 3 |
| A loaded world with no event | [{"file":"crates/mu-cli/tests/journal.rs","test":"a_loaded_world_with_no_event"}] | covered | pass | 3 |
| The first event stores the id of the load | [{"file":"crates/mu-core/src/journal/contract.rs","test":"the_first_event_stores_the_id_of_the_load"},{"file":"crates/mu-core/src/journal/contract.rs","test":"an_event_holds_the_id_of_its_world"}] | covered | pass | 3 |
| A journal file of an older build | [{"file":"crates/mu-cli/tests/journal.rs","test":"a_journal_file_of_an_older_build"}] | covered | pass | 3 |
| A journal of an older format | [{"file":"crates/mu-cli/tests/doctor.rs","test":"a_journal_of_an_older_format"}] | covered | pass | 3 |
| A journal of a later format | [{"file":"crates/mu-cli/tests/doctor.rs","test":"a_journal_of_a_later_format"}] | covered | pass | 3 |
| A file that is not a journal | [{"file":"crates/mu-cli/tests/doctor.rs","test":"a_file_that_is_not_a_journal"}] | covered | pass | 3 |
| A current journal | [{"file":"crates/mu-cli/tests/doctor.rs","test":"a_current_journal"}] | covered | pass | 3 |
| A server with a memory journal | [{"file":"crates/mu-cli/tests/doctor.rs","test":"a_server_with_a_memory_journal"}] | covered | pass | 3 |
| A memory journal with no server | [{"file":"crates/mu-cli/tests/doctor.rs","test":"a_memory_journal_with_no_server"}] | covered | pass | 3 |
| A fix of an old journal | [{"file":"crates/mu-cli/tests/doctor.rs","test":"a_fix_of_an_old_journal"}] | covered | pass | 3 |
| A fix of an open socket directory | [{"file":"crates/mu-cli/tests/doctor.rs","test":"a_fix_of_an_open_socket_directory"}] | covered | pass | 3 |
| A problem that no fix solves | [{"file":"crates/mu-cli/tests/doctor.rs","test":"a_problem_that_no_fix_solves"}] | covered | pass | 3 |
| A restore of a version 1 backup | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_restore_of_a_version_1_backup"}] | covered | pass | 3 |
| A backup of the restored journal has the version 3 | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_backup_of_the_restored_journal_has_the_version_3"}] | covered | pass | 3 |
| A changed text in a version 1 backup | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_changed_text_in_a_version_1_backup"}] | covered | pass | 3 |
| A restore of a version 2 backup | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_restore_of_a_version_2_backup"}] | covered | pass | 3 |
| A changed stream in a version 2 backup | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_changed_stream_in_a_version_2_backup"}] | covered | pass | 3 |
| The header of a backup | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"the_header_names_the_journal"}] | covered | pass | 3 |
| The time of an event | [{"file":"crates/mu-cli/src/backup_format.rs","test":"backup_format::tests::the_time_is_a_string"}] | covered | pass | 3 |
| A rename during a backup | [{"file":"crates/mu-server/src/backup.rs","test":"backup::tests::a_rename_between_two_pages_keeps_the_first_name"}] | covered | pass | 3 |
| The world of an event after a rename | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"the_world_of_an_event_after_a_rename"}] | covered | pass | 3 |
| The metadata of an event line | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"the_metadata_of_an_event_line"}] | covered | pass | 3 |
| A backup matches its schema | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_backup_matches_its_schema"},{"file":"crates/mu-cli/src/backup_format.rs","test":"backup_format::tests::each_kind_and_source_matches_the_schema"}] | covered | pass | 3 |
| The journal goes on after a restore | [{"file":"crates/mu-core/src/journal/file.rs","test":"journal::file::tests::the_journal_goes_on_after_a_restore"},{"file":"crates/mu-cli/tests/journal_backup.rs","test":"the_journal_goes_on_after_a_restore"}] | covered | pass | 3 |
| A restored world keeps its id | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_restored_world_keeps_its_key"}] | covered | pass | 3 |
| A changed text | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_changed_text_names_its_line"}] | covered | pass | 3 |
| A backup that ends early | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_backup_that_ends_early_fails"}] | covered | pass | 3 |
| A later version | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_later_version_names_line_1"}] | covered | pass | 3 |
| A line that is not JSON | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_line_that_is_not_json_names_its_line"}] | covered | pass | 3 |
| A version 2 line with no world id | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_version_2_line_without_a_world_key_is_refused"}] | covered | pass | 3 |
| A version 1 line with a world id | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"a_version_1_line_with_a_world_key_is_refused"}] | covered | pass | 3 |
| A world id with two names | [{"file":"crates/mu-cli/tests/journal_backup.rs","test":"an_id_with_two_world_names_is_refused"}] | covered | pass | 3 |
| The lines of a file of the format 4 | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"the_lines_of_a_file_of_the_format_4"}] | covered | pass | 3 |
| A journal of a later format | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"a_journal_of_a_later_format_stops_the_start"}] | covered | pass | 3 |
| A journal of the format 1 | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"a_journal_of_the_format_1_opens"}] | covered | pass | 3 |
| A journal of the format 2 | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"a_journal_of_the_format_2"}] | covered | pass | 3 |
| The journal goes on after a migration | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"the_journal_goes_on_after_a_migration"}] | covered | pass | 3 |
| An empty journal of the format 1 | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"an_empty_journal_of_the_format_1_opens"}] | covered | pass | 3 |
| A journal of the format 3 | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"a_journal_of_the_format_3"}] | covered | pass | 3 |
| A journal of the format 4 | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"a_journal_of_the_format_4"}] | covered | pass | 3 |
| The copy of a migration | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"the_copy_of_a_migration"}] | covered | pass | 3 |
| The copy of a file of the format 2 | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"the_copy_of_a_file_of_the_format_2"}] | covered | pass | 3 |
| The copy outlives a restart | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"the_copy_outlives_a_restart"}] | covered | pass | 3 |
| The copy keeps the removed prompts | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"the_copy_keeps_the_removed_prompts"}] | covered | pass | 3 |
| The line of a migration | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"the_line_of_a_migration"}] | covered | pass | 3 |
| The line of a move from the format 2 | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"the_line_of_a_move_from_the_format_2"}] | covered | pass | 3 |
| No line for a current file | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"no_line_for_a_current_file"},{"file":"crates/mu-core/src/journal/migrate.rs","test":"the_state_of_each_file"}] | covered | pass | 3 |
| A journal of the format 3 with empty prompts | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"a_journal_of_the_format_3_with_empty_prompts"}] | covered | pass | 3 |
| The next event after a removal | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"the_next_event_after_a_removal"}] | covered | pass | 3 |
| A search after a removal | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"a_search_after_a_removal"}] | covered | pass | 3 |
| A journal of only empty prompts | [{"file":"crates/mu-core/src/journal/migrate.rs","test":"a_journal_of_only_empty_prompts_becomes_empty"}] | covered | pass | 3 |
| A journal of the format 1 with empty prompts | [{"file":"crates/mu-core/src/journal/migrate.rs","test":"a_journal_of_the_format_1_loses_its_empty_prompts"}] | covered | pass | 3 |
| A journal that starts after its first event | [{"file":"crates/mu-core/src/journal/migrate.rs","test":"a_removal_keeps_the_hash_of_an_anchor_above_zero"}] | covered | pass | 3 |
| The journal id after a removal | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"a_removal_gives_a_new_journal_id"}] | covered | pass | 3 |
| A new file that lacks a line | [{"file":"crates/mu-core/src/journal/migrate.rs","test":"a_new_file_that_lacks_a_line_fails_the_comparison"}] | covered | pass | 3 |
| The line of the server with a removal | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"the_line_of_the_server_with_a_removal"}] | covered | pass | 3 |
| The line of the verb with a removal | [{"file":"crates/mu-cli/tests/migrate.rs","test":"the_line_of_the_verb_with_a_removal"}] | covered | pass | 3 |
| The line of a move that removes one prompt | [{"file":"crates/mu-core/src/journal/migrate.rs","test":"the_words_of_the_count"},{"file":"crates/mu-cli/tests/journal_migration.rs","test":"the_line_of_the_server_with_a_removal"}] | covered | pass | 3 |
| The line of a move with no removal | [{"file":"crates/mu-cli/tests/journal_migration.rs","test":"the_line_of_a_move_with_no_removal"}] | covered | pass | 3 |
| A new rule | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_new_rule"}] | covered | pass | 3 |
| A rule that went | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_rule_that_went"}] | covered | pass | 3 |
| A change while the server is stopped | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_change_while_the_server_is_stopped"}] | covered | pass | 3 |
| A world that left the configuration | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_world_that_left_the_configuration"}] | covered | pass | 3 |
| A search for the IC lines | [{"file":"crates/mu-cli/tests/search.rs","test":"a_rule_that_takes_a_line_out_of_the_ic_lines"},{"file":"crates/mu-cli/tests/search.rs","test":"a_line_with_the_stream_main_and_another_stream"}] | covered | pass | 3 |
| A restored line | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_restored_line"}] | covered | pass | 3 |
| A change of another rule during a capture | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_change_of_another_rule_during_a_capture"}] | covered | pass | 3 |
| The rule of the capture goes | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"the_rule_of_the_capture_goes"}] | covered | pass | 3 |
| Another setting during a capture | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"another_setting_during_a_capture"}] | covered | pass | 3 |
| A new name of the rule during a capture | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_new_name_of_the_rule_during_a_capture"}] | covered | pass | 3 |
| A stream from the middle of a capture | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_stream_from_the_middle_of_a_capture"}] | covered | pass | 3 |
| A bad name in older lines | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_bad_name_in_older_lines"}] | partial | pass | 3 |
| A slow match in older lines | [{"file":"crates/mu-core/src/judge.rs","test":"a_slow_match_in_older_lines"}] | covered | pass | 3 |
| A connect after a slow match in older lines | [{"file":"crates/mu-core/src/judge.rs","test":"a_connect_after_a_slow_match_in_older_lines"},{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_bad_name_in_older_lines"}] | covered | pass | 3 |
| A rule names an internal stream | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_cannot_name_an_internal_stream"}] | covered | pass | 3 |
| A capture names an internal stream | [{"file":"crates/mu-core/tests/scripts.rs","test":"a_capture_cannot_name_an_internal_stream"}] | covered | pass | 3 |
| A hidden reply after a restart | [{"file":"crates/mu-core/src/journal/file.rs","test":"an_internal_stream_outlives_a_reopen"},{"file":"crates/mu-cli/tests/older_streams.rs","test":"the_metadata_of_a_reply"}] | covered | pass | 3 |
| A wildcard does not match | [{"file":"crates/mu-tui/tests/app.rs","test":"a_hidden_line_matches_no_wildcard"},{"file":"crates/mu-tui/tests/app.rs","test":"a_hidden_line_gives_no_missing_output_notice"},{"file":"crates/mu-tui/tests/app.rs","test":"a_hidden_line_does_not_mark_its_world"}] | covered | pass | 3 |
| The exact name shows the stream | [{"file":"crates/mu-tui/tests/app.rs","test":"the_exact_name_shows_a_reply"}] | covered | pass | 3 |
| Two rules match | [{"file":"crates/mu-cli/tests/world_config.rs","test":"two_rules_match"}] | covered | pass | 3 |
| A character rule and a global rule | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_character_rule_and_a_global_rule"}] | covered | pass | 3 |
| No match | [{"file":"crates/mu-cli/tests/world_config.rs","test":"no_match"}] | covered | pass | 3 |
| A rule that names main | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_that_names_main"}] | covered | pass | 3 |
| Two rules name one stream | [{"file":"crates/mu-cli/tests/world_config.rs","test":"two_rules_name_one_stream"}] | covered | pass | 3 |
| A hidden reply between other lines | [{"file":"crates/mu-core/tests/player_list.rs","test":"a_hidden_reply_goes_to_its_stream"}] | covered | pass | 3 |
| A rule that matches a row | [{"file":"crates/mu-core/tests/player_list.rs","test":"a_rule_does_not_run_on_a_hidden_reply"},{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_rule_that_matches_a_row_of_an_older_reply"}] | covered | pass | 3 |
| A reply that the user typed | [{"file":"crates/mu-core/tests/player_list.rs","test":"a_typed_reply_after_the_hidden_one_shows"}] | covered | pass | 3 |
| The metadata of a reply | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"the_metadata_of_a_reply"}] | covered | pass | 3 |
| A reply of a world that left the configuration | [{"file":"crates/mu-cli/tests/older_streams.rs","test":"a_reply_of_a_world_that_left_the_configuration"}] | covered | pass | 3 |
| The span of a migration | [{"file":"crates/mu-cli/tests/telemetry.rs","test":"span_of_a_migration"}] | covered | pass | 3 |
| The span of a move from the format 2 | [{"file":"crates/mu-cli/tests/telemetry.rs","test":"the_span_of_a_move_from_the_format_2"}] | covered | pass | 3 |
| No span for a current file | [{"file":"crates/mu-cli/tests/telemetry.rs","test":"no_migration_span_for_a_current_file"}] | covered | pass | 3 |
| The span of a move from the format 3 | [{"file":"crates/mu-cli/tests/telemetry.rs","test":"the_span_of_a_move_from_the_format_3"}] | covered | pass | 3 |
| The span of a move from the format 4 | [{"file":"crates/mu-cli/tests/telemetry.rs","test":"the_span_of_a_move_from_the_format_4"}] | covered | pass | 3 |
| The stream ends while lines wait | [{"file":"crates/mu-tui/tests/app.rs","test":"the_stream_ends_while_lines_wait"}] | covered | pass | 3 |
| Lines of two worlds wait | [{"file":"crates/mu-tui/tests/app.rs","test":"lines_of_two_worlds_wait"}] | covered | pass | 3 |
| The server resets while lines wait | [{"file":"crates/mu-tui/tests/app.rs","test":"the_server_resets_while_lines_wait"}] | covered | pass | 3 |
| The streams change while a line waits | [{"file":"crates/mu-model/tests/load.rs","test":"a_waiting_text_stays"}] | partial | pass | 3 |
| The replay at the start | [{"file":"crates/mu-cli/tests/client.rs","test":"the_replay_is_drawn_once"}] | covered | pass | 3 |
| The scrollback is whole | [{"file":"crates/mu-cli/tests/client.rs","test":"the_replay_is_drawn_once"}] | covered | pass | 3 |
| A Reset in the middle of a session | [{"file":"crates/mu-tui/tests/update.rs","test":"a_reset_in_the_middle_of_a_session"}] | covered | pass | 3 |
| A world sends a line during the catch-up | [{"file":"crates/mu-tui/tests/update.rs","test":"a_live_event_after_the_live_point_draws"}] | covered | pass | 3 |
| A journal with no event | [{"file":"crates/mu-cli/tests/client.rs","test":"no_worlds"},{"file":"crates/mu-tui/tests/update.rs","test":"an_empty_journal_starts_no_catch_up"}] | covered | pass | 3 |
| A Reset to an empty journal during a catch-up | [{"file":"crates/mu-tui/tests/update.rs","test":"a_reset_to_an_empty_journal_ends_the_catch_up"}] | covered | pass | 3 |
| A Reset in arrange mode | [{"file":"crates/mu-tui/tests/arrange.rs","test":"a_reset_in_arrange_mode"}] | covered | pass | 3 |
| A Reset during a drag | [{"file":"crates/mu-tui/tests/arrange.rs","test":"a_reset_during_a_drag"}] | covered | pass | 3 |
| A Reset with texts that wait | [{"file":"crates/mu-tui/tests/app.rs","test":"a_catch_up_gives_the_waiting_texts_back"}] | covered | pass | 3 |
| A Reset with the list of commands open | [{"file":"crates/mu-tui/tests/app.rs","test":"a_reset_closes_the_list_of_commands"}] | covered | pass | 3 |
| The streams change in arrange mode | [{"file":"crates/mu-tui/tests/app.rs","test":"a_change_of_the_streams_in_arrange_mode"}] | covered | pass | 3 |
| The streams change with the list of commands open | [{"file":"crates/mu-tui/tests/app.rs","test":"a_change_of_the_streams_with_the_list_of_commands_open"}] | covered | pass | 3 |
| Quit during a catch-up | [{"file":"crates/mu-cli/tests/client.rs","test":"quit_during_a_catch_up"},{"file":"crates/mu-tui/tests/question.rs","test":"the_box_of_a_catch_up_asks"}] | covered | pass | 3 |
| Keys, a paste and the mouse do nothing | [{"file":"crates/mu-cli/tests/client.rs","test":"input_during_a_catch_up_is_lost"},{"file":"crates/mu-tui/tests/update.rs","test":"no_input_acts_during_a_catch_up"}] | covered | pass | 3 |
| A key sequence of quit | [{"file":"crates/mu-tui/tests/update.rs","test":"a_key_sequence_quits_during_a_catch_up"}] | covered | pass | 3 |
| Esc keeps the client | [{"file":"crates/mu-tui/tests/update.rs","test":"esc_keeps_the_client_during_a_catch_up"}] | covered | pass | 3 |
| A letter while the quit waits | [{"file":"crates/mu-tui/tests/update.rs","test":"a_letter_while_the_quit_of_a_catch_up_waits"}] | covered | pass | 3 |
| Keys act after the live point | [{"file":"crates/mu-tui/tests/update.rs","test":"keys_act_after_the_live_point"}] | covered | pass | 3 |
| The release of a border when the streams change | [{"file":"crates/mu-tui/tests/app.rs","test":"a_release_of_a_border_during_a_change_of_the_streams"}] | covered | pass | 3 |
| A rule and a script leave the text alone | [{"file":"crates/mu-core/tests/scripts.rs","test":"a_rule_and_a_script_leave_the_text_alone"}] | covered | pass | 3 |
| A hook replaces a player line | [{"file":"crates/mu-core/tests/scripts.rs","test":"hook_replaces_player_line"}] | covered | pass | 3 |
| A hook puts a line break in a player line | [{"file":"crates/mu-core/tests/scripts.rs","test":"hook_line_break_is_dropped"}] | covered | pass | 3 |
| A hook gags a player line | [{"file":"crates/mu-core/tests/scripts.rs","test":"hook_gags_player_line"}] | covered | pass | 3 |
| A hook refuses a player line | [{"file":"crates/mu-core/tests/scripts.rs","test":"a_hook_refuses_a_player_line"}] | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-core --test scripts --test hook_contract --locked` (round 3)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/^metadata::tests/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/^journal::/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/^journal::file::/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked` (round 3)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/^journal::migrate::/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(migrate) or binary(doctor) or test(/passes_the_check|fails_the_check|span_of_a_m|no_migration_span/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked` (round 3)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/fingerprint/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/a_pass|slow_match_in_older|fails_in_a_pass/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/rules_match|character_rule|no_match|names_main|name_one_stream/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_rule_that_takes_a_line_out_of_the_ic_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-core -p mu-cli -p mu-tui --locked -E 'test(/hidden_reply|of_a_reply|a_reply_of_a_world|internal_stream|typed_reply|a_hidden_line|shows_a_reply/)'` (round 3)
- exit 0: `cargo run -p mu-core --release --locked --example ic_search_cost -- target/ic-search-cost` (round 3)
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=a_journal_that_fails_in_the_pass_of_a_start)'` (round 3)
- exit 0: `cargo nextest run -p mu-client -p mu-cli --locked -E 'package(mu-client) or binary(resume)'` (round 3)
- exit 0: `cargo nextest run -p mu-model -p mu-tui --locked` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/^presence::tests/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(/while_the_server_is_stopped|came_back_stays_read/)'` (round 3)
- exit 0: `mise run docs:check` (round 3)
- exit 0: `mise run lint:changes` (round 3)
- exit 0: `mise run check` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=a_rule_changes_while_a_client_reads)'` (round 3)
- exit 0: `cargo nextest run -p mu-client --locked -E 'test(=events::tests::a_change_of_the_streams_waits_for_nothing)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=a_stream_from_a_position_resumes)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=a_position_of_another_journal_starts_again)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=a_position_past_the_end_starts_again)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=a_position_at_the_largest_number_starts_again)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=a_stream_with_no_position_starts_from_the_first_event)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=a_position_with_another_version_of_the_streams)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test player_list --locked -E 'test(=a_hidden_reply_goes_to_its_stream)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test player_list --locked -E 'test(=a_rule_does_not_run_on_a_hidden_reply)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_rule_that_matches_a_row_of_an_older_reply)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test player_list --locked -E 'test(=a_typed_reply_after_the_hidden_one_shows)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=the_metadata_of_a_reply)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_reply_of_a_world_that_left_the_configuration)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=span_of_a_migration)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_span_of_a_move_from_the_format_2)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=no_migration_span_for_a_current_file)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_span_of_a_move_from_the_format_3)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_span_of_a_move_from_the_format_4)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_stream_ends_while_lines_wait)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=lines_of_two_worlds_wait)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_server_resets_while_lines_wait)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=a_waiting_text_stays)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_replay_is_drawn_once)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_reset_in_the_middle_of_a_session)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_live_event_after_the_live_point_draws)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_worlds)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=an_empty_journal_starts_no_catch_up)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_reset_to_an_empty_journal_ends_the_catch_up)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_reset_in_arrange_mode)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_reset_during_a_drag)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_catch_up_gives_the_waiting_texts_back)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_reset_closes_the_list_of_commands)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_change_of_the_streams_in_arrange_mode)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_change_of_the_streams_with_the_list_of_commands_open)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=quit_during_a_catch_up)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=the_box_of_a_catch_up_asks)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=input_during_a_catch_up_is_lost)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=no_input_acts_during_a_catch_up)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_key_sequence_quits_during_a_catch_up)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=esc_keeps_the_client_during_a_catch_up)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_letter_while_the_quit_of_a_catch_up_waits)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=keys_act_after_the_live_point)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_release_of_a_border_during_a_change_of_the_streams)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_rule_and_a_script_leave_the_text_alone)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=hook_replaces_player_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=hook_line_break_is_dropped)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=hook_gags_player_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_hook_refuses_a_player_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=a_line_moves_to_another_pane)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_change_of_the_streams_while_scrolled_back)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=a_scrolled_pane_goes_to_the_newest_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=the_lines_of_the_client_stay)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=a_load_gives_one_change_at_its_end)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=a_refused_text_during_a_load)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=a_snapshot_counts_the_load)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=a_snapshot_after_the_load_counts_it)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=the_first_line_after_the_load)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=an_edit_of_the_layout_goes_on)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test layout_edit --locked -E 'test(=an_edit_ends_with_a_save)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test layout_edit --locked -E 'test(=an_edit_ends_with_no_save)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test layout_edit --locked -E 'test(=a_move_of_the_focus_ends_an_edit)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test layout_edit --locked -E 'test(=a_late_step_leaves_a_new_edit)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test layout_edit --locked -E 'test(=a_late_step_changes_nothing)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test migrate --locked -E 'test(=a_pending_journal_migration)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test migrate --locked -E 'test(=nothing_pending)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test migrate --locked -E 'test(=a_journal_of_the_format_1)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_journal_of_the_format_1_opens)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test migrate --locked -E 'test(=a_journal_that_does_not_check)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(=presence::tests::a_line_that_was_read_moves)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(=presence::tests::a_device_keeps_what_it_read)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test load --locked -E 'test(=a_moved_line_that_another_client_read)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(=presence::tests::a_line_that_was_not_read_moves)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(=presence::tests::a_line_moves_below_a_line_that_was_read)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(=presence::tests::an_unread_line_that_the_change_does_not_touch)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_change_of_the_rules_while_the_server_is_stopped)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_line_of_the_game_has_no_metadata)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=metadata_of_4096_bytes_and_one_more)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_key_two_times_in_a_backup_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_key_of_a_later_build)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_rule_that_changes_the_streams)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_rule_that_changes_only_a_color)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_restart_with_the_same_rules)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_world_that_leaves_the_configuration)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=the_rules_changed_while_the_client_was_away)'` (round 3)
- exit 0: `cargo nextest run -p mu-client --locked -E 'test(/::another_version_of_the_streams_resets$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_live_event_and_a_replay)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=no_event_without_a_stream)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=resume_after_cut_connection)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=resume_after_server_restart)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=resume_after_clean_end)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=resume_after_restart_with_a_journal_file)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/::a_resume_after_the_journal_dropped_the_next_number$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-client --locked -E 'test(/::the_journal_changes_again_before_the_new_subscribe$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-client --locked -E 'test(/::a_resume_names_the_last_number$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_test_recomputes_the_chain)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=events_outlive_a_restart)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/::a_read_of_one_world_after_a_restart$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=the_check_of_a_restart_reads_the_file)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_missing_directory_passes_the_check)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=an_older_format_passes_the_check)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=the_format_2_passes_the_check)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_later_format_fails_the_check)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=the_format_3_passes_the_check)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=the_format_4_passes_the_check)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=the_ids_of_two_worlds)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=an_id_outlives_a_restart)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_loaded_world_with_no_event)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/::the_first_event_stores_the_id_of_the_load$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/::an_event_holds_the_id_of_its_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_journal_file_of_an_older_build)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(=a_journal_of_an_older_format)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(=a_journal_of_a_later_format)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(=a_file_that_is_not_a_journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(=a_current_journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(=a_server_with_a_memory_journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(=a_memory_journal_with_no_server)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(=a_fix_of_an_old_journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(=a_fix_of_an_open_socket_directory)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(=a_problem_that_no_fix_solves)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_restore_of_a_version_1_backup)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_backup_of_the_restored_journal_has_the_version_3)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_changed_text_in_a_version_1_backup)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_restore_of_a_version_2_backup)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_changed_stream_in_a_version_2_backup)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=the_header_names_the_journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(=backup_format::tests::the_time_is_a_string)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(=backup::tests::a_rename_between_two_pages_keeps_the_first_name)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=the_world_of_an_event_after_a_rename)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=the_metadata_of_an_event_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_backup_matches_its_schema)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(=backup_format::tests::each_kind_and_source_matches_the_schema)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::file::tests::the_journal_goes_on_after_a_restore)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=the_journal_goes_on_after_a_restore)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_restored_world_keeps_its_key)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_changed_text_names_its_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_backup_that_ends_early_fails)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_later_version_names_line_1)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_line_that_is_not_json_names_its_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_version_2_line_without_a_world_key_is_refused)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_version_1_line_with_a_world_key_is_refused)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=an_id_with_two_world_names_is_refused)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_lines_of_a_file_of_the_format_4)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_journal_of_a_later_format_stops_the_start)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_journal_of_the_format_2)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_journal_goes_on_after_a_migration)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=an_empty_journal_of_the_format_1_opens)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_journal_of_the_format_3)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_journal_of_the_format_4)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_copy_of_a_migration)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_copy_of_a_file_of_the_format_2)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_copy_outlives_a_restart)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_copy_keeps_the_removed_prompts)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_line_of_a_migration)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_line_of_a_move_from_the_format_2)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=no_line_for_a_current_file)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/::the_state_of_each_file$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_journal_of_the_format_3_with_empty_prompts)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_next_event_after_a_removal)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_search_after_a_removal)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/::a_journal_of_only_empty_prompts_becomes_empty$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/::a_journal_of_the_format_1_loses_its_empty_prompts$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/::a_removal_keeps_the_hash_of_an_anchor_above_zero$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=a_removal_gives_a_new_journal_id)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/::a_new_file_that_lacks_a_line_fails_the_comparison$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_line_of_the_server_with_a_removal)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test migrate --locked -E 'test(=the_line_of_the_verb_with_a_removal)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/::the_words_of_the_count$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked -E 'test(=the_line_of_a_move_with_no_removal)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_new_rule)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_rule_that_went)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_change_while_the_server_is_stopped)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_world_that_left_the_configuration)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_rule_that_takes_a_line_out_of_the_ic_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_line_with_the_stream_main_and_another_stream)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_restored_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_change_of_another_rule_during_a_capture)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=the_rule_of_the_capture_goes)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=another_setting_during_a_capture)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_new_name_of_the_rule_during_a_capture)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_stream_from_the_middle_of_a_capture)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test older_streams --locked -E 'test(=a_bad_name_in_older_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/::a_slow_match_in_older_lines$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/::a_connect_after_a_slow_match_in_older_lines$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_cannot_name_an_internal_stream)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_capture_cannot_name_an_internal_stream)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/::an_internal_stream_outlives_a_reopen$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hidden_line_matches_no_wildcard)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hidden_line_gives_no_missing_output_notice)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hidden_line_does_not_mark_its_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_exact_name_shows_a_reply)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=two_rules_match)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_character_rule_and_a_global_rule)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=no_match)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_that_names_main)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=two_rules_name_one_stream)'` (round 3)
- exit 0: `cargo nextest run -p mu-client --locked -E 'test(=events::tests::another_version_of_the_streams_resets)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(=service::tests::a_resume_after_the_journal_dropped_the_next_number)'` (round 3)
- exit 0: `cargo nextest run -p mu-client --locked -E 'test(=events::tests::the_journal_changes_again_before_the_new_subscribe)'` (round 3)
- exit 0: `cargo nextest run -p mu-client --locked -E 'test(=events::tests::a_resume_names_the_last_number)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::file::tests::a_read_of_one_world_after_a_restart)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::tests::the_first_event_stores_the_id_of_the_load)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::file::tests::the_first_event_stores_the_id_of_the_load)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::tests::an_event_holds_the_id_of_its_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::file::tests::an_event_holds_the_id_of_its_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::migrate::tests::the_state_of_each_file)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::migrate::tests::a_journal_of_only_empty_prompts_becomes_empty)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::migrate::tests::a_journal_of_the_format_1_loses_its_empty_prompts)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::migrate::tests::a_removal_keeps_the_hash_of_an_anchor_above_zero)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::migrate::tests::a_new_file_that_lacks_a_line_fails_the_comparison)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::migrate::tests::the_words_of_the_count)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=judge::tests::a_slow_match_in_older_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=judge::tests::a_connect_after_a_slow_match_in_older_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=journal::file::tests::an_internal_stream_outlives_a_reopen)'` (round 3)

## Dropped

None.

## Lens notes

- verify: Each read check of tasks.md holds at head: design.md (1.1), journal-storage.md (4.4 and 6.6), journal-backup.md (5.2), path-of-a-line.mdx and configuration.md (9.1).
- verify: The code of 'A change of the streams is no loss' holds. The grade is PARTIAL only because no test reads the sum that the scenario names.
- verify: This batch read the code of D7 and D9 for its two requirements, and parts of D5 and D6. It did not read the code of the other decisions, which belong to the requirements of the other batches.
- verify: The code of the requirement `A change of the streams fills the panes again` holds on a read: `fill_again` keeps the edit, the histories, the search, the notices and the waiting texts. Its grade is below MET only for the two missing assertions.
- verify: In `a_waiting_text_stays` (crates/mu-model/tests/load.rs:262), `rig.take_returned(&[])` gives texts only for the worlds in its argument, so with an empty list it is always empty. The later assertion of the one send still proves the scenario of the terminal client.
- verify: A pane keeps the last 100,000 lines, as the client-model spec states. The notices go before the replay, so a journal with more lines than that in one pane pushes them out. That follows the stated limit and is no defect.
- verify: The test a_journal_of_the_format_1 of crates/mu-cli/tests/migrate.rs reads only the first and the last number of the Hello, and not the five events. The server checks the whole chain before it serves, so a lost event still fails the test.
- verify: The invariant I5 holds: `Inner::raise` in crates/mu-server/src/presence.rs refuses a lower number, and `a_change_of_the_streams_lowers_no_position` asserts it.
- verify: D8 matches the code: the raise compares each line with the positions from before the change, and it runs before `Journal::set_streams` in crates/mu-core/src/judge.rs.
- verify: The last assertion on the position in crates/mu-cli/tests/older_streams.rs:303 cannot fail through this change, because the test reported the same position in `pages` at its start. The assertion on `main` at line 297 is the one that proves the raise for a world that left.
- verify: A restore into a waiting server ends the streams that are open at the swap by a close of the live channel, with no streams_changed message. The restored journal has another id, so the client resets anyway.
- verify: The evidence of each pass is verification-runs.txt, where all 25 runs have the exit code 0. This agent ran no test.
- verify: Line 8 of verification-runs.txt ran the whole binary mu-cli::doctor with the exit code 0, and runs.log shows a PASS for each test of the matrix.
- verify: a_server_with_a_memory_journal, which the diff does not change, runs mu doctor with MU_JOURNAL_KIND=memory from the test environment. the_variables_of_the_paths_with_a_server is the test that shows that the journal of the server wins over the variables.
- verify: No test checks a line with a non-empty metadata object against the schema of the version 3. A read of the schema and of Metadata::new shows that both accept the same form of a key.
- verify: No test restores a version 2 backup and then reads the world ids. Rekey::next takes the id of the line for each chain after the version 1, and a restore of the version 3 tests that path.
- verify: No test isolates the check of the field metadata in read_event: each case of a_line_with_the_fields_of_another_version_is_refused fails at world_key or streams first.
- verify: The scenario `No line for a current file` has the same weakness as its test: its THEN names `format 4`, but the line of a wrong move of a current file would name `format 5`. The unit test the_state_of_each_file guards the behavior, so the grade stays MET.
- verify: The test a_rule_that_takes_a_line_out_of_the_ic_lines gives the rule the stream `pages` alone, and its scenario gives it `pages` and `main`. A test with both names would follow the scenario more closely.
- verify: unlisted-edge: a memory journal can drop the first line of a capture that still runs. A pass after that judges the later lines of the capture with no capture, so they go to `main`.
- verify: Batch 9 checked D4, D5, D6 and D14 and the invariants I1, I2 and I7 against the code for its requirements. The other decisions belong to the requirements of the other batches.
- verify: The metadata now gives a reply its stream whatever the rules say, so the live tests would not see a rule that runs on a row and only opens a capture. The code runs none: on_bytes goes on with the next line before it calls the judge. The property test a_pass_gives_the_streams_of_the_live_lines covers this for a pass.
- verify: The status `error` of a failed migration and the absence of the path and the event text are in the SHALL text with no scenario. The tests `span_of_a_migration_that_fails` and `span_of_a_migration` assert them.
- verify: The log line of a pass that D14 states is at crates/mu-core/src/judge.rs:208, and it holds the world, both counts and the time.
- verify: The standing requirement of client-quit "Only the keys of the confirm context answer the box" says that each mouse event does nothing while the confirm box is open. A catch-up shows its question in its own box, so this review reads the sentence of terminal-client as the rule for ver-2. If the author wants the other reading, the sentence needs that exception.
- verify: The test that proves the scenarios of client.rs ran in run 25 of verification-runs.txt, `mise run check`.
- verify: No test in crates/mu-core/tests/scripts.rs has a second hook after a hook that refuses, so the sentence `The hooks after it SHALL NOT run on that line` rests on the `break` of run_hooks in crates/mu-core/src/script.rs. No scenario states it.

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
| R-23 | 3 | 3 | blocker | in-change | unmet-requirement | ["path","crates/mu-tui/src/update.rs",1079] | fixed | 3725d62adc8936a2f35cf02a9c13b577492fad1f | 3 |  | severity? should-fix 0.62 | ver-12.1: During the catch-up of a change of the streams, a release of the left button runs a click. The gate lets each release through in arrange mode, and each release after a press on a title row, because `Edits::drag` also holds a press that moved nothing. So a press on a tab name before the change and its release during the load brings that tab to the front. In arrange mode, the release runs the entry of the last row or the touch point of the press.; ver-12.2: During a catch-up, the release of the left button does not end a drag that still runs if a quit waits for its answer or if a modal is open. Both gates return before `release_left`. After Ctrl+C, the release and Esc, the edit of the drag stays open in the core, the screen keeps the moved border, and the client never saves it for that drag. |
| R-24 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/line-rules/spec.md","Scenario: A bad name in older lines"],"**THEN** the last event of the journal still has the number 6"] | fixed | 5da04525b9fa20a85ec8386f072989d3b15e1a60 | 3 |  |  | The scenario `A bad name in older lines` does not hold. The reload that adds the rule `chan` also records the echo `settings changed, applied`, so the last event of the journal has the number 7 and not 6. The live spec `world-sessions` requires that echo for each changed rule, so the two specs contradict each other after the archive. The test asserts the echo as the one new event, and not the THEN of the scenario. |
| R-25 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/resume.rs",446] | fixed | 3725d62adc8936a2f35cf02a9c13b577492fad1f | 3 |  |  | The scenario says that the sum mu.client.stream.losses stays 0 after a change of the streams, but its test counts only the Lost items. No test reads the sum after such a change. If the StreamsChanged arm of Resume::message calls stream_lost("ended") and gives no item, each test still passes and the metric is wrong. |
| R-26 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-model/tests/load.rs",262] | fixed | 3725d62adc8936a2f35cf02a9c13b577492fad1f | 3 |  |  | The one test of the scenario "The streams change while a line waits" checks neither value that the scenario names. It counts the sends and does not compare the text `two`. Its check of the editor cannot fail: `take_returned` gives only the texts of the worlds in its argument, and the argument is empty. |
| R-27 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",1008] | fixed | 3725d62adc8936a2f35cf02a9c13b577492fad1f | 3 |  |  | ver-12.4: The test of a change of the streams while a pane is scrolled back compares two counts of rows. `pane_rows` always gives 18 rows, so this check cannot fail. Only the check of the anchor is left, and a pane with no line passes it. No assertion says that the pane shows its newest lines.; ver-2.1: The test of a scrolled pane never checks which lines the pane shows after the load. It compares the count of the rows, and `pane_rows` always gives 18 rows, so that assertion cannot fail. The other assertion checks only that the scroll anchor is gone. A pane that is blank or shows the old rows passes. The test in mu-model checks only the number of the first line. |
| R-28 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-model/tests/load.rs",194] | fixed | 3725d62adc8936a2f35cf02a9c13b577492fad1f | 3 |  | severity? suggestion 0.68 | No test has a text in an editor while the streams change, so nothing asserts that the editor still holds `say hi`. The test of the scenario runs in mu-model, whose rig has no editor. The one test that checks a kept draft, `a_reset_in_the_middle_of_a_session`, uses a Reset with the cause `Journal`. |
| R-29 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/journal_migration.rs",858] | fixed | 5da04525b9fa20a85ec8386f072989d3b15e1a60 | 3 |  |  | The test no_line_for_a_current_file looks only for `format 4` and for the copy `.format-4`. If the server moved a current file by mistake, its line would say `from format 5 to format 5` and its copy would be `.format-5`, so the test would still pass. |
| R-45 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A change of the streams is no loss"] | fixed | 3725d62adc8936a2f35cf02a9c13b577492fad1f | 3 |  |  | the requirement 'A change of the streams is no loss' is PARTIAL: The code does what the requirement states. The scenario 'A rule changes while a client reads' also says that the sum mu.client.stream.losses stays 0, and no test reads that sum after a change of the streams. The test counts only the Lost items, so it passes if the client counts a loss and gives no item. A test that asserts the sum gives MET. |
| R-46 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A change of the streams fills the panes again"] | fixed | 3725d62adc8936a2f35cf02a9c13b577492fad1f | 3 |  |  | the requirement 'A change of the streams fills the panes again' is PARTIAL: The code does what the sentence states, and I found no input with a wrong result. Two scenarios lack an assertion of their THEN. No test checks that the scrolled pane shows its newest lines after the load (ver-1). No test checks that an editor keeps its text over a change of the streams (ver-2). |
| R-47 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A change of the streams keeps what was read"] | fixed | 3725d62adc8936a2f35cf02a9c13b577492fad1f | 3 |  |  | the requirement 'A change of the streams keeps what was read' is PARTIAL: The code holds for the whole sentence and for each scenario. The gap is a test for the scenario `An unread line that the change does not touch`. Its THEN (`no position for the stream pages`) rests on the condition `if route.streams != event.streams` at crates/mu-core/src/judge.rs:134, which keeps the unchanged line 40 away from the presence. No test fails without that condition: with it gone, line 40 (`pages`, `main`, read through `main`) raises `pages` to 40, and the unread line 30 counts as read. The unit test at crates/mu-server/src/presence/tests.rs:768 calls `on_moved` with line 45 alone, so it cannot see this. The tests of judge.rs assert the stored streams and never the list of the moved lines, and the tests of older_streams.rs that read a position have one line whose streams change. Fix: add a test that runs a pass over a journal with the lines 30, 40 and 45 of the scenario. It can assert in crates/mu-core/src/judge.rs that `Pass.lines` holds line 45 alone, or on the binary that `beeps` has the position of line 45 and `pages` has none. |
| R-48 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"An older line records no script error"] | fixed | 5da04525b9fa20a85ec8386f072989d3b15e1a60 | 3 |  |  | the requirement 'An older line records no script error' is PARTIAL: The pass itself records no event and writes one warning with no text of a line. But the scenario `A bad name in older lines` says `the last event of the journal still has the number 6`. Its own input, a reload that adds the rule `chan`, records the echo `settings changed, applied` as event 7. The spec world-sessions requires that echo, so the THEN of the scenario is wrong, and the test asserts the echo. |
| R-49 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The client takes back the texts that wait when the stream ends"] | fixed | 3725d62adc8936a2f35cf02a9c13b577492fad1f | 3 |  |  | the requirement 'The client takes back the texts that wait when the stream ends' is PARTIAL: The code does all that the requirement states. The only test of the scenario "The streams change while a line waits" is weaker than its THEN: it counts one send and does not compare the text with `two`, and its check of the returned texts cannot fail, see ver-3. |
| R-50 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A catch-up takes only a quit and its answer"] | fixed | 3725d62adc8936a2f35cf02a9c13b577492fad1f | 3 |  |  | the requirement 'A catch-up takes only a quit and its answer' is PARTIAL: The code breaks the sentence "Each paste and each mouse event SHALL run nothing, but a release of the left button SHALL end a drag that still runs." Input 1: a press on a tab name of a title row, a change of the streams, and the release before the last event. The release brings the tab to the front, see ver-1. Input 2: a moved border, a change of the streams, Ctrl+C, the release and Esc. The release does not end the drag, and the client saves nothing, see ver-2. Each scenario has a test that passed. |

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
| crates/mu-cli/tests/doctor.rs | aff922dbd4911babf6cc7da0dbca5fd3a6a55429 | sha256:d3d71bda45ce37feb81b79e27d368ca453d09f7973c15743562e188695131791 |
| crates/mu-cli/tests/fixtures/journal-backup-v2.jsonl | c567e5a00a2649eeb512b994b7dafcab16d48ed8 | sha256:4a753a66abb60acb28aa882f0446992c3d05ad11ae789aca55bbf907f15893e6 |
| crates/mu-cli/tests/fixtures/journal-format-4-streams.db.hex | df4b30941a665096f066ab1240fecbacbf31047b | sha256:56db17dec88e22a97ba98a07e51f8a70a8a9a94a3f4273a3cbd71d2889fdaa36 |
| crates/mu-cli/tests/journal.rs | a78fba284ebce21f881d6527b891cd15187330a7 | sha256:af17774c3bcc75b7bd1db50466b99cfc4dad34e7b5762a72187b7a34892a5401 |
| crates/mu-cli/tests/journal_backup.rs | 89b563cdbb9021711008b1cff3a699dfa6299a8b | sha256:ec63016581ed6f923844dccf90db057ead2e3651063f01eebc030a34ed7efc33 |
| crates/mu-cli/tests/journal_migration.rs | 304f3d7e61259288b224608a8b0962cb0de8e4b3 | sha256:d819d6f36ec70afa7a4fdc1f5271d83e1800697415d0364eac734500df3444af |
| crates/mu-cli/tests/live_settings.rs | e768af294f276470ab8bdf4595ed730541980aa9 | sha256:9cec603e5656da8a871d52d15d3127706161dcd8ae5276fd16b56c0d49f3cf38 |
| crates/mu-cli/tests/migrate.rs | 26de2ca9d710530f682ff88408404289ca1da5af | sha256:be2b930d57efb9f4b70dce3fa15869e78a14d4ef08f8486dd30e1593d5260058 |
| crates/mu-cli/tests/older_streams.rs | 810cbb9fe827929bcf0ba3743af980c4d99a3ef2 | sha256:740c8898965d7406cd7baac190cc02a228f10da621f3701743c8c7cd2650414f |
| crates/mu-cli/tests/resume.rs | a27e22ce665e8a25c89cbc7a1e0f457f76953165 | sha256:329ab1c1ab2b79255a37a3fb856831bfb99e790616211a700a0a2b9d2d7e6ee3 |
| crates/mu-cli/tests/search.rs | 94b7c129d6d8837fdb367cdc6550dba0f0103b02 | sha256:4ab6bd00d670f692020e5411d0e6245ed541502bb1c7ebe55fa40d423f6e1835 |
| crates/mu-cli/tests/support/presence.rs | ca209cf6e88257ee20ec9063bc6908ca21dcc56b | sha256:ef0d04ac9e2bf6a9dc2c31ed1c380f3263b1dd2e03c3177f40ecf35b10f38eb8 |
| crates/mu-cli/tests/support/process.rs | 74e2c4364f9aa025b905521fd271590d95c7390c | sha256:9eee3ac618738e48638518027d85c874ee9ae4f57196d9c51ebb17663abf1874 |
| crates/mu-cli/tests/telemetry.rs | 185ea8ec95dbb051194757073c656bbd9542d342 | sha256:c84f0d7e2b84412d896e108ec7f663e0118598eda72671ddfa9c0fbef84f151e |
| crates/mu-cli/tests/telemetry_engine.rs | fee800dd2874c6d8fedd0e17c4ad55e78af737f4 | sha256:1a153821ca7dfb96b49300741937547dfdc584b602853309cd20bacc185c07c2 |
| crates/mu-cli/tests/workspace_boundary.rs | 59169bc7d62a070c4ef54032f5e67aeb182ba488 | sha256:b457265ee044b2c4e5c4a91a654687a0bf347d201210caecee45ce7bf2e5f7f5 |
| crates/mu-client/src/events.rs | f7bbe47375ae1feddc96bf1b759a513780f988c8 | sha256:34e300410f5d8291da34821eef79a006f129d2faa0c911483a415cb704f3ab01 |
| crates/mu-client/src/lib.rs | 69f20d040cf1e7e21d3685c7c950f03ef8f3e996 | sha256:ad75ae69e75bd260900fc23490b2022d63cc5d59f60ec5ae05cf4235d3869670 |
| crates/mu-config/src/stream.rs | 9c884ec00114123be79fff29bfcce0a438079d10 | sha256:76ddbe6c8e0233c48b75d546d080b7e1172f65cfdb2b3f3a6391836b10588aed |
| crates/mu-core/Cargo.toml | c4956f08a793454ae362e4daa38a2ce0ccbdf912 | sha256:6d74013cec5dc26c752ecb35f297f6b08593ff782ad78764a8ab4f38e81216b9 |
| crates/mu-core/examples/ic_search_cost.rs | 89cb4826dbcf80500d99b851cc85231c2d9bdebc | sha256:d2a1b18a9e957ca5004f413f01968493e616e28ce4e61c58ca9f669ed37bcd29 |
| crates/mu-core/src/error.rs | 2b8be14c0d938a394ad421ec0cc0a224d1c6b5ff | sha256:dc79ae039c50ffc42804c2e9381f8de37a76fe70072692fbca1ddd59fe2973c6 |
| crates/mu-core/src/event.rs | a9f0a22d2bc457da6cd13cc36378a4569bfa1e80 | sha256:5fa5b40c7bbe43e8e5450780ba3f9b89bb544c9345167a112c83c19daa25245b |
| crates/mu-core/src/framer.rs | 006cc2188d49cb193db7bf875d5b266ce65e82ab | sha256:93070d0d0190ca05e1e19b3d664207edee0409e3987f062f1e4c39ca9f9ddd23 |
| crates/mu-core/src/journal.rs | bc07a52fdbc5dcf30e4be0c577a6a94275c32b2f | sha256:9c2e2ea0afebbaf02648b31d3b8d9d74479b123618fc18aa534bc4958dd47c4c |
| crates/mu-core/src/journal/contract.rs | f63a7d55dda643e6f1da4ca9370965c0015331aa | sha256:60de08f263ba5559c409a201b2ed2b091aa61346695675fa77ece2df40b17cca |
| crates/mu-core/src/journal/file.rs | e64e917041eede008d448f6c6e045f83092b88d3 | sha256:a5a5410a5f902cf688f9c059e269cd15383aa48fcf49132546cd8c3f2fc4ff30 |
| crates/mu-core/src/journal/migrate.rs | 6f4a51158ea53414726ddab274d4483cf00d7160 | sha256:3aae2657ae36b9f7ecb369fa5503ffbe3c48d8da4722cd3609f96f6af9a183eb |
| crates/mu-core/src/journal/streams.rs | c53077f69bf1aa9b58a4aa904a0b46a1d4f89c3c | sha256:fe73cb23e62f536bf9082f65f28b22bbf23807257c70d1cc3a57f729d23d3517 |
| crates/mu-core/src/journal/subscription.rs | f117ee1fdb8c8333e064d9d727210aba96b7b445 | sha256:ec1cc8c9fc3a8e09244616ea845ef6923249ce093c9916908da0d7db248d3be5 |
| crates/mu-core/src/judge.rs | 5c511febbae7ec2d2c653bcad91ef586b1e6ab9a | sha256:33af59db9086ce6af67a609d72e5230f9ab35dc03da3a21ae268b8705971e32b |
| crates/mu-core/src/lib.rs | a32261118d0e697a72b400d6fc32eb21dd983c79 | sha256:b3451bc515496d4526075a88aeb6c6ab74028e608fc7af336ae63e36f5033e3e |
| crates/mu-core/src/lua.rs | 99023e81754422a90969a7cfb4c7d6112d5e1868 | sha256:76f377ad8ade4d550cab5634b7aa3ee1669624e1de2726da083ebf56c6f4a724 |
| crates/mu-core/src/metadata.rs | 24046c852fc7630f7844ed21f3fb31d10518e136 | sha256:f9dbbd06ffe1f0567faa31ed59f67c2be82d9e53fdc8b4a9433ed99677bd1526 |
| crates/mu-core/src/player_names.rs | 8ced6fe3f666e1c47d2f617e92c562df7a35b576 | sha256:a0a40ae64f0b76c1b8d48a81e9282f8657f1a1b9801a97231490e90920e159f6 |
| crates/mu-core/src/portal.rs | d9c5225caa2d9541696fd300c317c12a816a5c38 | sha256:952c70fce44eeb6cac942e71deb8f609c2cc1a21f45fc4e22f728efe097bb96e |
| crates/mu-core/src/rules.rs | 16af29476bcdf1c8b9f8ca45911c4b0bbd8827d9 | sha256:b7c2ccd9d7c9805215a3bc02fcaa623ab8fc235ddc451d78f15c73556f7d8cb0 |
| crates/mu-core/src/script.rs | d4b2cce20bb33faf3a3e5f80068c5f38e476554c | sha256:a441ca8f857dec8b6509fa6c4df790a55ecf0dab8ae373be6b32c65b5547a3ba |
| crates/mu-core/src/session.rs | 9c6ff4e07cfaa3a1ca18c3a5c63b886dc8611d38 | sha256:68bf1c8452f9759846c242f4953c1df8d0cdb0da637f0f295712a98965bb50b7 |
| crates/mu-core/src/world_ids.rs | ee35fba7b3b31a6975fb2f1cb1b4c9c0b865d656 | sha256:487911105d22f62d0a078a1c072dc2c3ad65456a5a60ba42681479181fad0f61 |
| crates/mu-core/tests/hook_contract.rs | a964451c10424963638f0c1635011079d64de5c1 | sha256:709b12eac8e1681bfc1a73400b2240303436ff8e92fb753d26ccd8603148769e |
| crates/mu-core/tests/portal.rs | 9e13f849a3fba20b90d8ff81fe7ff99f240506f5 | sha256:1adb4dad895b6c748491d1ad7866816f164e8d6e9d351fad61a2c9582e5deb1f |
| crates/mu-core/tests/restore_hold.rs | 07ed71ae2d46f7fe1254dfd4448c49ce61a3904a | sha256:6ba82b694e6a07238af1ad30df39ee96ca2c60ecfceb773155ba8781bc30f0e8 |
| crates/mu-core/tests/scripts.rs | 2da76eda668da1fa8e14ddb8d613f5b592a0a29c | sha256:9fafd707262338eff20e88646d0c46cc08548f8b1a3695bc6dc0e5727d5c151d |
| crates/mu-core/tests/support/mod.rs | 6d95ac2c5b2dc46a39542b8b7494a8f8f4d2b7c3 | sha256:e4f00a95afae9890fea5090ec6df376eb878ad308ec7cf683de45be0a34a154c |
| crates/mu-core/tests/telnet_framer.rs | 77aff6440a23f4df2a7a226ee2ed24518e98a6a7 | sha256:4e3b9c17a25e425e4951c6509d873828cd2e8f7c4721d2a5fb5a8ecee0809a47 |
| crates/mu-model/src/edge.rs | 7ceb04fc4ab65826ce0ce7d490616842f8514dba | sha256:230597b3f4269a686b9c7ea910563cf369b74de37b5dfdb2b58d46fa4d182c47 |
| crates/mu-model/src/server.rs | 05736d4fd33907d9f9a2258aa09aecb819fb2aef | sha256:ffe8fa468b77b26894171f9abe57ac01874ee7871c370d28303fdae4f37feff5 |
| crates/mu-model/src/state.rs | 4db09eb2752f606517871c4f4f51190428da2618 | sha256:bd8dbdff73e211f2aa62c5d823412fdbf01d059093cc885f2a4481ef93191e64 |
| crates/mu-model/src/state/fill.rs | 86b7c87dbb256e5b901afeef9be7ef940a7ef289 | sha256:ba9641ef7aa0ab324f6722aac8780a9bba660296602f436c2cb98615d779ea42 |
| crates/mu-model/src/state/lines.rs | a74ab3614adf05eef6dabea3359fceaf93c907d3 | sha256:0521d19f39a5c189313d7aa9045ba325845a8b1563c5246e4b63a1ac6a6a3c1c |
| crates/mu-model/src/state/session.rs | a206019aae704bac5723e6e6b73609586bec1d62 | sha256:38f8ac726737ee85270299dbefedbc3a1e54c312ec13cf2f80b9bc18f77cdd1c |
| crates/mu-model/src/state/sight.rs | 836e17296cd445d804f248009503c67b63661ec4 | sha256:252d295f1e0a662f6b1c6b816df5944946967cadb4a18e4c4ebf33b57e27a1eb |
| crates/mu-model/src/state/tests.rs | 5fc43a66ff9837a58880fe9643a43ef9ebee0207 | sha256:1c51365c8254da44665d1037d97e00af1a92f054a9a3f82c6573160f35f99aff |
| crates/mu-model/tests/load.rs | 743ef994b1b8d05292bfcf7219e0a39a49b66563 | sha256:7d63e1e394eb63bc8771c0d18be2d46cd9c4afdb64f8303e396ef46ed3ce20de |
| crates/mu-model/tests/support/mod.rs | 00d7fe309851e8daea7293b8808bcba4016f8643 | sha256:92dd42c0ae4b1283437314b1825af7f7166ba97452eca17117e9c80872bb6a8c |
| crates/mu-proto/proto/mu/v1/portal.proto | 8c18231b6a3c17b7fc1f3c645ba6e85808477186 | sha256:1e7c8a46fe7e413fbc605b8f51e96b4dfd667e2b7def1bf7c4414ebd7c8d3978 |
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
| crates/mu-server/tests/devices.rs | a34d13b7c2629c8711749518d41383b94fdee081 | sha256:223864d5d87f82ecf3e5a43ba69635ef71c979fa0bcdee91fb2b77fffd164d3b |
| crates/mu-server/tests/presence.rs | e1b1570793a7fadf0ed3a02069ee07cebc6f688c | sha256:b4fe56a9f73b64bd5a503c567bb2c866f9b01fabea8a6d3d8cbd46cc62a50494 |
| crates/mu-server/tests/store.rs | 4e61ee5ed4b1c379ce1797d12085d3852be16aa4 | sha256:b041fd8cd1b95dccef36f2f0d541391502b0647219007a5350a437bdfe683b2e |
| crates/mu-server/tests/support/mod.rs | 9183a9c3176ed49deff2770fe86dbddcafe04040 | sha256:e3bd656aada8fe709e3e4843f0d9873d9fb9b85a7331898e08095d362a93e658 |
| crates/mu-tui/src/update.rs | 7e8fc8829ccc6f951ddc7aee5c6b28d5f84e6907 | sha256:a3205d6f75fb83d424904230669893477f162de7ce5d1288521c0c1db3256eef |
| crates/mu-tui/tests/app.rs | 0575cbcd73e512ff1df7db6be0ad714af33d4455 | sha256:e167ea30584e9001553fbc291ca09bb6b37d6ffb81787e4bb54c4323b8656bcf |
| crates/mu-tui/tests/search_view.rs | dc3f851b5136ea48610b59221b26e5af63acce59 | sha256:09366413f35d061e58b40fcc5f28d927b04e33aa31ea0bbfbad97f55514ad348 |
| crates/mu-tui/tests/support/mod.rs | 3cadf2cf941b145c282342ebcfa692652d4afd1e | sha256:125012467f43b6168c9e40280eba0c86a79f0d2e2f8b6db1a74fe425a53779ce |
| crates/mu-tui/tests/update.rs | b94325a67cba820dafb8cf3d718384cfcf0976f3 | sha256:293dfe73610c0d59398cb9aba5c7f4cc2efbac3aaec4b5cd0fb6520a9a03ea41 |
| docs/src/content/docs/architecture/target.mdx | 0e854a26a399c96cb38ab9171291304f36064b53 | sha256:1c823d1470c97bde817913f371fd925d0de1c6309a16d889af726f80ebad5cae |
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
| docs/src/content/docs/guides/layouts.md | 64080fcd2206f3e0db41046314923077e50ce104 | sha256:d9d2f1b9bf9d73ac9c8da766aa2b5f6342ae2c379ff22d1d801c698d7db4919b |
| openspec/changes/older-streams/.openspec.yaml | 2781f74400c366dd94157929b627d95172854480 |  |
| openspec/changes/older-streams/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/older-streams/design.md | b668bb9c13506a562a9cb9dd6c9af07c5694fe4b |  |
| openspec/changes/older-streams/explore.md | 6db893e734864ba1f0356e336cc4a5e8d7aed751 |  |
| openspec/changes/older-streams/proposal.md | 96dbeed415bd5eb541c4418bfdf0ad7f0c5fb981 |  |
| openspec/changes/older-streams/specs/client-connection/spec.md | e031543f9fe1498760f7d688eb258fdbed88c4dc |  |
| openspec/changes/older-streams/specs/client-model/spec.md | 4bb8acabdcba7891e52a706ba397c2162ff6e2b5 |  |
| openspec/changes/older-streams/specs/data-migration/spec.md | c7b09a759fa5c36f973d4b79874e9a656c8e15e1 |  |
| openspec/changes/older-streams/specs/device-presence/spec.md | 93de1d0de20c54adbd59f2c03dc6fe1ee6f1efa5 |  |
| openspec/changes/older-streams/specs/event-journal/spec.md | de8d89a39b901ccf7b465b459b4b5ab069045fdd |  |
| openspec/changes/older-streams/specs/installation-doctor/spec.md | 77b7b4dd6992dd9cd05325512379ba85432228bd |  |
| openspec/changes/older-streams/specs/journal-backup/spec.md | b00dfe248d50d55f0cec4f5a9c676d05df0310fa |  |
| openspec/changes/older-streams/specs/journal-migration/spec.md | 1621d3182e1b12ae6d1a926867f969f5995f8191 |  |
| openspec/changes/older-streams/specs/line-rules/spec.md | e572b66f237a0b095a4686fbdda0e7df9c8cc524 |  |
| openspec/changes/older-streams/specs/player-names/spec.md | e356d2d46fdf5f632d8c8b6d29811de166aeff02 |  |
| openspec/changes/older-streams/specs/telemetry/spec.md | 95f1cc3be9dcb1a10107e4b7831cb1b20d05995b |  |
| openspec/changes/older-streams/specs/terminal-client/spec.md | 52dd5b8c3974a65f8f46abc095add8e7624cbd37 |  |
| openspec/changes/older-streams/specs/world-sessions/spec.md | ddca90731e221d4aba47d57537419ef44c50e147 |  |
| openspec/changes/older-streams/tasks.md | sha256:bfe18238d05ede5569e413b3c2060117c87a79f51b8bba791ebd971c6e11d4e5 |  |
| openspec/review.json | absent |  |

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
